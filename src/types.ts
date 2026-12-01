export interface AudioDeviceInfo {
  name: string;
  is_default: boolean;
  is_virtual_cable: boolean;
  sample_rate: number;
  channels: number;
}

export interface DeviceListResponse {
  inputs: AudioDeviceInfo[];
  outputs: AudioDeviceInfo[];
  recommended_virtual_output: string | null;
  has_virtual_cable: boolean;
  platform: string;
}

export type ModelVariant = "standard" | "low_latency";

export type ShortcutAction =
  | "toggle_nc"
  | "toggle_mute"
  | "toggle_dictation"
  | "cancel_dictation"
  | "summarize_replay";

export type LanguagePreference = "auto" | "ja" | "en";

export type Locale = "ja" | "en";

export type AiProvider = "gemini" | "openai" | "claude" | "custom_openai";

export type DictationMode = "standard" | "polite" | "english" | "custom";

export type SecretSlot = "gemini" | "openai" | "claude" | "custom" | "stt";

export interface AiSettings {
  enabled: boolean;
  provider: AiProvider;
  gemini_model: string;
  openai_model: string;
  claude_model: string;
  custom_base_url: string;
  custom_model: string;
  custom_supports_audio_input: boolean;
  stt_base_url: string;
  stt_model: string;
  dictation_mode: DictationMode;
  auto_paste: boolean;
  mute_virtual_during_dictation: boolean;
  floating_card_enabled: boolean;
  replay_buffer_minutes: number;
  dictionary_terms: string;
  custom_prompt: string;
}

export interface AiKeyStatus {
  gemini: boolean;
  openai: boolean;
  claude: boolean;
  custom: boolean;
  stt: boolean;
}

export interface AiConnectionTestResult {
  ok: boolean;
  provider_label: string;
  model_used: string;
  latency_ms: number;
  message: string;
}

export interface SoundRecommendedParams {
  input_gain_db: number;
  atten_lim_db: number;
  hpf_enabled: boolean;
  agc_enabled: boolean;
  vad_gate_enabled: boolean;
  vad_threshold_db: number;
}

export interface SoundDiagnosisResult {
  summary: string;
  observations: string[];
  used_native_audio: boolean;
  model_used: string;
  already_optimal: boolean;
  recommended: SoundRecommendedParams;
}

export interface DictationEntry {
  id: number;
  text: string;
  mode: DictationMode;
  model_used: string;
  duration_sec: number;
  created_epoch_ms: number;
}

export interface DictationStateSnapshot {
  entries: DictationEntry[];
  last_notice: string | null;
  last_error: string | null;
}

export interface ReplaySummaryEntry {
  id: number;
  headline: string;
  points: string[];
  translation: string | null;
  model_used: string;
  duration_sec: number;
  had_remote_audio: boolean;
  created_epoch_ms: number;
}

export interface ReplayStateSnapshot {
  entries: ReplaySummaryEntry[];
  last_notice: string | null;
  last_error: string | null;
}

export interface AppConfig {
  input_device: string | null;
  output_device: string | null;
  monitor_device: string | null;
  aec_reference_device: string | null;
  nc_enabled: boolean;
  model_variant: ModelVariant;
  atten_lim_db: number;
  post_filter_beta: number;
  input_gain_db: number;
  min_db_thresh: number;
  vad_gate_enabled: boolean;
  vad_threshold_db: number;
  hpf_enabled: boolean;
  agc_enabled: boolean;
  aec_enabled: boolean;
  voice_gate_enabled: boolean;
  voice_gate_threshold: number;
  voice_profile: number[] | null;
  voice_fbank_tilt?: number[] | null;
  monitor_volume: number;
  stream_active: boolean;
  shortcut_toggle_nc: string | null;
  shortcut_toggle_mute: string | null;
  shortcut_toggle_dictation: string | null;
  shortcut_cancel_dictation: string | null;
  shortcut_summarize_replay: string | null;
  shortcut_sound_enabled: boolean;
  language: LanguagePreference;
  ai: AiSettings;
}

export type ConnectionState =
  | "running"
  | "waiting_device"
  | "reconnecting"
  | "stopped";

export interface EngineDeviceStatus {
  connection_state: ConnectionState;
  waiting_device_name: string | null;
  active_input_name: string | null;
  active_output_name: string | null;
  active_monitor_name: string | null;
  active_aec_ref_name: string | null;
  input_sample_rate: number;
  output_sample_rate: number;
  reconnect_count: number;
  input_drop_count: number;
  output_underrun_count: number;
  last_error: string | null;
}

export interface AudioTelemetry {
  stream_running: boolean;
  nc_enabled: boolean;
  mic_muted: boolean;
  model_variant: ModelVariant;
  vad_gate_enabled: boolean;
  vad_speaking: boolean;
  hpf_enabled: boolean;
  agc_enabled: boolean;
  agc_gain_db: number;
  aec_enabled: boolean;
  aec_active: boolean;
  aec_erle_db: number;
  voice_gate_enabled: boolean;
  has_voice_profile: boolean;
  voice_gate_blocking: boolean;
  voice_gate_similarity: number;
  voice_learn_progress: number;
  clipping_active: boolean;
  clip_count: number;
  config_revision: number;
  virtual_out_connected: boolean;
  live_monitor_enabled: boolean;
  monitor_clean: boolean;
  monitor_volume: number;
  monitor_rms_db: number;
  input_rms_db: number;
  output_rms_db: number;
  noise_reduced_db: number;
  lsnr_db: number;
  drift_ppm: number;
  latency_ms: number;
  cpu_load_pct: number;
  ai_diag_capturing: boolean;
  ai_diag_progress_pct: number;
  ai_dict_recording: boolean;
  ai_dict_processing: boolean;
  ai_dict_elapsed_ds: number;
  ai_dict_muted_virtual: boolean;
  ai_replay_buffer_minutes: number;
  ai_replay_buffered_sec: number;
  ai_replay_processing: boolean;
  status: EngineDeviceStatus;
}

export interface InstallDriverResult {
  success: boolean;
  device_detected_now: boolean;
  detected_device_name: string | null;
  reboot_recommended: boolean;
  message: string;
}

export interface UpdateCheckResult {
  current_version: string;
  available: boolean;
  latest_version: string | null;
  date: string | null;
  notes: string | null;
  is_portable: boolean;
  releases_url: string;
}

export interface UpdateProgressSnapshot {
  phase: "idle" | "downloading" | "installing" | "error";
  downloaded_bytes: number;
  total_bytes: number | null;
  error: string | null;
}
