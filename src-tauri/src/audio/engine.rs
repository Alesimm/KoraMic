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
    pub voice_test_state: String,
    pub voice_test_progress: f32,
    pub bypass_effects: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalibrationResult {
    pub gain_db: f32,
    pub gate_threshold_db: f32,
    pub noise_floor_db: f32,
    pub speech_db: f32,
}

pub struct AtomicMeters {
    input_db: AtomicU32,
    output_db: AtomicU32,
    peak_db: AtomicU32,
    peak_ts_ms: AtomicU32,
    gain_reduction_db: AtomicU32,
    gate_open: AtomicBool,
    clip_latched: AtomicBool,
    clip_ts_ms: AtomicU32,
    sample_rate: AtomicU32,
    active: AtomicBool,
    pub stream_error: AtomicBool,
    pub voice_test_mode: AtomicU32,
    pub voice_test_progress: AtomicU32,
}

impl Default for AtomicMeters {
    fn default() -> Self {
        Self::new()
    }
}

impl AtomicMeters {
    pub fn new() -> Self {
        Self {
            input_db: AtomicU32::new((-96.0_f32).to_bits()),
            output_db: AtomicU32::new((-96.0_f32).to_bits()),
            peak_db: AtomicU32::new((-96.0_f32).to_bits()),
            peak_ts_ms: AtomicU32::new(0),
            gain_reduction_db: AtomicU32::new((0.0_f32).to_bits()),
            gate_open: AtomicBool::new(false),
            clip_latched: AtomicBool::new(false),
            clip_ts_ms: AtomicU32::new(0),
            sample_rate: AtomicU32::new(48000),
            active: AtomicBool::new(false),
            stream_error: AtomicBool::new(false),
            voice_test_mode: AtomicU32::new(0),
            voice_test_progress: AtomicU32::new((0.0_f32).to_bits()),
        }
    }

    pub fn reset_clip(&self) {
        self.clip_latched.store(false, Ordering::Relaxed);
    }

    #[inline]
    fn decayed_peak_db(&self, now_ms: u32) -> f32 {
        let held = f32::from_bits(self.peak_db.load(Ordering::Relaxed));
        let held_ts = self.peak_ts_ms.load(Ordering::Relaxed);
        let elapsed = now_ms.saturating_sub(held_ts);
        if elapsed <= 650 {
            held
        } else {
            (held - ((elapsed - 650) as f32 * 0.014)).max(-96.0)
        }
    }

    pub fn snapshot(
        &self,
        status_message: String,
        start_instant: Instant,
        bypass_effects: bool,
    ) -> MeterSnapshot {
        let out_db = f32::from_bits(self.output_db.load(Ordering::Relaxed));
        let now_ms = start_instant.elapsed().as_millis() as u32;
        let peak_db = self.decayed_peak_db(now_ms);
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

        let voice_test_state = match self.voice_test_mode.load(Ordering::Relaxed) {
            1 => "recording",
            2 => "playing",
            _ => "idle",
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
            voice_test_state: voice_test_state.to_string(),
            voice_test_progress: f32::from_bits(self.voice_test_progress.load(Ordering::Relaxed)),
            bypass_effects,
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

struct VoiceTestState {
    samples: Vec<f32>,
    max_samples: usize,
    play_pos: usize,
    prev_mon_enabled: bool,
}

pub struct AudioEngine {
    pub params: Arc<AtomicDspParams>,
    pub meters: Arc<AtomicMeters>,
    start_instant: Instant,
    streams: Mutex<Option<ActiveStreams>>,
    status_message: Mutex<String>,
    calibrating: Arc<AtomicBool>,
    calib_samples: Arc<Mutex<Vec<f32>>>,
    voice_test_buf: Arc<Mutex<VoiceTestState>>,
    // Serialises restarts coming from the UI, the boot thread and the watchdog
    routing: Mutex<()>,
    // Configured devices that were not available on the last start: (name, is_input)
    missing: Mutex<Vec<(String, bool)>>,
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
            calibrating: Arc::new(AtomicBool::new(false)),
            calib_samples: Arc::new(Mutex::new(Vec::with_capacity(4096))),
            voice_test_buf: Arc::new(Mutex::new(VoiceTestState {
                samples: Vec::new(),
                max_samples: 48000 * 2 * 5,
                play_pos: 0,
                prev_mon_enabled: false,
            })),
            routing: Mutex::new(()),
            missing: Mutex::new(Vec::new()),
        }
    }

    pub fn get_meters(&self) -> MeterSnapshot {
        let msg = self.status_message.lock().clone();
        let bypass = self.params.bypass_effects.load(Ordering::Relaxed);
        self.meters.snapshot(msg, self.start_instant, bypass)
    }

    pub fn has_stream_error(&self) -> bool {
        self.meters.stream_error.load(Ordering::Relaxed)
    }

    /// True when a device that was missing on the last start is plugged in again.
    /// Only enumerates devices while something is actually missing.
    pub fn missing_device_returned(&self) -> bool {
        let missing = self.missing.lock().clone();
        if missing.is_empty() {
            return false;
        }
        let devs = list_devices();
        missing.iter().any(|(name, is_input)| {
            let list = if *is_input { &devs.inputs } else { &devs.outputs };
            list.iter().any(|d| &d.name == name)
        })
    }

    pub fn start_calibration(&self) {
        self.calib_samples.lock().clear();
        self.calibrating.store(true, Ordering::SeqCst);
    }

    pub fn finish_calibration(&self) -> Result<CalibrationResult, String> {
        self.calibrating.store(false, Ordering::SeqCst);
        let mut samples: Vec<f32> = self
            .calib_samples
            .lock()
            .drain(..)
            .filter(|v| v.is_finite() && *v > -95.0)
            .collect();

        if samples.len() < 20 {
            return Err(
                "No se detectó voz suficiente. Habla a tu volumen normal durante los 4 segundos."
                    .to_string(),
            );
        }

        samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let pct = |slice: &[f32], p: f32| -> f32 {
            let idx = ((slice.len() - 1) as f32 * p).round() as usize;
            slice[idx.min(slice.len() - 1)]
        };

        let p85_all = pct(&samples, 0.85);
        if p85_all < -58.0 {
            return Err(
                "No se detectó voz suficiente. Habla a tu volumen normal durante los 4 segundos."
                    .to_string(),
            );
        }

        let noise_floor_db = pct(&samples, 0.20).clamp(-78.0, -28.0);
        let voice_cut = (noise_floor_db + 4.5).max(-56.0);
        let speech_blocks: Vec<f32> = samples.into_iter().filter(|&v| v > voice_cut).collect();
        let speech_db = if speech_blocks.len() >= 8 {
            pct(&speech_blocks, 0.85)
        } else {
            p85_all
        };

        let gain_db = (((-16.0 - speech_db) * 2.0).round() / 2.0).clamp(-18.0, 18.0);
        let post_noise = noise_floor_db + gain_db;
        let gate_threshold_db = (post_noise + 6.5).round().clamp(-64.0, -24.0).min(-24.0);

        Ok(CalibrationResult {
            gain_db,
            gate_threshold_db,
            noise_floor_db,
            speech_db,
        })
    }

    pub fn start_voice_test(
        &self,
        monitor_output_name: Option<&str>,
        current_monitor_enabled: bool,
    ) -> Result<(), String> {
        let mode = self.meters.voice_test_mode.load(Ordering::Relaxed);
        if mode == 1 {
            // Stop recording early and start playing immediately if enough samples
            let mut vt = self.voice_test_buf.lock();
            if vt.samples.len() >= 4800 {
                vt.play_pos = 0;
                self.meters.voice_test_progress.store((0.0_f32).to_bits(), Ordering::Relaxed);
                self.meters.voice_test_mode.store(2, Ordering::SeqCst);
            } else {
                vt.samples.clear();
                let prev = vt.prev_mon_enabled;
                drop(vt);
                self.meters.voice_test_mode.store(0, Ordering::SeqCst);
                self.meters.voice_test_progress.store((0.0_f32).to_bits(), Ordering::Relaxed);
                if !prev {
                    let _ = self.set_monitor_enabled(monitor_output_name, false);
                }
            }
            return Ok(());
        }
        if mode == 2 {
            // Cancel playback
            return self.stop_voice_test(monitor_output_name);
        }
        if self.streams.lock().is_none() {
            return Err("No hay micrófono activo para hacer la prueba".to_string());
        }

        let in_sr = self.meters.sample_rate.load(Ordering::Relaxed).max(8000) as usize;
        let max_samples = in_sr * 2 * 5;
        {
            let mut vt = self.voice_test_buf.lock();
            vt.samples.clear();
            vt.samples.reserve(max_samples);
            vt.max_samples = max_samples;
            vt.play_pos = 0;
            vt.prev_mon_enabled = current_monitor_enabled;
        }

        if !current_monitor_enabled {
            let target_mon = match monitor_output_name {
                Some(s) if !s.trim().is_empty() && s != "none" => s,
                _ => "default",
            };
            let _ = self.set_monitor_enabled(Some(target_mon), true);
        }

        self.meters.voice_test_progress.store((0.0_f32).to_bits(), Ordering::Relaxed);
        self.meters.voice_test_mode.store(1, Ordering::SeqCst);
        Ok(())
    }

    pub fn stop_voice_test(&self, monitor_output_name: Option<&str>) -> Result<(), String> {
        let prev = {
            let mut vt = self.voice_test_buf.lock();
            vt.samples.clear();
            vt.play_pos = 0;
            vt.prev_mon_enabled
        };
        self.meters.voice_test_mode.store(0, Ordering::SeqCst);
        self.meters.voice_test_progress.store((0.0_f32).to_bits(), Ordering::Relaxed);
        if !prev {
            let _ = self.set_monitor_enabled(monitor_output_name, false);
        }
        Ok(())
    }

    /// Abort a running test without touching the monitor (the user just chose its state).
    pub fn cancel_voice_test(&self) {
        self.voice_test_buf.lock().samples.clear();
        self.meters.voice_test_mode.store(0, Ordering::SeqCst);
        self.meters.voice_test_progress.store((0.0_f32).to_bits(), Ordering::Relaxed);
    }

    pub fn poll_voice_test_cleanup(&self, monitor_output_name: Option<&str>) {
        if self.meters.voice_test_mode.load(Ordering::Relaxed) == 3 {
            let _ = self.stop_voice_test(monitor_output_name);
        }
    }

    pub fn stop(&self) {
        self.calibrating.store(false, Ordering::SeqCst);
        self.meters.voice_test_mode.store(0, Ordering::SeqCst);
        self.meters.voice_test_progress.store((0.0_f32).to_bits(), Ordering::Relaxed);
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
                match build_output_stream(
                    &dev,
                    cons,
                    active.in_sr,
                    Arc::clone(&self.params),
                    false,
                    Some(Arc::clone(&self.meters)),
                )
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
        let _guard = self.routing.lock();
        let result = self.open_streams(
            input_name,
            main_output_name,
            monitor_output_name,
            monitor_enabled,
        );
        if result.is_err() {
            // Keep the watchdog retrying instead of staying silently stopped
            self.meters.stream_error.store(true, Ordering::Relaxed);
            *self.status_message.lock() = "Sin audio · reintentando".to_string();
        }
        result
    }

    fn open_streams(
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

        let named = |n: Option<&str>| {
            n.filter(|v| !v.is_empty() && *v != "default" && *v != "none")
                .map(str::to_string)
        };
        let mut missing = Vec::new();
        let input_fallback = named(input_name).filter(|n| *n != in_dev_name);
        if let Some(n) = &input_fallback {
            missing.push((n.clone(), true));
        }
        if main_dev.is_none() {
            if let Some(n) = named(main_output_name) {
                missing.push((n, false));
            }
        }
        if monitor_enabled && find_output_device(monitor_output_name).is_none() {
            if let Some(n) = named(monitor_output_name) {
                missing.push((n, false));
            }
        }
        *self.missing.lock() = missing;
        let wants_main = main_output_name.is_some_and(|v| !v.is_empty() && v != "none");
        let mon_dev = if monitor_enabled {
            find_output_device(monitor_output_name)
        } else {
            None
        };

        let (mut main_prod, main_out_stream) = if let Some(dev) = main_dev {
            let rb = HeapRb::<f32>::new(rb_cap.max(4096));
            let (prod, cons) = rb.split();
            match build_output_stream(
                &dev,
                cons,
                in_sr,
                Arc::clone(&self.params),
                true,
                Some(Arc::clone(&self.meters)),
            )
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
            match build_output_stream(
                &dev,
                cons,
                in_sr,
                Arc::clone(&self.params),
                false,
                Some(Arc::clone(&self.meters)),
            )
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
        let calibrating = Arc::clone(&self.calibrating);
        let calib_samples = Arc::clone(&self.calib_samples);
        let voice_test_buf = Arc::clone(&self.voice_test_buf);
        let start_instant = self.start_instant;
        meters.sample_rate.store(in_sr, Ordering::Relaxed);
        meters.stream_error.store(false, Ordering::Relaxed);

        let err_meters = Arc::clone(&self.meters);
        let err_fn = move |err: cpal::StreamError| {
            eprintln!("KoraMic input stream error: {err}");
            err_meters.active.store(false, Ordering::Relaxed);
            err_meters.stream_error.store(true, Ordering::Relaxed);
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
                        &calibrating,
                        &calib_samples,
                        &voice_test_buf,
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
                    handle_input_samples(
                        data.iter().map(|&s| s as f32 / 32768.0),
                        in_ch,
                        &mut stereo_scratch,
                        &mut processor,
                        &params,
                        &meters,
                        start_instant,
                        &calibrating,
                        &calib_samples,
                        &voice_test_buf,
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
                    handle_input_samples(
                        data.iter().map(|&s| (s as f32 - 32768.0) / 32768.0),
                        in_ch,
                        &mut stereo_scratch,
                        &mut processor,
                        &params,
                        &meters,
                        start_instant,
                        &calibrating,
                        &calib_samples,
                        &voice_test_buf,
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

        let status = if wants_main && main_out_stream.is_none() {
            "En vivo · Sin salida B".to_string()
        } else if input_fallback.is_some() {
            "En vivo · Otro micrófono".to_string()
        } else if mon_out_stream.is_some() {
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
    calibrating: &AtomicBool,
    calib_samples: &Mutex<Vec<f32>>,
    voice_test_buf: &Mutex<VoiceTestState>,
    main_prod: Option<&mut ringbuf::HeapProd<f32>>,
    mon_prod_slot: &Mutex<Option<ringbuf::HeapProd<f32>>>,
) {
    scratch.clear();
    let ch = in_channels.max(1);
    let mut iter = samples_iter;
    while let Some(first) = iter.next() {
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

    let in_db = linear_to_db(metrics.input_rms);
    let out_db = linear_to_db(metrics.output_rms);
    let block_peak_db = linear_to_db(metrics.output_peak);
    let now_ms = start_instant.elapsed().as_millis() as u32;

    meters.input_db.store(in_db.to_bits(), Ordering::Relaxed);
    meters.output_db.store(out_db.to_bits(), Ordering::Relaxed);

    let decayed = meters.decayed_peak_db(now_ms);
    if block_peak_db >= decayed {
        meters.peak_db.store(block_peak_db.to_bits(), Ordering::Relaxed);
        meters.peak_ts_ms.store(now_ms, Ordering::Relaxed);
    }

    meters
        .gain_reduction_db
        .store(metrics.gain_reduction_db.to_bits(), Ordering::Relaxed);
    meters.gate_open.store(metrics.gate_open, Ordering::Relaxed);
    if metrics.clipped {
        meters.clip_latched.store(true, Ordering::Relaxed);
        meters.clip_ts_ms.store(now_ms, Ordering::Relaxed);
    }

    if calibrating.load(Ordering::Relaxed) {
        if let Some(mut buf) = calib_samples.try_lock() {
            if buf.len() < 4096 {
                buf.push(in_db);
            }
        }
    }

    // Bus B (Korabus) always receives live processed audio uninterrupted
    if let Some(prod) = main_prod {
        let _ = prod.push_slice(scratch);
    }

    let vt_mode = meters.voice_test_mode.load(Ordering::Relaxed);
    match vt_mode {
        1 => {
            // Recording 5s voice test into memory — skip monitor to prevent distracting echo
            if let Some(mut vt) = voice_test_buf.try_lock() {
                let remaining = vt.max_samples.saturating_sub(vt.samples.len());
                let to_copy = remaining.min(scratch.len());
                vt.samples.extend_from_slice(&scratch[..to_copy]);
                let prog = (vt.samples.len() as f32 / vt.max_samples.max(1) as f32).clamp(0.0, 1.0);
                meters.voice_test_progress.store(prog.to_bits(), Ordering::Relaxed);
                if vt.samples.len() >= vt.max_samples {
                    vt.play_pos = 0;
                    meters.voice_test_progress.store((0.0_f32).to_bits(), Ordering::Relaxed);
                    meters.voice_test_mode.store(2, Ordering::SeqCst);
                }
            }
        }
        2 => {
            // Playing back recorded 5s test to Bus A (Monitor) headphones
            if let Some(mut vt) = voice_test_buf.try_lock() {
                let start = vt.play_pos.min(vt.samples.len());
                let end = (start + scratch.len()).min(vt.samples.len());
                if start < end {
                    if let Some(mut guard) = mon_prod_slot.try_lock() {
                        if let Some(prod) = guard.as_mut() {
                            let _ = prod.push_slice(&vt.samples[start..end]);
                        }
                    }
                    vt.play_pos = end;
                    let prog = (vt.play_pos as f32 / vt.samples.len().max(1) as f32).clamp(0.0, 1.0);
                    meters.voice_test_progress.store(prog.to_bits(), Ordering::Relaxed);
                } else {
                    vt.samples.clear();
                    vt.play_pos = 0;
                    meters.voice_test_progress.store((0.0_f32).to_bits(), Ordering::Relaxed);
                    meters.voice_test_mode.store(3, Ordering::SeqCst);
                }
            }
        }
        // Playback finished: stay quiet until the monitor is restored
        3 => {}
        _ => {
            if let Some(mut guard) = mon_prod_slot.try_lock() {
                if let Some(prod) = guard.as_mut() {
                    let _ = prod.push_slice(scratch);
                }
            }
        }
    }
}

fn build_output_stream(
    dev: &cpal::Device,
    mut cons: ringbuf::HeapCons<f32>,
    in_sr: u32,
    params: Arc<AtomicDspParams>,
    is_bus_b: bool,
    err_meters: Option<Arc<AtomicMeters>>,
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

    // Bus volume: converted only when it changes, then smoothed so faders never crackle
    let gain_coeff = 1.0 - (-1.0 / (0.008 * out_sr.max(8000) as f32)).exp();
    let bus_target = move |params: &AtomicDspParams| {
        if !is_bus_b {
            params.bus_a_gain_db.load(Ordering::Relaxed)
        } else if params.bus_b_enabled.load(Ordering::Relaxed) {
            params.bus_b_gain_db.load(Ordering::Relaxed)
        } else {
            f32::NEG_INFINITY.to_bits()
        }
    };
    let mut target_bits = bus_target(&params);
    let mut target_gain = db_to_linear(f32::from_bits(target_bits));
    let mut bus_gain = target_gain;

    let mut pull_stereo_frame = move || -> (f32, f32) {
        let bits = bus_target(&params);
        if bits != target_bits {
            target_bits = bits;
            target_gain = db_to_linear(f32::from_bits(bits));
        }
        bus_gain += (target_gain - bus_gain) * gain_coeff;

        // Trim excess drift if consumer fell behind
        let len = cons.occupied_len();
        if len > max_queued_samples {
            let excess = (len - max_queued_samples / 2) & !1;
            cons.skip(excess);
        }

        if in_sr == out_sr {
            let l_raw = cons.try_pop().unwrap_or(0.0);
            let r_raw = cons.try_pop().unwrap_or(l_raw);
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
        l = (l * bus_gain).clamp(-0.98, 0.98);
        r = (r * bus_gain).clamp(-0.98, 0.98);
        (l, r)
    };

    let err_fn = move |err| {
        eprintln!("KoraMic output stream error: {err}");
        if let Some(ref m) = err_meters {
            m.stream_error.store(true, Ordering::Relaxed);
        }
    };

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
