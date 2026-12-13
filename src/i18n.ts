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
    micInputLabel: string;
    setMuteShortcutAria: string;
    changeMuteShortcutAria: (shortcut: string) => string;
    unmuteBtn: string;
    muteBtn: string;
    meterLabel: string;
    meterAriaLabel: string;
    meterInputRaw: string;
    meterMutedSilence: string;
    meterDenoised: string;
    meterBypassRaw: string;
    meterMutedAria: string;
    mutedAlert: string;
    clipAlert: string;
    bypassNotice: string;
    reductionText: (db: number) => string;
    clipTooltip: string;
  };
  routing: {
    sectionTitle: string;
    testOnlyNotice: string;
    statusVirtualActive: string;
    statusStandaloneTest: string;
    inputMicLabel: string;
    defaultMicOption: string;
    disconnectedSuffix: string;
    defaultSuffix: string;
    recommendedSuffix: string;
    virtualOutLabel: string;
    noVirtualOutOption: string;
    recommendedVirtualPrefix: string;
    driverMissingTitle: string;
    driverSpinnerAria: string;
    driverInstallingBtn: string;
    driverInstallMacBtn: string;
    driverInstallLinuxBtn: string;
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
    autostartHint: (isMac: boolean) => string;
    shortcutsGroup: string;
    shortcutsAiSubgroup: string;
    unassigned: string;
    shortcutToggleNc: string;
    shortcutToggleMute: string;
    shortcutToggleDictation: string;
    shortcutCancelDictation: string;
    shortcutSummarizeReplay: string;
    recordingPrompt: string;
    recordBtn: string;
    shortcutClickToChange: string;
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
    diagCpuLoad: string;
    diagLatency: string;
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
      sectionGroup: string;
      entryTitle: string;
      statusOff: string;
      statusReady: (provider: string) => string;
      statusNeedsKey: (provider: string) => string;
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
        customQwen9bHint: string;
        customGemma12b: string;
        customGemma12bHint: string;
        customQwen35b: string;
        customQwen35bHint: string;
        customLlama4: string;
        customLlama4Hint: string;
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
      vocabSectionTitle: string;
      vocabCountBadge: (count: number) => string;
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
    setDictationShortcutAria: string;
    changeDictationShortcutAria: (shortcut: string) => string;
    setReplayShortcutAria: string;
    changeReplayShortcutAria: (shortcut: string) => string;
    startBtn: string;
    finishBtn: string;
    cancelBtn: string;
    recordingControlsAria: string;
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
  docTitle: "Shizuka · マイクノイズキャンセリング",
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
    reconnectingStream: "オーディオストリームを自動復旧しています…",
  },
  hero: {
    title: "ノイズキャンセリング",
    stateOn: "ON",
    stateBypass: "スルー",
    micMutedLabel: "マイクミュート中",
    micLiveLabel: "マイク送信中",
    micInputLabel: "マイク入力",
    setMuteShortcutAria: "ショートカット設定（マイクミュート）",
    changeMuteShortcutAria: (s) => `マイクミュートのショートカットを変更（現在: ${s}）`,
    unmuteBtn: "ミュート解除",
    muteBtn: "ミュート",
    meterLabel: "音声レベル",
    meterAriaLabel: "処理前の入力音とノイズ除去後の音声レベル",
    meterInputRaw: "処理前",
    meterMutedSilence: "ミュート中 (無音送信)",
    meterDenoised: "ノイズ除去後",
    meterBypassRaw: "スルー出力 (未処理)",
    meterMutedAria: "ミュート",
    mutedAlert: "マイクミュート中",
    clipAlert: "音割れ",
    bypassNotice: "スルー（未処理）",
    reductionText: (db) => (db >= 2 ? `低減 −${db} dB` : "低減 0 dB"),
    clipTooltip: "入力または出力がリミッターに達しました。入力ゲインを下げてください。",
  },
  routing: {
    sectionTitle: "入出力",
    testOnlyNotice: "テストのみ（通話出力オフ）",
    statusVirtualActive: "仮想マイク出力中",
    statusStandaloneTest: "単体テストモード",
    inputMicLabel: "マイク",
    defaultMicOption: "既定のマイク（自動）",
    disconnectedSuffix: "(未接続)",
    defaultSuffix: "（既定）",
    recommendedSuffix: "（推奨）",
    virtualOutLabel: "出力先",
    noVirtualOutOption: "出力しない（マイクテストのみ）",
    recommendedVirtualPrefix: "★推奨 [仮想] ",
    driverMissingTitle: "仮想マイクが未導入です（会議アプリ連携用）：",
    driverSpinnerAria: "ドライバをセットアップ中",
    driverInstallingBtn: "公式ドライバをセットアップ中…",
    driverInstallMacBtn: "Shizuka Virtual Mic (MIT) を導入",
    driverInstallLinuxBtn: "Shizuka Virtual Mic を作成",
    driverInstallWinBtn: "仮想マイクドライバを自動インストール",
  },
  tuning: {
    sectionTitle: "音質チューニング",
    aiModelLegend: "処理モード",
    modelStandard: "高精度",
    modelLowLatency: "超低遅延",
    presetLegend: "強さ",
    presetNatural: "自然",
    presetBalanced: "標準",
    presetMax: "強め",
    attenLabel: "最大ノイズ減衰量",
    attenUnlimited: "無制限 (100 dB)",
    inputGainLabel: "マイク入力ゲイン補正",
    hpfTitle: "低音ノイズカット",
    hpfHint: "机やアームの振動、息が当たる音などの低い雑音を軽減",
    agcTitle: "自動音量調整",
    agcHint: "話している間だけ、声の大きさを聞き取りやすい音量にそろえます",
    aecTitle: "エコー除去",
    aecHint: "スピーカーから聞こえる声や音をマイクが拾うのを防止",
    aecPausedInTest: "テスト中停止",
    aecActiveWithErle: (erleDb) => `稼働中 −${erleDb} dB`,
    aecActive: "稼働中",
    aecStandby: "待機中",
    aecSpeakerLabel: "使用中のスピーカー",
    aecDefaultSpeakerOption: "既定のスピーカー（自動）",
    aecMacPermissionHint:
      "初回有効化時のみ macOS のシステム音声録音の許可が必要です（macOS 14.2+）",
    vadTitle: "無音時の自動消音",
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
    voiceEnrolledStatus: "声の特徴を記憶済み",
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
    modeDenoised: "除去後",
    modeRaw: "原音",
    volumeLabel: "マイクテスト出力音量",
    speakerLabel: "テスト再生用スピーカー / ヘッドホン",
    defaultSpeakerOption: "既定のスピーカー / ヘッドホン",
    aiDiag: {
      heading: "AI サウンド診断",
      hint: "5秒間普段通りに話すと、AI が音質やノイズ感を聴いて最適な設定を提案します",
      startBtn: "5秒話して診断する",
      cancelBtn: "キャンセル",
      recordingPrompt: "普段通りに話してください（5秒録音）",
      recordingHint: "録音データはこの診断以外には保存されません",
      analyzingPrompt: "AI が音声と設定バランスを分析しています…",
      nativeAudioBadge: "実音声ヒアリング診断",
      telemetryBadge: "音響メトリクス診断",
      optimalStatus: "現在の設定で最適です（変更不要）",
      recommendedLabel: "推奨される調整項目",
      applyBtn: "推奨設定をワンクリック適用",
      appliedBtn: "適用済み",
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
    closeRunsInBackground: "閉じてもバックグラウンドで動作",
    quitBtn: "終了",
  },
  settings: {
    title: "アプリ設定",
    closeAria: "アプリ設定を閉じる",
    generalGroup: "一般",
    languageLegend: "表示言語",
    languageAuto: "自動",
    autostartTitle: "ログイン時に自動起動",
    autostartHint: (isMac) =>
      `${isMac ? "メニューバー" : "通知領域"}に常駐して起動します`,
    shortcutsGroup: "ショートカット",
    shortcutsAiSubgroup: "AI アシスト",
    unassigned: "未割当",
    shortcutToggleNc: "ノイズ除去",
    shortcutToggleMute: "マイクミュート",
    shortcutToggleDictation: "音声入力",
    shortcutCancelDictation: "音声入力をキャンセル",
    shortcutSummarizeReplay: "聞き逃し要約",
    recordingPrompt: "キーを入力 (Esc)",
    recordBtn: "設定",
    shortcutClickToChange: "クリックして変更",
    clearNcAria: "ノイズ除去のショートカットを解除",
    clearMuteAria: "マイクミュートのショートカットを解除",
    clearDictationAria: "AI 音声入力のショートカットを解除",
    clearCancelDictAria: "音声入力キャンセルのショートカットを解除",
    clearSummarizeReplayAria: "聞き逃し要約のショートカットを解除",
    shortcutSoundTitle: "切替時の確認音",
    shortcutSoundHint: (isMac) =>
      `ショートカットや${isMac ? "メニューバー" : "通知領域"}からの切替時に控えめな確認音を鳴らします`,
    diagnosticsGroup: "診断情報",
    diagPipelineStatus: "パイプライン状態",
    diagStateRunning: "稼働中",
    diagStateWaiting: "再接続待ち",
    diagStateReconnecting: "再接続中",
    diagStateStopped: "停止中",
    diagClockSync: "クロック同期",
    diagReconnects: "自動復旧回数",
    diagReconnectValue: (count) => `${count} 回`,
    diagSampleRate: "サンプルレート",
    diagInputDrops: "入力ドロップ",
    diagOutputUnderruns: "出力アンダーラン",
    diagCpuLoad: "CPU 負荷",
    diagLatency: "処理遅延",
    diagCopiedBtn: "コピーしました",
    diagCopyBtn: "診断情報をコピー",
    updatesGroup: "アップデート",
    updateChecking: "更新を確認しています…",
    updateAvailable: (version, _isPortable) => `v${version} が利用可能です`,
    updateUpToDate: "最新バージョンです",
    updateCheckPrompt: "未確認",
    updateCheckingSpinnerAria: "アップデートを確認中",
    updateCheckBtn: "更新を確認",
    updateInstallingProgress: "インストールを適用しています…",
    updateDownloadingProgress: "アップデートをダウンロード中…",
    updatePortableHint:
      "ポータブル版は自動上書きに対応していないため、GitHub Releases から最新版を取得してください。",
    openReleasesBtn: "Releases ページを開く",
    updateApplyingBtn: "アップデートを適用中…",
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
      sectionGroup: "AI アシスト",
      entryTitle: "AI アシスト設定",
      statusOff: "オフ（完全ローカル動作）",
      statusReady: (provider) => `有効 · ${provider}`,
      statusNeedsKey: (provider) => `API キー未設定 · ${provider}`,
      subscreenTitle: "AI アシスト設定",
      enableTitle: "AI アシストを有効にする",
      enableHint:
        "音声入力・聞き逃し要約・サウンド診断を使えます。使うときだけ外部と通信します",
      providerGroup: "接続",
      providerLegend: "AI プロバイダ",
      providerGemini: "Gemini",
      providerOpenAi: "OpenAI",
      providerClaude: "Claude",
      providerCustom: "互換 URL",
      apiKeyLabel: "API キー",
      apiKeyOptionalLabel: "API キー（任意）",
      keyConfiguredStatus: "設定済み",
      sttKeyConfiguredStatus: "設定済み",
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
      modelCustomOption: "カスタムモデル名を入力…",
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
        customQwen9bHint: "バランスが良く軽快に動作するローカル定番モデル",
        customGemma12b: "gemma4:12b (Ollama Gemma 4)",
        customGemma12bHint: "自然な日本語・英語表現に強い Google Gemma 4 モデル",
        customQwen35b: "qwen3.6:35b-a3b (高速MoE)",
        customQwen35bHint: "高速な MoE アーキテクチャの上位ローカルモデル",
        customLlama4: "llama4:scout (Llama 4)",
        customLlama4Hint: "汎用性の高い Llama 4 軽量マルチモーダルモデル",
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
      sttKeyLabel: "音声認識用 API キー（任意）",
      saveConnectionBtn: "設定を保存",
      savedConnectionToast: "接続設定を保存しました",
      testBtn: "接続テスト",
      testingBtn: "確認中…",
      behaviorGroup: "動作",
      autoPasteTitle: "カーソル位置へ自動ペースト",
      autoPasteHint: "OFF 時はクリップボードへのコピーと完了音のみ行います",
      muteVirtTitle: "音声入力中は通話をミュート",
      muteVirtHint: "通話相手に独り言が聞こえないようにします",
      floatingCardTitle: "要約を小さなウィンドウで表示",
      floatingCardHint: "他のアプリの手前に表示します（OFF の時は Shizuka 内のみ）",
      replayLegend: "聞き逃し要約の音声保持",
      replayOff: "オフ",
      replay1Min: "1 分",
      replay3Min: "3 分",
      vocabSectionTitle: "マイ辞書・追加の指示",
      vocabCountBadge: (count) => `${count} 語`,
      dictLabel: "マイ辞書",
      dictHint:
        "間違えやすい人名・専門用語を登録しておくと、音声入力時にその表記を優先します",
      dictWordLabel: "単語",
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
        "API キーはこの端末内の保護領域にのみ保存され、診断コピー等に含まれることはありません",
    },
  },
  aiAssist: {
    dictationTitle: "音声入力",
    soloMuteBadge: "通話マイク消音中",
    assignShortcutBtn: "ショートカット設定",
    setDictationShortcutAria: "ショートカット設定（音声入力）",
    changeDictationShortcutAria: (s) =>
      `音声入力のショートカットを変更（現在: ${s}）`,
    setReplayShortcutAria: "ショートカット設定（聞き逃し要約）",
    changeReplayShortcutAria: (s) =>
      `聞き逃し要約のショートカットを変更（現在: ${s}）`,
    startBtn: "音声入力を開始",
    finishBtn: "完了して変換",
    cancelBtn: "キャンセル",
    recordingControlsAria: "音声入力の録音コントロール",
    recordingLabel: "話し終えたら「完了して変換」を押してください",
    processingLabel: "テキストに変換しています…",
    autoPasteHintOn: "カーソル位置へ直接入力します",
    autoPasteHintOff: "クリップボードへコピーします",
    modeLegend: "出力スタイル",
    modeStandard: "標準",
    modePolite: "丁寧語",
    modeEnglish: "英語翻訳",
    modeCustom: "カスタム",
    modeStandardDesc: "言い淀みを省き、読みやすい文章に整えます",
    modePoliteDesc: "チャットやメール向けの自然な丁寧語に整えます",
    modeEnglishDesc: "話した内容を自然で伝わりやすい英語に翻訳します",
    modeCustomDesc: "AI アシスト設定の「追加の指示文」に沿って書き換えます",
    openDictSettingsBtn: "辞書・オプション",
    historyTitle: "最近の変換",
    clearHistoryBtn: "クリア",
    emptyHistoryHint:
      "変換したテキストはここに一時表示され、ワンクリックで再コピーできます（アプリ終了時に消去されます）",
    copyEntryAria: "テキストをクリップボードにコピー",
    copiedFeedback: "コピー済み",
    durationSecLabel: (sec) => `${sec}秒`,
    replayTitle: "聞き逃し要約",
    replayBufferedBadge: (mmSs) => `直近 ${mmSs} 保持中`,
    replayOffBadge: "オフ",
    replayOffHint: "音声を保持・送信しません",
    replayEnable1MinBtn: "直近1分を保持",
    replayEnable3MinBtn: "直近3分を保持",
    replayWindowLegend: "保持時間",
    replayOffShort: "オフ",
    replay1MinShort: "1分",
    replay3MinShort: "3分",
    replaySummarizeBtn: "直近の会話を要約",
    replayProcessingLabel: "直近の会話を要約しています…",
    replayHintActive: "要点と翻訳をまとめて表示します",
    replayTranslationLabel: "翻訳",
    replaySourceBothBadge: "自分 + 相手",
    replaySourceMicOnlyBadge: "マイクのみ",
    copySummaryAria: "要約をクリップボードにコピー",
    clearReplayBtn: "クリア",
    floatingTitle: "聞き逃し要約",
    floatingOpenMainAria: "メイン画面で開く",
    floatingDismissAria: "このウィンドウを閉じる",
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
  docTitle: "Shizuka · Microphone Noise Cancellation",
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
    audioTab: "Audio",
    aiTab: "AI Assist",
  },
  banners: {
    waitingMicPrefix: "Waiting for Microphone: ",
    waitingNamedMic: (name) =>
      `Will resume automatically when "${name}" is reconnected.`,
    waitingAnyMic: "Will resume automatically when a microphone is connected.",
    reconnectingStream: "Reconnecting audio stream…",
  },
  hero: {
    title: "Noise Cancellation",
    stateOn: "ON",
    stateBypass: "Bypass",
    micMutedLabel: "Mic Muted",
    micLiveLabel: "Mic Active",
    micInputLabel: "Mic input",
    setMuteShortcutAria: "Set shortcut: mic mute",
    changeMuteShortcutAria: (s) => `Change mic mute shortcut (current: ${s})`,
    unmuteBtn: "Unmute",
    muteBtn: "Mute",
    meterLabel: "Voice level",
    meterAriaLabel: "Unprocessed input and denoised voice level",
    meterInputRaw: "Unprocessed",
    meterMutedSilence: "Muted (Sending Silence)",
    meterDenoised: "Noise Cancelled",
    meterBypassRaw: "Bypass (Unprocessed)",
    meterMutedAria: "Muted",
    mutedAlert: "Mic muted",
    clipAlert: "Clipping",
    bypassNotice: "Bypass (unprocessed)",
    reductionText: (db) => (db >= 2 ? `Reduced −${db} dB` : "Reduced 0 dB"),
    clipTooltip:
      "Input or output reached the limiter ceiling. Lower Mic Input Gain.",
  },
  routing: {
    sectionTitle: "Audio I/O",
    testOnlyNotice: "Test only (call output off)",
    statusVirtualActive: "Virtual Mic Active",
    statusStandaloneTest: "Mic Test Only",
    inputMicLabel: "Input",
    defaultMicOption: "Default Mic (Auto)",
    disconnectedSuffix: "(Disconnected)",
    defaultSuffix: " (Default)",
    recommendedSuffix: " (Recommended)",
    virtualOutLabel: "Output",
    noVirtualOutOption: "None (Mic test only)",
    recommendedVirtualPrefix: "★ Recommended [Virtual] ",
    driverMissingTitle: "Virtual Microphone Not Installed (for Call Apps):",
    driverSpinnerAria: "Installing virtual audio driver",
    driverInstallingBtn: "Setting up virtual driver…",
    driverInstallMacBtn: "Install Shizuka Virtual Mic (MIT)",
    driverInstallLinuxBtn: "Create Shizuka Virtual Mic",
    driverInstallWinBtn: "Install Virtual Mic Driver",
  },
  tuning: {
    sectionTitle: "Sound Tuning",
    aiModelLegend: "Mode",
    modelStandard: "High quality",
    modelLowLatency: "Low latency",
    presetLegend: "Strength",
    presetNatural: "Natural",
    presetBalanced: "Balanced",
    presetMax: "Strong",
    attenLabel: "Max Noise Attenuation",
    attenUnlimited: "Unlimited (100 dB)",
    inputGainLabel: "Mic Input Gain",
    hpfTitle: "Low-Cut Filter",
    hpfHint: "Reduces desk rumble, mic arm vibrations, and breath plosives",
    agcTitle: "Auto gain",
    agcHint: "Levels your speaking volume without boosting background noise",
    aecTitle: "Echo Cancellation",
    aecHint: "Prevents your mic from picking up voices and audio from speakers",
    aecPausedInTest: "Paused in Test",
    aecActiveWithErle: (erleDb) => `Active −${erleDb} dB`,
    aecActive: "Active",
    aecStandby: "Standby",
    aecSpeakerLabel: "Reference Speaker",
    aecDefaultSpeakerOption: "Default Speaker (Auto)",
    aecMacPermissionHint:
      "Requires macOS System Audio Recording permission on first use (macOS 14.2+)",
    vadTitle: "Auto-mute on silence",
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
    modeDenoised: "Denoised",
    modeRaw: "Raw",
    volumeLabel: "Mic test playback volume",
    speakerLabel: "Playback Speaker / Headphones",
    defaultSpeakerOption: "Default Speaker / Headphones",
    aiDiag: {
      heading: "AI Sound Check",
      hint: "Speak naturally for 5 seconds and let AI listen and suggest optimal tuning for your mic and room",
      startBtn: "Speak 5s & Diagnose",
      cancelBtn: "Cancel",
      recordingPrompt: "Speak naturally (recording 5s sample)…",
      recordingHint: "Audio stays in memory only for this diagnosis",
      analyzingPrompt: "Analyzing audio and tuning balance…",
      nativeAudioBadge: "Direct Audio Listening",
      telemetryBadge: "Acoustic Telemetry Analysis",
      optimalStatus: "Current Settings Are Optimal (No Changes Needed)",
      recommendedLabel: "Recommended Adjustments",
      applyBtn: "Apply Recommended Settings",
      appliedBtn: "Applied",
      gainDiffTag: (cur, next) => `Mic input gain ${cur} → ${next} dB`,
      attenDiffTag: (cur, next) => `Max attenuation ${cur} → ${next} dB`,
      hpfDiffTag: (cur, next) =>
        `Low-cut filter ${cur ? "ON" : "OFF"} → ${next ? "ON" : "OFF"}`,
      agcDiffTag: (cur, next) =>
        `Auto gain ${cur ? "ON" : "OFF"} → ${next ? "ON" : "OFF"}`,
      vadDiffTag: (curOn, curDb, nextOn, nextDb) =>
        curOn !== nextOn
          ? `Auto-mute on silence ${curOn ? "ON" : "OFF"} → ${
              nextOn ? `ON (${nextDb} dB)` : "OFF"
            }`
          : `Gate threshold ${curDb} → ${nextDb} dB`,
    },
  },
  footer: {
    closeRunsInBackground: "Runs in background when closed",
    quitBtn: "Quit",
  },
  settings: {
    title: "Settings",
    closeAria: "Close settings",
    generalGroup: "General",
    languageLegend: "Language",
    languageAuto: "Auto",
    autostartTitle: "Launch at login",
    autostartHint: (isMac) =>
      `Starts quietly in the ${isMac ? "menu bar" : "system tray"}`,
    shortcutsGroup: "Shortcuts",
    shortcutsAiSubgroup: "AI Assist",
    unassigned: "Unassigned",
    shortcutToggleNc: "Noise Cancellation",
    shortcutToggleMute: "Mic Mute",
    shortcutToggleDictation: "Voice typing",
    shortcutCancelDictation: "Cancel voice typing",
    shortcutSummarizeReplay: "Quick summary",
    recordingPrompt: "Press keys (Esc)",
    recordBtn: "Record",
    shortcutClickToChange: "Click to change",
    clearNcAria: "Clear Noise Cancellation shortcut",
    clearMuteAria: "Clear Mic Mute shortcut",
    clearDictationAria: "Clear AI Dictation shortcut",
    clearCancelDictAria: "Clear Cancel Dictation shortcut",
    clearSummarizeReplayAria: "Clear Replay Summary shortcut",
    shortcutSoundTitle: "Shortcut chime",
    shortcutSoundHint: (isMac) =>
      `Play a subtle sound when toggling via hotkeys or the ${
        isMac ? "menu bar" : "system tray"
      }`,
    diagnosticsGroup: "Diagnostics",
    diagPipelineStatus: "Pipeline Status",
    diagStateRunning: "Running",
    diagStateWaiting: "Waiting for Device",
    diagStateReconnecting: "Reconnecting",
    diagStateStopped: "Stopped",
    diagClockSync: "Clock Sync",
    diagReconnects: "Auto-Reconnects",
    diagReconnectValue: (count) => `${count}`,
    diagSampleRate: "Sample Rate",
    diagInputDrops: "Input Drops",
    diagOutputUnderruns: "Output Underruns",
    diagCpuLoad: "CPU Load",
    diagLatency: "Latency",
    diagCopiedBtn: "Copied",
    diagCopyBtn: "Copy Diagnostics",
    updatesGroup: "Updates",
    updateChecking: "Checking for updates…",
    updateAvailable: (version, _isPortable) => `v${version} is available`,
    updateUpToDate: "You're up to date",
    updateCheckPrompt: "Not checked yet",
    updateCheckingSpinnerAria: "Checking for updates",
    updateCheckBtn: "Check",
    updateInstallingProgress: "Installing update…",
    updateDownloadingProgress: "Downloading update…",
    updatePortableHint:
      "Portable builds cannot auto-update in place. Download the latest release from GitHub Releases.",
    openReleasesBtn: "Open Releases Page",
    updateApplyingBtn: "Applying update…",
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
      sectionGroup: "AI Assist",
      entryTitle: "AI Assist Settings",
      statusOff: "Off (100% local)",
      statusReady: (provider) => `Enabled · ${provider}`,
      statusNeedsKey: (provider) => `API Key Needed · ${provider}`,
      subscreenTitle: "AI Assist Settings",
      enableTitle: "Enable AI Assist",
      enableHint:
        "Unlocks dictation, replay summaries, and sound diagnosis. Zero network traffic while idle",
      providerGroup: "Connection",
      providerLegend: "Provider",
      providerGemini: "Gemini",
      providerOpenAi: "OpenAI",
      providerClaude: "Claude",
      providerCustom: "Custom",
      apiKeyLabel: "API Key",
      apiKeyOptionalLabel: "API Key (optional)",
      keyConfiguredStatus: "Configured",
      sttKeyConfiguredStatus: "Configured",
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
      modelCustomOption: "Custom model ID…",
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
        customQwen9bHint: "Well-balanced, popular local model for Ollama",
        customGemma12b: "gemma4:12b (Ollama Gemma 4)",
        customGemma12bHint: "Strong multilingual phrasing with Google Gemma 4",
        customQwen35b: "qwen3.6:35b-a3b (Fast MoE)",
        customQwen35bHint: "Fast Mixture-of-Experts model for higher accuracy",
        customLlama4: "llama4:scout (Llama 4)",
        customLlama4Hint: "Versatile lightweight Llama 4 multimodal model",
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
      sttKeyLabel: "STT API Key (optional)",
      saveConnectionBtn: "Save Settings",
      savedConnectionToast: "Connection settings saved",
      testBtn: "Test Connection",
      testingBtn: "Testing…",
      behaviorGroup: "Behavior",
      autoPasteTitle: "Auto-paste at cursor",
      autoPasteHint: "When off, copies formatted text to clipboard only",
      muteVirtTitle: "Mute call mic while dictating",
      muteVirtHint: "Prevents call participants from hearing you while dictating",
      floatingCardTitle: "Show summary in a mini window",
      floatingCardHint: "Floats above other apps. When off, shows in Shizuka only",
      replayLegend: "Recent audio to keep",
      replayOff: "Off",
      replay1Min: "1 min",
      replay3Min: "3 min",
      vocabSectionTitle: "Vocabulary & Instructions",
      vocabCountBadge: (count) => (count === 1 ? "1 term" : `${count} terms`),
      dictLabel: "Custom Vocabulary",
      dictHint:
        "Register names or technical terms so dictation prefers your exact spelling",
      dictWordLabel: "Term",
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
        "API keys are stored securely on this device and never included in diagnostics",
    },
  },
  aiAssist: {
    dictationTitle: "Voice Typing",
    soloMuteBadge: "Call mic muted",
    assignShortcutBtn: "Set shortcut",
    setDictationShortcutAria: "Set shortcut: voice typing",
    changeDictationShortcutAria: (s) =>
      `Change voice typing shortcut (current: ${s})`,
    setReplayShortcutAria: "Set shortcut: quick summary",
    changeReplayShortcutAria: (s) =>
      `Change quick summary shortcut (current: ${s})`,
    startBtn: "Start voice typing",
    finishBtn: "Finish",
    cancelBtn: "Cancel",
    recordingControlsAria: "Voice dictation recording controls",
    recordingLabel: "Click Finish when done speaking",
    processingLabel: "Transcribing audio…",
    autoPasteHintOn: "Types directly at your cursor",
    autoPasteHintOff: "Copies to clipboard when done",
    modeLegend: "Formatting Style",
    modeStandard: "Standard",
    modePolite: "Polite",
    modeEnglish: "English",
    modeCustom: "Custom",
    modeStandardDesc: "Removes fillers and adds natural punctuation",
    modePoliteDesc: "Polishes into courteous business phrasing",
    modeEnglishDesc: "Translates speech into natural, clear English",
    modeCustomDesc: "Follows your Custom Instructions in AI Assist Settings",
    openDictSettingsBtn: "Options",
    historyTitle: "Recent History",
    clearHistoryBtn: "Clear",
    emptyHistoryHint:
      "Recent transcriptions stay in memory for one-click copying and are cleared when Shizuka exits",
    copyEntryAria: "Copy text to clipboard",
    copiedFeedback: "Copied",
    durationSecLabel: (sec) => `${sec}s`,
    replayTitle: "Quick Summary",
    replayBufferedBadge: (mmSs) => `${mmSs} buffered`,
    replayOffBadge: "Off",
    replayOffHint: "Off: nothing recorded or sent",
    replayEnable1MinBtn: "Buffer Last 1 Min",
    replayEnable3MinBtn: "Buffer Last 3 Min",
    replayWindowLegend: "Window",
    replayOffShort: "Off",
    replay1MinShort: "1 min",
    replay3MinShort: "3 min",
    replaySummarizeBtn: "Summarize recent audio",
    replayProcessingLabel: "Summarizing recent audio…",
    replayHintActive: "Shows key points and translation",
    replayTranslationLabel: "Translation",
    replaySourceBothBadge: "You + Speaker",
    replaySourceMicOnlyBadge: "Mic Only",
    copySummaryAria: "Copy summary to clipboard",
    clearReplayBtn: "Clear",
    floatingTitle: "Replay Summary",
    floatingOpenMainAria: "Open in main window",
    floatingDismissAria: "Close mini window",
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
