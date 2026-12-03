import { useCallback, useEffect, useId, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  Check,
  CheckCircle2,
  Copy,
  CornerDownLeft,
  Mic,
  MicOff,
  Trash2,
} from "lucide-react";
import type { UiMessages } from "../i18n";
import { refreshTelemetryNow, useLiveTelemetry } from "../telemetryStore";
import type {
  AiSettings,
  AppConfig,
  DictationMode,
  DictationStateSnapshot,
  ReplayStateSnapshot,
  ShortcutAction,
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
  onOpenShortcutsSettings: (action: ShortcutAction) => void;
}

function formatIpcError(err: unknown): string {
  return typeof err === "string"
    ? err
    : err instanceof Error
    ? err.message
    : String(err);
}

function formatElapsedTime(elapsedDs: number): string {
  const totalSec = Math.max(0, Math.floor(elapsedDs / 10));
  const mins = Math.floor(totalSec / 60);
  const secs = totalSec % 60;
  return `${mins}:${String(secs).padStart(2, "0")}`;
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
    <span className="ai-dict-capsule-timer" aria-live="off">
      {formatElapsedTime(ds)}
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
  const recHintId = `${uid}-dict-rec-hint`;
  const soloMuteId = `${uid}-dict-solo-mute`;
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

  const modeDesc = (mode: DictationMode): string => {
    switch (mode) {
      case "polite":
        return t.aiAssist.modePoliteDesc;
      case "english":
        return t.aiAssist.modeEnglishDesc;
      case "custom":
        return t.aiAssist.modeCustomDesc;
      case "standard":
        return t.aiAssist.modeStandardDesc;
    }
  };

  const displayError = localError || snap.last_error;
  const displayReplayError = localReplayError || replaySnap.last_error;
  const replayActive = ai.replay_buffer_minutes > 0;
  const latestReplay = replaySnap.entries[0] ?? null;

  return (
    <div ref={rootRef} className="sheet-panel">
      {/* Band 1: Voice Typing / Dictation */}
      <section
        className={`sheet-band ai-dict-band ${
          dictRecording ? "is-recording" : ""
        }`}
        aria-labelledby={`${uid}-dict-heading`}
      >
        <div className="sheet-band-header">
          <h2 id={`${uid}-dict-heading`} className="sheet-heading">
            {t.aiAssist.dictationTitle}
          </h2>
          <button
            type="button"
            className="sheet-inline-link"
            onClick={onOpenAiSettings}
          >
            {t.aiAssist.openDictSettingsBtn}
          </button>
        </div>

        <fieldset className="segmented-fieldset">
          <legend className="visually-hidden">{t.aiAssist.modeLegend}</legend>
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
                title={modeDesc(val)}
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

        <div className="ai-dict-action-slot">
          {dictProcessing ? (
            <div className="ai-dict-processing-bar" role="status">
              <progress
                id={procProgressId}
                className="loading-spinner ai-dict-spinner"
                aria-label={t.aiAssist.processingLabel}
              />
              <label
                htmlFor={procProgressId}
                className="ai-dict-processing-label"
              >
                {t.aiAssist.processingLabel}
              </label>
            </div>
          ) : dictRecording ? (
            <div
              className="ai-dict-recording-bar"
              role="group"
              aria-label={t.aiAssist.recordingControlsAria}
              aria-describedby={dictMutedVirtual ? soloMuteId : recHintId}
            >
              <div className="ai-dict-capsule-status">
                <span className="dict-rec-dot" aria-hidden="true" />
                <DictationElapsedTimer />
              </div>

              <div className="ai-dict-capsule-actions">
                <button
                  type="button"
                  className="ai-dict-capsule-finish"
                  onClick={() => void handleToggleDictation()}
                >
                  <span>{t.aiAssist.finishBtn}</span>
                  <CornerDownLeft size={12} aria-hidden="true" />
                </button>
                <button
                  type="button"
                  className="ai-dict-capsule-cancel"
                  onClick={() => void handleCancelDictation()}
                >
                  <span>{t.aiAssist.cancelBtn}</span>
                </button>
              </div>
            </div>
          ) : (
            <button
              type="button"
              className="ai-dict-main-btn"
              disabled={!streamRunning}
              onClick={() => void handleToggleDictation()}
            >
              <Mic size={15} aria-hidden="true" />
              <span>{t.aiAssist.startBtn}</span>
            </button>
          )}
        </div>

        <div className="sheet-guide-row">
          {dictRecording && dictMutedVirtual ? (
            <span id={soloMuteId} className="sheet-solo-mute" role="status">
              <MicOff size={12} aria-hidden="true" />
              <span>{t.aiAssist.soloMuteBadge}</span>
            </span>
          ) : dictRecording ? (
            <span id={recHintId} className="sheet-guide-text">
              {t.aiAssist.recordingLabel}
            </span>
          ) : (
            <>
              <span className="sheet-guide-text">
                {ai.auto_paste
                  ? t.aiAssist.autoPasteHintOn
                  : t.aiAssist.autoPasteHintOff}
              </span>
              <button
                type="button"
                className={`sheet-inline-link ${
                  shortcutLabel ? "is-shortcut" : ""
                }`}
                onClick={() => onOpenShortcutsSettings("toggle_dictation")}
                aria-label={
                  shortcutLabel
                    ? t.aiAssist.changeDictationShortcutAria(shortcutLabel)
                    : t.aiAssist.setDictationShortcutAria
                }
                title={
                  shortcutLabel ? t.settings.shortcutClickToChange : undefined
                }
              >
                {shortcutLabel ? (
                  <kbd>{shortcutLabel}</kbd>
                ) : (
                  t.aiAssist.assignShortcutBtn
                )}
              </button>
            </>
          )}
        </div>

        {displayError && (
          <div className="sheet-inline-error" role="alert">
            <span>{displayError}</span>
          </div>
        )}

        {!displayError && snap.last_notice && (
          <div className="sheet-inline-notice" role="status">
            <CheckCircle2
              size={13}
              className="voice-enrolled-icon"
              aria-hidden="true"
            />
            <span>{snap.last_notice}</span>
          </div>
        )}
      </section>

      {/* Band 2: Quick Summary / Replay */}
      <section
        className="sheet-band ai-replay-band"
        aria-labelledby={`${uid}-replay-heading`}
      >
        <div className="sheet-replay-header">
          <h2 id={`${uid}-replay-heading`} className="sheet-heading">
            {t.aiAssist.replayTitle}
          </h2>
          <fieldset className="ai-replay-window-seg">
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

        <div className="sheet-replay-action-slot">
          {replayProcessing ? (
            <div className="ai-replay-processing-bar" role="status">
              <progress
                id={replayProcProgressId}
                className="loading-spinner ai-dict-spinner"
                aria-label={t.aiAssist.replayProcessingLabel}
              />
              <label
                htmlFor={replayProcProgressId}
                className="ai-dict-processing-label"
              >
                {t.aiAssist.replayProcessingLabel}
              </label>
            </div>
          ) : (
            <button
              type="button"
              className="sheet-btn sheet-replay-trigger-btn"
              disabled={!replayActive || !streamRunning}
              onClick={() => void handleSummarizeReplay()}
            >
              <span>{t.aiAssist.replaySummarizeBtn}</span>
            </button>
          )}
        </div>

        <div className="sheet-guide-row">
          <span className="sheet-guide-text">
            {replayActive
              ? t.aiAssist.replayHintActive
              : t.aiAssist.replayOffHint}
          </span>
          <button
            type="button"
            className={`sheet-inline-link ${
              replayShortcutLabel ? "is-shortcut" : ""
            }`}
            onClick={() => onOpenShortcutsSettings("summarize_replay")}
            aria-label={
              replayShortcutLabel
                ? t.aiAssist.changeReplayShortcutAria(replayShortcutLabel)
                : t.aiAssist.setReplayShortcutAria
            }
            title={
              replayShortcutLabel
                ? t.settings.shortcutClickToChange
                : undefined
            }
          >
            {replayShortcutLabel ? (
              <kbd>{replayShortcutLabel}</kbd>
            ) : (
              t.aiAssist.assignShortcutBtn
            )}
          </button>
        </div>

        {displayReplayError && (
          <div className="sheet-inline-error" role="alert">
            <span>{displayReplayError}</span>
          </div>
        )}

        {!displayReplayError && replaySnap.last_notice && (
          <div className="sheet-inline-notice" role="status">
            <CheckCircle2
              size={13}
              className="voice-enrolled-icon"
              aria-hidden="true"
            />
            <span>{replaySnap.last_notice}</span>
          </div>
        )}

        {latestReplay && (
          <div className="sheet-replay-result">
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
            <div className="sheet-replay-result-top">
              <p className="sheet-replay-headline">{latestReplay.headline}</p>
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

            {latestReplay.points.length > 0 && (
              <ul className="sheet-replay-points">
                {latestReplay.points.map((pt, idx) => (
                  <li key={idx}>{pt}</li>
                ))}
              </ul>
            )}

            {latestReplay.translation && (
              <div className="sheet-replay-translation">
                <span className="sheet-replay-translation-label">
                  {t.aiAssist.replayTranslationLabel}
                </span>
                <p className="sheet-replay-translation-text">
                  {latestReplay.translation}
                </p>
              </div>
            )}

            <div className="sheet-plain-meta">
              {latestReplay.had_remote_audio
                ? t.aiAssist.replaySourceBothBadge
                : t.aiAssist.replaySourceMicOnlyBadge}
              {" · "}
              {t.aiAssist.durationSecLabel(
                latestReplay.duration_sec.toFixed(0)
              )}
              {latestReplay.created_epoch_ms
                ? ` · ${formatTimestampClock(latestReplay.created_epoch_ms)}`
                : ""}
            </div>
          </div>
        )}
      </section>

      {/* Band 3: Recent History */}
      <section
        className="sheet-band ai-history-band"
        aria-labelledby={`${uid}-history-heading`}
      >
        <div className="sheet-band-header">
          <h2 id={`${uid}-history-heading`} className="sheet-heading">
            {t.aiAssist.historyTitle}
          </h2>
          {snap.entries.length > 0 && (
            <button
              type="button"
              className="sheet-inline-link"
              onClick={() => void handleClearHistory()}
            >
              {t.aiAssist.clearHistoryBtn}
            </button>
          )}
        </div>

        {snap.entries.length === 0 ? (
          <p className="field-hint">{t.aiAssist.emptyHistoryHint}</p>
        ) : (
          <ul className="sheet-history-list">
            {snap.entries.map((entry) => {
              const entryTextId = `${uid}-dict-entry-${entry.id}`;
              const clock = formatTimestampClock(entry.created_epoch_ms);
              return (
                <li key={entry.id} className="sheet-history-item">
                  <p id={entryTextId} className="sheet-history-text">
                    {entry.text}
                  </p>
                  <div className="sheet-history-meta-row">
                    <span className="sheet-plain-meta">
                      {modeLabel(entry.mode)}
                      {" · "}
                      {t.aiAssist.durationSecLabel(
                        entry.duration_sec.toFixed(1)
                      )}
                      {clock ? ` · ${clock}` : ""}
                    </span>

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
                </li>
              );
            })}
          </ul>
        )}
      </section>
    </div>
  );
}
