<p align="center">
  <img src="docs/assets/luna-logo-rounded.svg" alt="Luna Translator" width="88" />
</p>

<h1 align="center">Luna Translator</h1>

<p align="center">VUI Labs のリアルタイム音声翻訳（Live Translate / Speech-to-Speech）。ライブ字幕と翻訳音声を利用でき、Web・iOS・macOS・Android のコミュニティ版と Go API サンプルを公開しています。</p>

<!-- rankings:hero:start -->
<!-- scripts/readme-badges.mjs で生成。更新する場合は docs/rankings.json を編集して再実行してください。 -->
<p align="center">
  <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/daily?language=TypeScript" alt="Trendshift 公式実績 · TypeScript 日間ランキング" width="260" /></a>
  <br />
  <sub><a href="#ランキング">9 件の GitHub トピックランキングで第1位 · ランキング一覧を見る →</a></sub>
</p>
<!-- rankings:hero:end -->

<p align="center">
  <strong><a href="https://simultrans.vuilabs.ai/">Web で試す</a> · <a href="solutions/classroom/translation-en.wav?raw=true">翻訳音声を聴く</a> · <a href="examples/quickstart/README.en.md">Go API クイックスタート</a></strong>
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · 日本語 · <a href="README.ko.md">한국어</a> · <a href="README.de.md">Deutsch</a>
</p>

## 話す、訳す、聴く

*In Real-time, one voice, every language.*

講義を聴くとき、異なる言語を話す相手に説明するとき、対面で交互に会話するときに使えます。原文字幕、翻訳文、翻訳音声を表示・再生し、セッションを保存して聞き直したり共有したりできます。

このリポジトリには、セルフホスト可能な Web フロントエンドと Go バックエンドに加え、SwiftUI 製の iOS / macOS コミュニティ版（macOS 版は ScreenCaptureKit システム音声キャプチャとフローティング二言語字幕に対応）および Jetpack Compose 製 Android コミュニティ版が含まれます。音声認識と翻訳は設定した外部サービス（OpenAI Realtime API BYOK / Luna API / Model Studio）を利用するため、ローカル GPU は不要です。Web コミュニティ版の表示言語は簡体字中国語・英語・ドイツ語です。

## インストールとクイックスタート

[Docker Compose](https://docs.docker.com/compose/install/) を用意し、次のコマンドを実行します。[リリース](https://github.com/VUILabsAI/Luna-Translator/releases/latest) からアーカイブを取得することもできます。

```sh
git clone https://github.com/VUILabsAI/Luna-Translator.git
cd Luna-Translator
sh ./start.sh
```

Windows の PowerShell では、リポジトリのルートで `./start.ps1` を実行します。起動後、<http://localhost:8088> を開き、起動時に表示されたワークスペースのパスワードでログインします。

初期状態はシミュレーションモードです。API キーなしで固定のサンプル字幕、履歴、共有の操作を確認できます。実際に翻訳するには `.env.example` を `.env` にコピーし、`DEMO_MODE=false` と有効な `LUNA_API_KEY` を設定して再起動してください。原文字幕には Model Studio の音声認識サービスを追加できます。詳細は [デプロイ手順](docs/deployment.md) と [プロバイダー設定](docs/providers.md) を参照してください。

API を直接試す場合は [Go API クイックスタート（英語）](examples/quickstart/README.en.md) を参照してください。中国本土向け v3 API のサンプルは `X-API-Key` を使います。セルフホスト版の Luna 接続は Bearer 認証です。

## デモとダウンロード

| 項目 | リンク |
|---|---|
| コミュニティ版 | [Web 操作デモ（MP4）](docs/assets/community-web-demo.mp4?raw=true) · [iOS ソース（英語）](ios/README.en.md) · [macOS ソース（英語）](macos/README.en.md) · [Android ソース（英語）](android/README.en.md) |
| 実際の翻訳サンプル | [中国語の原音](solutions/classroom/sample-zh.wav?raw=true) · [英語の翻訳音声](solutions/classroom/translation-en.wav?raw=true) · [英語の翻訳文](solutions/classroom/translation-en.txt) |
| 公式サービス | [英語の製品サイト](https://simultrans.vuilabs.ai/welcome/en/) · [iOS App Store（米国）](https://apps.apple.com/us/app/luna-translator/id6806330215) · [iPhone 実機デモ（MP4）](docs/assets/official-ios-live-demo.mp4?raw=true) |
| 中国本土向け公式アプリ | [Android APK](https://simultrans.lunalabs.cn/api/downloads/android/latest) · [macOS DMG](https://simultrans.lunalabs.cn/api/downloads/macos/latest) |

## ロードマップ

| 項目 | 公開状況と今後の予定 |
|---|---|
| Web・iOS・macOS・Android | 全プラットフォームのコミュニティ版を公開済み。Web は単人通訳・中英交互会話、iOS/Android はモバイル音声通訳、macOS はマイク・システム音声キャプチャ・フローティング二言語字幕に対応しています。 |
| 対面会話 | Web の中英交互会話をもとに、話者切り替えと二言語字幕・翻訳音声の独立したサンプルを公開予定です。 |
| [OBS ライブ配信](solutions/livestream/README.en.md)・[会議](solutions/meeting/README.en.md) | 参考構成を公開済み。字幕オーバーレイや参加者ごとの言語配信を含む実装例を追加予定です。 |
| [授業・講演](solutions/classroom/README.en.md)・[通話](solutions/calls/README.en.md) | 授業用の Go サンプルと通話の参考構成を公開済み。複数の聞き手や双方向通話に向けた実装例を追加予定です。 |

## Trendshift 公式実績

| ランキング | 順位 | 達成日・週 |
|---|---:|---|
| TypeScript 日間 | **#1** | 2026-11-29 |
| 全言語 日間 | **#12** | 2026-11-29 |
| TypeScript 週間 | **#6** | [2026 年第 49 週](https://trendshift.io/weekly/2026/49?language=TypeScript) |

<p>
  <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/daily" alt="Trendshift 公式実績 · 全言語の日間ランキング" width="250" /></a>
  <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/weekly?language=TypeScript" alt="Trendshift 公式実績 · TypeScript 週間ランキング第6位" width="250" /></a>
</p>

## ランキング

以下には、記録日時付きのライブランキング最高順位と GitHub トピックの順位を掲載しています。

<!-- rankings:records:start -->
<!-- scripts/readme-badges.mjs で生成。更新する場合は docs/rankings.json を編集して再実行してください。 -->

Trendshift の公式実績を先頭に掲載しています。 各ランキングで確認できた最高順位を掲載しています。同順位の場合は全言語ランキングを優先し、その後は記録日時の新しい順に並べています。GitHub トピックは累計スター数順です。

| 順位 | 記録日時（UTC） | バッジ | ランキング |
|---:|---|---|---|
| **#1** | 2026-11-29 | <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/daily?language=TypeScript" alt="Trendshift 公式実績 · TypeScript 日間ランキング" width="230" /></a> | Trendshift 日間 · TypeScript · 公式実績 |
| **#1** | 2026-12-09 09:26:11 | <a href="https://github.com/topics/speech-to-speech?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-speech-to-speech-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-speech-to-speech-1-ja.svg" alt="#1 Repository Of 音声から音声へ · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · speech-to-speech |
| **#1** | 2026-12-06 14:35:57 | <a href="https://github.com/topics/translation-api?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-translation-api-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-translation-api-1-ja.svg" alt="#1 Repository Of 翻訳 API · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · translation-api |
| **#1** | 2026-12-06 14:35:56 | <a href="https://github.com/topics/voice-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-voice-translation-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-voice-translation-1-ja.svg" alt="#1 Repository Of 音声翻訳 · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · voice-translation |
| **#1** | 2026-12-06 00:25:44 | <a href="https://github.com/topics/simultaneous-interpretation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-simultaneous-interpretation-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-simultaneous-interpretation-1-ja.svg" alt="#1 Repository Of 同時通訳 · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · simultaneous-interpretation |
| **#1** | 2026-12-06 00:25:42 | <a href="https://github.com/topics/live-captions?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-live-captions-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-live-captions-1-ja.svg" alt="#1 Repository Of リアルタイム字幕 · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · live-captions |
| **#1** | 2026-11-29 00:05:40 | <a href="https://github.com/topics/live-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-live-translation-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-live-translation-1-ja.svg" alt="#1 Repository Of ライブ翻訳 · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · live-translation |
| **#1** | 2026-11-28 05:01:00 | <a href="https://github.com/topics/simultaneous-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-simultaneous-translation-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-simultaneous-translation-1-ja.svg" alt="#1 Repository Of 同時翻訳 · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · simultaneous-translation |
| **#1** | 2026-11-28 00:05:41 | <a href="https://github.com/topics/real-time-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-real-time-translation-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-real-time-translation-1-ja.svg" alt="#1 Repository Of リアルタイム翻訳 · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · real-time-translation |
| **#1** | 2026-11-26 08:45:54 | <a href="https://github.com/topics/speech-to-speech-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-speech-to-speech-translation-1-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-speech-to-speech-translation-1-ja.svg" alt="#1 Repository Of 音声から音声への翻訳 · GitHub トピックランキング · スター数順" width="255" height="60" /></picture></a> | GitHub トピック · speech-to-speech-translation |
| **#2** | 2026-11-27 01:51:46 | <a href="https://trendshift.io/"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/trendshift-daily-all-2-dark.svg" /><img src="docs/assets/badges/rankings/trendshift-daily-all-2.svg" alt="Trendshift daily · all languages #2" width="255" height="44" /></picture></a> | Trendshift 日間 · 全言語 |
| **#2** | 2026-12-06 14:37:45 | <a href="https://github.com/topics/realtime-translator?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-realtime-translator-2-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-realtime-translator-2-ja.svg" alt="#2 Repository Of リアルタイム翻訳ツール · GitHub トピックランキング · スター数順" width="255" height="44" /></picture></a> | GitHub トピック · realtime-translator |
| **#2** | 2026-12-06 14:35:55 | <a href="https://github.com/topics/bilingual-subtitles?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-bilingual-subtitles-2-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-bilingual-subtitles-2-ja.svg" alt="#2 Repository Of 二言語字幕 · GitHub トピックランキング · スター数順" width="255" height="44" /></picture></a> | GitHub トピック · bilingual-subtitles |
| **#2** | 2026-11-30 01:35:16 | <a href="https://trendshift.io/weekly?language=TypeScript"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/trendshift-weekly-typescript-2-dark.svg" /><img src="docs/assets/badges/rankings/trendshift-weekly-typescript-2.svg" alt="Trendshift weekly · TypeScript #2" width="255" height="44" /></picture></a> | Trendshift 週間 · TypeScript |
| **#4** | 2026-11-30 05:35:15 | <a href="https://trendshift.io/weekly"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/trendshift-weekly-all-4-dark.svg" /><img src="docs/assets/badges/rankings/trendshift-weekly-all-4.svg" alt="Trendshift weekly · all languages #4" width="255" height="44" /></picture></a> | Trendshift 週間 · 全言語 |
| **#5** | 2026-11-29 00:05:44 | <a href="https://github.com/topics/speech-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-speech-translation-5-ja-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-speech-translation-5-ja.svg" alt="#5 Repository Of 音声翻訳 · GitHub トピックランキング · スター数順" width="255" height="44" /></picture></a> | GitHub トピック · speech-translation |

データは [docs/rankings.json](docs/rankings.json) を参照してください。[ランキングの更新方法（中国語）](docs/rankings.md)
<!-- rankings:records:end -->

## コミュニティとライセンス

不具合の報告や機能の提案は [GitHub Issues](https://github.com/VUILabsAI/Luna-Translator/issues) にお寄せください。[コントリビューションガイド](CONTRIBUTING.md) と [セキュリティ報告手順](SECURITY.md) も用意しています。

アプリケーションコードは [Apache License 2.0](LICENSE) で公開しています。依存関係のライセンスは [サードパーティー通知](THIRD_PARTY_NOTICES.md) を参照してください。詳しい手順と制約は [英語版 README](README.md) に記載しています。
