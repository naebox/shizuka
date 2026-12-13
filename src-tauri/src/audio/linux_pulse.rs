use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{mpsc, Arc, Once};
use std::thread::{self, JoinHandle, Thread};
use std::time::Duration;

use anyhow::{anyhow, Result};
use audio_thread_priority::{
    demote_current_thread_from_real_time, promote_current_thread_to_real_time, RtPriorityHandle,
};
use libpulse_binding::callbacks::ListResult;
use libpulse_binding::context::{Context, FlagSet as ContextFlagSet, State as ContextState};
use libpulse_binding::def::BufferAttr;
use libpulse_binding::mainloop::standard::{IterateResult, Mainloop};
use libpulse_binding::sample::{Format, Spec};
use libpulse_binding::stream::Direction;
use libpulse_simple_binding::Simple;
use ringbuf::traits::{Consumer, Producer, Split};
use ringbuf::{HeapCons, HeapProd};

use crate::audio::aec::AecRefSink;
use crate::audio::devices::{is_virtual_audio_device, should_hide_device};
use crate::audio::engine::{SharedAudioState, StreamErrorNotifier};
use crate::i18n::{self, Locale};

fn ignore_sigxcpu_once() {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        // `audio_thread_priority` configures a process-wide `RLIMIT_RTTIME` soft limit on Linux
        // so `rtkit` can promote audio I/O threads. Without a handler, exceeding the soft limit
        // delivers `SIGXCPU`, whose default action terminates the process with a core dump.
        // Ignoring `SIGXCPU` prevents spurious crashes while keeping rtkit's hard limit intact.
        unsafe {
            let _ = libc::signal(libc::SIGXCPU, libc::SIG_IGN);
        }
    });
}

fn promote_linux_io_thread_to_real_time(sr: u32) -> Option<RtPriorityHandle> {
    ignore_sigxcpu_once();
    // Pass `0` frames so `audio_thread_priority` uses its 50ms default soft slice instead of
    // tightening the process-wide `RLIMIT_RTTIME` soft limit down to a single 10ms chunk.
    promote_current_thread_to_real_time(0, sr).ok()
}

/// Metadata for a single PulseAudio / PipeWire-Pulse device (source or sink).
#[derive(Debug, Clone)]
pub struct PulseDeviceInfo {
    /// Internal PulseAudio / PipeWire node name (e.g. `alsa_input.pci-...`, `shizuka_virtual_mic_sink`).
    pub internal_name: String,
    /// Human-readable display name shown in Shizuka's UI and saved in `settings.json`.
    pub display_name: String,
    /// For sinks: corresponding `.monitor` source name used for WebRTC AEC3 speaker loopback.
    pub monitor_source_name: Option<String>,
    pub sample_rate: u32,
    pub channels: u16,
    pub is_default: bool,
}

#[derive(Debug, Clone, Default)]
pub struct PulseDeviceSnapshot {
    pub sources: Vec<PulseDeviceInfo>,
    pub sinks: Vec<PulseDeviceInfo>,
}

/// Handle to a running Linux PulseAudio / PipeWire-Pulse audio stream.
/// Matches the `pause()` + `Drop` lifecycle expected by `RunningPipeline`, `MonitorPipeline`,
/// and `LoopbackPipeline`.
pub struct PulseAudioStream {
    stop_flag: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
}

impl PulseAudioStream {
    pub fn pause(&self) -> Result<()> {
        self.stop_flag.store(true, Ordering::SeqCst);
        Ok(())
    }
}

impl Drop for PulseAudioStream {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Some(jh) = self.join.take() {
            let _ = jh.join();
        }
    }
}

fn disambiguate_display_names(devs: &mut [PulseDeviceInfo]) {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for d in devs.iter() {
        *counts.entry(d.display_name.clone()).or_insert(0) += 1;
    }
    for d in devs.iter_mut() {
        if counts.get(&d.display_name).copied().unwrap_or(0) > 1 {
            d.display_name = format!("{} [{}]", d.display_name, d.internal_name);
        }
    }
}

/// Enumerates all PulseAudio / PipeWire-Pulse input sources (excluding `.monitor` sources)
/// and output sinks with human-readable descriptions and default-device markers.
/// Returns `None` if no PulseAudio / PipeWire-Pulse server is reachable (e.g. headless CI).
pub fn enumerate_pulse_devices() -> Option<PulseDeviceSnapshot> {
    let mut mainloop = Mainloop::new()?;
    let mut context = Context::new(&mainloop, "Shizuka")?;
    context.connect(None, ContextFlagSet::NOFLAGS, None).ok()?;

    // Wait for context readiness with a bounded iteration budget (~2s max).
    let mut ready = false;
    for _ in 0..400 {
        match mainloop.iterate(true) {
            IterateResult::Quit(_) | IterateResult::Err(_) => return None,
            IterateResult::Success(_) => {}
        }
        match context.get_state() {
            ContextState::Ready => {
                ready = true;
                break;
            }
            ContextState::Failed | ContextState::Terminated => return None,
            _ => {}
        }
    }
    if !ready {
        context.disconnect();
        return None;
    }

    let introspector = context.introspect();

    let default_source: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let default_sink: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let server_done = Rc::new(RefCell::new(false));
    {
        let def_src = Rc::clone(&default_source);
        let def_snk = Rc::clone(&default_sink);
        let done = Rc::clone(&server_done);
        introspector.get_server_info(move |info| {
            *def_src.borrow_mut() = info.default_source_name.as_ref().map(|s| s.to_string());
            *def_snk.borrow_mut() = info.default_sink_name.as_ref().map(|s| s.to_string());
            *done.borrow_mut() = true;
        });
    }

    struct RawSourceEntry {
        internal_name: String,
        display_name: String,
        sample_rate: u32,
        channels: u16,
    }
    struct RawSinkEntry {
        internal_name: String,
        display_name: String,
        monitor_source_name: Option<String>,
        sample_rate: u32,
        channels: u16,
    }

    let raw_sources: Rc<RefCell<Vec<RawSourceEntry>>> = Rc::new(RefCell::new(Vec::new()));
    let sources_done = Rc::new(RefCell::new(false));
    {
        let list = Rc::clone(&raw_sources);
        let done = Rc::clone(&sources_done);
        introspector.get_source_info_list(move |res| match res {
            ListResult::Item(item) => {
                // Exclude sink monitor sources from the microphone dropdown.
                if item.monitor_of_sink.is_some() {
                    return;
                }
                let Some(name) = item.name.as_ref().map(|s| s.to_string()) else {
                    return;
                };
                let desc = item
                    .description
                    .as_ref()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| name.clone());
                let sr = item.sample_spec.rate.clamp(8_000, 192_000);
                let ch = (item.sample_spec.channels as u16).max(1);
                list.borrow_mut().push(RawSourceEntry {
                    internal_name: name,
                    display_name: desc,
                    sample_rate: sr,
                    channels: ch,
                });
            }
            ListResult::End | ListResult::Error => {
                *done.borrow_mut() = true;
            }
        });
    }

    let raw_sinks: Rc<RefCell<Vec<RawSinkEntry>>> = Rc::new(RefCell::new(Vec::new()));
    let sinks_done = Rc::new(RefCell::new(false));
    {
        let list = Rc::clone(&raw_sinks);
        let done = Rc::clone(&sinks_done);
        introspector.get_sink_info_list(move |res| match res {
            ListResult::Item(item) => {
                let Some(name) = item.name.as_ref().map(|s| s.to_string()) else {
                    return;
                };
                let desc = item
                    .description
                    .as_ref()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| name.clone());
                let monitor = item
                    .monitor_source_name
                    .as_ref()
                    .map(|s| s.to_string())
                    .or_else(|| Some(format!("{}.monitor", name)));
                let sr = item.sample_spec.rate.clamp(8_000, 192_000);
                let ch = (item.sample_spec.channels as u16).max(1);
                list.borrow_mut().push(RawSinkEntry {
                    internal_name: name,
                    display_name: desc,
                    monitor_source_name: monitor,
                    sample_rate: sr,
                    channels: ch,
                });
            }
            ListResult::End | ListResult::Error => {
                *done.borrow_mut() = true;
            }
        });
    }

    for _ in 0..400 {
        if *server_done.borrow() && *sources_done.borrow() && *sinks_done.borrow() {
            break;
        }
        match mainloop.iterate(true) {
            IterateResult::Quit(_) | IterateResult::Err(_) => break,
            IterateResult::Success(_) => {}
        }
    }

    context.disconnect();

    let def_src = default_source.borrow().clone();
    let def_snk = default_sink.borrow().clone();

    let mut sources: Vec<PulseDeviceInfo> = raw_sources
        .borrow()
        .iter()
        .map(|entry| PulseDeviceInfo {
            is_default: def_src.as_deref() == Some(entry.internal_name.as_str()),
            internal_name: entry.internal_name.clone(),
            display_name: entry.display_name.clone(),
            monitor_source_name: None,
            sample_rate: entry.sample_rate,
            channels: entry.channels,
        })
        .collect();

    let mut sinks: Vec<PulseDeviceInfo> = raw_sinks
        .borrow()
        .iter()
        .map(|entry| PulseDeviceInfo {
            is_default: def_snk.as_deref() == Some(entry.internal_name.as_str()),
            internal_name: entry.internal_name.clone(),
            display_name: entry.display_name.clone(),
            monitor_source_name: entry.monitor_source_name.clone(),
            sample_rate: entry.sample_rate,
            channels: entry.channels,
        })
        .collect();

    disambiguate_display_names(&mut sources);
    disambiguate_display_names(&mut sinks);

    Some(PulseDeviceSnapshot { sources, sinks })
}

fn match_pulse_device<'a>(
    devs: &'a [PulseDeviceInfo],
    target: &str,
) -> Option<&'a PulseDeviceInfo> {
    devs.iter()
        .find(|d| d.display_name == target || d.internal_name == target)
}

/// Finds a PulseAudio / PipeWire input source matching `preferred_name` (exact match when `Some`),
/// or the OS default physical (non-virtual) microphone when `None` / empty.
pub fn find_pulse_input_device(preferred_name: Option<&str>) -> Option<PulseDeviceInfo> {
    let snap = enumerate_pulse_devices()?;
    if let Some(target) = preferred_name.filter(|s| !s.is_empty()) {
        return match_pulse_device(&snap.sources, target).cloned();
    }
    if let Some(def) = snap.sources.iter().find(|d| {
        d.is_default
            && !should_hide_device(&d.display_name)
            && !is_virtual_audio_device(&d.display_name)
    }) {
        return Some(def.clone());
    }
    snap.sources
        .into_iter()
        .find(|d| !should_hide_device(&d.display_name) && !is_virtual_audio_device(&d.display_name))
}

/// Finds a PulseAudio / PipeWire output sink matching `preferred_name`, with optional fallback
/// to the OS default physical (non-virtual) speaker.
pub fn find_pulse_output_device(
    preferred_name: Option<&str>,
    fallback_to_default: bool,
) -> Option<PulseDeviceInfo> {
    let snap = enumerate_pulse_devices()?;
    if let Some(target) = preferred_name.filter(|s| !s.is_empty()) {
        if let Some(found) = match_pulse_device(&snap.sinks, target) {
            return Some(found.clone());
        }
        if !fallback_to_default {
            return None;
        }
    }
    if fallback_to_default {
        if let Some(def) = snap.sinks.iter().find(|d| {
            d.is_default
                && !should_hide_device(&d.display_name)
                && !is_virtual_audio_device(&d.display_name)
        }) {
            return Some(def.clone());
        }
        snap.sinks.into_iter().find(|d| {
            !should_hide_device(&d.display_name) && !is_virtual_audio_device(&d.display_name)
        })
    } else {
        None
    }
}

/// Finds a physical speaker sink for WebRTC AEC3 loopback capture via its `.monitor` source.
/// Never selects a virtual audio cable sink so Shizuka never feeds its own virtual mic into AEC.
pub fn find_pulse_aec_reference_sink(preferred_name: Option<&str>) -> Option<PulseDeviceInfo> {
    if let Some(target) = preferred_name.filter(|s| !s.is_empty()) {
        if should_hide_device(target) || is_virtual_audio_device(target) {
            return None;
        }
        return find_pulse_output_device(Some(target), false).filter(|d| {
            !should_hide_device(&d.display_name) && !is_virtual_audio_device(&d.display_name)
        });
    }
    find_pulse_output_device(None, true).filter(|d| {
        !should_hide_device(&d.display_name) && !is_virtual_audio_device(&d.display_name)
    })
}

/// Zero-allocation adaptive stereo downmixer matching `engine.rs::StereoDownmixer`.
struct StereoDownmixer {
    env0: f32,
    env1: f32,
    scale: f32,
}

impl StereoDownmixer {
    fn new() -> Self {
        Self {
            env0: 0.0,
            env1: 0.0,
            scale: 0.5,
        }
    }

    #[inline]
    fn process(&mut self, l: f32, r: f32) -> f32 {
        let l = if l.is_finite() { l } else { 0.0 };
        let r = if r.is_finite() { r } else { 0.0 };
        let a = l.abs();
        let b = r.abs();
        self.env0 = if a > self.env0 {
            0.9 * self.env0 + 0.1 * a
        } else {
            let d = self.env0 * 0.99995;
            if d < 1e-9 { 0.0 } else { d }
        };
        self.env1 = if b > self.env1 {
            0.9 * self.env1 + 0.1 * b
        } else {
            let d = self.env1 * 0.99995;
            if d < 1e-9 { 0.0 } else { d }
        };
        let hi = self.env0.max(self.env1);
        let lo = self.env0.min(self.env1);
        let target_scale = if hi > 1e-4 {
            if lo < hi * 0.12 { 1.0f32 } else { 0.5f32 }
        } else {
            self.scale
        };
        self.scale += (target_scale - self.scale) * 0.002;
        (l + r) * self.scale
    }
}

#[inline]
fn f32_slice_as_bytes_mut(buf: &mut [f32]) -> &mut [u8] {
    let ptr = buf.as_mut_ptr() as *mut u8;
    let len = std::mem::size_of_val(buf);
    unsafe { std::slice::from_raw_parts_mut(ptr, len) }
}

#[inline]
fn f32_slice_as_bytes(buf: &[f32]) -> &[u8] {
    let ptr = buf.as_ptr() as *const u8;
    let len = std::mem::size_of_val(buf);
    unsafe { std::slice::from_raw_parts(ptr, len) }
}

fn make_pulse_spec(sample_rate: u32, channels: u16) -> Result<Spec> {
    let ch = channels.clamp(1, 8) as u8;
    let spec = Spec {
        format: Format::F32le,
        channels: ch,
        rate: sample_rate.clamp(8_000, 192_000),
    };
    if !spec.is_valid() {
        return Err(anyhow!(
            "Invalid PulseAudio stream spec: {} Hz, {} ch",
            sample_rate,
            channels
        ));
    }
    Ok(spec)
}

/// Spawns a dedicated real-time capture thread reading 10ms chunks from a PulseAudio / PipeWire
/// source into the lock-free SPSC ring buffer.
pub(crate) fn spawn_pulse_input_stream(
    dev: &PulseDeviceInfo,
    mut prod: HeapProd<f32>,
    shared: Arc<SharedAudioState>,
    worker_thread: Thread,
    err_notifier: StreamErrorNotifier,
) -> Result<PulseAudioStream> {
    let sr = dev.sample_rate.clamp(8_000, 192_000);
    let ch = (dev.channels as usize).clamp(1, 8);
    let spec = make_pulse_spec(sr, ch as u16)?;
    let frames_per_chunk = ((sr as usize) / 100).clamp(128, 1_920); // ~10ms
    let chunk_bytes = (frames_per_chunk * ch * std::mem::size_of::<f32>()) as u32;
    let buf_attr = BufferAttr {
        maxlength: u32::MAX,
        tlength: u32::MAX,
        prebuf: u32::MAX,
        minreq: u32::MAX,
        fragsize: chunk_bytes,
    };

    let internal_name = dev.internal_name.clone();
    let stop_flag = Arc::new(AtomicBool::new(false));
    let stop_thread = Arc::clone(&stop_flag);
    let (init_tx, init_rx) = mpsc::sync_channel::<Result<(), String>>(1);

    let join = thread::Builder::new()
        .name("shizuka-pa-in".into())
        .spawn(move || {
            let simple = match Simple::new(
                None,
                "Shizuka",
                Direction::Record,
                Some(&internal_name),
                "Microphone Input",
                &spec,
                None,
                Some(&buf_attr),
            ) {
                Ok(s) => {
                    let _ = init_tx.send(Ok(()));
                    s
                }
                Err(e) => {
                    let _ = init_tx.send(Err(format!("PulseAudio record open failed: {:?}", e)));
                    return;
                }
            };

            let rt_handle = promote_linux_io_thread_to_real_time(sr);

            // Pre-allocate reusable buffers once before entering the RT audio loop.
            let mut raw_buf = vec![0.0f32; frames_per_chunk * ch];
            let mut mono_buf = vec![0.0f32; frames_per_chunk];
            let mut stereo_dm = StereoDownmixer::new();

            while !stop_thread.load(Ordering::Relaxed) {
                if simple.read(f32_slice_as_bytes_mut(&mut raw_buf)).is_err() {
                    if !stop_thread.load(Ordering::Relaxed) {
                        err_notifier.notify(cpal::StreamError::DeviceNotAvailable);
                    }
                    break;
                }
                if stop_thread.load(Ordering::Relaxed) {
                    break;
                }

                match ch {
                    1 => {
                        for (dst, &s) in mono_buf.iter_mut().zip(raw_buf.iter()) {
                            *dst = if s.is_finite() { s } else { 0.0 };
                        }
                    }
                    2 => {
                        for (i, dst) in mono_buf.iter_mut().enumerate() {
                            *dst = stereo_dm.process(raw_buf[i * 2], raw_buf[i * 2 + 1]);
                        }
                    }
                    _ => {
                        let inv = 1.0 / (ch as f32);
                        for (i, dst) in mono_buf.iter_mut().enumerate() {
                            let mut sum = 0.0f32;
                            for c in 0..ch {
                                let s = raw_buf[i * ch + c];
                                if s.is_finite() {
                                    sum += s;
                                }
                            }
                            *dst = sum * inv;
                        }
                    }
                }

                let pushed = prod.push_slice(&mono_buf);
                let dropped = (frames_per_chunk - pushed) as u64;

                shared
                    .input_callback_frames
                    .fetch_add(frames_per_chunk as u64, Ordering::Relaxed);
                shared
                    .observed_in_block_frames
                    .fetch_max(frames_per_chunk as u32, Ordering::Relaxed);
                if dropped > 0 {
                    shared
                        .input_drop_count
                        .fetch_add(dropped, Ordering::Relaxed);
                }
                worker_thread.unpark();
            }

            if let Some(h) = rt_handle {
                let _ = demote_current_thread_from_real_time(h);
            }
        })?;

    match init_rx.recv_timeout(Duration::from_secs(5)) {
        Ok(Ok(())) => Ok(PulseAudioStream {
            stop_flag,
            join: Some(join),
        }),
        Ok(Err(msg)) => {
            let _ = join.join();
            Err(anyhow!("{}", msg))
        }
        Err(_) => {
            stop_flag.store(true, Ordering::SeqCst);
            Err(anyhow!("Timed out opening PulseAudio input stream"))
        }
    }
}

/// Spawns a dedicated real-time playback thread reading mono audio from the lock-free SPSC
/// ring buffer and writing 10ms chunks to a PulseAudio / PipeWire sink (virtual mic or monitor).
pub(crate) fn spawn_pulse_output_stream(
    dev: &PulseDeviceInfo,
    stream_desc: &'static str,
    mut cons: HeapCons<f32>,
    underrun_shared: Option<Arc<SharedAudioState>>,
    err_notifier: StreamErrorNotifier,
) -> Result<PulseAudioStream> {
    let sr = dev.sample_rate.clamp(8_000, 192_000);
    let ch = (dev.channels as usize).clamp(1, 8);
    let spec = make_pulse_spec(sr, ch as u16)?;
    let frames_per_chunk = ((sr as usize) / 100).clamp(128, 1_920); // ~10ms
    let chunk_bytes = (frames_per_chunk * ch * std::mem::size_of::<f32>()) as u32;
    let buf_attr = BufferAttr {
        maxlength: chunk_bytes.saturating_mul(4),
        tlength: chunk_bytes.saturating_mul(2),
        prebuf: u32::MAX,
        minreq: chunk_bytes,
        fragsize: u32::MAX,
    };

    let internal_name = dev.internal_name.clone();
    let stop_flag = Arc::new(AtomicBool::new(false));
    let stop_thread = Arc::clone(&stop_flag);
    let (init_tx, init_rx) = mpsc::sync_channel::<Result<(), String>>(1);

    let join = thread::Builder::new()
        .name("shizuka-pa-out".into())
        .spawn(move || {
            let simple = match Simple::new(
                None,
                "Shizuka",
                Direction::Playback,
                Some(&internal_name),
                stream_desc,
                &spec,
                None,
                Some(&buf_attr),
            ) {
                Ok(s) => {
                    let _ = init_tx.send(Ok(()));
                    s
                }
                Err(e) => {
                    let _ = init_tx.send(Err(format!("PulseAudio playback open failed: {:?}", e)));
                    return;
                }
            };

            let rt_handle = promote_linux_io_thread_to_real_time(sr);

            let mut mono_buf = vec![0.0f32; frames_per_chunk];
            let mut out_buf = vec![0.0f32; frames_per_chunk * ch];
            let mut last_sample = 0.0f32;

            while !stop_thread.load(Ordering::Relaxed) {
                let popped = cons.pop_slice(&mut mono_buf);
                let had_underrun = popped < frames_per_chunk;

                for (i, &sample) in mono_buf.iter().enumerate() {
                    let val = if i < popped {
                        last_sample = sample;
                        sample
                    } else {
                        last_sample *= 0.95;
                        if last_sample.abs() < 1e-6 {
                            last_sample = 0.0;
                        }
                        last_sample
                    };
                    let base = i * ch;
                    for c in 0..ch {
                        out_buf[base + c] = if c < 2 { val } else { 0.0 };
                    }
                }

                if simple.write(f32_slice_as_bytes(&out_buf)).is_err() {
                    if !stop_thread.load(Ordering::Relaxed) {
                        err_notifier.notify(cpal::StreamError::DeviceNotAvailable);
                    }
                    break;
                }

                if let Some(ref sh) = underrun_shared {
                    sh.output_callback_frames
                        .fetch_add(frames_per_chunk as u64, Ordering::Relaxed);
                    sh.observed_out_block_frames
                        .fetch_max(frames_per_chunk as u32, Ordering::Relaxed);
                    if had_underrun {
                        sh.output_underrun_count.fetch_add(1, Ordering::Relaxed);
                    }
                }
            }

            if let Some(h) = rt_handle {
                let _ = demote_current_thread_from_real_time(h);
            }
        })?;

    match init_rx.recv_timeout(Duration::from_secs(5)) {
        Ok(Ok(())) => Ok(PulseAudioStream {
            stop_flag,
            join: Some(join),
        }),
        Ok(Err(msg)) => {
            let _ = join.join();
            Err(anyhow!("{}", msg))
        }
        Err(_) => {
            stop_flag.store(true, Ordering::SeqCst);
            Err(anyhow!("Timed out opening PulseAudio output stream"))
        }
    }
}

/// Spawns a speaker loopback capture stream on the target physical speaker's `.monitor` source
/// so Shizuka's WebRTC AEC3 engine receives far-end conference audio in real time on Linux.
pub(crate) fn spawn_pulse_aec_loopback_stream(
    ref_name: Option<&str>,
    err_notifier: StreamErrorNotifier,
) -> Result<(PulseAudioStream, AecRefSink, String)> {
    let explicit = ref_name.filter(|s| !s.is_empty());
    let sink = find_pulse_aec_reference_sink(explicit).ok_or_else(|| {
        if let Some(name) = explicit {
            match i18n::current_locale() {
                Locale::Ja => anyhow!("エコー除去用のスピーカー「{}」が見つかりません", name),
                Locale::En => anyhow!("Echo cancellation speaker \"{}\" not found", name),
            }
        } else {
            anyhow!(
                "{}",
                i18n::tr(
                    "エコー除去用のスピーカーが見つかりません",
                    "No speaker found for echo cancellation"
                )
            )
        }
    })?;

    let monitor_source = sink
        .monitor_source_name
        .clone()
        .unwrap_or_else(|| format!("{}.monitor", sink.internal_name));
    let actual_name = sink.display_name.clone();
    let sr = sink.sample_rate.clamp(8_000, 192_000);
    let ch = (sink.channels as usize).clamp(1, 8);
    let spec = make_pulse_spec(sr, ch as u16)?;
    let frames_per_chunk = ((sr as usize) / 100).clamp(128, 1_920);
    let chunk_bytes = (frames_per_chunk * ch * std::mem::size_of::<f32>()) as u32;
    let buf_attr = BufferAttr {
        maxlength: u32::MAX,
        tlength: u32::MAX,
        prebuf: u32::MAX,
        minreq: u32::MAX,
        fragsize: chunk_bytes,
    };

    let rb_cap = (sr as usize / 2).max(8_192);
    let rb = ringbuf::HeapRb::<f32>::new(rb_cap);
    let (mut prod, cons) = rb.split();
    let observed_block = Arc::new(AtomicU32::new(0));
    let aec_sink = AecRefSink::new(cons, sr, Arc::clone(&observed_block))?;

    let stop_flag = Arc::new(AtomicBool::new(false));
    let stop_thread = Arc::clone(&stop_flag);
    let (init_tx, init_rx) = mpsc::sync_channel::<Result<(), String>>(1);

    let join = thread::Builder::new()
        .name("shizuka-pa-aec".into())
        .spawn(move || {
            let simple = match Simple::new(
                None,
                "Shizuka",
                Direction::Record,
                Some(&monitor_source),
                "Echo Cancellation Reference",
                &spec,
                None,
                Some(&buf_attr),
            ) {
                Ok(s) => {
                    let _ = init_tx.send(Ok(()));
                    s
                }
                Err(e) => {
                    let _ = init_tx.send(Err(format!(
                        "PulseAudio loopback monitor open failed: {:?}",
                        e
                    )));
                    return;
                }
            };

            let mut raw_buf = vec![0.0f32; frames_per_chunk * ch];
            let mut mono_buf = vec![0.0f32; frames_per_chunk];
            let inv = 1.0 / (ch as f32);

            while !stop_thread.load(Ordering::Relaxed) {
                if simple.read(f32_slice_as_bytes_mut(&mut raw_buf)).is_err() {
                    if !stop_thread.load(Ordering::Relaxed) {
                        err_notifier.notify(cpal::StreamError::DeviceNotAvailable);
                    }
                    break;
                }
                if stop_thread.load(Ordering::Relaxed) {
                    break;
                }

                for (i, dst) in mono_buf.iter_mut().enumerate() {
                    let mut sum = 0.0f32;
                    for c in 0..ch {
                        let s = raw_buf[i * ch + c];
                        if s.is_finite() {
                            sum += s;
                        }
                    }
                    *dst = sum * inv;
                }

                let _ = prod.push_slice(&mono_buf);
                observed_block.fetch_max(frames_per_chunk as u32, Ordering::Relaxed);
            }
        })?;

    match init_rx.recv_timeout(Duration::from_secs(5)) {
        Ok(Ok(())) => Ok((
            PulseAudioStream {
                stop_flag,
                join: Some(join),
            },
            aec_sink,
            actual_name,
        )),
        Ok(Err(msg)) => {
            let _ = join.join();
            Err(anyhow!("{}", msg))
        }
        Err(_) => {
            stop_flag.store(true, Ordering::SeqCst);
            Err(anyhow!("Timed out opening PulseAudio loopback stream"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_disambiguate_display_names_only_on_collision() {
        let mut devs = vec![
            PulseDeviceInfo {
                internal_name: "alsa_input.usb1".into(),
                display_name: "USB Mic".into(),
                monitor_source_name: None,
                sample_rate: 48_000,
                channels: 1,
                is_default: true,
            },
            PulseDeviceInfo {
                internal_name: "alsa_input.usb2".into(),
                display_name: "USB Mic".into(),
                monitor_source_name: None,
                sample_rate: 48_000,
                channels: 1,
                is_default: false,
            },
            PulseDeviceInfo {
                internal_name: "shizuka_virtual_mic_source".into(),
                display_name: "Shizuka Virtual Mic".into(),
                monitor_source_name: None,
                sample_rate: 48_000,
                channels: 1,
                is_default: false,
            },
        ];
        disambiguate_display_names(&mut devs);
        assert_eq!(devs[0].display_name, "USB Mic [alsa_input.usb1]");
        assert_eq!(devs[1].display_name, "USB Mic [alsa_input.usb2]");
        assert_eq!(devs[2].display_name, "Shizuka Virtual Mic");
    }

    #[test]
    fn test_make_pulse_spec_clamps_valid_range() {
        let spec = make_pulse_spec(48_000, 2).unwrap();
        assert_eq!(spec.rate, 48_000);
        assert_eq!(spec.channels, 2);
        assert_eq!(spec.format, Format::F32le);
    }

    #[test]
    fn test_ignore_sigxcpu_sets_sig_ign() {
        ignore_sigxcpu_once();
        let mut action: libc::sigaction = unsafe { std::mem::zeroed() };
        let rc = unsafe { libc::sigaction(libc::SIGXCPU, std::ptr::null(), &mut action) };
        assert_eq!(rc, 0);
        assert_eq!(action.sa_sigaction, libc::SIG_IGN);
    }
}
