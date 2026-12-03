import {
  createElement,
  type FormEvent,
  type KeyboardEvent as ReactKeyboardEvent,
  useEffect,
  useId,
  useRef,
  useState,
} from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  CheckCircle2,
  Eye,
  EyeOff,
  PlugZap,
  Plus,
  TriangleAlert,
  X,
} from "lucide-react";
import type { UiMessages } from "../i18n";
import type {
  AiConnectionTestResult,
  AiKeyStatus,
  AiProvider,
  AiSettings,
  AppConfig,
  SecretSlot,
} from "../types";

const supportsNativeSwitch =
  typeof HTMLInputElement !== "undefined" &&
  "switch" in HTMLInputElement.prototype;

function slotForProvider(provider: AiProvider): SecretSlot {
  switch (provider) {
    case "gemini":
      return "gemini";
    case "openai":
      return "openai";
    case "claude":
      return "claude";
    case "custom_openai":
      return "custom";
  }
}

export function hasKeyForProvider(
  status: AiKeyStatus,
  provider: AiProvider
): boolean {
  switch (provider) {
    case "gemini":
      return status.gemini;
    case "openai":
      return status.openai;
    case "claude":
      return status.claude;
    case "custom_openai":
      return status.custom;
  }
}

const CUSTOM_MODEL_SENTINEL = "__custom__";

interface ModelPresetOption {
  value: string;
  label: string;
  hint?: string;
}

function getMainModelPresets(
  provider: AiProvider,
  t: UiMessages
): ModelPresetOption[] {
  const mp = t.settings.ai.modelPresets;
  switch (provider) {
    case "gemini":
      return [
        {
          value: "gemini-4-hydrogen",
          label: mp.geminiHydrogen,
          hint: mp.geminiHydrogenHint,
        },
        {
          value: "gemini-3.5-flash-lite",
          label: mp.gemini35FlashLite,
          hint: mp.gemini35FlashLiteHint,
        },
        {
          value: "gemini-4-neon",
          label: mp.geminiNeon,
          hint: mp.geminiNeonHint,
        },
        {
          value: "gemini-4-carbon",
          label: mp.geminiCarbon,
          hint: mp.geminiCarbonHint,
        },
      ];
    case "openai":
      return [
        {
          value: "gpt-audio-mini",
          label: mp.openaiMiniAudio,
          hint: mp.openaiMiniAudioHint,
        },
        {
          value: "gpt-audio-1.5",
          label: mp.openaiAudio,
          hint: mp.openaiAudioHint,
        },
        {
          value: "gpt-6-luna",
          label: mp.openaiLuna,
          hint: mp.openaiLunaHint,
        },
        {
          value: "gpt-6.1-terra",
          label: mp.openaiTerra,
          hint: mp.openaiTerraHint,
        },
        {
          value: "gpt-6.2-sol",
          label: mp.openaiSol,
          hint: mp.openaiSolHint,
        },
        {
          value: "gpt-6.2-astra",
          label: mp.openaiAstra,
          hint: mp.openaiAstraHint,
        },
      ];
    case "claude":
      return [
        {
          value: "claude-sonnet-5-5",
          label: mp.claudeSonnet,
          hint: mp.claudeSonnetHint,
        },
        {
          value: "claude-haiku-5-5",
          label: mp.claudeHaiku,
          hint: mp.claudeHaikuHint,
        },
        {
          value: "claude-opus-5-5",
          label: mp.claudeOpus,
          hint: mp.claudeOpusHint,
        },
        {
          value: "claude-fable-5-2",
          label: mp.claudeFable,
          hint: mp.claudeFableHint,
        },
      ];
    case "custom_openai":
      return [
        {
          value: "qwen3.5:9b",
          label: mp.customQwen9b,
          hint: mp.customQwen9bHint,
        },
        {
          value: "gemma4:12b",
          label: mp.customGemma12b,
          hint: mp.customGemma12bHint,
        },
        {
          value: "qwen3.6:35b-a3b",
          label: mp.customQwen35b,
          hint: mp.customQwen35bHint,
        },
        {
          value: "llama4:scout",
          label: mp.customLlama4,
          hint: mp.customLlama4Hint,
        },
      ];
  }
}

function getSttModelPresets(t: UiMessages): ModelPresetOption[] {
  const mp = t.settings.ai.modelPresets;
  return [
    { value: "gpt-transcribe", label: mp.sttGptTranscribe },
    { value: "whisper-large-v3-turbo", label: mp.sttWhisperTurbo },
    { value: "whisper-large-v3", label: mp.sttWhisperV3 },
    { value: "whisper-1", label: mp.sttWhisper1 },
  ];
}

export function formatProviderName(
  provider: AiProvider,
  t: UiMessages
): string {
  switch (provider) {
    case "gemini":
      return "Gemini";
    case "openai":
      return "OpenAI";
    case "claude":
      return "Claude";
    case "custom_openai":
      return t.settings.ai.providerCustom;
  }
}

function parseDictionaryTerms(raw: string): string[] {
  return raw
    .split(/[\r\n]+/)
    .map((s) => s.trim())
    .filter((s) => s.length > 0);
}

function formatDictionaryEntry(word: string, reading: string): string {
  const w = word.trim();
  const r = reading.trim();
  if (!r) return w;
  return `${w}（${r}）`;
}

function normalizeLegacyDraft(ai: AiSettings): AiSettings {
  return {
    ...ai,
    openai_model:
      ai.openai_model === "gpt-4o-mini-audio-preview"
        ? "gpt-audio-mini"
        : ai.openai_model,
    claude_model:
      ai.claude_model === "claude-sonnet-4-5"
        ? "claude-sonnet-5-5"
        : ai.claude_model,
    custom_model:
      ai.custom_model === "qwen2.5:14b" ? "qwen3.5:9b" : ai.custom_model,
    stt_model: ai.stt_model === "whisper-1" ? "gpt-transcribe" : ai.stt_model,
  };
}

export function AiSettingsPanel({
  ai,
  keyStatus,
  t,
  focusVocab = false,
  onConfigUpdated,
  onKeyStatusUpdated,
}: {
  ai: AiSettings;
  keyStatus: AiKeyStatus;
  t: UiMessages;
  focusVocab?: boolean;
  onConfigUpdated: (cfg: AppConfig) => void;
  onKeyStatusUpdated: (status: AiKeyStatus) => void;
}) {
  const uid = useId();
  const [draft, setDraft] = useState<AiSettings>(() =>
    normalizeLegacyDraft(ai)
  );
  const [apiKeyInput, setApiKeyInput] = useState("");
  const [sttKeyInput, setSttKeyInput] = useState("");
  const [dictWordInput, setDictWordInput] = useState("");
  const [dictReadingInput, setDictReadingInput] = useState("");
  const [showMainKey, setShowMainKey] = useState(false);
  const [showSttKey, setShowSttKey] = useState(false);
  const [editingMainKey, setEditingMainKey] = useState(false);
  const [editingSttKey, setEditingSttKey] = useState(false);

  const connFormRef = useRef<HTMLFormElement | null>(null);
  const mainKeyInputRef = useRef<HTMLInputElement | null>(null);
  const mainEditBtnRef = useRef<HTMLButtonElement | null>(null);
  const sttKeyInputRef = useRef<HTMLInputElement | null>(null);
  const sttEditBtnRef = useRef<HTMLButtonElement | null>(null);
  const vocabDetailsRef = useRef<HTMLDetailsElement | null>(null);
  const vocabSummaryRef = useRef<HTMLElement | null>(null);
  const didAutoOpenVocabRef = useRef(false);
  const setVocabDetailsRef = (el: HTMLDetailsElement | null) => {
    vocabDetailsRef.current = el;
    if (el && focusVocab && !didAutoOpenVocabRef.current) {
      didAutoOpenVocabRef.current = true;
      el.open = true;
    }
  };

  const [savingKey, setSavingKey] = useState(false);
  const [savingConn, setSavingConn] = useState(false);
  const [testingConn, setTestingConn] = useState(false);

  const [customUrlInvalid, setCustomUrlInvalid] = useState(false);
  const [sttUrlInvalid, setSttUrlInvalid] = useState(false);
  const [forceCustomMainModel, setForceCustomMainModel] = useState(false);
  const [forceCustomSttModel, setForceCustomSttModel] = useState(false);

  const [banner, setBanner] = useState<{ ok: boolean; text: string } | null>(
    null
  );

  useEffect(() => {
    setDraft(normalizeLegacyDraft(ai));
  }, [ai]);

  useEffect(() => {
    if (!focusVocab) {
      didAutoOpenVocabRef.current = false;
      return;
    }
    const details = vocabDetailsRef.current;
    if (!details) return;
    if (!details.open) {
      details.open = true;
    }
    window.requestAnimationFrame(() => {
      details.scrollIntoView({ block: "nearest" });
      vocabSummaryRef.current?.focus({ preventScroll: true });
    });
  }, [focusVocab]);

  const activeSlot = slotForProvider(draft.provider);
  const activeKeySaved = hasKeyForProvider(keyStatus, draft.provider);
  const needsSttSection =
    draft.provider === "claude" ||
    (draft.provider === "custom_openai" && !draft.custom_supports_audio_input);

  const persistAiSettings = async (next: AiSettings, toastText?: string) => {
    setDraft(next);
    setSavingConn(true);
    try {
      const updated = await invoke<AppConfig>("update_ai_settings", {
        settings: next,
      });
      onConfigUpdated(updated);
      if (toastText) {
        setBanner({ ok: true, text: toastText });
      }
    } catch (err) {
      setBanner({ ok: false, text: String(err) });
    } finally {
      setSavingConn(false);
    }
  };

  const handleProviderChange = (nextProvider: AiProvider) => {
    setApiKeyInput("");
    setShowMainKey(false);
    setEditingMainKey(false);
    setForceCustomMainModel(false);
    setBanner(null);
    const next = { ...draft, provider: nextProvider };
    void persistAiSettings(next);
  };

  const handleStartEditMainKey = () => {
    setApiKeyInput("");
    setShowMainKey(false);
    setEditingMainKey(true);
    requestAnimationFrame(() => {
      mainKeyInputRef.current?.focus();
    });
  };

  const handleCancelEditMainKey = () => {
    setApiKeyInput("");
    setShowMainKey(false);
    setEditingMainKey(false);
    requestAnimationFrame(() => {
      mainEditBtnRef.current?.focus();
    });
  };

  const handleStartEditSttKey = () => {
    setSttKeyInput("");
    setShowSttKey(false);
    setEditingSttKey(true);
    requestAnimationFrame(() => {
      sttKeyInputRef.current?.focus();
    });
  };

  const handleCancelEditSttKey = () => {
    setSttKeyInput("");
    setShowSttKey(false);
    setEditingSttKey(false);
    requestAnimationFrame(() => {
      sttEditBtnRef.current?.focus();
    });
  };

  const handleSaveMainKey = async () => {
    const trimmed = apiKeyInput.trim();
    if (!trimmed) return;
    setSavingKey(true);
    setBanner(null);
    try {
      const nextStatus = await invoke<AiKeyStatus>("set_ai_secret", {
        slot: activeSlot,
        value: trimmed,
      });
      onKeyStatusUpdated(nextStatus);
      setApiKeyInput("");
      setShowMainKey(false);
      setEditingMainKey(false);
      // Automatically turn on AI Assist when saving a key for the first time
      if (!draft.enabled) {
        const enabledDraft = { ...draft, enabled: true };
        await persistAiSettings(enabledDraft, t.settings.ai.keySavedToast);
      } else {
        setBanner({ ok: true, text: t.settings.ai.keySavedToast });
      }
      requestAnimationFrame(() => {
        mainEditBtnRef.current?.focus();
      });
    } catch (err) {
      setBanner({ ok: false, text: String(err) });
    } finally {
      setSavingKey(false);
    }
  };

  const handleClearKey = async (slot: SecretSlot) => {
    setSavingKey(true);
    setBanner(null);
    try {
      const nextStatus = await invoke<AiKeyStatus>("set_ai_secret", {
        slot,
        value: null,
      });
      onKeyStatusUpdated(nextStatus);
      if (slot === "stt") {
        setEditingSttKey(false);
        requestAnimationFrame(() => {
          sttKeyInputRef.current?.focus();
        });
      } else {
        setEditingMainKey(false);
        requestAnimationFrame(() => {
          mainKeyInputRef.current?.focus();
        });
      }
    } catch (err) {
      setBanner({ ok: false, text: String(err) });
    } finally {
      setSavingKey(false);
    }
  };

  const handleSaveSttKey = async () => {
    const trimmed = sttKeyInput.trim();
    if (!trimmed) return;
    setSavingKey(true);
    setBanner(null);
    try {
      const nextStatus = await invoke<AiKeyStatus>("set_ai_secret", {
        slot: "stt" as SecretSlot,
        value: trimmed,
      });
      onKeyStatusUpdated(nextStatus);
      setSttKeyInput("");
      setShowSttKey(false);
      setEditingSttKey(false);
      setBanner({ ok: true, text: t.settings.ai.keySavedToast });
      requestAnimationFrame(() => {
        sttEditBtnRef.current?.focus();
      });
    } catch (err) {
      setBanner({ ok: false, text: String(err) });
    } finally {
      setSavingKey(false);
    }
  };

  const handleBlurCommitInput = (e: ReactKeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter") {
      e.preventDefault();
      if (e.nativeEvent.isComposing || e.keyCode === 229) {
        return;
      }
      e.currentTarget.blur();
    }
  };

  const handleTestConnection = async () => {
    if (connFormRef.current && !connFormRef.current.checkValidity()) {
      const firstInvalid =
        connFormRef.current.querySelector<HTMLElement>(":invalid");
      firstInvalid?.focus();
      return;
    }
    setTestingConn(true);
    setBanner(null);
    try {
      if (apiKeyInput.trim()) {
        const nextStatus = await invoke<AiKeyStatus>("set_ai_secret", {
          slot: activeSlot,
          value: apiKeyInput.trim(),
        });
        onKeyStatusUpdated(nextStatus);
        setApiKeyInput("");
        setShowMainKey(false);
        setEditingMainKey(false);
      }
      if (sttKeyInput.trim()) {
        const nextStatus = await invoke<AiKeyStatus>("set_ai_secret", {
          slot: "stt" as SecretSlot,
          value: sttKeyInput.trim(),
        });
        onKeyStatusUpdated(nextStatus);
        setSttKeyInput("");
        setShowSttKey(false);
        setEditingSttKey(false);
      }
      const nextDraft = !draft.enabled ? { ...draft, enabled: true } : draft;
      const updated = await invoke<AppConfig>("update_ai_settings", {
        settings: nextDraft,
      });
      setDraft(updated.ai);
      onConfigUpdated(updated);

      const res = await invoke<AiConnectionTestResult>("test_ai_connection");
      setBanner({ ok: res.ok, text: res.message });
    } catch (err) {
      setBanner({ ok: false, text: String(err) });
    } finally {
      setTestingConn(false);
    }
  };

  const syncUrlValidity = (
    el: HTMLInputElement,
    setter: (invalid: boolean) => void
  ) => {
    setter(el.matches(":user-invalid"));
  };

  const activeModelValue =
    draft.provider === "gemini"
      ? draft.gemini_model
      : draft.provider === "openai"
      ? draft.openai_model
      : draft.provider === "claude"
      ? draft.claude_model
      : draft.custom_model;

  const updateActiveModel = (val: string, persist = false) => {
    const next =
      draft.provider === "gemini"
        ? { ...draft, gemini_model: val }
        : draft.provider === "openai"
        ? { ...draft, openai_model: val }
        : draft.provider === "claude"
        ? { ...draft, claude_model: val }
        : { ...draft, custom_model: val };
    setDraft(next);
    if (persist) {
      void persistAiSettings(next);
    }
  };

  const mainModelPresets = getMainModelPresets(draft.provider, t);
  const matchedMainPreset = mainModelPresets.find(
    (p) => p.value === activeModelValue
  );
  const showCustomMainModelInput =
    forceCustomMainModel || !matchedMainPreset;
  const mainSelectValue = showCustomMainModelInput
    ? CUSTOM_MODEL_SENTINEL
    : activeModelValue;

  const sttModelPresets = getSttModelPresets(t);
  const matchedSttPreset = sttModelPresets.find(
    (p) => p.value === draft.stt_model
  );
  const showCustomSttModelInput = forceCustomSttModel || !matchedSttPreset;
  const sttSelectValue = showCustomSttModelInput
    ? CUSTOM_MODEL_SENTINEL
    : draft.stt_model;

  const dictWordRef = useRef<HTMLInputElement | null>(null);
  const dictTerms = parseDictionaryTerms(draft.dictionary_terms);

  const handleAddDictTerm = (e: FormEvent<HTMLFormElement>) => {
    e.preventDefault();
    const word = dictWordInput.trim();
    if (!word) return;
    const entry = formatDictionaryEntry(word, dictReadingInput);
    const merged = dictTerms.includes(entry)
      ? dictTerms
      : [...dictTerms, entry];
    setDictWordInput("");
    setDictReadingInput("");
    const next = { ...draft, dictionary_terms: merged.join("\n") };
    void persistAiSettings(next);
    dictWordRef.current?.focus({ preventScroll: true });
  };

  const handleDictKeyDown = (e: ReactKeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter") {
      e.preventDefault();
      if (e.nativeEvent.isComposing || e.keyCode === 229) {
        return;
      }
      e.currentTarget.form?.requestSubmit();
    }
  };

  const handleRemoveDictTerm = (targetTerm: string) => {
    const filtered = dictTerms.filter((item) => item !== targetTerm);
    const next = { ...draft, dictionary_terms: filtered.join("\n") };
    void persistAiSettings(next);
  };

  const enableSwitchId = `${uid}-ai-enable`;
  const enableHintId = `${uid}-ai-enable-hint`;
  const formHeadingId = `${uid}-ai-conn-heading`;
  const behaviorHeadingId = `${uid}-ai-behavior-heading`;
  const keyInputId = `${uid}-ai-key`;
  const modelSelectId = `${uid}-ai-model-select`;
  const modelHintId = `${uid}-ai-model-hint`;
  const modelInputId = `${uid}-ai-model`;
  const customUrlId = `${uid}-custom-url`;
  const customUrlHintId = `${uid}-custom-url-hint`;
  const customUrlErrId = `${uid}-custom-url-err`;
  const customAudioId = `${uid}-custom-audio`;
  const customAudioHintId = `${uid}-custom-audio-hint`;
  const sttUrlId = `${uid}-stt-url`;
  const sttUrlHintId = `${uid}-stt-url-hint`;
  const sttUrlErrId = `${uid}-stt-url-err`;
  const sttModelSelectId = `${uid}-stt-model-select`;
  const sttModelId = `${uid}-stt-model`;
  const sttKeyId = `${uid}-stt-key`;
  const autoPasteId = `${uid}-auto-paste`;
  const autoPasteHintId = `${uid}-auto-paste-hint`;
  const muteVirtId = `${uid}-mute-virt`;
  const muteVirtHintId = `${uid}-mute-virt-hint`;
  const floatCardId = `${uid}-float-card`;
  const floatCardHintId = `${uid}-float-card-hint`;
  const dictGroupHeadingId = `${uid}-dict-heading`;
  const dictWordId = `${uid}-dict-word`;
  const dictReadingId = `${uid}-dict-reading`;
  const dictHintId = `${uid}-dict-hint`;
  const promptInputId = `${uid}-custom-prompt`;
  const promptHintId = `${uid}-prompt-hint`;

  return (
    <div className="settings-dialog-body ai-settings-body">
      {/* 1. Master Enable Switch */}
      <div className="settings-group-card">
        <div className="settings-cell settings-cell-toggle">
          <div className="settings-toggle-copy">
            <label htmlFor={enableSwitchId} className="settings-toggle-title">
              {t.settings.ai.enableTitle}
            </label>
            <span id={enableHintId} className="field-hint">
              {t.settings.ai.enableHint}
            </span>
          </div>
          <input
            id={enableSwitchId}
            name="ai_enabled"
            type="checkbox"
            role={supportsNativeSwitch ? undefined : "switch"}
            className="nc-toggle compact"
            checked={draft.enabled}
            aria-describedby={enableHintId}
            onChange={(e) => {
              const next = { ...draft, enabled: e.currentTarget.checked };
              void persistAiSettings(next);
            }}
            {...({ switch: "" } as Record<string, string>)}
          />
        </div>
      </div>

      {/* 2. Connection Group Card */}
      <form
        ref={connFormRef}
        className="settings-section ai-conn-form"
        aria-labelledby={formHeadingId}
        onSubmit={(e) => e.preventDefault()}
      >
        <h3 id={formHeadingId} className="settings-section-heading">
          {t.settings.ai.providerGroup}
        </h3>

        <div className="settings-group-card">
          {/* Cell 1: Provider Segmented Control */}
          <div className="settings-cell settings-cell-stack">
            <fieldset className="segmented-fieldset settings-cell-fieldset">
              <legend className="fieldset-legend settings-cell-legend">
                {t.settings.ai.providerLegend}
              </legend>
              <div className="segmented-grid ai-provider-grid">
                {(
                  [
                    ["gemini", t.settings.ai.providerGemini],
                    ["openai", t.settings.ai.providerOpenAi],
                    ["claude", t.settings.ai.providerClaude],
                    ["custom_openai", t.settings.ai.providerCustom],
                  ] as const
                ).map(([prov, label]) => {
                  const radioId = `${uid}-prov-${prov}`;
                  return (
                    <label
                      key={prov}
                      htmlFor={radioId}
                      className={`seg-option ${
                        draft.provider === prov ? "is-selected" : ""
                      }`}
                    >
                      <input
                        id={radioId}
                        type="radio"
                        name="ai_provider"
                        className="visually-hidden"
                        checked={draft.provider === prov}
                        onChange={() => handleProviderChange(prov)}
                      />
                      <span>{label}</span>
                    </label>
                  );
                })}
              </div>
            </fieldset>
          </div>

          {/* Cell 2: Base URL (if custom) + API Key + Privacy Note */}
          <div className="settings-cell settings-cell-stack">
            {draft.provider === "custom_openai" && (
              <div className="field">
                <label htmlFor={customUrlId} className="field-label">
                  {t.settings.ai.customUrlLabel}
                </label>
                <span id={customUrlHintId} className="field-hint">
                  {t.settings.ai.customUrlHint}
                </span>
                <input
                  id={customUrlId}
                  name="custom_base_url"
                  type="url"
                  required
                  className="text-input"
                  value={draft.custom_base_url}
                  autoCorrect="off"
                  autoCapitalize="none"
                  spellCheck={false}
                  aria-invalid={customUrlInvalid ? "true" : "false"}
                  aria-describedby={
                    customUrlInvalid
                      ? `${customUrlHintId} ${customUrlErrId}`
                      : customUrlHintId
                  }
                  onChange={(e) => {
                    setDraft({ ...draft, custom_base_url: e.target.value });
                    syncUrlValidity(e.currentTarget, setCustomUrlInvalid);
                  }}
                  onKeyDown={handleBlurCommitInput}
                  onBlur={(e) => {
                    syncUrlValidity(e.currentTarget, setCustomUrlInvalid);
                    if (
                      e.currentTarget.checkValidity() &&
                      draft.custom_base_url !== ai.custom_base_url
                    ) {
                      void persistAiSettings(draft);
                    }
                  }}
                  onInvalid={() => setCustomUrlInvalid(true)}
                />
                <div id={customUrlErrId} className="field-error-msg">
                  <TriangleAlert size={12} aria-hidden="true" />
                  <span>{t.settings.ai.customUrlInvalid}</span>
                </div>
              </div>
            )}

            {/* API Key Status Row (Saved) or Input Row (Unset / Editing) */}
            <div className="field ai-key-field">
              {activeKeySaved && !editingMainKey ? (
                <span className="field-label">
                  {draft.provider === "custom_openai"
                    ? t.settings.ai.apiKeyOptionalLabel
                    : t.settings.ai.apiKeyLabel}
                </span>
              ) : (
                <label htmlFor={keyInputId} className="field-label">
                  {draft.provider === "custom_openai"
                    ? t.settings.ai.apiKeyOptionalLabel
                    : t.settings.ai.apiKeyLabel}
                </label>
              )}
              {activeKeySaved && !editingMainKey ? (
                <div className="ai-key-status-row">
                  <div className="voice-enroll-status">
                    <CheckCircle2
                      size={13}
                      className="voice-enroll-check"
                      aria-hidden="true"
                    />
                    <span className="ai-key-status-text">
                      {t.settings.ai.keyConfiguredStatus}
                    </span>
                  </div>
                  <div className="ai-key-status-actions">
                    <button
                      ref={mainEditBtnRef}
                      type="button"
                      className="shortcut-record-btn"
                      disabled={savingKey}
                      onClick={handleStartEditMainKey}
                    >
                      <span>{t.settings.ai.changeKeyBtn}</span>
                      <span className="visually-hidden">
                        {" "}
                        ({t.settings.ai.apiKeyLabel})
                      </span>
                    </button>
                    <button
                      type="button"
                      className="shortcut-record-btn ai-key-subbtn"
                      disabled={savingKey}
                      onClick={() => void handleClearKey(activeSlot)}
                    >
                      <span>{t.settings.ai.clearKeyBtn}</span>
                      <span className="visually-hidden">
                        {" "}
                        ({t.settings.ai.apiKeyLabel})
                      </span>
                    </button>
                  </div>
                </div>
              ) : (
                <div className="ai-secret-row">
                  <div className="ai-secret-input-wrap">
                    <input
                      ref={mainKeyInputRef}
                      id={keyInputId}
                      name="api_key"
                      type={showMainKey ? "text" : "password"}
                      className={`text-input ${
                        apiKeyInput.trim() ? "has-trailing-btn" : ""
                      }`}
                      value={apiKeyInput}
                      placeholder={
                        activeKeySaved && editingMainKey
                          ? t.settings.ai.keyReplacePlaceholder
                          : t.settings.ai.keyEmptyPlaceholder
                      }
                      autoComplete="off"
                      autoCorrect="off"
                      autoCapitalize="none"
                      spellCheck={false}
                      onChange={(e) => setApiKeyInput(e.target.value)}
                      onKeyDown={(e) => {
                        if (
                          activeKeySaved &&
                          editingMainKey &&
                          (e.key === "Escape" || e.code === "Escape")
                        ) {
                          e.preventDefault();
                          e.stopPropagation();
                          handleCancelEditMainKey();
                          return;
                        }
                        if (e.key === "Enter") {
                          e.preventDefault();
                          if (e.nativeEvent.isComposing || e.keyCode === 229) {
                            return;
                          }
                          if (apiKeyInput.trim()) {
                            void handleSaveMainKey();
                          }
                        }
                      }}
                    />
                    {apiKeyInput.trim().length > 0 && (
                      <button
                        type="button"
                        className="icon-btn ai-eye-btn"
                        aria-pressed={showMainKey}
                        aria-label={
                          showMainKey
                            ? t.settings.ai.hideKeyAria
                            : t.settings.ai.showKeyAria
                        }
                        onClick={() => setShowMainKey((v) => !v)}
                      >
                        {showMainKey ? (
                          <EyeOff size={13} aria-hidden="true" />
                        ) : (
                          <Eye size={13} aria-hidden="true" />
                        )}
                      </button>
                    )}
                  </div>

                  <button
                    type="button"
                    className="shortcut-record-btn ai-save-key-primary"
                    disabled={!apiKeyInput.trim() || savingKey}
                    onClick={() => void handleSaveMainKey()}
                  >
                    <span>{t.settings.ai.saveKeyBtn}</span>
                    <span className="visually-hidden">
                      {" "}
                      ({t.settings.ai.apiKeyLabel})
                    </span>
                  </button>
                  {activeKeySaved && editingMainKey && (
                    <button
                      type="button"
                      className="shortcut-record-btn ai-key-subbtn"
                      disabled={savingKey}
                      onClick={handleCancelEditMainKey}
                    >
                      <span>{t.settings.ai.cancelEditKeyBtn}</span>
                    </button>
                  )}
                </div>
              )}
            </div>

            <p className="field-hint ai-privacy-note">
              {t.settings.ai.privacyNote}
            </p>
          </div>

          {/* Cell 3: Model Selector + Optional Custom ID Input */}
          <div className="settings-cell settings-cell-stack">
            <div className="field">
              <label htmlFor={modelSelectId} className="field-label">
                {t.settings.ai.modelLabel}
              </label>
              <select
                id={modelSelectId}
                name="model_preset"
                className="brand-select"
                value={mainSelectValue}
                aria-describedby={
                  matchedMainPreset?.hint && !showCustomMainModelInput
                    ? modelHintId
                    : undefined
                }
                onChange={(e) => {
                  const chosen = e.target.value;
                  if (chosen === CUSTOM_MODEL_SENTINEL) {
                    setForceCustomMainModel(true);
                  } else {
                    setForceCustomMainModel(false);
                    updateActiveModel(chosen, true);
                  }
                }}
              >
                <button type="button">
                  {createElement("selectedcontent")}
                </button>
                {mainModelPresets.map((p) => (
                  <option key={p.value} value={p.value}>
                    {p.label}
                  </option>
                ))}
                <option value={CUSTOM_MODEL_SENTINEL}>
                  {t.settings.ai.modelCustomOption}
                </option>
              </select>
              {matchedMainPreset?.hint && !showCustomMainModelInput && (
                <span id={modelHintId} className="field-hint ai-model-hint">
                  {matchedMainPreset.hint}
                </span>
              )}
              {showCustomMainModelInput && (
                <div className="ai-custom-model-box">
                  <label htmlFor={modelInputId} className="field-label">
                    {t.settings.ai.customModelInputLabel}
                  </label>
                  <input
                    id={modelInputId}
                    name="model_name"
                    type="text"
                    required
                    className="text-input"
                    value={activeModelValue}
                    placeholder={t.settings.ai.customModelPlaceholder}
                    autoCorrect="off"
                    autoCapitalize="none"
                    spellCheck={false}
                    onChange={(e) => updateActiveModel(e.target.value, false)}
                    onKeyDown={handleBlurCommitInput}
                    onBlur={() => {
                      if (activeModelValue.trim()) {
                        void persistAiSettings(draft);
                      }
                    }}
                  />
                </div>
              )}
            </div>
          </div>

          {/* Cell 4 (Conditional): Custom Direct Audio Input Toggle */}
          {draft.provider === "custom_openai" && (
            <div className="settings-cell settings-cell-toggle">
              <div className="settings-toggle-copy">
                <label
                  htmlFor={customAudioId}
                  className="settings-toggle-title"
                >
                  {t.settings.ai.customAudioTitle}
                </label>
                <span id={customAudioHintId} className="field-hint">
                  {t.settings.ai.customAudioHint}
                </span>
              </div>
              <input
                id={customAudioId}
                name="custom_supports_audio_input"
                type="checkbox"
                role={supportsNativeSwitch ? undefined : "switch"}
                className="nc-toggle compact"
                checked={draft.custom_supports_audio_input}
                aria-describedby={customAudioHintId}
                onChange={(e) => {
                  const next = {
                    ...draft,
                    custom_supports_audio_input: e.currentTarget.checked,
                  };
                  void persistAiSettings(next);
                }}
                {...({ switch: "" } as Record<string, string>)}
              />
            </div>
          )}

          {/* Cell 5 (Conditional): Secondary Whisper-Compatible STT Section */}
          {needsSttSection && (
            <div className="settings-cell settings-cell-stack">
              <span className="ai-subbox-heading">
                {t.settings.ai.sttSectionTitle}
              </span>

              <div className="field">
                <label htmlFor={sttUrlId} className="field-label">
                  {t.settings.ai.sttUrlLabel}
                </label>
                <span id={sttUrlHintId} className="field-hint">
                  {t.settings.ai.sttUrlHint}
                </span>
                <input
                  id={sttUrlId}
                  name="stt_base_url"
                  type="url"
                  className="text-input"
                  value={draft.stt_base_url}
                  autoCorrect="off"
                  autoCapitalize="none"
                  spellCheck={false}
                  aria-invalid={sttUrlInvalid ? "true" : "false"}
                  aria-describedby={
                    sttUrlInvalid
                      ? `${sttUrlHintId} ${sttUrlErrId}`
                      : sttUrlHintId
                  }
                  onChange={(e) => {
                    setDraft({ ...draft, stt_base_url: e.target.value });
                    syncUrlValidity(e.currentTarget, setSttUrlInvalid);
                  }}
                  onKeyDown={handleBlurCommitInput}
                  onBlur={(e) => {
                    syncUrlValidity(e.currentTarget, setSttUrlInvalid);
                    if (
                      e.currentTarget.checkValidity() &&
                      draft.stt_base_url !== ai.stt_base_url
                    ) {
                      void persistAiSettings(draft);
                    }
                  }}
                  onInvalid={() => setSttUrlInvalid(true)}
                />
                <div id={sttUrlErrId} className="field-error-msg">
                  <TriangleAlert size={12} aria-hidden="true" />
                  <span>{t.settings.ai.customUrlInvalid}</span>
                </div>
              </div>

              <div className="field">
                <label htmlFor={sttModelSelectId} className="field-label">
                  {t.settings.ai.sttModelLabel}
                </label>
                <select
                  id={sttModelSelectId}
                  name="stt_model_preset"
                  className="brand-select"
                  value={sttSelectValue}
                  onChange={(e) => {
                    const chosen = e.target.value;
                    if (chosen === CUSTOM_MODEL_SENTINEL) {
                      setForceCustomSttModel(true);
                    } else {
                      setForceCustomSttModel(false);
                      const next = { ...draft, stt_model: chosen };
                      void persistAiSettings(next);
                    }
                  }}
                >
                  <button type="button">
                    {createElement("selectedcontent")}
                  </button>
                  {sttModelPresets.map((p) => (
                    <option key={p.value} value={p.value}>
                      {p.label}
                    </option>
                  ))}
                  <option value={CUSTOM_MODEL_SENTINEL}>
                    {t.settings.ai.modelCustomOption}
                  </option>
                </select>
                {showCustomSttModelInput && (
                  <div className="ai-custom-model-box">
                    <label htmlFor={sttModelId} className="field-label">
                      {t.settings.ai.customModelInputLabel}
                    </label>
                    <input
                      id={sttModelId}
                      name="stt_model"
                      type="text"
                      className="text-input"
                      value={draft.stt_model}
                      placeholder={t.settings.ai.customModelPlaceholder}
                      autoCorrect="off"
                      autoCapitalize="none"
                      spellCheck={false}
                      onChange={(e) =>
                        setDraft({ ...draft, stt_model: e.target.value })
                      }
                      onKeyDown={handleBlurCommitInput}
                      onBlur={() => {
                        if (
                          draft.stt_model.trim() &&
                          draft.stt_model !== ai.stt_model
                        ) {
                          void persistAiSettings(draft);
                        }
                      }}
                    />
                  </div>
                )}
              </div>

              <div className="field ai-key-field">
                {keyStatus.stt && !editingSttKey ? (
                  <span className="field-label">
                    {t.settings.ai.sttKeyLabel}
                  </span>
                ) : (
                  <label htmlFor={sttKeyId} className="field-label">
                    {t.settings.ai.sttKeyLabel}
                  </label>
                )}
                {keyStatus.stt && !editingSttKey ? (
                  <div className="ai-key-status-row">
                    <div className="voice-enroll-status">
                      <CheckCircle2
                        size={13}
                        className="voice-enroll-check"
                        aria-hidden="true"
                      />
                      <span className="ai-key-status-text">
                        {t.settings.ai.sttKeyConfiguredStatus}
                      </span>
                    </div>
                    <div className="ai-key-status-actions">
                      <button
                        ref={sttEditBtnRef}
                        type="button"
                        className="shortcut-record-btn"
                        disabled={savingKey}
                        onClick={handleStartEditSttKey}
                      >
                        <span>{t.settings.ai.changeKeyBtn}</span>
                        <span className="visually-hidden">
                          {" "}
                          ({t.settings.ai.sttKeyLabel})
                        </span>
                      </button>
                      <button
                        type="button"
                        className="shortcut-record-btn ai-key-subbtn"
                        disabled={savingKey}
                        onClick={() => void handleClearKey("stt")}
                      >
                        <span>{t.settings.ai.clearKeyBtn}</span>
                        <span className="visually-hidden">
                          {" "}
                          ({t.settings.ai.sttKeyLabel})
                        </span>
                      </button>
                    </div>
                  </div>
                ) : (
                  <div className="ai-secret-row">
                    <div className="ai-secret-input-wrap">
                      <input
                        ref={sttKeyInputRef}
                        id={sttKeyId}
                        name="stt_api_key"
                        type={showSttKey ? "text" : "password"}
                        className={`text-input ${
                          sttKeyInput.trim() ? "has-trailing-btn" : ""
                        }`}
                        value={sttKeyInput}
                        placeholder={
                          keyStatus.stt && editingSttKey
                            ? t.settings.ai.keyReplacePlaceholder
                            : t.settings.ai.keyEmptyPlaceholder
                        }
                        autoComplete="off"
                        autoCorrect="off"
                        autoCapitalize="none"
                        spellCheck={false}
                        onChange={(e) => setSttKeyInput(e.target.value)}
                        onKeyDown={(e) => {
                          if (
                            keyStatus.stt &&
                            editingSttKey &&
                            (e.key === "Escape" || e.code === "Escape")
                          ) {
                            e.preventDefault();
                            e.stopPropagation();
                            handleCancelEditSttKey();
                            return;
                          }
                          if (e.key === "Enter") {
                            e.preventDefault();
                            if (
                              e.nativeEvent.isComposing ||
                              e.keyCode === 229
                            ) {
                              return;
                            }
                            if (sttKeyInput.trim()) {
                              void handleSaveSttKey();
                            }
                          }
                        }}
                      />
                      {sttKeyInput.trim().length > 0 && (
                        <button
                          type="button"
                          className="icon-btn ai-eye-btn"
                          aria-pressed={showSttKey}
                          aria-label={
                            showSttKey
                              ? t.settings.ai.hideKeyAria
                              : t.settings.ai.showKeyAria
                          }
                          onClick={() => setShowSttKey((v) => !v)}
                        >
                          {showSttKey ? (
                            <EyeOff size={13} aria-hidden="true" />
                          ) : (
                            <Eye size={13} aria-hidden="true" />
                          )}
                        </button>
                      )}
                    </div>
                    <button
                      type="button"
                      className="shortcut-record-btn ai-save-key-primary"
                      disabled={!sttKeyInput.trim() || savingKey}
                      onClick={() => void handleSaveSttKey()}
                    >
                      <span>{t.settings.ai.saveKeyBtn}</span>
                      <span className="visually-hidden">
                        {" "}
                        ({t.settings.ai.sttKeyLabel})
                      </span>
                    </button>
                    {keyStatus.stt && editingSttKey && (
                      <button
                        type="button"
                        className="shortcut-record-btn ai-key-subbtn"
                        disabled={savingKey}
                        onClick={handleCancelEditSttKey}
                      >
                        <span>{t.settings.ai.cancelEditKeyBtn}</span>
                      </button>
                    )}
                  </div>
                )}
              </div>
            </div>
          )}

          {/* Cell 6: Connection Test Action + Banner */}
          <div className="settings-cell settings-cell-stack">
            <div className="ai-conn-actions">
              <button
                type="button"
                className="btn"
                disabled={testingConn || savingConn}
                onClick={() => void handleTestConnection()}
              >
                {testingConn ? (
                  <progress
                    className="loading-spinner"
                    aria-label={t.settings.ai.testingBtn}
                  />
                ) : (
                  <PlugZap size={13} aria-hidden="true" />
                )}
                <span>
                  {testingConn
                    ? t.settings.ai.testingBtn
                    : t.settings.ai.testBtn}
                </span>
              </button>
            </div>

            {banner && (
              <div
                className={`ai-conn-banner ${
                  banner.ok ? "success-banner" : "error-banner"
                }`}
                role={banner.ok ? "status" : "alert"}
              >
                {banner.ok ? (
                  <CheckCircle2
                    size={13}
                    className="ai-conn-banner-icon"
                    aria-hidden="true"
                  />
                ) : (
                  <TriangleAlert
                    size={13}
                    className="ai-conn-banner-icon"
                    aria-hidden="true"
                  />
                )}
                <span className="ai-conn-banner-text">{banner.text}</span>
              </div>
            )}
          </div>
        </div>
      </form>

      {/* 3. Behavior Group Card */}
      <section
        className="settings-section"
        aria-labelledby={behaviorHeadingId}
      >
        <h3 id={behaviorHeadingId} className="settings-section-heading">
          {t.settings.ai.behaviorGroup}
        </h3>
        <div className="settings-group-card">
          <div className="settings-cell settings-cell-toggle">
            <div className="settings-toggle-copy">
              <label htmlFor={muteVirtId} className="settings-toggle-title">
                {t.settings.ai.muteVirtTitle}
              </label>
              <span id={muteVirtHintId} className="field-hint">
                {t.settings.ai.muteVirtHint}
              </span>
            </div>
            <input
              id={muteVirtId}
              name="mute_virtual_during_dictation"
              type="checkbox"
              role={supportsNativeSwitch ? undefined : "switch"}
              className="nc-toggle compact"
              checked={draft.mute_virtual_during_dictation}
              aria-describedby={muteVirtHintId}
              onChange={(e) => {
                const next = {
                  ...draft,
                  mute_virtual_during_dictation: e.currentTarget.checked,
                };
                void persistAiSettings(next);
              }}
              {...({ switch: "" } as Record<string, string>)}
            />
          </div>

          <div className="settings-cell settings-cell-toggle">
            <div className="settings-toggle-copy">
              <label htmlFor={autoPasteId} className="settings-toggle-title">
                {t.settings.ai.autoPasteTitle}
              </label>
              <span id={autoPasteHintId} className="field-hint">
                {t.settings.ai.autoPasteHint}
              </span>
            </div>
            <input
              id={autoPasteId}
              name="auto_paste"
              type="checkbox"
              role={supportsNativeSwitch ? undefined : "switch"}
              className="nc-toggle compact"
              checked={draft.auto_paste}
              aria-describedby={autoPasteHintId}
              onChange={(e) => {
                const next = { ...draft, auto_paste: e.currentTarget.checked };
                void persistAiSettings(next);
              }}
              {...({ switch: "" } as Record<string, string>)}
            />
          </div>

          <div className="settings-cell settings-cell-toggle">
            <div className="settings-toggle-copy">
              <label htmlFor={floatCardId} className="settings-toggle-title">
                {t.settings.ai.floatingCardTitle}
              </label>
              <span id={floatCardHintId} className="field-hint">
                {t.settings.ai.floatingCardHint}
              </span>
            </div>
            <input
              id={floatCardId}
              name="floating_card_enabled"
              type="checkbox"
              role={supportsNativeSwitch ? undefined : "switch"}
              className="nc-toggle compact"
              checked={draft.floating_card_enabled}
              aria-describedby={floatCardHintId}
              onChange={(e) => {
                const next = {
                  ...draft,
                  floating_card_enabled: e.currentTarget.checked,
                };
                void persistAiSettings(next);
              }}
              {...({ switch: "" } as Record<string, string>)}
            />
          </div>

          <div className="settings-cell settings-cell-stack">
            <fieldset className="segmented-fieldset settings-cell-fieldset">
              <legend className="fieldset-legend settings-cell-legend">
                {t.settings.ai.replayLegend}
              </legend>
              <div className="segmented-grid">
                {(
                  [
                    [0, t.settings.ai.replayOff],
                    [1, t.settings.ai.replay1Min],
                    [3, t.settings.ai.replay3Min],
                  ] as const
                ).map(([mins, label]) => {
                  const rId = `${uid}-replay-${mins}`;
                  return (
                    <label
                      key={mins}
                      htmlFor={rId}
                      className={`seg-option ${
                        draft.replay_buffer_minutes === mins
                          ? "is-selected"
                          : ""
                      }`}
                    >
                      <input
                        id={rId}
                        type="radio"
                        name="replay_buffer_minutes"
                        className="visually-hidden"
                        checked={draft.replay_buffer_minutes === mins}
                        onChange={() => {
                          const next = {
                            ...draft,
                            replay_buffer_minutes: mins,
                          };
                          void persistAiSettings(next);
                        }}
                      />
                      <span>{label}</span>
                    </label>
                  );
                })}
              </div>
            </fieldset>
          </div>
        </div>
      </section>

      {/* 4. Custom Vocabulary & Instructions (Collapsed by Default) */}
      <section
        className="settings-section"
        aria-label={t.settings.ai.vocabSectionTitle}
      >
        <details
          ref={setVocabDetailsRef}
          className="settings-group-card settings-disclosure-card"
        >
          <summary
            ref={vocabSummaryRef}
            className="settings-disclosure-summary"
          >
            <span className="settings-disclosure-title">
              {t.settings.ai.vocabSectionTitle}
            </span>
            <span className="settings-count-pill">
              {t.settings.ai.vocabCountBadge(dictTerms.length)}
            </span>
          </summary>

          <div className="settings-disclosure-body">
            <div className="settings-cell settings-cell-stack">
              <span
                id={dictGroupHeadingId}
                className="settings-toggle-title ai-field-heading"
              >
                {t.settings.ai.dictLabel}
              </span>
              <span id={dictHintId} className="field-hint">
                {t.settings.ai.dictHint}
              </span>
              <form
                className="ai-dict-grid-form"
                aria-labelledby={dictGroupHeadingId}
                aria-describedby={dictHintId}
                onSubmit={handleAddDictTerm}
              >
                <div className="ai-dict-col">
                  <label htmlFor={dictWordId} className="field-label">
                    {t.settings.ai.dictWordLabel}
                  </label>
                  <input
                    ref={dictWordRef}
                    id={dictWordId}
                    name="dict_word"
                    type="text"
                    className="text-input"
                    value={dictWordInput}
                    placeholder={t.settings.ai.dictWordPlaceholder}
                    enterKeyHint="done"
                    onChange={(e) => setDictWordInput(e.target.value)}
                    onKeyDown={handleDictKeyDown}
                  />
                </div>
                <div className="ai-dict-col">
                  <label htmlFor={dictReadingId} className="field-label">
                    {t.settings.ai.dictReadingLabel}
                  </label>
                  <input
                    id={dictReadingId}
                    name="dict_reading"
                    type="text"
                    className="text-input"
                    value={dictReadingInput}
                    placeholder={t.settings.ai.dictReadingPlaceholder}
                    enterKeyHint="done"
                    onChange={(e) => setDictReadingInput(e.target.value)}
                    onKeyDown={handleDictKeyDown}
                  />
                </div>
                <button
                  type="submit"
                  className="shortcut-record-btn ai-dict-submit-btn"
                  disabled={!dictWordInput.trim()}
                >
                  <Plus size={12} aria-hidden="true" />
                  <span>{t.settings.ai.dictAddBtn}</span>
                </button>
              </form>

              {dictTerms.length > 0 ? (
                <ul role="list" className="ai-dict-tag-list">
                  {dictTerms.map((term) => (
                    <li key={term} className="ai-dict-tag">
                      <span className="ai-dict-tag-text">{term}</span>
                      <button
                        type="button"
                        className="ai-dict-tag-remove"
                        aria-label={t.settings.ai.dictRemoveAria(term)}
                        onClick={() => handleRemoveDictTerm(term)}
                      >
                        <X size={11} aria-hidden="true" />
                      </button>
                    </li>
                  ))}
                </ul>
              ) : (
                <span className="field-hint ai-dict-empty">
                  {t.settings.ai.dictEmptyHint}
                </span>
              )}
            </div>

            <div className="settings-cell settings-cell-stack">
              <label
                htmlFor={promptInputId}
                className="settings-toggle-title ai-field-heading"
              >
                {t.settings.ai.customPromptLabel}
              </label>
              <span id={promptHintId} className="field-hint">
                {t.settings.ai.customPromptHint}
              </span>
              <textarea
                id={promptInputId}
                name="custom_prompt"
                rows={2}
                className="text-input ai-textarea"
                value={draft.custom_prompt}
                placeholder={t.settings.ai.customPromptPlaceholder}
                aria-describedby={promptHintId}
                onChange={(e) =>
                  setDraft({ ...draft, custom_prompt: e.target.value })
                }
                onBlur={() => {
                  if (draft.custom_prompt !== ai.custom_prompt) {
                    void persistAiSettings(draft);
                  }
                }}
              />
            </div>
          </div>
        </details>
      </section>
    </div>
  );
}
