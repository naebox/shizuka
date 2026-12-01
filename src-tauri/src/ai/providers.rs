use std::sync::OnceLock;
use std::time::{Duration, Instant};

use anyhow::{anyhow, Result};
use base64::engine::general_purpose::STANDARD as BASE64_STD;
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::ai::credentials::{get_secret, SecretSlot};
use crate::ai::wav::{encode_wav_mono_16k_f32, encode_wav_mono_16k_i16};
use crate::config::{AiProvider, AiSettings, DictationMode};
use crate::i18n::{tr_for, Locale};

const GEMINI_INTERACTIONS_URL: &str =
    "https://generativelanguage.googleapis.com/v1beta/interactions";
const OPENAI_CHAT_URL: &str = "https://api.openai.com/v1/chat/completions";
const ANTHROPIC_MESSAGES_URL: &str = "https://api.anthropic.com/v1/messages";
const DEFAULT_GEMINI_MODEL: &str = "gemini-4-hydrogen";

static HTTP_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

fn http_client() -> &'static reqwest::Client {
    HTTP_CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(12))
            .timeout(Duration::from_secs(75))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new())
    })
}

/// Upgrades legacy/deprecated model defaults so existing `settings.json` files seamlessly adopt
/// current generation defaults (`gemini-4-hydrogen`, `claude-sonnet-5-5`, `gpt-audio-mini`).
pub fn normalize_ai_models(settings: &mut AiSettings) {
    settings.gemini_model = normalize_gemini_model(&settings.gemini_model);
    if settings.openai_model.trim().is_empty()
        || settings.openai_model.trim() == "gpt-4o-mini-audio-preview"
    {
        settings.openai_model = "gpt-audio-mini".to_string();
    }
    if settings.claude_model.trim().is_empty()
        || settings.claude_model.trim() == "claude-sonnet-4-5"
    {
        settings.claude_model = "claude-sonnet-5-5".to_string();
    }
    if settings.custom_model.trim() == "qwen2.5:14b" {
        settings.custom_model = "qwen3.5:9b".to_string();
    }
    if settings.stt_model.trim().is_empty() {
        settings.stt_model = "gpt-transcribe".to_string();
    }
}
pub fn normalize_gemini_model(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return DEFAULT_GEMINI_MODEL.to_string();
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("gemini-2.5")
        || lower.starts_with("gemini-2.0")
        || lower.starts_with("gemini-1.5")
    {
        return DEFAULT_GEMINI_MODEL.to_string();
    }
    trimmed.to_string()
}

fn validate_http_base_url(raw: &str, locale: Locale) -> Result<String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.starts_with("https://") || trimmed.starts_with("http://") {
        Ok(trimmed.to_string())
    } else {
        Err(anyhow!(
            "{}",
            tr_for(
                locale,
                "エンドポイントURLは http:// または https:// で始まる必要があります",
                "Endpoint URL must start with http:// or https://"
            )
        ))
    }
}

fn is_local_endpoint(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("http://localhost")
        || lower.starts_with("http://127.0.0.1")
        || lower.starts_with("http://[::1]")
}

fn require_key(slot: SecretSlot, provider_name: &str, locale: Locale) -> Result<String> {
    get_secret(slot).ok_or_else(|| match locale {
        Locale::Ja => anyhow!("{} の API キーが設定されていません", provider_name),
        Locale::En => anyhow!("{} API key is not configured", provider_name),
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiConnectionTestResult {
    pub ok: bool,
    pub provider_label: String,
    pub model_used: String,
    pub latency_ms: u64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoundDiagnosisTelemetry {
    pub duration_sec: f32,
    pub raw_rms_db: f32,
    pub raw_peak_db: f32,
    pub enh_rms_db: f32,
    pub noise_floor_db: f32,
    pub avg_lsnr_db: f32,
    pub speech_ratio_pct: f32,
    pub clipped_frames: u32,
    pub cur_input_gain_db: f32,
    pub cur_atten_lim_db: f32,
    pub cur_hpf_enabled: bool,
    pub cur_agc_enabled: bool,
    pub cur_vad_enabled: bool,
    pub cur_vad_threshold_db: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoundRecommendedParams {
    pub input_gain_db: f32,
    pub atten_lim_db: f32,
    pub hpf_enabled: bool,
    pub agc_enabled: bool,
    pub vad_gate_enabled: bool,
    pub vad_threshold_db: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoundDiagnosisResult {
    pub summary: String,
    pub observations: Vec<String>,
    pub used_native_audio: bool,
    pub model_used: String,
    pub already_optimal: bool,
    pub recommended: SoundRecommendedParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplaySummaryPayload {
    pub empty: bool,
    pub headline: String,
    pub points: Vec<String>,
    pub translation: Option<String>,
    pub model_used: String,
}

fn extract_api_error_detail(status: reqwest::StatusCode, body_text: &str) -> String {
    if let Ok(v) = serde_json::from_str::<Value>(body_text) {
        if let Some(msg) = v
            .get("error")
            .and_then(|e| e.get("message"))
            .and_then(Value::as_str)
        {
            return format!("HTTP {}: {}", status.as_u16(), msg);
        }
        if let Some(msg) = v
            .get("errors")
            .and_then(Value::as_array)
            .and_then(|arr| arr.first())
            .and_then(|e| e.get("message"))
            .and_then(Value::as_str)
        {
            return format!("HTTP {}: {}", status.as_u16(), msg);
        }
    }
    let snippet: String = body_text.chars().take(180).collect();
    if snippet.trim().is_empty() {
        format!("HTTP {}", status.as_u16())
    } else {
        format!("HTTP {}: {}", status.as_u16(), snippet.trim())
    }
}

/// Extracts trailing `model_output` text parts from a Gemini `interactions` response JSON.
pub fn extract_gemini_interaction_text(v: &Value) -> Option<String> {
    if let Some(steps) = v.get("steps").and_then(Value::as_array) {
        let mut collected = String::new();
        for step in steps.iter().rev() {
            if step.get("type").and_then(Value::as_str) == Some("model_output") {
                if let Some(contents) = step.get("content").and_then(Value::as_array) {
                    let mut step_text = String::new();
                    for item in contents {
                        if item.get("type").and_then(Value::as_str) == Some("text") {
                            if let Some(t) = item.get("text").and_then(Value::as_str) {
                                step_text.push_str(t);
                            }
                        }
                    }
                    if !step_text.is_empty() {
                        collected = format!("{}{}", step_text, collected);
                    }
                }
            } else if !collected.is_empty() {
                break;
            }
        }
        if !collected.trim().is_empty() {
            return Some(collected);
        }
    }
    if let Some(outputs) = v.get("outputs").and_then(Value::as_array) {
        let mut out_text = String::new();
        for item in outputs {
            if item.get("type").and_then(Value::as_str) == Some("text") {
                if let Some(t) = item.get("text").and_then(Value::as_str) {
                    out_text.push_str(t);
                }
            }
        }
        if !out_text.trim().is_empty() {
            return Some(out_text);
        }
    }
    v.get("output_text")
        .and_then(Value::as_str)
        .map(|s| s.to_string())
}

fn extract_openai_chat_text(v: &Value) -> Option<String> {
    let msg = v
        .get("choices")
        .and_then(Value::as_array)?
        .first()?
        .get("message")?;
    if let Some(s) = msg.get("content").and_then(Value::as_str) {
        if !s.trim().is_empty() {
            return Some(s.to_string());
        }
    }
    if let Some(arr) = msg.get("content").and_then(Value::as_array) {
        let mut buf = String::new();
        for item in arr {
            if let Some(t) = item.get("text").and_then(Value::as_str) {
                buf.push_str(t);
            }
        }
        if !buf.trim().is_empty() {
            return Some(buf);
        }
    }
    msg.get("audio")
        .and_then(|a| a.get("transcript"))
        .and_then(Value::as_str)
        .map(|s| s.to_string())
}

fn extract_claude_text(v: &Value) -> Option<String> {
    let arr = v.get("content").and_then(Value::as_array)?;
    let mut out = String::new();
    for block in arr {
        if block.get("type").and_then(Value::as_str) == Some("text") {
            if let Some(t) = block.get("text").and_then(Value::as_str) {
                out.push_str(t);
            }
        }
    }
    if out.trim().is_empty() {
        None
    } else {
        Some(out)
    }
}

/// Builds an RFC 7578 `multipart/form-data` payload for OpenAI Whisper-compatible `/audio/transcriptions`.
pub fn build_whisper_multipart_body(boundary: &str, model: &str, wav_bytes: &[u8]) -> Vec<u8> {
    build_whisper_multipart_body_with_prompt(boundary, model, wav_bytes, None)
}

pub fn build_whisper_multipart_body_with_prompt(
    boundary: &str,
    model: &str,
    wav_bytes: &[u8],
    prompt_hint: Option<&str>,
) -> Vec<u8> {
    let hint = prompt_hint.map(str::trim).filter(|s| !s.is_empty());
    let mut body = Vec::with_capacity(wav_bytes.len() + 512 + hint.map_or(0, str::len));
    body.extend_from_slice(format!("--{}\r\n", boundary).as_bytes());
    body.extend_from_slice(b"Content-Disposition: form-data; name=\"model\"\r\n\r\n");
    body.extend_from_slice(model.as_bytes());
    body.extend_from_slice(b"\r\n");

    if let Some(p) = hint {
        body.extend_from_slice(format!("--{}\r\n", boundary).as_bytes());
        body.extend_from_slice(b"Content-Disposition: form-data; name=\"prompt\"\r\n\r\n");
        body.extend_from_slice(p.as_bytes());
        body.extend_from_slice(b"\r\n");
    }

    body.extend_from_slice(format!("--{}\r\n", boundary).as_bytes());
    body.extend_from_slice(
        b"Content-Disposition: form-data; name=\"file\"; filename=\"audio.wav\"\r\n",
    );
    body.extend_from_slice(b"Content-Type: audio/wav\r\n\r\n");
    body.extend_from_slice(wav_bytes);
    body.extend_from_slice(b"\r\n");

    body.extend_from_slice(format!("--{}--\r\n", boundary).as_bytes());
    body
}

async fn transcribe_whisper_compatible(
    stt_base_url: &str,
    stt_model: &str,
    api_key: Option<&str>,
    wav_bytes: &[u8],
    prompt_hint: Option<&str>,
    locale: Locale,
) -> Result<String> {
    let base = validate_http_base_url(stt_base_url, locale)?;
    let url = format!("{}/audio/transcriptions", base);
    let model = if stt_model.trim().is_empty() {
        "whisper-1"
    } else {
        stt_model.trim()
    };
    let boundary = "----ShizukaAudioBoundary9f8e7d6c";
    let body = build_whisper_multipart_body_with_prompt(boundary, model, wav_bytes, prompt_hint);

    let mut req = http_client()
        .post(&url)
        .header(
            "Content-Type",
            format!("multipart/form-data; boundary={}", boundary),
        )
        .body(body);
    if let Some(key) = api_key.map(str::trim).filter(|k| !k.is_empty()) {
        req = req.header("Authorization", format!("Bearer {}", key));
    }

    let resp = req.send().await.map_err(|e| {
        anyhow!(
            "{}: {}",
            tr_for(
                locale,
                "音声認識サーバーへの接続に失敗しました",
                "Failed to connect to speech-to-text endpoint"
            ),
            e
        )
    })?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(anyhow!(
            "{} ({})",
            tr_for(locale, "音声認識エラー", "Speech-to-text error"),
            extract_api_error_detail(status, &text)
        ));
    }
    if let Ok(v) = serde_json::from_str::<Value>(&text) {
        if let Some(t) = v.get("text").and_then(Value::as_str) {
            return Ok(t.trim().to_string());
        }
    }
    Ok(text.trim().to_string())
}

/// Tests connectivity and credentials for the currently selected AI provider.
pub async fn test_connection(settings: &AiSettings, locale: Locale) -> Result<AiConnectionTestResult> {
    let t0 = Instant::now();
    match settings.provider {
        AiProvider::Gemini => {
            let key = require_key(SecretSlot::Gemini, "Google Gemini", locale)?;
            let model = normalize_gemini_model(&settings.gemini_model);
            let payload = json!({
                "model": model,
                "store": false,
                "input": "Reply with the single word OK.",
                "generation_config": {
                    "max_output_tokens": 16
                }
            });
            let resp = http_client()
                .post(GEMINI_INTERACTIONS_URL)
                .header("x-goog-api-key", key)
                .json(&payload)
                .send()
                .await
                .map_err(|e| {
                    anyhow!(
                        "{}: {}",
                        tr_for(
                            locale,
                            "Gemini API への接続に失敗しました",
                            "Failed to connect to Gemini API"
                        ),
                        e
                    )
                })?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(anyhow!(
                    "{} ({})",
                    tr_for(locale, "Gemini 認証・応答エラー", "Gemini API error"),
                    extract_api_error_detail(status, &body)
                ));
            }
            let latency_ms = t0.elapsed().as_millis() as u64;
            Ok(AiConnectionTestResult {
                ok: true,
                provider_label: "Google Gemini".to_string(),
                model_used: model.clone(),
                latency_ms,
                message: match locale {
                    Locale::Ja => format!("接続成功（{} · {} ms）", model, latency_ms),
                    Locale::En => format!("Connected ({} · {} ms)", model, latency_ms),
                },
            })
        }
        AiProvider::OpenAi => {
            let key = require_key(SecretSlot::OpenAi, "OpenAI", locale)?;
            let model = if settings.openai_model.trim().is_empty() {
                "gpt-audio-mini".to_string()
            } else {
                settings.openai_model.trim().to_string()
            };
            let is_audio_model = model.to_ascii_lowercase().contains("audio");
            let payload = if is_audio_model {
                let silent_wav = encode_wav_mono_16k_f32(&[0.0_f32; 1600]);
                json!({
                    "model": model,
                    "modalities": ["text"],
                    "max_completion_tokens": 16,
                    "messages": [{
                        "role": "user",
                        "content": [
                            { "type": "text", "text": "Reply with OK." },
                            {
                                "type": "input_audio",
                                "input_audio": {
                                    "data": BASE64_STD.encode(&silent_wav),
                                    "format": "wav"
                                }
                            }
                        ]
                    }]
                })
            } else {
                json!({
                    "model": model,
                    "max_completion_tokens": 16,
                    "messages": [{ "role": "user", "content": "Reply with OK." }]
                })
            };

            let resp = http_client()
                .post(OPENAI_CHAT_URL)
                .header("Authorization", format!("Bearer {}", key))
                .json(&payload)
                .send()
                .await
                .map_err(|e| {
                    anyhow!(
                        "{}: {}",
                        tr_for(
                            locale,
                            "OpenAI API への接続に失敗しました",
                            "Failed to connect to OpenAI API"
                        ),
                        e
                    )
                })?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(anyhow!(
                    "{} ({})",
                    tr_for(locale, "OpenAI 認証・応答エラー", "OpenAI API error"),
                    extract_api_error_detail(status, &body)
                ));
            }
            let latency_ms = t0.elapsed().as_millis() as u64;
            Ok(AiConnectionTestResult {
                ok: true,
                provider_label: "OpenAI".to_string(),
                model_used: model.clone(),
                latency_ms,
                message: match locale {
                    Locale::Ja => format!("接続成功（{} · {} ms）", model, latency_ms),
                    Locale::En => format!("Connected ({} · {} ms)", model, latency_ms),
                },
            })
        }
        AiProvider::Claude => {
            let key = require_key(SecretSlot::Claude, "Anthropic Claude", locale)?;
            let model = if settings.claude_model.trim().is_empty() {
                "claude-sonnet-5-5".to_string()
            } else {
                settings.claude_model.trim().to_string()
            };
            if !settings.stt_base_url.trim().is_empty() {
                let _ = validate_http_base_url(&settings.stt_base_url, locale)?;
            }
            let payload = json!({
                "model": model,
                "max_tokens": 16,
                "messages": [{ "role": "user", "content": "Reply with OK." }]
            });
            let resp = http_client()
                .post(ANTHROPIC_MESSAGES_URL)
                .header("x-api-key", key)
                .header("anthropic-version", "2023-06-01")
                .json(&payload)
                .send()
                .await
                .map_err(|e| {
                    anyhow!(
                        "{}: {}",
                        tr_for(
                            locale,
                            "Claude API への接続に失敗しました",
                            "Failed to connect to Claude API"
                        ),
                        e
                    )
                })?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(anyhow!(
                    "{} ({})",
                    tr_for(locale, "Claude 認証・応答エラー", "Claude API error"),
                    extract_api_error_detail(status, &body)
                ));
            }
            let latency_ms = t0.elapsed().as_millis() as u64;
            Ok(AiConnectionTestResult {
                ok: true,
                provider_label: "Anthropic Claude".to_string(),
                model_used: model.clone(),
                latency_ms,
                message: match locale {
                    Locale::Ja => format!("接続成功（{} · {} ms）", model, latency_ms),
                    Locale::En => format!("Connected ({} · {} ms)", model, latency_ms),
                },
            })
        }
        AiProvider::CustomOpenAi => {
            let base = validate_http_base_url(&settings.custom_base_url, locale)?;
            let model = settings.custom_model.trim();
            if model.is_empty() {
                return Err(anyhow!(
                    "{}",
                    tr_for(
                        locale,
                        "カスタム接続先のモデル名を入力してください",
                        "Please enter a model name for the custom endpoint"
                    )
                ));
            }
            if !settings.custom_supports_audio_input && !settings.stt_base_url.trim().is_empty() {
                let _ = validate_http_base_url(&settings.stt_base_url, locale)?;
            }
            let url = format!("{}/chat/completions", base);
            let payload = json!({
                "model": model,
                "max_tokens": 16,
                "messages": [{ "role": "user", "content": "Reply with OK." }]
            });
            let mut req = http_client().post(&url).json(&payload);
            if let Some(key) = get_secret(SecretSlot::Custom) {
                req = req.header("Authorization", format!("Bearer {}", key));
            }
            let resp = req.send().await.map_err(|e| {
                anyhow!(
                    "{}: {}",
                    tr_for(
                        locale,
                        "カスタムエンドポイントへの接続に失敗しました",
                        "Failed to connect to custom endpoint"
                    ),
                    e
                )
            })?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(anyhow!(
                    "{} ({})",
                    tr_for(
                        locale,
                        "カスタムエンドポイント応答エラー",
                        "Custom endpoint error"
                    ),
                    extract_api_error_detail(status, &body)
                ));
            }
            let latency_ms = t0.elapsed().as_millis() as u64;
            Ok(AiConnectionTestResult {
                ok: true,
                provider_label: tr_for(locale, "OpenAI 互換", "OpenAI-Compatible").to_string(),
                model_used: model.to_string(),
                latency_ms,
                message: match locale {
                    Locale::Ja => format!("接続成功（{} · {} ms）", model, latency_ms),
                    Locale::En => format!("Connected ({} · {} ms)", model, latency_ms),
                },
            })
        }
    }
}

fn diagnosis_json_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "summary": { "type": "string" },
            "observations": {
                "type": "array",
                "items": { "type": "string" }
            },
            "already_optimal": { "type": "boolean" },
            "input_gain_db": { "type": "number" },
            "atten_lim_db": { "type": "number" },
            "hpf_enabled": { "type": "boolean" },
            "agc_enabled": { "type": "boolean" },
            "vad_gate_enabled": { "type": "boolean" },
            "vad_threshold_db": { "type": "number" }
        },
        "required": [
            "summary",
            "observations",
            "already_optimal",
            "input_gain_db",
            "atten_lim_db",
            "hpf_enabled",
            "agc_enabled",
            "vad_gate_enabled",
            "vad_threshold_db"
        ]
    })
}

fn build_diagnosis_prompt(
    tel: &SoundDiagnosisTelemetry,
    transcript_hint: Option<&str>,
    locale: Locale,
) -> String {
    let lang_rule = match locale {
        Locale::Ja => "日本語（自然で簡潔なです・ます調）で回答してください。",
        Locale::En => "Write `summary` and `observations` in concise, natural English.",
    };
    let stt_line = match transcript_hint.filter(|s| !s.trim().is_empty()) {
        Some(t) => format!("Recognized speech transcript: \"{}\"\n", t.trim()),
        None => String::new(),
    };
    let hw_speech_rms_db = tel.raw_rms_db - tel.cur_input_gain_db;
    let hw_peak_db = tel.raw_peak_db - tel.cur_input_gain_db;
    format!(
        "You are an expert acoustic & real-time microphone DSP engineer tuning the app \"Shizuka\" \
(DeepFilterNet3 with internal unity-gain PreDfnNormalizer + 65Hz Butterworth HPF + VAD-gated AGC targeting -18 dBFS + Neural VAD noise gate).\n\
Analyze the 5-second microphone test recording and telemetry below, and return ONLY a JSON object with keys:\n\
`summary` (1-2 sentences), `observations` (array of 2-3 short actionable bullet strings), \
`already_optimal` (bool, true when Current Profile is already well-balanced and needs no changes), \
`input_gain_db` (ABSOLUTE slider value from -12.0 to +12.0 in 0.5 steps, NOT a relative delta), \
`atten_lim_db` (10 to 100 in integer dB; 24=Natural, 65=Balanced, 100=Max), \
`hpf_enabled` (bool, true if low-frequency rumble/plosives/desk thumps), \
`agc_enabled` (bool; default is `false` because Discord/Zoom/Teams already apply AGC downstream—set `true` ONLY when Hardware Active Speech RMS is below -38 dBFS with True Peak below -22 dBFS), \
`vad_gate_enabled` (bool), `vad_threshold_db` (-15.0 to +8.0 in 0.5 steps; lower keeps soft speech tails, higher mutes background keyboard/breathing).\n\
CRITICAL GAIN & HEADROOM RULES:\n\
1. Do NOT judge absolute volume from perceived WAV loudness (audio decoders auto-normalize), and do NOT mistake normal sentence intonation/prosody for uneven mic distance.\n\
2. Healthy uncompressed Active Speech RMS on desktop mics is -35 to -17 dBFS with peaks between -18 and -3 dBFS. If Hardware Active Speech RMS (at 0 dB slider) is already in -33..-17 dBFS and not clipping, keep `input_gain_db` conservative near 0.0 dB (-2.0 to +3.0 dB) and keep `agc_enabled: false`.\n\
3. NEVER stack large positive `input_gain_db` with `agc_enabled: true` (AGC already boosts speech up to +18 dB toward -18 dBFS). Keep `agc_enabled: false` unless the mic is genuinely very quiet (< -38 dBFS RMS).\n\
4. Ensure `Hardware Peak + input_gain_db <= -3.0 dBFS` so speech peaks never clip or hit the limiter.\n\
5. ALREADY-OPTIMAL CONVERGENCE RULE: Do NOT nitpick minor 0.5-1.5 dB or 5-10 dB tweaks! If Clipped frames == 0, Current Active Speech Raw RMS is already healthy (-34 to -15 dBFS, or `cur_agc_enabled == true`), and background noise is adequately controlled, set `already_optimal: true` and return the EXACT Current Profile values unchanged.\n\
{}\n\
--- Measured 5s Telemetry (RMS measured over active speech frames only, excluding pauses) ---\n\
- Hardware Mic at 0.0 dB Slider: Active Speech RMS = {:.1} dBFS | True Peak = {:.1} dBFS\n\
- With Current Gain ({:+.1} dB): Active Speech Raw RMS = {:.1} dBFS | Raw Peak = {:.1} dBFS | Clipped frames = {}\n\
- Denoised Active Speech RMS: {:.1} dBFS | Estimated Room Noise Floor: {:.1} dBFS | Active Speech LSNR: {:.1} dB\n\
- Detected Speech Activity Ratio: {:.0}%\n\
- Current Profile: input_gain_db={:+.1}, atten_lim_db={:.0}, hpf={}, agc={}, vad_gate={} (vad_threshold_db={:+.1})\n\
{}",
        lang_rule,
        hw_speech_rms_db,
        hw_peak_db,
        tel.cur_input_gain_db,
        tel.raw_rms_db,
        tel.raw_peak_db,
        tel.clipped_frames,
        tel.enh_rms_db,
        tel.noise_floor_db,
        tel.avg_lsnr_db,
        tel.speech_ratio_pct,
        tel.cur_input_gain_db,
        tel.cur_atten_lim_db,
        tel.cur_hpf_enabled,
        tel.cur_agc_enabled,
        tel.cur_vad_enabled,
        tel.cur_vad_threshold_db,
        stt_line
    )
}

#[derive(Deserialize)]
struct RawDiagnosisJson {
    summary: String,
    #[serde(default)]
    observations: Vec<String>,
    #[serde(default)]
    already_optimal: bool,
    input_gain_db: f32,
    atten_lim_db: f32,
    hpf_enabled: bool,
    agc_enabled: bool,
    vad_gate_enabled: bool,
    vad_threshold_db: f32,
}

fn round_step(val: f32, min: f32, max: f32, step: f32) -> f32 {
    if !val.is_finite() {
        return min.clamp(min, max);
    }
    let clamped = val.clamp(min, max);
    ((clamped / step).round() * step * 100.0).round() / 100.0
}

fn extract_json_object_slice(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let (Some(start), Some(end)) = (trimmed.find('{'), trimmed.rfind('}')) {
        if start < end {
            return &trimmed[start..=end];
        }
    }
    trimmed
}

/// Enforces physical acoustic headroom and prevents LLM gain/AGC double-boosts from
/// pushing speech into limiter distortion or ear-splitting monitor playback.
fn clamp_recommended_gain_for_headroom(
    requested_gain_db: f32,
    agc_enabled: bool,
    tel: &SoundDiagnosisTelemetry,
) -> f32 {
    let mut gain = requested_gain_db;
    let hw_speech_rms_db = tel.raw_rms_db - tel.cur_input_gain_db;
    let hw_peak_db = tel.raw_peak_db - tel.cur_input_gain_db;

    if hw_peak_db > -65.0 && hw_speech_rms_db > -70.0 {
        // 1. Keep true speech peaks at or below -3.0 dBFS so transients/plosives never clip
        let max_by_peak = -3.0 - hw_peak_db;
        // 2. Keep pre-AGC active speech RMS <= -20 dBFS when AGC is ON (since AGC boosts to -18 dBFS),
        //    or <= -18 dBFS when AGC is OFF.
        let target_rms_ceiling = if agc_enabled { -20.0 } else { -18.0 };
        let max_by_rms = target_rms_ceiling - hw_speech_rms_db;
        // 3. Cap positive manual gain conservatively when AGC is ON (avoid double-boost)
        let pos_cap = if agc_enabled {
            if hw_speech_rms_db < -40.0 {
                6.0
            } else {
                3.5
            }
        } else {
            8.0
        };
        let safe_upper = max_by_peak.min(max_by_rms).min(pos_cap);
        gain = gain.min(safe_upper);
    }

    if tel.clipped_frames > 0 {
        gain = gain.min(tel.cur_input_gain_db - 2.0);
    }

    round_step(gain, -12.0, 12.0, 0.5)
}

pub fn parse_and_clamp_diagnosis(
    raw_json_text: &str,
    telemetry: &SoundDiagnosisTelemetry,
    used_native_audio: bool,
    model_used: String,
    locale: Locale,
) -> Result<SoundDiagnosisResult> {
    let slice = extract_json_object_slice(raw_json_text);
    let parsed: RawDiagnosisJson = serde_json::from_str(slice).map_err(|e| {
        anyhow!(
            "{}: {}",
            tr_for(
                locale,
                "AI 診断結果の JSON 解析に失敗しました",
                "Failed to parse AI diagnosis JSON response"
            ),
            e
        )
    })?;

    let observations: Vec<String> = parsed
        .observations
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .take(4)
        .collect();

    let cur_gain = round_step(telemetry.cur_input_gain_db, -12.0, 12.0, 0.5);
    let cur_atten = round_step(telemetry.cur_atten_lim_db, 10.0, 100.0, 1.0);
    let cur_vad_th = round_step(telemetry.cur_vad_threshold_db, -15.0, 8.0, 0.5);
    let hw_speech_rms_db = telemetry.raw_rms_db - telemetry.cur_input_gain_db;

    // Downstream call apps (Discord/Zoom/Teams) already apply AGC; prevent LLMs from
    // recommending double-AGC when the user's mic already has healthy level (>= -37 dBFS).
    let mut rec_agc = if !telemetry.cur_agc_enabled && hw_speech_rms_db >= -37.0 {
        false
    } else {
        parsed.agc_enabled
    };
    let mut rec_gain =
        clamp_recommended_gain_for_headroom(parsed.input_gain_db, rec_agc, telemetry);
    let mut rec_atten = round_step(parsed.atten_lim_db, 10.0, 100.0, 1.0);
    let mut rec_hpf = parsed.hpf_enabled;
    let mut rec_vad_en = parsed.vad_gate_enabled;
    let mut rec_vad_th = round_step(parsed.vad_threshold_db, -15.0, 8.0, 0.5);

    if telemetry.clipped_frames == 0 {
        if parsed.already_optimal {
            rec_gain = cur_gain;
            rec_atten = cur_atten;
            rec_hpf = telemetry.cur_hpf_enabled;
            rec_agc = telemetry.cur_agc_enabled;
            rec_vad_en = telemetry.cur_vad_enabled;
            rec_vad_th = cur_vad_th;
        } else {
            // Suppress imperceptible micro-jitter so re-running diagnosis converges cleanly
            if (rec_gain - cur_gain).abs() <= 1.0 {
                rec_gain = cur_gain;
            }
            if (rec_atten - cur_atten).abs() <= 10.0 {
                rec_atten = cur_atten;
            }
            if rec_vad_en == telemetry.cur_vad_enabled && (rec_vad_th - cur_vad_th).abs() <= 1.5 {
                rec_vad_th = cur_vad_th;
            }
        }
    }

    let already_optimal = (rec_gain - cur_gain).abs() < 0.05
        && (rec_atten - cur_atten).abs() < 0.5
        && rec_hpf == telemetry.cur_hpf_enabled
        && rec_agc == telemetry.cur_agc_enabled
        && rec_vad_en == telemetry.cur_vad_enabled
        && (!rec_vad_en || (rec_vad_th - cur_vad_th).abs() < 0.05);

    Ok(SoundDiagnosisResult {
        summary: parsed.summary.trim().to_string(),
        observations,
        used_native_audio,
        model_used,
        already_optimal,
        recommended: SoundRecommendedParams {
            input_gain_db: rec_gain,
            atten_lim_db: rec_atten,
            hpf_enabled: rec_hpf,
            agc_enabled: rec_agc,
            vad_gate_enabled: rec_vad_en,
            vad_threshold_db: rec_vad_th,
        },
    })
}

/// Runs AI Sound Diagnosis on a 5-second raw + denoised 16kHz recording and measured DSP telemetry.
pub async fn diagnose_sound(
    settings: &AiSettings,
    raw_16k: &[f32],
    enh_16k: &[f32],
    telemetry: &SoundDiagnosisTelemetry,
    locale: Locale,
) -> Result<SoundDiagnosisResult> {
    let raw_wav = encode_wav_mono_16k_f32(raw_16k);
    let enh_wav = encode_wav_mono_16k_f32(enh_16k);

    match settings.provider {
        AiProvider::Gemini => {
            let key = require_key(SecretSlot::Gemini, "Google Gemini", locale)?;
            let model = normalize_gemini_model(&settings.gemini_model);
            let prompt = build_diagnosis_prompt(telemetry, None, locale);
            let payload = json!({
                "model": model,
                "store": false,
                "input": [
                    { "type": "text", "text": prompt },
                    { "type": "text", "text": "Audio 1: Raw microphone signal (before noise suppression):" },
                    {
                        "type": "audio",
                        "data": BASE64_STD.encode(&raw_wav),
                        "mime_type": "audio/wav"
                    },
                    { "type": "text", "text": "Audio 2: Processed microphone output (after current Shizuka DSP):" },
                    {
                        "type": "audio",
                        "data": BASE64_STD.encode(&enh_wav),
                        "mime_type": "audio/wav"
                    }
                ],
                "response_format": {
                    "type": "text",
                    "mime_type": "application/json",
                    "schema": diagnosis_json_schema()
                }
            });

            let resp = http_client()
                .post(GEMINI_INTERACTIONS_URL)
                .header("x-goog-api-key", key)
                .json(&payload)
                .send()
                .await
                .map_err(|e| {
                    anyhow!(
                        "{}: {}",
                        tr_for(
                            locale,
                            "Gemini API への送信に失敗しました",
                            "Failed to send audio diagnosis request to Gemini"
                        ),
                        e
                    )
                })?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(anyhow!(
                    "{} ({})",
                    tr_for(locale, "Gemini 診断エラー", "Gemini diagnosis error"),
                    extract_api_error_detail(status, &body)
                ));
            }
            let v: Value = serde_json::from_str(&body)?;
            let text = extract_gemini_interaction_text(&v).ok_or_else(|| {
                anyhow!(
                    "{}",
                    tr_for(
                        locale,
                        "Gemini から診断テキストが返されませんでした",
                        "Gemini returned an empty diagnosis response"
                    )
                )
            })?;
            parse_and_clamp_diagnosis(&text, telemetry, true, model, locale)
        }
        AiProvider::OpenAi => {
            let key = require_key(SecretSlot::OpenAi, "OpenAI", locale)?;
            let model = if settings.openai_model.trim().is_empty() {
                "gpt-audio-mini".to_string()
            } else {
                settings.openai_model.trim().to_string()
            };
            let is_audio_model = model.to_ascii_lowercase().contains("audio");

            let payload = if is_audio_model {
                let prompt = build_diagnosis_prompt(telemetry, None, locale);
                json!({
                    "model": model,
                    "modalities": ["text"],
                    "messages": [{
                        "role": "user",
                        "content": [
                            { "type": "text", "text": prompt },
                            {
                                "type": "input_audio",
                                "input_audio": {
                                    "data": BASE64_STD.encode(&raw_wav),
                                    "format": "wav"
                                }
                            },
                            {
                                "type": "input_audio",
                                "input_audio": {
                                    "data": BASE64_STD.encode(&enh_wav),
                                    "format": "wav"
                                }
                            }
                        ]
                    }]
                })
            } else {
                let transcript = transcribe_whisper_compatible(
                    "https://api.openai.com/v1",
                    "gpt-transcribe",
                    Some(&key),
                    &enh_wav,
                    None,
                    locale,
                )
                .await
                .ok();
                let prompt = build_diagnosis_prompt(telemetry, transcript.as_deref(), locale);
                json!({
                    "model": model,
                    "response_format": { "type": "json_object" },
                    "messages": [{ "role": "user", "content": prompt }]
                })
            };

            let resp = http_client()
                .post(OPENAI_CHAT_URL)
                .header("Authorization", format!("Bearer {}", key))
                .json(&payload)
                .send()
                .await
                .map_err(|e| {
                    anyhow!(
                        "{}: {}",
                        tr_for(
                            locale,
                            "OpenAI API への送信に失敗しました",
                            "Failed to send diagnosis request to OpenAI"
                        ),
                        e
                    )
                })?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(anyhow!(
                    "{} ({})",
                    tr_for(locale, "OpenAI 診断エラー", "OpenAI diagnosis error"),
                    extract_api_error_detail(status, &body)
                ));
            }
            let v: Value = serde_json::from_str(&body)?;
            let text = extract_openai_chat_text(&v).ok_or_else(|| {
                anyhow!(
                    "{}",
                    tr_for(
                        locale,
                        "OpenAI から診断テキストが返されませんでした",
                        "OpenAI returned an empty diagnosis response"
                    )
                )
            })?;
            parse_and_clamp_diagnosis(&text, telemetry, is_audio_model, model, locale)
        }
        AiProvider::Claude => {
            let key = require_key(SecretSlot::Claude, "Anthropic Claude", locale)?;
            let model = if settings.claude_model.trim().is_empty() {
                "claude-sonnet-5-5".to_string()
            } else {
                settings.claude_model.trim().to_string()
            };
            let stt_key = get_secret(SecretSlot::Stt).or_else(|| get_secret(SecretSlot::OpenAi));
            let transcript = if !settings.stt_base_url.trim().is_empty()
                && (stt_key.is_some() || is_local_endpoint(&settings.stt_base_url))
            {
                transcribe_whisper_compatible(
                    &settings.stt_base_url,
                    &settings.stt_model,
                    stt_key.as_deref(),
                    &enh_wav,
                    None,
                    locale,
                )
                .await
                .ok()
            } else {
                None
            };
            let prompt = build_diagnosis_prompt(telemetry, transcript.as_deref(), locale);
            let payload = json!({
                "model": model,
                "max_tokens": 600,
                "messages": [{ "role": "user", "content": prompt }]
            });

            let resp = http_client()
                .post(ANTHROPIC_MESSAGES_URL)
                .header("x-api-key", key)
                .header("anthropic-version", "2023-06-01")
                .json(&payload)
                .send()
                .await
                .map_err(|e| {
                    anyhow!(
                        "{}: {}",
                        tr_for(
                            locale,
                            "Claude API への送信に失敗しました",
                            "Failed to send diagnosis request to Claude"
                        ),
                        e
                    )
                })?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(anyhow!(
                    "{} ({})",
                    tr_for(locale, "Claude 診断エラー", "Claude diagnosis error"),
                    extract_api_error_detail(status, &body)
                ));
            }
            let v: Value = serde_json::from_str(&body)?;
            let text = extract_claude_text(&v).ok_or_else(|| {
                anyhow!(
                    "{}",
                    tr_for(
                        locale,
                        "Claude から診断テキストが返されませんでした",
                        "Claude returned an empty diagnosis response"
                    )
                )
            })?;
            parse_and_clamp_diagnosis(&text, telemetry, false, model, locale)
        }
        AiProvider::CustomOpenAi => {
            let base = validate_http_base_url(&settings.custom_base_url, locale)?;
            let model = settings.custom_model.trim();
            if model.is_empty() {
                return Err(anyhow!(
                    "{}",
                    tr_for(
                        locale,
                        "カスタム接続先のモデル名を入力してください",
                        "Please enter a model name for the custom endpoint"
                    )
                ));
            }
            let url = format!("{}/chat/completions", base);
            let payload = if settings.custom_supports_audio_input {
                let prompt = build_diagnosis_prompt(telemetry, None, locale);
                json!({
                    "model": model,
                    "messages": [{
                        "role": "user",
                        "content": [
                            { "type": "text", "text": prompt },
                            {
                                "type": "input_audio",
                                "input_audio": {
                                    "data": BASE64_STD.encode(&raw_wav),
                                    "format": "wav"
                                }
                            },
                            {
                                "type": "input_audio",
                                "input_audio": {
                                    "data": BASE64_STD.encode(&enh_wav),
                                    "format": "wav"
                                }
                            }
                        ]
                    }]
                })
            } else {
                let stt_key = get_secret(SecretSlot::Stt).or_else(|| get_secret(SecretSlot::Custom));
                let transcript = if !settings.stt_base_url.trim().is_empty()
                    && (stt_key.is_some() || is_local_endpoint(&settings.stt_base_url))
                {
                    transcribe_whisper_compatible(
                        &settings.stt_base_url,
                        &settings.stt_model,
                        stt_key.as_deref(),
                        &enh_wav,
                        None,
                        locale,
                    )
                    .await
                    .ok()
                } else {
                    None
                };
                let prompt = build_diagnosis_prompt(telemetry, transcript.as_deref(), locale);
                json!({
                    "model": model,
                    "messages": [{ "role": "user", "content": prompt }]
                })
            };

            let mut req = http_client().post(&url).json(&payload);
            if let Some(key) = get_secret(SecretSlot::Custom) {
                req = req.header("Authorization", format!("Bearer {}", key));
            }
            let resp = req.send().await.map_err(|e| {
                anyhow!(
                    "{}: {}",
                    tr_for(
                        locale,
                        "カスタムエンドポイントへの送信に失敗しました",
                        "Failed to send diagnosis request to custom endpoint"
                    ),
                    e
                )
            })?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(anyhow!(
                    "{} ({})",
                    tr_for(
                        locale,
                        "カスタムエンドポイント診断エラー",
                        "Custom endpoint diagnosis error"
                    ),
                    extract_api_error_detail(status, &body)
                ));
            }
            let v: Value = serde_json::from_str(&body)?;
            let text = extract_openai_chat_text(&v).ok_or_else(|| {
                anyhow!(
                    "{}",
                    tr_for(
                        locale,
                        "カスタムエンドポイントから診断テキストが返されませんでした",
                        "Custom endpoint returned an empty diagnosis response"
                    )
                )
            })?;
            parse_and_clamp_diagnosis(
                &text,
                telemetry,
                settings.custom_supports_audio_input,
                model.to_string(),
                locale,
            )
        }
    }
}

/// Extracts clean canonical spellings from `dictionary_terms` for Whisper's `prompt` hint,
/// alongside the full line-by-line glossary for the LLM system prompt.
fn parse_dictionary_glossary(raw: &str) -> (Option<String>, Option<String>) {
    let lines: Vec<&str> = raw
        .lines()
        .flat_map(|l| l.split(['、', ',']))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .take(120)
        .collect();
    if lines.is_empty() {
        return (None, None);
    }

    let mut canonical_terms = Vec::with_capacity(lines.len());
    for entry in &lines {
        let head = entry
            .split(['（', '(', '=', '＝'])
            .next()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(entry);
        canonical_terms.push(head);
    }

    let stt_hint = canonical_terms.join(", ");
    let glossary_lines = lines
        .iter()
        .map(|l| format!("- {}", l))
        .collect::<Vec<_>>()
        .join("\n");
    (Some(stt_hint), Some(glossary_lines))
}

fn build_dictation_instructions(settings: &AiSettings, glossary: Option<&str>) -> String {
    let mode_instruction = match settings.dictation_mode {
        DictationMode::Standard => {
            "MODE: Standard Clean Dictation.\n\
- Remove spoken fillers (e.g., えー, あのー, えっと, まー, um, uh, like, you know), stutters, and immediate self-corrections.\n\
- Add natural punctuation and paragraph/line breaks where appropriate while keeping the speaker's exact language, meaning, and tone."
        }
        DictationMode::Polite => {
            "MODE: Polite / Business Style.\n\
- Remove spoken fillers and disfluencies, and refine the utterance into natural, courteous business prose (in Japanese: clean です・ます調 suitable for Slack/Teams/email; in other languages: polite professional phrasing) while preserving all factual details."
        }
        DictationMode::English => {
            "MODE: English Translation & Refinement.\n\
- Understand the spoken utterance (in Japanese or any language), remove fillers/false starts, and output natural, clear, idiomatic English ready to paste into messages, docs, or GitHub issues."
        }
        DictationMode::Custom => {
            "MODE: Custom User Formatting.\n\
- Transcribe cleanly (removing spoken fillers) and apply the user's custom formatting instructions below."
        }
    };

    let custom_rule = {
        let trimmed = settings.custom_prompt.trim();
        if trimmed.is_empty() {
            String::new()
        } else {
            format!("\nUSER CUSTOM INSTRUCTIONS:\n{}\n", trimmed)
        }
    };

    let dict_rule = match glossary {
        Some(g) => format!(
            "\nCUSTOM VOCABULARY & SPELLING DICTIONARY (always prefer these exact spellings when phonetically or contextually matched):\n{}\n",
            g
        ),
        None => String::new(),
    };

    format!(
        "You are Shizuka's precision voice dictation & text formatting engine.\n\
STRICT OUTPUT RULES:\n\
1. Output ONLY the final formatted text to be pasted. Do NOT include any greetings, explanations, labels, quotes around the whole text, or markdown code fences (unless explicitly requested in USER CUSTOM INSTRUCTIONS).\n\
2. NEVER act as a conversational assistant: if the speaker dictates a question or command (e.g., \"明日の予定を教えて\" or \"What time is the meeting?\"), transcribe/format that question itself—do NOT answer it.\n\
3. If the audio/input contains no intelligible human speech (only silence, breathing, clicks, or noise), output the exact token `[EMPTY]` and nothing else.\n\n\
{}{}{}",
        mode_instruction, dict_rule, custom_rule
    )
}

pub fn clean_dictation_output(raw: &str, preserve_fences: bool) -> String {
    let mut s = raw.trim();
    if s.is_empty() {
        return String::new();
    }
    let upper = s.to_ascii_uppercase();
    if upper == "[EMPTY]"
        || upper == "(EMPTY)"
        || s == "（無音）"
        || s == "(無音)"
        || upper == "(SILENCE)"
    {
        return String::new();
    }
    if !preserve_fences && s.starts_with("```") && s.ends_with("```") {
        if let Some(first_nl) = s.find('\n') {
            let inner = &s[first_nl + 1..s.len() - 3];
            s = inner.trim();
        }
    }
    s.to_string()
}

/// Transcribes and formats a 16 kHz mono denoised utterance (`enh_16k`) using the configured AI provider.
/// Returns `(formatted_text, model_used)`. An empty string indicates silence / no intelligible speech.
pub async fn transcribe_and_format(
    settings: &AiSettings,
    enh_16k: &[f32],
    locale: Locale,
) -> Result<(String, String)> {
    let wav_bytes = encode_wav_mono_16k_f32(enh_16k);
    let (stt_hint, glossary) = parse_dictionary_glossary(&settings.dictionary_terms);
    let system_prompt = build_dictation_instructions(settings, glossary.as_deref());
    let preserve_fences = settings.custom_prompt.contains("```")
        || settings.custom_prompt.to_ascii_lowercase().contains("markdown");

    match settings.provider {
        AiProvider::Gemini => {
            let key = require_key(SecretSlot::Gemini, "Google Gemini", locale)?;
            let model = normalize_gemini_model(&settings.gemini_model);
            let payload = json!({
                "model": model,
                "store": false,
                "system_instruction": system_prompt,
                "generation_config": {
                    "temperature": 0.2
                },
                "input": [
                    {
                        "type": "text",
                        "text": "Transcribe and format the following spoken audio according to the system instructions."
                    },
                    {
                        "type": "audio",
                        "data": BASE64_STD.encode(&wav_bytes),
                        "mime_type": "audio/wav"
                    }
                ]
            });

            let resp = http_client()
                .post(GEMINI_INTERACTIONS_URL)
                .header("x-goog-api-key", key)
                .json(&payload)
                .send()
                .await
                .map_err(|e| {
                    anyhow!(
                        "{}: {}",
                        tr_for(
                            locale,
                            "Gemini API への送信に失敗しました",
                            "Failed to send dictation audio to Gemini"
                        ),
                        e
                    )
                })?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(anyhow!(
                    "{} ({})",
                    tr_for(locale, "Gemini 音声入力エラー", "Gemini dictation error"),
                    extract_api_error_detail(status, &body)
                ));
            }
            let v: Value = serde_json::from_str(&body)?;
            let raw_text = extract_gemini_interaction_text(&v).unwrap_or_default();
            Ok((clean_dictation_output(&raw_text, preserve_fences), model))
        }
        AiProvider::OpenAi => {
            let key = require_key(SecretSlot::OpenAi, "OpenAI", locale)?;
            let model = if settings.openai_model.trim().is_empty() {
                "gpt-audio-mini".to_string()
            } else {
                settings.openai_model.trim().to_string()
            };
            let is_audio_model = model.to_ascii_lowercase().contains("audio");

            let payload = if is_audio_model {
                json!({
                    "model": model,
                    "modalities": ["text"],
                    "messages": [
                        { "role": "system", "content": system_prompt },
                        {
                            "role": "user",
                            "content": [
                                {
                                    "type": "text",
                                    "text": "Transcribe and format this spoken audio."
                                },
                                {
                                    "type": "input_audio",
                                    "input_audio": {
                                        "data": BASE64_STD.encode(&wav_bytes),
                                        "format": "wav"
                                    }
                                }
                            ]
                        }
                    ]
                })
            } else {
                let stt_model = if settings.stt_model.trim().is_empty() {
                    "gpt-transcribe"
                } else {
                    settings.stt_model.trim()
                };
                let raw_stt = transcribe_whisper_compatible(
                    "https://api.openai.com/v1",
                    stt_model,
                    Some(&key),
                    &wav_bytes,
                    stt_hint.as_deref(),
                    locale,
                )
                .await?;
                if raw_stt.trim().is_empty() {
                    return Ok((String::new(), model));
                }
                json!({
                    "model": model,
                    "temperature": 0.2,
                    "messages": [
                        { "role": "system", "content": system_prompt },
                        {
                            "role": "user",
                            "content": format!("Raw speech transcript to format:\n{}", raw_stt)
                        }
                    ]
                })
            };

            let resp = http_client()
                .post(OPENAI_CHAT_URL)
                .header("Authorization", format!("Bearer {}", key))
                .json(&payload)
                .send()
                .await
                .map_err(|e| {
                    anyhow!(
                        "{}: {}",
                        tr_for(
                            locale,
                            "OpenAI API への送信に失敗しました",
                            "Failed to send dictation request to OpenAI"
                        ),
                        e
                    )
                })?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(anyhow!(
                    "{} ({})",
                    tr_for(locale, "OpenAI 音声入力エラー", "OpenAI dictation error"),
                    extract_api_error_detail(status, &body)
                ));
            }
            let v: Value = serde_json::from_str(&body)?;
            let raw_text = extract_openai_chat_text(&v).unwrap_or_default();
            Ok((clean_dictation_output(&raw_text, preserve_fences), model))
        }
        AiProvider::Claude => {
            let key = require_key(SecretSlot::Claude, "Anthropic Claude", locale)?;
            let model = if settings.claude_model.trim().is_empty() {
                "claude-sonnet-5-5".to_string()
            } else {
                settings.claude_model.trim().to_string()
            };
            let stt_key = get_secret(SecretSlot::Stt).or_else(|| get_secret(SecretSlot::OpenAi));
            if settings.stt_base_url.trim().is_empty()
                || (stt_key.is_none() && !is_local_endpoint(&settings.stt_base_url))
            {
                return Err(anyhow!(
                    "{}",
                    tr_for(
                        locale,
                        "Claude で音声入力を行うには、AI 設定の「音声認識（STT）」に API キーまたはローカル Whisper URL を設定してください",
                        "To use AI Dictation with Claude, configure an STT API key or local Whisper URL in AI Settings"
                    )
                ));
            }
            let raw_stt = transcribe_whisper_compatible(
                &settings.stt_base_url,
                &settings.stt_model,
                stt_key.as_deref(),
                &wav_bytes,
                stt_hint.as_deref(),
                locale,
            )
            .await?;
            if raw_stt.trim().is_empty() {
                return Ok((String::new(), model));
            }

            let payload = json!({
                "model": model,
                "max_tokens": 2048,
                "temperature": 0.2,
                "system": system_prompt,
                "messages": [{
                    "role": "user",
                    "content": format!("Raw speech transcript to format:\n{}", raw_stt)
                }]
            });
            let resp = http_client()
                .post(ANTHROPIC_MESSAGES_URL)
                .header("x-api-key", key)
                .header("anthropic-version", "2023-06-01")
                .json(&payload)
                .send()
                .await
                .map_err(|e| {
                    anyhow!(
                        "{}: {}",
                        tr_for(
                            locale,
                            "Claude API への送信に失敗しました",
                            "Failed to send formatting request to Claude"
                        ),
                        e
                    )
                })?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(anyhow!(
                    "{} ({})",
                    tr_for(locale, "Claude 音声入力エラー", "Claude dictation error"),
                    extract_api_error_detail(status, &body)
                ));
            }
            let v: Value = serde_json::from_str(&body)?;
            let raw_text = extract_claude_text(&v).unwrap_or_default();
            Ok((clean_dictation_output(&raw_text, preserve_fences), model))
        }
        AiProvider::CustomOpenAi => {
            let base = validate_http_base_url(&settings.custom_base_url, locale)?;
            let model = settings.custom_model.trim();
            if model.is_empty() {
                return Err(anyhow!(
                    "{}",
                    tr_for(
                        locale,
                        "カスタム接続先のモデル名を入力してください",
                        "Please enter a model name for the custom endpoint"
                    )
                ));
            }
            let url = format!("{}/chat/completions", base);
            let payload = if settings.custom_supports_audio_input {
                json!({
                    "model": model,
                    "temperature": 0.2,
                    "messages": [
                        { "role": "system", "content": system_prompt },
                        {
                            "role": "user",
                            "content": [
                                {
                                    "type": "text",
                                    "text": "Transcribe and format this spoken audio."
                                },
                                {
                                    "type": "input_audio",
                                    "input_audio": {
                                        "data": BASE64_STD.encode(&wav_bytes),
                                        "format": "wav"
                                    }
                                }
                            ]
                        }
                    ]
                })
            } else {
                let stt_key =
                    get_secret(SecretSlot::Stt).or_else(|| get_secret(SecretSlot::Custom));
                if settings.stt_base_url.trim().is_empty()
                    || (stt_key.is_none() && !is_local_endpoint(&settings.stt_base_url))
                {
                    return Err(anyhow!(
                        "{}",
                        tr_for(
                            locale,
                            "音声入力を行うには「音声認識（STT）」の URL / API キーを設定するか、「音声の直接入力に対応」を ON にしてください",
                            "Configure an STT URL / API key or enable direct audio input for the custom endpoint"
                        )
                    ));
                }
                let raw_stt = transcribe_whisper_compatible(
                    &settings.stt_base_url,
                    &settings.stt_model,
                    stt_key.as_deref(),
                    &wav_bytes,
                    stt_hint.as_deref(),
                    locale,
                )
                .await?;
                if raw_stt.trim().is_empty() {
                    return Ok((String::new(), model.to_string()));
                }
                json!({
                    "model": model,
                    "temperature": 0.2,
                    "messages": [
                        { "role": "system", "content": system_prompt },
                        {
                            "role": "user",
                            "content": format!("Raw speech transcript to format:\n{}", raw_stt)
                        }
                    ]
                })
            };

            let mut req = http_client().post(&url).json(&payload);
            if let Some(key) = get_secret(SecretSlot::Custom) {
                req = req.header("Authorization", format!("Bearer {}", key));
            }
            let resp = req.send().await.map_err(|e| {
                anyhow!(
                    "{}: {}",
                    tr_for(
                        locale,
                        "カスタムエンドポイントへの送信に失敗しました",
                        "Failed to send dictation request to custom endpoint"
                    ),
                    e
                )
            })?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(anyhow!(
                    "{} ({})",
                    tr_for(
                        locale,
                        "カスタムエンドポイント音声入力エラー",
                        "Custom endpoint dictation error"
                    ),
                    extract_api_error_detail(status, &body)
                ));
            }
            let v: Value = serde_json::from_str(&body)?;
            let raw_text = extract_openai_chat_text(&v).unwrap_or_default();
            Ok((
                clean_dictation_output(&raw_text, preserve_fences),
                model.to_string(),
            ))
        }
    }
}

fn replay_summary_json_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "empty": { "type": "boolean" },
            "headline": { "type": "string" },
            "points": {
                "type": "array",
                "items": { "type": "string" }
            },
            "translation": { "type": "string" }
        },
        "required": ["empty", "headline", "points", "translation"]
    })
}

fn build_replay_summary_prompt(
    duration_sec: f32,
    had_mic_speech: bool,
    had_remote_audio: bool,
    speaker_timeline: &str,
    glossary: Option<&str>,
    locale: Locale,
) -> String {
    let lang_rule = match locale {
        Locale::Ja => {
            "OUTPUT LANGUAGE: Write `headline` and `points` in concise, natural Japanese.\n\
TRANSLATION RULE: If ANY English or other non-Japanese speech appears in the clip, provide a natural, accurate Japanese translation of the key foreign-language statements/questions in `translation`. If all speech is already in Japanese, set `translation` to `\"\"`."
        }
        Locale::En => {
            "OUTPUT LANGUAGE: Write `headline` and `points` in concise, natural English.\n\
TRANSLATION RULE: If ANY non-English (e.g. Japanese) speech appears in the clip, provide a natural, accurate English translation of the key non-English statements/questions in `translation`. If all speech is already in English, set `translation` to `\"\"`."
        }
    };

    let source_context = match (had_mic_speech, had_remote_audio) {
        (true, true) => "Audio contains both You (Mic) and Remote participant(s) (Speaker).",
        (false, true) => "Audio contains Remote participant(s) / system playback (Speaker) only.",
        (true, false) => "Audio contains You (Mic) only (no remote speaker playback detected).",
        (false, false) => "Audio activity is minimal.",
    };

    let timeline_block = if speaker_timeline.trim().is_empty() {
        String::new()
    } else {
        format!(
            "\nHARDWARE SPEAKER ACTIVITY TIMELINE (use to distinguish Remote vs You):\n{}\n",
            speaker_timeline.trim()
        )
    };

    let dict_block = match glossary {
        Some(g) => format!(
            "\nCUSTOM VOCABULARY & SPELLING DICTIONARY:\n{}\n",
            g
        ),
        None => String::new(),
    };

    format!(
        "You are Shizuka's instant conversation replay assistant (helping a user who just asked \"What was just said in the last {:.0} seconds?\").\n\
Return ONLY a valid JSON object with exact keys:\n\
- `empty` (boolean: `true` ONLY if there is zero intelligible speech in the audio/transcript)\n\
- `headline` (string: 1 crisp summary title <= 48 chars capturing the main topic or the latest question asked)\n\
- `points` (array of 2 to 5 short, scannable bullet strings without leading `-` or `•`; cover key facts, numbers, decisions, and ALWAYS make the final item highlight the most recent question, request, or next step if one occurred)\n\
- `translation` (string: foreign-language translation per TRANSLATION RULE, or empty string `\"\"` when no translation is needed)\n\n\
{}\n\
SOURCE CONTEXT: {}\n\
{}{}",
        duration_sec.max(1.0),
        lang_rule,
        source_context,
        timeline_block,
        dict_block
    )
}

#[derive(Deserialize)]
struct RawReplaySummaryJson {
    #[serde(default)]
    empty: bool,
    #[serde(default)]
    headline: String,
    #[serde(default)]
    points: Vec<String>,
    #[serde(default)]
    translation: Option<String>,
}

fn strip_bullet_prefix(s: &str) -> &str {
    let t = s.trim();
    for p in ["- ", "* ", "• ", "・", "▪ "] {
        if let Some(rest) = t.strip_prefix(p) {
            return rest.trim();
        }
    }
    let bytes = t.as_bytes();
    if bytes.len() >= 3 && bytes[0].is_ascii_digit() && (bytes[1] == b'.' || bytes[1] == b')') && bytes[2] == b' ' {
        return t[3..].trim();
    }
    t
}

pub fn parse_replay_summary_output(raw: &str, model_used: String) -> ReplaySummaryPayload {
    let trimmed = raw.trim();
    if trimmed.is_empty() || clean_dictation_output(trimmed, false).is_empty() {
        return ReplaySummaryPayload {
            empty: true,
            headline: String::new(),
            points: Vec::new(),
            translation: None,
            model_used,
        };
    }

    let json_slice = extract_json_object_slice(trimmed);
    if let Ok(parsed) = serde_json::from_str::<RawReplaySummaryJson>(json_slice) {
        let headline = strip_bullet_prefix(&parsed.headline).to_string();
        let points: Vec<String> = parsed
            .points
            .into_iter()
            .map(|p| strip_bullet_prefix(&p).to_string())
            .filter(|p| !p.is_empty())
            .take(6)
            .collect();
        let translation = parsed
            .translation
            .map(|t| t.trim().to_string())
            .filter(|t| {
                !t.is_empty()
                    && !t.eq_ignore_ascii_case("none")
                    && !t.eq_ignore_ascii_case("null")
                    && !t.eq_ignore_ascii_case("n/a")
            });

        if parsed.empty || (headline.is_empty() && points.is_empty() && translation.is_none()) {
            return ReplaySummaryPayload {
                empty: true,
                headline: String::new(),
                points: Vec::new(),
                translation: None,
                model_used,
            };
        }

        let final_headline = if headline.is_empty() {
            points.first().cloned().unwrap_or_default()
        } else {
            headline
        };
        return ReplaySummaryPayload {
            empty: false,
            headline: final_headline,
            points,
            translation,
            model_used,
        };
    }

    // Graceful plain-text fallback for lightweight local OpenAI-compatible models
    let unfenced = clean_dictation_output(trimmed, false);
    let lines: Vec<String> = unfenced
        .lines()
        .map(|l| strip_bullet_prefix(l.trim_start_matches('#').trim()).to_string())
        .filter(|l| !l.is_empty())
        .collect();
    if lines.is_empty() {
        return ReplaySummaryPayload {
            empty: true,
            headline: String::new(),
            points: Vec::new(),
            translation: None,
            model_used,
        };
    }
    let headline = lines[0].clone();
    let points: Vec<String> = if lines.len() > 1 {
        lines[1..].iter().take(6).cloned().collect()
    } else {
        Vec::new()
    };
    ReplaySummaryPayload {
        empty: false,
        headline,
        points,
        translation: None,
        model_used,
    }
}

/// Summarizes (and translates foreign speech in) a buffered 1–3 minute replay clip.
#[allow(clippy::too_many_arguments)]
pub async fn summarize_replay_audio(
    settings: &AiSettings,
    mixed_i16: &[i16],
    duration_sec: f32,
    had_mic_speech: bool,
    had_remote_audio: bool,
    speaker_timeline: &str,
    locale: Locale,
) -> Result<ReplaySummaryPayload> {
    let wav_bytes = encode_wav_mono_16k_i16(mixed_i16);
    let (stt_hint, glossary) = parse_dictionary_glossary(&settings.dictionary_terms);
    let system_prompt = build_replay_summary_prompt(
        duration_sec,
        had_mic_speech,
        had_remote_audio,
        speaker_timeline,
        glossary.as_deref(),
        locale,
    );

    match settings.provider {
        AiProvider::Gemini => {
            let key = require_key(SecretSlot::Gemini, "Google Gemini", locale)?;
            let model = normalize_gemini_model(&settings.gemini_model);
            let payload = json!({
                "model": model,
                "store": false,
                "system_instruction": system_prompt,
                "response_mime_type": "application/json",
                "response_format": replay_summary_json_schema(),
                "generation_config": {
                    "temperature": 0.2
                },
                "input": [
                    {
                        "type": "text",
                        "text": "Summarize and translate (if applicable) this recent conversation clip according to the system instructions."
                    },
                    {
                        "type": "audio",
                        "data": BASE64_STD.encode(&wav_bytes),
                        "mime_type": "audio/wav"
                    }
                ]
            });

            let resp = http_client()
                .post(GEMINI_INTERACTIONS_URL)
                .header("x-goog-api-key", key)
                .json(&payload)
                .send()
                .await
                .map_err(|e| {
                    anyhow!(
                        "{}: {}",
                        tr_for(
                            locale,
                            "Gemini API への送信に失敗しました",
                            "Failed to send replay audio to Gemini"
                        ),
                        e
                    )
                })?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(anyhow!(
                    "{} ({})",
                    tr_for(locale, "Gemini 要約エラー", "Gemini replay summary error"),
                    extract_api_error_detail(status, &body)
                ));
            }
            let v: Value = serde_json::from_str(&body)?;
            let raw_text = extract_gemini_interaction_text(&v).unwrap_or_default();
            Ok(parse_replay_summary_output(&raw_text, model))
        }
        AiProvider::OpenAi => {
            let key = require_key(SecretSlot::OpenAi, "OpenAI", locale)?;
            let model = if settings.openai_model.trim().is_empty() {
                "gpt-audio-mini".to_string()
            } else {
                settings.openai_model.trim().to_string()
            };
            let is_audio_model = model.to_ascii_lowercase().contains("audio");

            let payload = if is_audio_model {
                json!({
                    "model": model,
                    "modalities": ["text"],
                    "messages": [
                        { "role": "system", "content": system_prompt },
                        {
                            "role": "user",
                            "content": [
                                {
                                    "type": "text",
                                    "text": "Summarize this recent conversation clip as JSON."
                                },
                                {
                                    "type": "input_audio",
                                    "input_audio": {
                                        "data": BASE64_STD.encode(&wav_bytes),
                                        "format": "wav"
                                    }
                                }
                            ]
                        }
                    ]
                })
            } else {
                let stt_model = if settings.stt_model.trim().is_empty() {
                    "gpt-transcribe"
                } else {
                    settings.stt_model.trim()
                };
                let raw_stt = transcribe_whisper_compatible(
                    "https://api.openai.com/v1",
                    stt_model,
                    Some(&key),
                    &wav_bytes,
                    stt_hint.as_deref(),
                    locale,
                )
                .await?;
                if raw_stt.trim().is_empty() {
                    return Ok(ReplaySummaryPayload {
                        empty: true,
                        headline: String::new(),
                        points: Vec::new(),
                        translation: None,
                        model_used: model,
                    });
                }
                json!({
                    "model": model,
                    "temperature": 0.2,
                    "response_format": { "type": "json_object" },
                    "messages": [
                        { "role": "system", "content": system_prompt },
                        {
                            "role": "user",
                            "content": format!("Recent conversation transcript:\n{}", raw_stt)
                        }
                    ]
                })
            };

            let resp = http_client()
                .post(OPENAI_CHAT_URL)
                .header("Authorization", format!("Bearer {}", key))
                .json(&payload)
                .send()
                .await
                .map_err(|e| {
                    anyhow!(
                        "{}: {}",
                        tr_for(
                            locale,
                            "OpenAI API への送信に失敗しました",
                            "Failed to send replay summary request to OpenAI"
                        ),
                        e
                    )
                })?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(anyhow!(
                    "{} ({})",
                    tr_for(locale, "OpenAI 要約エラー", "OpenAI replay summary error"),
                    extract_api_error_detail(status, &body)
                ));
            }
            let v: Value = serde_json::from_str(&body)?;
            let raw_text = extract_openai_chat_text(&v).unwrap_or_default();
            Ok(parse_replay_summary_output(&raw_text, model))
        }
        AiProvider::Claude => {
            let key = require_key(SecretSlot::Claude, "Anthropic Claude", locale)?;
            let model = if settings.claude_model.trim().is_empty() {
                "claude-sonnet-5-5".to_string()
            } else {
                settings.claude_model.trim().to_string()
            };
            let stt_key = get_secret(SecretSlot::Stt).or_else(|| get_secret(SecretSlot::OpenAi));
            if settings.stt_base_url.trim().is_empty()
                || (stt_key.is_none() && !is_local_endpoint(&settings.stt_base_url))
            {
                return Err(anyhow!(
                    "{}",
                    tr_for(
                        locale,
                        "Claude で聞き逃し要約を行うには、AI 設定の「音声認識（STT）」に API キーまたはローカル Whisper URL を設定してください",
                        "To use Replay Summary with Claude, configure an STT API key or local Whisper URL in AI Settings"
                    )
                ));
            }
            let raw_stt = transcribe_whisper_compatible(
                &settings.stt_base_url,
                &settings.stt_model,
                stt_key.as_deref(),
                &wav_bytes,
                stt_hint.as_deref(),
                locale,
            )
            .await?;
            if raw_stt.trim().is_empty() {
                return Ok(ReplaySummaryPayload {
                    empty: true,
                    headline: String::new(),
                    points: Vec::new(),
                    translation: None,
                    model_used: model,
                });
            }

            let payload = json!({
                "model": model,
                "max_tokens": 1536,
                "temperature": 0.2,
                "system": system_prompt,
                "messages": [{
                    "role": "user",
                    "content": format!("Recent conversation transcript:\n{}", raw_stt)
                }]
            });
            let resp = http_client()
                .post(ANTHROPIC_MESSAGES_URL)
                .header("x-api-key", key)
                .header("anthropic-version", "2023-06-01")
                .json(&payload)
                .send()
                .await
                .map_err(|e| {
                    anyhow!(
                        "{}: {}",
                        tr_for(
                            locale,
                            "Claude API への送信に失敗しました",
                            "Failed to send replay summary request to Claude"
                        ),
                        e
                    )
                })?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(anyhow!(
                    "{} ({})",
                    tr_for(locale, "Claude 要約エラー", "Claude replay summary error"),
                    extract_api_error_detail(status, &body)
                ));
            }
            let v: Value = serde_json::from_str(&body)?;
            let raw_text = extract_claude_text(&v).unwrap_or_default();
            Ok(parse_replay_summary_output(&raw_text, model))
        }
        AiProvider::CustomOpenAi => {
            let base = validate_http_base_url(&settings.custom_base_url, locale)?;
            let model = settings.custom_model.trim();
            if model.is_empty() {
                return Err(anyhow!(
                    "{}",
                    tr_for(
                        locale,
                        "カスタム接続先のモデル名を入力してください",
                        "Please enter a model name for the custom endpoint"
                    )
                ));
            }
            let url = format!("{}/chat/completions", base);
            let payload = if settings.custom_supports_audio_input {
                json!({
                    "model": model,
                    "temperature": 0.2,
                    "messages": [
                        { "role": "system", "content": system_prompt },
                        {
                            "role": "user",
                            "content": [
                                {
                                    "type": "text",
                                    "text": "Summarize this recent conversation clip as JSON."
                                },
                                {
                                    "type": "input_audio",
                                    "input_audio": {
                                        "data": BASE64_STD.encode(&wav_bytes),
                                        "format": "wav"
                                    }
                                }
                            ]
                        }
                    ]
                })
            } else {
                let stt_key =
                    get_secret(SecretSlot::Stt).or_else(|| get_secret(SecretSlot::Custom));
                if settings.stt_base_url.trim().is_empty()
                    || (stt_key.is_none() && !is_local_endpoint(&settings.stt_base_url))
                {
                    return Err(anyhow!(
                        "{}",
                        tr_for(
                            locale,
                            "聞き逃し要約を行うには「音声認識（STT）」の URL / API キーを設定するか、「音声の直接入力に対応」を ON にしてください",
                            "Configure an STT URL / API key or enable direct audio input for the custom endpoint"
                        )
                    ));
                }
                let raw_stt = transcribe_whisper_compatible(
                    &settings.stt_base_url,
                    &settings.stt_model,
                    stt_key.as_deref(),
                    &wav_bytes,
                    stt_hint.as_deref(),
                    locale,
                )
                .await?;
                if raw_stt.trim().is_empty() {
                    return Ok(ReplaySummaryPayload {
                        empty: true,
                        headline: String::new(),
                        points: Vec::new(),
                        translation: None,
                        model_used: model.to_string(),
                    });
                }
                json!({
                    "model": model,
                    "temperature": 0.2,
                    "messages": [
                        { "role": "system", "content": system_prompt },
                        {
                            "role": "user",
                            "content": format!("Recent conversation transcript:\n{}", raw_stt)
                        }
                    ]
                })
            };

            let mut req = http_client().post(&url).json(&payload);
            if let Some(key) = get_secret(SecretSlot::Custom) {
                req = req.header("Authorization", format!("Bearer {}", key));
            }
            let resp = req.send().await.map_err(|e| {
                anyhow!(
                    "{}: {}",
                    tr_for(
                        locale,
                        "カスタムエンドポイントへの送信に失敗しました",
                        "Failed to send replay summary request to custom endpoint"
                    ),
                    e
                )
            })?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(anyhow!(
                    "{} ({})",
                    tr_for(
                        locale,
                        "カスタムエンドポイント要約エラー",
                        "Custom endpoint replay summary error"
                    ),
                    extract_api_error_detail(status, &body)
                ));
            }
            let v: Value = serde_json::from_str(&body)?;
            let raw_text = extract_openai_chat_text(&v).unwrap_or_default();
            Ok(parse_replay_summary_output(&raw_text, model.to_string()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_gemini_model_replaces_deprecated() {
        assert_eq!(normalize_gemini_model(""), "gemini-4-hydrogen");
        assert_eq!(normalize_gemini_model("gemini-2.5-flash"), "gemini-4-hydrogen");
        assert_eq!(normalize_gemini_model("gemini-2.0-flash"), "gemini-4-hydrogen");
        assert_eq!(normalize_gemini_model("gemini-1.5-pro"), "gemini-4-hydrogen");
        assert_eq!(
            normalize_gemini_model("gemini-3.5-flash-lite"),
            "gemini-3.5-flash-lite"
        );
        assert_eq!(normalize_gemini_model("gemini-4-argon"), "gemini-4-argon");
    }

    #[test]
    fn test_extract_gemini_interaction_text_steps_schema() {
        let sample = json!({
            "id": "int_abc",
            "steps": [
                {
                    "type": "thought",
                    "signature": "sig1",
                    "summary": "thinking..."
                },
                {
                    "type": "model_output",
                    "content": [
                        { "type": "text", "text": "{\"summary\":\"クリアです\"}" }
                    ]
                }
            ]
        });
        assert_eq!(
            extract_gemini_interaction_text(&sample).as_deref(),
            Some("{\"summary\":\"クリアです\"}")
        );
    }

    #[test]
    fn test_parse_and_clamp_diagnosis_fenced_and_out_of_bounds() {
        let tel_hot = SoundDiagnosisTelemetry {
            duration_sec: 5.0,
            raw_rms_db: -10.0,
            raw_peak_db: -0.2,
            enh_rms_db: -12.0,
            noise_floor_db: -55.0,
            avg_lsnr_db: 22.0,
            speech_ratio_pct: 50.0,
            clipped_frames: 4,
            cur_input_gain_db: 0.0,
            cur_atten_lim_db: 65.0,
            cur_hpf_enabled: true,
            cur_agc_enabled: false,
            cur_vad_enabled: true,
            cur_vad_threshold_db: -5.0,
        };
        let raw = "```json\n{\n  \"summary\": \" 入力が大きすぎます \",\n  \"observations\": [\"語頭クリップあり\", \"\"],\n  \"input_gain_db\": -19.3,\n  \"atten_lim_db\": 140.4,\n  \"hpf_enabled\": true,\n  \"agc_enabled\": false,\n  \"vad_gate_enabled\": true,\n  \"vad_threshold_db\": 12.2\n}\n```";
        let res = parse_and_clamp_diagnosis(
            raw,
            &tel_hot,
            true,
            "gemini-4-hydrogen".into(),
            Locale::Ja,
        )
        .unwrap();
        assert_eq!(res.summary, "入力が大きすぎます");
        assert_eq!(res.observations, vec!["語頭クリップあり".to_string()]);
        assert_eq!(res.recommended.input_gain_db, -12.0);
        assert_eq!(res.recommended.atten_lim_db, 100.0);
        assert_eq!(res.recommended.vad_threshold_db, 8.0);
        assert!(res.recommended.hpf_enabled);
        assert!(!res.recommended.agc_enabled);

        // Guardrail test: even if LLM hallucinates +12.0 dB + AGC ON for a normal -22 dBFS / -6 dBFS mic,
        // headroom clamping prevents ear-splitting double-boosts.
        let tel_normal = SoundDiagnosisTelemetry {
            raw_rms_db: -22.0,
            raw_peak_db: -6.0,
            enh_rms_db: -22.5,
            clipped_frames: 0,
            ..tel_hot
        };
        let overboost_json = "{\n  \"summary\": \"テスト\",\n  \"observations\": [],\n  \"input_gain_db\": 12.0,\n  \"atten_lim_db\": 65,\n  \"hpf_enabled\": true,\n  \"agc_enabled\": true,\n  \"vad_gate_enabled\": true,\n  \"vad_threshold_db\": -5.0\n}";
        let guarded = parse_and_clamp_diagnosis(
            overboost_json,
            &tel_normal,
            true,
            "gemini-4-hydrogen".into(),
            Locale::Ja,
        )
        .unwrap();
        assert!(!guarded.recommended.agc_enabled);
        assert!(guarded.recommended.input_gain_db <= 3.0);

        // Micro-jitter convergence test: <= 1.0 dB gain & <= 10 dB atten tweaks converge to already_optimal = true
        let jitter_json = "{\n  \"summary\": \"良好なバランスです\",\n  \"observations\": [],\n  \"already_optimal\": false,\n  \"input_gain_db\": 0.5,\n  \"atten_lim_db\": 60,\n  \"hpf_enabled\": true,\n  \"agc_enabled\": false,\n  \"vad_gate_enabled\": true,\n  \"vad_threshold_db\": -4.0\n}";
        let converged = parse_and_clamp_diagnosis(
            jitter_json,
            &tel_normal,
            true,
            "gemini-4-hydrogen".into(),
            Locale::Ja,
        )
        .unwrap();
        assert!(converged.already_optimal);
        assert_eq!(converged.recommended.input_gain_db, 0.0);
        assert_eq!(converged.recommended.atten_lim_db, 65.0);
        assert_eq!(converged.recommended.vad_threshold_db, -5.0);
    }

    #[test]
    fn test_whisper_multipart_body_format() {
        let wav = vec![1_u8, 2, 3, 4];
        let body = build_whisper_multipart_body_with_prompt(
            "BOUND123",
            "whisper-1",
            &wav,
            Some("Shizuka, DeepFilterNet3"),
        );
        let as_lossy = String::from_utf8_lossy(&body);
        assert!(as_lossy.contains("--BOUND123\r\n"));
        assert!(as_lossy.contains("name=\"model\"\r\n\r\nwhisper-1\r\n"));
        assert!(as_lossy.contains("name=\"prompt\"\r\n\r\nShizuka, DeepFilterNet3\r\n"));
        assert!(as_lossy.contains("filename=\"audio.wav\"\r\nContent-Type: audio/wav\r\n\r\n"));
        assert!(as_lossy.ends_with("--BOUND123--\r\n"));
    }

    #[test]
    fn test_dictionary_glossary_and_dictation_cleaning() {
        let (hint, glossary) =
            parse_dictionary_glossary("Shizuka（読み: しずか）\nDeepFilterNet3, VB-CABLE = 仮想ケーブル");
        assert_eq!(
            hint.as_deref(),
            Some("Shizuka, DeepFilterNet3, VB-CABLE")
        );
        assert!(glossary.unwrap().contains("- Shizuka（読み: しずか）"));

        assert_eq!(clean_dictation_output("[EMPTY]", false), "");
        assert_eq!(clean_dictation_output("（無音）", false), "");
        assert_eq!(
            clean_dictation_output("```text\n明日の会議は14時からです。\n```", false),
            "明日の会議は14時からです。"
        );
    }

    #[test]
    fn test_parse_replay_summary_json_and_plaintext_fallback() {
        let json_raw = "```json\n{\n  \"empty\": false,\n  \"headline\": \"- 金曜15時へのリリース変更確認\",\n  \"points\": [\"• 相手: QA完了に伴い金曜15時デプロイを提案\", \"- 質問: このスケジュールで問題ないか確認中\"],\n  \"translation\": \"Can we move the production deploy to Friday at 3 PM?\"\n}\n```";
        let parsed = parse_replay_summary_output(json_raw, "gemini-4-hydrogen".into());
        assert!(!parsed.empty);
        assert_eq!(parsed.headline, "金曜15時へのリリース変更確認");
        assert_eq!(parsed.points.len(), 2);
        assert_eq!(
            parsed.points[0],
            "相手: QA完了に伴い金曜15時デプロイを提案"
        );
        assert_eq!(
            parsed.translation.as_deref(),
            Some("Can we move the production deploy to Friday at 3 PM?")
        );

        let plain_raw = "## API設計の合意事項\n- レート制限は 60 req/min に設定\n- 次回水曜までにモックを共有";
        let fallback = parse_replay_summary_output(plain_raw, "qwen3.5:9b".into());
        assert!(!fallback.empty);
        assert_eq!(fallback.headline, "API設計の合意事項");
        assert_eq!(fallback.points.len(), 2);
        assert!(fallback.translation.is_none());

        let empty_raw = "{\"empty\":true,\"headline\":\"\",\"points\":[],\"translation\":\"none\"}";
        let empty = parse_replay_summary_output(empty_raw, "gpt-audio-mini".into());
        assert!(empty.empty);
    }
}
