import type { Locale } from "./types";

export function detectBrowserLocale(): Locale {
  if (typeof navigator !== "undefined") {
    const primary = (navigator.language || "").trim().toLowerCase();
    if (primary === "ja" || primary.startsWith("ja-") || primary.startsWith("ja_")) {
      return "ja";
    }
  }
  return "en";
}

export interface UiMessages {
  docTitle: string;
  topbar: {
    switchToLight: string;
    switchToDark: string;
    rescanDevices: string;
    openSettings: string;
    openSettingsWithUpdate: string;
    minimizeWindow: string;
    closeWindow: string;
  };
  tabs: {
    ariaLabel: string;
    audioTab: string;
    aiTab: string;
  };
  banners: {
    waitingMicPrefix: string;
    waitingNamedMic: (name: string) => string;
    waitingAnyMic: string;
    reconnectingStream: string;
  };
  hero: {
    title: string;
    stateOn: string;
    stateBypass: string;
    micMutedLabel: string;
    micLiveLabel: string;
    unmuteBtn: string;
    muteBtn: string;
    meterInputRaw: string;
    meterMutedSilence: string;
    meterDenoised: string;
    meterBypassRaw: string;
    meterMutedAria: string;
    clipTooltip: string;
  };
  routing: {
    sectionTitle: string;
    statusVirtualActive: string;
    statusStandaloneTest: string;
    inputMicLabel: string;
    defaultMicOption: string;
    disconnectedSuffix: string;
    virtualOutLabel: string;
    noVirtualOutOption: string;
    recommendedVirtualPrefix: string;
    driverMissingTitle: string;
    driverSpinnerAria: string;
    driverInstallingBtn: string;
    driverInstallMacBtn: string;
    driverInstallWinBtn: string;
  };
  tuning: {
    sectionTitle: string;
    aiModelLegend: string;
    modelStandard: string;
    modelLowLatency: string;
    presetLegend: string;
    presetNatural: string;
    presetBalanced: string;
    presetMax: string;
    attenLabel: string;
    attenUnlimited: string;
    inputGainLabel: string;
    hpfTitle: string;
    hpfHint: string;
    agcTitle: string;
    agcHint: string;
    aecTitle: string;
    aecHint: string;
    aecPausedInTest: string;
    aecActiveWithErle: (erleDb: string) => string;
    aecActive: string;
    aecStandby: string;
    aecSpeakerLabel: string;
    aecDefaultSpeakerOption: string;
    aecMacPermissionHint: string;
    vadTitle: string;
    vadStandby: string;
    vadSpeaking: string;
    vadMuted: string;
    vadSliderLabel: string;
    vadSliderHint: string;
    voiceGateTitle: string;
    voiceGateHint: string;
    voiceGateLearningPct: (pct: number) => string;
    voiceGateLearning: string;
    voiceGateBlocking: string;
    voiceEnrolledStatus: string;
    voiceRelearnBtn: string;
    voiceAutoLearnPrompt: string;
    voiceAutoLearnHint: string;
    voiceStrictnessLabel: string;
    voiceStrictnessRelaxed: (pct: number) => string;
    voiceStrictnessBalanced: (pct: number) => string;
    voiceStrictnessStrict: (pct: number) => string;
    voiceStrictnessHint: string;
    resetDefaultsBtn: string;
    alreadyDefaultBtn: string;
  };
  micTest: {
    sectionTitle: string;
    testingBadge: string;
    stopAria: string;
    startAria: string;
    meterLabel: string;
    stoppedAria: string;
    modeLegend: string;
    modeDenoised: string;
    modeRaw: string;
    volumeLabel: string;
    speakerLabel: string;
    defaultSpeakerOption: string;
    aiDiag: {
      heading: string;
      hint: string;
      startBtn: string;
      cancelBtn: string;
      recordingPrompt: string;
      recordingHint: string;
      analyzingPrompt: string;
      nativeAudioBadge: string;
      telemetryBadge: string;
      optimalStatus: string;
      recommendedLabel: string;
      applyBtn: string;
      appliedBtn: string;
      gainDiffTag: (cur: string, next: string) => string;
      attenDiffTag: (cur: string, next: string) => string;
      hpfDiffTag: (cur: boolean, next: boolean) => string;
      agcDiffTag: (cur: boolean, next: boolean) => string;
      vadDiffTag: (
        curOn: boolean,
        curDb: string,
        nextOn: boolean,
        nextDb: string
      ) => string;
    };
  };
  footer: {
    closeRunsInBackground: string;
    quitBtn: string;
  };
  settings: {
    title: string;
    closeAria: string;
    generalGroup: string;
    languageLegend: string;
    languageAuto: string;
    autostartTitle: string;
    shortcutsGroup: string;
    unassigned: string;
    shortcutToggleNc: string;
    shortcutToggleMute: string;
    shortcutToggleDictation: string;
    shortcutCancelDictation: string;
    shortcutSummarizeReplay: string;
    recordingPrompt: string;
    recordBtn: string;
    recordNcContext: string;
    recordMuteContext: string;
    recordDictationContext: string;
    recordCancelDictContext: string;
    recordSummarizeReplayContext: string;
    clearNcAria: string;
    clearMuteAria: string;
    clearDictationAria: string;
    clearCancelDictAria: string;
    clearSummarizeReplayAria: string;
    shortcutSoundTitle: string;
    shortcutSoundHint: (isMac: boolean) => string;
    diagnosticsGroup: string;
    diagPipelineStatus: string;
    diagStateRunning: string;
    diagStateWaiting: string;
    diagStateReconnecting: string;
    diagStateStopped: string;
    diagClockSync: string;
    diagReconnects: string;
    diagReconnectValue: (count: number) => string;
    diagSampleRate: string;
    diagInputDrops: string;
    diagOutputUnderruns: string;
    diagCopiedBtn: string;
    diagCopyBtn: string;
    updatesGroup: string;
    updateChecking: string;
    updateAvailable: (version: string, isPortable: boolean) => string;
    updateUpToDate: string;
    updateCheckPrompt: string;
    updateCheckingSpinnerAria: string;
    updateCheckBtn: string;
    updateInstallingProgress: string;
    updateDownloadingProgress: string;
    updatePortableHint: string;
    openReleasesBtn: string;
    updateApplyingBtn: string;
    updateNowBtn: (version: string) => string;
    whatsNewHeading: (version: string) => string;
    releaseNotesBtn: string;
    githubReleasesBtn: string;
    openGithubReleasesAria: string;
    releaseNotesTitle: string;
    backToSettingsAria: string;
    badgeAvailable: string;
    badgeCurrent: string;
    ai: {
      entryTitle: string;
      statusOff: string;
      statusReady: (provider: string) => string;
      statusNeedsKey: (provider: string) => string;
      openBtn: string;
      subscreenTitle: string;
      enableTitle: string;
      enableHint: string;
      providerGroup: string;
      providerLegend: string;
      providerGemini: string;
      providerOpenAi: string;
      providerClaude: string;
      providerCustom: string;
      apiKeyLabel: string;
      apiKeyOptionalLabel: string;
      keyConfiguredStatus: string;
      sttKeyConfiguredStatus: string;
      keyReplacePlaceholder: string;
      keyEmptyPlaceholder: string;
      showKeyAria: string;
      hideKeyAria: string;
      saveKeyBtn: string;
      changeKeyBtn: string;
      cancelEditKeyBtn: string;
      keySavedToast: string;
      clearKeyBtn: string;
      modelLabel: string;
      customModelInputLabel: string;
      customModelPlaceholder: string;
      modelCustomOption: string;
      modelPresets: {
        geminiHydrogen: string;
        geminiHydrogenHint: string;
        gemini35FlashLite: string;
        gemini35FlashLiteHint: string;
        geminiNeon: string;
        geminiNeonHint: string;
        geminiCarbon: string;
        geminiCarbonHint: string;
        openaiMiniAudio: string;
        openaiMiniAudioHint: string;
        openaiAudio: string;
        openaiAudioHint: string;
        openaiLuna: string;
        openaiLunaHint: string;
        openaiTerra: string;
        openaiTerraHint: string;
        openaiSol: string;
        openaiSolHint: string;
        openaiAstra: string;
        openaiAstraHint: string;
        claudeSonnet: string;
        claudeSonnetHint: string;
        claudeHaiku: string;
        claudeHaikuHint: string;
        claudeOpus: string;
        claudeOpusHint: string;
        claudeFable: string;
        claudeFableHint: string;
        customQwen9b: string;
        customGemma12b: string;
        customQwen35b: string;
        customLlama4: string;
        sttGptTranscribe: string;
        sttWhisperTurbo: string;
        sttWhisperV3: string;
        sttWhisper1: string;
      };
      customUrlLabel: string;
      customUrlHint: string;
      customUrlInvalid: string;
      customAudioTitle: string;
      customAudioHint: string;
      sttSectionTitle: string;
      sttUrlLabel: string;
      sttUrlHint: string;
      sttModelLabel: string;
      sttKeyLabel: string;
      saveConnectionBtn: string;
      savedConnectionToast: string;
      testBtn: string;
      testingBtn: string;
      behaviorGroup: string;
      autoPasteTitle: string;
      autoPasteHint: string;
      muteVirtTitle: string;
      muteVirtHint: string;
      floatingCardTitle: string;
      floatingCardHint: string;
      replayLegend: string;
      replayOff: string;
      replay1Min: string;
      replay3Min: string;
      dictLabel: string;
      dictHint: string;
      dictWordLabel: string;
      dictWordPlaceholder: string;
      dictReadingLabel: string;
      dictReadingPlaceholder: string;
      dictAddBtn: string;
      dictEmptyHint: string;
      dictRemoveAria: (term: string) => string;
      customPromptLabel: string;
      customPromptHint: string;
      customPromptPlaceholder: string;
      privacyNote: string;
    };
  };
  aiAssist: {
    dictationTitle: string;
    soloMuteBadge: string;
    assignShortcutBtn: string;
    startBtn: string;
    finishBtn: string;
    cancelBtn: string;
    recordingLabel: string;
    processingLabel: string;
    autoPasteHintOn: string;
    autoPasteHintOff: string;
    modeLegend: string;
    modeStandard: string;
    modePolite: string;
    modeEnglish: string;
    modeCustom: string;
    modeStandardDesc: string;
    modePoliteDesc: string;
    modeEnglishDesc: string;
    modeCustomDesc: string;
    openDictSettingsBtn: string;
    historyTitle: string;
    clearHistoryBtn: string;
    emptyHistoryHint: string;
    copyEntryAria: string;
    copiedFeedback: string;
    durationSecLabel: (sec: string) => string;
    replayTitle: string;
    replayBufferedBadge: (mmSs: string) => string;
    replayOffBadge: string;
    replayOffHint: string;
    replayEnable1MinBtn: string;
    replayEnable3MinBtn: string;
    replayWindowLegend: string;
    replayOffShort: string;
    replay1MinShort: string;
    replay3MinShort: string;
    replaySummarizeBtn: string;
    replayProcessingLabel: string;
    replayHintActive: string;
    replayTranslationLabel: string;
    replaySourceBothBadge: string;
    replaySourceMicOnlyBadge: string;
    copySummaryAria: string;
    clearReplayBtn: string;
    floatingTitle: string;
    floatingOpenMainAria: string;
    floatingDismissAria: string;
    floatingEmptyHint: string;
  };
  errors: {
    unsupportedKey: string;
    unmodifiedKeyNotAllowed: string;
    loadDevicesFailed: (detail: string) => string;
    toggleNcFailed: (detail: string) => string;
    toggleMuteFailed: (detail: string) => string;
    switchDeviceFailed: (detail: string) => string;
    switchModelFailed: (detail: string) => string;
    updateDspFailed: (detail: string) => string;
    switchSpeakerFailed: (detail: string) => string;
    updateVoiceGateFailed: (detail: string) => string;
    resetVoiceProfileFailed: (detail: string) => string;
    toggleMicTestFailed: (detail: string) => string;
    switchMonitorModeFailed: (detail: string) => string;
    changeMonitorVolFailed: (detail: string) => string;
    quitFailed: (detail: string) => string;
    copyClipboardFailed: (detail: string) => string;
    switchLanguageFailed: (detail: string) => string;
  };
}

const JA_MESSAGES: UiMessages = {
  docTitle: "Shizuka — AI マイクノイズキャンセリング",
  topbar: {
    switchToLight: "ライトモードに切り替え",
    switchToDark: "ダークモードに切り替え",
    rescanDevices: "オーディオデバイスを再スキャン",
    openSettings: "アプリ設定を開く",
    openSettingsWithUpdate: "アプリ設定を開く（新しいアップデートがあります）",
    minimizeWindow: "最小化",
    closeWindow: "閉じる",
  },
  tabs: {
    ariaLabel: "メイン画面の切替",
    audioTab: "マイク・音質",
    aiTab: "AI アシスト",
  },
  banners: {
    waitingMicPrefix: "マイク再接続待ち：",
    waitingNamedMic: (name) => `「${name}」が接続されると自動で再開します。`,
    waitingAnyMic: "マイクが接続されると自動で再開します。",
    reconnectingStream: "オーディオストリームを自動復旧しています...",
  },
  hero: {
    title: "AI ノイズキャンセリング",
    stateOn: "ON",
    stateBypass: "スルー",
    micMutedLabel: "マイクミュート中",
    micLiveLabel: "マイク送信中",
    unmuteBtn: "ミュート解除",
    muteBtn: "ミュート",
    meterInputRaw: "処理前",
    meterMutedSilence: "ミュート中 (無音送信)",
    meterDenoised: "ノイズ除去後",
    meterBypassRaw: "スルー出力 (未処理)",
    meterMutedAria: "ミュート",
    clipTooltip: "入力または出力がリミッターに達しました。入力ゲインを下げてください。",
  },
  routing: {
    sectionTitle: "入出力デバイス設定",
    statusVirtualActive: "仮想マイク出力中",
    statusStandaloneTest: "単体テストモード",
    inputMicLabel: "使用する物理マイク",
    defaultMicOption: "システム既定のマイク (自動選択)",
    disconnectedSuffix: "(未接続)",
    virtualOutLabel: "仮想マイク出力先 (会議アプリ連携)",
    noVirtualOutOption: "出力しない (マイクテストのみ)",
    recommendedVirtualPrefix: "★推奨 [仮想] ",
    driverMissingTitle: "仮想マイクが未導入です（会議アプリ連携用）：",
    driverSpinnerAria: "ドライバをセットアップ中",
    driverInstallingBtn: "公式ドライバを取得・セットアップ中...",
    driverInstallMacBtn: "Shizuka Virtual Mic (MIT) を導入",
    driverInstallWinBtn: "仮想マイクドライバを自動インストール",
  },
  tuning: {
    sectionTitle: "除去強度・音質チューニング",
    aiModelLegend: "AI モデル選択",
    modelStandard: "高精度",
    modelLowLatency: "超低遅延",
    presetLegend: "ノイズ除去プリセット",
    presetNatural: "ナチュラル",
    presetBalanced: "バランス (推奨)",
    presetMax: "最強 (打鍵音)",
    attenLabel: "最大ノイズ減衰量",
    attenUnlimited: "無制限 (100 dB)",
    inputGainLabel: "マイク入力ゲイン補正",
    hpfTitle: "低音ノイズカット",
    hpfHint: "机やアームの振動、息が当たる音などの低い雑音を軽減",
    agcTitle: "音量の自動調整",
    agcHint: "話している間だけ、声の大きさを聞き取りやすい音量にそろえます",
    aecTitle: "エコー除去",
    aecHint: "スピーカーから聞こえる声や音をマイクが拾うのを防止",
    aecPausedInTest: "テスト中停止",
    aecActiveWithErle: (erleDb) => `稼働中 -${erleDb}dB`,
    aecActive: "稼働中",
    aecStandby: "待機中",
    aecSpeakerLabel: "使用中のスピーカー",
    aecDefaultSpeakerOption: "システム既定のスピーカー (自動選択)",
    aecMacPermissionHint:
      "初回有効化時のみ macOS のシステム音声録音の許可が必要です（macOS 14.2+）",
    vadTitle: "話していない時は自動ミュート",
    vadStandby: "待機",
    vadSpeaking: "話し中",
    vadMuted: "消音中",
    vadSliderLabel: "消音の厳しさ",
    vadSliderHint:
      "上げるほど、話していない時のキーボード音や周囲の音をしっかり消します",
    voiceGateTitle: "周囲の話し声カット",
    voiceGateHint:
      "普段の会話からあなたの声を自動で覚え、家族の声やテレビの話し声を消音します",
    voiceGateLearningPct: (pct) => `学習中 ${pct}%`,
    voiceGateLearning: "声を学習中",
    voiceGateBlocking: "周囲を消音中",
    voiceEnrolledStatus: "あなたの声を記憶済み",
    voiceRelearnBtn: "覚え直す",
    voiceAutoLearnPrompt: "普段通りに話すと自動で声を覚えます",
    voiceAutoLearnHint:
      "マイクの近くで数秒間会話すると記憶が完了します（話している間だけ進みます）",
    voiceStrictnessLabel: "カットの厳しさ",
    voiceStrictnessRelaxed: (pct) => `ゆるめ (${pct}%)`,
    voiceStrictnessBalanced: (pct) => `標準 (${pct}%)`,
    voiceStrictnessStrict: (pct) => `厳しめ (${pct}%)`,
    voiceStrictnessHint:
      "かすれ声などで自分の声が途切れる時は下げ、周囲の話し声をより強く消したい時は上げます",
    resetDefaultsBtn: "チューニングを初期設定に戻す",
    alreadyDefaultBtn: "初期設定の状態です",
  },
  micTest: {
    sectionTitle: "マイクテスト",
    testingBadge: "テスト中",
    stopAria: "マイクテストを停止",
    startAria: "マイクテストを開始",
    meterLabel: "マイクテスト音量レベル",
    stoppedAria: "停止中",
    modeLegend: "マイクテストの音声モード",
    modeDenoised: "ノイズ除去",
    modeRaw: "生音声",
    volumeLabel: "マイクテスト出力音量",
    speakerLabel: "テスト再生用スピーカー / ヘッドホン",
    defaultSpeakerOption: "既定のスピーカー / ヘッドホン",
    aiDiag: {
      heading: "AI サウンド診断",
      hint: "5秒間普段通りに話すと、AI が音質やノイズ感を聴いて最適な設定を提案します",
      startBtn: "5秒話して診断する",
      cancelBtn: "キャンセル",
      recordingPrompt: "普段通りに話してください（5秒間録音中）...",
      recordingHint: "録音データはこの診断リクエスト以外には保存されません",
      analyzingPrompt: "AI が音声と設定バランスを分析しています...",
      nativeAudioBadge: "実音声ヒアリング診断",
      telemetryBadge: "音響メトリクス診断",
      optimalStatus: "現在の設定で最適です（変更不要）",
      recommendedLabel: "推奨される調整項目",
      applyBtn: "推奨設定をワンクリック適用",
      appliedBtn: "現在のマイク設定に適用しました",
      gainDiffTag: (cur, next) => `入力ゲイン ${cur} → ${next} dB`,
      attenDiffTag: (cur, next) => `減衰上限 ${cur} → ${next} dB`,
      hpfDiffTag: (cur, next) =>
        `低音カット ${cur ? "ON" : "OFF"} → ${next ? "ON" : "OFF"}`,
      agcDiffTag: (cur, next) =>
        `自動音量 ${cur ? "ON" : "OFF"} → ${next ? "ON" : "OFF"}`,
      vadDiffTag: (curOn, curDb, nextOn, nextDb) =>
        curOn !== nextOn
          ? `自動ミュート ${curOn ? "ON" : "OFF"} → ${
              nextOn ? `ON (${nextDb} dB)` : "OFF"
            }`
          : `ゲートしきい値 ${curDb} → ${nextDb} dB`,
    },
  },
  footer: {
    closeRunsInBackground: "[×] でバックグラウンド動作",
    quitBtn: "アプリを終了",
  },
  settings: {
    title: "アプリ設定",
    closeAria: "アプリ設定を閉じる",
    generalGroup: "一般",
    languageLegend: "表示言語",
    languageAuto: "自動",
    autostartTitle: "OS 起動時にバックグラウンドで自動起動",
    shortcutsGroup: "グローバルショートカット・操作音",
    unassigned: "未割当",
    shortcutToggleNc: "ノイズ除去 ON / OFF",
    shortcutToggleMute: "マイクミュート",
    shortcutToggleDictation: "AI 音声入力（開始 / 完了）",
    shortcutCancelDictation: "AI 音声入力をキャンセル",
    shortcutSummarizeReplay: "直近の会話を要約・翻訳",
    recordingPrompt: "キーを入力 (Esc取消)",
    recordBtn: "設定",
    recordNcContext: "（ノイズ除去 ON/OFF）",
    recordMuteContext: "（マイクミュート）",
    recordDictationContext: "（AI 音声入力の開始・完了）",
    recordCancelDictContext: "（AI 音声入力をキャンセル）",
    recordSummarizeReplayContext: "（直近の会話を要約・翻訳）",
    clearNcAria: "ノイズ除去 ON/OFF のショートカットを解除",
    clearMuteAria: "マイクミュートのショートカットを解除",
    clearDictationAria: "AI 音声入力のショートカットを解除",
    clearCancelDictAria: "AI 音声入力キャンセルのショートカットを解除",
    clearSummarizeReplayAria: "聞き逃し要約のショートカットを解除",
    shortcutSoundTitle: "ショートカット操作音",
    shortcutSoundHint: (isMac) =>
      `ホットキーや${isMac ? "メニューバー" : "通知領域"}からの切替時に控えめな確認音を鳴らします`,
    diagnosticsGroup: "自動復旧・診断情報",
    diagPipelineStatus: "パイプライン状態",
    diagStateRunning: "稼働中",
    diagStateWaiting: "再接続待ち",
    diagStateReconnecting: "再接続中",
    diagStateStopped: "停止中",
    diagClockSync: "クロック同期補正",
    diagReconnects: "自動復旧回数",
    diagReconnectValue: (count) => `${count} 回`,
    diagSampleRate: "サンプルレート",
    diagInputDrops: "入力ドロップ",
    diagOutputUnderruns: "出力アンダーラン",
    diagCopiedBtn: "診断情報をコピーしました",
    diagCopyBtn: "診断情報をコピー",
    updatesGroup: "アップデート",
    updateChecking: "最新バージョンを確認しています...",
    updateAvailable: (version, isPortable) =>
      `v${version} が利用可能です${isPortable ? "（ポータブル版）" : ""}`,
    updateUpToDate: "最新バージョンです",
    updateCheckPrompt: "最新版をオンラインで確認できます",
    updateCheckingSpinnerAria: "アップデートを確認中",
    updateCheckBtn: "更新を確認",
    updateInstallingProgress: "インストールを適用しています...",
    updateDownloadingProgress: "アップデートをダウンロード中...",
    updatePortableHint:
      "ポータブル版は自動上書きに対応していないため、GitHub Releases から最新版を取得してください。",
    openReleasesBtn: "Releases ページを開く",
    updateApplyingBtn: "アップデートを適用中...",
    updateNowBtn: (version) => `v${version} へ今すぐアップデート`,
    whatsNewHeading: (version) =>
      version ? `v${version} の主な変更点` : "主な変更点",
    releaseNotesBtn: "更新履歴を見る",
    githubReleasesBtn: "GitHub Releases",
    openGithubReleasesAria: "GitHub Releases をブラウザで開く",
    releaseNotesTitle: "更新履歴",
    backToSettingsAria: "アプリ設定に戻る",
    badgeAvailable: "新着",
    badgeCurrent: "現在",
    ai: {
      entryTitle: "AI アシスト連携",
      statusOff: "オフ（完全ローカル動作）",
      statusReady: (provider) => `有効（${provider}）`,
      statusNeedsKey: (provider) => `API キー未設定（${provider}）`,
      openBtn: "開く",
      subscreenTitle: "AI アシスト設定",
      enableTitle: "AI アシストを有効にする",
      enableHint:
        "有効時のみ、AI 音声入力・聞き逃し要約・サウンド診断が使えます（待機中の外部通信はゼロです）",
      providerGroup: "接続先プロバイダ・API キー",
      providerLegend: "AI プロバイダ",
      providerGemini: "Gemini",
      providerOpenAi: "OpenAI",
      providerClaude: "Claude",
      providerCustom: "互換 URL",
      apiKeyLabel: "API キー",
      apiKeyOptionalLabel: "API キー（ローカル環境では空欄可）",
      keyConfiguredStatus: "API キー設定済み",
      sttKeyConfiguredStatus: "音声認識用 API キー設定済み",
      keyReplacePlaceholder: "新しい API キーを貼り付け",
      keyEmptyPlaceholder: "API キーを貼り付け",
      showKeyAria: "入力中の API キーを表示",
      hideKeyAria: "入力中の API キーを隠す",
      saveKeyBtn: "保存",
      changeKeyBtn: "変更",
      cancelEditKeyBtn: "キャンセル",
      keySavedToast: "API キーを保存しました",
      clearKeyBtn: "削除",
      modelLabel: "使用モデル",
      customModelInputLabel: "カスタムモデル名",
      customModelPlaceholder: "モデル ID を入力",
      modelCustomOption: "カスタムモデル名を入力...",
      modelPresets: {
        geminiHydrogen: "gemini-4-hydrogen (推奨)",
        geminiHydrogenHint:
          "速度と精度のバランスに優れた標準マルチモーダルモデル（実音声診断に対応）",
        gemini35FlashLite: "gemini-3.5-flash-lite (高速・軽量)",
        gemini35FlashLiteHint: "レスポンス速度と低コストを重視した軽量モデル",
        geminiNeon: "gemini-4-neon (高精度)",
        geminiNeonHint: "より深い思考・分析を行う上位マルチモーダルモデル",
        geminiCarbon: "gemini-4-carbon (最上位)",
        geminiCarbonHint: "最高精度の推論を行うフラッグシップモデル",
        openaiMiniAudio: "gpt-audio-mini (音声・推奨)",
        openaiMiniAudioHint:
          "WAV 音声を直接聴いて音質診断できる高速モデル",
        openaiAudio: "gpt-audio-1.5 (音声・高精度)",
        openaiAudioHint: "WAV 音声の直接入力に対応した上位モデル",
        openaiLuna: "gpt-6-luna (高速・STT連携)",
        openaiLunaHint: "gpt-transcribe 文字起こし＋音響統計で軽快に動作",
        openaiTerra: "gpt-6.1-terra (バランス・STT連携)",
        openaiTerraHint: "速度と精度のバランスが良い汎用テキストモデル",
        openaiSol: "gpt-6.2-sol (高精度・STT連携)",
        openaiSolHint: "文章の整形や要約の品質が高い上位モデル",
        openaiAstra: "gpt-6.2-astra (最上位・STT連携)",
        openaiAstraHint: "複雑な推論に対応するフラッグシップモデル",
        claudeSonnet: "claude-sonnet-5-5 (推奨)",
        claudeSonnetHint: "速度と知能のバランスに優れた標準モデル",
        claudeHaiku: "claude-haiku-5-5 (高速・軽量)",
        claudeHaikuHint: "素早いレスポンス重視の高速モデル",
        claudeOpus: "claude-opus-5-5 (高精度)",
        claudeOpusHint: "高度な理解力と表現力を持つ上位モデル",
        claudeFable: "claude-fable-5-2 (最上位推論)",
        claudeFableHint: "深い思考に特化した最上位推論モデル",
        customQwen9b: "qwen3.5:9b (Ollama 定番)",
        customGemma12b: "gemma4:12b (Ollama Gemma 4)",
        customQwen35b: "qwen3.6:35b-a3b (高速MoE)",
        customLlama4: "llama4:scout (Llama 4)",
        sttGptTranscribe: "gpt-transcribe (OpenAI 推奨)",
        sttWhisperTurbo: "whisper-large-v3-turbo (Groq等)",
        sttWhisperV3: "whisper-large-v3 (高精度)",
        sttWhisper1: "whisper-1 (旧互換)",
      },
      customUrlLabel: "ベース URL（OpenAI 互換）",
      customUrlHint: "例: http://localhost:11434/v1（Ollama 等）",
      customUrlInvalid: "http:// または https:// で始まる URL を入力してください。",
      customAudioTitle: "WAV 音声の直接入力に対応",
      customAudioHint:
        "OFF の場合は下の音声認識（Whisper 互換）エンドポイント経由で文字起こしします",
      sttSectionTitle: "音声認識エンドポイント（Whisper 互換）",
      sttUrlLabel: "音声認識ベース URL",
      sttUrlHint: "例: https://api.openai.com/v1 または http://localhost:8000/v1",
      sttModelLabel: "音声認識モデル",
      sttKeyLabel: "音声認識用 API キー（別キー時のみ）",
      saveConnectionBtn: "設定を保存",
      savedConnectionToast: "接続設定を保存しました",
      testBtn: "接続テスト",
      testingBtn: "確認中...",
      behaviorGroup: "動作オプション・辞書（音声入力・要約向け）",
      autoPasteTitle: "カーソル位置へ自動ペースト",
      autoPasteHint: "OFF（推奨）の時はクリップボードへのコピーと完了音のみ行います",
      muteVirtTitle: "音声入力中は仮想マイクをミュート",
      muteVirtHint: "通話中に裏で音声入力しても、通話相手に独り言が聞こえないようにします",
      floatingCardTitle: "要約をフローティング小窓でも表示",
      floatingCardHint: "OFF の時は Shizuka ウィンドウ内のみに表示します",
      replayLegend: "聞き逃し要約用の直近メモリ保持",
      replayOff: "オフ",
      replay1Min: "直近 1 分",
      replay3Min: "直近 3 分",
      dictLabel: "誤変換を防ぐ単語登録（マイ辞書）",
      dictHint:
        "間違えやすい人名・専門用語を登録しておくと、音声入力時にその表記を優先します",
      dictWordLabel: "表記",
      dictWordPlaceholder: "例: Shizuka",
      dictReadingLabel: "よみ（任意）",
      dictReadingPlaceholder: "例: しずか",
      dictAddBtn: "追加",
      dictEmptyHint: "登録された単語はまだありません",
      dictRemoveAria: (term) => `「${term}」を削除`,
      customPromptLabel: "追加の指示文（任意）",
      customPromptHint: "文体の好みなどがあれば指定できます",
      customPromptPlaceholder: "例: 句読点を自然に補い、専門用語は英語表記を優先してください",
      privacyNote:
        "API キーはこの端末内の保護領域にのみ保存され、「診断情報をコピー」などの出力に含まれることはありません。",
    },
  },
  aiAssist: {
    dictationTitle: "AI 音声入力",
    soloMuteBadge: "通話マイク消音中",
    assignShortcutBtn: "ショートカット割当",
    startBtn: "音声入力を開始",
    finishBtn: "録音完了して変換",
    cancelBtn: "キャンセル",
    recordingLabel: "録音中 — 話し終えたらもう一度押して完了",
    processingLabel: "音声を文字起こしして文章を整えています...",
    autoPasteHintOn:
      "完了するとクリップボードへ保存し、他アプリのカーソル位置へ自動ペーストします",
    autoPasteHintOff: "完了すると変換したテキストをクリップボードへ自動コピーします",
    modeLegend: "出力スタイル",
    modeStandard: "標準",
    modePolite: "丁寧語",
    modeEnglish: "英語翻訳",
    modeCustom: "カスタム",
    modeStandardDesc:
      "「えー」「あのー」などの言い淀みを省き、読みやすい文章に整えます",
    modePoliteDesc: "ビジネスチャットやメール向けの自然なです・ます調に整えます",
    modeEnglishDesc: "話した内容を自然で伝わりやすい英語に翻訳します",
    modeCustomDesc: "AI 設定の「追加の指示文」に沿って書き換えます",
    openDictSettingsBtn: "辞書・オプション設定",
    historyTitle: "最近の変換履歴",
    clearHistoryBtn: "クリア",
    emptyHistoryHint:
      "変換したテキストはここに一時表示され、ワンクリックで再コピーできます（アプリ終了時に消去されます）",
    copyEntryAria: "テキストをクリップボードにコピー",
    copiedFeedback: "コピー済み",
    durationSecLabel: (sec) => `${sec}秒`,
    replayTitle: "聞き逃し要約・翻訳",
    replayBufferedBadge: (mmSs) => `直近 ${mmSs} 保持中`,
    replayOffBadge: "オフ",
    replayOffHint:
      "有効にすると自分と相手の直近音声をメモリ上だけに一時保持し、聞き逃した内容をいつでも要約・翻訳できます（待機中の外部通信ゼロ）",
    replayEnable1MinBtn: "直近1分を保持",
    replayEnable3MinBtn: "直近3分を保持",
    replayWindowLegend: "保持時間",
    replayOffShort: "オフ",
    replay1MinShort: "1分",
    replay3MinShort: "3分",
    replaySummarizeBtn: "直近の会話を要約・翻訳",
    replayProcessingLabel: "直近の会話を要約・翻訳しています...",
    replayHintActive:
      "直近のやり取りの要点・質問の整理や、英語などの翻訳をワンクリックで作成します",
    replayTranslationLabel: "翻訳",
    replaySourceBothBadge: "自分 + 相手",
    replaySourceMicOnlyBadge: "マイクのみ",
    copySummaryAria: "要約をクリップボードにコピー",
    clearReplayBtn: "クリア",
    floatingTitle: "聞き逃し要約",
    floatingOpenMainAria: "メイン画面で開く",
    floatingDismissAria: "小窓を閉じる",
    floatingEmptyHint: "要約結果がありません",
  },
  errors: {
    unsupportedKey:
      "このキーはショートカットに割り当てできません。別のキーを押してください。",
    unmodifiedKeyNotAllowed:
      "単一キーはファンクションキー（F1〜F24 等）のみ登録できます。Ctrl / Alt / Shift 等と組み合わせてください。",
    loadDevicesFailed: (d) => `オーディオデバイスの読み込みに失敗しました: ${d}`,
    toggleNcFailed: (d) => `ノイズ除去の切替に失敗しました: ${d}`,
    toggleMuteFailed: (d) => `ミュート切替に失敗しました: ${d}`,
    switchDeviceFailed: (d) => `デバイスの切替に失敗しました: ${d}`,
    switchModelFailed: (d) => `AI モデルの切替に失敗しました: ${d}`,
    updateDspFailed: (d) => `音質パラメータの反映に失敗しました: ${d}`,
    switchSpeakerFailed: (d) => `スピーカーの切替に失敗しました: ${d}`,
    updateVoiceGateFailed: (d) => `周囲の話し声カットの反映に失敗しました: ${d}`,
    resetVoiceProfileFailed: (d) => `声の記憶のリセットに失敗しました: ${d}`,
    toggleMicTestFailed: (d) => `マイクテストの切替に失敗しました: ${d}`,
    switchMonitorModeFailed: (d) => `モニターモードの切替に失敗しました: ${d}`,
    changeMonitorVolFailed: (d) => `モニター音量の変更に失敗しました: ${d}`,
    quitFailed: (d) => `終了処理に失敗しました: ${d}`,
    copyClipboardFailed: (d) => `クリップボードへのコピーに失敗しました: ${d}`,
    switchLanguageFailed: (d) => `言語の切替に失敗しました: ${d}`,
  },
};

const EN_MESSAGES: UiMessages = {
  docTitle: "Shizuka — AI Microphone Noise Cancellation",
  topbar: {
    switchToLight: "Switch to light mode",
    switchToDark: "Switch to dark mode",
    rescanDevices: "Rescan audio devices",
    openSettings: "Open settings",
    openSettingsWithUpdate: "Open settings (new update available)",
    minimizeWindow: "Minimize",
    closeWindow: "Close",
  },
  tabs: {
    ariaLabel: "Main workspace views",
    audioTab: "Mic & Audio",
    aiTab: "AI Assist",
  },
  banners: {
    waitingMicPrefix: "Waiting for Microphone: ",
    waitingNamedMic: (name) =>
      `Will resume automatically when "${name}" is reconnected.`,
    waitingAnyMic: "Will resume automatically when a microphone is connected.",
    reconnectingStream: "Reconnecting audio stream...",
  },
  hero: {
    title: "AI Noise Cancellation",
    stateOn: "ON",
    stateBypass: "Bypass",
    micMutedLabel: "Mic Muted",
    micLiveLabel: "Mic Active",
    unmuteBtn: "Unmute",
    muteBtn: "Mute",
    meterInputRaw: "Unprocessed",
    meterMutedSilence: "Muted (Sending Silence)",
    meterDenoised: "Noise Cancelled",
    meterBypassRaw: "Bypass (Unprocessed)",
    meterMutedAria: "Muted",
    clipTooltip:
      "Input or output reached the limiter ceiling. Lower Mic Input Gain.",
  },
  routing: {
    sectionTitle: "Audio Devices",
    statusVirtualActive: "Virtual Mic Active",
    statusStandaloneTest: "Mic Test Only",
    inputMicLabel: "Input Microphone",
    defaultMicOption: "System Default Microphone (Auto)",
    disconnectedSuffix: "(Disconnected)",
    virtualOutLabel: "Virtual Mic Output (for Calls)",
    noVirtualOutOption: "Disabled (Mic Test Only)",
    recommendedVirtualPrefix: "★ Recommended [Virtual] ",
    driverMissingTitle: "Virtual Microphone Not Installed (for Call Apps):",
    driverSpinnerAria: "Installing virtual audio driver",
    driverInstallingBtn: "Setting up virtual driver...",
    driverInstallMacBtn: "Install Shizuka Virtual Mic (MIT)",
    driverInstallWinBtn: "Install Virtual Mic Driver",
  },
  tuning: {
    sectionTitle: "Noise & Voice Tuning",
    aiModelLegend: "AI Model",
    modelStandard: "High Accuracy",
    modelLowLatency: "Low Latency",
    presetLegend: "Suppression Preset",
    presetNatural: "Natural",
    presetBalanced: "Balanced",
    presetMax: "Maximum",
    attenLabel: "Max Noise Attenuation",
    attenUnlimited: "Unlimited (100 dB)",
    inputGainLabel: "Mic Input Gain",
    hpfTitle: "Low-Cut Filter",
    hpfHint: "Reduces desk rumble, mic arm vibrations, and breath plosives",
    agcTitle: "Auto Gain Control",
    agcHint: "Levels your speaking volume without boosting background noise",
    aecTitle: "Echo Cancellation",
    aecHint: "Prevents your mic from picking up voices and audio from speakers",
    aecPausedInTest: "Paused in Test",
    aecActiveWithErle: (erleDb) => `Active -${erleDb}dB`,
    aecActive: "Active",
    aecStandby: "Standby",
    aecSpeakerLabel: "Reference Speaker",
    aecDefaultSpeakerOption: "System Default Speaker (Auto)",
    aecMacPermissionHint:
      "Requires macOS System Audio Recording permission on first use (macOS 14.2+)",
    vadTitle: "Auto-Mute Voice Gate",
    vadStandby: "Standby",
    vadSpeaking: "Speaking",
    vadMuted: "Gated",
    vadSliderLabel: "Gate Threshold",
    vadSliderHint:
      "Higher values silence typing and ambient noise more aggressively between phrases",
    voiceGateTitle: "Voice Isolation",
    voiceGateHint:
      "Automatically learns your voice as you talk and mutes nearby voices or TV audio",
    voiceGateLearningPct: (pct) => `Learning ${pct}%`,
    voiceGateLearning: "Learning Voice",
    voiceGateBlocking: "Muting Others",
    voiceEnrolledStatus: "Voice Profile Learned",
    voiceRelearnBtn: "Re-learn",
    voiceAutoLearnPrompt: "Speak naturally to learn your voice",
    voiceAutoLearnHint:
      "Talk near your mic for a few seconds to complete enrollment (advances while speaking)",
    voiceStrictnessLabel: "Isolation Strictness",
    voiceStrictnessRelaxed: (pct) => `Relaxed (${pct}%)`,
    voiceStrictnessBalanced: (pct) => `Balanced (${pct}%)`,
    voiceStrictnessStrict: (pct) => `Strict (${pct}%)`,
    voiceStrictnessHint:
      "Lower if soft speech cuts out; raise to reject background voices more strictly",
    resetDefaultsBtn: "Reset Tuning to Defaults",
    alreadyDefaultBtn: "Using Default Settings",
  },
  micTest: {
    sectionTitle: "Mic Test",
    testingBadge: "Testing",
    stopAria: "Stop mic test",
    startAria: "Start mic test",
    meterLabel: "Mic test level",
    stoppedAria: "Stopped",
    modeLegend: "Mic test audio mode",
    modeDenoised: "Noise Cancelled",
    modeRaw: "Raw Audio",
    volumeLabel: "Mic test playback volume",
    speakerLabel: "Playback Speaker / Headphones",
    defaultSpeakerOption: "Default Speaker / Headphones",
    aiDiag: {
      heading: "AI Sound Check",
      hint: "Speak naturally for 5 seconds and let AI listen and suggest optimal tuning for your mic and room",
      startBtn: "Speak 5s & Diagnose",
      cancelBtn: "Cancel",
      recordingPrompt: "Speak naturally (recording 5s sample)...",
      recordingHint: "Audio is held in memory only for this diagnosis request",
      analyzingPrompt: "AI is analyzing your audio and DSP balance...",
      nativeAudioBadge: "Direct Audio Listening",
      telemetryBadge: "Acoustic Telemetry Analysis",
      optimalStatus: "Current Settings Are Optimal (No Changes Needed)",
      recommendedLabel: "Recommended Adjustments",
      applyBtn: "Apply Recommended Settings",
      appliedBtn: "Applied to Current Mic Profile",
      gainDiffTag: (cur, next) => `Input Gain ${cur} → ${next} dB`,
      attenDiffTag: (cur, next) => `Max Atten ${cur} → ${next} dB`,
      hpfDiffTag: (cur, next) =>
        `Low-Cut ${cur ? "ON" : "OFF"} → ${next ? "ON" : "OFF"}`,
      agcDiffTag: (cur, next) =>
        `Auto Gain ${cur ? "ON" : "OFF"} → ${next ? "ON" : "OFF"}`,
      vadDiffTag: (curOn, curDb, nextOn, nextDb) =>
        curOn !== nextOn
          ? `Voice Gate ${curOn ? "ON" : "OFF"} → ${
              nextOn ? `ON (${nextDb} dB)` : "OFF"
            }`
          : `Gate Threshold ${curDb} → ${nextDb} dB`,
    },
  },
  footer: {
    closeRunsInBackground: "[×] Minimizes to background",
    quitBtn: "Quit Shizuka",
  },
  settings: {
    title: "Settings",
    closeAria: "Close settings",
    generalGroup: "General",
    languageLegend: "Language",
    languageAuto: "Auto",
    autostartTitle: "Launch in background at login",
    shortcutsGroup: "Global Shortcuts & Sound",
    unassigned: "Unassigned",
    shortcutToggleNc: "Toggle Noise Cancellation",
    shortcutToggleMute: "Toggle Mic Mute",
    shortcutToggleDictation: "AI Dictation (Start / Finish)",
    shortcutCancelDictation: "Cancel AI Dictation",
    shortcutSummarizeReplay: "Summarize Recent Audio",
    recordingPrompt: "Press keys (Esc)",
    recordBtn: "Record",
    recordNcContext: " (Toggle Noise Cancellation)",
    recordMuteContext: " (Toggle Mic Mute)",
    recordDictationContext: " (Start or Finish AI Dictation)",
    recordCancelDictContext: " (Cancel AI Dictation)",
    recordSummarizeReplayContext: " (Summarize Recent Audio)",
    clearNcAria: "Clear Noise Cancellation shortcut",
    clearMuteAria: "Clear Mic Mute shortcut",
    clearDictationAria: "Clear AI Dictation shortcut",
    clearCancelDictAria: "Clear Cancel AI Dictation shortcut",
    clearSummarizeReplayAria: "Clear Summarize Recent Audio shortcut",
    shortcutSoundTitle: "Shortcut Sound Cue",
    shortcutSoundHint: (isMac) =>
      `Plays a subtle chime when toggling via hotkeys or the ${
        isMac ? "menu bar" : "system tray"
      }`,
    diagnosticsGroup: "Auto-Recovery & Diagnostics",
    diagPipelineStatus: "Pipeline Status",
    diagStateRunning: "Running",
    diagStateWaiting: "Waiting for Device",
    diagStateReconnecting: "Reconnecting",
    diagStateStopped: "Stopped",
    diagClockSync: "Clock Drift Sync",
    diagReconnects: "Auto-Reconnects",
    diagReconnectValue: (count) => `${count}`,
    diagSampleRate: "Sample Rate",
    diagInputDrops: "Input Drops",
    diagOutputUnderruns: "Output Underruns",
    diagCopiedBtn: "Diagnostics Copied",
    diagCopyBtn: "Copy Diagnostics",
    updatesGroup: "Updates",
    updateChecking: "Checking for updates...",
    updateAvailable: (version, isPortable) =>
      `v${version} is available${isPortable ? " (Portable)" : ""}`,
    updateUpToDate: "You're up to date",
    updateCheckPrompt: "Check online for the latest release",
    updateCheckingSpinnerAria: "Checking for updates",
    updateCheckBtn: "Check",
    updateInstallingProgress: "Installing update...",
    updateDownloadingProgress: "Downloading update...",
    updatePortableHint:
      "Portable builds cannot auto-update in place. Download the latest release from GitHub Releases.",
    openReleasesBtn: "Open Releases Page",
    updateApplyingBtn: "Applying update...",
    updateNowBtn: (version) => `Update to v${version} Now`,
    whatsNewHeading: (version) =>
      version ? `What's New in v${version}` : "What's New",
    releaseNotesBtn: "Release Notes",
    githubReleasesBtn: "GitHub Releases",
    openGithubReleasesAria: "Open GitHub Releases in browser",
    releaseNotesTitle: "Release Notes",
    backToSettingsAria: "Back to settings",
    badgeAvailable: "New",
    badgeCurrent: "Current",
    ai: {
      entryTitle: "AI Assist Integration",
      statusOff: "Off (100% Local Mode)",
      statusReady: (provider) => `Enabled (${provider})`,
      statusNeedsKey: (provider) => `API Key Needed (${provider})`,
      openBtn: "Configure",
      subscreenTitle: "AI Assist Settings",
      enableTitle: "Enable AI Assist",
      enableHint:
        "Unlocks AI Voice Dictation, Replay Summary, and Sound Check (zero network traffic while idle)",
      providerGroup: "Provider & Credentials",
      providerLegend: "AI Provider",
      providerGemini: "Gemini",
      providerOpenAi: "OpenAI",
      providerClaude: "Claude",
      providerCustom: "Custom URL",
      apiKeyLabel: "API Key",
      apiKeyOptionalLabel: "API Key (optional for local servers)",
      keyConfiguredStatus: "API Key Configured",
      sttKeyConfiguredStatus: "STT API Key Configured",
      keyReplacePlaceholder: "Paste new API key",
      keyEmptyPlaceholder: "Paste API key",
      showKeyAria: "Show typed API key",
      hideKeyAria: "Hide typed API key",
      saveKeyBtn: "Save",
      changeKeyBtn: "Change",
      cancelEditKeyBtn: "Cancel",
      keySavedToast: "API key saved",
      clearKeyBtn: "Remove",
      modelLabel: "Model",
      customModelInputLabel: "Custom Model ID",
      customModelPlaceholder: "Enter model ID",
      modelCustomOption: "Custom model ID...",
      modelPresets: {
        geminiHydrogen: "gemini-4-hydrogen (Recommended)",
        geminiHydrogenHint:
          "Fast, balanced multimodal model with direct audio listening",
        gemini35FlashLite: "gemini-3.5-flash-lite (Fast)",
        gemini35FlashLiteHint: "Low-latency, cost-efficient lightweight model",
        geminiNeon: "gemini-4-neon (High Accuracy)",
        geminiNeonHint: "Higher-depth reasoning multimodal model",
        geminiCarbon: "gemini-4-carbon (Max Quality)",
        geminiCarbonHint: "Most capable frontier reasoning model",
        openaiMiniAudio: "gpt-audio-mini (Recommended)",
        openaiMiniAudioHint:
          "Fast multimodal model that listens directly to WAV audio",
        openaiAudio: "gpt-audio-1.5 (Direct Audio)",
        openaiAudioHint: "High-accuracy model with direct WAV audio input",
        openaiLuna: "gpt-6-luna (Fast · via STT)",
        openaiLunaHint: "Lightweight text model paired with gpt-transcribe",
        openaiTerra: "gpt-6.1-terra (Balanced · STT)",
        openaiTerraHint: "Fast balanced text model via STT",
        openaiSol: "gpt-6.2-sol (High Acc · STT)",
        openaiSolHint: "High-quality model for phrasing and summaries",
        openaiAstra: "gpt-6.2-astra (Flagship · STT)",
        openaiAstraHint: "Flagship reasoning model via STT",
        claudeSonnet: "claude-sonnet-5-5 (Recommended)",
        claudeSonnetHint: "Best balance of speed and intelligence",
        claudeHaiku: "claude-haiku-5-5 (Fast)",
        claudeHaikuHint: "Fastest, low-latency model",
        claudeOpus: "claude-opus-5-5 (High Accuracy)",
        claudeOpusHint: "High-depth model for nuanced writing",
        claudeFable: "claude-fable-5-2 (Max Reasoning)",
        claudeFableHint: "Top-tier Mythos-class reasoning model",
        customQwen9b: "qwen3.5:9b (Ollama Popular)",
        customGemma12b: "gemma4:12b (Ollama Gemma 4)",
        customQwen35b: "qwen3.6:35b-a3b (Fast MoE)",
        customLlama4: "llama4:scout (Llama 4)",
        sttGptTranscribe: "gpt-transcribe (OpenAI Rec)",
        sttWhisperTurbo: "whisper-large-v3-turbo (Groq)",
        sttWhisperV3: "whisper-large-v3",
        sttWhisper1: "whisper-1 (Legacy)",
      },
      customUrlLabel: "Base URL (OpenAI-Compatible)",
      customUrlHint: "Example: http://localhost:11434/v1 (Ollama, LM Studio, etc.)",
      customUrlInvalid: "Enter a valid URL starting with http:// or https://.",
      customAudioTitle: "Direct WAV audio input",
      customAudioHint:
        "When off, audio is transcribed first via the Whisper-compatible STT endpoint below",
      sttSectionTitle: "Speech-to-Text Endpoint (Whisper-Compatible)",
      sttUrlLabel: "STT Base URL",
      sttUrlHint: "Example: https://api.openai.com/v1 or http://localhost:8000/v1",
      sttModelLabel: "STT Model",
      sttKeyLabel: "STT API Key (if separate)",
      saveConnectionBtn: "Save Settings",
      savedConnectionToast: "Connection settings saved",
      testBtn: "Test Connection",
      testingBtn: "Testing...",
      behaviorGroup: "Behavior & Vocabulary (for Dictation & Summaries)",
      autoPasteTitle: "Auto-paste at cursor",
      autoPasteHint: "When off (recommended), copies to clipboard and plays a chime",
      muteVirtTitle: "Mute virtual mic while dictating",
      muteVirtHint: "Prevents call participants from hearing you while dictating notes",
      floatingCardTitle: "Floating summary card",
      floatingCardHint: "When off, summaries appear only inside the Shizuka window",
      replayLegend: "In-Memory Replay Buffer",
      replayOff: "Off",
      replay1Min: "Last 1 min",
      replay3Min: "Last 3 min",
      dictLabel: "Custom Vocabulary",
      dictHint:
        "Register names or technical terms so dictation prefers your exact spelling",
      dictWordLabel: "Term / Spelling",
      dictWordPlaceholder: "e.g. Shizuka",
      dictReadingLabel: "Sounds like (opt.)",
      dictReadingPlaceholder: "e.g. shizuka",
      dictAddBtn: "Add",
      dictEmptyHint: "No custom words added yet",
      dictRemoveAria: (term) => `Remove "${term}"`,
      customPromptLabel: "Custom Instructions (Optional)",
      customPromptHint: "Optional formatting or tone instructions",
      customPromptPlaceholder: "e.g. Keep technical terms in English and use concise phrasing",
      privacyNote:
        "API keys are stored securely on this device and are never included when copying diagnostics.",
    },
  },
  aiAssist: {
    dictationTitle: "AI Voice Dictation",
    soloMuteBadge: "Call Mic Muted",
    assignShortcutBtn: "Assign Shortcut",
    startBtn: "Start Dictation",
    finishBtn: "Finish & Transcribe",
    cancelBtn: "Cancel",
    recordingLabel: "Recording — press again when finished speaking",
    processingLabel: "Transcribing & formatting denoised audio...",
    autoPasteHintOn:
      "Saves to clipboard and auto-pastes into the focused app when finished",
    autoPasteHintOff: "Automatically copies formatted text to your clipboard",
    modeLegend: "Formatting Style",
    modeStandard: "Standard",
    modePolite: "Polite",
    modeEnglish: "English",
    modeCustom: "Custom",
    modeStandardDesc:
      "Removes spoken fillers and adds clean, natural punctuation",
    modePoliteDesc:
      "Refines into courteous business phrasing for chat and email",
    modeEnglishDesc:
      "Translates and refines spoken speech into natural, idiomatic English",
    modeCustomDesc: "Formats according to your Custom Instructions in AI Settings",
    openDictSettingsBtn: "Vocabulary & Options",
    historyTitle: "Recent Dictations",
    clearHistoryBtn: "Clear",
    emptyHistoryHint:
      "Recent transcriptions stay in memory for one-click copying and are cleared when Shizuka exits",
    copyEntryAria: "Copy text to clipboard",
    copiedFeedback: "Copied",
    durationSecLabel: (sec) => `${sec}s`,
    replayTitle: "Instant Replay Summary",
    replayBufferedBadge: (mmSs) => `${mmSs} buffered`,
    replayOffBadge: "Off",
    replayOffHint:
      "Keeps recent mic and speaker audio in memory only (zero network traffic while idle) so you can summarize or translate what was just said anytime",
    replayEnable1MinBtn: "Buffer Last 1 Min",
    replayEnable3MinBtn: "Buffer Last 3 Min",
    replayWindowLegend: "Window",
    replayOffShort: "Off",
    replay1MinShort: "1 min",
    replay3MinShort: "3 min",
    replaySummarizeBtn: "Summarize Recent Audio",
    replayProcessingLabel: "Summarizing & translating recent audio...",
    replayHintActive:
      "Summarizes recent key points and questions, and translates foreign speech on demand",
    replayTranslationLabel: "Translation",
    replaySourceBothBadge: "You + Speaker",
    replaySourceMicOnlyBadge: "Mic Only",
    copySummaryAria: "Copy summary to clipboard",
    clearReplayBtn: "Clear",
    floatingTitle: "Replay Summary",
    floatingOpenMainAria: "Open in main window",
    floatingDismissAria: "Dismiss summary card",
    floatingEmptyHint: "No summary available",
  },
  errors: {
    unsupportedKey:
      "This key cannot be assigned as a shortcut. Please press another key.",
    unmodifiedKeyNotAllowed:
      "Single-key shortcuts are only allowed for function keys (F1–F24, etc.). Combine with Ctrl, Alt, or Shift.",
    loadDevicesFailed: (d) => `Failed to load audio devices: ${d}`,
    toggleNcFailed: (d) => `Failed to toggle noise cancellation: ${d}`,
    toggleMuteFailed: (d) => `Failed to toggle mic mute: ${d}`,
    switchDeviceFailed: (d) => `Failed to switch audio device: ${d}`,
    switchModelFailed: (d) => `Failed to switch AI model: ${d}`,
    updateDspFailed: (d) => `Failed to update audio parameters: ${d}`,
    switchSpeakerFailed: (d) => `Failed to switch reference speaker: ${d}`,
    updateVoiceGateFailed: (d) => `Failed to update Voice Isolation: ${d}`,
    resetVoiceProfileFailed: (d) => `Failed to reset voice profile: ${d}`,
    toggleMicTestFailed: (d) => `Failed to toggle Mic Test: ${d}`,
    switchMonitorModeFailed: (d) => `Failed to switch monitor mode: ${d}`,
    changeMonitorVolFailed: (d) => `Failed to change monitor volume: ${d}`,
    quitFailed: (d) => `Failed to quit application: ${d}`,
    copyClipboardFailed: (d) => `Failed to copy to clipboard: ${d}`,
    switchLanguageFailed: (d) => `Failed to switch language: ${d}`,
  },
};

export function getMessages(locale: Locale): UiMessages {
  return locale === "ja" ? JA_MESSAGES : EN_MESSAGES;
}
