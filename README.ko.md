<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/lunalingo-logo-rounded-dark.svg" /><img src="docs/assets/lunalingo-logo-rounded.svg" alt="LunaLingo: Live Translation" width="88" height="88" /></picture>&nbsp;&nbsp;&nbsp;<picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/luna-logo-rounded.svg" /><img src="docs/assets/luna-logo-rounded.svg" alt="Luna Translator" width="88" height="88" /></picture>
</p>

<h1 align="center">LunaLingo: Live Translation</h1>

<p align="center"><sub>이전 명칭: <strong>Luna Translator</strong> / <strong>Luna 同传</strong> / <strong>Luna翻译</strong></sub></p>

<p align="center"><strong>세계에서 가장 빠른 실시간 동시통역 제품을 목표로 — 가장 빠르고, 가장 정확하며, 실전 시나리오에 최적화된 동시통역 제품 및 오픈소스 솔루션</strong>(VUI Labs / LunaLingo). Web·iOS·macOS·Linux·Windows·Android 실시간 이중 언어 자막과 번역 음성을 제공하며 <a href="benchmarks/README.md">FLEURS / RealSI(xCOMET·MetricX-24) 공개 벤치마크</a>를 지원합니다.</p>

<!-- rankings:hero:start -->
<!-- scripts/readme-badges.mjs로 생성했습니다. docs/rankings.json을 수정한 뒤 다시 실행하세요. -->
<p align="center">
  <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/daily?language=TypeScript" alt="Trendshift 공식 기록 · TypeScript 일간 순위" width="260" /></a>
  <br />
  <sub><a href="#순위-기록">16개 GitHub 토픽 순위 1위 · 전체 순위 기록 보기 →</a></sub>
</p>
<!-- rankings:hero:end -->

<p align="center">
  <a href="https://simultrans.vuilabs.ai/welcome/en/?utm_source=github"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-welcome-ko-dark.svg" /><img src="docs/assets/badges/cta-welcome-ko.svg" alt="공식 웹사이트 →" height="40" /></picture></a>&nbsp;
  <a href="https://apps.apple.com/us/app/lunalingo-live-translation/id6851758132"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-appstore-ko-dark.svg" /><img src="docs/assets/badges/cta-appstore-ko.svg" alt="App Store에서 iOS 앱 다운로드" height="40" /></picture></a>&nbsp;
  <a href="https://play.google.com/store/apps/details?id=ai.vuilabs.simultrans"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-googleplay-ko-dark.svg" /><img src="docs/assets/badges/cta-googleplay-ko.svg" alt="Google Play에서 다운로드" height="40" /></picture></a>&nbsp;
  <a href="https://simultrans.lunalabs.cn/api/downloads/macos/latest"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-macos-ko-dark.svg" /><img src="docs/assets/badges/cta-macos-ko.svg" alt="macOS DMG 다운로드" height="40" /></picture></a>&nbsp;
  <a href="https://simultrans.vuilabs.ai/api/downloads/android/intl/latest"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-android-ko-dark.svg" /><img src="docs/assets/badges/cta-android-ko.svg" alt="Android APK 다운로드 (글로벌)" height="40" /></picture></a>&nbsp;
  <a href="#설치-및-빠른-시작"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-docker-ko-dark.svg" /><img src="docs/assets/badges/cta-docker-ko.svg" alt="Docker 셀프 호스팅" height="40" /></picture></a>
</p>

<p align="center">
  <a href="https://simultrans.vuilabs.ai/welcome/en/?utm_source=github">글로벌 공식 사이트 (vuilabs.ai)</a> · <a href="https://simultrans.lunalabs.cn/welcome/?lang=zh-CN&amp;utm_source=github">중국 공식 사이트 (lunalabs.cn)</a> · <strong>iOS</strong> (<a href="https://apps.apple.com/us/app/lunalingo-live-translation/id6851758132">미국</a> · <a href="https://apps.apple.com/hk/app/lunalingo-live-translation/id6851758132">홍콩</a> · <a href="https://apps.apple.com/cn/app/id6806330215">중국 본토</a>)<br />
  <a href="https://github.com/VUILabsAI/Luna-Translator/releases/latest">Releases (v0.4.0)</a> · <a href="benchmarks/README.md">Benchmarks</a> · <a href="https://github.com/VUILabsAI/Luna-Translator/discussions/95">Discussions</a> · <a href="solutions/classroom/translation-en.wav?raw=true">번역 음성</a> · <a href="examples/quickstart/README.en.md">Go API</a><br />
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · 한국어 · <a href="README.de.md">Deutsch</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.ar.md">العربية</a>
</p>

## 라이브 데모

https://github.com/user-attachments/assets/c24da92c-17d1-4ea7-a872-4598b0412b2b

**3분 24초 실기기 5파트 동시통역 및 다중 모델 비교 데모:** ① `00:00` 빠르고 안정적인 첫 단어 출력 (`EN→JA 1.28초`, `ZH→EN 1.93초`) · ② `00:35` `KO→ZH` 실적 발표 맥락 정확도 · ③ `00:55` 핸즈프리 양방향 대화 (`ZH↔JA`, `JA↔KO`) · ④ `01:53` `ZH·JA·KO` 3자 통화 및 `EN→ZH` 발표 자막 · ⑤ `02:45` 전문 용어 핫워드 API 비교 (`EN→ZH` 핵융합 강연)  
<sub>참고: 02:45–03:22 핵융합 강연 오디오는 Aleksander Dubas의 <a href="https://archive.fosdem.org/2025/schedule/event/fosdem-2025-5802-a-pantheon-of-the-gods-open-source-multiphysics-software-for-analysis-of-fusion-power-plant-systems/">FOSDEM 2025</a> 발표 <em>"A Pantheon of The Gods: Open Source Multiphysics Software for Analysis of Fusion Power Plant Systems"</em> (<a href="https://creativecommons.org/licenses/by-sa/4.0/">CC BY-SA</a>)에서 발췌하여 편집 자막 및 실시간 번역을 추가했습니다.</sub>

## 말하고, 번역하고, 듣기

*In Real-time, one voice, every language.*

다른 언어로 진행되는 강의를 듣거나, 여러 언어를 쓰는 청중에게 발표하거나, 대면 대화에서 번갈아 말할 때 쓸 수 있습니다. 원문 자막, 번역문, 번역 음성을 제공하며 세션을 저장해 다시 듣거나 공유할 수 있습니다.

이 저장소에는 자체 호스팅할 수 있는 웹 프런트엔드와 Go 백엔드, SwiftUI 기반 iOS·macOS 커뮤니티 앱(macOS는 ScreenCaptureKit 시스템 오디오 캡처 및 플로팅 이중 언어 자막 지원), Rust/GTK4 기반 Linux 커뮤니티 앱(헤드리스 데몬/CLI·PipeWire/PulseAudio/WSLg 시스템 오디오 캡처 및 플로팅 이중 언어 자막 지원), Rust/Win32/Direct2D 기반 Windows 커뮤니티 앱(헤드리스 데몬/CLI·WASAPI Process Loopback 시스템 오디오 캡처 및 플로팅 이중 언어 자막 지원), Jetpack Compose 기반 Android 커뮤니티 앱이 포함됩니다. 음성 인식과 번역은 설정한 외부 서비스(OpenAI Realtime API BYOK / Google Gemini Live API BYOK / Luna API / Model Studio)를 사용하므로 로컬 GPU가 필요하지 않습니다. 웹 커뮤니티 에디션의 인터페이스는 중국어 간체, 영어, 독일어, 인도네시아어, 튀르키예어의 5개 언어를 지원합니다.

> [!TIP]
> **Docker나 API 키 설정 없이 바로 사용해 보고 싶다면** 공식 앱 — **iOS App Store** ([미국](https://apps.apple.com/us/app/lunalingo-live-translation/id6851758132) · [홍콩](https://apps.apple.com/hk/app/lunalingo-live-translation/id6851758132) · [중국 본토](https://apps.apple.com/cn/app/id6806330215)) · [**macOS DMG**](https://simultrans.lunalabs.cn/api/downloads/macos/latest) · **Android** ([**Google Play**](https://play.google.com/store/apps/details?id=ai.vuilabs.simultrans) · [**APK (글로벌)**](https://simultrans.vuilabs.ai/api/downloads/android/intl/latest) · [중국 본토](https://simultrans.lunalabs.cn/api/downloads/android/latest) · [서명 검증](README.md#official-android-apk-verification)) — 또는 [**공식 웹사이트(vuilabs.ai)**](https://simultrans.vuilabs.ai/welcome/en/?utm_source=github)에서 바로 시작해 보세요. 자체 호스팅은 아래 가이드를 참고하세요.

## 설치 및 빠른 시작

[Docker Compose](https://docs.docker.com/compose/install/)를 설치한 뒤 다음 명령으로 시작합니다. [릴리스](https://github.com/VUILabsAI/Luna-Translator/releases/latest)에서 배포 파일을 받아도 됩니다.

```sh
git clone https://github.com/VUILabsAI/Luna-Translator.git
cd Luna-Translator
# 사전 빌드된 다중 아키텍처 GHCR 이미지로 빠르게 시작:
docker compose -f compose.yaml -f compose.images.yaml up -d
# 또는 소스에서 직접 빌드: sh ./start.sh
```

Windows PowerShell에서는 저장소 루트에서 `./start.ps1`을 실행하세요. 시작이 끝나면 <http://localhost:8088>을 열고 시작 시 출력된 워크스페이스 비밀번호로 로그인합니다.

기본 시뮬레이션 모드에서는 API 키 없이 정해진 예제 자막, 기록, 공유 기능을 체험할 수 있습니다. 실제 번역을 사용하려면 `.env.example`을 `.env`로 복사하고 `DEMO_MODE=false`와 최우선 추천 **`LUNA_API_KEY`**([Luna 공개 API](https://simultrans.lunalabs.cn/api-docs): 가입 시 약 10분 무료 동시통역 크레딧 제공, 14개 입력 언어 / 19개 출력 언어, 광둥어 음성·용어 핫워드·VAD 지원) 또는 `OPENAI_API_KEY` / `GEMINI_API_KEY`를 설정한 뒤 다시 시작하세요. 자세한 내용은 [배포 안내](docs/deployment.md)와 [공급자 설정(영어)](docs/providers.en.md)을 참고하세요. 다중 API 비교 벤치마크 및 평가 데이터셋 기여는 [Issue #90](https://github.com/VUILabsAI/Luna-Translator/issues/90)에서 참여할 수 있습니다.

동시통역 API를 직접 호출해 연동하려면(`X-API-Key`) **[해외/글로벌 API 문서(`doc.vuilabs.ai`)](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret)**([글로벌 콘솔 / API 키 발급](https://www.vuilabs.ai?referralCode=gh_interpret)) 또는 **[중국 본토 API 문서(`doc.vuilabs.cn`)](https://doc.vuilabs.cn/api-reference/live-translate/)** 및 [Go API 빠른 시작(영어)](examples/quickstart/README.en.md)을 참고하세요. 단일 연결로 중·영 발화를 자동 감지하는 **[자유 대화(이중 언어) API(`simultrans.lunalabs.cn/api-docs?doc=bilingual`)](https://simultrans.lunalabs.cn/api-docs?doc=bilingual)**([Python 예제](examples/bilingual/README.en.md))는 웹 대화 모드에서도 사용할 수 있습니다. 자체 호스팅 에디션의 Luna 연결에는 Bearer 인증을 사용합니다.

## 데모 및 다운로드

| 항목 | 링크 |
|---|---|
| 커뮤니티 에디션 | [웹 데모(MP4)](docs/assets/community-web-demo.mp4?raw=true) · [iOS 소스(영어)](ios/README.en.md) · [macOS 소스(영어)](macos/README.en.md) · [Linux 소스(영어)](linux/README.en.md) · [Windows 소스(영어)](windows/README.en.md) · [Android 소스(영어)](android/README.en.md) |
| 실제 번역 예제 | [중국어 원본 음성](solutions/classroom/sample-zh.wav?raw=true) · [영어 번역 음성](solutions/classroom/translation-en.wav?raw=true) · [영어 번역문](solutions/classroom/translation-en.txt) |
| 공식 서비스 | [글로벌 공식 사이트 (vuilabs.ai)](https://simultrans.vuilabs.ai/welcome/en/?utm_source=github) · [중국 공식 사이트 (lunalabs.cn)](https://simultrans.lunalabs.cn/welcome/?lang=zh-CN&utm_source=github) · iOS App Store ([미국](https://apps.apple.com/us/app/lunalingo-live-translation/id6851758132) · [홍콩](https://apps.apple.com/hk/app/lunalingo-live-translation/id6851758132) · [중국 본토](https://apps.apple.com/cn/app/id6806330215)) · [iPhone 실기기 데모(MP4)](docs/assets/official-ios-live-demo.mp4?raw=true) |
| 공식 데스크톱·Android 앱 | [Google Play](https://play.google.com/store/apps/details?id=ai.vuilabs.simultrans) · [Android APK (글로벌)](https://simultrans.vuilabs.ai/api/downloads/android/intl/latest) · [Android APK (중국 본토)](https://simultrans.lunalabs.cn/api/downloads/android/latest) · [macOS DMG](https://simultrans.lunalabs.cn/api/downloads/macos/latest) |

## 로드맵

동시통역 모델과 Go 스트리밍 릴레이(`/ws/translate`)를 중심으로 전 시나리오 오픈소스 동시통역 플랫폼으로 확장하고 있습니다. 우선순위·수요 근거·전체 추적 이슈는 [Full-Scenario Roadmap(영어)](docs/roadmap.md)을 참고하세요.

| 우선순위 | 시나리오 / 영역 | 출시됨(☑️) 및 계획 | 추적 이슈 |
|---|---|---|---|
| **출시됨** | 6개 클라이언트·공식 스토어·OBS &amp; Benchmarks | ☑️ Web·iOS·macOS·Linux([#261](https://github.com/VUILabsAI/Luna-Translator/pull/261))·Windows([#264](https://github.com/VUILabsAI/Luna-Translator/pull/264))·Android 커뮤니티 에디션 · ☑️ 공식 **iOS App Store**·**Google Play**([#259](https://github.com/VUILabsAI/Luna-Translator/pull/259))·macOS DMG·서명된 Android APK · ☑️ 외부 프로세스 OBS `/overlay`([#75](https://github.com/VUILabsAI/Luna-Translator/pull/75)·[#173](https://github.com/VUILabsAI/Luna-Translator/pull/173)·[#214](https://github.com/VUILabsAI/Luna-Translator/pull/214)) · ☑️ 듀얼 트랙 SRT/WebVTT 내보내기([#92](https://github.com/VUILabsAI/Luna-Translator/pull/92)·[#108](https://github.com/VUILabsAI/Luna-Translator/pull/108)) · ☑️ 초안/확정 자막 &amp; `Jump to live`([#166](https://github.com/VUILabsAI/Luna-Translator/pull/166)·[#233](https://github.com/VUILabsAI/Luna-Translator/pull/233)–[#236](https://github.com/VUILabsAI/Luna-Translator/pull/236)) · ☑️ 기록 검색·`input.wav` 이동([#89](https://github.com/VUILabsAI/Luna-Translator/pull/89)·[#107](https://github.com/VUILabsAI/Luna-Translator/pull/107)) · ☑️ GHCR Docker &amp; Release 바이너리(macOS/Linux/Windows)·`FLEURS`/`RealSI`(`xCOMET`·`MetricX-24`) Benchmark CLI([#97](https://github.com/VUILabsAI/Luna-Translator/pull/97)·[#106](https://github.com/VUILabsAI/Luna-Translator/pull/106)). | — |
| **P0** | 모델 및 스트리밍 코어 | ☑️ **Gemini Live(BYOK)**([#64](https://github.com/VUILabsAI/Luna-Translator/pull/64)) · ☑️ **자막 깜빡임 방지·지연 텔레메트리·순수 번역 가드레일**([#180](https://github.com/VUILabsAI/Luna-Translator/pull/180)·[#211](https://github.com/VUILabsAI/Luna-Translator/pull/211)) · ☑️ **오프라인 Compose CPU/NVIDIA 참조 구성**([#237](https://github.com/VUILabsAI/Luna-Translator/pull/237)·[#246](https://github.com/VUILabsAI/Luna-Translator/pull/246)). 계획: 네이티브 Go 로컬 파이프라인(Whisper/SenseVoice + 로컬 LLM + Kokoro/Piper)·TEN/Silero VAD. | [#46](https://github.com/VUILabsAI/Luna-Translator/issues/46), [#55](https://github.com/VUILabsAI/Luna-Translator/issues/55), [#144](https://github.com/VUILabsAI/Luna-Translator/issues/144) |
| **P0** | [회의·통화](solutions/calls/README.en.md)·[OBS 방송](solutions/livestream/README.en.md)·확장 | ☑️ **드라이버 불필요 시스템 오디오 캡처 &amp; CLI 진단**(macOS / Linux [#261](https://github.com/VUILabsAI/Luna-Translator/pull/261) / Windows [#264](https://github.com/VUILabsAI/Luna-Translator/pull/264)) · ☑️ OBS `/overlay`([#45](https://github.com/VUILabsAI/Luna-Translator/issues/45)) · ☑️ SRT/VTT([#42](https://github.com/VUILabsAI/Luna-Translator/issues/42)). 계획: 가상 마이크 라우팅(BlackHole/VB-CABLE/PipeWire)·**Chrome 확장 프로그램**(`chrome.tabCapture`)·네이티브 PipeWire/Portal &amp; ARM64 빌드·세션 중 언어 전환([#74](https://github.com/VUILabsAI/Luna-Translator/issues/74))·용어집 즉시 교정. | [#49](https://github.com/VUILabsAI/Luna-Translator/issues/49), [#77](https://github.com/VUILabsAI/Luna-Translator/issues/77), [#74](https://github.com/VUILabsAI/Luna-Translator/issues/74), [#56](https://github.com/VUILabsAI/Luna-Translator/issues/56), [#51](https://github.com/VUILabsAI/Luna-Translator/issues/51) |
| **P1** | [강의 1:N](solutions/classroom/README.en.md)·대면·회의록·배포·SDK | ☑️ 공식 스토어 출시(**App Store / Google Play** [#259](https://github.com/VUILabsAI/Luna-Translator/pull/259))·클라우드 음성 복제/핫워드([#212](https://github.com/VUILabsAI/Luna-Translator/pull/212)) · ☑️ Linux/Windows 헤드리스 daemon &amp; Go v3 Quickstart. 계획: QR 다국어 룸·Auto-LID 분할 대면·화자 분리 및 AI 회의록·오픈소스 음성 복제 어댑터·OBS 독립 번역 오디오 트랙·Homebrew/WinGet/Flatpak/F-Droid·Python/TS SDK 및 WebRTC/SIP·MCP 연동. | [#57](https://github.com/VUILabsAI/Luna-Translator/issues/57), [#58](https://github.com/VUILabsAI/Luna-Translator/issues/58), [#59](https://github.com/VUILabsAI/Luna-Translator/issues/59), [#50](https://github.com/VUILabsAI/Luna-Translator/issues/50), [#60](https://github.com/VUILabsAI/Luna-Translator/issues/60), [#61](https://github.com/VUILabsAI/Luna-Translator/issues/61), [#62](https://github.com/VUILabsAI/Luna-Translator/issues/62), [#90](https://github.com/VUILabsAI/Luna-Translator/issues/90) |

## 순위 기록

<!-- rankings:records:start -->
<!-- scripts/readme-badges.mjs로 생성했습니다. docs/rankings.json을 수정한 뒤 다시 실행하세요. -->

### 공식 업적 순위

[Trendshift 공식 업적 페이지](https://trendshift.io/repositories/379533#achievements)에서 인증하고 호스팅하는 공식 배지입니다.

| 순위 | 기록 시각(UTC) | 배지 | 순위표 |
|---:|---|---|---|
| **#1** | 2026-11-29 | <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/daily?language=TypeScript" alt="Trendshift 일간 · TypeScript · 공식 기록" width="230" /></a> | Trendshift 일간 · TypeScript · 공식 기록 |
| **#6** | [2026년 49주차](https://trendshift.io/weekly/2026/49?language=TypeScript) | <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/weekly?language=TypeScript" alt="Trendshift 주간 · TypeScript · 공식 기록" width="230" /></a> | Trendshift 주간 · TypeScript · 공식 기록 |
| **#12** | 2026-11-29 | <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/daily" alt="Trendshift 일간 · 전체 언어 · 공식 기록" width="230" /></a> | Trendshift 일간 · 전체 언어 · 공식 기록 |

### 실시간 트렌딩 순위

Trendshift 및 GitHub Trending 일간/주간 순위에서 확인된 최고 스냅샷 기록입니다(순위순, 동순위 시 전체 언어 우선, 최신순).

| 순위 | 기록 시각(UTC) | 배지 | 순위표 |
|---:|---|---|---|
| **#1** | 2026-12-13 00:30:10 | <a href="https://trendshift.io/"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/trendshift-daily-all-1-dark.svg" /><img src="docs/assets/badges/rankings/trendshift-daily-all-1.svg" alt="Trendshift daily · all languages #1" width="255" height="44" /></picture></a> | Trendshift 일간 · 전체 언어 |
| **#1** | 2026-12-14 00:35:14 | <a href="https://trendshift.io/weekly?language=TypeScript"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/trendshift-weekly-typescript-1-dark.svg" /><img src="docs/assets/badges/rankings/trendshift-weekly-typescript-1.svg" alt="Trendshift weekly · TypeScript #1" width="255" height="44" /></picture></a> | Trendshift 주간 · TypeScript |
| **#1** | 2026-11-27 01:33:34 | <a href="https://trendshift.io/?language=TypeScript"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/trendshift-daily-typescript-1-dark.svg" /><img src="docs/assets/badges/rankings/trendshift-daily-typescript-1.svg" alt="Trendshift daily · TypeScript #1" width="255" height="44" /></picture></a> | Trendshift 일간 · TypeScript |
| **#4** | 2026-11-30 05:35:15 | <a href="https://trendshift.io/weekly"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/trendshift-weekly-all-4-dark.svg" /><img src="docs/assets/badges/rankings/trendshift-weekly-all-4.svg" alt="Trendshift weekly · all languages #4" width="255" height="44" /></picture></a> | Trendshift 주간 · 전체 언어 |

### 토픽 순위

누적 스타 수 기준으로 집계된 동시 통역 관련 GitHub 토픽별 최고 순위입니다.

| 순위 | 기록 시각(UTC) | 배지 | 순위표 |
|---:|---|---|---|
| **#1** | 2026-12-10 04:46:11 | <a href="https://github.com/topics/ai-translator?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-ai-translator-1-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-ai-translator-1-ko.svg" alt="#1 Repository Of AI 번역기 · GitHub 토픽 순위 · 스타 수 기준" width="255" height="60" /></picture></a> | GitHub 토픽 · ai-translator |
| **#1** | 2026-12-09 18:30:56 | <a href="https://github.com/topics/voice-translator?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-voice-translator-1-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-voice-translator-1-ko.svg" alt="#1 Repository Of 음성 번역기 · GitHub 토픽 순위 · 스타 수 기준" width="255" height="60" /></picture></a> | GitHub 토픽 · voice-translator |
| **#1** | 2026-12-09 18:30:50 | <a href="https://github.com/topics/simultaneous-interpreting?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-simultaneous-interpreting-1-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-simultaneous-interpreting-1-ko.svg" alt="#1 Repository Of 동시 통역 · GitHub 토픽 순위 · 스타 수 기준" width="255" height="60" /></picture></a> | GitHub 토픽 · simultaneous-interpreting |
| **#1** | 2026-12-09 18:30:48 | <a href="https://github.com/topics/openai-realtime?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-openai-realtime-1-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-openai-realtime-1-ko.svg" alt="#1 Repository Of OpenAI Realtime · GitHub 토픽 순위 · 스타 수 기준" width="255" height="60" /></picture></a> | GitHub 토픽 · openai-realtime |
| **#1** | 2026-12-09 18:30:47 | <a href="https://github.com/topics/meeting-translator?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-meeting-translator-1-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-meeting-translator-1-ko.svg" alt="#1 Repository Of 회의 번역기 · GitHub 토픽 순위 · 스타 수 기준" width="255" height="60" /></picture></a> | GitHub 토픽 · meeting-translator |
| **#1** | 2026-12-09 18:30:45 | <a href="https://github.com/topics/live-translate?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-live-translate-1-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-live-translate-1-ko.svg" alt="#1 Repository Of 실시간 통역 · GitHub 토픽 순위 · 스타 수 기준" width="255" height="60" /></picture></a> | GitHub 토픽 · live-translate |
| **#1** | 2026-12-09 18:30:44 | <a href="https://github.com/topics/audio-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-audio-translation-1-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-audio-translation-1-ko.svg" alt="#1 Repository Of 오디오 번역 · GitHub 토픽 순위 · 스타 수 기준" width="255" height="60" /></picture></a> | GitHub 토픽 · audio-translation |
| **#1** | 2026-12-09 09:26:11 | <a href="https://github.com/topics/speech-to-speech?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-speech-to-speech-1-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-speech-to-speech-1-ko.svg" alt="#1 Repository Of 음성 간 변환 · GitHub 토픽 순위 · 스타 수 기준" width="255" height="60" /></picture></a> | GitHub 토픽 · speech-to-speech |
| **#1** | 2026-12-06 14:35:57 | <a href="https://github.com/topics/translation-api?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-translation-api-1-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-translation-api-1-ko.svg" alt="#1 Repository Of 번역 API · GitHub 토픽 순위 · 스타 수 기준" width="255" height="60" /></picture></a> | GitHub 토픽 · translation-api |
| **#1** | 2026-12-06 14:35:56 | <a href="https://github.com/topics/voice-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-voice-translation-1-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-voice-translation-1-ko.svg" alt="#1 Repository Of 음성 번역 · GitHub 토픽 순위 · 스타 수 기준" width="255" height="60" /></picture></a> | GitHub 토픽 · voice-translation |
| **#1** | 2026-12-06 00:25:44 | <a href="https://github.com/topics/simultaneous-interpretation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-simultaneous-interpretation-1-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-simultaneous-interpretation-1-ko.svg" alt="#1 Repository Of 동시 통역 · GitHub 토픽 순위 · 스타 수 기준" width="255" height="60" /></picture></a> | GitHub 토픽 · simultaneous-interpretation |
| **#1** | 2026-12-06 00:25:42 | <a href="https://github.com/topics/live-captions?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-live-captions-1-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-live-captions-1-ko.svg" alt="#1 Repository Of 실시간 자막 · GitHub 토픽 순위 · 스타 수 기준" width="255" height="60" /></picture></a> | GitHub 토픽 · live-captions |
| **#1** | 2026-11-29 00:05:40 | <a href="https://github.com/topics/live-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-live-translation-1-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-live-translation-1-ko.svg" alt="#1 Repository Of 라이브 번역 · GitHub 토픽 순위 · 스타 수 기준" width="255" height="60" /></picture></a> | GitHub 토픽 · live-translation |
| **#1** | 2026-11-28 05:01:00 | <a href="https://github.com/topics/simultaneous-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-simultaneous-translation-1-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-simultaneous-translation-1-ko.svg" alt="#1 Repository Of 동시 번역 · GitHub 토픽 순위 · 스타 수 기준" width="255" height="60" /></picture></a> | GitHub 토픽 · simultaneous-translation |
| **#1** | 2026-11-28 00:05:41 | <a href="https://github.com/topics/real-time-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-real-time-translation-1-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-real-time-translation-1-ko.svg" alt="#1 Repository Of 실시간 번역 · GitHub 토픽 순위 · 스타 수 기준" width="255" height="60" /></picture></a> | GitHub 토픽 · real-time-translation |
| **#1** | 2026-11-26 08:45:54 | <a href="https://github.com/topics/speech-to-speech-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-speech-to-speech-translation-1-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-speech-to-speech-translation-1-ko.svg" alt="#1 Repository Of 음성 간 번역 · GitHub 토픽 순위 · 스타 수 기준" width="255" height="60" /></picture></a> | GitHub 토픽 · speech-to-speech-translation |
| **#2** | 2026-12-06 14:37:45 | <a href="https://github.com/topics/realtime-translator?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-realtime-translator-2-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-realtime-translator-2-ko.svg" alt="#2 Repository Of 실시간 번역 도구 · GitHub 토픽 순위 · 스타 수 기준" width="255" height="44" /></picture></a> | GitHub 토픽 · realtime-translator |
| **#2** | 2026-12-06 14:35:55 | <a href="https://github.com/topics/bilingual-subtitles?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-bilingual-subtitles-2-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-bilingual-subtitles-2-ko.svg" alt="#2 Repository Of 이중 언어 자막 · GitHub 토픽 순위 · 스타 수 기준" width="255" height="44" /></picture></a> | GitHub 토픽 · bilingual-subtitles |
| **#5** | 2026-11-29 00:05:44 | <a href="https://github.com/topics/speech-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-speech-translation-5-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-speech-translation-5-ko.svg" alt="#5 Repository Of 음성 번역 · GitHub 토픽 순위 · 스타 수 기준" width="255" height="44" /></picture></a> | GitHub 토픽 · speech-translation |
| **#13** | 2026-12-09 18:30:56 | <a href="https://github.com/topics/voice-cloning?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-voice-cloning-13-ko-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-voice-cloning-13-ko.svg" alt="#13 Repository Of 음성 복제 · GitHub 토픽 순위 · 스타 수 기준" width="255" height="44" /></picture></a> | GitHub 토픽 · voice-cloning |

데이터는 [docs/rankings.json](docs/rankings.json)을 참고하세요. [순위 갱신 방법(중국어)](docs/rankings.md)
<!-- rankings:records:end -->

## 커뮤니티 및 라이선스

모델 벤치마크 비교 및 실전 활용 공유는 [GitHub Discussions(벤치마크 허브 #95)](https://github.com/VUILabsAI/Luna-Translator/discussions/95), 문제나 기능 제안은 [GitHub Issues](https://github.com/VUILabsAI/Luna-Translator/issues)에 남겨 주세요. [기여 안내](CONTRIBUTING.md)와 [보안 문제 신고 안내](SECURITY.md)도 참고할 수 있습니다.

### Star History

<a href="https://www.star-history.com/#VUILabsAI/Luna-Translator&amp;Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=VUILabsAI/Luna-Translator&amp;type=Date&amp;theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=VUILabsAI/Luna-Translator&amp;type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=VUILabsAI/Luna-Translator&amp;type=Date" />
  </picture>
</a>

애플리케이션 코드는 [Apache License 2.0](LICENSE)에 따라 공개합니다. 종속 구성 요소의 라이선스는 [서드파티 고지](THIRD_PARTY_NOTICES.md)를 참고하세요. 자세한 절차와 제약은 [영문 README](README.md)에 정리되어 있습니다.

## 비즈니스 문의

기업 제휴, 엔터프라이즈 API 도입, 프라이빗 구축 및 비즈니스 문의:

- **이메일**: [chenwei@vuilabs.ai](mailto:chenwei@vuilabs.ai)
- **WeChat** (QR 코드 스캔):

<p>
  <img src="docs/assets/business-contact-wechat-qr.png" alt="비즈니스 문의용 WeChat QR 코드" width="160" />
</p>
