import { useCallback, useEffect, useId, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Check, Copy, ExternalLink, Languages, Sparkles, X } from "lucide-react";
import { detectBrowserLocale, getMessages } from "../i18n";
import type { Locale, ReplayStateSnapshot, ReplaySummaryEntry } from "../types";

const COLOR_SCHEME_STORAGE_KEY = "color-scheme";

function syncStoredColorScheme() {
  if (typeof document === "undefined") return;
  let stored: string | null = null;
  try {
    const raw = localStorage.getItem(COLOR_SCHEME_STORAGE_KEY);
    if (raw === "dark" || raw === "light") {
      stored = raw;
    }
  } catch {
    // Ignore storage error
  }
  const meta = document.querySelector<HTMLMetaElement>(
    'meta[name="color-scheme"]'
  );
  if (meta) {
    meta.content = stored ?? "light dark";
  }
  const nativeTheme = stored === "dark" || stored === "light" ? stored : null;
  void invoke("set_window_theme", { theme: nativeTheme }).catch(() => {});
}

function formatClock(epochMs: number): string {
  if (!epochMs) return "";
  try {
    return new Date(epochMs).toLocaleTimeString([], {
      hour: "2-digit",
      minute: "2-digit",
    });
  } catch {
    return "";
  }
}

export function formatReplaySummaryPlainText(
  entry: ReplaySummaryEntry,
  translationLabel: string
): string {
  const lines: string[] = [];
  if (entry.headline.trim()) {
    lines.push(entry.headline.trim());
  }
  for (const pt of entry.points) {
    if (pt.trim()) {
      lines.push(`• ${pt.trim()}`);
    }
  }
  if (entry.translation && entry.translation.trim()) {
    lines.push(`[${translationLabel}] ${entry.translation.trim()}`);
  }
  return lines.join("\n");
}

export function FloatingSummaryWindow() {
  const uid = useId();
  const copySourceId = `${uid}-floating-copy-src`;
  const rootRef = useRef<HTMLDivElement | null>(null);

  const [locale, setLocale] = useState<Locale>(() => detectBrowserLocale());
  const t = getMessages(locale);
  const copiedMsgRef = useRef<string>(t.aiAssist.copiedFeedback);
  copiedMsgRef.current = t.aiAssist.copiedFeedback;

  const [snap, setSnap] = useState<ReplayStateSnapshot>({
    entries: [],
    last_notice: null,
    last_error: null,
  });

  const loadState = useCallback(async () => {
    try {
      const [loc, nextSnap] = await Promise.all([
        invoke<Locale>("get_resolved_locale").catch(() => null),
        invoke<ReplayStateSnapshot>("get_ai_replay_state"),
      ]);
      if (loc) {
        document.documentElement.lang = loc;
        setLocale(loc);
      }
      setSnap(nextSnap);
    } catch {
      // Ignore transient IPC error
    }
  }, []);

  useEffect(() => {
    syncStoredColorScheme();
    void loadState();

    const onStorage = (e: StorageEvent) => {
      if (e.key === COLOR_SCHEME_STORAGE_KEY || e.key === null) {
        syncStoredColorScheme();
      }
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        void invoke("dismiss_floating_summary").catch(() => {});
      }
    };
    window.addEventListener("storage", onStorage);
    window.addEventListener("keydown", onKeyDown);

    const u1Promise = listen("shizuka-replay-updated", () => {
      void loadState();
    });
    const u2Promise = listen("shizuka-state-changed", () => {
      void loadState();
    });

    return () => {
      window.removeEventListener("storage", onStorage);
      window.removeEventListener("keydown", onKeyDown);
      void u1Promise.then((u) => u());
      void u2Promise.then((u) => u());
    };
  }, [loadState]);

  // Accessible Invoker Commands (`command="--copy"`) + WKWebView click fallback
  useEffect(() => {
    const timers = new WeakMap<HTMLElement, number>();
    let lastMessage = "";

    const report = (btn: HTMLButtonElement, ok: boolean) => {
      const tip = btn.nextElementSibling;
      window.clearTimeout(timers.get(btn));
      btn.removeAttribute("data-copied");
      btn.removeAttribute("data-failed");
      let message = ok ? copiedMsgRef.current : "Error";
      if (message === lastMessage) {
        message += "\u00A0";
      }
      lastMessage = message;
      if (tip instanceof HTMLElement) {
        tip.textContent = "";
      }
      void btn.offsetWidth;
      btn.setAttribute(ok ? "data-copied" : "data-failed", "");
      if (tip instanceof HTMLElement) {
        requestAnimationFrame(() => {
          tip.textContent = message;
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

  const latest = snap.entries[0] ?? null;
  const clock = latest ? formatClock(latest.created_epoch_ms) : "";
  const copyPlainText = latest
    ? formatReplaySummaryPlainText(latest, t.aiAssist.replayTranslationLabel)
    : "";

  return (
    <div ref={rootRef} className="floating-summary-shell">
      <header
        className="floating-summary-header"
        data-tauri-drag-region="deep"
      >
        <div className="floating-summary-title-group">
          <Sparkles
            size={13}
            className="floating-summary-icon"
            aria-hidden="true"
          />
          <h1 className="floating-summary-title">{t.aiAssist.floatingTitle}</h1>
          {latest && (
            <span className="floating-summary-meta">
              {t.aiAssist.durationSecLabel(latest.duration_sec.toFixed(0))}
              {clock ? ` · ${clock}` : ""}
            </span>
          )}
        </div>

        <div className="floating-summary-actions">
          {latest && (
            <div className="copy-action">
              <button
                type="button"
                className="copy-button"
                aria-label={t.aiAssist.copySummaryAria}
                {...({
                  command: "--copy",
                  commandfor: copySourceId,
                } as Record<string, string>)}
              >
                <Copy className="icon-copy" size={13} aria-hidden="true" />
                <Check className="icon-check" size={13} aria-hidden="true" />
              </button>
              <span className="copy-tip" role="status" />
            </div>
          )}

          <button
            type="button"
            className="topbar-icon-btn floating-ctrl-btn"
            aria-label={t.aiAssist.floatingOpenMainAria}
            title={t.aiAssist.floatingOpenMainAria}
            onClick={() => void invoke("open_main_ai_tab").catch(() => {})}
          >
            <ExternalLink size={13} aria-hidden="true" />
          </button>

          <button
            type="button"
            className="topbar-icon-btn floating-ctrl-btn"
            aria-label={t.aiAssist.floatingDismissAria}
            title={t.aiAssist.floatingDismissAria}
            onClick={() =>
              void invoke("dismiss_floating_summary").catch(() => {})
            }
          >
            <X size={14} aria-hidden="true" />
          </button>
        </div>
      </header>

      <main className="floating-summary-body">
        {!latest ? (
          <p className="field-hint">{t.aiAssist.floatingEmptyHint}</p>
        ) : (
          <div className="replay-summary-content">
            <textarea
              id={copySourceId}
              className="visually-hidden"
              readOnly
              tabIndex={-1}
              aria-hidden="true"
              value={copyPlainText}
            />
            <p className="replay-summary-headline">{latest.headline}</p>
            {latest.points.length > 0 && (
              <ul className="replay-summary-points">
                {latest.points.map((pt, idx) => (
                  <li key={idx}>{pt}</li>
                ))}
              </ul>
            )}
            {latest.translation && (
              <div className="replay-translation-box">
                <span className="replay-translation-badge">
                  <Languages size={11} aria-hidden="true" />
                  <span>{t.aiAssist.replayTranslationLabel}</span>
                </span>
                <p className="replay-translation-text">{latest.translation}</p>
              </div>
            )}
          </div>
        )}
      </main>
    </div>
  );
}
