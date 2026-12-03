import { useEffect, useId, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Check, CheckCircle2, TriangleAlert, X } from "lucide-react";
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
  const analyzingProgressId = `${uid}-ai-diag-analyzing`;

  const [phase, setPhase] = useState<"idle" | "recording" | "analyzing">(
    "idle"
  );
  const [result, setResult] = useState<SoundDiagnosisResult | null>(null);
  const [baseline, setBaseline] = useState<SoundRecommendedParams | null>(null);
  const [applied, setApplied] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const runSeqRef = useRef<number>(0);
  const analyzeTimerRef = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (analyzeTimerRef.current !== null) {
        window.clearTimeout(analyzeTimerRef.current);
      }
    };
  }, []);

  const handleStartDiagnosis = async () => {
    const seq = ++runSeqRef.current;
    if (analyzeTimerRef.current !== null) {
      window.clearTimeout(analyzeTimerRef.current);
      analyzeTimerRef.current = null;
    }
    setError(null);
    setApplied(false);
    const snapshot = { ...currentParams };
    setPhase("recording");

    analyzeTimerRef.current = window.setTimeout(() => {
      analyzeTimerRef.current = null;
      if (runSeqRef.current !== seq) return;
      setPhase((cur) => (cur === "recording" ? "analyzing" : cur));
    }, 5150);

    try {
      const diag = await invoke<SoundDiagnosisResult>(
        "run_ai_sound_diagnosis"
      );
      if (runSeqRef.current !== seq) return;
      setBaseline(snapshot);
      setResult(diag);
    } catch (err) {
      if (runSeqRef.current !== seq) return;
      const msg = String(err);
      if (!msg.includes(CANCELLED_TOKEN)) {
        setError(msg);
      }
    } finally {
      if (analyzeTimerRef.current !== null) {
        window.clearTimeout(analyzeTimerRef.current);
        analyzeTimerRef.current = null;
      }
      if (runSeqRef.current === seq) {
        setPhase("idle");
      }
    }
  };

  const handleCancel = async () => {
    runSeqRef.current += 1;
    if (analyzeTimerRef.current !== null) {
      window.clearTimeout(analyzeTimerRef.current);
      analyzeTimerRef.current = null;
    }
    setPhase("idle");
    try {
      await invoke("cancel_ai_sound_diagnosis");
    } catch {
      // Ignore cancel error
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
    <div className="sheet-cell ai-diag-section">
      <div className="ai-diag-header">
        <span className="ai-diag-title">{t.micTest.aiDiag.heading}</span>
        {phase === "idle" ? (
          <button
            type="button"
            className="sheet-btn"
            disabled={!streamRunning}
            onClick={() => void handleStartDiagnosis()}
          >
            <span>{t.micTest.aiDiag.startBtn}</span>
          </button>
        ) : (
          <button
            type="button"
            className="sheet-btn"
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
        <div className="ai-diag-progress-box" role="status">
          <div className="slider-top">
            <label htmlFor={analyzingProgressId} className="voice-enroll-prompt">
              {t.micTest.aiDiag.analyzingPrompt}
            </label>
          </div>
          <progress
            id={analyzingProgressId}
            className="update-progress"
            aria-label={t.micTest.aiDiag.analyzingPrompt}
          />
          <span className="field-hint ai-diag-subhint">
            {t.micTest.aiDiag.recordingHint}
          </span>
        </div>
      )}

      {error && (
        <div className="sheet-inline-error" role="alert">
          <TriangleAlert size={13} aria-hidden="true" />
          <span>{error}</span>
        </div>
      )}

      {phase === "idle" && result && (
        <div className="ai-diag-result-flat" role="status">
          <div className="sheet-plain-meta">
            {result.used_native_audio
              ? t.micTest.aiDiag.nativeAudioBadge
              : t.micTest.aiDiag.telemetryBadge}{" "}
            · {result.model_used}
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
              <ul className="sheet-diag-diff-list">
                {diffTags.map((tag) => (
                  <li key={tag}>{tag}</li>
                ))}
              </ul>

              <button
                type="button"
                className={`sheet-btn ${applied ? "" : "primary"}`}
                onClick={() => void handleApply()}
              >
                {applied && <Check size={13} aria-hidden="true" />}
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
