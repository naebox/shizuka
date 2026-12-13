# 更新履歴 / Changelog

**Shizuka** の各バージョンにおける主な新機能・改善・不具合修正の記録です（日本語・英語併記）。  
Release history of key features, improvements, and bug fixes across **Shizuka** versions (bilingual Japanese & English).  
新しいバージョンをリリースする際は、必ず本ファイルに該当バージョンのセクション（`## [X.Y.Z]`、`### 主な変更点` および `### What's Changed`）を追記します（CI およびリリースワークフローで自動検証・GitHub Releases へ自動反映されます）。

---

## [0.10.0] (2026-12-13) — Linux（PipeWire / PulseAudio・Wayland / X11）正式対応 / Full Linux Support (PipeWire / PulseAudio & Wayland / X11)

### 主な変更点
- **Linux（PipeWire / PulseAudio 環境）に正式対応（AppImage・`.deb` パッケージ配布＆自動更新対応）**
  - PipeWire（`pipewire-pulse`）および PulseAudio 上の物理マイク・スピーカー・仮想マイクを分かりやすいデバイス名で自動検出し、低遅延（10ms）のリアルタイム AI ノイズ除去・周囲の話し声カット・自動ミュート・マイクテストが Windows / macOS と同等に動作します。
- **Linux 向けワンクリック仮想マイク作成（管理者パスワード・再起動不要）**
  - アプリ内の「Shizuka Virtual Mic を作成」ボタン 1 つで `Shizuka Virtual Mic` を即座に作成・自動接続し、PipeWire（`~/.config/pipewire/pipewire.conf.d/99-shizuka-virtual-mic.conf`）または PulseAudio（`~/.config/pulse/default.pa`）に設定を永続化します。
- **Linux でのエコー除去（WebRTC AEC3）＆ AI アシスト連携に対応**
  - スピーカーの `.monitor` ソースからリアルタイムにループバック音声を取得する Linux ネイティブのエコー除去（AEC3）に対応しました。
  - AI 音声入力のクリップボードコピーおよび自動ペーストを Wayland（`wl-copy`・`wtype` / `ydotool`）および X11（`xclip` / `xsel`・`xdotool`）の両環境に対応しました。

### What's Changed
- **Added Full Linux Support (PipeWire / PulseAudio & AppImage / `.deb` Releases)**
  - Added a native low-latency Linux audio backend (`libpulse` / `pipewire-pulse`) with human-readable device names, full DeepFilterNet3 noise cancellation, CAM++ voice isolation, VAD auto-mute, and live A/B mic testing across PipeWire and PulseAudio desktops, with signed AppImage auto-updates.
- **One-Click Virtual Microphone Setup on Linux (No Root Password or Reboot Required)**
  - Clicking **Create Shizuka Virtual Mic** immediately creates and connects `Shizuka Virtual Mic` via `pactl` and persists the virtual mic configuration under `~/.config/pipewire/pipewire.conf.d/99-shizuka-virtual-mic.conf` (or `~/.config/pulse/default.pa` on PulseAudio).
- **Linux Echo Cancellation (WebRTC AEC3) & Wayland / X11 AI Assist Support**
  - Added Linux speaker loopback capture from the target speaker's `.monitor` source so WebRTC AEC3 works natively on Linux.
  - Implemented Linux clipboard copy and auto-paste for AI Voice Typing on both Wayland (`wl-copy`, `wtype` / `ydotool`) and X11 (`xclip` / `xsel`, `xdotool`).

---

## [0.9.1] (2026-12-13) — 語頭の子音（さ行・た行・は行など）の途切れ・消音改善 / Improved Word-Initial Unvoiced Consonant Preservation

### 主な変更点
- **「無音時の自動消音」を有効にした状態で話し始めの子音が消えたり途切れたりする現象を修正**
  - 前置き（フィラー）なしで「そ」「す」「た」「は」など息や摩擦から始まる言葉を話した際、語頭の子音（「s」「t」「h」など）がマウスクリックや雑音と誤認されて消音され、後続の母音だけが急に聞こえる問題を解消しました。
  - 話し始めを少しだけ先読みして語頭の子音から自然に通すよう改善し、単発のキーボード打鍵・マウスクリック・スクロール音・空調やファンなどの環境ノイズでは誤って開かない精度を維持しています。
  - 無音時の自動消音がオフのときは先読み遅延をかけず、これまで通りの低遅延で動作します。

### What's Changed
- **Fixed Dropped or Clipped Word-Initial Consonants When "Auto-mute on silence" Is Enabled**
  - Resolved an issue where starting a sentence directly with unvoiced consonants such as `/s/`, `/t/`, or `/h/` (without a voiced filler) could be mistaken for a click or background scrape, muting the initial consonant and letting only the following vowel pop in abruptly.
  - Added short speech-onset look-back and improved fricative onset detection so word-initial consonants come through cleanly from the very start, while continuing to block keyboard typing, mouse clicks, scroll-wheel ticks, and steady fan noise.
  - When "Auto-mute on silence" is turned off, the look-back buffer is bypassed with zero extra latency.

---

## [0.9.0] (2026-12-03) — メイン画面・設定画面の全面デザイン刷新（和紙・墨トーン統一）＆ レイアウト安定化 / Full Main & Settings UI Redesign (Washi & Sumi Aesthetic) & Zero-Shift Layout

### 主な変更点
- **メイン画面を「和紙・墨の精密音響計器シート」へ全面刷新**
  - 浮き上がったカード外枠・押せない装飾バッジ・ネオン発光・揺れや点滅のアニメーションを一掃し、`1px` の水平ヘアラインと余白で構成する静かな一枚シートへ刷新しました。
  - 音声レベル表示を、1本のトラック上に「処理前の音（淡墨）」と「除去後の声（濃墨）」を重ね合わせるメーターへ変更し、削ぎ落とされた雑音量をひと目で把握できるようにしました。
  - 通常稼働時は余計なバッジを出さず静かに保ち、ミュート・通話マイク消音・スルー（未処理）・音割れ・テストのみ（通話出力オフ）など注意が必要な状態だけを明確にお知らせします。
- **設定画面（アプリ設定・AI アシスト設定・更新履歴）の再設計と全画面の色調統一**
  - 設定画面を項目グループごとのカード＋`1px` 区切り線へ整理し、「AI アシスト設定」を独立セクションへ分離しました。また診断情報（`CPU 負荷`・`処理遅延` を集約）やマイ辞書・追加指示を折りたたみ式にすることで一覧性を高めました。
  - ライトモードでの設定画面・更新履歴・小さなウィンドウの色合いをメイン画面と同じ清潔な和紙トーン（`#f7f7f5` 地＋白カード）へ統一し、ダークモードでもカードと操作部品の明暗差が自然に見えるよう調整しました。
- **音声入力・聞き逃し要約・ショートカット導線の改善**
  - 音声入力の録音中 UI を「完了して変換 ↵」と「キャンセル」が分かりやすいカプセルバーへ改善し、聞き逃し要約も保持時間切替（`オフ` / `1分` / `3分`）＋要約ボタンの2段構成に統一しました。
  - ミュート行に左ラベル「マイク入力」を常設してショートカット未設定時の空白を解消し、各リンクに常時控えめな下線を付けて、未設定・設定済みのどちらからでも該当ショートカットの変更箇所へ直接ジャンプできるようにしました。
  - 「フローティング小窓」の名称をわかりやすい「小さなウィンドウ」へ改め、ウィンドウ四隅の背景はみ出しと二重枠線を修正しました。
- **状態切替時の画面の縦ズレ（レイアウトシフト）を全面解消**
  - 音声入力の開始・終了やミュート切替、聞き逃し要約、各チューニング項目の ON/OFF 切替時に文字やボタンが微妙に上下へズレる現象をアプリ全体で解消しました。

### What's Changed
- **Redesigned Main Window as a Calm Washi & Sumi Precision Audio Sheet**
  - Replaced floating card borders, non-interactive status pills, neon LED glows, and oscillating/pulsing animations with a clean single-sheet layout divided by `1px` horizontal hairlines.
  - Introduced a **Superimposed Voice Level Meter** that layers denoised voice (crisp ink) directly over raw mic input (pale ink) on a single track so you can see the silenced noise gap at a glance.
  - Stays quiet during normal operation and surfaces clear notices only when attention is needed—such as **Mic muted**, **Call mic muted**, **Bypass (unprocessed)**, **Clipping**, or **Test only (call output off)**.
- **Redesigned Settings Dialog & Unified Light/Dark Surface Palette**
  - Reorganized **Settings**, **AI Assist Settings**, and **Release Notes** into clean grouped cards with `1px` cell dividers, separated **AI Assist Settings** from **General**, and made **Diagnostics** (now including **CPU Load** and **Latency**) and **Custom Vocabulary** collapsible.
  - Unified Light mode across Settings, Release Notes, and the mini summary window to match the main window's crisp Washi paper ground (`#f7f7f5`) and white cards (`#ffffff`), with balanced 4-layer elevation in Dark mode.
- **Refined Voice Typing Capsule, Quick Summary & Direct Shortcut Navigation**
  - Redesigned the active Voice Typing bar with grouped **Finish ↵** and **Cancel** buttons, and unified **Quick Summary** into an always-visible `Off / 1 min / 3 min` selector paired with a full-width action button.
  - Added a persistent **Mic input** row label for balanced layout when shortcuts are unassigned, added subtle persistent underlines to all inline action links, and enabled clicking any shortcut label (assigned or unassigned) to jump directly to that keycap in Settings.
  - Renamed **Floating Summary Card** to **Mini Window** (`Show summary in a mini window`) and fixed corner background bleed on frameless windows.
- **Eliminated State-Switch Layout Shifts Across the Entire App**
  - Locked row heights and button/status widths across idle, recording, processing, mute, bypass, clipping, and DSP toggles so text and controls never shift by even a pixel during state transitions.

---

## [0.8.0] (2026-12-01) — AI アシスト機能（音声入力・聞き逃し要約・サウンド診断）＆ 画面・音声安定性の改善 / Opt-in AI Assist (Voice Dictation, Replay Summary & Sound Check) & UI Refinements

### 主な変更点
- **完全オプトインの「AI アシスト連携」を追加（初期状態は完全ローカル・外部通信ゼロ）**
  - 設定画面から有効化した時のみ利用でき、Google Gemini・OpenAI・Anthropic Claude・OpenAI 互換エンドポイント（Ollama 等のローカル LLM 含む）に対応しました。
  - API キーは設定ファイルや診断コピーには一切含めず、Windows 資格情報マネージャー（macOS は所有者限定の専用保管庫）で安全に管理します。
- **新機能「AI 音声入力」（通話中の独り言ミュート・出力スタイル切替・用語辞書）**
  - ノイズ除去後のクリアな音声を使い、`標準`・`丁寧語`・`英語翻訳`・`カスタム` の出力スタイルで言い淀みを省いた自然な文章へ変換し、クリップボード保存やカーソル位置への自動ペーストを行えます。
  - 録音中は通話相手への仮想マイク出力だけを自動で一時ミュートできるため、会議中でも相手に声を聞かれずに音声メモ・チャット下書きが可能です（グローバルショートカット・操作音対応）。
- **新機能「聞き逃し要約・翻訳」（直近 1〜3 分のオンメモリ保持 ＆ フローティング小窓）**
  - 保持時間（`1分` / `3分`）を有効にすると、自分の声とスピーカー側の相手音声をメモリ上だけに循環保持し（イヤホン通話時でもエコー除去をバイパスしたまま相手音声を取得）、ワンクリックまたはショートカットで直近の要点整理や外国語発話の翻訳を表示できます。
  - オプションの「フローティング小窓で表示」を ON にすると、通話アプリや作業画面からフォーカスを奪わずに画面端へコンパクトな最前面カードを表示します。
- **「マイクテスト」内に「AI サウンド診断（5秒録音）」を追加**
  - 5秒間普段通りに話すだけで、音量バランスやノイズ感・クリッピング有無を分析し、現在のマイクに合う推奨設定をワンクリックで適用できます。
- **タイポグラフィ刷新・画面揺れ防止・クロック同期補正の安定化**
  - アプリ全体のフォントを `Inter Variable` + `Noto Sans JP Variable`（オフライン同梱）に刷新し、タイトルバーへのブランド表記追加やセレクトボックスの縦位置・ホイールスクロール性を改善しました。
  - ライブ状態バッジの折り返しによる画面の上下揺れを解消し、ストリーム起動順の見直しと無音クッション即時補充により出力アンダーランやクロック同期補正の過飽和を防ぎました。

### What's Changed
- **Opt-In AI Assist Integration (100% Local & Zero Network Traffic by Default)**
  - Unlocks optional AI tools only when explicitly enabled in Settings, supporting Google Gemini, OpenAI, Anthropic Claude, and custom OpenAI-compatible endpoints (including local Ollama / LM Studio models).
  - Stores API keys securely in Windows Credential Manager (or an owner-only `0600` vault on macOS) and never writes keys to `settings.json` or copied diagnostics.
- **New Feature: AI Voice Dictation with Call-Safe Solo Mute & Custom Vocabulary**
  - Transcribes and refines denoised microphone audio in **Standard**, **Polite**, **English**, or **Custom** styles—removing spoken fillers and copying to the clipboard or auto-pasting at your cursor.
  - Automatically mutes outgoing virtual-mic audio while dictating so you can draft notes or messages mid-call without other participants hearing you, complete with global hotkeys and subtle audio cues.
- **New Feature: Instant 1–3 Min Replay Summary, Translation & Floating Card**
  - Optionally buffers the last `1 min` or `3 min` of mic + remote speaker audio purely in RAM (capturing remote speaker audio even on headphones with Echo Cancellation bypassed) so you can summarize key points, catch missed questions, and translate foreign speech in one click or hotkey press.
  - Includes an optional non-focus-stealing, always-on-top **Floating Summary Card** anchored cleanly at the screen corner.
- **New Feature: 5-Second AI Sound Check in Mic Test**
  - Speak naturally for 5 seconds inside **Mic Test** to analyze voice levels, room noise floor, and clipping headroom, then apply recommended tuning to your active mic profile in one click.
- **Refined Typography, Layout Stability & Clock-Sync Cushion Recovery**
  - Upgraded bundled offline typography to `Inter Variable` + `Noto Sans JP Variable`, restored the `Shizuka` titlebar wordmark, and improved `<select>` alignment and wheel scrolling.
  - Locked live DSP status badges to single-line layout with stable scrollbars to eliminate UI jitter, and reordered stream startup with zero-allocation silent cushion refills to prevent output underruns and `+1500 ppm` drift saturation.

---

## [0.7.1] (2026-11-27) — タイトルバーの一体化・画面表記の整理・macOS スクロール修正 / Unified Titlebar, Cleaner Labels & macOS Scroll Fix

### 主な変更点
- **ウィンドウのタイトルバーと上部ツールバーを一体化**
  - OS 標準タイトルバーの重複する `Shizuka` 表記をなくし、macOS の信号機ボタン／Windows の最小化・閉じるボタンとアプリの操作アイコンを 1 本のスリムな固定バーに統合しました。
  - リアルタイムの `CPU` 使用率と処理遅延（`ms`）の表示を「AI ノイズキャンセリング」カード内へ集約し、上部をよりすっきりとドラッグ移動しやすい構成にしました。
- **モデル選択・レベルメーターの表記をシンプルに整理**
  - AI モデル選択から専門的な型番（`DFN3` / `DFN3-LL`）を外し、`高精度` と `超低遅延` のわかりやすい表記に統一しました。
  - 入力レベルメーターの見出しを `処理前` に簡潔化し、`ノイズ除去後` とひと目で対比できるようにしました。
- **macOS で設定画面を最後までスクロールした際の背面スクロール反応を修正**
  - アプリ設定モーダル（および更新履歴）を下端までスクロールしたときに、後ろのメイン画面まで一緒にスクロールしてしまう問題を修正しました。

### What's Changed
- **Unified Minimal Titlebar & Relocated Live Telemetry**
  - Merged the window titlebar and top toolbar into a single sleek, sticky bar—removing the duplicate `Shizuka` title next to macOS traffic lights and adding integrated minimize/close caption controls on Windows.
  - Moved live `CPU` and latency (`ms`) telemetry into the **AI Noise Cancellation** hero card for a calmer top frame with a wider window drag area.
- **Cleaner Model & Level Meter Labels**
  - Simplified the AI Model selector and section summary to **High Accuracy** and **Low Latency** without internal `DFN3` / `DFN3-LL` model codes.
  - Shortened the raw input meter label to **Unprocessed** so it pairs cleanly with **Noise Cancelled**.
- **Fixed Background Scroll Chaining in Settings on macOS**
  - Fixed an issue on macOS (`WKWebView`) where scrolling to the bottom of the **Settings** or **Release Notes** modal could scroll the underlying main window.

---

## [0.7.0] (2026-11-26) — 英語表示対応＆アプリ内更新履歴ビューア / English Localization & In-App Release Notes

### 主な変更点
- **日本語・英語の多言語表示（i18n）に対応**
  - 初回起動時に OS の表示言語を自動判定（日本語環境は日本語、それ以外は英語）して表示します。
  - 設定画面（右上の歯車アイコン →「一般」）に「表示言語」（`自動` / `日本語` / `English`）を追加し、アプリを再起動することなく画面・通知領域／メニューバーの項目・ツールチップを即座に切り替えられるようにしました。
- **アプリ内で確認できる「更新履歴」ビューアと新着アップデート内容の表示を追加**
  - 設定画面の「アップデート」から、現在および過去バージョンの変更履歴を選択中の言語（日本語／英語）でそのまま閲覧できるようになりました（`GitHub Releases` を開くボタンも併設）。
  - 新しいバージョンが配信されている際は、アップデート適用ボタンの上にそのバージョンの主な変更点をわかりやすく表示します。
- **OS 権限ダイアログ・エラー案内・ドキュメントの英語対応**
  - macOS のマイクおよびシステム音声録音の権限確認ダイアログ、仮想マイク導入案内、ショートカット・自動更新の各種エラーメッセージを日英両言語に対応させました。
  - 英語版の説明書（[README.en.md](./README.en.md)）を追加し、変更履歴および GitHub Releases の案内を日英併記に統一しました。

### What's Changed
- **Full English & Japanese Localization (i18n)**
  - Automatically detects your OS display language on startup (Japanese on `ja*` systems, English everywhere else).
  - Added a one-click **Language** selector (`Auto` / `日本語` / `English`) under **Settings → General** that updates the entire window, system tray / menu bar items, and tooltips immediately without restarting.
- **In-App Release Notes Viewer & Update Preview**
  - Added a **Release Notes** viewer under **Settings → Updates** so you can browse current and historical release notes directly inside the app in your selected language (`ja` / `en`), alongside a quick button to open **GitHub Releases**.
  - When a new update is available, its localized highlights are now previewed right inside the update card before installing.
- **Localized macOS Permission Prompts, Setup Messages & Documentation**
  - Localized macOS Microphone and System Audio Recording permission dialogs (`InfoPlist.strings`), virtual driver setup messages, and all shortcut, audio stream, and updater notifications.
  - Added full English documentation ([README.en.md](./README.en.md)) and unified `CHANGELOG.md` and GitHub Releases notes into a bilingual format.

---

## [0.6.0] (2026-11-26) — 周囲の話し声カット（声の自動学習＆本人以外の声の消音） / Automatic Voice Isolation

### 主な変更点
- **新機能「周囲の話し声カット」を追加**
  - スイッチを ON にして普段通り話すだけで、会話の中からあなたの声の特徴を自動で学習・記憶します（事前の録音作業は不要です）。
  - あなたの話し始めは頭切れなく自然に通しつつ、家族の会話やテレビの話し声など「自分以外の声」が入ってきた時は約 0.3 秒で自動消音します。
  - 「えー」「うーん」などの伸ばす相槌や柔らかい語尾でも途切れにくい判定ロックと、声の「覚え直し」ボタン・「カットの厳しさ」スライダーを備えています。
- **声識別処理のバックグラウンド分離と低遅延化**
  - 声の識別モデル（Apache-2.0 `CAM++`・FP16 圧縮同梱）を低優先度の専用スレッドへ分離し、リアルタイム音声処理やスピーカーでの「マイクテスト」再生に遅れ・反響が生じないよう最適化しました。

### What's Changed
- **New Feature: Automatic Voice Isolation**
  - Simply turn on **Voice Isolation** and talk naturally—Shizuka learns and remembers your voiceprint automatically during everyday conversation with no manual enrollment phrases required.
  - Passes speech onsets cleanly without clipping your first syllable while muting nearby voices, family chatter, or TV dialogue automatically within ~0.3 seconds.
  - Includes turn-level speaker lock and phonetic-spread compensation so sustained filler vowels and soft endings never drop out, along with a **Re-learn** button and **Isolation Strictness** slider.
- **Dedicated Background Speaker Thread for Zero Audio Glitching**
  - Isolated the bundled FP16-compressed Apache-2.0 `CAM++` speaker model onto a low-priority background worker thread so real-time 10 ms audio processing and live **Mic Test** monitoring stay ultra-low-latency and echo-free.

---

## [0.5.0] (2026-11-25) — スピーカー通話向けのエコー除去＆画面表記の刷新 / Echo Cancellation & Clearer UI

### 主な変更点
- **新機能「エコー除去」（`WebRTC AEC3`）を追加**
  - イヤホンやヘッドセットを使わずスピーカーで通話しているとき、スピーカーから出る相手の声やシステム音をマイクが拾ってしまい相手に跳ね返る現象（エコー）を抑えます（Windows WASAPI ループバック／macOS 14.2 以降 CoreAudio Process Tap 対応）。
  - 物理マイクごとにエコー除去の ON / OFF を自動記憶し、アプリ内の「マイクテスト」実行中は自分の声が打ち消されないよう自動で一時バイパスします。
- **クロック同期補正の安定化**
  - 入力マイクと出力先のクロック差を吸収する適応リサンプラ（`DriftController`）の過渡応答を見直し、長時間の通話でも音程の揺れや遅延増加が起きないよう改善しました。
- **わかりやすい日本語表現への統一**
  - アプリ内の各機能名・説明文およびドキュメントを、専門用語に頼らない平易な日本語（「低音ノイズカット」「音量の自動調整」「話していない時は自動ミュート」など）へ刷新しました。

### What's Changed
- **New Feature: Speaker Echo Cancellation (`WebRTC AEC3`)**
  - Prevents remote voices and system audio coming from your speakers from feeding back into your microphone during speakerphone calls (powered by Windows WASAPI Loopback and macOS 14.2+ CoreAudio Process Tap).
  - Remembers Echo Cancellation state per physical microphone and automatically pauses cancellation while **Mic Test** is active so your monitored voice is never self-cancelled.
- **Critically Damped Clock Drift Compensation**
  - Refined the PI `DriftController` transient response between independent microphone and virtual-cable clocks to eliminate pitch warble and latency buildup over multi-hour calls.
- **Clearer In-App Labels & Documentation**
  - Simplified feature titles, hints, and documentation to make audio controls immediately understandable without audio-engineering jargon.

---

## [0.4.4] (2026-11-24) — Windows デバイス名認識の互換性修正 / Windows Device Name Compatibility Fix

### 主な変更点
- **Windows のフルデバイス名表示・一致判定を修正**
  - `cpal 0.17` 環境の Windows でオーディオデバイス名が短縮名になり、以前保存した設定と一致せず「マイク再接続待ち」になる場合があった問題を修正しました（短縮名で保存された設定からの自動引き継ぎにも対応）。

### What's Changed
- **Fixed Full Friendly Device Names & Matching on Windows**
  - Resolved an issue on Windows (`cpal 0.17` WASAPI) where audio endpoints resolved to generic short names instead of full hardware friendly names, preventing false "Waiting for Microphone" states and preserving backward compatibility with previously saved device selections.

---

## [0.4.3] (2026-11-24) — 小さな声・離れたマイクでの集音性を改善 / Quiet & Distant Microphone Sensitivity Fix

### 主な変更点
- **低音量マイク向けの内部レベル自動適正化（`PreDfnNormalizer`）を追加**
  - ダイナミックマイクや少し離れた位置から話した際、AI ノイズ除去が小さな声を雑音と誤認して消してしまう現象を解消しました（最終的な出力音量は変えずに内部の動作レベルのみを適正化します）。
- **自動ミュート・音量自動調整の低音量しきい値を緩和**
  - 小さめの話し声でも語尾が欠けたり途切れたりしないよう、無音判定と自動ゲインの動作下限を見直しました。

### What's Changed
- **Lookahead-Aligned Internal Level Normalization (`PreDfnNormalizer`)**
  - Eliminated `DeepFilterNet3`'s low-level sensitivity dead zone on quiet dynamic or distant microphones by smoothly driving internal inference into the optimal level window while restoring exact unity output gain.
- **Relaxed Low-Level Thresholds for Voice Gate & Auto Gain**
  - Tuned VAD noise gate hysteresis and AGC speech-floor thresholds so quiet voices and trailing syllables are never clipped.

---

## [0.4.2] (2026-11-24) — macOS 仮想マイク導入修正・動作負荷の軽減・アイコン更新改善 / macOS Driver Setup & Performance Improvements

### 主な変更点
- **macOS 仮想マイク（`Shizuka Virtual Mic`）のワンクリック導入を改善**
  - macOS Sonoma 14.4 以降で音声サービスの再読み込みが失敗する場合があった問題を修正し、権限設定とエラー診断ログを強化しました。
- **ストリーム切替時の安定性と 24-bit 機器対応**
  - モデルやデバイスの切り替え時に古い音声ストリームが残らないよう停止処理を改善し、24-bit オーディオインターフェースの入出力に対応しました。
- **CPU 負荷の最適化と Windows アイコン表示の改善**
  - リリースビルドの最適化（LTO）有効化と待機処理の軽量化に加え、Windows でのアップデート後にタスクバー等のアイコンがすぐ更新されるよう改善しました。

### What's Changed
- **Improved One-Click `Shizuka Virtual Mic` Setup on macOS**
  - Fixed `coreaudiod` reload reliability on macOS Sonoma 14.4+ and strengthened file permissions and diagnostic error reporting.
- **Cleaner Stream Teardown & 24-Bit Audio Interface Support**
  - Upgraded to `cpal 0.17`, ensured clean pause-before-drop teardown when switching models or devices, and added native 24-bit (`I24` / `U24`) audio stream support.
- **Lower CPU Usage & Windows Shell Icon Cache Refresh**
  - Enabled release LTO optimizations, reduced idle worker wakeups, and added NSIS post-install shell icon cache refresh hooks on Windows.

---

## [0.4.1] (2026-11-21) — アプリアイコン刷新・省電力化・安定性強化 / New App Icon, Power Efficiency & Hardening

### 主な変更点
- **新しいアプリアイコンへの刷新**
  - アプリアイコンおよび通知領域／メニューバーのアイコンを、「雑音の波形が静かな声へ整う」モチーフのデザインへ一新しました。
- **バックグラウンド常駐時の省電力化と設定保存の軽量化**
  - ウィンドウを閉じて通知領域／メニューバーに常駐している間は画面更新用の通信を完全停止し、スライダー操作時の設定保存もバックグラウンド処理化して動作を軽快にしました。
- **長時間稼働・再接続・終了処理の堅牢化**
  - 複数チャンネル搭載オーディオインターフェースでの単一マイク音量維持、未接続デバイスの明示表示、macOS 仮想マイク停止時の残響防止、およびアプリ終了・更新時の安全な停止処理と診断情報コピー機能を強化しました。

### What's Changed
- **Refreshed Application & Tray Icons**
  - Introduced the new Shizuka emblem depicting noisy waveforms calming into a clean, steady line across app and tray/menu bar icons.
- **Zero Background Polling & Non-Blocking Config Persistence**
  - Paused 20 Hz UI telemetry polling completely whenever the window is hidden to the tray/menu bar, and moved `settings.json` writes onto a debounced background thread.
- **Long-Session Reliability & Multi-Channel Interface Fixes**
  - Preserved unity mic gain on multi-channel XLR interfaces, displayed `(Disconnected)` states explicitly, eliminated residual ring-buffer audio in the macOS HAL driver, and hardened clean shutdown and diagnostics export.

---

## [0.4.0] (2026-11-21) — macOS 仮想マイク事前同梱＆ワンクリック自動アップデート / Bundled macOS Driver & Auto-Updater

### 主な変更点
- **macOS 仮想マイクドライバの事前ビルド同梱**
  - 追加の開発ツール（Xcode Command Line Tools）が入っていない Mac でも、アプリ内のボタンからワンクリック・再起動不要で `Shizuka Virtual Mic` を導入できるようになりました。
- **アプリ内ワンクリック自動アップデート機能を追加**
  - 設定画面から最新バージョンを確認し、電子署名を検証したうえでワンクリックでアップデートできるようになりました（ポータブル版は配布ページへの案内を表示します）。
- **ステレオ和音の操作音と CI / リリース自動検証の整備**
  - ショートカット操作時の効果音を聞き心地のよい和音へ刷新し、チェックサム（`SHA256SUMS.txt`）の自動生成とマルチプラットフォーム自動検証を整備しました。

### What's Changed
- **Prebuilt Universal `Shizuka Virtual Mic` Bundled on macOS**
  - Precompiled the Universal (`arm64` + `x86_64`) MIT CoreAudio HAL driver into macOS release bundles so users can install `Shizuka Virtual Mic` in one click without Xcode Command Line Tools or rebooting.
- **Signed One-Click In-App Auto-Updates**
  - Added Ed25519-verified in-app update checks and one-click installation from Settings (with a direct GitHub Releases link for portable builds).
- **Stereo Harmonic Shortcut Chimes & Automated CI/Release Verification**
  - Refined shortcut feedback cues with subtle stereo harmonic blooms and added automated multi-platform CI checks and `SHA256SUMS.txt` release checksums.

---

## [0.3.0] (2026-11-21) — 音質サポート機能（低音カット・音量自動調整・マイク別記憶）＆ショートカット / Voice Conditioning & Global Shortcuts

### 主な変更点
- **低音ノイズカット（65Hz ハイパスフィルタ）と AI 音質チューニング**
  - 声の自然な響きを保ちながら、机やマイクアームの振動音・息が当たる低い雑音を軽減します。あわせて高音質マイクでの不自然な音量変化や機械音を解消しました。
- **音量の自動調整（オートゲイン）と音割れ（`CLIP`）表示**
  - 話している間だけ聞き取りやすい音量へ自動でそろえ、黙っている間の周囲の雑音は持ち上げない設計にしました。入力が大きすぎて音割れしそうな時は `CLIP` バッジでお知らせします。
- **マイクごとの設定自動記憶とグローバルショートカット**
  - マイクを切り替えた際にマイクごとの調整値を自動で保存・復元する機能と、他のアプリを操作中でも使える「ノイズ除去 ON / OFF」「マイクミュート」のショートカットキー登録機能を追加しました。

### What's Changed
- **65 Hz Low-Cut Filter & Neural Suppression Tuning**
  - Added a zero-allocation Butterworth high-pass filter to cut desk rumble and plosives while keeping vocal warmth intact, and eliminated mid-speech metallic artifacts on high-SNR microphones.
- **VAD-Gated Auto Gain Control (`AGC`) & Clipping Indicator**
  - Levels active speech smoothly without boosting background noise during pauses, paired with a live `CLIP` warning badge when peaks reach the limiter.
- **Per-Microphone Profiles & Global Hotkeys**
  - Automatically remembers DSP settings for each physical microphone and adds customizable system-wide shortcuts (with mic mute and optional sound cues).

---

## [0.2.0] (2026-11-21) — 自動再接続・OS 自動起動・常駐基盤の強化 / Auto-Reconnect, Launch at Login & Tray Foundation

### 主な変更点
- **マイク抜き差し・スリープ復帰時の自動再接続**
  - USB マイクの一時的な切断やスリープ復帰時に自動で再接続し、「システム既定のマイク」選択時は OS 側の既定デバイス変更にも自動追従するよう改善しました。
- **OS ログイン時の自動起動と多重起動防止**
  - PC 起動時にウィンドウを出さず通知領域／メニューバーへ静かに常駐する自動起動設定と、アプリの二重起動防止を追加しました。
- **設定モーダル画面と診断情報コピーの追加**
  - 右上の歯車ボタンから開く設定画面を新設し、自動起動の切り替えや動作状態の確認・診断情報のコピーを行えるようにしました。

### What's Changed
- **Automatic USB Reconnect & Sleep/Wake Recovery**
  - Added stream watchdog recovery for unplugged USB mics and OS sleep/wake transitions, plus automatic tracking when using the OS default microphone.
- **Launch in Background at Login & Single-Instance Guard**
  - Added quiet minimized tray/menu bar autostart on OS login and prevented duplicate app instances.
- **Settings Modal & Diagnostics Copy**
  - Added the Settings modal dialog (`<dialog>`) with autostart controls, live pipeline health counters, and one-click diagnostics copy.

---

## [0.1.0-beta] (2026-11-20) — 初回ベータ版リリース / Initial Beta Release

### 主な変更点
- **端末内で完結するリアルタイム AI マイクノイズキャンセリング（`DeepFilterNet3`）**
  - 「高精度モード」と「超低遅延モード」の切り替え、話していない時の自動ミュート（VAD ゲート）、長時間通話向けのクロック同期補正を実装しました。
- **その場で聞き比べできるマイクテストとワンクリック仮想マイク導入**
  - 「ノイズ除去後」と「生音声」を切り替えられるマイクテスト機能、および Windows（VB-CABLE 公式インストーラ連携）・macOS（MIT ライセンス `Shizuka Virtual Mic`）の仮想マイク導入機能を搭載しました。

### What's Changed
- **On-Device Real-Time AI Microphone Noise Cancellation (`DeepFilterNet3`)**
  - Implemented 48 kHz neural noise suppression with Standard and Low-Latency modes, an auto-mute VAD noise gate, and adaptive clock-drift compensation.
- **Live A/B Mic Test & One-Click Virtual Microphone Setup**
  - Added real-time denoised vs. raw voice monitoring and one-click virtual audio driver setup on Windows (official VB-CABLE integration) and macOS (clean-room MIT `Shizuka Virtual Mic`).
