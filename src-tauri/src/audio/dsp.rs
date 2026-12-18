//! Real-time, allocation-free voice DSP chain for KoraMic.

use std::f32::consts::PI;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use nnnoiseless::DenoiseState;
use serde::{Deserialize, Serialize};

/// Second-order IIR Biquad filter (Direct Form II Transposed).
#[derive(Debug, Clone, Copy)]
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    pub fn identity() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }

    pub fn set_highpass(&mut self, sample_rate: f32, freq: f32, q: f32) {
        let sr = sample_rate.max(8000.0);
        let w0 = 2.0 * PI * (freq.clamp(20.0, sr * 0.45) / sr);
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / (2.0 * q.max(0.1));
        let a0 = 1.0 + alpha;
        self.b0 = ((1.0 + cos_w0) * 0.5) / a0;
        self.b1 = (-(1.0 + cos_w0)) / a0;
        self.b2 = ((1.0 + cos_w0) * 0.5) / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    pub fn set_bandpass(&mut self, sample_rate: f32, freq: f32, q: f32) {
        let sr = sample_rate.max(8000.0);
        let w0 = 2.0 * PI * (freq.clamp(40.0, sr * 0.45) / sr);
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / (2.0 * q.max(0.1));
        let a0 = 1.0 + alpha;
        self.b0 = alpha / a0;
        self.b1 = 0.0;
        self.b2 = -alpha / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    pub fn set_low_shelf(&mut self, sample_rate: f32, freq: f32, gain_db: f32) {
        if gain_db.abs() < 0.01 {
            self.b0 = 1.0;
            self.b1 = 0.0;
            self.b2 = 0.0;
            self.a1 = 0.0;
            self.a2 = 0.0;
            return;
        }
        let sr = sample_rate.max(8000.0);
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * (freq.clamp(20.0, sr * 0.45) / sr);
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * (sin_w0 / 2.0) * 2.0_f32.sqrt();
        let a0 = (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        self.b0 = (a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha)) / a0;
        self.b1 = (2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0)) / a0;
        self.b2 = (a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha)) / a0;
        self.a1 = (-2.0 * ((a - 1.0) + (a + 1.0) * cos_w0)) / a0;
        self.a2 = ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha) / a0;
    }

    pub fn set_high_shelf(&mut self, sample_rate: f32, freq: f32, gain_db: f32) {
        if gain_db.abs() < 0.01 {
            self.b0 = 1.0;
            self.b1 = 0.0;
            self.b2 = 0.0;
            self.a1 = 0.0;
            self.a2 = 0.0;
            return;
        }
        let sr = sample_rate.max(8000.0);
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * (freq.clamp(100.0, sr * 0.45) / sr);
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * (sin_w0 / 2.0) * 2.0_f32.sqrt();
        let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        self.b0 = (a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha)) / a0;
        self.b1 = (-2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0)) / a0;
        self.b2 = (a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha)) / a0;
        self.a1 = (2.0 * ((a - 1.0) - (a + 1.0) * cos_w0)) / a0;
        self.a2 = ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha) / a0;
    }

    pub fn set_peaking(&mut self, sample_rate: f32, freq: f32, q: f32, gain_db: f32) {
        if gain_db.abs() < 0.01 {
            self.b0 = 1.0;
            self.b1 = 0.0;
            self.b2 = 0.0;
            self.a1 = 0.0;
            self.a2 = 0.0;
            return;
        }
        let sr = sample_rate.max(8000.0);
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * (freq.clamp(40.0, sr * 0.45) / sr);
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / (2.0 * q.max(0.1));
        let a0 = 1.0 + alpha / a;
        self.b0 = (1.0 + alpha * a) / a0;
        self.b1 = (-2.0 * cos_w0) / a0;
        self.b2 = (1.0 - alpha * a) / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha / a) / a0;
    }
}

fn default_true() -> bool {
    true
}

fn default_gate_release_ms() -> f32 {
    260.0
}

fn default_rnnoise_amount() -> f32 {
    0.85
}

/// Compact mono Freeverb-style studio room reverb (zero per-block allocations).
struct CompactReverb {
    combs: [Vec<f32>; 4],
    comb_idx: [usize; 4],
    comb_lp: [f32; 4],
    allpasses: [Vec<f32>; 2],
    ap_idx: [usize; 2],
}

impl CompactReverb {
    fn new(sample_rate: f32) -> Self {
        let scale = (sample_rate / 48000.0).clamp(0.25, 2.0);
        let mk = |n: usize| vec![0.0_f32; ((n as f32 * scale) as usize).max(16)];
        Self {
            combs: [mk(1557), mk(1617), mk(1491), mk(1422)],
            comb_idx: [0; 4],
            comb_lp: [0.0; 4],
            allpasses: [mk(556), mk(441)],
            ap_idx: [0; 2],
        }
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let feedback = 0.78_f32;
        let damp = 0.30_f32;
        let mut acc = 0.0_f32;
        for i in 0..4 {
            let buf = &mut self.combs[i];
            let idx = self.comb_idx[i];
            let delayed = buf[idx];
            self.comb_lp[i] = delayed * (1.0 - damp) + self.comb_lp[i] * damp;
            buf[idx] = input + self.comb_lp[i] * feedback;
            self.comb_idx[i] = (idx + 1) % buf.len();
            acc += delayed;
        }
        let mut out = acc * 0.25;
        for i in 0..2 {
            let buf = &mut self.allpasses[i];
            let idx = self.ap_idx[i];
            let buf_out = buf[idx];
            buf[idx] = out + buf_out * 0.5;
            self.ap_idx[i] = (idx + 1) % buf.len();
            out = buf_out - out;
        }
        out
    }
}

/// Low-latency dual-tap Hann-windowed pitch shifter (-6 to +6 semitones).
struct GranularPitchShifter {
    buf: Vec<f32>,
    write_pos: usize,
    phase: f32,
}

impl GranularPitchShifter {
    fn new() -> Self {
        Self {
            buf: vec![0.0; 2048],
            write_pos: 0,
            phase: 0.0,
        }
    }

    #[inline]
    fn read_linear(&self, delay: f32) -> f32 {
        let len = self.buf.len() as f32;
        let mut pos = (self.write_pos as f32) - delay;
        while pos < 0.0 {
            pos += len;
        }
        let idx0 = (pos as usize) % self.buf.len();
        let idx1 = (idx0 + 1) % self.buf.len();
        let frac = pos - pos.floor();
        self.buf[idx0] * (1.0 - frac) + self.buf[idx1] * frac
    }

    #[inline]
    fn process(&mut self, input: f32, semitones: f32) -> f32 {
        let ratio = 2.0_f32.powf(semitones.clamp(-6.0, 6.0) / 12.0);
        let window = 960.0_f32;
        self.buf[self.write_pos] = input;

        let d1 = self.phase * window + 16.0;
        let phase2 = (self.phase + 0.5).fract();
        let d2 = phase2 * window + 16.0;

        let w1 = 0.5 * (1.0 - (2.0 * PI * self.phase).cos());
        let w2 = 0.5 * (1.0 - (2.0 * PI * phase2).cos());
        let out = self.read_linear(d1) * w1 + self.read_linear(d2) * w2;

        let step = (1.0 - ratio) / window;
        self.phase = (self.phase + step).rem_euclid(1.0);
        self.write_pos = (self.write_pos + 1) % self.buf.len();
        out
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DspParams {
    pub muted: bool,
    pub mono: bool,
    pub low_cut: bool,
    pub gain_db: f32,
    pub gate_enabled: bool,
    pub gate_threshold_db: f32,
    #[serde(default = "default_gate_release_ms")]
    pub gate_release_ms: f32,
    pub tone_x: f32,
    pub tone_y: f32,
    #[serde(default)]
    pub eq_bass_db: f32,
    #[serde(default)]
    pub eq_mid_db: f32,
    #[serde(default)]
    pub eq_high_db: f32,
    pub comp_amount: f32,
    pub drive_amount: f32,
    pub bass_body: f32,
    pub radio_mode: bool,
    pub limiter_enabled: bool,
    #[serde(default)]
    pub rnnoise_enabled: bool,
    #[serde(default = "default_rnnoise_amount")]
    pub rnnoise_amount: f32,
    #[serde(default)]
    pub deesser_amount: f32,
    #[serde(default)]
    pub pitch_semitones: f32,
    #[serde(default)]
    pub reverb_amount: f32,
    #[serde(default = "default_true")]
    pub bus_b_enabled: bool,
    #[serde(default)]
    pub bus_a_gain_db: f32,
    #[serde(default)]
    pub bus_b_gain_db: f32,
}

impl Default for DspParams {
    fn default() -> Self {
        Self {
            muted: false,
            mono: true,
            low_cut: true,
            gain_db: -1.1,
            gate_enabled: true,
            gate_threshold_db: -48.0,
            gate_release_ms: 260.0,
            tone_x: -0.28,
            tone_y: 0.22,
            eq_bass_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_db: 0.0,
            comp_amount: 0.40,
            drive_amount: 0.08,
            bass_body: 0.12,
            radio_mode: false,
            limiter_enabled: true,
            rnnoise_enabled: false,
            rnnoise_amount: 0.85,
            deesser_amount: 0.0,
            pitch_semitones: 0.0,
            reverb_amount: 0.0,
            bus_b_enabled: true,
            bus_a_gain_db: 0.0,
            bus_b_gain_db: 0.0,
        }
    }
}

/// Lock-free atomic parameter store read by the real-time audio threads.
pub struct AtomicDspParams {
    pub muted: AtomicBool,
    pub mono: AtomicBool,
    pub low_cut: AtomicBool,
    pub gain_db: AtomicU32,
    pub gate_enabled: AtomicBool,
    pub gate_threshold_db: AtomicU32,
    pub gate_release_ms: AtomicU32,
    pub tone_x: AtomicU32,
    pub tone_y: AtomicU32,
    pub eq_bass_db: AtomicU32,
    pub eq_mid_db: AtomicU32,
    pub eq_high_db: AtomicU32,
    pub comp_amount: AtomicU32,
    pub drive_amount: AtomicU32,
    pub bass_body: AtomicU32,
    pub radio_mode: AtomicBool,
    pub limiter_enabled: AtomicBool,
    pub rnnoise_enabled: AtomicBool,
    pub rnnoise_amount: AtomicU32,
    pub deesser_amount: AtomicU32,
    pub pitch_semitones: AtomicU32,
    pub reverb_amount: AtomicU32,
    pub bus_b_enabled: AtomicBool,
    pub bus_a_gain_db: AtomicU32,
    pub bus_b_gain_db: AtomicU32,
}

impl AtomicDspParams {
    pub fn from_params(p: &DspParams) -> Self {
        Self {
            muted: AtomicBool::new(p.muted),
            mono: AtomicBool::new(p.mono),
            low_cut: AtomicBool::new(p.low_cut),
            gain_db: AtomicU32::new(p.gain_db.to_bits()),
            gate_enabled: AtomicBool::new(p.gate_enabled),
            gate_threshold_db: AtomicU32::new(p.gate_threshold_db.to_bits()),
            gate_release_ms: AtomicU32::new(p.gate_release_ms.to_bits()),
            tone_x: AtomicU32::new(p.tone_x.to_bits()),
            tone_y: AtomicU32::new(p.tone_y.to_bits()),
            eq_bass_db: AtomicU32::new(p.eq_bass_db.to_bits()),
            eq_mid_db: AtomicU32::new(p.eq_mid_db.to_bits()),
            eq_high_db: AtomicU32::new(p.eq_high_db.to_bits()),
            comp_amount: AtomicU32::new(p.comp_amount.to_bits()),
            drive_amount: AtomicU32::new(p.drive_amount.to_bits()),
            bass_body: AtomicU32::new(p.bass_body.to_bits()),
            radio_mode: AtomicBool::new(p.radio_mode),
            limiter_enabled: AtomicBool::new(p.limiter_enabled),
            rnnoise_enabled: AtomicBool::new(p.rnnoise_enabled),
            rnnoise_amount: AtomicU32::new(p.rnnoise_amount.to_bits()),
            deesser_amount: AtomicU32::new(p.deesser_amount.to_bits()),
            pitch_semitones: AtomicU32::new(p.pitch_semitones.to_bits()),
            reverb_amount: AtomicU32::new(p.reverb_amount.to_bits()),
            bus_b_enabled: AtomicBool::new(p.bus_b_enabled),
            bus_a_gain_db: AtomicU32::new(p.bus_a_gain_db.to_bits()),
            bus_b_gain_db: AtomicU32::new(p.bus_b_gain_db.to_bits()),
        }
    }

    pub fn update(&self, p: &DspParams) {
        self.muted.store(p.muted, Ordering::Relaxed);
        self.mono.store(p.mono, Ordering::Relaxed);
        self.low_cut.store(p.low_cut, Ordering::Relaxed);
        self.gain_db.store(p.gain_db.clamp(-24.0, 24.0).to_bits(), Ordering::Relaxed);
        self.gate_enabled.store(p.gate_enabled, Ordering::Relaxed);
        self.gate_threshold_db.store(p.gate_threshold_db.clamp(-70.0, -18.0).to_bits(), Ordering::Relaxed);
        self.gate_release_ms.store(p.gate_release_ms.clamp(40.0, 1200.0).to_bits(), Ordering::Relaxed);
        self.tone_x.store(p.tone_x.clamp(-1.0, 1.0).to_bits(), Ordering::Relaxed);
        self.tone_y.store(p.tone_y.clamp(-1.0, 1.0).to_bits(), Ordering::Relaxed);
        self.eq_bass_db.store(p.eq_bass_db.clamp(-18.0, 18.0).to_bits(), Ordering::Relaxed);
        self.eq_mid_db.store(p.eq_mid_db.clamp(-18.0, 18.0).to_bits(), Ordering::Relaxed);
        self.eq_high_db.store(p.eq_high_db.clamp(-18.0, 18.0).to_bits(), Ordering::Relaxed);
        self.comp_amount.store(p.comp_amount.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.drive_amount.store(p.drive_amount.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.bass_body.store(p.bass_body.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.radio_mode.store(p.radio_mode, Ordering::Relaxed);
        self.limiter_enabled.store(p.limiter_enabled, Ordering::Relaxed);
        self.rnnoise_enabled.store(p.rnnoise_enabled, Ordering::Relaxed);
        self.rnnoise_amount.store(p.rnnoise_amount.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.deesser_amount.store(p.deesser_amount.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.pitch_semitones.store(p.pitch_semitones.clamp(-6.0, 6.0).to_bits(), Ordering::Relaxed);
        self.reverb_amount.store(p.reverb_amount.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.bus_b_enabled.store(p.bus_b_enabled, Ordering::Relaxed);
        self.bus_a_gain_db.store(p.bus_a_gain_db.clamp(-24.0, 12.0).to_bits(), Ordering::Relaxed);
        self.bus_b_gain_db.store(p.bus_b_gain_db.clamp(-24.0, 12.0).to_bits(), Ordering::Relaxed);
    }

    pub fn snapshot(&self) -> DspParams {
        DspParams {
            muted: self.muted.load(Ordering::Relaxed),
            mono: self.mono.load(Ordering::Relaxed),
            low_cut: self.low_cut.load(Ordering::Relaxed),
            gain_db: f32::from_bits(self.gain_db.load(Ordering::Relaxed)),
            gate_enabled: self.gate_enabled.load(Ordering::Relaxed),
            gate_threshold_db: f32::from_bits(self.gate_threshold_db.load(Ordering::Relaxed)),
            gate_release_ms: f32::from_bits(self.gate_release_ms.load(Ordering::Relaxed)),
            tone_x: f32::from_bits(self.tone_x.load(Ordering::Relaxed)),
            tone_y: f32::from_bits(self.tone_y.load(Ordering::Relaxed)),
            eq_bass_db: f32::from_bits(self.eq_bass_db.load(Ordering::Relaxed)),
            eq_mid_db: f32::from_bits(self.eq_mid_db.load(Ordering::Relaxed)),
            eq_high_db: f32::from_bits(self.eq_high_db.load(Ordering::Relaxed)),
            comp_amount: f32::from_bits(self.comp_amount.load(Ordering::Relaxed)),
            drive_amount: f32::from_bits(self.drive_amount.load(Ordering::Relaxed)),
            bass_body: f32::from_bits(self.bass_body.load(Ordering::Relaxed)),
            radio_mode: self.radio_mode.load(Ordering::Relaxed),
            limiter_enabled: self.limiter_enabled.load(Ordering::Relaxed),
            rnnoise_enabled: self.rnnoise_enabled.load(Ordering::Relaxed),
            rnnoise_amount: f32::from_bits(self.rnnoise_amount.load(Ordering::Relaxed)),
            deesser_amount: f32::from_bits(self.deesser_amount.load(Ordering::Relaxed)),
            pitch_semitones: f32::from_bits(self.pitch_semitones.load(Ordering::Relaxed)),
            reverb_amount: f32::from_bits(self.reverb_amount.load(Ordering::Relaxed)),
            bus_b_enabled: self.bus_b_enabled.load(Ordering::Relaxed),
            bus_a_gain_db: f32::from_bits(self.bus_a_gain_db.load(Ordering::Relaxed)),
            bus_b_gain_db: f32::from_bits(self.bus_b_gain_db.load(Ordering::Relaxed)),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BlockMetrics {
    pub input_rms: f32,
    pub output_rms: f32,
    pub output_peak: f32,
    pub gain_reduction_db: f32,
    pub gate_open: bool,
    pub clipped: bool,
}

#[inline]
pub fn db_to_linear(db: f32) -> f32 {
    10.0_f32.powf(db / 20.0)
}

#[inline]
pub fn linear_to_db(lin: f32) -> f32 {
    if lin <= 1e-6 {
        -96.0
    } else {
        (20.0 * lin.log10()).clamp(-96.0, 12.0)
    }
}

/// Real-time stereo voice processor owned exclusively by the audio capture callback.
pub struct VoiceProcessor {
    sample_rate: f32,
    smooth_gain: f32,
    gate_env: f32,
    gate_gain: f32,
    gate_open: bool,
    gate_hold_samples: u32,
    comp_env: f32,
    hpf: [Biquad; 2],
    low_shelf: [Biquad; 2],
    presence: [Biquad; 2],
    high_shelf: [Biquad; 2],
    eq_bass: [Biquad; 2],
    eq_mid: [Biquad; 2],
    eq_high: [Biquad; 2],
    sub_body: [Biquad; 2],
    radio_bp: [Biquad; 2],
    last_tone_x: f32,
    last_tone_y: f32,
    last_eq: [f32; 3],
    last_bass_body: f32,
    // Neural noise suppression (RNNoise / nnnoiseless, 48 kHz mono, 480-sample frames)
    denoiser: Box<DenoiseState<'static>>,
    rnnoise_in: [f32; DenoiseState::FRAME_SIZE],
    rnnoise_out: [f32; DenoiseState::FRAME_SIZE],
    rnnoise_pos: usize,
    rnnoise_read_pos: usize,
    rnnoise_ready: bool,
    // v0.7.0 Advanced Lab: De-Esser, Pitch Shifter, Room Reverb
    deesser_bp: Biquad,
    deesser_env: f32,
    pitch_shifter: GranularPitchShifter,
    reverb: CompactReverb,
}

impl VoiceProcessor {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8000.0);
        let mut proc = Self {
            sample_rate: sr,
            smooth_gain: 1.0,
            gate_env: 0.0,
            gate_gain: 1.0,
            gate_open: true,
            gate_hold_samples: 0,
            comp_env: 0.0,
            hpf: [Biquad::identity(); 2],
            low_shelf: [Biquad::identity(); 2],
            presence: [Biquad::identity(); 2],
            high_shelf: [Biquad::identity(); 2],
            eq_bass: [Biquad::identity(); 2],
            eq_mid: [Biquad::identity(); 2],
            eq_high: [Biquad::identity(); 2],
            sub_body: [Biquad::identity(); 2],
            radio_bp: [Biquad::identity(); 2],
            last_tone_x: f32::NEG_INFINITY,
            last_tone_y: f32::NEG_INFINITY,
            last_eq: [f32::NEG_INFINITY; 3],
            last_bass_body: f32::NEG_INFINITY,
            denoiser: DenoiseState::new(),
            rnnoise_in: [0.0; DenoiseState::FRAME_SIZE],
            rnnoise_out: [0.0; DenoiseState::FRAME_SIZE],
            rnnoise_pos: 0,
            rnnoise_read_pos: 0,
            rnnoise_ready: false,
            deesser_bp: Biquad::identity(),
            deesser_env: 0.0,
            pitch_shifter: GranularPitchShifter::new(),
            reverb: CompactReverb::new(sr),
        };
        proc.deesser_bp.set_bandpass(sr, 6200.0, 1.5);
        for ch in 0..2 {
            proc.hpf[ch].set_highpass(sr, 80.0, 0.707);
            proc.radio_bp[ch].set_bandpass(sr, 1250.0, 0.95);
        }
        proc.update_filters(&DspParams::default());
        proc
    }

    fn update_filters(&mut self, p: &DspParams) {
        if !self.last_tone_x.is_finite()
            || !self.last_tone_y.is_finite()
            || (p.tone_x - self.last_tone_x).abs() > 0.001
            || (p.tone_y - self.last_tone_y).abs() > 0.001
        {
            // Expressive Voicemeeter-inspired vocal color sculpting:
            // X: -1 (Cálido / deep warm bass) <-> +1 (Brillo / crisp bright air)
            // Y: -1 (Suave / relaxed mellow)  <-> +1 (Presencia / bold forward voice)
            let low_db = (-p.tone_x * 14.5) + (p.tone_y * 2.5);
            let pres_db = (p.tone_y * 13.0) + (p.tone_x * 2.0);
            let high_db = (p.tone_x * 14.5) + (p.tone_y * 4.0);
            for ch in 0..2 {
                self.low_shelf[ch].set_low_shelf(self.sample_rate, 220.0, low_db);
                self.presence[ch].set_peaking(self.sample_rate, 2400.0, 0.75, pres_db);
                self.high_shelf[ch].set_high_shelf(self.sample_rate, 4400.0, high_db);
            }
            self.last_tone_x = p.tone_x;
            self.last_tone_y = p.tone_y;
        }

        if !self.last_eq[0].is_finite() || (p.eq_bass_db - self.last_eq[0]).abs() > 0.01 {
            for ch in 0..2 {
                self.eq_bass[ch].set_low_shelf(self.sample_rate, 165.0, p.eq_bass_db);
            }
            self.last_eq[0] = p.eq_bass_db;
        }
        if !self.last_eq[1].is_finite() || (p.eq_mid_db - self.last_eq[1]).abs() > 0.01 {
            for ch in 0..2 {
                self.eq_mid[ch].set_peaking(self.sample_rate, 1150.0, 0.85, p.eq_mid_db);
            }
            self.last_eq[1] = p.eq_mid_db;
        }
        if !self.last_eq[2].is_finite() || (p.eq_high_db - self.last_eq[2]).abs() > 0.01 {
            for ch in 0..2 {
                self.eq_high[ch].set_high_shelf(self.sample_rate, 4800.0, p.eq_high_db);
            }
            self.last_eq[2] = p.eq_high_db;
        }

        if !self.last_bass_body.is_finite() || (p.bass_body - self.last_bass_body).abs() > 0.001 {
            let sub_db = p.bass_body.clamp(0.0, 1.0) * 14.0;
            for ch in 0..2 {
                self.sub_body[ch].set_low_shelf(self.sample_rate, 115.0, sub_db);
            }
            self.last_bass_body = p.bass_body;
        }
    }

    pub fn process_stereo_block(&mut self, samples: &mut [f32], params: &DspParams) -> BlockMetrics {
        self.update_filters(params);

        let target_gain = if params.muted { 0.0 } else { db_to_linear(params.gain_db) };
        let gain_coeff = 1.0 - (-1.0 / (0.006 * self.sample_rate)).exp();

        let gate_open_thresh = db_to_linear(params.gate_threshold_db);
        let gate_close_thresh = db_to_linear(params.gate_threshold_db - 4.0);
        let release_ms = params.gate_release_ms.clamp(40.0, 1200.0);
        let hold_total_samples = ((release_ms * 0.25).clamp(15.0, 220.0) * 0.001 * self.sample_rate) as u32;
        let gate_env_att = 1.0 - (-1.0 / (0.002 * self.sample_rate)).exp();
        let gate_env_rel = 1.0 - (-1.0 / (0.012 * self.sample_rate)).exp();
        let gate_gain_att = 1.0 - (-1.0 / (0.004 * self.sample_rate)).exp();
        let gate_gain_rel = 1.0 - (-1.0 / ((release_ms * 0.001) * self.sample_rate)).exp();

        let comp_amt = params.comp_amount.clamp(0.0, 1.0);
        let comp_thresh_db = -8.0 - comp_amt * 20.0;
        let comp_ratio = 1.0 + comp_amt * 3.5;
        let comp_makeup = db_to_linear(comp_amt * 4.5);
        let comp_att = 1.0 - (-1.0 / (0.008 * self.sample_rate)).exp();
        let comp_rel = 1.0 - (-1.0 / (0.095 * self.sample_rate)).exp();

        let drive = params.drive_amount.clamp(0.0, 1.0);

        let mut in_sq_sum = 0.0_f32;
        let mut out_sq_sum = 0.0_f32;
        let mut out_peak = 0.0_f32;
        let mut clipped = false;
        let mut max_gr_db = 0.0_f32;

        let frames = samples.len() / 2;
        for frame in 0..frames {
            let idx = frame * 2;
            let raw_l = samples[idx];
            let raw_r = samples[idx + 1];

            let mono_in = 0.5 * (raw_l + raw_r);
            in_sq_sum += mono_in * mono_in;

            let (mut l, mut r) = if params.mono { (mono_in, mono_in) } else { (raw_l, raw_r) };

            if params.low_cut {
                l = self.hpf[0].process(l);
                r = self.hpf[1].process(r);
            }

            // Neural noise suppression (RNNoise / nnnoiseless at 48 kHz)
            if params.rnnoise_enabled && (self.sample_rate - 48000.0).abs() < 100.0 && !params.muted {
                let wet = params.rnnoise_amount.clamp(0.0, 1.0);
                let dry_mono = 0.5 * (l + r);
                self.rnnoise_in[self.rnnoise_pos] = (dry_mono * 32768.0).clamp(-32768.0, 32767.0);
                self.rnnoise_pos += 1;

                let clean = if self.rnnoise_ready {
                    let s = self.rnnoise_out[self.rnnoise_read_pos] / 32768.0;
                    self.rnnoise_read_pos += 1;
                    if self.rnnoise_read_pos >= DenoiseState::FRAME_SIZE {
                        self.rnnoise_read_pos = 0;
                    }
                    s
                } else {
                    dry_mono
                };

                if self.rnnoise_pos >= DenoiseState::FRAME_SIZE {
                    self.rnnoise_pos = 0;
                    self.denoiser
                        .process_frame(&mut self.rnnoise_out, &self.rnnoise_in);
                    self.rnnoise_read_pos = 0;
                    self.rnnoise_ready = true;
                }

                let mixed = dry_mono * (1.0 - wet) + clean * wet;
                l = mixed;
                r = mixed;
            } else if self.rnnoise_ready || self.rnnoise_pos > 0 {
                self.rnnoise_pos = 0;
                self.rnnoise_read_pos = 0;
                self.rnnoise_ready = false;
            }

            self.smooth_gain += (target_gain - self.smooth_gain) * gain_coeff;
            l *= self.smooth_gain;
            r *= self.smooth_gain;

            let abs_level = l.abs().max(r.abs());
            let env_c = if abs_level > self.gate_env { gate_env_att } else { gate_env_rel };
            self.gate_env += (abs_level - self.gate_env) * env_c;

            if params.gate_enabled && !params.muted {
                if self.gate_env > gate_open_thresh {
                    self.gate_open = true;
                    self.gate_hold_samples = hold_total_samples;
                } else if self.gate_open && self.gate_env < gate_close_thresh {
                    if self.gate_hold_samples > 0 {
                        self.gate_hold_samples -= 1;
                    } else {
                        self.gate_open = false;
                    }
                }
                let target_g = if self.gate_open { 1.0 } else { 0.02 };
                let g_c = if target_g > self.gate_gain { gate_gain_att } else { gate_gain_rel };
                self.gate_gain += (target_g - self.gate_gain) * g_c;
                l *= self.gate_gain;
                r *= self.gate_gain;
            } else {
                self.gate_open = !params.muted;
                self.gate_hold_samples = 0;
                self.gate_gain = 1.0;
            }

            // Tone pad + 3-band Console EQ + Sub-body
            l = self.low_shelf[0].process(l);
            l = self.presence[0].process(l);
            l = self.high_shelf[0].process(l);
            l = self.eq_bass[0].process(l);
            l = self.eq_mid[0].process(l);
            l = self.eq_high[0].process(l);
            l = self.sub_body[0].process(l);

            if params.mono {
                r = l;
            } else {
                r = self.low_shelf[1].process(r);
                r = self.presence[1].process(r);
                r = self.high_shelf[1].process(r);
                r = self.eq_bass[1].process(r);
                r = self.eq_mid[1].process(r);
                r = self.eq_high[1].process(r);
                r = self.sub_body[1].process(r);
            }

            if comp_amt > 0.01 {
                let comp_in = l.abs().max(r.abs());
                let c_coeff = if comp_in > self.comp_env { comp_att } else { comp_rel };
                self.comp_env += (comp_in - self.comp_env) * c_coeff;
                let env_db = linear_to_db(self.comp_env);
                let mut gr_db = 0.0_f32;
                if env_db > comp_thresh_db {
                    let over = env_db - comp_thresh_db;
                    gr_db = over - (over / comp_ratio);
                }
                max_gr_db = max_gr_db.max(gr_db);
                let comp_gain = db_to_linear(-gr_db) * comp_makeup;
                l *= comp_gain;
                r *= comp_gain;
            }

            if drive > 0.01 {
                let k = 1.0 + drive * 7.5;
                let norm = k.tanh();
                l = (l * k + 0.08 * drive * l * l).tanh() / norm;
                r = if params.mono {
                    l
                } else {
                    (r * k + 0.08 * drive * r * r).tanh() / norm
                };
            }

            if params.radio_mode {
                l = self.radio_bp[0].process(l) * 1.45;
                r = if params.mono { l } else { self.radio_bp[1].process(r) * 1.45 };
            }

            // De-Esser (tames harsh sibilance around 6.2 kHz)
            let deess = params.deesser_amount.clamp(0.0, 1.0);
            if deess > 0.01 {
                let mid = 0.5 * (l + r);
                let sib = self.deesser_bp.process(mid).abs();
                let att = 1.0 - (-1.0 / (0.002 * self.sample_rate)).exp();
                let rel = 1.0 - (-1.0 / (0.045 * self.sample_rate)).exp();
                let c = if sib > self.deesser_env { att } else { rel };
                self.deesser_env += (sib - self.deesser_env) * c;
                let thresh = 0.06 - deess * 0.04;
                if self.deesser_env > thresh {
                    let excess = (self.deesser_env - thresh) / thresh.max(0.01);
                    let duck = 1.0 / (1.0 + excess * deess * 2.5);
                    l *= duck;
                    r *= duck;
                }
            }

            // Real-time Pitch Shifter (-6 to +6 semitones)
            if params.pitch_semitones.abs() > 0.05 {
                let mono_p = 0.5 * (l + r);
                let shifted = self.pitch_shifter.process(mono_p, params.pitch_semitones);
                l = shifted;
                r = shifted;
            }

            // Compact Studio Room Reverb (0 to 100%)
            let rev = params.reverb_amount.clamp(0.0, 1.0);
            if rev > 0.01 {
                let wet_sig = self.reverb.process(0.5 * (l + r));
                let mix = rev * 0.55;
                l = l * (1.0 - mix * 0.4) + wet_sig * mix;
                r = r * (1.0 - mix * 0.4) + wet_sig * mix;
            }

            let pre_peak = l.abs().max(r.abs());
            if pre_peak > 0.89 {
                clipped = true;
            }
            if params.limiter_enabled {
                let ceiling = 0.944_f32;
                if l.abs() > ceiling {
                    l = l.signum()
                        * (ceiling + (1.0 - ceiling) * ((l.abs() - ceiling) / 2.0).tanh())
                            .min(0.96);
                }
                if r.abs() > ceiling {
                    r = r.signum()
                        * (ceiling + (1.0 - ceiling) * ((r.abs() - ceiling) / 2.0).tanh())
                            .min(0.96);
                }
            }

            samples[idx] = l;
            samples[idx + 1] = r;

            let post_abs = l.abs().max(r.abs());
            out_peak = out_peak.max(post_abs);
            out_sq_sum += 0.5 * (l * l + r * r);
        }

        let n = frames.max(1) as f32;
        BlockMetrics {
            input_rms: (in_sq_sum / n).sqrt(),
            output_rms: (out_sq_sum / n).sqrt(),
            output_peak: out_peak,
            gain_reduction_db: max_gr_db,
            gate_open: self.gate_open,
            clipped,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mute_produces_exact_silence() {
        let mut proc = VoiceProcessor::new(48000.0);
        let params = DspParams { muted: true, ..Default::default() };
        let mut buf = vec![0.45_f32; 2048];
        proc.process_stereo_block(&mut buf, &params);
        let mut buf2 = vec![0.45_f32; 2048];
        let m = proc.process_stereo_block(&mut buf2, &params);
        assert!(m.output_peak < 1e-4, "Expected silence, got peak {}", m.output_peak);
    }

    #[test]
    fn limiter_prevents_clipping_above_zero_dbfs() {
        let mut proc = VoiceProcessor::new(48000.0);
        let params = DspParams {
            muted: false,
            low_cut: false,
            gate_enabled: false,
            comp_amount: 0.0,
            drive_amount: 0.0,
            bass_body: 0.0,
            tone_x: 0.0,
            tone_y: 0.0,
            eq_bass_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_db: 0.0,
            gain_db: 18.0,
            limiter_enabled: true,
            ..Default::default()
        };
        let mut buf = vec![0.5_f32; 4096];
        let m = proc.process_stereo_block(&mut buf, &params);
        assert!(m.output_peak <= 0.96, "Limiter exceeded ceiling: {}", m.output_peak);
        assert!(m.clipped, "Expected pre-limiter clip indicator to trigger");
    }

    #[test]
    fn noise_gate_attenuates_quiet_noise_and_passes_voice() {
        let mut proc = VoiceProcessor::new(48000.0);
        let params = DspParams {
            muted: false,
            mono: true,
            low_cut: false,
            gain_db: 0.0,
            gate_enabled: true,
            gate_threshold_db: -35.0,
            gate_release_ms: 80.0,
            tone_x: 0.0,
            tone_y: 0.0,
            eq_bass_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_db: 0.0,
            comp_amount: 0.0,
            drive_amount: 0.0,
            bass_body: 0.0,
            radio_mode: false,
            limiter_enabled: true,
            rnnoise_enabled: false,
            rnnoise_amount: 0.85,
            deesser_amount: 0.0,
            pitch_semitones: 0.0,
            reverb_amount: 0.0,
            bus_b_enabled: true,
            bus_a_gain_db: 0.0,
            bus_b_gain_db: 0.0,
        };
        let mut quiet_warmup = vec![0.001_f32; 32768];
        proc.process_stereo_block(&mut quiet_warmup, &params);
        let mut quiet = vec![0.001_f32; 4096];
        let m_quiet = proc.process_stereo_block(&mut quiet, &params);
        assert!(!m_quiet.gate_open);
        assert!(m_quiet.output_rms < 0.0001);

        let mut loud = vec![0.158_f32; 4096];
        let m_loud = proc.process_stereo_block(&mut loud, &params);
        assert!(m_loud.gate_open);
        assert!(m_loud.output_rms > 0.10);
    }

    #[test]
    fn eq_and_tone_pad_sweep_is_numerically_stable() {
        let mut proc = VoiceProcessor::new(48000.0);
        let mut buf = vec![0.0_f32; 1024];
        for i in 0..512 {
            let s = (2.0 * PI * 220.0 * (i as f32) / 48000.0).sin() * 0.25;
            buf[i * 2] = s;
            buf[i * 2 + 1] = s;
        }
        for tx in [-1.0_f32, 0.0, 1.0] {
            for eq in [-9.0_f32, 0.0, 9.0] {
                let params = DspParams {
                    tone_x: tx,
                    tone_y: -tx,
                    eq_bass_db: eq,
                    eq_mid_db: -eq * 0.5,
                    eq_high_db: eq * 0.5,
                    bass_body: 0.5,
                    drive_amount: 0.4,
                    ..Default::default()
                };
                let mut block = buf.clone();
                let m = proc.process_stereo_block(&mut block, &params);
                assert!(m.output_rms.is_finite());
                assert!(block.iter().all(|v| v.is_finite()));
            }
        }
    }

    #[test]
    fn eq_and_tone_pad_actually_boost_and_cut_frequencies() {
        let make_sine = |freq: f32| -> Vec<f32> {
            let mut v = vec![0.0_f32; 8192];
            for i in 0..4096 {
                let s = (2.0 * PI * freq * (i as f32) / 48000.0).sin() * 0.08;
                v[i * 2] = s;
                v[i * 2 + 1] = s;
            }
            v
        };

        let base = DspParams {
            muted: false,
            mono: true,
            low_cut: false,
            gain_db: 0.0,
            gate_enabled: false,
            gate_threshold_db: -60.0,
            gate_release_ms: 260.0,
            tone_x: 0.0,
            tone_y: 0.0,
            eq_bass_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_db: 0.0,
            comp_amount: 0.0,
            drive_amount: 0.0,
            bass_body: 0.0,
            radio_mode: false,
            limiter_enabled: false,
            rnnoise_enabled: false,
            rnnoise_amount: 0.85,
            deesser_amount: 0.0,
            pitch_semitones: 0.0,
            reverb_amount: 0.0,
            bus_b_enabled: true,
            bus_a_gain_db: 0.0,
            bus_b_gain_db: 0.0,
        };

        // 1. Verify 3-band EQ Bass (+12 dB at 100 Hz) measurably boosts bass
        let mut p_flat = VoiceProcessor::new(48000.0);
        let mut s_flat = make_sine(100.0);
        let rms_flat = p_flat.process_stereo_block(&mut s_flat, &base).output_rms;

        let mut p_bass = VoiceProcessor::new(48000.0);
        let mut s_bass = make_sine(100.0);
        let mut bass_params = base.clone();
        bass_params.eq_bass_db = 12.0;
        let rms_bass = p_bass.process_stereo_block(&mut s_bass, &bass_params).output_rms;
        assert!(
            rms_bass > rms_flat * 2.2,
            "EQ Bass +12dB failed to boost 100Hz: flat={rms_flat}, bass={rms_bass}"
        );

        // 2. Verify Tone Pad X (-1.0 Cálido vs +1.0 Brillo) dramatically changes 6kHz energy
        let mut p_warm = VoiceProcessor::new(48000.0);
        let mut s_warm = make_sine(6000.0);
        let mut warm_params = base.clone();
        warm_params.tone_x = -1.0;
        let rms_warm = p_warm.process_stereo_block(&mut s_warm, &warm_params).output_rms;

        let mut p_bright = VoiceProcessor::new(48000.0);
        let mut s_bright = make_sine(6000.0);
        let mut bright_params = base.clone();
        bright_params.tone_x = 1.0;
        let rms_bright = p_bright.process_stereo_block(&mut s_bright, &bright_params).output_rms;
        assert!(
            rms_bright > rms_warm * 5.0,
            "Tone Pad X failed to sculpt 6kHz: warm={rms_warm}, bright={rms_bright}"
        );
    }

    #[test]
    fn longer_gate_release_fades_out_more_slowly() {
        let make_params = |release_ms: f32| DspParams {
            muted: false,
            mono: true,
            low_cut: false,
            gain_db: 0.0,
            gate_enabled: true,
            gate_threshold_db: -30.0,
            gate_release_ms: release_ms,
            tone_x: 0.0,
            tone_y: 0.0,
            eq_bass_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_db: 0.0,
            comp_amount: 0.0,
            drive_amount: 0.0,
            bass_body: 0.0,
            radio_mode: false,
            limiter_enabled: false,
            rnnoise_enabled: false,
            rnnoise_amount: 0.85,
            deesser_amount: 0.0,
            pitch_semitones: 0.0,
            reverb_amount: 0.0,
            bus_b_enabled: true,
            bus_a_gain_db: 0.0,
            bus_b_gain_db: 0.0,
        };

        let mut fast = VoiceProcessor::new(48000.0);
        let mut slow = VoiceProcessor::new(48000.0);
        let p_fast = make_params(45.0);
        let p_slow = make_params(900.0);

        // Open both gates with speech-level signal
        let mut voice_f = vec![0.2_f32; 4096];
        let mut voice_s = vec![0.2_f32; 4096];
        fast.process_stereo_block(&mut voice_f, &p_fast);
        slow.process_stereo_block(&mut voice_s, &p_slow);

        // Drop to quiet tail for ~180 ms then measure the fade-out level
        let mut tail_f1 = vec![0.005_f32; 17280];
        let mut tail_s1 = vec![0.005_f32; 17280];
        fast.process_stereo_block(&mut tail_f1, &p_fast);
        slow.process_stereo_block(&mut tail_s1, &p_slow);

        let mut tail_f2 = vec![0.005_f32; 4096];
        let mut tail_s2 = vec![0.005_f32; 4096];
        let m_fast = fast.process_stereo_block(&mut tail_f2, &p_fast);
        let m_slow = slow.process_stereo_block(&mut tail_s2, &p_slow);

        assert!(
            m_slow.output_rms > m_fast.output_rms * 2.0,
            "Expected slow release to preserve tail longer: fast={}, slow={}",
            m_fast.output_rms,
            m_slow.output_rms
        );
    }

    #[test]
    fn rnnoise_is_stable_and_attenuates_noise() {
        let mut proc = VoiceProcessor::new(48000.0);
        let params = DspParams {
            muted: false,
            mono: true,
            low_cut: false,
            gain_db: 0.0,
            gate_enabled: false,
            rnnoise_enabled: true,
            rnnoise_amount: 1.0,
            comp_amount: 0.0,
            drive_amount: 0.0,
            bass_body: 0.0,
            tone_x: 0.0,
            tone_y: 0.0,
            eq_bass_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_db: 0.0,
            limiter_enabled: true,
            ..Default::default()
        };

        let mut buf = vec![0.0_f32; 480 * 2 * 6];
        for i in 0..(480 * 6) {
            let n = (((i * 1103515245_usize + 12345) & 0x7fff) as f32 / 32768.0 - 0.5) * 0.025;
            buf[i * 2] = n;
            buf[i * 2 + 1] = n;
        }
        let m = proc.process_stereo_block(&mut buf, &params);
        assert!(m.output_rms.is_finite());
        assert!(buf.iter().all(|v| v.is_finite()));
        assert!(
            m.output_rms < m.input_rms,
            "Expected RNNoise to reduce hiss: in={}, out={}",
            m.input_rms,
            m.output_rms
        );
    }

    #[test]
    fn v070_lab_effects_are_stable_and_audible() {
        let mut proc = VoiceProcessor::new(48000.0);
        let base = DspParams {
            muted: false,
            mono: true,
            low_cut: false,
            gate_enabled: false,
            rnnoise_enabled: false,
            gain_db: 0.0,
            deesser_amount: 0.9,
            pitch_semitones: 3.0,
            reverb_amount: 0.6,
            limiter_enabled: true,
            ..Default::default()
        };
        let mut buf = vec![0.0_f32; 4096];
        for i in 0..2048 {
            let s = (2.0 * PI * 440.0 * (i as f32) / 48000.0).sin() * 0.25;
            buf[i * 2] = s;
            buf[i * 2 + 1] = s;
        }
        let m = proc.process_stereo_block(&mut buf, &base);
        assert!(m.output_rms.is_finite() && m.output_rms > 0.01);
        assert!(buf.iter().all(|v| v.is_finite()));

        // Verify reverb tail keeps ringing after silence
        let mut tail = vec![0.0_f32; 4096];
        let m_tail = proc.process_stereo_block(&mut tail, &base);
        assert!(
            m_tail.output_rms > 0.001,
            "Expected reverb tail to ring after input stops, got {}",
            m_tail.output_rms
        );
    }
}
