//! WASAPI / CPAL real-time audio routing engine with lock-free ring buffers.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Instant;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};
use parking_lot::Mutex;
use ringbuf::traits::{Consumer, Observer, Producer, Split};
use ringbuf::HeapRb;
use serde::{Deserialize, Serialize};

use super::dsp::{db_to_linear, linear_to_db, AtomicDspParams, VoiceProcessor};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioDeviceInfo {
    pub name: String,
    pub is_default: bool,
    pub is_virtual: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceList {
    pub inputs: Vec<AudioDeviceInfo>,
    pub outputs: Vec<AudioDeviceInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeterSnapshot {
    pub input_db: f32,
    pub output_db: f32,
    pub peak_db: f32,
    pub gain_reduction_db: f32,
    pub gate_open: bool,
    pub clipping: bool,
    pub zone: String,
    pub sample_rate: u32,
    pub active: bool,
    pub status_message: String,
}

pub struct AtomicMeters {
    input_db: AtomicU32,
    output_db: AtomicU32,
    peak_db: AtomicU32,
    gain_reduction_db: AtomicU32,
    gate_open: AtomicBool,
    clip_latched: AtomicBool,
    clip_ts_ms: AtomicU32,
    sample_rate: AtomicU32,
    active: AtomicBool,
}

impl AtomicMeters {
    pub fn new() -> Self {
        Self {
            input_db: AtomicU32::new((-96.0_f32).to_bits()),
            output_db: AtomicU32::new((-96.0_f32).to_bits()),
            peak_db: AtomicU32::new((-96.0_f32).to_bits()),
            gain_reduction_db: AtomicU32::new((0.0_f32).to_bits()),
            gate_open: AtomicBool::new(false),
            clip_latched: AtomicBool::new(false),
            clip_ts_ms: AtomicU32::new(0),
            sample_rate: AtomicU32::new(48000),
            active: AtomicBool::new(false),
        }
    }

    pub fn reset_clip(&self) {
        self.clip_latched.store(false, Ordering::Relaxed);
    }

    pub fn snapshot(&self, status_message: String, start_instant: Instant) -> MeterSnapshot {
        let out_db = f32::from_bits(self.output_db.load(Ordering::Relaxed));
        let peak_db = f32::from_bits(self.peak_db.load(Ordering::Relaxed));
        let now_ms = start_instant.elapsed().as_millis() as u32;
        let last_clip = self.clip_ts_ms.load(Ordering::Relaxed);
        let mut clipping = self.clip_latched.load(Ordering::Relaxed);
        if clipping && now_ms.saturating_sub(last_clip) > 2200 {
            self.clip_latched.store(false, Ordering::Relaxed);
            clipping = false;
        }

        let zone = if clipping || peak_db >= -1.0 {
            "clip"
        } else if out_db >= -6.0 {
            "hot"
        } else if out_db >= -28.0 {
            "optimal"
        } else if out_db >= -54.0 {
            "low"
        } else {
            "silent"
        };

        MeterSnapshot {
            input_db: f32::from_bits(self.input_db.load(Ordering::Relaxed)),
            output_db: out_db,
            peak_db,
            gain_reduction_db: f32::from_bits(self.gain_reduction_db.load(Ordering::Relaxed)),
            gate_open: self.gate_open.load(Ordering::Relaxed),
            clipping,
            zone: zone.to_string(),
            sample_rate: self.sample_rate.load(Ordering::Relaxed),
            active: self.active.load(Ordering::Relaxed),
            status_message,
        }
    }
}

fn is_virtual_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.contains("korabus")
        || lower.contains("kora mic")
        || lower.contains("vb-audio")
        || lower.contains("cable")
        || lower.contains("virtual")
        || lower.contains("voicemeeter")
        || lower.contains("sonar")
        || lower.contains("wave link")
}

pub fn list_devices() -> DeviceList {
    let host = cpal::default_host();
    let default_in = host.default_input_device().and_then(|d| d.name().ok());
    let default_out = host.default_output_device().and_then(|d| d.name().ok());

    let mut inputs = Vec::new();
    if let Ok(devs) = host.input_devices() {
        for dev in devs {
            if let Ok(name) = dev.name() {
                inputs.push(AudioDeviceInfo {
                    is_default: default_in.as_deref() == Some(name.as_str()),
                    is_virtual: is_virtual_name(&name),
                    name,
                });
            }
        }
    }

    let mut outputs = Vec::new();
    if let Ok(devs) = host.output_devices() {
        for dev in devs {
            if let Ok(name) = dev.name() {
                outputs.push(AudioDeviceInfo {
                    is_default: default_out.as_deref() == Some(name.as_str()),
                    is_virtual: is_virtual_name(&name),
                    name,
                });
            }
        }
    }

    DeviceList { inputs, outputs }
}

fn find_input_device(name: Option<&str>) -> Option<cpal::Device> {
    let host = cpal::default_host();
    if let Some(target) = name {
        if !target.is_empty() && target != "default" {
            if let Ok(mut devs) = host.input_devices() {
                if let Some(found) = devs.find(|d| d.name().ok().as_deref() == Some(target)) {
                    return Some(found);
                }
            }
        }
    }
    host.default_input_device()
}

fn find_output_device(name: Option<&str>) -> Option<cpal::Device> {
    let host = cpal::default_host();
    let target = name?;
    if target.is_empty() || target == "none" {
        return None;
    }
    if target == "default" {
        return host.default_output_device();
    }
    if let Ok(mut devs) = host.output_devices() {
        if let Some(found) = devs.find(|d| d.name().ok().as_deref() == Some(target)) {
            return Some(found);
        }
    }
    None
}

struct ActiveStreams {
    _input: Stream,
    _main_out: Option<Stream>,
    _monitor_out: Option<Stream>,
    in_sr: u32,
    rb_cap: usize,
    mon_prod_slot: Arc<Mutex<Option<ringbuf::HeapProd<f32>>>>,
}

pub struct AudioEngine {
    pub params: Arc<AtomicDspParams>,
    pub meters: Arc<AtomicMeters>,
    start_instant: Instant,
    streams: Mutex<Option<ActiveStreams>>,
    status_message: Mutex<String>,
}

// `cpal::Stream` on Windows contains raw pointers (`*mut ()`) that are safe to drop from the
// controlling thread behind `Mutex` when reconfiguring devices.
unsafe impl Send for ActiveStreams {}

impl AudioEngine {
    pub fn new(params: Arc<AtomicDspParams>) -> Self {
        Self {
            params,
            meters: Arc::new(AtomicMeters::new()),
            start_instant: Instant::now(),
            streams: Mutex::new(None),
            status_message: Mutex::new("Motor listo".to_string()),
        }
    }

    pub fn get_meters(&self) -> MeterSnapshot {
        let msg = self.status_message.lock().clone();
        self.meters.snapshot(msg, self.start_instant)
    }

    pub fn stop(&self) {
        *self.streams.lock() = None;
        self.meters.active.store(false, Ordering::Relaxed);
        *self.status_message.lock() = "Motor detenido".to_string();
    }

    pub fn set_monitor_enabled(
        &self,
        monitor_output_name: Option<&str>,
        monitor_enabled: bool,
    ) -> Result<String, String> {
        let mut guard = self.streams.lock();
        let Some(active) = guard.as_mut() else {
            return Ok("Motor detenido".to_string());
        };

        // First detach producer from input callback and drop old monitor stream
        *active.mon_prod_slot.lock() = None;
        active._monitor_out = None;

        let status = if monitor_enabled {
            if let Some(dev) = find_output_device(monitor_output_name) {
                let rb = HeapRb::<f32>::new(active.rb_cap.max(4096));
                let (prod, cons) = rb.split();
                match build_output_stream(&dev, cons, active.in_sr, Arc::clone(&self.params), false)
                    .and_then(|s| s.play().map(|_| s).map_err(|e| e.to_string()))
                {
                    Ok(stream) => {
                        active._monitor_out = Some(stream);
                        *active.mon_prod_slot.lock() = Some(prod);
                        "En vivo · Escuchándote".to_string()
                    }
                    Err(e) => {
                        eprintln!("KoraMic monitor output warning: {e}");
                        "En vivo".to_string()
                    }
                }
            } else {
                "En vivo".to_string()
            }
        } else {
            "En vivo".to_string()
        };

        *self.status_message.lock() = status.clone();
        Ok(status)
    }

    pub fn start_routing(
        &self,
        input_name: Option<&str>,
        main_output_name: Option<&str>,
        monitor_output_name: Option<&str>,
        monitor_enabled: bool,
    ) -> Result<String, String> {
        // Drop previous streams before opening new ones
        self.stop();

        let in_dev = find_input_device(input_name)
            .ok_or_else(|| "No se encontró ningún micrófono de entrada activo".to_string())?;
        let in_dev_name = in_dev.name().unwrap_or_else(|_| "Micrófono".to_string());

        let in_supported = in_dev
            .default_input_config()
            .map_err(|e| format!("Error leyendo formato de entrada: {e}"))?;
        let in_sr = in_supported.sample_rate().0;
        let in_ch = in_supported.channels() as usize;
        let in_fmt = in_supported.sample_format();
        let in_config: StreamConfig = in_supported.into();

        // Ring buffer capacity (~120 ms stereo)
        let rb_cap = ((in_sr as usize) * 2 * 120) / 1000;

        let main_dev = find_output_device(main_output_name);
        let mon_dev = if monitor_enabled {
            find_output_device(monitor_output_name)
        } else {
            None
        };

        let (mut main_prod, main_out_stream) = if let Some(dev) = main_dev {
            let rb = HeapRb::<f32>::new(rb_cap.max(4096));
            let (prod, cons) = rb.split();
            match build_output_stream(&dev, cons, in_sr, Arc::clone(&self.params), true)
                .and_then(|s| s.play().map(|_| s).map_err(|e| e.to_string()))
            {
                Ok(stream) => (Some(prod), Some(stream)),
                Err(e) => {
                    eprintln!("KoraMic main output warning: {e}");
                    (None, None)
                }
            }
        } else {
            (None, None)
        };

        let (mon_prod_init, mon_out_stream) = if let Some(dev) = mon_dev {
            let rb = HeapRb::<f32>::new(rb_cap.max(4096));
            let (prod, cons) = rb.split();
            match build_output_stream(&dev, cons, in_sr, Arc::clone(&self.params), false)
                .and_then(|s| s.play().map(|_| s).map_err(|e| e.to_string()))
            {
                Ok(stream) => (Some(prod), Some(stream)),
                Err(e) => {
                    eprintln!("KoraMic monitor output warning: {e}");
                    (None, None)
                }
            }
        } else {
            (None, None)
        };
        let mon_prod_slot = Arc::new(Mutex::new(mon_prod_init));
        let mon_prod_cb = Arc::clone(&mon_prod_slot);

        let params = Arc::clone(&self.params);
        let meters = Arc::clone(&self.meters);
        let start_instant = self.start_instant;
        meters.sample_rate.store(in_sr, Ordering::Relaxed);

        let err_meters = Arc::clone(&self.meters);
        let err_fn = move |err: cpal::StreamError| {
            eprintln!("KoraMic input stream error: {err}");
            err_meters.active.store(false, Ordering::Relaxed);
        };

        let mut processor = VoiceProcessor::new(in_sr as f32);
        let mut stereo_scratch = Vec::<f32>::with_capacity(2048);

        let input_stream = match in_fmt {
            SampleFormat::F32 => in_dev.build_input_stream(
                &in_config,
                move |data: &[f32], _| {
                    handle_input_samples(
                        data.iter().copied(),
                        in_ch,
                        &mut stereo_scratch,
                        &mut processor,
                        &params,
                        &meters,
                        start_instant,
                        main_prod.as_mut(),
                        &mon_prod_cb,
                    );
                },
                err_fn,
                None,
            ),
            SampleFormat::I16 => in_dev.build_input_stream(
                &in_config,
                move |data: &[i16], _| {
                    let mon_prod_cb = Arc::clone(&mon_prod_cb);
                    handle_input_samples(
                        data.iter().map(|&s| s as f32 / 32768.0),
                        in_ch,
                        &mut stereo_scratch,
                        &mut processor,
                        &params,
                        &meters,
                        start_instant,
                        main_prod.as_mut(),
                        &mon_prod_cb,
                    );
                },
                err_fn,
                None,
            ),
            SampleFormat::U16 => in_dev.build_input_stream(
                &in_config,
                move |data: &[u16], _| {
                    let mon_prod_cb = Arc::clone(&mon_prod_cb);
                    handle_input_samples(
                        data.iter().map(|&s| (s as f32 - 32768.0) / 32768.0),
                        in_ch,
                        &mut stereo_scratch,
                        &mut processor,
                        &params,
                        &meters,
                        start_instant,
                        main_prod.as_mut(),
                        &mon_prod_cb,
                    );
                },
                err_fn,
                None,
            ),
            other => return Err(format!("Formato de muestra no soportado: {other:?}")),
        }
        .map_err(|e| format!("No se pudo abrir el micrófono '{in_dev_name}': {e}"))?;

        input_stream
            .play()
            .map_err(|e| format!("No se pudo iniciar captura del micrófono: {e}"))?;

        let status = if mon_out_stream.is_some() {
            "En vivo · Escuchándote".to_string()
        } else {
            "En vivo".to_string()
        };
        *self.status_message.lock() = status.clone();
        self.meters.active.store(true, Ordering::Relaxed);

        *self.streams.lock() = Some(ActiveStreams {
            _input: input_stream,
            _main_out: main_out_stream,
            _monitor_out: mon_out_stream,
            in_sr,
            rb_cap,
            mon_prod_slot,
        });

        Ok(status)
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_input_samples<I: Iterator<Item = f32>>(
    samples_iter: I,
    in_channels: usize,
    scratch: &mut Vec<f32>,
    processor: &mut VoiceProcessor,
    params: &AtomicDspParams,
    meters: &AtomicMeters,
    start_instant: Instant,
    mut main_prod: Option<&mut ringbuf::HeapProd<f32>>,
    mon_prod_slot: &Mutex<Option<ringbuf::HeapProd<f32>>>,
) {
    scratch.clear();
    let ch = in_channels.max(1);
    let mut iter = samples_iter;
    loop {
        let Some(first) = iter.next() else { break };
        if ch == 1 {
            scratch.push(first);
            scratch.push(first);
        } else {
            let second = iter.next().unwrap_or(first);
            scratch.push(first);
            scratch.push(second);
            for _ in 2..ch {
                let _ = iter.next();
            }
        }
    }

    if scratch.is_empty() {
        return;
    }

    let snap = params.snapshot();
    let metrics = processor.process_stereo_block(scratch, &snap);

    meters
        .input_db
        .store(linear_to_db(metrics.input_rms).to_bits(), Ordering::Relaxed);
    meters
        .output_db
        .store(linear_to_db(metrics.output_rms).to_bits(), Ordering::Relaxed);
    meters
        .peak_db
        .store(linear_to_db(metrics.output_peak).to_bits(), Ordering::Relaxed);
    meters
        .gain_reduction_db
        .store(metrics.gain_reduction_db.to_bits(), Ordering::Relaxed);
    meters.gate_open.store(metrics.gate_open, Ordering::Relaxed);
    if metrics.clipped {
        meters.clip_latched.store(true, Ordering::Relaxed);
        meters
            .clip_ts_ms
            .store(start_instant.elapsed().as_millis() as u32, Ordering::Relaxed);
    }

    if let Some(prod) = main_prod.as_deref_mut() {
        let _ = prod.push_slice(scratch);
    }
    if let Some(mut guard) = mon_prod_slot.try_lock() {
        if let Some(prod) = guard.as_mut() {
            let _ = prod.push_slice(scratch);
        }
    }
}

fn build_output_stream(
    dev: &cpal::Device,
    mut cons: ringbuf::HeapCons<f32>,
    in_sr: u32,
    params: Arc<AtomicDspParams>,
    is_bus_b: bool,
) -> Result<Stream, String> {
    let supported = dev
        .default_output_config()
        .map_err(|e| format!("Error leyendo formato de salida: {e}"))?;
    let out_sr = supported.sample_rate().0;
    let out_ch = supported.channels() as usize;
    let out_fmt = supported.sample_format();
    let out_config: StreamConfig = supported.into();

    // Anti-drift threshold: ~45 ms of stereo frames at input rate
    let max_queued_samples = ((in_sr as usize) * 2 * 45) / 1000;
    let ratio = (in_sr as f64) / (out_sr.max(1) as f64);
    let mut frac_pos = 0.0_f64;
    let mut cur_l = 0.0_f32;
    let mut cur_r = 0.0_f32;
    let mut next_l = 0.0_f32;
    let mut next_r = 0.0_f32;

    let mut pull_stereo_frame = move || -> (f32, f32) {
        // Trim excess drift if consumer fell behind
        let len = cons.occupied_len();
        if len > max_queued_samples {
            let excess = (len - max_queued_samples / 2) & !1;
            cons.skip(excess);
        }

        if in_sr == out_sr {
            let l_raw = cons.try_pop().unwrap_or(0.0);
            let r_raw = cons.try_pop().unwrap_or(l_raw);
            let bus_gain = if is_bus_b {
                if params.bus_b_enabled.load(Ordering::Relaxed) {
                    db_to_linear(f32::from_bits(params.bus_b_gain_db.load(Ordering::Relaxed)))
                } else {
                    0.0
                }
            } else {
                db_to_linear(f32::from_bits(params.bus_a_gain_db.load(Ordering::Relaxed)))
            };
            return (
                (l_raw * bus_gain).clamp(-0.98, 0.98),
                (r_raw * bus_gain).clamp(-0.98, 0.98),
            );
        }

        while frac_pos >= 1.0 {
            cur_l = next_l;
            cur_r = next_r;
            next_l = cons.try_pop().unwrap_or(0.0);
            next_r = cons.try_pop().unwrap_or(next_l);
            frac_pos -= 1.0;
        }
        let t = frac_pos as f32;
        let mut l = cur_l + (next_l - cur_l) * t;
        let mut r = cur_r + (next_r - cur_r) * t;
        frac_pos += ratio;
        let bus_gain = if is_bus_b {
            if params.bus_b_enabled.load(Ordering::Relaxed) {
                db_to_linear(f32::from_bits(params.bus_b_gain_db.load(Ordering::Relaxed)))
            } else {
                0.0
            }
        } else {
            db_to_linear(f32::from_bits(params.bus_a_gain_db.load(Ordering::Relaxed)))
        };
        l = (l * bus_gain).clamp(-0.98, 0.98);
        r = (r * bus_gain).clamp(-0.98, 0.98);
        (l, r)
    };

    let err_fn = |err| eprintln!("KoraMic output stream error: {err}");

    let stream = match out_fmt {
        SampleFormat::F32 => dev.build_output_stream(
            &out_config,
            move |data: &mut [f32], _| {
                for frame in data.chunks_mut(out_ch.max(1)) {
                    let (l, r) = pull_stereo_frame();
                    if frame.len() == 1 {
                        frame[0] = 0.5 * (l + r);
                    } else {
                        frame[0] = l;
                        frame[1] = r;
                        for ch in &mut frame[2..] {
                            *ch = 0.0;
                        }
                    }
                }
            },
            err_fn,
            None,
        ),
        SampleFormat::I16 => dev.build_output_stream(
            &out_config,
            move |data: &mut [i16], _| {
                for frame in data.chunks_mut(out_ch.max(1)) {
                    let (l, r) = pull_stereo_frame();
                    let il = (l.clamp(-1.0, 1.0) * 32767.0) as i16;
                    let ir = (r.clamp(-1.0, 1.0) * 32767.0) as i16;
                    if frame.len() == 1 {
                        frame[0] = ((0.5 * (l + r)).clamp(-1.0, 1.0) * 32767.0) as i16;
                    } else {
                        frame[0] = il;
                        frame[1] = ir;
                        for ch in &mut frame[2..] {
                            *ch = 0;
                        }
                    }
                }
            },
            err_fn,
            None,
        ),
        SampleFormat::U16 => dev.build_output_stream(
            &out_config,
            move |data: &mut [u16], _| {
                for frame in data.chunks_mut(out_ch.max(1)) {
                    let (l, r) = pull_stereo_frame();
                    let ul = ((l.clamp(-1.0, 1.0) * 32767.0) + 32768.0) as u16;
                    let ur = ((r.clamp(-1.0, 1.0) * 32767.0) + 32768.0) as u16;
                    if frame.len() == 1 {
                        frame[0] = (((0.5 * (l + r)).clamp(-1.0, 1.0) * 32767.0) + 32768.0) as u16;
                    } else {
                        frame[0] = ul;
                        frame[1] = ur;
                        for ch in &mut frame[2..] {
                            *ch = 32768;
                        }
                    }
                }
            },
            err_fn,
            None,
        ),
        other => return Err(format!("Formato de salida no soportado: {other:?}")),
    }
    .map_err(|e| format!("Error creando stream de salida: {e}"))?;

    Ok(stream)
}
