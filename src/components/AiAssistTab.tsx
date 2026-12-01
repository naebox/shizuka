import { useCallback, useEffect, useId, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  Check,
  CheckCircle2,
  ClipboardList,
  Copy,
  History,
  Keyboard,
  Languages,
  Mic,
  MicOff,
  SlidersHorizontal,
  Sparkles,
  Square,
  Trash2,
  X,
} from "lucide-react";
import type { UiMessages } from "../i18n";
import { refreshTelemetryNow, useLiveTelemetry } from "../telemetryStore";
import type {
  AiSettings,
  AppConfig,
  DictationMode,
  DictationStateSnapshot,
  ReplayStateSnapshot,
} from "../types";
import { formatReplaySummaryPlainText } from "./FloatingSummaryWindow";

interface AiAssistTabProps {
  ai: AiSettings;
  streamRunning: boolean;
  dictRecording: boolean;
  dictProcessing: boolean;
  dictMutedVirtual: boolean;
  replayProcessing: boolean;
  shortcutLabel: string | null;
  replayShortcutLabel: string | null;
  t: UiMessages;
  onConfigUpdated: (cfg: AppConfig) => void;
  onOpenAiSettings: () => void;
  onOpenShortcutsSettings: () => void;
}

function formatIpcError(err: unknown): string {
  return typeof err === "string"
    ? err
    : err instanceof Error
    ? err.message
    : String(err);
}

function formatElapsedTime(elapsedDs: number): string {
  const totalTenths = Math.max(0, Math.floor(elapsedDs));
  const totalSec = Math.floor(totalTenths / 10);
  const tenths = totalTenths % 10;
  const mins = Math.floor(totalSec / 60);
  const secs = totalSec % 60;
  return `${mins}:${String(secs).padStart(2, "0")}.${tenths}`;
}

function formatTimestampClock(epochMs: number): string {
  if (!epochMs) return "";
  try {
    const d = new Date(epochMs);
    return d.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  } catch {
    return "";
  }
}

function DictationElapsedTimer() {
  const live = useLiveTelemetry();
  const ds = live?.ai_dict_elapsed_ds ?? 0;
  return (
    <span className="dict-elapsed-timer" aria-hidden="true">
      {formatElapsedTime(ds)}
    </span>
  );
}

function formatBufferMmSs(totalSec: number): string {
  const s = Math.max(0, Math.floor(totalSec));
  const mins = Math.floor(s / 60);
  const secs = s % 60;
  return `${mins}:${String(secs).padStart(2, "0")}`;
}

function ReplayBufferedBadge({ t }: { t: UiMessages }) {
  const live = useLiveTelemetry();
  const sec = live?.ai_replay_buffered_sec ?? 0;
  return (
    <span className="replay-live-pill" aria-hidden="true">
      <span className="replay-live-dot" />
      <span>{t.aiAssist.replayBufferedBadge(formatBufferMmSs(sec))}</span>
    </span>
  );
}

export function AiAssistTab({
  ai,
  streamRunning,
  dictRecording,
  dictProcessing,
  dictMutedVirtual,
  replayProcessing,
  shortcutLabel,
  replayShortcutLabel,
  t,
  onConfigUpdated,
  onOpenAiSettings,
  onOpenShortcutsSettings,
}: AiAssistTabProps) {
  const uid = useId();
  const modeStdId = `${uid}-mode-std`;
  const modePoliteId = `${uid}-mode-polite`;
  const modeEngId = `${uid}-mode-eng`;
  const modeCustomId = `${uid}-mode-custom`;
  const procProgressId = `${uid}-dict-proc`;
  const replayProcProgressId = `${uid}-replay-proc`;

  const rootRef = useRef<HTMLDivElement | null>(null);
  const copiedMsgRef = useRef<string>(t.aiAssist.copiedFeedback);
  copiedMsgRef.current = t.aiAssist.copiedFeedback;

  const [snap, setSnap] = useState<DictationStateSnapshot>({
    entries: [],
    last_notice: null,
    last_error: null,
  });
  const [replaySnap, setReplaySnap] = useState<ReplayStateSnapshot>({
    entries: [],
    last_notice: null,
    last_error: null,
  });
  const [localError, setLocalError] = useState<string | null>(null);
  const [localReplayError, setLocalReplayError] = useState<string | null>(null);

  const loadSnapshot = useCallback(async () => {
    try {
      const next = await invoke<DictationStateSnapshot>(
        "get_ai_dictation_state"
      );
      setSnap(next);
    } catch {
      // Ignore transient IPC error
    }
  }, []);

  const loadReplaySnapshot = useCallback(async () => {
    try {
      const next = await invoke<ReplayStateSnapshot>("get_ai_replay_state");
      setReplaySnap(next);
    } catch {
      // Ignore transient IPC error
    }
  }, []);

  useEffect(() => {
    void loadSnapshot();
    void loadReplaySnapshot();
    const unlistenDict = listen("shizuka-dictation-updated", () => {
      void loadSnapshot();
      refreshTelemetryNow();
    });
    const unlistenReplay = listen("shizuka-replay-updated", () => {
      void loadReplaySnapshot();
      refreshTelemetryNow();
    });
    return () => {
      void unlistenDict.then((unlisten) => unlisten());
      void unlistenReplay.then((unlisten) => unlisten());
    };
  }, [loadSnapshot, loadReplaySnapshot]);

  // Accessible Invoker Commands (`command="--copy"`) + WKWebView fallback for history & summary copy buttons
  useEffect(() => {
    const timers = new WeakMap<HTMLElement, number>();
    let lastMessage = "";

    const report = (btn: HTMLButtonElement, ok: boolean) => {
      const tip = btn.nextElementSibling;
      window.clearTimeout(timers.get(btn));
      btn.removeAttribute("data-copied");
      btn.removeAttribute("data-failed");
      let msg = ok ? copiedMsgRef.current : "Error";
      if (msg === lastMessage) {
        msg += "\u00A0";
      }
      lastMessage = msg;
      if (tip instanceof HTMLElement) {
        tip.textContent = "";
      }
      void btn.offsetWidth;
      btn.setAttribute(ok ? "data-copied" : "data-failed", "");
      if (tip instanceof HTMLElement) {
        requestAnimationFrame(() => {
          tip.textContent = msg;
        });
      }
      timers.set(
        btn,
        window.setTimeout(() => {
          btn.removeAttribute("data-copied");
          btn.removeAttribute("data-failed");
          if (tip instanceof HTMLElement) {
            tip.textContent = "";
          }
          timers.delete(btn);
        }, 2000)
      );
    };

    const handleCopyInvoke = async (
      btn: HTMLButtonElement,
      target: HTMLElement
    ) => {
      const text =
        target instanceof HTMLTextAreaElement ||
        target instanceof HTMLInputElement
          ? target.value.trim()
          : target.innerText.trim();
      if (!text) return;
      try {
        if (navigator.clipboard?.writeText) {
          await navigator.clipboard.writeText(text);
        } else {
          await invoke("copy_text_native", { text });
        }
        report(btn, true);
      } catch {
        try {
          await invoke("copy_text_native", { text });
          report(btn, true);
        } catch {
          report(btn, false);
        }
      }
    };

    const supportsCommandEvent =
      typeof window !== "undefined" && "CommandEvent" in window;

    if (supportsCommandEvent) {
      const onCommand = (e: Event) => {
        const cmdEvent = e as Event & {
          command?: string;
          source?: Element | null;
        };
        if (cmdEvent.command !== "--copy") return;
        const root = rootRef.current;
        if (!root || !(cmdEvent.source instanceof HTMLButtonElement)) return;
        if (!root.contains(cmdEvent.source)) return;
        if (!(e.target instanceof HTMLElement)) return;
        void handleCopyInvoke(cmdEvent.source, e.target);
      };
      document.addEventListener("command", onCommand, true);
      return () => {
        document.removeEventListener("command", onCommand, true);
      };
    }

    const onClickFallback = (e: MouseEvent) => {
      if (e.defaultPrevented) return;
      const root = rootRef.current;
      if (!root || !(e.target instanceof Element)) return;
      const btn = e.target.closest<HTMLButtonElement>(
        'button[command="--copy"][commandfor]'
      );
      if (!btn || !root.contains(btn)) return;
      const targetId = btn.getAttribute("commandfor");
      const target = targetId ? document.getElementById(targetId) : null;
      if (target) {
        void handleCopyInvoke(btn, target);
      }
    };
    document.addEventListener("click", onClickFallback);
    return () => {
      document.removeEventListener("click", onClickFallback);
    };
  }, []);

  const handleToggleDictation = async () => {
    setLocalError(null);
    try {
      await invoke("toggle_ai_dictation");
      refreshTelemetryNow();
    } catch (err) {
      setLocalError(formatIpcError(err));
    }
  };

  const handleCancelDictation = async () => {
    setLocalError(null);
    try {
      await invoke("cancel_ai_dictation");
      refreshTelemetryNow();
    } catch (err) {
      setLocalError(formatIpcError(err));
    }
  };

  const handleModeChange = async (mode: DictationMode) => {
    setLocalError(null);
    try {
      const updated = await invoke<AppConfig>("set_ai_dictation_mode", {
        mode,
      });
      onConfigUpdated(updated);
    } catch (err) {
      setLocalError(formatIpcError(err));
    }
  };

  const handleClearHistory = async () => {
    try {
      await invoke("clear_ai_dictation_history");
      setSnap({ entries: [], last_notice: null, last_error: null });
    } catch {
      // Ignore
    }
  };

  const handleReplayBufferChange = async (minutes: 0 | 1 | 3) => {
    setLocalReplayError(null);
    try {
      const updated = await invoke<AppConfig>("set_ai_replay_buffer_minutes", {
        minutes,
      });
      onConfigUpdated(updated);
      refreshTelemetryNow();
    } catch (err) {
      setLocalReplayError(formatIpcError(err));
    }
  };

  const handleSummarizeReplay = async () => {
    setLocalReplayError(null);
    try {
      await invoke("summarize_ai_replay");
      refreshTelemetryNow();
    } catch (err) {
      setLocalReplayError(formatIpcError(err));
    }
  };

  const handleClearReplay = async () => {
    try {
      await invoke("clear_ai_replay_history");
      setReplaySnap({ entries: [], last_notice: null, last_error: null });
    } catch {
      // Ignore
    }
  };

  const modeLabel = (mode: DictationMode): string => {
    switch (mode) {
      case "standard":
        return t.aiAssist.modeStandard;
      case "polite":
        return t.aiAssist.modePolite;
      case "english":
        return t.aiAssist.modeEnglish;
      case "custom":
        return t.aiAssist.modeCustom;
    }
  };

  const currentModeDesc =
    ai.dictation_mode === "polite"
      ? t.aiAssist.modePoliteDesc
      : ai.dictation_mode === "english"
      ? t.aiAssist.modeEnglishDesc
      : ai.dictation_mode === "custom"
      ? t.aiAssist.modeCustomDesc
      : t.aiAssist.modeStandardDesc;

  const displayError = localError || snap.last_error;
  const displayReplayError = localReplayError || replaySnap.last_error;
  const replayActive = ai.replay_buffer_minutes > 0;
  const latestReplay = replaySnap.entries[0] ?? null;

  return (
    <div ref={rootRef} className="tabpanel-stack">
      <section
        className={`card ai-dict-hero-card ${
          dictRecording ? "is-recording" : ""
        }`}
        aria-labelledby={`${uid}-dict-heading`}
      >
        <div className="section-header">
          <h2 id={`${uid}-dict-heading`} className="section-title">
            <Mic size={14} aria-hidden="true" />
            <span>{t.aiAssist.dictationTitle}</span>
          </h2>
          {dictRecording && dictMutedVirtual ? (
            <span className="status-indicator is-solo-mute" role="status">
              <MicOff size={11} aria-hidden="true" />
              <span>{t.aiAssist.soloMuteBadge}</span>
            </span>
          ) : shortcutLabel ? (
            <kbd className="shortcut-kbd">{shortcutLabel}</kbd>
          ) : (
            <button
              type="button"
              className="shortcut-record-btn"
              onClick={onOpenShortcutsSettings}
            >
              <Keyboard size={11} aria-hidden="true" />
              <span>{t.aiAssist.assignShortcutBtn}</span>
            </button>
          )}
        </div>

        {dictProcessing ? (
          <div className="ai-diag-progress-box">
            <div className="update-progress-row">
              <progress
                id={procProgressId}
                className="progress-spinner"
                aria-label={t.aiAssist.processingLabel}
              />
              <label htmlFor={procProgressId} className="field-hint">
                {t.aiAssist.processingLabel}
              </label>
            </div>
          </div>
        ) : (
          <div className="ai-dict-trigger-area">
            <div className="ai-dict-btn-row">
              <button
                type="button"
                className={`ai-dict-main-btn ${
                  dictRecording ? "is-recording" : ""
                }`}
                disabled={!streamRunning && !dictRecording}
                onClick={() => void handleToggleDictation()}
              >
                {dictRecording ? (
                  <>
                    <span className="dict-rec-dot" aria-hidden="true" />
                    <Square size={13} fill="currentColor" aria-hidden="true" />
                    <span>{t.aiAssist.finishBtn}</span>
                    <DictationElapsedTimer />
                  </>
                ) : (
                  <>
                    <Mic size={15} aria-hidden="true" />
                    <span>{t.aiAssist.startBtn}</span>
                  </>
                )}
              </button>
              {dictRecording && (
                <button
                  type="button"
                  className="shortcut-record-btn ai-dict-cancel-btn"
                  onClick={() => void handleCancelDictation()}
                >
                  <X size={13} aria-hidden="true" />
                  <span>{t.aiAssist.cancelBtn}</span>
                </button>
              )}
            </div>
            <span className="field-hint">
              {dictRecording
                ? t.aiAssist.recordingLabel
                : ai.auto_paste
                ? t.aiAssist.autoPasteHintOn
                : t.aiAssist.autoPasteHintOff}
            </span>
          </div>
        )}

        <div className="ai-dict-mode-block">
          <fieldset className="segmented-fieldset">
            <legend className="fieldset-legend">{t.aiAssist.modeLegend}</legend>
            <div className="segmented-grid seg-grid-4">
              {(
                [
                  ["standard", modeStdId, t.aiAssist.modeStandard],
                  ["polite", modePoliteId, t.aiAssist.modePolite],
                  ["english", modeEngId, t.aiAssist.modeEnglish],
                  ["custom", modeCustomId, t.aiAssist.modeCustom],
                ] as const
              ).map(([val, inputId, label]) => (
                <label
                  key={val}
                  htmlFor={inputId}
                  className={`seg-option ${
                    ai.dictation_mode === val ? "is-selected" : ""
                  }`}
                >
                  <input
                    id={inputId}
                    type="radio"
                    name="ai_dictation_mode"
                    className="visually-hidden"
                    checked={ai.dictation_mode === val}
                    onChange={() => void handleModeChange(val)}
                  />
                  <span>{label}</span>
                </label>
              ))}
            </div>
          </fieldset>

          <div className="ai-dict-mode-footer">
            <span className="field-hint">{currentModeDesc}</span>
            <button
              type="button"
              className="shortcut-record-btn"
              onClick={onOpenAiSettings}
            >
              <SlidersHorizontal size={11} aria-hidden="true" />
              <span>{t.aiAssist.openDictSettingsBtn}</span>
            </button>
          </div>
        </div>

        {displayError && (
          <div className="error-banner" role="alert">
            <span>{displayError}</span>
          </div>
        )}

        {!displayError && snap.last_notice && (
          <div className="ai-dict-notice-row" role="status">
            <CheckCircle2
              size={13}
              className="voice-enrolled-icon"
              aria-hidden="true"
            />
            <span>{snap.last_notice}</span>
          </div>
        )}
      </section>

      {/* Instant 1–3 Min Replay Summary & Translation */}
      <section
        className="card ai-replay-card"
        aria-labelledby={`${uid}-replay-heading`}
      >
        <div className="section-header">
          <h2 id={`${uid}-replay-heading`} className="section-title">
            <History size={14} aria-hidden="true" />
            <span>{t.aiAssist.replayTitle}</span>
          </h2>
          <div className="ai-replay-header-meta">
            {replayActive ? (
              <ReplayBufferedBadge t={t} />
            ) : (
              <span className="ai-diag-mode-pill">
                {t.aiAssist.replayOffBadge}
              </span>
            )}
            {replayShortcutLabel && (
              <kbd className="shortcut-kbd">{replayShortcutLabel}</kbd>
            )}
          </div>
        </div>

        {!replayActive ? (
          <div className="ai-replay-off-box">
            <p className="field-hint">{t.aiAssist.replayOffHint}</p>
            <div className="ai-replay-enable-row">
              <button
                type="button"
                className="shortcut-record-btn ai-replay-enable-btn"
                onClick={() => void handleReplayBufferChange(1)}
              >
                <Sparkles size={12} aria-hidden="true" />
                <span>{t.aiAssist.replayEnable1MinBtn}</span>
              </button>
              <button
                type="button"
                className="shortcut-record-btn ai-replay-enable-btn"
                onClick={() => void handleReplayBufferChange(3)}
              >
                <Sparkles size={12} aria-hidden="true" />
                <span>{t.aiAssist.replayEnable3MinBtn}</span>
              </button>
            </div>
          </div>
        ) : replayProcessing ? (
          <div className="ai-diag-progress-box">
            <div className="update-progress-row">
              <progress
                id={replayProcProgressId}
                className="progress-spinner"
                aria-label={t.aiAssist.replayProcessingLabel}
              />
              <label htmlFor={replayProcProgressId} className="field-hint">
                {t.aiAssist.replayProcessingLabel}
              </label>
            </div>
          </div>
        ) : (
          <div className="ai-replay-active-box">
            <div className="ai-replay-action-row">
              <button
                type="button"
                className="btn primary ai-replay-summarize-btn"
                disabled={!streamRunning}
                onClick={() => void handleSummarizeReplay()}
              >
                <Sparkles size={13} aria-hidden="true" />
                <span>{t.aiAssist.replaySummarizeBtn}</span>
              </button>

              <fieldset className="ai-replay-mini-seg">
                <legend className="visually-hidden">
                  {t.aiAssist.replayWindowLegend}
                </legend>
                {(
                  [
                    [0, t.aiAssist.replayOffShort],
                    [1, t.aiAssist.replay1MinShort],
                    [3, t.aiAssist.replay3MinShort],
                  ] as const
                ).map(([mins, lbl]) => {
                  const optId = `${uid}-rep-win-${mins}`;
                  return (
                    <label
                      key={mins}
                      htmlFor={optId}
                      className={`seg-option ${
                        ai.replay_buffer_minutes === mins ? "is-selected" : ""
                      }`}
                    >
                      <input
                        id={optId}
                        type="radio"
                        name="ai_replay_quick_win"
                        className="visually-hidden"
                        checked={ai.replay_buffer_minutes === mins}
                        onChange={() => void handleReplayBufferChange(mins)}
                      />
                      <span>{lbl}</span>
                    </label>
                  );
                })}
              </fieldset>
            </div>
            <span className="field-hint">{t.aiAssist.replayHintActive}</span>
          </div>
        )}

        {displayReplayError && (
          <div className="error-banner" role="alert">
            <span>{displayReplayError}</span>
          </div>
        )}

        {!displayReplayError && replaySnap.last_notice && (
          <div className="ai-dict-notice-row" role="status">
            <CheckCircle2
              size={13}
              className="voice-enrolled-icon"
              aria-hidden="true"
            />
            <span>{replaySnap.last_notice}</span>
          </div>
        )}

        {latestReplay && (
          <div className="ai-replay-result-card">
            <textarea
              id={`${uid}-replay-copy-${latestReplay.id}`}
              className="visually-hidden"
              readOnly
              tabIndex={-1}
              aria-hidden="true"
              value={formatReplaySummaryPlainText(
                latestReplay,
                t.aiAssist.replayTranslationLabel
              )}
            />
            <div className="ai-dict-entry-meta">
              <div className="ai-dict-entry-badges">
                <span className="ai-diag-mode-pill">
                  {latestReplay.had_remote_audio
                    ? t.aiAssist.replaySourceBothBadge
                    : t.aiAssist.replaySourceMicOnlyBadge}
                </span>
                <span className="ai-dict-entry-time">
                  {t.aiAssist.durationSecLabel(
                    latestReplay.duration_sec.toFixed(0)
                  )}
                  {latestReplay.created_epoch_ms
                    ? ` · ${formatTimestampClock(
                        latestReplay.created_epoch_ms
                      )}`
                    : ""}
                </span>
              </div>

              <div className="ai-replay-result-actions">
                <div className="copy-action">
                  <button
                    type="button"
                    className="copy-button"
                    aria-label={t.aiAssist.copySummaryAria}
                    {...({
                      command: "--copy",
                      commandfor: `${uid}-replay-copy-${latestReplay.id}`,
                    } as Record<string, string>)}
                  >
                    <Copy className="icon-copy" size={13} aria-hidden="true" />
                    <Check
                      className="icon-check"
                      size={13}
                      aria-hidden="true"
                    />
                  </button>
                  <span className="copy-tip" role="status" />
                </div>

                <button
                  type="button"
                  className="topbar-icon-btn replay-clear-btn"
                  aria-label={t.aiAssist.clearReplayBtn}
                  title={t.aiAssist.clearReplayBtn}
                  onClick={() => void handleClearReplay()}
                >
                  <Trash2 size={12} aria-hidden="true" />
                </button>
              </div>
            </div>

            <div className="replay-summary-content">
              <p className="replay-summary-headline">{latestReplay.headline}</p>
              {latestReplay.points.length > 0 && (
                <ul className="replay-summary-points">
                  {latestReplay.points.map((pt, idx) => (
                    <li key={idx}>{pt}</li>
                  ))}
                </ul>
              )}
              {latestReplay.translation && (
                <div className="replay-translation-box">
                  <span className="replay-translation-badge">
                    <Languages size={11} aria-hidden="true" />
                    <span>{t.aiAssist.replayTranslationLabel}</span>
                  </span>
                  <p className="replay-translation-text">
                    {latestReplay.translation}
                  </p>
                </div>
              )}
            </div>
          </div>
        )}
      </section>

      <section
        className="card ai-dict-history-card"
        aria-labelledby={`${uid}-history-heading`}
      >
        <div className="section-header">
          <h2 id={`${uid}-history-heading`} className="section-title">
            <ClipboardList size={14} aria-hidden="true" />
            <span>{t.aiAssist.historyTitle}</span>
          </h2>
          {snap.entries.length > 0 && (
            <button
              type="button"
              className="shortcut-record-btn"
              onClick={() => void handleClearHistory()}
            >
              <Trash2 size={11} aria-hidden="true" />
              <span>{t.aiAssist.clearHistoryBtn}</span>
            </button>
          )}
        </div>

        {snap.entries.length === 0 ? (
          <p className="field-hint ai-dict-empty-history">
            {t.aiAssist.emptyHistoryHint}
          </p>
        ) : (
          <ul className="ai-dict-history-list">
            {snap.entries.map((entry) => {
              const entryTextId = `${uid}-dict-entry-${entry.id}`;
              const clock = formatTimestampClock(entry.created_epoch_ms);
              return (
                <li key={entry.id} className="ai-dict-entry">
                  <div className="ai-dict-entry-meta">
                    <div className="ai-dict-entry-badges">
                      <span className="ai-diag-mode-pill">
                        {modeLabel(entry.mode)}
                      </span>
                      <span className="ai-dict-entry-time">
                        {t.aiAssist.durationSecLabel(
                          entry.duration_sec.toFixed(1)
                        )}
                        {clock ? ` · ${clock}` : ""}
                      </span>
                    </div>

                    <div className="copy-action">
                      <button
                        type="button"
                        className="copy-button"
                        aria-label={t.aiAssist.copyEntryAria}
                        {...({
                          command: "--copy",
                          commandfor: entryTextId,
                        } as Record<string, string>)}
                      >
                        <Copy
                          className="icon-copy"
                          size={13}
                          aria-hidden="true"
                        />
                        <Check
                          className="icon-check"
                          size={13}
                          aria-hidden="true"
                        />
                      </button>
                      <span className="copy-tip" role="status" />
                    </div>
                  </div>
                  <p id={entryTextId} className="ai-dict-entry-text">
                    {entry.text}
                  </p>
                </li>
              );
            })}
          </ul>
        )}
      </section>
    </div>
  );
}
