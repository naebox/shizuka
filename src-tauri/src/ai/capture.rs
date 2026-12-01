use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle, Thread};
use std::time::{Duration, Instant};

use ringbuf::traits::Consumer;

use crate::ai::providers::SoundDiagnosisTelemetry;
use crate::audio::speaker::SPEAKER_FRAME_SAMPLES_16K;
use crate::config::MicProfile;
use crate::i18n::tr;

pub const SOUND_DIAG_CANCELLED_TOKEN: &str = "__SHIZUKA_DIAG_CANCELLED__";
pub const DICTATION_CANCELLED_TOKEN: &str = "__SHIZUKA_DICTATION_CANCELLED__";

/// Safety cap for a single dictation utterance: 3 minutes (`18,000` x 10ms frames @ 16 kHz).
pub const MAX_DICTATION_FRAMES: usize = 18_000;

const FLAG_MIC_ACTIVE: u8 = 0b01;
const FLAG_SPK_ACTIVE: u8 = 0b10;

/// Fixed-size 10ms (`160` samples @ `16 kHz`) frame pushed from `shizuka-rt-dsp`
/// to `shizuka-ai-tap` over a lock-free SPSC ring buffer.
#[derive(Clone, Copy)]
pub struct AiRtFrame {
    pub raw_16k: [f32; SPEAKER_FRAME_SAMPLES_16K],
    pub enh_16k: [f32; SPEAKER_FRAME_SAMPLES_16K],
    pub ref_16k: [f32; SPEAKER_FRAME_SAMPLES_16K],
    pub speech_active: bool,
    pub clipped: bool,
    pub lsnr_db: f32,
}

pub struct AiCaptureSharedState {
    pub want_capture: AtomicBool,
    pub diag_capturing: AtomicBool,
    pub diag_progress_pct: AtomicU8,
    pub dict_recording: AtomicBool,
    pub dict_processing: AtomicBool,
    pub dict_elapsed_ds: AtomicU32,
    pub replay_buffer_minutes: AtomicU8,
    pub replay_buffered_sec: AtomicU32,
    pub replay_processing: AtomicBool,
}

impl Default for AiCaptureSharedState {
    fn default() -> Self {
        Self {
            want_capture: AtomicBool::new(false),
            diag_capturing: AtomicBool::new(false),
            diag_progress_pct: AtomicU8::new(0),
            dict_recording: AtomicBool::new(false),
            dict_processing: AtomicBool::new(false),
            dict_elapsed_ds: AtomicU32::new(0),
            replay_buffer_minutes: AtomicU8::new(0),
            replay_buffered_sec: AtomicU32::new(0),
            replay_processing: AtomicBool::new(false),
        }
    }
}

pub struct CapturedDiagClip {
    pub raw_16k: Vec<f32>,
    pub enh_16k: Vec<f32>,
    pub telemetry: SoundDiagnosisTelemetry,
}

pub struct CapturedDictationClip {
    pub enh_16k: Vec<f32>,
    pub duration_sec: f32,
    pub is_silent: bool,
}

pub struct CapturedReplayClip {
    pub mixed_i16: Vec<i16>,
    pub duration_sec: f32,
    pub had_mic_speech: bool,
    pub had_remote_audio: bool,
    pub speaker_timeline: String,
    pub is_silent: bool,
}

enum AiTapCommand {
    AttachConsumer(Option<ringbuf::HeapCons<AiRtFrame>>),
    StartDiagCapture {
        duration_frames: usize,
        cur_profile: MicProfile,
        reply_tx: mpsc::SyncSender<Result<CapturedDiagClip, String>>,
    },
    CancelDiagCapture,
    StartDictation,
    FinishDictation {
        reply_tx: mpsc::SyncSender<Result<CapturedDictationClip, String>>,
    },
    CancelDictation,
    SetReplayBufferMinutes(u8),
    SnapshotReplay {
        reply_tx: mpsc::SyncSender<Result<CapturedReplayClip, String>>,
    },
    ClearReplayBuffer,
    Shutdown,
}

struct ActiveDiagJob {
    target_frames: usize,
    raw_16k: Vec<f32>,
    enh_16k: Vec<f32>,
    frame_sq_pairs: Vec<(f32, f32)>,
    speech_frames: u32,
    speech_raw_sq_sum: f64,
    speech_enh_sq_sum: f64,
    speech_samples: usize,
    speech_lsnr_sum: f64,
    clipped_frames: u32,
    lsnr_sum: f64,
    non_speech_sq_sum: f64,
    non_speech_samples: usize,
    started_at: Instant,
    cur_profile: MicProfile,
    reply_tx: mpsc::SyncSender<Result<CapturedDiagClip, String>>,
}

impl ActiveDiagJob {
    fn new(
        duration_frames: usize,
        cur_profile: MicProfile,
        reply_tx: mpsc::SyncSender<Result<CapturedDiagClip, String>>,
    ) -> Self {
        let frames = duration_frames.max(50);
        let total_samples = frames * SPEAKER_FRAME_SAMPLES_16K;
        Self {
            target_frames: frames,
            raw_16k: Vec::with_capacity(total_samples),
            enh_16k: Vec::with_capacity(total_samples),
            frame_sq_pairs: Vec::with_capacity(frames),
            speech_frames: 0,
            speech_raw_sq_sum: 0.0,
            speech_enh_sq_sum: 0.0,
            speech_samples: 0,
            speech_lsnr_sum: 0.0,
            clipped_frames: 0,
            lsnr_sum: 0.0,
            non_speech_sq_sum: 0.0,
            non_speech_samples: 0,
            started_at: Instant::now(),
            cur_profile,
            reply_tx,
        }
    }

    fn captured_frames(&self) -> usize {
        self.raw_16k.len() / SPEAKER_FRAME_SAMPLES_16K
    }

    fn push_frame(&mut self, frame: &AiRtFrame) -> bool {
        self.raw_16k.extend_from_slice(&frame.raw_16k);
        self.enh_16k.extend_from_slice(&frame.enh_16k);

        let mut raw_sq = 0.0_f64;
        for &s in &frame.raw_16k {
            let x = if s.is_finite() { s as f64 } else { 0.0 };
            raw_sq += x * x;
        }
        let mut enh_sq = 0.0_f64;
        for &s in &frame.enh_16k {
            let x = if s.is_finite() { s as f64 } else { 0.0 };
            enh_sq += x * x;
        }
        let mean_raw_sq = (raw_sq / SPEAKER_FRAME_SAMPLES_16K as f64) as f32;
        let mean_enh_sq = (enh_sq / SPEAKER_FRAME_SAMPLES_16K as f64) as f32;
        self.frame_sq_pairs.push((mean_raw_sq, mean_enh_sq));

        if frame.speech_active {
            self.speech_frames += 1;
            self.speech_raw_sq_sum += raw_sq;
            self.speech_enh_sq_sum += enh_sq;
            self.speech_samples += SPEAKER_FRAME_SAMPLES_16K;
            if frame.lsnr_db.is_finite() {
                self.speech_lsnr_sum += frame.lsnr_db as f64;
            }
        } else {
            self.non_speech_sq_sum += raw_sq;
            self.non_speech_samples += SPEAKER_FRAME_SAMPLES_16K;
        }
        if frame.clipped {
            self.clipped_frames += 1;
        }
        if frame.lsnr_db.is_finite() {
            self.lsnr_sum += frame.lsnr_db as f64;
        }

        self.captured_frames() >= self.target_frames
    }

    fn finalize(mut self) -> CapturedDiagClip {
        let frames = self.captured_frames().max(1);

        let mut raw_peak = 0.0_f32;
        for &s in &self.raw_16k {
            let x = if s.is_finite() { s } else { 0.0 };
            let a = x.abs();
            if a > raw_peak {
                raw_peak = a;
            }
        }

        let to_dbfs = |rms: f64| -> f32 {
            if rms <= 1e-5 {
                -90.0
            } else {
                (20.0 * rms.log10() as f32).clamp(-90.0, 6.0)
            }
        };

        let raw_peak_db = to_dbfs(raw_peak as f64);

        // Sort frame energy ascending once: bottom 10% estimates noise floor fallback,
        // and top 20% estimates active voice energy when VAD speech_frames < 15 (~150ms)
        // so pauses/silence never dilute measured speech RMS downward.
        self.frame_sq_pairs
            .sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

        let (raw_rms_db, enh_rms_db) = if self.speech_frames >= 15 && self.speech_samples > 0 {
            (
                to_dbfs((self.speech_raw_sq_sum / self.speech_samples as f64).sqrt()),
                to_dbfs((self.speech_enh_sq_sum / self.speech_samples as f64).sqrt()),
            )
        } else if !self.frame_sq_pairs.is_empty() {
            let top_n = (self.frame_sq_pairs.len() / 5).max(5).min(self.frame_sq_pairs.len());
            let slice = &self.frame_sq_pairs[self.frame_sq_pairs.len() - top_n..];
            let mean_raw = slice.iter().map(|p| p.0 as f64).sum::<f64>() / top_n as f64;
            let mean_enh = slice.iter().map(|p| p.1 as f64).sum::<f64>() / top_n as f64;
            (to_dbfs(mean_raw.max(0.0).sqrt()), to_dbfs(mean_enh.max(0.0).sqrt()))
        } else {
            (-90.0, -90.0)
        };

        let noise_floor_db = if self.non_speech_samples >= SPEAKER_FRAME_SAMPLES_16K * 5 {
            to_dbfs((self.non_speech_sq_sum / self.non_speech_samples as f64).sqrt())
        } else {
            let idx = (self.frame_sq_pairs.len() / 10).min(self.frame_sq_pairs.len().saturating_sub(1));
            let p10_sq = self.frame_sq_pairs.get(idx).map(|p| p.0).unwrap_or(0.0) as f64;
            to_dbfs(p10_sq.max(0.0).sqrt())
        };

        let avg_lsnr_db = if self.speech_frames >= 10 {
            ((self.speech_lsnr_sum / self.speech_frames as f64) as f32).clamp(-20.0, 45.0)
        } else {
            ((self.lsnr_sum / frames as f64) as f32).clamp(-20.0, 45.0)
        };
        let speech_ratio_pct = ((self.speech_frames as f32 / frames as f32) * 100.0).clamp(0.0, 100.0);
        let duration_sec = frames as f32 * 0.01;

        let telemetry = SoundDiagnosisTelemetry {
            duration_sec,
            raw_rms_db,
            raw_peak_db,
            enh_rms_db,
            noise_floor_db,
            avg_lsnr_db,
            speech_ratio_pct,
            clipped_frames: self.clipped_frames,
            cur_input_gain_db: self.cur_profile.input_gain_db,
            cur_atten_lim_db: self.cur_profile.atten_lim_db,
            cur_hpf_enabled: self.cur_profile.hpf_enabled,
            cur_agc_enabled: self.cur_profile.agc_enabled,
            cur_vad_enabled: self.cur_profile.vad_gate_enabled,
            cur_vad_threshold_db: self.cur_profile.vad_threshold_db,
        };

        CapturedDiagClip {
            raw_16k: self.raw_16k,
            enh_16k: self.enh_16k,
            telemetry,
        }
    }
}

struct ActiveDictationJob {
    enh_16k: Vec<f32>,
    speech_frames: u32,
    peak_abs: f32,
    started_at: Instant,
}

impl ActiveDictationJob {
    fn new() -> Self {
        // Pre-allocate ~15 seconds (240,000 samples = ~960 KB) up front; grows smoothly up to 3 min
        Self {
            enh_16k: Vec::with_capacity(1_500 * SPEAKER_FRAME_SAMPLES_16K),
            speech_frames: 0,
            peak_abs: 0.0,
            started_at: Instant::now(),
        }
    }

    fn captured_frames(&self) -> usize {
        self.enh_16k.len() / SPEAKER_FRAME_SAMPLES_16K
    }

    fn push_frame(&mut self, frame: &AiRtFrame) {
        if self.captured_frames() >= MAX_DICTATION_FRAMES {
            return;
        }
        for &s in &frame.enh_16k {
            let clean = if s.is_finite() { s } else { 0.0 };
            let a = clean.abs();
            if a > self.peak_abs {
                self.peak_abs = a;
            }
            self.enh_16k.push(clean);
        }
        if frame.speech_active {
            self.speech_frames += 1;
        }
    }

    fn finalize(self) -> Result<CapturedDictationClip, String> {
        let frames = self.captured_frames();
        if frames == 0 && self.started_at.elapsed() > Duration::from_millis(600) {
            return Err(tr(
                "マイク入力音声が取得できませんでした。マイクが接続・有効化されているか確認してください。",
                "Could not capture microphone audio. Check that a microphone is connected and active.",
            )
            .to_string());
        }
        // Discard accidental instant double-taps (< 250ms) or dead-silent clips (< 5 VAD frames & peak < -42 dBFS)
        let is_silent = frames < 25 || (self.speech_frames < 5 && self.peak_abs < 0.008);
        Ok(CapturedDictationClip {
            enh_16k: self.enh_16k,
            duration_sec: frames as f32 * 0.01,
            is_silent,
        })
    }
}

pub fn normalize_replay_minutes(mins: u8) -> u8 {
    if mins == 0 {
        0
    } else if mins <= 1 {
        1
    } else {
        3
    }
}

#[inline]
fn f32_to_i16(s: f32) -> i16 {
    if !s.is_finite() {
        return 0;
    }
    (s.clamp(-1.0, 1.0) * 32_767.0).round() as i16
}

struct ReplayRingBuffer {
    capacity_frames: usize,
    mic_i16: Vec<i16>,
    spk_i16: Vec<i16>,
    flags: Vec<u8>,
    write_frame_idx: usize,
    filled_frames: usize,
}

impl ReplayRingBuffer {
    fn new(capacity_frames: usize) -> Self {
        let cap = capacity_frames.max(100);
        let total_samples = cap * SPEAKER_FRAME_SAMPLES_16K;
        Self {
            capacity_frames: cap,
            mic_i16: vec![0; total_samples],
            spk_i16: vec![0; total_samples],
            flags: vec![0; cap],
            write_frame_idx: 0,
            filled_frames: 0,
        }
    }

    fn resize_preserving_recent(&self, next_cap_frames: usize) -> Self {
        let mut next = Self::new(next_cap_frames);
        let keep = self.filled_frames.min(next.capacity_frames);
        if keep == 0 {
            return next;
        }
        let oldest_idx = if self.filled_frames < self.capacity_frames {
            self.filled_frames - keep
        } else {
            (self.write_frame_idx + self.capacity_frames - keep) % self.capacity_frames
        };
        for i in 0..keep {
            let src_f = (oldest_idx + i) % self.capacity_frames;
            let src_s = src_f * SPEAKER_FRAME_SAMPLES_16K;
            let dst_s = i * SPEAKER_FRAME_SAMPLES_16K;
            next.mic_i16[dst_s..dst_s + SPEAKER_FRAME_SAMPLES_16K]
                .copy_from_slice(&self.mic_i16[src_s..src_s + SPEAKER_FRAME_SAMPLES_16K]);
            next.spk_i16[dst_s..dst_s + SPEAKER_FRAME_SAMPLES_16K]
                .copy_from_slice(&self.spk_i16[src_s..src_s + SPEAKER_FRAME_SAMPLES_16K]);
            next.flags[i] = self.flags[src_f];
        }
        next.filled_frames = keep;
        next.write_frame_idx = keep % next.capacity_frames;
        next
    }

    fn clear(&mut self) {
        self.write_frame_idx = 0;
        self.filled_frames = 0;
    }

    fn buffered_seconds(&self) -> u32 {
        (self.filled_frames / 100) as u32
    }

    fn push_frame(&mut self, frame: &AiRtFrame) {
        let base = self.write_frame_idx * SPEAKER_FRAME_SAMPLES_16K;
        let mut mic_peak = 0.0_f32;
        for (i, &s) in frame.enh_16k.iter().enumerate() {
            let clean = if s.is_finite() { s } else { 0.0 };
            let a = clean.abs();
            if a > mic_peak {
                mic_peak = a;
            }
            self.mic_i16[base + i] = f32_to_i16(clean);
        }

        let mut spk_peak = 0.0_f32;
        let mut spk_sq = 0.0_f32;
        for (i, &s) in frame.ref_16k.iter().enumerate() {
            let clean = if s.is_finite() { s } else { 0.0 };
            let a = clean.abs();
            if a > spk_peak {
                spk_peak = a;
            }
            spk_sq += clean * clean;
            self.spk_i16[base + i] = f32_to_i16(clean);
        }
        let spk_rms = (spk_sq / SPEAKER_FRAME_SAMPLES_16K as f32).sqrt();

        let mut flag = 0_u8;
        if frame.speech_active || mic_peak >= 0.015 {
            flag |= FLAG_MIC_ACTIVE;
        }
        if spk_peak >= 0.008 || spk_rms >= 0.0028 {
            flag |= FLAG_SPK_ACTIVE;
        }
        self.flags[self.write_frame_idx] = flag;

        self.write_frame_idx = (self.write_frame_idx + 1) % self.capacity_frames;
        if self.filled_frames < self.capacity_frames {
            self.filled_frames += 1;
        }
    }

    fn snapshot_clip(&self) -> CapturedReplayClip {
        if self.filled_frames == 0 {
            return CapturedReplayClip {
                mixed_i16: Vec::new(),
                duration_sec: 0.0,
                had_mic_speech: false,
                had_remote_audio: false,
                speaker_timeline: String::new(),
                is_silent: true,
            };
        }

        let oldest_idx = if self.filled_frames < self.capacity_frames {
            0
        } else {
            self.write_frame_idx
        };

        let mut first_active: Option<usize> = None;
        let mut mic_active_frames = 0_usize;
        let mut spk_active_frames = 0_usize;
        for i in 0..self.filled_frames {
            let f = self.flags[(oldest_idx + i) % self.capacity_frames];
            if f != 0 && first_active.is_none() {
                first_active = Some(i);
            }
            if (f & FLAG_MIC_ACTIVE) != 0 {
                mic_active_frames += 1;
            }
            if (f & FLAG_SPK_ACTIVE) != 0 {
                spk_active_frames += 1;
            }
        }

        let total_active = mic_active_frames + spk_active_frames;
        let Some(first_act) = first_active else {
            return CapturedReplayClip {
                mixed_i16: Vec::new(),
                duration_sec: 0.0,
                had_mic_speech: false,
                had_remote_audio: false,
                speaker_timeline: String::new(),
                is_silent: true,
            };
        };
        if total_active < 25 {
            return CapturedReplayClip {
                mixed_i16: Vec::new(),
                duration_sec: (self.filled_frames as f32) * 0.01,
                had_mic_speech: mic_active_frames >= 10,
                had_remote_audio: spk_active_frames >= 10,
                speaker_timeline: String::new(),
                is_silent: true,
            };
        }

        // Trim leading dead silence before first speech while keeping a natural 0.4s lead-in
        let start_offset = first_act.saturating_sub(40);
        let export_frames = self.filled_frames - start_offset;
        let mut mixed_i16 = Vec::with_capacity(export_frames * SPEAKER_FRAME_SAMPLES_16K);
        let mut ordered_flags = Vec::with_capacity(export_frames);

        for i in start_offset..self.filled_frames {
            let ring_f = (oldest_idx + i) % self.capacity_frames;
            ordered_flags.push(self.flags[ring_f]);
            let base = ring_f * SPEAKER_FRAME_SAMPLES_16K;
            for s_idx in 0..SPEAKER_FRAME_SAMPLES_16K {
                let m = self.mic_i16[base + s_idx] as i32;
                let r = self.spk_i16[base + s_idx] as i32;
                let sum = m + r;
                mixed_i16.push(sum.clamp(-32_767, 32_767) as i16);
            }
        }

        let speaker_timeline = build_speaker_timeline(&ordered_flags);

        CapturedReplayClip {
            mixed_i16,
            duration_sec: export_frames as f32 * 0.01,
            had_mic_speech: mic_active_frames >= 12,
            had_remote_audio: spk_active_frames >= 12,
            speaker_timeline,
            is_silent: false,
        }
    }
}

fn format_mm_ss(sec: usize) -> String {
    format!("{}:{:02}", sec / 60, sec % 60)
}

fn build_speaker_timeline(flags: &[u8]) -> String {
    let total_secs = flags.len().div_ceil(100);
    if total_secs == 0 {
        return String::new();
    }
    let mut segments: Vec<(usize, usize, &'static str)> = Vec::new();
    for sec in 0..total_secs {
        let start_f = sec * 100;
        let end_f = ((sec + 1) * 100).min(flags.len());
        let mut mic_n = 0_usize;
        let mut spk_n = 0_usize;
        for &f in &flags[start_f..end_f] {
            if (f & FLAG_MIC_ACTIVE) != 0 {
                mic_n += 1;
            }
            if (f & FLAG_SPK_ACTIVE) != 0 {
                spk_n += 1;
            }
        }
        let role = if mic_n >= 12 && spk_n >= 12 {
            Some("Both (You + Remote)")
        } else if spk_n >= 12 {
            Some("Remote (Speaker)")
        } else if mic_n >= 12 {
            Some("You (Mic)")
        } else {
            None
        };

        if let Some(label) = role {
            if let Some(last) = segments.last_mut() {
                if last.2 == label && sec <= last.1 + 1 {
                    last.1 = sec + 1;
                    continue;
                }
            }
            segments.push((sec, sec + 1, label));
        }
    }

    let keep_from = segments.len().saturating_sub(30);
    segments[keep_from..]
        .iter()
        .map(|(s, e, role)| format!("- {}-{}: {}", format_mm_ss(*s), format_mm_ss(*e), role))
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Clone)]
pub struct AiCaptureHandle {
    pub shared: Arc<AiCaptureSharedState>,
    cmd_tx: mpsc::Sender<AiTapCommand>,
    worker_thread: Thread,
    join_handle: Arc<Mutex<Option<JoinHandle<()>>>>,
}

impl AiCaptureHandle {
    pub fn spawn() -> Self {
        let shared = Arc::new(AiCaptureSharedState::default());
        let shared_worker = Arc::clone(&shared);
        let (cmd_tx, cmd_rx) = mpsc::channel::<AiTapCommand>();

        let jh = thread::Builder::new()
            .name("shizuka-ai-tap".into())
            .spawn(move || {
                ai_tap_worker_loop(cmd_rx, shared_worker);
            })
            .expect("Failed to spawn shizuka-ai-tap worker thread");
        let worker_thread = jh.thread().clone();

        Self {
            shared,
            cmd_tx,
            worker_thread,
            join_handle: Arc::new(Mutex::new(Some(jh))),
        }
    }

    pub fn attach_consumer(&self, cons: Option<ringbuf::HeapCons<AiRtFrame>>) {
        let _ = self.cmd_tx.send(AiTapCommand::AttachConsumer(cons));
        self.worker_thread.unpark();
    }

    #[inline]
    pub fn notify_frames_ready(&self) {
        self.worker_thread.unpark();
    }

    pub fn start_sound_diagnosis_capture(
        &self,
        duration_frames: usize,
        cur_profile: MicProfile,
    ) -> mpsc::Receiver<Result<CapturedDiagClip, String>> {
        let (reply_tx, reply_rx) = mpsc::sync_channel::<Result<CapturedDiagClip, String>>(1);
        let _ = self.cmd_tx.send(AiTapCommand::StartDiagCapture {
            duration_frames,
            cur_profile,
            reply_tx,
        });
        self.worker_thread.unpark();
        reply_rx
    }

    pub fn cancel_sound_diagnosis_capture(&self) {
        let _ = self.cmd_tx.send(AiTapCommand::CancelDiagCapture);
        self.worker_thread.unpark();
    }

    pub fn start_dictation_capture(&self) {
        self.shared.dict_elapsed_ds.store(0, Ordering::Relaxed);
        self.shared.dict_recording.store(true, Ordering::Relaxed);
        self.shared.want_capture.store(true, Ordering::Relaxed);
        let _ = self.cmd_tx.send(AiTapCommand::StartDictation);
        self.worker_thread.unpark();
    }

    pub fn finish_dictation_capture(
        &self,
    ) -> mpsc::Receiver<Result<CapturedDictationClip, String>> {
        let (reply_tx, reply_rx) = mpsc::sync_channel::<Result<CapturedDictationClip, String>>(1);
        let _ = self.cmd_tx.send(AiTapCommand::FinishDictation { reply_tx });
        self.worker_thread.unpark();
        reply_rx
    }

    pub fn cancel_dictation_capture(&self) {
        self.shared.dict_recording.store(false, Ordering::Relaxed);
        self.shared.dict_elapsed_ds.store(0, Ordering::Relaxed);
        let _ = self.cmd_tx.send(AiTapCommand::CancelDictation);
        self.worker_thread.unpark();
    }

    pub fn set_replay_buffer_minutes(&self, minutes: u8) {
        let clean = normalize_replay_minutes(minutes);
        self.shared
            .replay_buffer_minutes
            .store(clean, Ordering::Relaxed);
        if clean > 0 {
            self.shared.want_capture.store(true, Ordering::Relaxed);
        } else {
            self.shared.replay_buffered_sec.store(0, Ordering::Relaxed);
        }
        let _ = self.cmd_tx.send(AiTapCommand::SetReplayBufferMinutes(clean));
        self.worker_thread.unpark();
    }

    pub fn snapshot_replay_buffer(&self) -> mpsc::Receiver<Result<CapturedReplayClip, String>> {
        let (reply_tx, reply_rx) = mpsc::sync_channel::<Result<CapturedReplayClip, String>>(1);
        let _ = self.cmd_tx.send(AiTapCommand::SnapshotReplay { reply_tx });
        self.worker_thread.unpark();
        reply_rx
    }

    pub fn clear_replay_buffer(&self) {
        self.shared.replay_buffered_sec.store(0, Ordering::Relaxed);
        let _ = self.cmd_tx.send(AiTapCommand::ClearReplayBuffer);
        self.worker_thread.unpark();
    }

    pub fn shutdown(&self, timeout: Duration) {
        let _ = self.cmd_tx.send(AiTapCommand::Shutdown);
        self.worker_thread.unpark();
        let deadline = Instant::now() + timeout;
        if let Ok(mut guard) = self.join_handle.lock() {
            if let Some(jh) = guard.take() {
                while !jh.is_finished() && Instant::now() < deadline {
                    thread::sleep(Duration::from_millis(10));
                }
                if jh.is_finished() {
                    let _ = jh.join();
                }
            }
        }
    }
}

fn sync_want_capture(
    shared: &AiCaptureSharedState,
    has_diag: bool,
    has_dict: bool,
    has_replay: bool,
) {
    shared
        .want_capture
        .store(has_diag || has_dict || has_replay, Ordering::Relaxed);
}

fn clear_diag_flags(shared: &AiCaptureSharedState, has_dict: bool, has_replay: bool) {
    shared.diag_capturing.store(false, Ordering::Relaxed);
    shared.diag_progress_pct.store(0, Ordering::Relaxed);
    sync_want_capture(shared, false, has_dict, has_replay);
}

fn clear_dict_flags(shared: &AiCaptureSharedState, has_diag: bool, has_replay: bool) {
    shared.dict_recording.store(false, Ordering::Relaxed);
    shared.dict_elapsed_ds.store(0, Ordering::Relaxed);
    sync_want_capture(shared, has_diag, false, has_replay);
}

fn ai_tap_worker_loop(
    cmd_rx: mpsc::Receiver<AiTapCommand>,
    shared: Arc<AiCaptureSharedState>,
) {
    let mut cons_opt: Option<ringbuf::HeapCons<AiRtFrame>> = None;
    let mut active_diag: Option<ActiveDiagJob> = None;
    let mut active_dict: Option<ActiveDictationJob> = None;
    let mut replay_ring: Option<ReplayRingBuffer> = None;

    let drain_pending = |cons_opt: &mut Option<ringbuf::HeapCons<AiRtFrame>>,
                         active_dict: &mut Option<ActiveDictationJob>,
                         active_diag: &mut Option<ActiveDiagJob>,
                         replay_ring: &mut Option<ReplayRingBuffer>|
     -> bool {
        let mut diag_done = false;
        if let Some(ref mut cons) = cons_opt {
            while let Some(frame) = cons.try_pop() {
                if let Some(ref mut ring) = replay_ring {
                    ring.push_frame(&frame);
                }
                if let Some(ref mut d_job) = active_dict {
                    d_job.push_frame(&frame);
                }
                if let Some(ref mut diag_job) = active_diag {
                    if !diag_done && diag_job.push_frame(&frame) {
                        diag_done = true;
                    }
                }
            }
        }
        diag_done
    };

    loop {
        while let Ok(cmd) = cmd_rx.try_recv() {
            match cmd {
                AiTapCommand::AttachConsumer(mut next) => {
                    if let Some(ref mut c) = next {
                        c.clear();
                    }
                    cons_opt = next;
                }
                AiTapCommand::StartDiagCapture {
                    duration_frames,
                    cur_profile,
                    reply_tx,
                } => {
                    if let Some(prev) = active_diag.take() {
                        let _ = prev.reply_tx.send(Err(SOUND_DIAG_CANCELLED_TOKEN.to_string()));
                    }
                    if active_dict.is_none() && replay_ring.is_none() {
                        if let Some(ref mut c) = cons_opt {
                            c.clear();
                        }
                    }
                    active_diag = Some(ActiveDiagJob::new(duration_frames, cur_profile, reply_tx));
                    shared.diag_progress_pct.store(0, Ordering::Relaxed);
                    shared.diag_capturing.store(true, Ordering::Relaxed);
                    sync_want_capture(
                        &shared,
                        true,
                        active_dict.is_some(),
                        replay_ring.is_some(),
                    );
                }
                AiTapCommand::CancelDiagCapture => {
                    if let Some(prev) = active_diag.take() {
                        let _ = prev.reply_tx.send(Err(SOUND_DIAG_CANCELLED_TOKEN.to_string()));
                    }
                    clear_diag_flags(&shared, active_dict.is_some(), replay_ring.is_some());
                }
                AiTapCommand::StartDictation => {
                    if active_diag.is_none() && replay_ring.is_none() {
                        if let Some(ref mut c) = cons_opt {
                            c.clear();
                        }
                    }
                    active_dict = Some(ActiveDictationJob::new());
                    shared.dict_elapsed_ds.store(0, Ordering::Relaxed);
                    shared.dict_recording.store(true, Ordering::Relaxed);
                    sync_want_capture(
                        &shared,
                        active_diag.is_some(),
                        true,
                        replay_ring.is_some(),
                    );
                }
                AiTapCommand::FinishDictation { reply_tx } => {
                    let _ = drain_pending(
                        &mut cons_opt,
                        &mut active_dict,
                        &mut active_diag,
                        &mut replay_ring,
                    );
                    clear_dict_flags(&shared, active_diag.is_some(), replay_ring.is_some());
                    match active_dict.take() {
                        Some(job) => {
                            let _ = reply_tx.send(job.finalize());
                        }
                        None => {
                            let _ = reply_tx.send(Err(DICTATION_CANCELLED_TOKEN.to_string()));
                        }
                    }
                }
                AiTapCommand::CancelDictation => {
                    active_dict = None;
                    clear_dict_flags(&shared, active_diag.is_some(), replay_ring.is_some());
                }
                AiTapCommand::SetReplayBufferMinutes(mins) => {
                    let clean = normalize_replay_minutes(mins);
                    shared.replay_buffer_minutes.store(clean, Ordering::Relaxed);
                    if clean == 0 {
                        replay_ring = None;
                        shared.replay_buffered_sec.store(0, Ordering::Relaxed);
                    } else {
                        let cap_frames = (clean as usize) * 6_000;
                        if active_diag.is_none() && active_dict.is_none() && replay_ring.is_none() {
                            if let Some(ref mut c) = cons_opt {
                                c.clear();
                            }
                        }
                        replay_ring = Some(match replay_ring.take() {
                            Some(prev) if prev.capacity_frames == cap_frames => prev,
                            Some(prev) => prev.resize_preserving_recent(cap_frames),
                            None => ReplayRingBuffer::new(cap_frames),
                        });
                        if let Some(ref r) = replay_ring {
                            shared
                                .replay_buffered_sec
                                .store(r.buffered_seconds(), Ordering::Relaxed);
                        }
                    }
                    sync_want_capture(
                        &shared,
                        active_diag.is_some(),
                        active_dict.is_some(),
                        replay_ring.is_some(),
                    );
                }
                AiTapCommand::SnapshotReplay { reply_tx } => {
                    let _ = drain_pending(
                        &mut cons_opt,
                        &mut active_dict,
                        &mut active_diag,
                        &mut replay_ring,
                    );
                    match replay_ring.as_ref() {
                        Some(ring) => {
                            shared
                                .replay_buffered_sec
                                .store(ring.buffered_seconds(), Ordering::Relaxed);
                            let _ = reply_tx.send(Ok(ring.snapshot_clip()));
                        }
                        None => {
                            let _ = reply_tx.send(Err(tr(
                                "聞き逃しバッファがオフになっています。AI 設定または画面上で 1分 / 3分 を有効にしてください。",
                                "Replay buffer is turned off. Enable 1 min or 3 min buffering first.",
                            )
                            .to_string()));
                        }
                    }
                }
                AiTapCommand::ClearReplayBuffer => {
                    if let Some(ref mut ring) = replay_ring {
                        ring.clear();
                    }
                    shared.replay_buffered_sec.store(0, Ordering::Relaxed);
                }
                AiTapCommand::Shutdown => {
                    if let Some(prev) = active_diag.take() {
                        let _ = prev.reply_tx.send(Err(SOUND_DIAG_CANCELLED_TOKEN.to_string()));
                    }
                    drop(active_dict.take());
                    drop(replay_ring.take());
                    shared.replay_buffer_minutes.store(0, Ordering::Relaxed);
                    shared.replay_buffered_sec.store(0, Ordering::Relaxed);
                    clear_diag_flags(&shared, false, false);
                    clear_dict_flags(&shared, false, false);
                    return;
                }
            }
        }

        if active_diag.is_some() || active_dict.is_some() || replay_ring.is_some() {
            let diag_finished = drain_pending(
                &mut cons_opt,
                &mut active_dict,
                &mut active_diag,
                &mut replay_ring,
            );

            if let Some(job) = active_diag.take() {
                if diag_finished || job.captured_frames() >= job.target_frames {
                    clear_diag_flags(&shared, active_dict.is_some(), replay_ring.is_some());
                    let reply_tx = job.reply_tx.clone();
                    let clip = job.finalize();
                    let _ = reply_tx.send(Ok(clip));
                } else if job.captured_frames() == 0
                    && job.started_at.elapsed() > Duration::from_millis(1800)
                {
                    clear_diag_flags(&shared, active_dict.is_some(), replay_ring.is_some());
                    let _ = job.reply_tx.send(Err(tr(
                        "マイク入力音声が取得できませんでした。マイクが接続・有効化されているか確認してください。",
                        "Could not capture microphone audio. Check that a microphone is connected and active.",
                    )
                    .to_string()));
                } else {
                    let pct =
                        ((job.captured_frames() * 100) / job.target_frames.max(1)).min(99) as u8;
                    shared.diag_progress_pct.store(pct, Ordering::Relaxed);
                    active_diag = Some(job);
                }
            }

            if let Some(ref d_job) = active_dict {
                let ds = (d_job.captured_frames() / 10) as u32;
                shared.dict_elapsed_ds.store(ds, Ordering::Relaxed);
            }

            if let Some(ref ring) = replay_ring {
                shared
                    .replay_buffered_sec
                    .store(ring.buffered_seconds(), Ordering::Relaxed);
            }

            if active_diag.is_some() || active_dict.is_some() {
                thread::park_timeout(Duration::from_millis(40));
            } else if replay_ring.is_some() {
                // RT thread unparks every 80ms while streaming; 200ms timeout keeps shutdown crisp
                thread::park_timeout(Duration::from_millis(200));
            }
        } else {
            if let Some(ref mut cons) = cons_opt {
                cons.clear();
            }
            thread::park_timeout(Duration::from_millis(250));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_active_diag_job_telemetry_computation() {
        let (tx, _rx) = mpsc::sync_channel(1);
        let prof = MicProfile::default();
        let mut job = ActiveDiagJob::new(50, prof, tx);

        for idx in 0..50 {
            let speaking = idx >= 20;
            let amp = if speaking { 0.25_f32 } else { 0.002_f32 };
            let done = job.push_frame(&AiRtFrame {
                raw_16k: [amp; SPEAKER_FRAME_SAMPLES_16K],
                enh_16k: [if speaking { 0.20 } else { 0.0 }; SPEAKER_FRAME_SAMPLES_16K],
                ref_16k: [0.0; SPEAKER_FRAME_SAMPLES_16K],
                speech_active: speaking,
                clipped: idx == 25,
                lsnr_db: if speaking { 18.0 } else { -5.0 },
            });
            assert_eq!(done, idx == 49);
        }

        let clip = job.finalize();
        assert_eq!(clip.raw_16k.len(), 50 * SPEAKER_FRAME_SAMPLES_16K);
        assert_eq!(clip.telemetry.clipped_frames, 1);
        assert!((clip.telemetry.speech_ratio_pct - 60.0).abs() < 0.5);
        // Active speech RMS should reflect the 0.25 (-12.04 dBFS) speech frames without silence dilution
        assert!((clip.telemetry.raw_rms_db - (-12.04)).abs() < 0.25);
        assert!((clip.telemetry.avg_lsnr_db - 18.0).abs() < 0.2);
        assert!(clip.telemetry.raw_rms_db > clip.telemetry.noise_floor_db + 15.0);
    }

    #[test]
    fn test_active_dictation_job_speech_and_silence_detection() {
        let mut silent_job = ActiveDictationJob::new();
        for _ in 0..40 {
            silent_job.push_frame(&AiRtFrame {
                raw_16k: [0.001; SPEAKER_FRAME_SAMPLES_16K],
                enh_16k: [0.0005; SPEAKER_FRAME_SAMPLES_16K],
                ref_16k: [0.0; SPEAKER_FRAME_SAMPLES_16K],
                speech_active: false,
                clipped: false,
                lsnr_db: -12.0,
            });
        }
        let silent_clip = silent_job.finalize().expect("finalize silent job");
        assert!(silent_clip.is_silent, "Pure room floor should be flagged silent");

        let mut short_job = ActiveDictationJob::new();
        for _ in 0..12 {
            short_job.push_frame(&AiRtFrame {
                raw_16k: [0.2; SPEAKER_FRAME_SAMPLES_16K],
                enh_16k: [0.2; SPEAKER_FRAME_SAMPLES_16K],
                ref_16k: [0.0; SPEAKER_FRAME_SAMPLES_16K],
                speech_active: true,
                clipped: false,
                lsnr_db: 20.0,
            });
        }
        let short_clip = short_job.finalize().expect("finalize short job");
        assert!(
            short_clip.is_silent,
            "Accidental <250ms bounce should be flagged silent"
        );

        let mut speech_job = ActiveDictationJob::new();
        for idx in 0..80 {
            let speaking = (10..65).contains(&idx);
            speech_job.push_frame(&AiRtFrame {
                raw_16k: [if speaking { 0.18 } else { 0.001 }; SPEAKER_FRAME_SAMPLES_16K],
                enh_16k: [if speaking { 0.18 } else { 0.0 }; SPEAKER_FRAME_SAMPLES_16K],
                ref_16k: [0.0; SPEAKER_FRAME_SAMPLES_16K],
                speech_active: speaking,
                clipped: false,
                lsnr_db: if speaking { 22.0 } else { -10.0 },
            });
        }
        let speech_clip = speech_job.finalize().expect("finalize speech job");
        assert!(!speech_clip.is_silent);
        assert_eq!(speech_clip.enh_16k.len(), 80 * SPEAKER_FRAME_SAMPLES_16K);
        assert!((speech_clip.duration_sec - 0.80).abs() < 0.01);
    }

    #[test]
    fn test_replay_ring_buffer_wraparound_trim_and_speaker_timeline() {
        let mut ring = ReplayRingBuffer::new(300); // 3.0s ring (300 frames)

        // Push 100 silent frames, 120 remote-speaker frames, and 130 mic frames (total 350 > 300 -> wraps!)
        for idx in 0..350 {
            let is_remote = (100..220).contains(&idx);
            let is_mic = idx >= 220;
            ring.push_frame(&AiRtFrame {
                raw_16k: [0.0; SPEAKER_FRAME_SAMPLES_16K],
                enh_16k: [if is_mic { 0.22 } else { 0.0 }; SPEAKER_FRAME_SAMPLES_16K],
                ref_16k: [if is_remote { 0.18 } else { 0.0 }; SPEAKER_FRAME_SAMPLES_16K],
                speech_active: is_mic,
                clipped: false,
                lsnr_db: 15.0,
            });
        }

        assert_eq!(ring.buffered_seconds(), 3);
        let snap = ring.snapshot_clip();
        assert!(!snap.is_silent);
        assert!(snap.had_mic_speech);
        assert!(snap.had_remote_audio);
        // Oldest 50 silent frames dropped by wraparound; remaining 50 silent frames trimmed to 40-frame lead-in => 290 frames (2.9s)
        assert_eq!(snap.mixed_i16.len(), 290 * SPEAKER_FRAME_SAMPLES_16K);
        assert!(snap.speaker_timeline.contains("Remote (Speaker)"));
        assert!(snap.speaker_timeline.contains("You (Mic)"));

        // Resizing 300 -> 600 preserves buffered frames
        let expanded = ring.resize_preserving_recent(600);
        assert_eq!(expanded.buffered_seconds(), 3);
    }
}
