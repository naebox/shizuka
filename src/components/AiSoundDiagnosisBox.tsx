import { useId, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Check,
  CheckCircle2,
  Sparkles,
  TriangleAlert,
  WandSparkles,
  X,
} from "lucide-react";
import type { UiMessages } from "../i18n";
import type { SoundDiagnosisResult, SoundRecommendedParams } from "../types";
import { AiSoundDiagLiveProgress } from "./LiveTelemetryWidgets";

const CANCELLED_TOKEN = "__SHIZUKA_DIAG_CANCELLED__";

function formatSignedDb(val: number): string {
  return val > 0 ? `+${val.toFixed(1)}` : val.toFixed(1);
}

function buildDiffTags(
  base: SoundRecommendedParams,
  rec: SoundRecommendedParams,
  t: UiMessages
): string[] {
  const tags: string[] = [];
  if (Math.abs(rec.input_gain_db - base.input_gain_db) >= 0.25) {
    tags.push(
      t.micTest.aiDiag.gainDiffTag(
        formatSignedDb(base.input_gain_db),
        formatSignedDb(rec.input_gain_db)
      )
    );
  }
  if (Math.abs(rec.atten_lim_db - base.atten_lim_db) >= 0.5) {
    tags.push(
      t.micTest.aiDiag.attenDiffTag(
        Math.round(base.atten_lim_db).toString(),
        Math.round(rec.atten_lim_db).toString()
      )
    );
  }
  if (rec.hpf_enabled !== base.hpf_enabled) {
    tags.push(t.micTest.aiDiag.hpfDiffTag(base.hpf_enabled, rec.hpf_enabled));
  }
  if (rec.agc_enabled !== base.agc_enabled) {
    tags.push(t.micTest.aiDiag.agcDiffTag(base.agc_enabled, rec.agc_enabled));
  }
  if (
    rec.vad_gate_enabled !== base.vad_gate_enabled ||
    (rec.vad_gate_enabled &&
      Math.abs(rec.vad_threshold_db - base.vad_threshold_db) >= 0.25)
  ) {
    tags.push(
      t.micTest.aiDiag.vadDiffTag(
        base.vad_gate_enabled,
        formatSignedDb(base.vad_threshold_db),
        rec.vad_gate_enabled,
        formatSignedDb(rec.vad_threshold_db)
      )
    );
  }
  return tags;
}

export function AiSoundDiagnosisBox({
  streamRunning,
  currentParams,
  t,
  onApplyRecommended,
}: {
  streamRunning: boolean;
  currentParams: SoundRecommendedParams;
  t: UiMessages;
  onApplyRecommended: (rec: SoundRecommendedParams) => Promise<void>;
}) {
  const uid = useId();
  const progressId = `${uid}-ai-diag-progress`;

  const [phase, setPhase] = useState<"idle" | "recording" | "analyzing">(
    "idle"
  );
  const [result, setResult] = useState<SoundDiagnosisResult | null>(null);
  const [baseline, setBaseline] = useState<SoundRecommendedParams | null>(null);
  const [applied, setApplied] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleStartDiagnosis = async () => {
    setError(null);
    setApplied(false);
    const snapshot = { ...currentParams };
    setPhase("recording");

    const analyzeSwitchTimer = window.setTimeout(() => {
      setPhase((cur) => (cur === "recording" ? "analyzing" : cur));
    }, 5150);

    try {
      const diag = await invoke<SoundDiagnosisResult>(
        "run_ai_sound_diagnosis"
      );
      setBaseline(snapshot);
      setResult(diag);
    } catch (err) {
      const msg = String(err);
      if (!msg.includes(CANCELLED_TOKEN)) {
        setError(msg);
      }
    } finally {
      window.clearTimeout(analyzeSwitchTimer);
      setPhase("idle");
    }
  };

  const handleCancel = async () => {
    try {
      await invoke("cancel_ai_sound_diagnosis");
    } catch {
      // Ignore cancel error
    } finally {
      setPhase("idle");
    }
  };

  const handleApply = async () => {
    if (!result) return;
    setError(null);
    try {
      await onApplyRecommended(result.recommended);
      setApplied(true);
    } catch (err) {
      setError(String(err));
    }
  };

  const diffTags =
    result && baseline
      ? buildDiffTags(baseline, result.recommended, t)
      : [];
  const isOptimal =
    Boolean(result) &&
    (result!.already_optimal || (!applied && diffTags.length === 0));

  return (
    <div className="ai-diag-section">
      <div className="ai-diag-header">
        <div className="ai-diag-title-wrap">
          <Sparkles size={13} aria-hidden="true" />
          <span className="ai-diag-title">{t.micTest.aiDiag.heading}</span>
        </div>
        {phase === "idle" ? (
          <button
            type="button"
            className="shortcut-record-btn"
            disabled={!streamRunning}
            onClick={() => void handleStartDiagnosis()}
          >
            <WandSparkles size={12} aria-hidden="true" />
            <span>{t.micTest.aiDiag.startBtn}</span>
          </button>
        ) : (
          <button
            type="button"
            className="shortcut-record-btn"
            onClick={() => void handleCancel()}
          >
            <X size={12} aria-hidden="true" />
            <span>{t.micTest.aiDiag.cancelBtn}</span>
          </button>
        )}
      </div>

      {phase === "idle" && !result && !error && (
        <p className="field-hint">{t.micTest.aiDiag.hint}</p>
      )}

      {phase === "recording" && (
        <AiSoundDiagLiveProgress progressId={progressId} t={t} />
      )}

      {phase === "analyzing" && (
        <div className="ai-diag-progress-box">
          <span className="voice-enroll-prompt">
            {t.micTest.aiDiag.analyzingPrompt}
          </span>
          <progress
            className="update-progress"
            aria-label={t.micTest.aiDiag.analyzingPrompt}
          />
        </div>
      )}

      {error && (
        <div className="error-banner" role="alert">
          <TriangleAlert
            size={13}
            aria-hidden="true"
            style={{
              verticalAlign: "text-bottom",
              marginInlineEnd: "0.3rem",
            }}
          />
          {error}
        </div>
      )}

      {phase === "idle" && result && (
        <div className="ai-diag-result-card" role="status">
          <div className="ai-diag-result-meta">
            <span className="ai-diag-mode-pill">
              {result.used_native_audio
                ? t.micTest.aiDiag.nativeAudioBadge
                : t.micTest.aiDiag.telemetryBadge}
            </span>
            <span className="ai-diag-model-name">{result.model_used}</span>
          </div>

          <p className="ai-diag-summary">{result.summary}</p>

          {result.observations.length > 0 && (
            <ul className="ai-diag-obs-list">
              {result.observations.map((obs, i) => (
                <li key={i}>{obs}</li>
              ))}
            </ul>
          )}

          {isOptimal ? (
            <div className="ai-diag-optimal-row">
              <CheckCircle2
                size={14}
                className="voice-enroll-check"
                aria-hidden="true"
              />
              <span>{t.micTest.aiDiag.optimalStatus}</span>
            </div>
          ) : (
            <div className="ai-diag-rec-box">
              <span className="ai-diag-rec-label">
                {t.micTest.aiDiag.recommendedLabel}
              </span>
              <div className="ai-diag-tags">
                {diffTags.map((tag) => (
                  <span key={tag} className="ai-param-tag">
                    {tag}
                  </span>
                ))}
              </div>

              <button
                type="button"
                className={`btn ${applied ? "" : "primary"}`}
                onClick={() => void handleApply()}
              >
                {applied ? (
                  <Check size={13} aria-hidden="true" />
                ) : (
                  <WandSparkles size={13} aria-hidden="true" />
                )}
                <span>
                  {applied
                    ? t.micTest.aiDiag.appliedBtn
                    : t.micTest.aiDiag.applyBtn}
                </span>
              </button>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
