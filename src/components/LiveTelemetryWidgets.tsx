import { useEffect, useRef, useState } from "react";
import { MicOff, TriangleAlert } from "lucide-react";
import type { UiMessages } from "../i18n";
import { useLiveTelemetry } from "../telemetryStore";
import type { ConnectionState } from "../types";

export function dbToRatio(db: number): number {
  const clamped = Math.max(-60, Math.min(0, db));
  return (clamped + 60) / 60;
}

export function HeroLiveMeters({
  inputMeterId,
  outputMeterId,
  ncEnabled,
  micMuted,
  t,
}: {
  inputMeterId: string;
  outputMeterId: string;
  ncEnabled: boolean;
  micMuted: boolean;
  t: UiMessages;
}) {
  const telemetry = useLiveTelemetry();
  const inDb = telemetry?.input_rms_db ?? -90;
  const outDb = telemetry?.output_rms_db ?? -90;
  const rawReducedDb = telemetry?.noise_reduced_db ?? 0;
  const clippingActive = telemetry?.clipping_active ?? false;
  const dictMutedVirtual = Boolean(telemetry?.ai_dict_muted_virtual);
  const effectiveMuted = micMuted || dictMutedVirtual;

  const emaRef = useRef<number | null>(null);
  const shownDbRef = useRef<number>(0);
  const lastUpdateAtRef = useRef<number>(-Infinity);
  const [displayReducedDb, setDisplayReducedDb] = useState<number>(0);
  const [clippingHeld, setClippingHeld] = useState<boolean>(false);

  useEffect(() => {
    if (effectiveMuted) {
      setClippingHeld(false);
      return;
    }
    if (clippingActive) {
      setClippingHeld(true);
      return;
    }
    if (!clippingHeld) return;
    const timer = window.setTimeout(() => {
      setClippingHeld(false);
    }, 1200);
    return () => window.clearTimeout(timer);
  }, [clippingActive, effectiveMuted, clippingHeld]);

  useEffect(() => {
    const now = performance.now();

    if (effectiveMuted || !ncEnabled || inDb < -65) {
      emaRef.current = null;
      if (shownDbRef.current !== 0) {
        shownDbRef.current = 0;
        lastUpdateAtRef.current = now;
        setDisplayReducedDb(0);
      }
      return;
    }

    emaRef.current =
      emaRef.current === null
        ? rawReducedDb
        : emaRef.current * 0.8 + rawReducedDb * 0.2;

    const tryApply = (ts: number) => {
      const ema = emaRef.current ?? 0;
      const nextInt = Math.round(ema);
      const diff = Math.abs(nextInt - shownDbRef.current);
      const elapsed = ts - lastUpdateAtRef.current;
      if (
        diff >= 2 ||
        (nextInt < 2 && shownDbRef.current >= 2) ||
        elapsed >= 800
      ) {
        const normalized = nextInt < 2 ? 0 : nextInt;
        if (normalized !== shownDbRef.current) {
          shownDbRef.current = normalized;
          setDisplayReducedDb(normalized);
        }
        lastUpdateAtRef.current = ts;
      }
    };

    const elapsed = now - lastUpdateAtRef.current;
    if (elapsed >= 400) {
      tryApply(now);
      return;
    }

    const waitMs = Math.max(0, 400 - elapsed);
    const timer = window.setTimeout(() => {
      tryApply(performance.now());
    }, waitMs);
    return () => window.clearTimeout(timer);
  }, [effectiveMuted, ncEnabled, inDb, rawReducedDb]);

  const liveAnnouncement = micMuted
    ? t.hero.mutedAlert
    : dictMutedVirtual
    ? t.aiAssist.soloMuteBadge
    : clippingHeld
    ? t.hero.clipAlert
    : "";

  return (
    <div className="hero-meter-block">
      <div className="meter-header-row">
        <span className="meter-title">{t.hero.meterLabel}</span>
        <div className="meter-status-slot" aria-live="off">
          <span
            className="meter-status-sizer has-icon"
            aria-hidden="true"
          >
            {t.hero.mutedAlert}
          </span>
          <span
            className="meter-status-sizer has-icon"
            aria-hidden="true"
          >
            {t.aiAssist.soloMuteBadge}
          </span>
          <span
            className="meter-status-sizer has-icon"
            aria-hidden="true"
          >
            {t.hero.clipAlert}
          </span>
          <span className="meter-status-sizer" aria-hidden="true">
            {t.hero.bypassNotice}
          </span>
          <span className="meter-status-sizer" aria-hidden="true">
            {t.hero.reductionText(99)}
          </span>

          {micMuted ? (
            <span className="meter-status-live is-alert">
              <MicOff size={13} aria-hidden="true" />
              <span>{t.hero.mutedAlert}</span>
            </span>
          ) : dictMutedVirtual ? (
            <span className="meter-status-live is-alert">
              <MicOff size={13} aria-hidden="true" />
              <span>{t.aiAssist.soloMuteBadge}</span>
            </span>
          ) : clippingHeld ? (
            <span
              className="meter-status-live is-alert"
              title={t.hero.clipTooltip}
            >
              <TriangleAlert size={13} aria-hidden="true" />
              <span>{t.hero.clipAlert}</span>
            </span>
          ) : !ncEnabled ? (
            <span className="meter-status-live is-muted-text">
              {t.hero.bypassNotice}
            </span>
          ) : (
            <span
              className={`meter-status-live ${
                displayReducedDb >= 2 ? "is-active-text" : "is-muted-text"
              }`}
            >
              {t.hero.reductionText(displayReducedDb)}
            </span>
          )}
        </div>
        <span className="visually-hidden" role="status" aria-live="polite">
          {liveAnnouncement}
        </span>
      </div>

      <div
        className="super-meter"
        role="group"
        aria-label={t.hero.meterAriaLabel}
      >
        <progress
          id={inputMeterId}
          className="super-meter-bar is-raw"
          max={1}
          value={micMuted ? 0 : dbToRatio(inDb)}
          aria-label={t.hero.meterInputRaw}
          aria-valuetext={
            micMuted ? t.hero.meterMutedAria : `${inDb.toFixed(0)} dB`
          }
        />
        <progress
          id={outputMeterId}
          className={`super-meter-bar is-clean ${
            clippingHeld && !effectiveMuted
              ? "is-clip"
              : !ncEnabled
              ? "is-bypass"
              : ""
          }`}
          max={1}
          value={effectiveMuted ? 0 : dbToRatio(outDb)}
          aria-label={t.hero.meterDenoised}
          aria-valuetext={
            effectiveMuted ? t.hero.meterMutedAria : `${outDb.toFixed(0)} dB`
          }
        />
      </div>

      <div className="super-meter-ticks" aria-hidden="true">
        <span />
        <span />
        <span />
        <span />
        <span />
        <span />
        <span />
      </div>
    </div>
  );
}

export function AgcLiveBadge() {
  const telemetry = useLiveTelemetry();
  const agcGainDb = telemetry?.agc_gain_db ?? 0;
  const lastAtRef = useRef<number>(-Infinity);
  const [shownText, setShownText] = useState<string>("+0.0 dB");

  useEffect(() => {
    const next =
      agcGainDb >= 0
        ? `+${agcGainDb.toFixed(1)} dB`
        : `${agcGainDb.toFixed(1)} dB`;
    const now = performance.now();
    const elapsed = now - lastAtRef.current;
    if (elapsed >= 500) {
      lastAtRef.current = now;
      setShownText(next);
      return;
    }
    const timer = window.setTimeout(() => {
      lastAtRef.current = performance.now();
      setShownText(next);
    }, Math.max(0, 500 - elapsed));
    return () => window.clearTimeout(timer);
  }, [agcGainDb]);

  return (
    <span className="sheet-live-note" aria-hidden="true">
      {shownText}
    </span>
  );
}

export function AecLiveBadge({
  liveMonitorEnabled,
  t,
}: {
  liveMonitorEnabled: boolean;
  t: UiMessages;
}) {
  const telemetry = useLiveTelemetry();
  const aecActive = telemetry?.aec_active ?? false;
  const erleDb = telemetry?.aec_erle_db ?? 0;
  const lastAtRef = useRef<number>(-Infinity);
  const prevDiscreteRef = useRef<string>("");
  const [shownLabel, setShownLabel] = useState<string>(t.tuning.aecStandby);

  useEffect(() => {
    const label = liveMonitorEnabled
      ? t.tuning.aecPausedInTest
      : aecActive
      ? erleDb >= 2.0
        ? t.tuning.aecActiveWithErle(erleDb.toFixed(0))
        : t.tuning.aecActive
      : t.tuning.aecStandby;

    const discreteKey = `${liveMonitorEnabled}:${aecActive}:${t.tuning.aecStandby}`;
    const now = performance.now();
    const elapsed = now - lastAtRef.current;

    if (discreteKey !== prevDiscreteRef.current || elapsed >= 500) {
      prevDiscreteRef.current = discreteKey;
      lastAtRef.current = now;
      setShownLabel(label);
      return;
    }

    const timer = window.setTimeout(() => {
      lastAtRef.current = performance.now();
      setShownLabel(label);
    }, Math.max(0, 500 - elapsed));
    return () => window.clearTimeout(timer);
  }, [liveMonitorEnabled, aecActive, erleDb, t]);

  return (
    <span className="sheet-live-note" aria-hidden="true">
      {shownLabel}
    </span>
  );
}

export function VadLiveBadge({
  vadGateEnabled,
  ncEnabled,
  t,
}: {
  vadGateEnabled: boolean;
  ncEnabled: boolean;
  t: UiMessages;
}) {
  const telemetry = useLiveTelemetry();
  const vadSpeaking = telemetry?.vad_speaking ?? false;
  const lastAtRef = useRef<number>(-Infinity);
  const [shownSpeaking, setShownSpeaking] = useState<boolean>(vadSpeaking);

  useEffect(() => {
    if (!vadGateEnabled || !ncEnabled) {
      lastAtRef.current = -Infinity;
      setShownSpeaking(vadSpeaking);
      return;
    }
    const now = performance.now();
    const elapsed = now - lastAtRef.current;
    if (elapsed >= 500) {
      lastAtRef.current = now;
      setShownSpeaking(vadSpeaking);
      return;
    }
    const timer = window.setTimeout(() => {
      lastAtRef.current = performance.now();
      setShownSpeaking(vadSpeaking);
    }, Math.max(0, 500 - elapsed));
    return () => window.clearTimeout(timer);
  }, [vadGateEnabled, ncEnabled, vadSpeaking]);

  if (!vadGateEnabled || !ncEnabled) return null;
  return (
    <span className="sheet-live-note" aria-hidden="true">
      {shownSpeaking ? t.tuning.vadSpeaking : t.tuning.vadMuted}
    </span>
  );
}

export function VoiceGateLiveBadge({
  voiceGateEnabled,
  hasVoiceProfile,
  ncEnabled,
  t,
}: {
  voiceGateEnabled: boolean;
  hasVoiceProfile: boolean;
  ncEnabled: boolean;
  t: UiMessages;
}) {
  const telemetry = useLiveTelemetry();
  const blocking = telemetry?.voice_gate_blocking ?? false;
  const learnPct = Math.round(
    Math.max(0, Math.min(1, telemetry?.voice_learn_progress ?? 0)) * 100
  );
  const lastAtRef = useRef<number>(-Infinity);
  const prevProfileRef = useRef<boolean>(hasVoiceProfile);
  const [shownState, setShownState] = useState<{
    blocking: boolean;
    learnPct: number;
  }>({ blocking, learnPct });

  useEffect(() => {
    if (!voiceGateEnabled || !ncEnabled) {
      lastAtRef.current = -Infinity;
      setShownState({ blocking, learnPct });
      return;
    }
    const now = performance.now();
    const elapsed = now - lastAtRef.current;
    if (prevProfileRef.current !== hasVoiceProfile || elapsed >= 500) {
      prevProfileRef.current = hasVoiceProfile;
      lastAtRef.current = now;
      setShownState({ blocking, learnPct });
      return;
    }
    const timer = window.setTimeout(() => {
      lastAtRef.current = performance.now();
      setShownState({ blocking, learnPct });
    }, Math.max(0, 500 - elapsed));
    return () => window.clearTimeout(timer);
  }, [voiceGateEnabled, hasVoiceProfile, ncEnabled, blocking, learnPct]);

  if (!voiceGateEnabled || !ncEnabled) return null;

  if (!hasVoiceProfile) {
    return (
      <span className="sheet-live-note" aria-hidden="true">
        {shownState.learnPct > 0
          ? t.tuning.voiceGateLearningPct(shownState.learnPct)
          : t.tuning.voiceGateLearning}
      </span>
    );
  }
  if (!shownState.blocking) return null;

  return (
    <span className="sheet-live-note" aria-hidden="true">
      {t.tuning.voiceGateBlocking}
    </span>
  );
}

export function VoiceAutoLearnProgress({
  progressId,
  t,
}: {
  progressId: string;
  t: UiMessages;
}) {
  const telemetry = useLiveTelemetry();
  const progress = Math.max(
    0,
    Math.min(1, telemetry?.voice_learn_progress ?? 0)
  );
  const pct = Math.round(progress * 100);

  return (
    <div className="voice-enroll-active">
      <div className="slider-top">
        <label htmlFor={progressId} className="voice-enroll-prompt">
          {t.tuning.voiceAutoLearnPrompt}
        </label>
        <span className="slider-val">{pct}%</span>
      </div>
      <progress
        id={progressId}
        className="update-progress"
        max={1}
        value={progress}
        aria-valuetext={`${pct}%`}
      />
      <span className="field-hint">{t.tuning.voiceAutoLearnHint}</span>
    </div>
  );
}

export function AiSoundDiagLiveProgress({
  progressId,
  t,
}: {
  progressId: string;
  t: UiMessages;
}) {
  const telemetry = useLiveTelemetry();
  const pct = Math.max(
    0,
    Math.min(100, Math.round(telemetry?.ai_diag_progress_pct ?? 0))
  );

  return (
    <div className="ai-diag-progress-box">
      <div className="slider-top">
        <label htmlFor={progressId} className="voice-enroll-prompt">
          {t.micTest.aiDiag.recordingPrompt}
        </label>
        <span className="slider-val">{pct}%</span>
      </div>
      <progress
        id={progressId}
        className="update-progress"
        max={100}
        value={pct}
        aria-valuetext={`${pct}%`}
      />
      <span className="field-hint ai-diag-subhint">
        {t.micTest.aiDiag.recordingHint}
      </span>
    </div>
  );
}

export function MicTestLiveMeter({
  monMeterId,
  liveMonitorEnabled,
  t,
}: {
  monMeterId: string;
  liveMonitorEnabled: boolean;
  t: UiMessages;
}) {
  const telemetry = useLiveTelemetry();
  const monDb = telemetry?.monitor_rms_db ?? -90;
  const ratio = liveMonitorEnabled ? dbToRatio(monDb) : 0;
  return (
    <progress
      id={monMeterId}
      className="discord-meter"
      max={1}
      value={ratio}
      aria-valuetext={
        liveMonitorEnabled ? `${monDb.toFixed(0)} dB` : t.micTest.stoppedAria
      }
    />
  );
}

export function SettingsDiagGrid({
  connState,
  t,
}: {
  connState: ConnectionState;
  t: UiMessages;
}) {
  const telemetry = useLiveTelemetry();
  const connStateLabel =
    connState === "running"
      ? t.settings.diagStateRunning
      : connState === "waiting_device"
      ? t.settings.diagStateWaiting
      : connState === "reconnecting"
      ? t.settings.diagStateReconnecting
      : t.settings.diagStateStopped;
  const rawDriftPpm = telemetry?.drift_ppm ?? 0;
  const roundedDriftPpm =
    Math.abs(rawDriftPpm) < 0.5 ? 0 : Math.round(rawDriftPpm);
  const cpuPct = telemetry?.cpu_load_pct ?? 0;
  const cpuText = cpuPct >= 99.95 ? "100%" : `${cpuPct.toFixed(1)}%`;
  const latencyMs = Math.min(
    999,
    Math.max(0, Math.round(telemetry?.latency_ms ?? 10))
  );

  return (
    <div className="diag-grid">
      <div className="diag-item">
        <span className="diag-key">{t.settings.diagPipelineStatus}</span>
        <span className="diag-val">{connStateLabel}</span>
      </div>
      <div className="diag-item">
        <span className="diag-key">{t.settings.diagClockSync}</span>
        <span className="diag-val">
          {roundedDriftPpm >= 0 ? "+" : ""}
          {roundedDriftPpm} ppm
        </span>
      </div>
      <div className="diag-item">
        <span className="diag-key">{t.settings.diagCpuLoad}</span>
        <span className="diag-val">{cpuText}</span>
      </div>
      <div className="diag-item">
        <span className="diag-key">{t.settings.diagLatency}</span>
        <span className="diag-val">{latencyMs} ms</span>
      </div>
      <div className="diag-item">
        <span className="diag-key">{t.settings.diagReconnects}</span>
        <span className="diag-val">
          {t.settings.diagReconnectValue(
            telemetry?.status.reconnect_count ?? 0
          )}
        </span>
      </div>
      <div className="diag-item">
        <span className="diag-key">{t.settings.diagSampleRate}</span>
        <span className="diag-val">
          {telemetry?.status.input_sample_rate
            ? `${Math.round(telemetry.status.input_sample_rate / 1000)} kHz`
            : "—"}
        </span>
      </div>
      <div className="diag-item">
        <span className="diag-key">{t.settings.diagInputDrops}</span>
        <span className="diag-val">
          {telemetry?.status.input_drop_count ?? 0}
        </span>
      </div>
      <div className="diag-item">
        <span className="diag-key">{t.settings.diagOutputUnderruns}</span>
        <span className="diag-val">
          {telemetry?.status.output_underrun_count ?? 0}
        </span>
      </div>
    </div>
  );
}
