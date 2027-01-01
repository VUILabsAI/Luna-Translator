<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/lunalingo-logo-rounded-dark.svg" /><img src="docs/assets/lunalingo-logo-rounded.svg" alt="LunaLingo: Live Translation" width="88" height="88" /></picture>&nbsp;&nbsp;&nbsp;<picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/luna-logo-rounded.svg" /><img src="docs/assets/luna-logo-rounded.svg" alt="Luna Translator" width="88" height="88" /></picture>
</p>

<h1 align="center">LunaLingo: Live Translation</h1>

<p align="center"><sub>旧称：<strong>Luna Translator</strong> / <strong>Luna 同传</strong> / <strong>Luna翻译</strong></sub></p>

<p align="center"><strong>世界最速のリアルタイム同時通訳プロダクトを目指して — 最速・最高精度・現場最適の同時通訳プロダクト＆オープンソースソリューション</strong>（VUI Labs / LunaLingo）。Web・iOS・macOS・Linux・Windows・Android 対応のライブ二言語字幕と翻訳音声を提供し、<a href="benchmarks/README.md">FLEURS / RealSI（xCOMET・MetricX-24）公開ベンチマーク</a>で透明に評価できます。</p>

<!-- rankings:hero:start -->
<!-- scripts/readme-badges.mjs で生成。更新する場合は docs/rankings.json を編集して再実行してください。 -->
<p align="center">
  <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/daily?language=TypeScript" alt="Trendshift 公式実績 · TypeScript 日間ランキング" width="260" /></a>
  <br />
  <sub><a href="#ランキング">16 件の GitHub トピックランキングで第1位 · ランキング一覧を見る →</a></sub>
</p>
<!-- rankings:hero:end -->

<p align="center">
  <a href="https://simultrans.vuilabs.ai/welcome/en/?utm_source=github"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-welcome-ja-dark.svg" /><img src="docs/assets/badges/cta-welcome-ja.svg" alt="公式サイトを見る →" height="40" /></picture></a>&nbsp;
  <a href="https://apps.apple.com/us/app/lunalingo-live-translation/id6851758132"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-appstore-ja-dark.svg" /><img src="docs/assets/badges/cta-appstore-ja.svg" alt="App Store で iOS アプリを入手" height="40" /></picture></a>&nbsp;
  <a href="https://play.google.com/store/apps/details?id=ai.vuilabs.simultrans"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-googleplay-ja-dark.svg" /><img src="docs/assets/badges/cta-googleplay-ja.svg" alt="Google Play で手に入れよう" height="40" /></picture></a>&nbsp;
  <a href="https://simultrans.lunalabs.cn/api/downloads/macos/latest"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-macos-ja-dark.svg" /><img src="docs/assets/badges/cta-macos-ja.svg" alt="macOS DMG を入手" height="40" /></picture></a>&nbsp;
  <a href="https://simultrans.vuilabs.ai/api/downloads/android/intl/latest"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-android-ja-dark.svg" /><img src="docs/assets/badges/cta-android-ja.svg" alt="Android APK を入手（国際版）" height="40" /></picture></a>&nbsp;
  <a href="#インストールとクイックスタート"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-docker-ja-dark.svg" /><img src="docs/assets/badges/cta-docker-ja.svg" alt="Docker セルフホスト" height="40" /></picture></a>
</p>

<p align="center">
  <a href="https://simultrans.vuilabs.ai/welcome/en/?utm_source=github">国際公式サイト（vuilabs.ai）</a> · <a href="https://simultrans.lunalabs.cn/welcome/?lang=zh-CN&amp;utm_source=github">中国本土サイト（lunalabs.cn）</a> · <strong>iOS</strong>（<a href="https://apps.apple.com/us/app/lunalingo-live-translation/id6851758132">米国</a> · <a href="https://apps.apple.com/hk/app/lunalingo-live-translation/id6851758132">香港</a> · <a href="https://apps.apple.com/cn/app/id6806330215">中国本土</a>）<br />
  <a href="https://github.com/VUILabsAI/Luna-Translator/releases/latest">Releases (v0.4.0)</a> · <a href="benchmarks/README.md">Benchmarks</a> · <a href="https://github.com/VUILabsAI/Luna-Translator/discussions/95">Discussions</a> · <a href="solutions/classroom/translation-en.wav?raw=true">翻訳音声</a> · <a href="examples/quickstart/README.en.md">Go API</a><br />
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · 日本語 · <a href="README.ko.md">한국어</a> · <a href="README.de.md">Deutsch</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.ar.md">العربية</a>
</p>

## ライブデモ

https://github.com/user-attachments/assets/c24da92c-17d1-4ea7-a872-4598b0412b2b

**3分24秒の実機5パート同時通訳＆複数モデル比較デモ：** ① `00:00` 初語表示の速さと安定性（`EN→JA 1.28秒`・`ZH→EN 1.93秒`） · ② `00:35` `KO→ZH` 決算ニュアンス精度 · ③ `00:55` ハンズフリー対話（`ZH↔JA`・`JA↔KO`） · ④ `01:53` `ZH·JA·KO` 3者通話＆`EN→ZH` 会議字幕 · ⑤ `02:45` 用語ホットワード API 比較（核融合講義 `EN→ZH`）  
<sub>注：02:45–03:22 の核融合講義音声は Aleksander Dubas による <a href="https://archive.fosdem.org/2025/schedule/event/fosdem-2025-5802-a-pantheon-of-the-gods-open-source-multiphysics-software-for-analysis-of-fusion-power-plant-systems/">FOSDEM 2025</a> 講演 <em>"A Pantheon of The Gods: Open Source Multiphysics Software for Analysis of Fusion Power Plant Systems"</em>（<a href="https://creativecommons.org/licenses/by-sa/4.0/">CC BY-SA</a>）からの抜粋（編集字幕・リアルタイム翻訳を追加）。</sub>

## 話す、訳す、聴く

*In Real-time, one voice, every language.*

講義を聴くとき、異なる言語を話す相手に説明するとき、対面で交互に会話するときに使えます。原文字幕、翻訳文、翻訳音声を表示・再生し、セッションを保存して聞き直したり共有したりできます。

このリポジトリには、セルフホスト可能な Web フロントエンドと Go バックエンドに加え、SwiftUI 製の iOS / macOS コミュニティ版（macOS 版は ScreenCaptureKit システム音声キャプチャとフローティング二言語字幕に対応）、Rust / GTK4 製の Linux コミュニティ版（ヘッドレスデーモン/CLI・PipeWire/PulseAudio/WSLg システム音声キャプチャとフローティング二言語字幕に対応）、Rust / Win32 / Direct2D 製の Windows コミュニティ版（ヘッドレスデーモン/CLI・WASAPI Process Loopback システム音声キャプチャとフローティング二言語字幕に対応）、および Jetpack Compose 製 Android コミュニティ版が含まれます。音声認識と翻訳は設定した外部サービス（OpenAI Realtime API BYOK / Google Gemini Live API BYOK / Luna API / Model Studio）を利用するため、ローカル GPU は不要です。Web コミュニティ版の表示言語は簡体字中国語・英語・ドイツ語・インドネシア語・トルコ語の 5 言語に対応しています。

> [!TIP]
> **Docker や API キー設定なしですぐ使いたい場合**：公式クライアント — **iOS App Store**（[米国](https://apps.apple.com/us/app/lunalingo-live-translation/id6851758132) · [香港](https://apps.apple.com/hk/app/lunalingo-live-translation/id6851758132) · [中国本土](https://apps.apple.com/cn/app/id6806330215)）· [**macOS DMG**](https://simultrans.lunalabs.cn/api/downloads/macos/latest) · **Android**（[**Google Play**](https://play.google.com/store/apps/details?id=ai.vuilabs.simultrans) · [**APK（国際版）**](https://simultrans.vuilabs.ai/api/downloads/android/intl/latest) · [中国本土版](https://simultrans.lunalabs.cn/api/downloads/android/latest) · [署名検証](README.md#official-android-apk-verification)） — または [**公式サイト（vuilabs.ai）**](https://simultrans.vuilabs.ai/welcome/en/?utm_source=github) からすぐにライブ通訳を始められます。セルフホストしたい場合は以下の手順へ進んでください。

## インストールとクイックスタート

[Docker Compose](https://docs.docker.com/compose/install/) を用意し、次のコマンドを実行します。[リリース](https://github.com/VUILabsAI/Luna-Translator/releases/latest) からアーカイブを取得することもできます。

```sh
git clone https://github.com/VUILabsAI/Luna-Translator.git
cd Luna-Translator
# 事前ビルド済み GHCR マルチアーキテクチャイメージで高速起動：
docker compose -f compose.yaml -f compose.images.yaml up -d
# またはソースからビルド起動：sh ./start.sh
```

Windows の PowerShell では、リポジトリのルートで `./start.ps1` を実行します。起動後、<http://localhost:8088> を開き、起動時に表示されたワークスペースのパスワードでログインします。

初期状態はシミュレーションモードです。API キーなしで固定のサンプル字幕、履歴、共有の操作を確認できます。実際に翻訳するには `.env.example` を `.env` にコピーし、`DEMO_MODE=false` と第 1 推奨の **`LUNA_API_KEY`**（[Luna 公共 API](https://simultrans.lunalabs.cn/api-docs)：新規登録で約 10 分間の無料同時通訳枠を付与、14 入力言語・19 出力言語、広東語音声・用語ホットワード・VAD 対応）、または `OPENAI_API_KEY` / `GEMINI_API_KEY` を設定して再起動してください。詳細は [デプロイ手順](docs/deployment.md) と [プロバイダー設定（英語）](docs/providers.en.md) を参照してください。複数 API の比較ベンチマークと評価データセットの投稿は [Issue #90](https://github.com/VUILabsAI/Luna-Translator/issues/90) へご参加ください。

同時通訳 API を自社アプリから直接呼び出す場合（`X-API-Key`）は、**[海外・グローバル API ドキュメント（`doc.vuilabs.ai`）](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret)**（[海外コンソール / API キー取得](https://www.vuilabs.ai?referralCode=gh_interpret)）または **[中国本土向け API ドキュメント（`doc.vuilabs.cn`）](https://doc.vuilabs.cn/api-reference/live-translate/)**、および [Go API クイックスタート（英語）](examples/quickstart/README.en.md) を参照してください。1 接続で中英を自動判定する **[自由会話（バイリンガル）API（`simultrans.lunalabs.cn/api-docs?doc=bilingual`）](https://simultrans.lunalabs.cn/api-docs?doc=bilingual)**（[Python サンプル](examples/bilingual/README.en.md)）は Web 版の「会話」モードにも対応しています。セルフホスト版の Luna 接続は Bearer 認証です。

## デモとダウンロード

| 項目 | リンク |
|---|---|
| コミュニティ版 | [Web 操作デモ（MP4）](docs/assets/community-web-demo.mp4?raw=true) · [iOS ソース（英語）](ios/README.en.md) · [macOS ソース（英語）](macos/README.en.md) · [Linux ソース（英語）](linux/README.en.md) · [Windows ソース（英語）](windows/README.en.md) · [Android ソース（英語）](android/README.en.md) |
| 実際の翻訳サンプル | [中国語の原音](solutions/classroom/sample-zh.wav?raw=true) · [英語の翻訳音声](solutions/classroom/translation-en.wav?raw=true) · [英語の翻訳文](solutions/classroom/translation-en.txt) |
| 公式サービス | [国際公式サイト（vuilabs.ai）](https://simultrans.vuilabs.ai/welcome/en/?utm_source=github) · [中国本土サイト（lunalabs.cn）](https://simultrans.lunalabs.cn/welcome/?lang=zh-CN&utm_source=github) · iOS App Store（[米国](https://apps.apple.com/us/app/lunalingo-live-translation/id6851758132) · [香港](https://apps.apple.com/hk/app/lunalingo-live-translation/id6851758132) · [中国本土](https://apps.apple.com/cn/app/id6806330215)） · [iPhone 実機デモ（MP4）](docs/assets/official-ios-live-demo.mp4?raw=true) |
| 公式デスクトップ・Android アプリ | [Google Play](https://play.google.com/store/apps/details?id=ai.vuilabs.simultrans) · [Android APK（国際版）](https://simultrans.vuilabs.ai/api/downloads/android/intl/latest) · [Android APK（中国本土版）](https://simultrans.lunalabs.cn/api/downloads/android/latest) · [macOS DMG](https://simultrans.lunalabs.cn/api/downloads/macos/latest) |

## ロードマップ

同時通訳モデルと Go ストリーミング中継（`/ws/translate`）を核に、全シーン対応のオープンソース同時通訳ソリューションへ拡張しています。優先度・要望ソース・追跡 Issue の詳細は [Full-Scenario Roadmap（英語）](docs/roadmap.md) を参照してください。

| 優先度 | シーン・領域 | 公開済み（☑️）と今後の予定 | 関連 Issue |
|---|---|---|---|
| **公開済み** | 全 6 クライアント・公式ストア・OBS &amp; Benchmarks | ☑️ Web・iOS・macOS・Linux（[#261](https://github.com/VUILabsAI/Luna-Translator/pull/261)）・Windows（[#264](https://github.com/VUILabsAI/Luna-Translator/pull/264)）・Android コミュニティ版 · ☑️ 公式 **iOS App Store**・**Google Play**（[#259](https://github.com/VUILabsAI/Luna-Translator/pull/259)）・macOS DMG・署名済み Android APK · ☑️ 外部プロセス OBS `/overlay`（[#75](https://github.com/VUILabsAI/Luna-Translator/pull/75)・[#173](https://github.com/VUILabsAI/Luna-Translator/pull/173)・[#214](https://github.com/VUILabsAI/Luna-Translator/pull/214)）· ☑️ デュアルトラック SRT/WebVTT 出力（[#92](https://github.com/VUILabsAI/Luna-Translator/pull/92)・[#108](https://github.com/VUILabsAI/Luna-Translator/pull/108)）· ☑️ 下書き/確定表示・`Jump to live`（[#166](https://github.com/VUILabsAI/Luna-Translator/pull/166)・[#233](https://github.com/VUILabsAI/Luna-Translator/pull/233)–[#236](https://github.com/VUILabsAI/Luna-Translator/pull/236)）· ☑️ 履歴検索＆`input.wav` 時刻シーク（[#89](https://github.com/VUILabsAI/Luna-Translator/pull/89)・[#107](https://github.com/VUILabsAI/Luna-Translator/pull/107)）· ☑️ GHCR Docker &amp; Release バイナリ（macOS/Linux/Windows）・`FLEURS`/`RealSI`（`xCOMET`・`MetricX-24`）Benchmark CLI（[#97](https://github.com/VUILabsAI/Luna-Translator/pull/97)・[#106](https://github.com/VUILabsAI/Luna-Translator/pull/106)）。 | — |
| **P0** | モデル＆ストリーミング基盤 | ☑️ **Gemini Live（BYOK）**（[#64](https://github.com/VUILabsAI/Luna-Translator/pull/64)）· ☑️ **字幕ちらつき防止・遅延テレメトリ・純翻訳ガードレール**（[#180](https://github.com/VUILabsAI/Luna-Translator/pull/180)・[#211](https://github.com/VUILabsAI/Luna-Translator/pull/211)）· ☑️ **オフライン Compose CPU/NVIDIA 参照構成**（[#237](https://github.com/VUILabsAI/Luna-Translator/pull/237)・[#246](https://github.com/VUILabsAI/Luna-Translator/pull/246)）。予定：ネイティブ Go ローカル構成（Whisper/SenseVoice + ローカル LLM + Kokoro/Piper）・TEN/Silero VAD。 | [#46](https://github.com/VUILabsAI/Luna-Translator/issues/46), [#55](https://github.com/VUILabsAI/Luna-Translator/issues/55), [#144](https://github.com/VUILabsAI/Luna-Translator/issues/144) |
| **P0** | [会議・通話](solutions/calls/README.en.md)・[OBS 配信](solutions/livestream/README.en.md)・拡張 | ☑️ **仮想ドライバ不要のシステム音声キャプチャ＆CLI 診断**（macOS / Linux [#261](https://github.com/VUILabsAI/Luna-Translator/pull/261) / Windows [#264](https://github.com/VUILabsAI/Luna-Translator/pull/264)）· ☑️ OBS `/overlay`（[#45](https://github.com/VUILabsAI/Luna-Translator/issues/45)）· ☑️ SRT/VTT（[#42](https://github.com/VUILabsAI/Luna-Translator/issues/42)）。予定：仮想マイク出力（BlackHole/VB-CABLE/PipeWire）・**Chrome 拡張機能**（`chrome.tabCapture`）・ネイティブ PipeWire/Portal＆ARM64 ビルド・セッション中の言語切替（[#74](https://github.com/VUILabsAI/Luna-Translator/issues/74)）・用語集即時修正。 | [#49](https://github.com/VUILabsAI/Luna-Translator/issues/49), [#77](https://github.com/VUILabsAI/Luna-Translator/issues/77), [#74](https://github.com/VUILabsAI/Luna-Translator/issues/74), [#56](https://github.com/VUILabsAI/Luna-Translator/issues/56), [#51](https://github.com/VUILabsAI/Luna-Translator/issues/51) |
| **P1** | [講義 1対N](solutions/classroom/README.en.md)・対面・議事録・配布・SDK | ☑️ 公式ストア公開（**App Store / Google Play** [#259](https://github.com/VUILabsAI/Luna-Translator/pull/259)）・クラウド音声クローン/ホットワード（[#212](https://github.com/VUILabsAI/Luna-Translator/pull/212)）· ☑️ Linux/Windows ヘッドレス daemon &amp; Go v3 Quickstart。予定：QR 多言語ルーム・Auto-LID 対面画面・話者分離＆AI 議事録・OSS 音声クローンアダプター・OBS 独立翻訳音声トラック・Homebrew/WinGet/Flatpak/F-Droid・Python/TS SDK＆WebRTC/SIP・MCP 連携。 | [#57](https://github.com/VUILabsAI/Luna-Translator/issues/57), [#58](https://github.com/VUILabsAI/Luna-Translator/issues/58), [#59](https://github.com/VUILabsAI/Luna-Translator/issues/59), [#50](https://github.com/VUILabsAI/Luna-Translator/issues/50), [#60](https://github.com/VUILabsAI/Luna-Translator/issues/60), [#61](https://github.com/VUILabsAI/Luna-Translator/issues/61), [#62](https://github.com/VUILabsAI/Luna-Translator/issues/62), [#90](https://github.com/VUILabsAI/Luna-Translator/issues/90) |

## ランキング

<!-- rankings:records:start -->
<!-- scripts/readme-badges.mjs で生成。更新する場合は docs/rankings.json を編集して再実行してください。 -->

### 公式実績ランキング

[Trendshift 公式実績ページ](https://trendshift.io/repositories/379533#achievements) により認定・配信されている公式バッジです。

| 順位 | 記録日時（UTC） | バッジ | ランキング |
|---:|---|---|---|
| **#1** | 2026-11-29 | <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/daily?language=TypeScript" alt="Trendshift 日間 · TypeScript · 公式実績" width="230" /></a> | Trendshift 日間 · TypeScript · 公式実績 |
| **#6** | [2026 年第 49 週](https://trendshift.io/weekly/2026/49?language=TypeScript) | <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/weekly?language=TypeScript" alt="Trendshift 週間 · TypeScript · 公式実績" width="230" /></a> | Trendshift 週間 · TypeScript · 公式実績 |
| **#12** | 2026-11-29 | <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/daily" alt="Trendshift 日間 · 全言語 · 公式実績" width="230" /></a> | Trendshift 日間 · 全言語 · 公式実績 |

### リアルタイムトレンドランキング

Trendshift および GitHub Trending の日間・週間ランキングで確認された最高順位スナップショットです（順位順・同順位は全言語優先・記録日時の新しい順）。

| 順位 | 記録日時（UTC） | バッジ | ランキング |
|---:|---|---|---|
| **#1** | 2026-12-13 00:30:10 | <a href="https://trendshift.io/"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/trendshift-daily-all-1-dark.svg" /><img src="docs/assets/badges/rankings/trendshift-daily-all-1.svg" alt="Trendshift daily · all languages #1" width="255" height="44" /></picture></a> | Trendshift 日間 · 全言語 |
| **#1** | 2026-12-14 00:35:14 | <a href="https://trendshift.io/weekly?language=TypeScript"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/trendshift-weekly-typescript-1-dark.svg" /><img src="docs/assets/badges/rankings/trendshift-weekly-typescript-1.svg" alt="Trendshift weekly · TypeScript #1" width="255" height="44" /></picture></a> | Trendshift 週間 · TypeScript |
| **#1** | 2026-11-27 01:33:34 | <a href="https://trendshift.io/?language=TypeScript"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/trendshift-daily-typescript-1-dark.svg" /><img src="docs/assets/badges/rankings/trendshift-daily-typescript-1.svg" alt="Trendshift daily · TypeScript #1" width="255" height="44" /></picture></a> | Trendshift 日間 · TypeScript |
| **#4** | 2026-11-30 05:35:15 | <a href="https://trendshift.io/weekly"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/trendshift-weekly-all-4-dark.svg" /><img src="docs/assets/badges/rankings/trendshift-weekly-all-4.svg" alt="Trendshift weekly · all languages #4" width="255" height="44" /></picture></a> | Trendshift 週間 · 全言語 |

### トピックランキング

同時通訳に関連する GitHub トピック（累計スター数順）で確認された最高順位です。

| 順位 | 記録日時（UTC） | バッジ | ランキング |
|---:|---|---|---|
| **#1** | 2026-12-10 04:46:11 | <a href="https://github.com/topics/ai-translator?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-ai-translator-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-ai-translator-1-ja.svg" alt="#1 Repository Of AI 翻訳 · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · ai-translator |
| **#1** | 2026-12-09 18:30:56 | <a href="https://github.com/topics/voice-translator?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-voice-translator-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-voice-translator-1-ja.svg" alt="#1 Repository Of 音声翻訳ツール · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · voice-translator |
| **#1** | 2026-12-09 18:30:50 | <a href="https://github.com/topics/simultaneous-interpreting?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-simultaneous-interpreting-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-simultaneous-interpreting-1-ja.svg" alt="#1 Repository Of 同時通訳 · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · simultaneous-interpreting |
| **#1** | 2026-12-09 18:30:48 | <a href="https://github.com/topics/openai-realtime?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-openai-realtime-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-openai-realtime-1-ja.svg" alt="#1 Repository Of OpenAI Realtime · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · openai-realtime |
| **#1** | 2026-12-09 18:30:47 | <a href="https://github.com/topics/meeting-translator?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-meeting-translator-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-meeting-translator-1-ja.svg" alt="#1 Repository Of 会議翻訳 · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · meeting-translator |
| **#1** | 2026-12-09 18:30:45 | <a href="https://github.com/topics/live-translate?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-live-translate-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-live-translate-1-ja.svg" alt="#1 Repository Of ライブ翻訳 · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · live-translate |
| **#1** | 2026-12-09 18:30:44 | <a href="https://github.com/topics/audio-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-audio-translation-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-audio-translation-1-ja.svg" alt="#1 Repository Of オーディオ翻訳 · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · audio-translation |
| **#1** | 2026-12-09 09:26:11 | <a href="https://github.com/topics/speech-to-speech?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-speech-to-speech-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-speech-to-speech-1-ja.svg" alt="#1 Repository Of 音声から音声へ · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · speech-to-speech |
| **#1** | 2026-12-06 14:35:57 | <a href="https://github.com/topics/translation-api?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-translation-api-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-translation-api-1-ja.svg" alt="#1 Repository Of 翻訳 API · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · translation-api |
| **#1** | 2026-12-06 14:35:56 | <a href="https://github.com/topics/voice-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-voice-translation-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-voice-translation-1-ja.svg" alt="#1 Repository Of 音声翻訳 · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · voice-translation |
| **#1** | 2026-12-06 00:25:44 | <a href="https://github.com/topics/simultaneous-interpretation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-simultaneous-interpretation-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-simultaneous-interpretation-1-ja.svg" alt="#1 Repository Of 同時通訳 · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · simultaneous-interpretation |
| **#1** | 2026-12-06 00:25:42 | <a href="https://github.com/topics/live-captions?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-live-captions-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-live-captions-1-ja.svg" alt="#1 Repository Of リアルタイム字幕 · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · live-captions |
| **#1** | 2026-11-29 00:05:40 | <a href="https://github.com/topics/live-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-live-translation-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-live-translation-1-ja.svg" alt="#1 Repository Of ライブ翻訳 · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · live-translation |
| **#1** | 2026-11-28 05:01:00 | <a href="https://github.com/topics/simultaneous-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-simultaneous-translation-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-simultaneous-translation-1-ja.svg" alt="#1 Repository Of 同時翻訳 · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · simultaneous-translation |
| **#1** | 2026-11-28 00:05:41 | <a href="https://github.com/topics/real-time-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-real-time-translation-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-real-time-translation-1-ja.svg" alt="#1 Repository Of リアルタイム翻訳 · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · real-time-translation |
| **#1** | 2026-11-26 08:45:54 | <a href="https://github.com/topics/speech-to-speech-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-speech-to-speech-translation-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-speech-to-speech-translation-1-ja.svg" alt="#1 Repository Of 音声から音声への翻訳 · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · speech-to-speech-translation |
| **#2** | 2026-12-06 14:37:45 | <a href="https://github.com/topics/realtime-translator?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-realtime-translator-2-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-realtime-translator-2-ja.svg" alt="#2 Repository Of リアルタイム翻訳ツール · GitHub トピックランキング · スター数順" width="255" height="44" /></picture></a> | GitHub トピック · realtime-translator |
| **#2** | 2026-12-06 14:35:55 | <a href="https://github.com/topics/bilingual-subtitles?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-bilingual-subtitles-2-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-bilingual-subtitles-2-ja.svg" alt="#2 Repository Of 二言語字幕 · GitHub トピックランキング · スター数順" width="255" height="44" /></picture></a> | GitHub トピック · bilingual-subtitles |
| **#5** | 2026-11-29 00:05:44 | <a href="https://github.com/topics/speech-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-speech-translation-5-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-speech-translation-5-ja.svg" alt="#5 Repository Of 音声翻訳 · GitHub トピックランキング · スター数順" width="255" height="44" /></picture></a> | GitHub トピック · speech-translation |
| **#13** | 2026-12-09 18:30:56 | <a href="https://github.com/topics/voice-cloning?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-voice-cloning-13-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-voice-cloning-13-ja.svg" alt="#13 Repository Of 音声クローン · GitHub トピックランキング · スター数順" width="255" height="44" /></picture></a> | GitHub トピック · voice-cloning |

データは [docs/rankings.json](docs/rankings.json) を参照してください。[ランキングの更新方法（中国語）](docs/rankings.md)
<!-- rankings:records:end -->

## コミュニティとライセンス

モデル比較ベンチマークや活用事例の共有は [GitHub Discussions（ベンチマーク広場 #95）](https://github.com/VUILabsAI/Luna-Translator/discussions/95)、不具合の報告や機能の提案は [GitHub Issues](https://github.com/VUILabsAI/Luna-Translator/issues) にお寄せください。[コントリビューションガイド](CONTRIBUTING.md) と [セキュリティ報告手順](SECURITY.md) も用意しています。

### Star History

<a href="https://www.star-history.com/#VUILabsAI/Luna-Translator&amp;Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=VUILabsAI/Luna-Translator&amp;type=Date&amp;theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=VUILabsAI/Luna-Translator&amp;type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=VUILabsAI/Luna-Translator&amp;type=Date" />
  </picture>
</a>

アプリケーションコードは [Apache License 2.0](LICENSE) で公開しています。依存関係のライセンスは [サードパーティー通知](THIRD_PARTY_NOTICES.md) を参照してください。詳しい手順と制約は [英語版 README](README.md) に記載しています。

## ビジネス・法人のお問い合わせ

法人連携、エンタープライズ API 導入、プライベート構築、その他のビジネスに関するお問い合わせ：

- **メール**：[chenwei@vuilabs.ai](mailto:chenwei@vuilabs.ai)
- **WeChat**（QR コードをスキャン）：

<p>
  <img src="docs/assets/business-contact-wechat-qr.png" alt="ビジネスお問い合わせ用 WeChat QR コード" width="160" />
</p>
