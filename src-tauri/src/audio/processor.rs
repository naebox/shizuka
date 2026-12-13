use anyhow::Result;
use deep_filter::tract::{DfParams, DfTract, RuntimeParams};
use ndarray::Array2;

use crate::audio::aec::AecProcessor;
use crate::config::ModelVariant;

pub const DFN_SAMPLE_RATE: usize = 48_000;
pub const DFN_HOP_SIZE: usize = 480; // 10ms frame at 48kHz
pub const HPF_CUTOFF_HZ: f64 = 65.0; // Removes desk rumble & plosives while preserving 85-120Hz voice fundamentals

/// Knee threshold of `soft_limit()` (~ -0.72 dBFS); exceeding this triggers clipping detection.
pub const CLIP_DETECT_THRESH: f32 = 0.92;

const DFN3_STANDARD_BYTES: &[u8] = include_bytes!("../../models/DeepFilterNet3_onnx.tar.gz");

/// Result metrics emitted by `NoiseProcessor::process_frame_48k` per 10ms frame.
#[derive(Debug, Clone, Copy)]
pub struct FrameProcessResult {
    pub lsnr_db: f32,
    pub speech_active_now: bool,
    pub out_speech_active: bool,
    pub out_lsnr_db: f32,
    pub vad_speaking: bool,
    pub voice_gate_blocked: bool,
    pub agc_gain_db: f32,
    pub aec_active: bool,
    pub aec_erle_db: f32,
    pub clipped: bool,
    pub dfn_error: bool,
}

/// Zero-allocation 2nd-order Butterworth High-Pass Filter (~65 Hz @ 48 kHz).
/// Uses `f64` coefficients and Direct Form II Transposed state for precision at low fc/fs ratios.
/// Removes desk thumps, boom-arm vibrations, air-conditioner rumble, plosives, and DC offset
/// before AI inference while keeping low vocal fundamentals (85-120 Hz) intact.
struct HighPassFilter {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
    enabled: bool,
    mix: f32,
}

impl HighPassFilter {
    fn new(sample_rate_hz: f64, cutoff_hz: f64, enabled: bool) -> Self {
        let w0 = 2.0 * std::f64::consts::PI * cutoff_hz / sample_rate_hz;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let q = std::f64::consts::FRAC_1_SQRT_2; // Butterworth Q = 1 / sqrt(2)
        let alpha = sin_w0 / (2.0 * q);
        let a0 = 1.0 + alpha;

        let b0 = ((1.0 + cos_w0) * 0.5) / a0;
        let b1 = -(1.0 + cos_w0) / a0;
        let b2 = ((1.0 + cos_w0) * 0.5) / a0;
        let a1 = (-2.0 * cos_w0) / a0;
        let a2 = (1.0 - alpha) / a0;

        Self {
            b0,
            b1,
            b2,
            a1,
            a2,
            z1: 0.0,
            z2: 0.0,
            enabled,
            mix: if enabled { 1.0 } else { 0.0 },
        }
    }

    #[inline]
    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Processes one sample through the biquad state continuously so toggling HPF never clicks.
    #[inline]
    fn tick_filter(&mut self, sample: f32) -> f32 {
        let x = if sample.is_finite() {
            sample as f64
        } else {
            0.0
        };
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        // Flush denormals to zero to avoid x86 CPU stalls during extended silence
        if self.z1.abs() < 1e-24 {
            self.z1 = 0.0;
        }
        if self.z2.abs() < 1e-24 {
            self.z2 = 0.0;
        }
        y as f32
    }

    /// Filters a 480-sample frame into `out_480` with clickless 10ms dry/wet ramping on toggle.
    fn process_frame(&mut self, in_480: &[f32], out_480: &mut [f32]) {
        let target_mix = if self.enabled { 1.0_f32 } else { 0.0_f32 };
        let transitioning = (self.mix - target_mix).abs() > 1e-4;

        if !transitioning {
            self.mix = target_mix;
            if self.enabled {
                for i in 0..DFN_HOP_SIZE {
                    out_480[i] = self.tick_filter(in_480[i]);
                }
            } else {
                for &x in &in_480[..DFN_HOP_SIZE] {
                    let _ = self.tick_filter(x);
                }
                out_480[..DFN_HOP_SIZE].copy_from_slice(&in_480[..DFN_HOP_SIZE]);
            }
        } else {
            let step = (target_mix - self.mix) / (DFN_HOP_SIZE as f32);
            let mut m = self.mix;
            for i in 0..DFN_HOP_SIZE {
                m = (m + step).clamp(0.0, 1.0);
                let dry = in_480[i];
                let wet = self.tick_filter(dry);
                out_480[i] = dry * (1.0 - m) + wet * m;
            }
            self.mix = target_mix;
        }
    }
}

const SUB_BLOCKS: usize = 8;
const SUB_BLOCK_LEN: usize = DFN_HOP_SIZE / SUB_BLOCKS; // 60 samples = 1.25ms @ 48kHz

/// Zero-allocation acoustic shape descriptors extracted from a 480-sample (10ms) frame.
/// Separates sustained harmonic human speech from mechanical mouse clicks, scroll-wheel ticks,
/// and PTFE mousepad skate friction.
#[derive(Clone, Copy)]
struct FrameAcousticFeatures {
    rms_db: f32,
    /// Ratio of peak 1.25ms sub-block energy to mean frame energy (`1.0..8.0`).
    /// Mouse microswitches and scroll-wheel detents concentrate energy into 1-2 sub-blocks (`>= 3.9`).
    sub_spike_ratio: f32,
    /// First-difference high-frequency ratio `sum((x[n]-x[n-1])^2) / sum(x[n]^2)` at 48 kHz.
    /// Voiced speech (100-1800 Hz): `0.002..0.14`; mouse clicks/wheel/pad friction: `0.22..1.80`.
    hf_ratio: f32,
}

#[inline]
fn analyze_frame_acoustics(samples_480: &[f32], prev_sample: &mut f32) -> FrameAcousticFeatures {
    let mut sum_sq = 0.0_f32;
    let mut diff_sq = 0.0_f32;
    let mut max_sub_sq = 0.0_f32;
    let mut prev = if prev_sample.is_finite() {
        *prev_sample
    } else {
        0.0
    };

    for b in 0..SUB_BLOCKS {
        let base = b * SUB_BLOCK_LEN;
        let mut sub_sq = 0.0_f32;
        for i in 0..SUB_BLOCK_LEN {
            let s = samples_480[base + i];
            let x = if s.is_finite() { s } else { 0.0 };
            let dx = x - prev;
            prev = x;
            sub_sq += x * x;
            diff_sq += dx * dx;
        }
        let sub_mean_sq = sub_sq / (SUB_BLOCK_LEN as f32);
        if sub_mean_sq > max_sub_sq {
            max_sub_sq = sub_mean_sq;
        }
        sum_sq += sub_sq;
    }
    *prev_sample = prev;

    let mean_sq = sum_sq / (DFN_HOP_SIZE as f32);
    let rms = mean_sq.sqrt();
    let rms_db = if rms < 1e-6 {
        -120.0
    } else {
        20.0 * rms.log10()
    };
    let sub_spike_ratio = if mean_sq > 1e-12 {
        max_sub_sq / mean_sq
    } else {
        1.0
    };
    let hf_ratio = if sum_sq > 1e-12 {
        diff_sq / sum_sq
    } else {
        0.0
    };

    FrameAcousticFeatures {
        rms_db,
        sub_spike_ratio,
        hf_ratio,
    }
}

/// Zero-allocation, zero-latency sub-millisecond mechanical click & scroll-wheel suppressor.
/// Uses an exact complementary 1st-order split (`x[n] == lp[n] + hp[n]` at ~2 kHz) so normal
/// speech passes through with bit-exact `0.0 dB` coloration (`hp_gain == 1.0`), while sharp
/// 1-4ms high-frequency mechanical transients (mouse microswitches, scroll detents) are shaved
/// down to the surrounding syllable envelope even during active speech.
struct MechanicalDeclicker {
    lp_state: f32,
    hp_env_sq: f32,
    cur_hp_gain: f32,
    click_run_subblocks: u8,
}

impl MechanicalDeclicker {
    /// ~2000 Hz 1st-order split at 48 kHz (`1 - exp(-2*pi*2000/48000)`).
    const ALPHA_LP: f32 = 0.2303;
    /// Maximum consecutive 1.25ms sub-blocks treated as an isolated click transient (3.75ms).
    /// Sustained high-frequency speech fricatives (`/s/`, `/sh/`, `/h/`) exceed this duration
    /// and must never be latched down.
    const MAX_CLICK_RUN_SUBBLOCKS: u8 = 3;

    fn new() -> Self {
        Self {
            lp_state: 0.0,
            hp_env_sq: 1e-7,
            cur_hp_gain: 1.0,
            click_run_subblocks: 0,
        }
    }

    fn process_frame(&mut self, samples_480: &mut [f32]) {
        let mut lp_all = [0.0_f32; DFN_HOP_SIZE];
        let mut hp_all = [0.0_f32; DFN_HOP_SIZE];
        let mut lp_sq = [0.0_f32; SUB_BLOCKS];
        let mut hp_sq = [0.0_f32; SUB_BLOCKS];
        let mut hf_dominant = [false; SUB_BLOCKS];
        let mut peak_hp_sq = 0.0_f32;

        for b in 0..SUB_BLOCKS {
            let base = b * SUB_BLOCK_LEN;
            let mut l_sq = 0.0_f32;
            let mut h_sq = 0.0_f32;

            for i in 0..SUB_BLOCK_LEN {
                let raw = samples_480[base + i];
                let x = if raw.is_finite() { raw } else { 0.0 };
                self.lp_state += Self::ALPHA_LP * (x - self.lp_state);
                if self.lp_state.abs() < 1e-20 {
                    self.lp_state = 0.0;
                }
                let lp = self.lp_state;
                let hp = x - lp;
                lp_all[base + i] = lp;
                hp_all[base + i] = hp;
                l_sq += lp * lp;
                h_sq += hp * hp;
            }
            lp_sq[b] = l_sq / (SUB_BLOCK_LEN as f32);
            hp_sq[b] = h_sq / (SUB_BLOCK_LEN as f32);
            if hp_sq[b] > peak_hp_sq {
                peak_hp_sq = hp_sq[b];
            }
            // -70 dBFS floor prevents faint mic self-noise / room hiss from tripping HF dominance
            hf_dominant[b] = hp_sq[b] > 1e-7 && hp_sq[b] > lp_sq[b] * 0.35;
        }

        // Detect sustained high-frequency frication within this 10ms frame (>= 4 consecutive
        // sub-blocks staying within ~8 dB of the frame's HF peak). Exponentially decaying clicks
        // or two-click bursts never sustain a flat HF run, so click suppression stays active.
        let flat_floor = peak_hp_sq * 0.15;
        let mut max_hf_run = 0u8;
        let mut cur_hf_run = 0u8;
        for b in 0..SUB_BLOCKS {
            if hf_dominant[b] && hp_sq[b] >= flat_floor {
                cur_hf_run += 1;
                if cur_hf_run > max_hf_run {
                    max_hf_run = cur_hf_run;
                }
            } else {
                cur_hf_run = 0;
            }
        }
        let sustained_hf_frame = max_hf_run >= 4;

        for b in 0..SUB_BLOCKS {
            let base = b * SUB_BLOCK_LEN;
            let h_sq = hp_sq[b];
            let env_ref = self.hp_env_sq.max(1e-9);
            let spike_over_env = h_sq / env_ref;

            let raw_click_spike = hf_dominant[b] && spike_over_env > 5.5;
            let is_click_spike = if raw_click_spike && !sustained_hf_frame {
                self.click_run_subblocks = self.click_run_subblocks.saturating_add(1);
                self.click_run_subblocks <= Self::MAX_CLICK_RUN_SUBBLOCKS
            } else {
                self.click_run_subblocks = 0;
                false
            };

            let target_gain = if is_click_spike {
                let g = (1.5 * env_ref / h_sq).sqrt().clamp(0.05, 1.0);
                // Do not let rapid scroll-wheel detents inflate the background reference
                self.hp_env_sq = 0.96 * self.hp_env_sq + 0.04 * (h_sq * g * g);
                g
            } else {
                let alpha = if sustained_hf_frame && h_sq > self.hp_env_sq {
                    0.35
                } else if h_sq > self.hp_env_sq {
                    0.24
                } else {
                    0.06
                };
                self.hp_env_sq = (self.hp_env_sq + alpha * (h_sq - self.hp_env_sq)).max(1e-9);
                1.0
            };

            if (self.cur_hp_gain - 1.0).abs() < 1e-4 && (target_gain - 1.0).abs() < 1e-4 {
                self.cur_hp_gain = 1.0;
                continue;
            }

            if target_gain < self.cur_hp_gain {
                // Fast ~0.25ms attack (12 samples) so sharp 1-2ms clicks are shaved before their peak passes
                const ATTACK_LEN: usize = 12;
                let step = (target_gain - self.cur_hp_gain) / (ATTACK_LEN as f32);
                let mut g = self.cur_hp_gain;
                for i in 0..SUB_BLOCK_LEN {
                    if i < ATTACK_LEN {
                        g += step;
                    } else {
                        g = target_gain;
                    }
                    samples_480[base + i] = lp_all[base + i] + hp_all[base + i] * g;
                }
            } else {
                let step = (target_gain - self.cur_hp_gain) / (SUB_BLOCK_LEN as f32);
                let mut g = self.cur_hp_gain;
                for i in 0..SUB_BLOCK_LEN {
                    g += step;
                    samples_480[base + i] = lp_all[base + i] + hp_all[base + i] * g;
                }
            }
            self.cur_hp_gain = target_gain;
        }
    }
}

const MAX_VAD_PRE_ROLL_FRAMES: usize = 3;

#[derive(Clone, Copy)]
struct PreRollSlot {
    samples: [f32; DFN_HOP_SIZE],
    speech_active: bool,
    gate_open: bool,
    rms_db: f32,
    lsnr_db: f32,
    sub_spike_ratio: f32,
}

impl PreRollSlot {
    const fn zeroed(gate_open: bool) -> Self {
        Self {
            samples: [0.0_f32; DFN_HOP_SIZE],
            speech_active: false,
            gate_open,
            rms_db: -120.0,
            lsnr_db: -15.0,
            sub_spike_ratio: 1.0,
        }
    }
}

struct VadPreRollOutput {
    speech_active_now: bool,
    out_speech_active: bool,
    out_lsnr_db: f32,
    out_vad_open: bool,
    out_rms_db: f32,
}

/// Hysteresis + Onset-Confirmed + Pre-Roll + Voice-Discriminating VAD Noise Gate.
/// Combines DeepFilterNet3's neural local SNR (`lsnr`) with sub-frame impulsiveness, spectral
/// tilt checks, adaptive background noise floor tracking, and a fixed-latency stack ring buffer
/// so unvoiced word-initial consonants (`/s/`, `/t/`, `/h/`) are retroactively rescued without
/// false-opening on clicks, scrapes, or steady fan noise.
struct VadGate {
    enabled: bool,
    open_thresh_db: f32,
    is_open: bool,
    onset_streak: u8,
    fricative_streak: u8,
    unvoiced_open_frames: u8,
    hold_frames_left: usize,
    envelope_gain: f32,
    noise_floor_db: f32,
    pre_roll_frames: usize,
    ring: [PreRollSlot; MAX_VAD_PRE_ROLL_FRAMES],
    ring_head: usize,
    crossfade_from_ring: bool,
}

impl VadGate {
    const HOLD_FRAMES: usize = 15; // 150ms hangover hold after confirmed voiced speech
    const FRICATIVE_PROVISIONAL_HOLD_FRAMES: usize = 5; // 50ms provisional hold for unvoiced fricative onset

    #[cfg(test)]
    fn new(enabled: bool, open_thresh_db: f32) -> Self {
        Self::with_pre_roll(enabled, open_thresh_db, MAX_VAD_PRE_ROLL_FRAMES)
    }

    fn with_pre_roll(enabled: bool, open_thresh_db: f32, pre_roll_frames: usize) -> Self {
        let pre_roll_frames = pre_roll_frames.clamp(1, MAX_VAD_PRE_ROLL_FRAMES);
        Self {
            enabled,
            open_thresh_db: open_thresh_db.clamp(-18.0, 12.0),
            is_open: !enabled,
            onset_streak: 0,
            fricative_streak: 0,
            unvoiced_open_frames: 0,
            hold_frames_left: 0,
            envelope_gain: if enabled { 0.0 } else { 1.0 },
            noise_floor_db: -68.0,
            pre_roll_frames,
            ring: [PreRollSlot::zeroed(!enabled); MAX_VAD_PRE_ROLL_FRAMES],
            ring_head: 0,
            crossfade_from_ring: false,
        }
    }

    #[inline]
    fn active_pre_roll_frames(&self) -> usize {
        if self.enabled {
            self.pre_roll_frames
        } else {
            0
        }
    }

    #[inline]
    fn set_params(&mut self, enabled: bool, open_thresh_db: f32) {
        self.open_thresh_db = open_thresh_db.clamp(-18.0, 12.0);
        if self.enabled != enabled {
            self.enabled = enabled;
            self.onset_streak = 0;
            self.fricative_streak = 0;
            self.unvoiced_open_frames = 0;
            self.hold_frames_left = 0;
            if enabled {
                self.is_open = false;
                self.ring = [PreRollSlot::zeroed(false); MAX_VAD_PRE_ROLL_FRAMES];
                self.ring_head = 0;
                self.crossfade_from_ring = false;
            } else {
                self.is_open = true;
                self.crossfade_from_ring = true;
            }
        }
    }

    /// Evaluates VAD state and applies pre-roll buffering (or zero-latency bypass when disabled).
    fn evaluate_and_preroll(
        &mut self,
        enh_480: &mut [f32],
        lsnr_db: f32,
        feat: FrameAcousticFeatures,
    ) -> VadPreRollOutput {
        // Reject sharp 1-3ms mechanical impulses (mouse clicks, wheel ticks) and quiet high-frequency
        // PTFE mousepad friction unless accompanied by unmistakable high-SNR sibilant speech.
        let is_impulsive = feat.sub_spike_ratio >= 3.9;
        let is_unvoiced_scrape =
            feat.hf_ratio >= 0.22 && (lsnr_db < self.open_thresh_db + 7.5 || feat.rms_db < -46.0);

        if !self.enabled {
            self.is_open = true;
            self.onset_streak = 0;
            self.fricative_streak = 0;
            let speech_now = !is_impulsive
                && !is_unvoiced_scrape
                && lsnr_db >= self.open_thresh_db
                && feat.rms_db >= -58.0;
            if self.crossfade_from_ring {
                // Clickless 10ms crossfade from next buffered ring frame (continuous with last output)
                let prev_tail = self.ring[self.ring_head].samples;
                for i in 0..DFN_HOP_SIZE {
                    let t = (i + 1) as f32 / (DFN_HOP_SIZE as f32);
                    enh_480[i] = prev_tail[i] * (1.0 - t) + enh_480[i] * t;
                }
                self.crossfade_from_ring = false;
            }
            return VadPreRollOutput {
                speech_active_now: speech_now,
                out_speech_active: speech_now,
                out_lsnr_db: lsnr_db,
                out_vad_open: speech_now,
                out_rms_db: feat.rms_db,
            };
        }

        // Clamp LSNR guard floor to -11.5 dB so slider extremes (-15 dB) never hit DFN3's -15 dB floor
        let fricative_lsnr_min = (self.open_thresh_db - 1.0).max(-11.5);
        let candidate_fricative = !is_impulsive
            && feat.sub_spike_ratio < 3.5
            && feat.hf_ratio >= 0.22
            && feat.rms_db >= -53.0
            && feat.rms_db >= (self.noise_floor_db + 10.0)
            && lsnr_db >= fricative_lsnr_min;

        let was_open = self.is_open;
        let mut voiced_confirmed = false;
        let speech_active_now = if self.is_open {
            let speech_now = !is_impulsive
                && !is_unvoiced_scrape
                && lsnr_db >= (self.open_thresh_db - 3.5)
                && feat.rms_db >= -62.0;
            let voiced_speech_now = speech_now && feat.hf_ratio < 0.18;

            if voiced_speech_now {
                self.hold_frames_left = Self::HOLD_FRAMES;
                self.unvoiced_open_frames = 0;
                self.is_open = true;
                voiced_confirmed = true;
            } else if speech_now {
                self.unvoiced_open_frames = self.unvoiced_open_frames.saturating_add(1);
                self.is_open = true;
            } else if candidate_fricative && self.unvoiced_open_frames < 20 {
                // Keep long `/s/` alive up to ~200-250ms, but cut off sustained sighs/breaths
                self.unvoiced_open_frames = self.unvoiced_open_frames.saturating_add(1);
                self.hold_frames_left = self.hold_frames_left.max(2);
                self.is_open = true;
            } else if self.hold_frames_left > 0 {
                self.hold_frames_left -= 1;
                self.is_open = true;
            } else {
                self.is_open = false;
                self.onset_streak = 0;
                self.fricative_streak = 0;
                if !candidate_fricative {
                    self.unvoiced_open_frames = 0;
                }
            }
            voiced_speech_now
        } else {
            let candidate_onset = !is_impulsive
                && !is_unvoiced_scrape
                && ((lsnr_db >= self.open_thresh_db && feat.rms_db >= -56.0)
                    || (lsnr_db >= self.open_thresh_db + 5.5 && feat.rms_db >= -60.0));

            if candidate_onset {
                self.onset_streak = self.onset_streak.saturating_add(1);
            } else {
                self.onset_streak = 0;
            }

            if candidate_onset || candidate_fricative {
                self.fricative_streak = self.fricative_streak.saturating_add(1);
            } else {
                self.fricative_streak = 0;
                self.unvoiced_open_frames = 0;
            }

            // Track background post-DFN floor during non-voiced intervals (slow adaptation even if
            // fricative_streak > 0 prevents infinite latch when ambient fan noise turns on)
            if !is_impulsive && self.onset_streak == 0 {
                let alpha = if self.fricative_streak > 0 {
                    0.005
                } else if feat.rms_db < self.noise_floor_db {
                    0.08
                } else {
                    0.015
                };
                self.noise_floor_db = (self.noise_floor_db
                    + alpha * (feat.rms_db - self.noise_floor_db))
                    .clamp(-85.0, -35.0);
            }

            // Require 2 consecutive 10ms frames (20ms) to filter out single-frame clicks/ticks,
            // OR open immediately on frame 1 when strong voiced formants arrive cleanly.
            let strong_voiced_onset = !is_impulsive
                && feat.hf_ratio < 0.13
                && lsnr_db >= (self.open_thresh_db + 8.0)
                && feat.rms_db >= -48.0;

            let voiced_open = self.onset_streak >= 2 || strong_voiced_onset;
            let fricative_only_open = !voiced_open
                && self.unvoiced_open_frames < 20
                && (self.fricative_streak >= 3
                    || (self.fricative_streak >= 2 && lsnr_db >= (self.open_thresh_db + 6.0)));
            let open_now = voiced_open || fricative_only_open;
            if open_now {
                self.is_open = true;
                self.hold_frames_left = if voiced_open {
                    Self::HOLD_FRAMES
                } else {
                    Self::FRICATIVE_PROVISIONAL_HOLD_FRAMES
                };
                self.unvoiced_open_frames = if voiced_open { 0 } else { 1 };
                voiced_confirmed = voiced_open;
            }
            // Do not mark unvoiced fricative-only openings as voiced speech for AGC / Speaker ID
            voiced_open
        };

        let just_opened = !was_open && self.is_open;
        if just_opened {
            let max_spike = if voiced_confirmed { 5.8 } else { 3.9 };
            let mut found_onset = false;
            for offset in 0..self.pre_roll_frames {
                let idx = (self.ring_head + offset) % self.pre_roll_frames;
                if !found_onset
                    && self.ring[idx].sub_spike_ratio < max_spike
                    && self.ring[idx].rms_db >= -78.0
                {
                    found_onset = true;
                }
                if found_onset {
                    self.ring[idx].gate_open = true;
                }
            }
        }

        let popped = self.ring[self.ring_head];
        let slot = &mut self.ring[self.ring_head];
        slot.samples.copy_from_slice(&enh_480[..DFN_HOP_SIZE]);
        slot.speech_active = speech_active_now;
        slot.gate_open = self.is_open;
        slot.rms_db = feat.rms_db;
        slot.lsnr_db = lsnr_db;
        slot.sub_spike_ratio = feat.sub_spike_ratio;

        self.ring_head = (self.ring_head + 1) % self.pre_roll_frames;
        enh_480[..DFN_HOP_SIZE].copy_from_slice(&popped.samples);

        VadPreRollOutput {
            speech_active_now,
            out_speech_active: popped.speech_active,
            out_lsnr_db: popped.lsnr_db,
            out_vad_open: popped.gate_open,
            out_rms_db: popped.rms_db,
        }
    }

    /// Applies per-sample smooth gate envelope gain to `enh_480`.
    fn apply_envelope_for(&mut self, enh_480: &mut [f32], atten_lim_db: f32, gate_open: bool) {
        if !self.enabled {
            if (self.envelope_gain - 1.0).abs() < 1e-4 {
                self.envelope_gain = 1.0;
                return;
            }
            for s in enh_480.iter_mut() {
                self.envelope_gain += 0.02 * (1.0 - self.envelope_gain);
                *s *= self.envelope_gain;
            }
            return;
        }

        // Complete silence (0.0) in Balanced/Max modes; gentle -32 dB floor in Natural mode
        let closed_floor = if atten_lim_db >= 45.0 { 0.0 } else { 0.025 };
        let target_gain = if gate_open { 1.0 } else { closed_floor };

        // Fast ~3.5ms attack on speech onset; smooth ~110ms exponential release after hold
        let alpha = if target_gain > self.envelope_gain {
            0.018_f32
        } else {
            0.00045_f32
        };

        for s in enh_480.iter_mut() {
            self.envelope_gain += alpha * (target_gain - self.envelope_gain);
            if target_gain == 0.0 && self.envelope_gain < 1e-4 {
                // Snap state directly to 0.0 to avoid x86_64 denormal float stalls in sustained silence
                self.envelope_gain = 0.0;
            } else if (self.envelope_gain - target_gain).abs() < 1e-5 {
                self.envelope_gain = target_gain;
            }
            *s *= self.envelope_gain;
        }
    }
}

/// Lightweight VAD-Gated Automatic Gain Control (AGC).
/// Tracks speech RMS exclusively when `speech_active_now == true` and voice level exceeds the
/// speech floor, holding gain flat during silence/pauses to prevent background noise pumping.
struct VadAgc {
    enabled: bool,
    current_gain_db: f32,
    smoothed_gain_linear: f32,
}

impl VadAgc {
    const TARGET_RMS_DB: f32 = -18.0; // Standard Discord / conferencing voice RMS target
    const MIN_GAIN_DB: f32 = -12.0;
    const MAX_GAIN_DB: f32 = 18.0;
    const MIN_SPEECH_RMS_DB: f32 = -62.0; // Allow boosting quiet dynamic/distant mics while ignoring digital silence
    const ALPHA_DOWN: f32 = 0.08; // ~120ms attack when attenuating loud speech
    const ALPHA_UP: f32 = 0.0125; // ~800ms release when boosting quiet speech
    const ALPHA_BYPASS: f32 = 0.12; // ~80ms smooth return to 0 dB when AGC disabled

    fn new(enabled: bool) -> Self {
        Self {
            enabled,
            current_gain_db: 0.0,
            smoothed_gain_linear: 1.0,
        }
    }

    #[inline]
    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Updates gain only on confirmed active speech frames and applies sample-interpolated gain
    /// to `enh_480`. Returns current applied AGC gain in dB.
    fn process(
        &mut self,
        speech_active_now: bool,
        pre_agc_rms_db: f32,
        enh_480: &mut [f32],
    ) -> f32 {
        if !self.enabled {
            self.current_gain_db += Self::ALPHA_BYPASS * (0.0 - self.current_gain_db);
            if self.current_gain_db.abs() < 0.01 {
                self.current_gain_db = 0.0;
            }
        } else if speech_active_now && pre_agc_rms_db >= Self::MIN_SPEECH_RMS_DB {
            let desired_db =
                (Self::TARGET_RMS_DB - pre_agc_rms_db).clamp(Self::MIN_GAIN_DB, Self::MAX_GAIN_DB);
            let alpha = if desired_db < self.current_gain_db {
                Self::ALPHA_DOWN
            } else {
                Self::ALPHA_UP
            };
            self.current_gain_db += alpha * (desired_db - self.current_gain_db);
        }

        let target_linear = 10.0_f32.powf(self.current_gain_db / 20.0);
        if (target_linear - 1.0).abs() < 1e-4 && (self.smoothed_gain_linear - 1.0).abs() < 1e-4 {
            self.smoothed_gain_linear = 1.0;
            return 0.0;
        }

        let step = (target_linear - self.smoothed_gain_linear) / (DFN_HOP_SIZE as f32);
        let mut g = self.smoothed_gain_linear;
        for s in enh_480.iter_mut() {
            g += step;
            *s *= g;
        }
        self.smoothed_gain_linear = target_linear;

        self.current_gain_db
    }
}

/// Zero-allocation, lookahead-aligned internal operating-level normalizer for DeepFilterNet3.
///
/// DeepFilterNet3's feature extraction (`feat_erb` floor at `1e-10`, `band_unit_norm` scaling
/// as `sqrt(|X|)`, and `rms < 1e-7` silence skip) has a sensitivity dead zone on quiet or
/// distant microphones (~ -40 to -58 dBFS, common on dynamic mics like Shure MV7 on macOS),
/// where genuine human speech collapses to `lsnr = -15 dB` and gets heavily attenuated even
/// with the VAD gate turned off.
///
/// This wrapper smoothly drives quiet inputs into DeepFilterNet3's optimal operating window
/// (~ -12 dBFS peak / -24 dBFS RMS) with a strict anti-clipping ceiling, then divides the
/// denoised output by the exact lookahead-aligned gain so end-to-end gain remains strictly
/// unity (`0.0 dB`).
struct PreDfnNormalizer {
    env_peak: f32,
    voice_ref_peak: f32,
    cur_gain: f32,
    /// Ring buffer storing `(start_gain, end_gain)` applied to each input frame so the
    /// delayed output frame is restored with exact lookahead alignment.
    history: [(f32, f32); Self::HISTORY_CAP],
    write_pos: usize,
    lookahead_frames: usize,
}

impl PreDfnNormalizer {
    const HISTORY_CAP: usize = 8; // Must exceed max lookahead (Standard = 2, LL = 0)
    const TARGET_PEAK: f32 = 0.55; // ~ -5.2 dBFS peak (~ -18..-22 dBFS speech RMS, DFN3 sweet spot)
    const SAFE_CEILING: f32 = 0.85; // Hard anti-clipping ceiling inside DeepFilterNet3
    const MAX_STEADY_RMS: f32 = 0.14; // ~ -17 dBFS RMS cap so steady fan noise isn't over-driven
    const MIN_DRIVE: f32 = 1.0; // 0 dB (never attenuate normal/loud microphones)
    const MAX_DRIVE: f32 = 32.0; // +30 dB max internal drive (lifts -55 dBFS -> -25 dBFS cleanly)
    const SILENCE_PEAK: f32 = 1e-5; // -100 dBFS digital silence floor

    fn new(lookahead_frames: usize) -> Self {
        Self {
            env_peak: 0.02, // Gently prepared for quiet/distant mics; loud speech clamps immediately
            voice_ref_peak: 0.02,
            cur_gain: Self::MIN_DRIVE,
            history: [(Self::MIN_DRIVE, Self::MIN_DRIVE); Self::HISTORY_CAP],
            write_pos: 0,
            lookahead_frames: lookahead_frames.min(Self::HISTORY_CAP - 1),
        }
    }

    /// Drives `in_480` smoothly into DeepFilterNet3's sweet spot and returns the lookahead-aligned
    /// `(restore_start_gain, restore_end_gain)` pair to divide `out_480` by after inference.
    fn drive_input(&mut self, in_480: &mut [f32]) -> (f32, f32) {
        let mut frame_peak = 0.0f32;
        let mut sum_sq = 0.0f32;
        let mut max_sub_sq = 0.0f32;
        for b in 0..SUB_BLOCKS {
            let base = b * SUB_BLOCK_LEN;
            let mut sub_sq = 0.0f32;
            for i in 0..SUB_BLOCK_LEN {
                let s = in_480[base + i];
                let a = s.abs();
                if a > frame_peak {
                    frame_peak = a;
                }
                let sq = s * s;
                sub_sq += sq;
                sum_sq += sq;
            }
            let sub_mean = sub_sq / (SUB_BLOCK_LEN as f32);
            if sub_mean > max_sub_sq {
                max_sub_sq = sub_mean;
            }
        }
        let mean_sq = sum_sq / (DFN_HOP_SIZE as f32);
        let frame_rms = mean_sq.sqrt();
        let is_impulsive = mean_sq > 1e-12 && (max_sub_sq / mean_sq) >= 4.0;

        // Track sustained voice reference peak while ignoring sharp click spikes and room silence,
        // preventing `env_peak` from decaying to 0 during silent periods and amplifying desk/mouse
        // scrapes by +30 dB into DeepFilterNet3.
        if !is_impulsive && frame_rms >= 0.0022 {
            if frame_peak > self.voice_ref_peak {
                self.voice_ref_peak = 0.40 * self.voice_ref_peak + 0.60 * frame_peak;
            } else {
                self.voice_ref_peak = 0.9994 * self.voice_ref_peak + 0.0006 * frame_peak;
            }
        }
        let min_env_floor = (self.voice_ref_peak * 0.36).max(0.018);

        if !is_impulsive && frame_peak > self.env_peak {
            self.env_peak = 0.50 * self.env_peak + 0.50 * frame_peak;
        } else {
            self.env_peak = (0.9993 * self.env_peak + 0.0007 * frame_peak).max(min_env_floor);
        }

        let desired_from_peak = if self.env_peak > Self::SILENCE_PEAK {
            (Self::TARGET_PEAK / self.env_peak).clamp(Self::MIN_DRIVE, Self::MAX_DRIVE)
        } else {
            Self::MIN_DRIVE
        };

        // Never drive steady broadband noise above MAX_STEADY_RMS (~ -18.4 dBFS)
        let max_from_rms = if frame_rms > Self::SILENCE_PEAK {
            (Self::MAX_STEADY_RMS / frame_rms).clamp(Self::MIN_DRIVE, Self::MAX_DRIVE)
        } else {
            Self::MAX_DRIVE
        };

        // Instantaneous peak ceiling guarantees `in_480 * gain` never clips on sudden shouts
        let max_safe = if frame_peak > Self::SILENCE_PEAK {
            (Self::SAFE_CEILING / frame_peak).clamp(Self::MIN_DRIVE, Self::MAX_DRIVE)
        } else {
            Self::MAX_DRIVE
        };

        let desired = desired_from_peak.min(max_from_rms);
        let prev_gain = self.cur_gain;
        // Climb briskly toward optimal operating level (~400ms), drop smoothly when louder speech arrives
        let alpha = if desired < prev_gain { 0.08 } else { 0.025 };
        let end_gain = (prev_gain + alpha * (desired - prev_gain))
            .clamp(Self::MIN_DRIVE, Self::MAX_DRIVE)
            .min(max_safe);
        // If a sudden loud transient exceeds SAFE_CEILING at prev_gain, clamp start_gain too so sample 0 never clips
        let start_gain = prev_gain.min(max_safe);

        if (start_gain - 1.0).abs() > 1e-4 || (end_gain - 1.0).abs() > 1e-4 {
            let step = (end_gain - start_gain) / (DFN_HOP_SIZE as f32);
            let mut g = start_gain;
            for s in in_480.iter_mut() {
                g += step;
                *s = soft_limit(*s * g);
            }
        }
        self.cur_gain = end_gain;

        // Record current frame's applied gain and read the lookahead-aligned gain for output restore
        self.history[self.write_pos] = (start_gain, end_gain);
        let read_pos =
            (self.write_pos + Self::HISTORY_CAP - self.lookahead_frames) % Self::HISTORY_CAP;
        self.write_pos = (self.write_pos + 1) % Self::HISTORY_CAP;
        self.history[read_pos]
    }

    /// Restores `out_480` back to exact unity gain using the lookahead-aligned `(start_g, end_g)`.
    #[inline]
    fn restore_output(out_480: &mut [f32], restore_gains: (f32, f32)) {
        let (start_g, end_g) = restore_gains;
        if (start_g - 1.0).abs() <= 1e-4 && (end_g - 1.0).abs() <= 1e-4 {
            return;
        }
        let inv_start = 1.0 / start_g.max(1.0);
        let inv_end = 1.0 / end_g.max(1.0);
        let step = (inv_end - inv_start) / (DFN_HOP_SIZE as f32);
        let mut inv = inv_start;
        for s in out_480.iter_mut() {
            inv += step;
            *s *= inv;
        }
    }
}

pub struct NoiseProcessor {
    model: DfTract,
    variant: ModelVariant,
    in_frame: Array2<f32>,
    out_frame: Array2<f32>,
    hpf_scratch: [f32; DFN_HOP_SIZE],
    hpf: HighPassFilter,
    aec: AecProcessor,
    pre_norm: PreDfnNormalizer,
    declicker: MechanicalDeclicker,
    feat_prev_sample: f32,
    agc: VadAgc,
    nc_enabled: bool,
    wet_mix: f32,
    mic_muted: bool,
    mute_gain: f32,
    input_gain_target: f32,
    input_gain_smoothed: f32,
    atten_lim_db: f32,
    pf_beta: f32,
    vad_gate: VadGate,
    voice_gate_engaged: bool,
    speaker_allowed: bool,
    speaker_gate_gain: f32,
}

impl NoiseProcessor {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        variant: ModelVariant,
        atten_lim_db: f32,
        pf_beta: f32,
        min_db_thresh: f32,
        vad_enabled: bool,
        vad_thresh_db: f32,
        hpf_enabled: bool,
        agc_enabled: bool,
        aec_enabled: bool,
        nc_enabled: bool,
        mic_muted: bool,
        input_gain_db: f32,
    ) -> Result<Self> {
        let df_params = match variant {
            ModelVariant::Standard => DfParams::from_bytes(DFN3_STANDARD_BYTES)?,
            ModelVariant::LowLatency => DfParams::default(),
        };

        let atten_lim_db = atten_lim_db.clamp(6.0, 100.0);
        let pf_beta = pf_beta.clamp(0.0, 0.06);
        let min_db_thresh = min_db_thresh.clamp(-20.0, 20.0);
        let vad_thresh_db = vad_thresh_db.clamp(-18.0, 12.0);
        let input_gain_linear = 10.0_f32.powf(input_gain_db.clamp(-24.0, 24.0) / 20.0);

        let mut rp = RuntimeParams::default_with_ch(1);
        rp.atten_lim_db = atten_lim_db;
        rp.post_filter_beta = pf_beta;
        rp.min_db_thresh = min_db_thresh;
        // Disable abrupt mid-speech stage skipping (default 20 dB DF / 30 dB ERB cutoffs cause
        // sudden volume jumps and phase glitches on high-SNR mics whose lsnr reaches 20..35 dB).
        rp.max_db_erb_thresh = 40.0;
        rp.max_db_df_thresh = 40.0;

        let mut model = DfTract::new(df_params, &rp)?;
        model.set_atten_lim(atten_lim_db);
        model.set_pf_beta(pf_beta);

        let hop = model.hop_size;
        assert_eq!(
            hop, DFN_HOP_SIZE,
            "Expected DeepFilterNet3 hop_size of 480 samples at 48kHz"
        );

        let pre_roll_frames = match variant {
            ModelVariant::Standard => 3,
            ModelVariant::LowLatency => 3,
        };
        let lookahead = model.lookahead;
        Ok(Self {
            model,
            variant,
            in_frame: Array2::<f32>::zeros((1, hop)),
            out_frame: Array2::<f32>::zeros((1, hop)),
            hpf_scratch: [0.0f32; DFN_HOP_SIZE],
            hpf: HighPassFilter::new(DFN_SAMPLE_RATE as f64, HPF_CUTOFF_HZ, hpf_enabled),
            aec: AecProcessor::new(aec_enabled),
            pre_norm: PreDfnNormalizer::new(lookahead),
            declicker: MechanicalDeclicker::new(),
            feat_prev_sample: 0.0,
            agc: VadAgc::new(agc_enabled),
            nc_enabled,
            wet_mix: if nc_enabled { 1.0 } else { 0.0 },
            mic_muted,
            mute_gain: if mic_muted { 0.0 } else { 1.0 },
            input_gain_target: input_gain_linear,
            input_gain_smoothed: input_gain_linear,
            atten_lim_db,
            pf_beta,
            vad_gate: VadGate::with_pre_roll(vad_enabled, vad_thresh_db, pre_roll_frames),
            voice_gate_engaged: false,
            speaker_allowed: true,
            speaker_gate_gain: 1.0,
        })
    }

    pub fn variant(&self) -> ModelVariant {
        self.variant
    }

    /// Algorithmic latency in ms: 10ms hop + lookahead frames (20ms Standard, 0ms LowLatency)
    /// + VAD pre-roll frames when VAD gate is enabled (30ms Standard, 30ms LowLatency; 0ms when disabled)
    /// + 8ms causal margin only when AEC is actively engaged.
    pub fn algorithmic_latency_ms(&self) -> f32 {
        (1 + self.model.lookahead + self.vad_gate.active_pre_roll_frames()) as f32 * 10.0
            + self.aec.active_latency_ms()
    }

    #[inline]
    pub fn set_enabled(&mut self, enabled: bool) {
        self.nc_enabled = enabled;
    }

    #[inline]
    pub fn set_mic_muted(&mut self, muted: bool) {
        self.mic_muted = muted;
    }

    #[inline]
    pub fn set_hpf_enabled(&mut self, enabled: bool) {
        self.hpf.set_enabled(enabled);
    }

    #[inline]
    pub fn set_agc_enabled(&mut self, enabled: bool) {
        self.agc.set_enabled(enabled);
    }

    #[inline]
    pub fn set_aec_enabled(&mut self, enabled: bool) {
        self.aec.set_enabled(enabled);
    }

    #[inline]
    pub fn set_aec_monitor_bypass(&mut self, bypass: bool) {
        self.aec.set_monitor_bypass(bypass);
    }

    #[inline]
    pub fn set_input_gain_db(&mut self, gain_db: f32) {
        let clamped = gain_db.clamp(-24.0, 24.0);
        self.input_gain_target = 10.0_f32.powf(clamped / 20.0);
    }

    pub fn set_attenuation_limit(&mut self, db: f32) {
        let clamped = db.clamp(6.0, 100.0);
        if (clamped - self.atten_lim_db).abs() > 0.05 {
            self.atten_lim_db = clamped;
            self.model.set_atten_lim(clamped);
        }
    }

    pub fn set_post_filter_beta(&mut self, beta: f32) {
        let clamped = beta.clamp(0.0, 0.06);
        if (clamped - self.pf_beta).abs() > 0.0005 {
            self.pf_beta = clamped;
            self.model.set_pf_beta(clamped);
        }
    }

    pub fn set_min_db_thresh(&mut self, min_db: f32) {
        self.model.min_db_thresh = min_db.clamp(-20.0, 20.0);
    }

    #[inline]
    pub fn set_vad_gate(&mut self, enabled: bool, thresh_db: f32) {
        self.vad_gate.set_params(enabled, thresh_db);
    }

    #[inline]
    pub fn set_speaker_gate(&mut self, engaged: bool, speaker_allowed: bool) {
        self.voice_gate_engaged = engaged;
        self.speaker_allowed = speaker_allowed;
    }

    /// Processes exactly 480 samples (10ms @ 48kHz) with zero heap allocations.
    /// - `aec_ref_480`: optional 48 kHz mono speaker loopback reference frame for WebRTC AEC3
    /// - `pre_gate_enh_out_480`: optional tap of unity-gain post-AEC/post-DFN3 speech before gates/AGC
    /// - `raw_out_480`: gain-adjusted raw signal (for A/B live monitor & NC bypass)
    /// - `enh_out_480`: HPF -> AEC3 -> PreDfnNormalizer -> DFN3 -> VAD/Speaker-gated AGC & envelope -> soft-limited signal
    /// - `final_out_480`: active output (denoised or bypassed) with clickless mic-mute fade
    pub fn process_frame_48k(
        &mut self,
        input_480: &[f32],
        aec_ref_480: Option<&[f32]>,
        pre_gate_enh_out_480: Option<&mut [f32; DFN_HOP_SIZE]>,
        raw_out_480: &mut [f32],
        enh_out_480: &mut [f32],
        final_out_480: &mut [f32],
    ) -> FrameProcessResult {
        debug_assert_eq!(input_480.len(), DFN_HOP_SIZE);
        debug_assert_eq!(raw_out_480.len(), DFN_HOP_SIZE);
        debug_assert_eq!(enh_out_480.len(), DFN_HOP_SIZE);
        debug_assert_eq!(final_out_480.len(), DFN_HOP_SIZE);

        let mut clipped = false;

        // 1. Pre-AI 65Hz Butterworth High-Pass Filter (state continuously ticked for clickless toggle)
        self.hpf.process_frame(input_480, &mut self.hpf_scratch);

        // 2. Apply per-sample smoothed manual input gain & detect pre-limiter clipping
        {
            let target_gain = self.input_gain_target;
            let start_gain = self.input_gain_smoothed;
            let gain_step = (target_gain - start_gain) / (DFN_HOP_SIZE as f32);
            let ramp_gain = (target_gain - start_gain).abs() > 1e-4;
            let mut g = start_gain;

            let mut in_slice = self.in_frame.row_mut(0);
            for i in 0..DFN_HOP_SIZE {
                if ramp_gain {
                    g += gain_step;
                } else {
                    g = target_gain;
                }
                let dry_in = if input_480[i].is_finite() {
                    input_480[i]
                } else {
                    0.0
                };
                let raw_scaled = dry_in * g;
                let hpf_scaled = self.hpf_scratch[i] * g;
                if !self.mic_muted {
                    let active_in = if self.nc_enabled {
                        hpf_scaled
                    } else {
                        raw_scaled
                    };
                    if active_in.abs() >= CLIP_DETECT_THRESH {
                        clipped = true;
                    }
                }
                raw_out_480[i] = soft_limit(raw_scaled);
                in_slice[i] = soft_limit(hpf_scaled);
            }
            self.input_gain_smoothed = target_gain;
        }

        // 2b. Pre-DFN3 WebRTC AEC3 (removes far-end speaker bleed while linear acoustic phase
        //     coherence is still intact, preventing DFN3 / VAD from opening on speaker voices).
        let aec_metrics = {
            let mut in_slice = self.in_frame.row_mut(0);
            let slice = in_slice
                .as_slice_mut()
                .expect("contiguous 1x480 DeepFilterNet3 input frame");
            self.aec.process_frame_48k(aec_ref_480, slice)
        };

        // 3. Transparent unity-gain operating-level normalization + DeepFilterNet3 neural inference
        //    Prevents DFN3's -40..-58 dBFS low-level dead zone on quiet/distant mics (e.g. dynamic mics on macOS).
        let restore_gains = {
            let mut in_slice = self.in_frame.row_mut(0);
            let slice = in_slice
                .as_slice_mut()
                .expect("contiguous 1x480 DeepFilterNet3 input frame");
            self.pre_norm.drive_input(slice)
        };

        let (lsnr, dfn_error) = match self
            .model
            .process(self.in_frame.view(), self.out_frame.view_mut())
        {
            Ok(v) if v.is_finite() => (v, false),
            Ok(_) => (-15.0, false),
            Err(_) => {
                // Clear stale frame so repeated inference failures never buzz old audio
                self.out_frame.fill(0.0);
                (-15.0, true)
            }
        };

        {
            let enh_slice = self.out_frame.row(0);
            for i in 0..DFN_HOP_SIZE {
                let s = enh_slice[i];
                enh_out_480[i] = if s.is_finite() { s } else { 0.0 };
            }
        }
        PreDfnNormalizer::restore_output(enh_out_480, restore_gains);
        // Shave sub-millisecond mechanical mouse microswitch & scroll-wheel click spikes
        // before speaker/VAD/AGC evaluation (bit-exact passthrough on normal speech).
        self.declicker.process_frame(enh_out_480);
        if let Some(pre_gate_buf) = pre_gate_enh_out_480 {
            pre_gate_buf.copy_from_slice(&enh_out_480[..DFN_HOP_SIZE]);
        }

        let feat = analyze_frame_acoustics(enh_out_480, &mut self.feat_prev_sample);

        // 4. Evaluate VAD BEFORE AGC & pre-roll so AGC gain never causes false gate openings
        let vad_out = self.vad_gate.evaluate_and_preroll(enh_out_480, lsnr, feat);
        let spk_open = !self.voice_gate_engaged || self.speaker_allowed;

        // 5. Apply VAD + Speaker-gated AGC (updates gain only during confirmed user speech)
        let agc_gain_db = self.agc.process(
            vad_out.out_speech_active && spk_open,
            vad_out.out_rms_db,
            enh_out_480,
        );

        // 6. Apply VAD noise gate envelope + personalized speaker verification gate envelope
        self.vad_gate
            .apply_envelope_for(enh_out_480, self.atten_lim_db, vad_out.out_vad_open);

        let target_spk_gain = if spk_open { 1.0_f32 } else { 0.0_f32 };
        if (self.speaker_gate_gain - target_spk_gain).abs() < 1e-4 {
            self.speaker_gate_gain = target_spk_gain;
            if target_spk_gain == 0.0 {
                enh_out_480.fill(0.0);
            }
        } else {
            // Smooth ~30ms soft mute when rejecting non-enrolled voice; ~5ms brisk open
            let alpha = if target_spk_gain > self.speaker_gate_gain {
                0.012_f32
            } else {
                0.0024_f32
            };
            for s in enh_out_480.iter_mut() {
                self.speaker_gate_gain += alpha * (target_spk_gain - self.speaker_gate_gain);
                if target_spk_gain == 0.0 && self.speaker_gate_gain < 1e-4 {
                    self.speaker_gate_gain = 0.0;
                }
                *s *= self.speaker_gate_gain;
            }
        }
        let voice_gate_blocked = vad_out.out_vad_open && !spk_open;
        let vad_speaking = vad_out.out_vad_open && spk_open;

        // 7. Post-AGC/VAD soft limiter & output clipping detection
        for s in enh_out_480.iter_mut() {
            if self.nc_enabled && !self.mic_muted && s.abs() >= CLIP_DETECT_THRESH {
                clipped = true;
            }
            *s = soft_limit(*s);
        }

        // 8. Smooth NC ON/OFF crossfade
        let target_mix = if self.nc_enabled { 1.0_f32 } else { 0.0_f32 };
        if (self.wet_mix - target_mix).abs() < 1e-4 {
            self.wet_mix = target_mix;
            if self.nc_enabled {
                final_out_480.copy_from_slice(enh_out_480);
            } else {
                final_out_480.copy_from_slice(raw_out_480);
            }
        } else {
            let step = (target_mix - self.wet_mix) / (DFN_HOP_SIZE as f32);
            let mut mix = self.wet_mix;
            for i in 0..DFN_HOP_SIZE {
                mix = (mix + step).clamp(0.0, 1.0);
                let dry = raw_out_480[i];
                let wet = enh_out_480[i];
                final_out_480[i] = dry * (1.0 - mix) + wet * mix;
            }
            self.wet_mix = target_mix;
        }

        // 9. Clickless 10ms microphone mute fade on final outgoing signal
        let target_mute_gain = if self.mic_muted { 0.0_f32 } else { 1.0_f32 };
        if (self.mute_gain - target_mute_gain).abs() < 1e-4 {
            self.mute_gain = target_mute_gain;
            if self.mic_muted {
                final_out_480.fill(0.0);
            }
        } else {
            let step = (target_mute_gain - self.mute_gain) / (DFN_HOP_SIZE as f32);
            let mut g = self.mute_gain;
            for s in final_out_480.iter_mut() {
                g = (g + step).clamp(0.0, 1.0);
                *s *= g;
            }
            self.mute_gain = target_mute_gain;
        }

        FrameProcessResult {
            lsnr_db: lsnr,
            speech_active_now: vad_out.speech_active_now,
            out_speech_active: vad_out.out_speech_active,
            out_lsnr_db: vad_out.out_lsnr_db,
            vad_speaking,
            voice_gate_blocked,
            agc_gain_db,
            aec_active: aec_metrics.active,
            aec_erle_db: aec_metrics.erle_db,
            clipped,
            dfn_error,
        }
    }
}

#[inline]
pub(crate) fn soft_limit(x: f32) -> f32 {
    if !x.is_finite() {
        return 0.0;
    }
    let abs = x.abs();
    if abs <= 0.92 {
        x
    } else {
        let sign = x.signum();
        let excess = (abs - 0.92) / 0.08;
        sign * (0.92 + 0.08 * excess.tanh())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn measure_sine_gain_db(freq_hz: f64) -> f64 {
        let mut hpf = HighPassFilter::new(DFN_SAMPLE_RATE as f64, HPF_CUTOFF_HZ, true);
        let mut in_buf = [0.0f32; DFN_HOP_SIZE];
        let mut out_buf = [0.0f32; DFN_HOP_SIZE];
        let mut in_sq = 0.0f64;
        let mut out_sq = 0.0f64;

        // Run 60 frames (600ms) so low-frequency filter reaches steady state; measure last 20 frames
        for frame in 0..60 {
            for (i, s) in in_buf.iter_mut().enumerate() {
                let n = (frame * DFN_HOP_SIZE + i) as f64;
                *s = (2.0 * std::f64::consts::PI * freq_hz * n / DFN_SAMPLE_RATE as f64).sin()
                    as f32
                    * 0.5;
            }
            hpf.process_frame(&in_buf, &mut out_buf);
            if frame >= 40 {
                for i in 0..DFN_HOP_SIZE {
                    in_sq += (in_buf[i] as f64).powi(2);
                    out_sq += (out_buf[i] as f64).powi(2);
                }
            }
        }
        10.0 * (out_sq / in_sq.max(1e-18)).log10()
    }

    #[test]
    fn test_hpf_65hz_attenuates_rumble_and_preserves_voice() {
        let gain_20hz = measure_sine_gain_db(20.0);
        let gain_65hz = measure_sine_gain_db(65.0);
        let gain_120hz = measure_sine_gain_db(120.0);
        let gain_300hz = measure_sine_gain_db(300.0);
        let gain_1khz = measure_sine_gain_db(1000.0);

        assert!(
            gain_20hz < -19.0,
            "Expected >19 dB attenuation at 20 Hz rumble, got {:.2} dB",
            gain_20hz
        );
        assert!(
            (gain_65hz - (-3.01)).abs() < 0.25,
            "Expected -3.01 dB Butterworth cutoff at 65 Hz, got {:.2} dB",
            gain_65hz
        );
        assert!(
            gain_120hz > -0.5,
            "Expected low vocal fundamentals at 120 Hz preserved (> -0.5 dB), got {:.2} dB",
            gain_120hz
        );
        assert!(
            gain_300hz > -0.1,
            "Expected flat passband at 300 Hz, got {:.2} dB",
            gain_300hz
        );
        assert!(
            gain_1khz > -0.05,
            "Expected flat passband at 1 kHz, got {:.2} dB",
            gain_1khz
        );
    }

    #[test]
    fn test_vad_agc_tracks_speech_and_holds_during_silence() {
        let mut agc = VadAgc::new(true);
        let mut frame = [0.0f32; DFN_HOP_SIZE];

        // 1. Non-speech low noise (-40 dBFS) for 200 frames (2s): AGC must NOT boost!
        for _ in 0..200 {
            frame.fill(0.01);
            let gain_db = agc.process(false, -40.0, &mut frame);
            assert!(
                gain_db.abs() < 0.01,
                "AGC must not pump gain during silence/non-speech, got {:.2} dB",
                gain_db
            );
        }

        // 2. Quiet active speech (-32 dBFS) for 300 frames (3s): AGC should boost toward -18 dBFS (+14 dB)
        let mut last_gain_db = 0.0f32;
        for _ in 0..300 {
            frame.fill(0.025);
            last_gain_db = agc.process(true, -32.0, &mut frame);
        }
        assert!(
            last_gain_db > 10.0 && last_gain_db <= 14.5,
            "Expected AGC to boost quiet speech toward +14 dB, got {:.2} dB",
            last_gain_db
        );

        // 3. Silence returns: AGC must hold steady without pumping further
        let held_gain = last_gain_db;
        for _ in 0..100 {
            frame.fill(0.001);
            let g = agc.process(false, -60.0, &mut frame);
            assert!(
                (g - held_gain).abs() < 1e-4,
                "AGC should hold gain during silence (expected {:.2}, got {:.2})",
                held_gain,
                g
            );
        }

        // 4. Loud speech (-6 dBFS) for 80 frames (800ms): AGC should attenuate quickly
        for _ in 0..80 {
            frame.fill(0.5);
            last_gain_db = agc.process(true, -6.0, &mut frame);
        }
        assert!(
            last_gain_db < -8.0,
            "Expected AGC to attenuate loud speech quickly, got {:.2} dB",
            last_gain_db
        );
    }

    #[test]
    fn test_standard_dfn3_and_vad_gate_silence_noise() {
        let mut proc = NoiseProcessor::new(
            ModelVariant::Standard,
            80.0,
            0.02,
            -10.0,
            true,
            -5.0,
            true,
            false,
            false,
            true,
            false,
            0.0,
        )
        .expect("Failed to load Standard DeepFilterNet3");

        assert!(
            proc.algorithmic_latency_ms() >= 20.0,
            "Standard DFN3 should include lookahead frames"
        );

        let mut raw_out = [0.0f32; DFN_HOP_SIZE];
        let mut enh_out = [0.0f32; DFN_HOP_SIZE];
        let mut clean_out = [0.0f32; DFN_HOP_SIZE];

        let mut seed: u32 = 0x1234_5678;
        let mut in_energy = 0.0f64;
        let mut out_energy = 0.0f64;

        // Run 80 frames (800ms) of stationary noise; measure last 20 frames after VAD gate closes
        for frame_idx in 0..80 {
            let mut noisy = [0.0f32; DFN_HOP_SIZE];
            for s in noisy.iter_mut() {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let rand_unit = ((seed >> 8) as f32 / (1u32 << 24) as f32) * 2.0 - 1.0;
                *s = rand_unit * 0.15;
            }
            let _res = proc.process_frame_48k(
                &noisy,
                None,
                None,
                &mut raw_out,
                &mut enh_out,
                &mut clean_out,
            );

            if frame_idx >= 60 {
                for i in 0..DFN_HOP_SIZE {
                    in_energy += (raw_out[i] as f64).powi(2);
                    out_energy += (clean_out[i] as f64).powi(2);
                }
            }
        }

        let in_rms = (in_energy / (20.0 * DFN_HOP_SIZE as f64)).sqrt();
        let out_rms = (out_energy / (20.0 * DFN_HOP_SIZE as f64)).sqrt();
        let reduction_db = 20.0 * (in_rms / out_rms.max(1e-9)).log10();

        assert!(
            reduction_db > 40.0,
            "Expected >40 dB combined DFN3 + VAD suppression on pure noise, got {:.2} dB",
            reduction_db
        );
    }

    #[test]
    fn test_low_latency_dfn3_ll_clipping_and_mute() {
        let mut proc = NoiseProcessor::new(
            ModelVariant::LowLatency,
            65.0,
            0.02,
            -10.0,
            false,
            -5.0,
            true,
            false,
            false,
            true,
            false,
            0.0,
        )
        .expect("Failed to load LowLatency DeepFilterNet3_ll");

        let mut raw_out = [0.0f32; DFN_HOP_SIZE];
        let mut enh_out = [0.0f32; DFN_HOP_SIZE];
        let mut final_out = [0.0f32; DFN_HOP_SIZE];

        // Overdriven 440Hz sine (+12 dB gain on 0.5 amplitude -> peak ~2.0 > 0.92 threshold)
        proc.set_input_gain_db(12.0);
        let mut hot = [0.0f32; DFN_HOP_SIZE];
        for (i, s) in hot.iter_mut().enumerate() {
            let t = i as f32 / DFN_SAMPLE_RATE as f32;
            *s = (2.0 * std::f32::consts::PI * 440.0 * t).sin() * 0.5;
        }
        let res_hot =
            proc.process_frame_48k(&hot, None, None, &mut raw_out, &mut enh_out, &mut final_out);
        assert!(
            res_hot.clipped,
            "Expected clipping flag on overdriven input"
        );
        for &s in &final_out {
            assert!(
                s.abs() <= 1.0,
                "Soft limiter must keep samples within [-1, 1]"
            );
        }

        // Enable mute: frame 1 fades down, frame 2 is completely silent
        proc.set_mic_muted(true);
        let _ =
            proc.process_frame_48k(&hot, None, None, &mut raw_out, &mut enh_out, &mut final_out);
        let res_muted =
            proc.process_frame_48k(&hot, None, None, &mut raw_out, &mut enh_out, &mut final_out);
        assert!(
            !res_muted.clipped,
            "Muted state should not emit clipping alerts"
        );
        let max_abs = final_out.iter().fold(0.0f32, |acc, &x| acc.max(x.abs()));
        assert_eq!(max_abs, 0.0, "Muted output must be completely silent");
    }

    #[test]
    fn test_muted_startup_and_nan_inf_safety() {
        let mut proc = NoiseProcessor::new(
            ModelVariant::LowLatency,
            65.0,
            0.0,
            -16.0,
            true,
            -5.0,
            true,
            false,
            false,
            true,
            true, // Start muted!
            6.0,
        )
        .expect("Failed to load LowLatency DeepFilterNet3_ll");

        let mut raw_out = [0.0f32; DFN_HOP_SIZE];
        let mut enh_out = [0.0f32; DFN_HOP_SIZE];
        let mut final_out = [0.0f32; DFN_HOP_SIZE];

        // Frame 1 with loud sine while muted must leak ZERO samples
        let mut loud = [0.0f32; DFN_HOP_SIZE];
        for (i, s) in loud.iter_mut().enumerate() {
            let t = i as f32 / DFN_SAMPLE_RATE as f32;
            *s = (2.0 * std::f32::consts::PI * 440.0 * t).sin() * 0.6;
        }
        let res1 = proc.process_frame_48k(
            &loud,
            None,
            None,
            &mut raw_out,
            &mut enh_out,
            &mut final_out,
        );
        assert!(!res1.clipped);
        let max_abs = final_out.iter().fold(0.0f32, |acc, &x| acc.max(x.abs()));
        assert_eq!(
            max_abs, 0.0,
            "Muted processor startup must not leak any audio on frame 1"
        );

        // Unmute and inject NaN / +-Inf samples: output must remain finite and bounded
        proc.set_mic_muted(false);
        let mut bad = [0.0f32; DFN_HOP_SIZE];
        bad[0] = f32::NAN;
        bad[1] = f32::INFINITY;
        bad[2] = f32::NEG_INFINITY;
        let _ =
            proc.process_frame_48k(&bad, None, None, &mut raw_out, &mut enh_out, &mut final_out);
        for &s in &final_out {
            assert!(s.is_finite() && s.abs() <= 1.0);
        }
    }

    #[test]
    fn test_vad_gate_flushes_denormals_and_gain_smooths() {
        let mut gate = VadGate::new(true, -5.0);
        gate.envelope_gain = 1.0;
        gate.is_open = false;
        let mut buf = [0.5f32; DFN_HOP_SIZE];
        for _ in 0..800 {
            gate.apply_envelope_for(&mut buf, 65.0, false);
        }
        assert_eq!(
            gate.envelope_gain, 0.0,
            "VadGate envelope must snap cleanly to 0.0 instead of decaying into denormals"
        );
    }

    #[test]
    fn test_quiet_distant_speech_preserved_without_dead_zone() {
        // Verifies PreDfnNormalizer eliminates DeepFilterNet3's -40..-55 dBFS dead zone
        // (e.g. dynamic microphones like Shure MV7 on macOS) while keeping pure quiet room
        // noise suppressed and preserving unity gain without clipping on sudden loud transients.
        let mut proc = NoiseProcessor::new(
            ModelVariant::Standard,
            24.0,
            0.0,
            -16.0,
            false,
            -5.0,
            true,
            false,
            false,
            true,
            false,
            0.0,
        )
        .expect("Failed to load Standard DeepFilterNet3");

        let speech_rms_db = -45.0f32;
        let speech_amp = 10.0f32.powf((speech_rms_db + 12.2) / 20.0);
        let noise_amp = 10.0f32.powf((speech_rms_db - 20.0 + 4.8) / 20.0);
        let mut seed = 0x1234_5678u32;
        let mut raw = [0.0f32; DFN_HOP_SIZE];
        let mut enh = [0.0f32; DFN_HOP_SIZE];
        let mut out = [0.0f32; DFN_HOP_SIZE];

        // 1. Warm up on 2s of quiet room noise (-65 dBFS)
        for _ in 0..200 {
            let mut nbuf = [0.0f32; DFN_HOP_SIZE];
            for s in nbuf.iter_mut() {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let rnd = ((seed >> 8) as f32 / (1u32 << 24) as f32) * 2.0 - 1.0;
                *s = rnd * noise_amp;
            }
            let _ = proc.process_frame_48k(&nbuf, None, None, &mut raw, &mut enh, &mut out);
        }

        // 2. Feed 2.5s of quiet -45 dBFS speech bursts (without PreDfnNormalizer, DFN3 drops by -24 dB)
        let mut in_sq = 0.0f64;
        let mut out_sq = 0.0f64;
        let mut cnt = 0usize;
        for f in 0..250 {
            let mut buf = [0.0f32; DFN_HOP_SIZE];
            let t_frame = f as f32 * 0.01;
            let cyc = t_frame % 0.9;
            let env = if cyc < 0.6 {
                (std::f32::consts::PI * cyc / 0.6).sin().powf(0.4)
            } else {
                0.0
            };
            let f0 = 135.0 + 25.0 * (t_frame * 2.1).sin();
            for (i, s) in buf.iter_mut().enumerate() {
                let t = (f * DFN_HOP_SIZE + i) as f32 / DFN_SAMPLE_RATE as f32;
                let mut voice = 0.0f32;
                for h in 1..=20 {
                    let freq = f0 * h as f32;
                    let f1 = (-((freq - 520.0) / 180.0).powi(2)).exp();
                    let f2 = 0.7 * (-((freq - 1550.0) / 280.0).powi(2)).exp();
                    let f3 = 0.35 * (-((freq - 2600.0) / 400.0).powi(2)).exp();
                    let w = (0.25 / h as f32) + f1 + f2 + f3;
                    voice += w * (2.0 * std::f32::consts::PI * freq * t).sin();
                }
                voice *= 0.18 * env * speech_amp;
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let rnd = ((seed >> 8) as f32 / (1u32 << 24) as f32) * 2.0 - 1.0;
                *s = voice + rnd * noise_amp;
            }
            let _ = proc.process_frame_48k(&buf, None, None, &mut raw, &mut enh, &mut out);
            if cyc > 0.1 && cyc < 0.55 {
                cnt += 1;
                for i in 0..DFN_HOP_SIZE {
                    in_sq += (raw[i] as f64).powi(2);
                    out_sq += (out[i] as f64).powi(2);
                }
            }
        }
        let in_db = 10.0 * (in_sq / (cnt * DFN_HOP_SIZE) as f64).max(1e-18).log10();
        let out_db = 10.0 * (out_sq / (cnt * DFN_HOP_SIZE) as f64).max(1e-18).log10();
        let delta_db = out_db - in_db;
        assert!(
            delta_db > -13.0,
            "Quiet -45 dBFS speech fell into DFN3 dead zone (delta={:.1} dB; expected > -13 dB)",
            delta_db
        );

        // 3. Sudden loud shout (-6 dBFS) immediately after quiet audio must stay finite & unclipped
        let mut loud = [0.0f32; DFN_HOP_SIZE];
        for (i, s) in loud.iter_mut().enumerate() {
            let t = i as f32 / DFN_SAMPLE_RATE as f32;
            *s = (2.0 * std::f32::consts::PI * 300.0 * t).sin() * 0.5;
        }
        for _ in 0..5 {
            let _ = proc.process_frame_48k(&loud, None, None, &mut raw, &mut enh, &mut out);
            assert!(out.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
        }
    }

    #[test]
    fn test_speaker_gate_smoothly_silences_rejected_voice_and_preserves_pre_gate_tap() {
        let mut proc = NoiseProcessor::new(
            ModelVariant::LowLatency,
            18.0,
            0.0,
            -16.0,
            false,
            -5.0,
            true,
            true, // AGC enabled: must NOT boost rejected voice
            false,
            true,
            false,
            0.0,
        )
        .expect("load LowLatency DFN3");

        let mut pre_tap = [0.0f32; DFN_HOP_SIZE];
        let mut raw = [0.0f32; DFN_HOP_SIZE];
        let mut enh = [0.0f32; DFN_HOP_SIZE];
        let mut out = [0.0f32; DFN_HOP_SIZE];

        // Reject speaker via speaker gate: output fades smoothly to 0.0 while pre-gate tap stays intact
        proc.set_speaker_gate(true, false);
        for f in 0..20 {
            let mut voice = [0.0f32; DFN_HOP_SIZE];
            let f0 = 140.0 + 20.0 * (f as f32 * 0.25).sin();
            for (i, s) in voice.iter_mut().enumerate() {
                let t = (f * DFN_HOP_SIZE + i) as f32 / DFN_SAMPLE_RATE as f32;
                let mut v = 0.0f32;
                for h in 1..=12 {
                    v += (2.0 * std::f32::consts::PI * (f0 * h as f32) * t).sin() / (h as f32);
                }
                *s = v * 0.12;
            }
            let _ = proc.process_frame_48k(
                &voice,
                None,
                Some(&mut pre_tap),
                &mut raw,
                &mut enh,
                &mut out,
            );
        }
        let max_out = out.iter().fold(0.0f32, |a, &x| a.max(x.abs()));
        let max_tap = pre_tap.iter().fold(0.0f32, |a, &x| a.max(x.abs()));
        assert_eq!(
            max_out, 0.0,
            "Rejected speaker output must fade cleanly to exact 0.0"
        );
        assert!(
            max_tap > 0.01,
            "Pre-gate tap must keep active audio so enrolled user re-entry can be detected (got {})",
            max_tap
        );
    }

    #[test]
    fn test_mouse_clicks_wheel_and_scrape_suppressed_while_preserving_speech() {
        let mut proc = NoiseProcessor::new(
            ModelVariant::Standard,
            65.0,
            0.0,
            -16.0,
            true,
            -5.0,
            true,
            false,
            false,
            true,
            false,
            0.0,
        )
        .expect("load Standard DFN3");

        let mut raw = [0.0f32; DFN_HOP_SIZE];
        let mut enh = [0.0f32; DFN_HOP_SIZE];
        let mut out = [0.0f32; DFN_HOP_SIZE];

        // 1. Establish realistic normal speech reference (-16 dBFS) then settle into silence
        for f in 0..40 {
            let mut voice = [0.0f32; DFN_HOP_SIZE];
            for (i, s) in voice.iter_mut().enumerate() {
                let t = (f * DFN_HOP_SIZE + i) as f32 / DFN_SAMPLE_RATE as f32;
                let mut v = 0.0f32;
                for h in 1..=14 {
                    v += (2.0 * std::f32::consts::PI * (145.0 * h as f32) * t).sin() / (h as f32);
                }
                *s = v * 0.14;
            }
            let _ = proc.process_frame_48k(&voice, None, None, &mut raw, &mut enh, &mut out);
        }
        let silence = [0.0002_f32; DFN_HOP_SIZE];
        for _ in 0..45 {
            let _ = proc.process_frame_48k(&silence, None, None, &mut raw, &mut enh, &mut out);
        }

        // 2. Mechanical mouse microswitch clicks + 11 Hz scroll-wheel detents during non-speech:
        //    each impulse is a sharp 1.5ms 3.4kHz + 7.1kHz burst + 90Hz desk thump.
        let mut click_out_peak = 0.0f32;
        for f in 0..60 {
            let mut buf = [0.0f32; DFN_HOP_SIZE];
            let has_tick = f % 9 == 0; // ~11 ticks/sec scroll wheel / repeated clicks
            for (i, s) in buf.iter_mut().enumerate() {
                if has_tick && (120..210).contains(&i) {
                    let dt = (i - 120) as f32 / DFN_SAMPLE_RATE as f32;
                    let env = (-dt * 1400.0).exp();
                    let hf = (2.0 * std::f32::consts::PI * 3400.0 * dt).sin() * 0.6
                        + (2.0 * std::f32::consts::PI * 7100.0 * dt).sin() * 0.4;
                    let thump = (2.0 * std::f32::consts::PI * 90.0 * dt).sin() * 0.25;
                    *s = (hf + thump) * env * 0.18;
                } else {
                    *s = 0.00015;
                }
            }
            let res = proc.process_frame_48k(&buf, None, None, &mut raw, &mut enh, &mut out);
            assert!(
                !res.vad_speaking,
                "Mouse click / scroll wheel tick at frame {} must NOT open VAD gate",
                f
            );
            for &y in &out {
                click_out_peak = click_out_peak.max(y.abs());
            }
        }
        assert!(
            click_out_peak < 1e-4,
            "Expected complete gating of mouse clicks & scroll wheel, got peak {}",
            click_out_peak
        );

        // 3. PTFE mousepad skate movement scrape (-48 dBFS high-frequency broadband friction):
        let mut seed = 0x9E37_79B9_u32;
        let mut prev_rnd = 0.0f32;
        for f in 0..30 {
            let mut scrape = [0.0f32; DFN_HOP_SIZE];
            for s in scrape.iter_mut() {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let rnd = ((seed >> 8) as f32 / (1u32 << 24) as f32) * 2.0 - 1.0;
                // High-passed friction (> 2.5 kHz) mimicking mouse sliding on cloth/hard pad
                let hp_fric = rnd - 0.85 * prev_rnd;
                prev_rnd = rnd;
                *s = hp_fric * 0.004;
            }
            let res = proc.process_frame_48k(&scrape, None, None, &mut raw, &mut enh, &mut out);
            assert!(
                !res.vad_speaking,
                "Mouse movement friction at frame {} must NOT open VAD gate",
                f
            );
        }

        // 4. Genuine speech re-entry must still open briskly and pass clearly!
        let mut speech_opened = false;
        let mut speech_out_rms_sq = 0.0f64;
        for f in 0..25 {
            let mut voice = [0.0f32; DFN_HOP_SIZE];
            for (i, s) in voice.iter_mut().enumerate() {
                let t = (f * DFN_HOP_SIZE + i) as f32 / DFN_SAMPLE_RATE as f32;
                let mut v = 0.0f32;
                for h in 1..=14 {
                    v += (2.0 * std::f32::consts::PI * (150.0 * h as f32) * t).sin() / (h as f32);
                }
                *s = v * 0.14;
            }
            let res = proc.process_frame_48k(&voice, None, None, &mut raw, &mut enh, &mut out);
            if res.vad_speaking {
                speech_opened = true;
            }
            if f >= 8 {
                for &y in &out {
                    speech_out_rms_sq += (y as f64) * (y as f64);
                }
            }
        }
        let speech_rms = (speech_out_rms_sq / (17 * DFN_HOP_SIZE) as f64).sqrt();
        assert!(speech_opened && speech_rms > 0.03);
    }

    fn synth_sibilant_s(frames: usize, rms_db: f32, seed_init: u32) -> Vec<[f32; DFN_HOP_SIZE]> {
        // Realistic unvoiced alveolar fricative `/s/`:
        // 3.5-8.5 kHz sibilant turbulence + subtle 1.8-2.6 kHz vocal-tract transition energy
        // (real human `/s/` before `/o/` carries lip-rounding / vocal-tract resonances, unlike flat white noise).
        let w1 = 2.0 * std::f32::consts::PI * 6200.0 / DFN_SAMPLE_RATE as f32;
        let a1_bp = w1.sin() / (2.0 * 1.1);
        let w2 = 2.0 * std::f32::consts::PI * 2400.0 / DFN_SAMPLE_RATE as f32;
        let a2_bp = w2.sin() / (2.0 * 1.6);

        let mut s1 = (0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32);
        let mut s2 = (0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32);
        let mut seed = seed_init;

        let mut raw_frames = Vec::with_capacity(frames);
        let mut sum_sq = 0.0_f64;
        for f in 0..frames {
            let mut buf = [0.0_f32; DFN_HOP_SIZE];
            for (i, s) in buf.iter_mut().enumerate() {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let x0 = ((seed >> 8) as f32 / (1u32 << 24) as f32) * 2.0 - 1.0;

                let y1 =
                    (a1_bp * x0 - a1_bp * s1.1 - (-2.0 * w1.cos()) * s1.2 - (1.0 - a1_bp) * s1.3)
                        / (1.0 + a1_bp);
                s1 = (x0, s1.0, y1, s1.2);

                let y2 =
                    (a2_bp * x0 - a2_bp * s2.1 - (-2.0 * w2.cos()) * s2.2 - (1.0 - a2_bp) * s2.3)
                        / (1.0 + a2_bp);
                s2 = (x0, s2.0, y2, s2.2);

                let t = (f * DFN_HOP_SIZE + i) as f32 / DFN_SAMPLE_RATE as f32;
                let mod_env = 0.75 + 0.25 * (2.0 * std::f32::consts::PI * 35.0 * t).sin();
                // Natural lip-rounded `/s/` transition (weak 2.4 kHz resonance + dominant 6.2 kHz frication)
                let val = (y1 * 0.85 + y2 * 0.35) * mod_env;
                *s = val;
                sum_sq += (val as f64) * (val as f64);
            }
            raw_frames.push(buf);
        }
        let cur_rms = (sum_sq / (frames * DFN_HOP_SIZE) as f64).sqrt().max(1e-12) as f32;
        let target_rms = 10.0_f32.powf(rms_db / 20.0);
        let scale = target_rms / cur_rms;
        for buf in raw_frames.iter_mut() {
            for s in buf.iter_mut() {
                *s *= scale;
            }
        }
        raw_frames
    }

    fn synth_vowel_o(frames: usize, rms_db: f32) -> Vec<[f32; DFN_HOP_SIZE]> {
        let mut out = Vec::with_capacity(frames);
        let mut sum_sq = 0.0_f64;
        for f in 0..frames {
            let mut buf = [0.0_f32; DFN_HOP_SIZE];
            for (i, s) in buf.iter_mut().enumerate() {
                let t = (f * DFN_HOP_SIZE + i) as f32 / DFN_SAMPLE_RATE as f32;
                let mut v = 0.0_f32;
                for h in 1..=18 {
                    let freq = 140.0 * h as f32;
                    let f1 = (-((freq - 480.0) / 140.0).powi(2)).exp();
                    let f2 = 0.65 * (-((freq - 880.0) / 180.0).powi(2)).exp();
                    let f3 = 0.25 * (-((freq - 2450.0) / 300.0).powi(2)).exp();
                    let w = (0.2 / h as f32) + f1 + f2 + f3;
                    v += w * (2.0 * std::f32::consts::PI * freq * t).sin();
                }
                *s = v;
                sum_sq += (v as f64) * (v as f64);
            }
            out.push(buf);
        }
        let cur_rms = (sum_sq / (frames * DFN_HOP_SIZE) as f64).sqrt().max(1e-12) as f32;
        let target_rms = 10.0_f32.powf(rms_db / 20.0);
        let scale = target_rms / cur_rms;
        for buf in out.iter_mut() {
            for s in buf.iter_mut() {
                *s *= scale;
            }
        }
        out
    }

    fn synth_room_noise(frames: usize, rms_db: f32, seed_init: u32) -> Vec<[f32; DFN_HOP_SIZE]> {
        let mut seed = seed_init;
        let mut out = Vec::with_capacity(frames);
        let mut sum_sq = 0.0_f64;
        for _ in 0..frames {
            let mut buf = [0.0_f32; DFN_HOP_SIZE];
            for s in buf.iter_mut() {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let v = ((seed >> 8) as f32 / (1u32 << 24) as f32) * 2.0 - 1.0;
                *s = v;
                sum_sq += (v as f64) * (v as f64);
            }
            out.push(buf);
        }
        let cur_rms = (sum_sq / (frames * DFN_HOP_SIZE) as f64).sqrt().max(1e-12) as f32;
        let scale = 10.0_f32.powf(rms_db / 20.0) / cur_rms;
        for buf in out.iter_mut() {
            for s in buf.iter_mut() {
                *s *= scale;
            }
        }
        out
    }

    fn synth_aspirated_h(frames: usize, rms_db: f32, seed_init: u32) -> Vec<[f32; DFN_HOP_SIZE]> {
        // Unvoiced glottal fricative `/h/`: broadband breathiness shaped around 1.2-3.0 kHz
        let w = 2.0 * std::f32::consts::PI * 1900.0 / DFN_SAMPLE_RATE as f32;
        let a_bp = w.sin() / (2.0 * 0.9);
        let mut st = (0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32);
        let mut seed = seed_init;
        let mut out = Vec::with_capacity(frames);
        let mut sum_sq = 0.0_f64;
        for _ in 0..frames {
            let mut buf = [0.0_f32; DFN_HOP_SIZE];
            for s in buf.iter_mut() {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let x0 = ((seed >> 8) as f32 / (1u32 << 24) as f32) * 2.0 - 1.0;
                let y = (a_bp * x0 - a_bp * st.1 - (-2.0 * w.cos()) * st.2 - (1.0 - a_bp) * st.3)
                    / (1.0 + a_bp);
                st = (x0, st.0, y, st.2);
                *s = y;
                sum_sq += (y as f64) * (y as f64);
            }
            out.push(buf);
        }
        let cur_rms = (sum_sq / (frames * DFN_HOP_SIZE) as f64).sqrt().max(1e-12) as f32;
        let scale = 10.0_f32.powf(rms_db / 20.0) / cur_rms;
        for buf in out.iter_mut() {
            for s in buf.iter_mut() {
                *s *= scale;
            }
        }
        out
    }

    #[test]
    fn test_declicker_preserves_sustained_sibilant_and_suppresses_clicks() {
        let mut declicker = MechanicalDeclicker::new();
        let silence = [0.0001_f32; DFN_HOP_SIZE];
        for _ in 0..50 {
            let mut s = silence;
            declicker.process_frame(&mut s);
        }

        // 1. Sustained 100ms `/s/` immediately after silence must NOT be latched/attenuated
        let s_frames = synth_sibilant_s(10, -34.0, 0xCAFE_BABE);
        let mut in_sq = 0.0_f64;
        let mut out_sq = 0.0_f64;
        for f in &s_frames {
            let mut buf = *f;
            for &x in &buf {
                in_sq += (x as f64) * (x as f64);
            }
            declicker.process_frame(&mut buf);
            for &y in &buf {
                out_sq += (y as f64) * (y as f64);
            }
        }
        let drop_db = 10.0 * (out_sq / in_sq.max(1e-18)).max(1e-18).log10();
        assert!(
            drop_db > -1.5,
            "MechanicalDeclicker must pass sustained /s/ without latching (got {:.2} dB)",
            drop_db
        );

        // 2. Re-settle silence (180 frames = 1.8s so hp_env_sq decays back to floor), then inject 1.5ms click
        for _ in 0..180 {
            let mut s = silence;
            declicker.process_frame(&mut s);
        }
        let mut click = [0.0_f32; DFN_HOP_SIZE];
        for (offset, slot) in click[120..192].iter_mut().enumerate() {
            let dt = offset as f32 / DFN_SAMPLE_RATE as f32;
            let env = (-dt * 1500.0).exp();
            let v = ((2.0 * std::f32::consts::PI * 4200.0 * dt).sin() * 0.7
                + (2.0 * std::f32::consts::PI * 7600.0 * dt).sin() * 0.3)
                * env
                * 0.20;
            *slot = v;
        }
        let mut click_in_sq = 0.0_f64;
        for &x in &click {
            click_in_sq += (x as f64) * (x as f64);
        }
        let click_tail_in_sq: f64 = click[144..192]
            .iter()
            .map(|&x| (x as f64) * (x as f64))
            .sum();
        declicker.process_frame(&mut click);
        let click_out_sq: f64 = click.iter().map(|&x| (x as f64) * (x as f64)).sum();
        let click_tail_out_sq: f64 = click[144..192]
            .iter()
            .map(|&x| (x as f64) * (x as f64))
            .sum();
        let click_drop_db = 10.0 * (click_out_sq / click_in_sq.max(1e-18)).max(1e-18).log10();
        let click_tail_drop_db = 10.0
            * (click_tail_out_sq / click_tail_in_sq.max(1e-18))
                .max(1e-18)
                .log10();
        assert!(
            click_drop_db < -3.5 && click_tail_drop_db < -6.0,
            "MechanicalDeclicker must suppress 1.5ms click (total={:.2} dB, tail={:.2} dB)",
            click_drop_db,
            click_tail_drop_db
        );

        // 3. Click on -70 dBFS faint hiss must NOT be bypassed by low floor
        for _ in 0..180 {
            let mut hiss = [0.0_f32; DFN_HOP_SIZE];
            for (i, s) in hiss.iter_mut().enumerate() {
                *s = ((i as f32 * 0.7).sin()) * 0.00045;
            }
            declicker.process_frame(&mut hiss);
        }
        let mut hiss_click = [0.0_f32; DFN_HOP_SIZE];
        for (i, s) in hiss_click.iter_mut().enumerate() {
            *s = ((i as f32 * 0.7).sin()) * 0.00045;
        }
        for (offset, slot) in hiss_click[120..192].iter_mut().enumerate() {
            let dt = offset as f32 / DFN_SAMPLE_RATE as f32;
            *slot += (2.0 * std::f32::consts::PI * 4500.0 * dt).sin() * (-dt * 1500.0).exp() * 0.20;
        }
        let hc_in: f64 = hiss_click[144..192]
            .iter()
            .map(|&x| (x as f64).powi(2))
            .sum();
        declicker.process_frame(&mut hiss_click);
        let hc_out: f64 = hiss_click[144..192]
            .iter()
            .map(|&x| (x as f64).powi(2))
            .sum();
        let hc_drop_db = 10.0 * (hc_out / hc_in.max(1e-18)).max(1e-18).log10();
        assert!(
            hc_drop_db < -6.0,
            "Click over -70 dBFS hiss must still be suppressed (got {:.2} dB)",
            hc_drop_db
        );

        // 4. 5ms decaying tail click & two discrete clicks in 1 frame must NOT trigger sustained HF bypass
        for _ in 0..180 {
            let mut s = silence;
            declicker.process_frame(&mut s);
        }
        let mut two_clicks = [0.0_f32; DFN_HOP_SIZE];
        for (offset, slot) in two_clicks[60..140].iter_mut().enumerate() {
            let dt = offset as f32 / DFN_SAMPLE_RATE as f32;
            *slot = (2.0 * std::f32::consts::PI * 5200.0 * dt).sin() * (-dt * 1100.0).exp() * 0.20;
        }
        for (offset, slot) in two_clicks[300..380].iter_mut().enumerate() {
            let dt = offset as f32 / DFN_SAMPLE_RATE as f32;
            *slot = (2.0 * std::f32::consts::PI * 5200.0 * dt).sin() * (-dt * 1100.0).exp() * 0.20;
        }
        let tc_in: f64 = two_clicks.iter().map(|&x| (x as f64).powi(2)).sum();
        declicker.process_frame(&mut two_clicks);
        let tc_out: f64 = two_clicks.iter().map(|&x| (x as f64).powi(2)).sum();
        let tc_drop_db = 10.0 * (tc_out / tc_in.max(1e-18)).max(1e-18).log10();
        assert!(
            tc_drop_db < -3.0,
            "Discrete 2-click burst in one frame must be suppressed (got {:.2} dB)",
            tc_drop_db
        );
    }

    fn run_sibilant_so_e2e_with(
        variant: ModelVariant,
        atten_lim_db: f32,
        pf_beta: f32,
        min_db_thresh: f32,
        vad_thresh_db: f32,
        s_rms_db: f32,
    ) -> (usize, f64, f64) {
        let mut proc = NoiseProcessor::new(
            variant,
            atten_lim_db,
            pf_beta,
            min_db_thresh,
            true,
            vad_thresh_db,
            true,
            false,
            false,
            true,
            false,
            0.0,
        )
        .expect("load DFN3");

        let mut raw = [0.0_f32; DFN_HOP_SIZE];
        let mut enh = [0.0_f32; DFN_HOP_SIZE];
        let mut out = [0.0_f32; DFN_HOP_SIZE];

        // Warm up with speech then settle into realistic -68 dBFS room noise so VAD gate closes
        for f in &synth_vowel_o(30, -20.0) {
            let _ = proc.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
        }
        let room_noise = synth_room_noise(80, -68.0, 0x1357_2468);
        for f in &room_noise {
            let _ = proc.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
        }

        // Feed 10 frames (100ms) /s/ followed by 20 frames (200ms) /o/
        let s_frames = synth_sibilant_s(10, s_rms_db, 0xCAFE_BABE);
        let o_frames = synth_vowel_o(20, -20.0);
        let total_latency_frames = (proc.algorithmic_latency_ms() / 10.0).round() as usize;

        let mut all_in = Vec::with_capacity(40);
        all_in.extend_from_slice(&s_frames);
        all_in.extend_from_slice(&o_frames);
        all_in.extend_from_slice(&synth_room_noise(10, -68.0, 0x9999_1111));

        let mut outputs = Vec::with_capacity(all_in.len());
        let mut vad_flags = Vec::with_capacity(all_in.len());
        for f in &all_in {
            let res = proc.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
            outputs.push(out);
            vad_flags.push(res.vad_speaking);
        }

        // Align output window with algorithmic latency (hop + lookahead + pre-roll)
        let align_offset = total_latency_frames.saturating_sub(1);
        let mut s_out_sq = 0.0_f64;
        let mut s_open_frames = 0usize;
        for idx in 0..s_frames.len() {
            let out_idx = idx + align_offset;
            if vad_flags[out_idx] {
                s_open_frames += 1;
            }
            for &y in &outputs[out_idx] {
                s_out_sq += (y as f64) * (y as f64);
            }
        }
        let s_out_rms_db = 10.0
            * (s_out_sq / (s_frames.len() * DFN_HOP_SIZE) as f64)
                .max(1e-18)
                .log10();

        let mut o_out_sq = 0.0_f64;
        for idx in 0..6 {
            let out_idx = s_frames.len() + idx + align_offset;
            for &y in &outputs[out_idx] {
                o_out_sq += (y as f64) * (y as f64);
            }
        }
        let o_head_rms_db = 10.0 * (o_out_sq / (6 * DFN_HOP_SIZE) as f64).max(1e-18).log10();

        (s_open_frames, s_out_rms_db, o_head_rms_db)
    }

    #[test]
    fn test_word_initial_sibilant_so_preserved_across_models_and_levels() {
        // Test with real MicProfile::default() parameters (atten=65, pf_beta=0.0, min_db_thresh=-16.0, vad=-5.0)
        for &variant in &[ModelVariant::Standard, ModelVariant::LowLatency] {
            for &s_rms_db in &[-34.0_f32, -40.0_f32] {
                let (open_frames, s_out_db, o_head_db) =
                    run_sibilant_so_e2e_with(variant, 65.0, 0.0, -16.0, -5.0, s_rms_db);
                assert!(
                    open_frames >= 6,
                    "{:?} ({:.0} dBFS /s/): expected >=6 open frames in /s/ (not just pre-roll tail), got {} (s_out={:.1} dBFS)",
                    variant, s_rms_db, open_frames, s_out_db
                );
                assert!(
                    s_out_db > (s_rms_db as f64 - 16.0),
                    "{:?} ({:.0} dBFS /s/): /s/ energy collapsed to {:.1} dBFS",
                    variant,
                    s_rms_db,
                    s_out_db
                );
                assert!(
                    o_head_db > -28.0,
                    "{:?} ({:.0} dBFS /s/): /o/ onset attenuated to {:.1} dBFS",
                    variant,
                    s_rms_db,
                    o_head_db
                );
            }
        }

        // Also check Natural (24 dB) & Max (100 dB) presets and slider extremes (-15.0 / +2.0)
        for &(atten, pf_beta, thresh) in &[
            (24.0_f32, 0.0_f32, -5.0_f32),
            (100.0, 0.015, -5.0),
            (65.0, 0.0, -15.0),
            (65.0, 0.0, 2.0),
        ] {
            let (open_frames, s_out_db, _) = run_sibilant_so_e2e_with(
                ModelVariant::Standard,
                atten,
                pf_beta,
                -16.0,
                thresh,
                -34.0,
            );
            assert!(
                open_frames >= 5 && s_out_db > -52.0,
                "Preset (atten={}, pf={}, thr={}) failed /so/: open={}/10, s_out={:.1}",
                atten,
                pf_beta,
                thresh,
                open_frames,
                s_out_db
            );
        }
    }

    #[test]
    fn test_word_initial_stop_t_and_aspirated_h_preserved() {
        for &variant in &[ModelVariant::Standard, ModelVariant::LowLatency] {
            let mut proc = NoiseProcessor::new(
                variant, 65.0, 0.0, -16.0, true, -5.0, true, false, false, true, false, 0.0,
            )
            .expect("load DFN3");
            let mut raw = [0.0_f32; DFN_HOP_SIZE];
            let mut enh = [0.0_f32; DFN_HOP_SIZE];
            let mut out = [0.0_f32; DFN_HOP_SIZE];

            for f in &synth_vowel_o(30, -20.0) {
                let _ = proc.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
            }
            for f in &synth_room_noise(80, -68.0, 0x2468_1357) {
                let _ = proc.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
            }

            // 1. `/t/` (15ms plosive burst) + 20ms VOT + 150ms `/o/` vowel
            let mut t_burst = [0.0_f32; DFN_HOP_SIZE];
            let mut seed = 0x55AA_33CC_u32;
            for (i, s) in t_burst.iter_mut().enumerate() {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let rnd = ((seed >> 8) as f32 / (1u32 << 24) as f32) * 2.0 - 1.0;
                *s = rnd * 0.04 * (-(i as f32) / 240.0).exp();
            }
            let vot = synth_room_noise(2, -68.0, 0x1111_2222);
            let vowel = synth_vowel_o(15, -20.0);

            let mut t_seq = Vec::new();
            t_seq.push(t_burst);
            t_seq.extend_from_slice(&vot);
            t_seq.extend_from_slice(&vowel);
            t_seq.extend_from_slice(&synth_room_noise(8, -68.0, 0x3333_4444));

            let align_offset =
                ((proc.algorithmic_latency_ms() / 10.0).round() as usize).saturating_sub(1);
            let mut t_outputs = Vec::new();
            for f in &t_seq {
                let _ = proc.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
                t_outputs.push(out);
            }
            // Strictly exclude vowel[0] (at align_offset + 3) so only `/t/` burst itself is measured
            let t_burst_peak = t_outputs[align_offset..align_offset + 2]
                .iter()
                .flat_map(|f| f.iter())
                .fold(0.0_f32, |a, &x| a.max(x.abs()));
            assert!(
                t_burst_peak > 5e-4,
                "{:?}: expected /t/ plosive burst rescued by pre-roll, got peak {}",
                variant,
                t_burst_peak
            );

            // Re-settle silence, then test 70ms `/h/` (-38 dBFS) + `/o/`
            for f in &synth_room_noise(80, -68.0, 0x7777_8888) {
                let _ = proc.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
            }
            let h_frames = synth_aspirated_h(7, -38.0, 0xBEEF_CAFE);
            let mut h_seq = Vec::new();
            h_seq.extend_from_slice(&h_frames);
            h_seq.extend_from_slice(&synth_vowel_o(15, -20.0));
            h_seq.extend_from_slice(&synth_room_noise(8, -68.0, 0xAAAA_BBBB));

            let mut h_sq = 0.0_f64;
            for (idx, f) in h_seq.iter().enumerate() {
                let _ = proc.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
                if idx >= align_offset && idx < align_offset + h_frames.len() {
                    for &y in &out {
                        h_sq += (y as f64) * (y as f64);
                    }
                }
            }
            let h_rms_db = 10.0
                * (h_sq / (h_frames.len() * DFN_HOP_SIZE) as f64)
                    .max(1e-18)
                    .log10();
            assert!(
                h_rms_db > -55.0,
                "{:?}: expected /h/ aspiration preserved, got {:.1} dBFS",
                variant,
                h_rms_db
            );
        }
    }

    #[test]
    fn test_keyboard_typing_single_and_burst_does_not_open_vad_gate() {
        for &variant in &[ModelVariant::Standard, ModelVariant::LowLatency] {
            let mut proc = NoiseProcessor::new(
                variant, 65.0, 0.0, -16.0, true, -5.0, true, false, false, true, false, 0.0,
            )
            .expect("load DFN3");
            let mut raw = [0.0_f32; DFN_HOP_SIZE];
            let mut enh = [0.0_f32; DFN_HOP_SIZE];
            let mut out = [0.0_f32; DFN_HOP_SIZE];

            for f in &synth_vowel_o(30, -20.0) {
                let _ = proc.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
            }
            for f in &synth_room_noise(80, -68.0, 0x4242_4242) {
                let _ = proc.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
            }

            // Simulate single keystroke + rapid burst typing (every 70ms = ~14 keys/sec)
            let mut key_peak = 0.0_f32;
            for f in 0..80 {
                let mut buf = [0.0_f32; DFN_HOP_SIZE];
                let is_key = f == 5 || (f >= 20 && f % 7 == 0);
                for (i, s) in buf.iter_mut().enumerate() {
                    if is_key && (80..240).contains(&i) {
                        let dt = (i - 80) as f32 / DFN_SAMPLE_RATE as f32;
                        let env = (-dt * 1200.0).exp();
                        let clack = (2.0 * std::f32::consts::PI * 3200.0 * dt).sin() * 0.55
                            + (2.0 * std::f32::consts::PI * 5800.0 * dt).sin() * 0.30
                            + (2.0 * std::f32::consts::PI * 75.0 * dt).sin() * 0.35;
                        *s = clack * env * 0.14;
                    } else {
                        *s = 0.0001;
                    }
                }
                let res = proc.process_frame_48k(&buf, None, None, &mut raw, &mut enh, &mut out);
                assert!(
                    !res.vad_speaking,
                    "{:?}: Keyboard typing at frame {} must NOT open VAD gate",
                    variant, f
                );
                for &y in &out {
                    key_peak = key_peak.max(y.abs());
                }
            }
            assert!(
                key_peak < 1e-4,
                "{:?}: Expected complete gating of keyboard typing, got peak {}",
                variant,
                key_peak
            );
        }
    }

    #[test]
    fn test_vad_disabled_bypass_zero_latency_and_silence_flag() {
        for &(variant, expected_off_ms) in &[
            (ModelVariant::Standard, 30.0_f32),
            (ModelVariant::LowLatency, 10.0_f32),
        ] {
            let mut proc = NoiseProcessor::new(
                variant, 65.0, 0.0, -16.0, false, -5.0, true, false, false, true, false, 0.0,
            )
            .expect("load DFN3");
            assert!(
                (proc.algorithmic_latency_ms() - expected_off_ms).abs() < 1e-3,
                "{:?}: VAD OFF latency should be {} ms, got {}",
                variant,
                expected_off_ms,
                proc.algorithmic_latency_ms()
            );

            let mut raw = [0.0_f32; DFN_HOP_SIZE];
            let mut enh = [0.0_f32; DFN_HOP_SIZE];
            let mut out = [0.0_f32; DFN_HOP_SIZE];
            let zero = [0.0_f32; DFN_HOP_SIZE];
            for f in 0..50 {
                let res = proc.process_frame_48k(&zero, None, None, &mut raw, &mut enh, &mut out);
                assert!(
                    !res.vad_speaking,
                    "{:?}: VAD OFF silence frame {} must report vad_speaking=false",
                    variant, f
                );
                assert!(!res.voice_gate_blocked);
            }

            // Dynamic toggle ON -> OFF during speech must remain clickless and finite
            proc.set_vad_gate(true, -5.0);
            assert!(proc.algorithmic_latency_ms() > expected_off_ms);
            let voice = synth_vowel_o(10, -20.0);
            for f in &voice {
                let _ = proc.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
            }
            let prev_last = out[DFN_HOP_SIZE - 1];
            proc.set_vad_gate(false, -5.0);
            let _ = proc.process_frame_48k(&voice[0], None, None, &mut raw, &mut enh, &mut out);
            assert!((proc.algorithmic_latency_ms() - expected_off_ms).abs() < 1e-3);
            let max_step = (out[0] - prev_last).abs();
            assert!(
                max_step < 0.35 && out.iter().all(|s| s.is_finite()),
                "{:?}: VAD toggle caused click step {}",
                variant,
                max_step
            );
        }
    }

    #[test]
    fn test_breath_sigh_steady_fan_and_continuous_so_cycle() {
        let mut proc = NoiseProcessor::new(
            ModelVariant::LowLatency,
            65.0,
            0.0,
            -16.0,
            true,
            -5.0,
            true,
            true, // AGC enabled to verify unvoiced breath does not pump gain
            false,
            true,
            false,
            0.0,
        )
        .expect("load LowLatency");
        let mut raw = [0.0_f32; DFN_HOP_SIZE];
        let mut enh = [0.0_f32; DFN_HOP_SIZE];
        let mut out = [0.0_f32; DFN_HOP_SIZE];

        // 1. Steady fan noise (-42 dBFS broadband) must stay gated
        for f in &synth_room_noise(60, -42.0, 0x1122_3344) {
            let _ = proc.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
        }
        for f in &synth_room_noise(40, -42.0, 0x5566_7788) {
            let res = proc.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
            assert!(
                !res.vad_speaking,
                "Steady -42 dBFS fan noise must not open VAD"
            );
        }

        // 1b. Even at slider minimum (-15.0 dB), steady -42 dBFS fan noise must NOT open VAD
        proc.set_vad_gate(true, -15.0);
        for f in &synth_room_noise(40, -42.0, 0x7777_1111) {
            let res = proc.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
            assert!(
                !res.vad_speaking,
                "Steady -42 dBFS fan noise must not open VAD even at -15.0 dB threshold"
            );
        }
        proc.set_vad_gate(true, -5.0);

        // Settle quiet room noise (-68 dBFS), then inject sustained 500ms unvoiced sigh (-42 dBFS):
        // must close mid-sigh (<= ~250ms) and must NOT pump VadAgc gain
        for f in &synth_room_noise(80, -68.0, 0x9988_7766) {
            let _ = proc.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
        }
        let sigh = synth_sibilant_s(50, -42.0, 0xABCD_1234);
        let mut sigh_tail_open = 0usize;
        let mut max_agc_pump_db = 0.0_f32;
        for (idx, f) in sigh.iter().enumerate() {
            let res = proc.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
            max_agc_pump_db = max_agc_pump_db.max(res.agc_gain_db.abs());
            if idx >= 35 && res.vad_speaking {
                sigh_tail_open += 1;
            }
        }
        for f in &synth_room_noise(20, -68.0, 0x1234_ABCD) {
            let res = proc.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
            max_agc_pump_db = max_agc_pump_db.max(res.agc_gain_db.abs());
        }
        assert_eq!(
            sigh_tail_open, 0,
            "Sustained 500ms unvoiced sigh must close mid-sigh instead of latching open"
        );
        assert!(
            max_agc_pump_db < 0.05,
            "Unvoiced breath/sigh must NOT pump VadAgc gain (got {:.3} dB)",
            max_agc_pump_db
        );

        // 2. Continuous cycle: speech -> silence -> `/so/` -> silence -> `/so/`
        let mut proc_cycle = NoiseProcessor::new(
            ModelVariant::Standard,
            65.0,
            0.0,
            -16.0,
            true,
            -5.0,
            true,
            false,
            false,
            true,
            false,
            0.0,
        )
        .expect("load Standard");
        for f in &synth_vowel_o(30, -20.0) {
            let _ = proc_cycle.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
        }
        let align_offset =
            ((proc_cycle.algorithmic_latency_ms() / 10.0).round() as usize).saturating_sub(1);
        for cycle in 0..2 {
            for f in &synth_room_noise(150, -68.0, 0x3141_5926 + cycle) {
                let _ = proc_cycle.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
            }
            let s_frames = synth_sibilant_s(6, -34.0, 0xCAFE_0000 + cycle);
            let o_frames = synth_vowel_o(30, -20.0);
            let mut s_open = 0usize;
            for (idx, f) in s_frames.iter().chain(o_frames.iter()).enumerate() {
                let res = proc_cycle.process_frame_48k(f, None, None, &mut raw, &mut enh, &mut out);
                if idx >= align_offset && idx < align_offset + s_frames.len() && res.vad_speaking {
                    s_open += 1;
                }
            }
            assert!(
                s_open >= 3,
                "Cycle {}: expected `/s/` rescued after silence, got {} open frames",
                cycle,
                s_open
            );
        }
    }
}
