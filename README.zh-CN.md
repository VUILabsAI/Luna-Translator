<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/lunalingo-logo-rounded-dark.svg" /><img src="docs/assets/lunalingo-logo-rounded.svg" alt="LunaLingo（小月翻译）" width="88" height="88" /></picture>&nbsp;&nbsp;&nbsp;<picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/luna-logo-rounded.svg" /><img src="docs/assets/luna-logo-rounded.svg" alt="Luna 同传（Luna Translator）" width="88" height="88" /></picture>
</p>

<h1 align="center">LunaLingo: Live Translation（小月翻译）</h1>

<p align="center"><sub>曾用名：<strong>Luna翻译</strong> / <strong>Luna 同传</strong> / <strong>Luna Translator</strong></sub></p>

<p align="center">
  <strong>致力于打造世界上最快的实时同声传译产品（小月翻译）——最快、最准、最贴合真实场景的同传产品与全场景开源解决方案。</strong><br />
  同时输出<strong>双语字幕 + 实时译音播报</strong>，覆盖系统声音翻译、Web / iOS / macOS / Linux / Windows / Android 全平台及 Docker 自托管（支持 Luna 公共 API、OpenAI Realtime、Google Gemini Live），并开放 <a href="benchmarks/README.zh-CN.md">FLEURS / RealSI（xCOMET · MetricX-24）公开评测基准</a>。
</p>

<!-- rankings:hero:start -->
<!-- 由 scripts/readme-badges.mjs 生成，请修改 docs/rankings.json 后重新运行 -->
<p align="center">
  <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/daily?language=TypeScript" alt="Trendshift 官方成就 · TypeScript 日榜" width="260" /></a>
  <br />
  <sub><a href="#榜单记录">16 个同声传译相关 GitHub 主题榜第一 · 查看全部榜单记录 →</a></sub>
</p>
<!-- rankings:hero:end -->

<p align="center">
  <a href="https://simultrans.lunalabs.cn/welcome/?lang=zh-CN&amp;utm_source=github"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-welcome-zh-dark.svg" /><img src="docs/assets/badges/cta-welcome-zh.svg" alt="访问官网 · 立即体验 →" height="40" /></picture></a>&nbsp;
  <a href="https://apps.apple.com/cn/app/id6806330215"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-appstore-zh-dark.svg" /><img src="docs/assets/badges/cta-appstore-zh.svg" alt="App Store 下载 iOS 官方版" height="40" /></picture></a>&nbsp;
  <a href="https://simultrans.lunalabs.cn/api/downloads/macos/latest"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-macos-zh-dark.svg" /><img src="docs/assets/badges/cta-macos-zh.svg" alt="下载 macOS DMG" height="40" /></picture></a>&nbsp;
  <a href="https://simultrans.lunalabs.cn/api/downloads/android/latest"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-android-zh-dark.svg" /><img src="docs/assets/badges/cta-android-zh.svg" alt="下载 Android APK" height="40" /></picture></a>&nbsp;
  <a href="https://play.google.com/store/apps/details?id=ai.vuilabs.simultrans"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-googleplay-zh-dark.svg" /><img src="docs/assets/badges/cta-googleplay-zh.svg" alt="前往 Google Play 下载" height="40" /></picture></a>&nbsp;
  <a href="#安装与快速开始"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/cta-docker-zh-dark.svg" /><img src="docs/assets/badges/cta-docker-zh.svg" alt="Docker 自托管" height="40" /></picture></a>
</p>

<p align="center">
  <a href="https://simultrans.lunalabs.cn/welcome/?lang=zh-CN&amp;utm_source=github">国内官网（lunalabs.cn）</a> · <a href="https://simultrans.vuilabs.ai/welcome/en/?utm_source=github">国际官网（vuilabs.ai）</a> · <strong>iOS</strong>（<a href="https://apps.apple.com/cn/app/id6806330215">大陆</a> · <a href="https://apps.apple.com/hk/app/lunalingo-live-translation/id6851758132">香港</a> · <a href="https://apps.apple.com/us/app/lunalingo-live-translation/id6851758132">美区</a>）<br />
  <a href="https://github.com/VUILabsAI/Luna-Translator/releases/latest">发行包（v0.4.0）</a> · <a href="#企业与开发者解决方案">B端方案与API</a> · <a href="#公开评测基准">公开评测</a> · <a href="https://github.com/VUILabsAI/Luna-Translator/discussions/95">Discussions 社区</a> · <a href="solutions/classroom/translation-en.wav?raw=true">听真实译音</a> · <a href="examples/quickstart/README.md">Go&nbsp;API</a> · <a href="examples/bilingual/README.md">自由对话&nbsp;API</a> · <a href="https://x.com/VUILabsAI">X（@VUILabsAI）</a><br />
  <a href="README.md">English</a> · 简体中文 · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.de.md">Deutsch</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.ar.md">العربية</a>
</p>

## 真实同传演示

https://github.com/user-attachments/assets/c24da92c-17d1-4ea7-a872-4598b0412b2b

**3 分 24 秒非模拟五节全场景实机同传与多模型横向实测：** ① `00:00` 快速同传·稳定首字快（`英→日 1.28 s`、`中→英 1.93 s`，首字不闪烁不回改）· ② `00:35` `韩→中` 财报语义准确度对比 · ③ `00:55` 双语免按键自由对话（`中↔日` 点单、`日↔韩` 聚餐）· ④ `01:53` `中·日·韩` 三方跨国通话与 `英→中` 会议投屏实时字幕 · ⑤ `02:45` 专业术语热词 API 实测（核聚变讲座 `英→中` 多模型同屏对比）（[另附 29 秒 iPhone 实机短片 MP4](docs/assets/official-ios-live-demo.mp4?raw=true)）。  
**Luna v3 真实译音样例：** [英文译音（WAV）](solutions/classroom/translation-en.wav?raw=true) · [中文原音（WAV）](solutions/classroom/sample-zh.wav?raw=true) · [英文译文](solutions/classroom/translation-en.txt) · [实测验收（13.81 s → 15.03 s）](solutions/classroom/validation.md)  
<sub>注：02:45–03:22 核聚变讲座音频节选自 Aleksander Dubas 在 <a href="https://archive.fosdem.org/2025/schedule/event/fosdem-2025-5802-a-pantheon-of-the-gods-open-source-multiphysics-software-for-analysis-of-fusion-power-plant-systems/">FOSDEM 2025</a> 的演讲 <em>"A Pantheon of The Gods: Open Source Multiphysics Software for Analysis of Fusion Power Plant Systems"</em>（<a href="https://creativecommons.org/licenses/by-sa/4.0/">CC BY-SA</a>，经节选并叠加实时同传字幕与对比画面）。</sub>

### 三大入口分流：C 端个人应用 · B 端企业 API 方案 · 公开评测

| 你是谁 / 想做什么 | 推荐入口与交付物 | 直达导航 |
|---|---|---|
| **C 端个人与团队使用**（开箱即用 / 私有自托管） | **10 秒即用官方版**（Web / iOS App Store / Google Play / macOS DMG / Android APK），或 **60 秒 Docker 自托管开源六端**（Web / iOS / macOS / Linux / Windows 系统音直采 + 悬浮字幕 / Android，支持多模型 BYOK）。 | [官方客户端下载](#官方网页版与产品介绍) · [60 秒 Docker 自托管](#安装与快速开始) |
| **B 端企业与开发者集成**（同传 v3 API & 行业方案） | 无需部署社区前端，自有服务端通过 `X-API-Key` 直连 **Luna 同传 v3 WebSocket 流式 API**（14 输入 / 19 输出语种、粤语译音、术语热词、原声克隆），接入会议 RTC、跨国通话/SIP、在线课堂与直播平台。 | [企业与开发者解决方案](#企业与开发者解决方案) · [`solutions/`](solutions/README.md) · [Go v3 示例](examples/quickstart/README.md) |
| **算法对比与公开同传评测**（`FLEURS` · `RealSI` · `ACL 60/60`） | 公开可审计的 `xCOMET` / `MetricX-24` / `StreamLAAL` 实测数据与零依赖 Node 22+ 一键评测 CLI，在一致 `1.0x` 音频流下横向对比多家实时同传模型。 | [公开评测基准](#公开评测基准) · [`benchmarks/`](benchmarks/README.zh-CN.md) |

> [!TIP]
> **想 10 秒直接用上视频同款实时同传（免 Docker、免配 API Key）？**  
> 直接下载官方全端客户端：**iOS App Store**（[**中国大陆**](https://apps.apple.com/cn/app/id6806330215) · [**中国香港**](https://apps.apple.com/hk/app/lunalingo-live-translation/id6851758132) · [**美区**](https://apps.apple.com/us/app/lunalingo-live-translation/id6851758132)）· [**macOS DMG**](https://simultrans.lunalabs.cn/api/downloads/macos/latest) · **Android 官方版**（[**Google Play**](https://play.google.com/store/apps/details?id=ai.vuilabs.simultrans) · [**中国大陆 APK**](https://simultrans.lunalabs.cn/api/downloads/android/latest) · [**海外国际 APK**](https://simultrans.vuilabs.ai/api/downloads/android/intl/latest) · [签名校验](#官方-android-apk-签名校验)），或访问 [**国内官网（`lunalabs.cn`）**](https://simultrans.lunalabs.cn/welcome/?lang=zh-CN&utm_source=github) / [**国际官网（`vuilabs.ai`）**](https://simultrans.vuilabs.ai/welcome/en/?utm_source=github)；如需私有自托管或二次开发，请继续看下方 60 秒 Docker 启动。

### 60 秒本地启动（BYOK，无需 GPU）

```sh
cp .env.example .env
# 将 DEMO_MODE=false，优先填入 LUNA_API_KEY（注册即送约 10 分钟同传额度，或填 OPENAI_API_KEY / GEMINI_API_KEY）
# 最快启动（直接拉取公开多架构 GHCR 镜像，支持 linux/amd64 + linux/arm64，无需本地编译）：
docker compose -f compose.yaml -f compose.images.yaml up -d
# 或本地源码构建启动：./start.sh
```

Go 后端（`/ws/translate`）统一支持 **[Luna 公共 API](https://simultrans.lunalabs.cn/api-docs)（专用同传，14 种输入 / 19 种输出语言，注册即送约 10 分钟同传额度）**、**OpenAI Realtime API（全球通用 BYOK）**、**Google Gemini Live API（全球通用 BYOK）** 与 **阿里云百炼**，Web、iOS、macOS、Linux、Windows 与 Android 社区版共用同一工作区。详见 [模型配置与协议](docs/providers.md)（[English](docs/providers.en.md)）和 [流式架构与延迟指南](docs/engineering-streaming.md)。如需在自有应用中直接调用官方同传 API：中国大陆用户请看 **[国内同传 API 文档（`doc.vuilabs.cn`）](https://doc.vuilabs.cn/api-reference/live-translate/)**，海外用户请看 **[海外/国际同传 API 文档（`doc.vuilabs.ai`）](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret)**（[海外控制台 / 获取 API Key](https://www.vuilabs.ai?referralCode=gh_interpret) · [Go 快速开始示例](examples/quickstart/README.md)）；中英单连接自由对话请看 **[中英互译 API 文档（`simultrans.lunalabs.cn/api-docs?doc=bilingual`）](https://simultrans.lunalabs.cn/api-docs?doc=bilingual)**（[Python 示例](examples/bilingual/README.md)）。

### 核心能力与使用场景速查

| 能力维度 | 实际支持情况 |
| --- | --- |
| **双语字幕 + 译音语音播报** | 说话同时实时输出原文字幕、目标语译文与低延迟 TTS 译音（官方 Luna API 另支持原声克隆与热词纠错）。 |
| **手机与桌面全平台客户端** | **Web 网页端**、**iOS（SwiftUI）**、**macOS（原生客户端 + 悬浮双语字幕条）**、**Linux（无头守护端/CLI + GTK4 桌面端 + 悬浮双语字幕）**、**Windows（无头守护端/CLI + Win32/Direct2D 桌面端 + 悬浮双语字幕）**、**Android（Kotlin + Compose）** 全源码开放，均支持接入同一工作区；**Chrome 浏览器插件端**（[#77](https://github.com/VUILabsAI/Luna-Translator/issues/77)）已纳入规划。 |
| **系统声音实时同传（会议/直播/网课）** | macOS 社区版支持 **ScreenCaptureKit**、Linux 社区版支持 **PipeWire / PulseAudio / WSLg** 隔离总线、Windows 社区版支持 **WASAPI Process Loopback** 进程树排除直接捕获桌面视频/会议系统音频（免外置虚拟声卡、自动隔离自身译音），适用于 **Zoom、Microsoft Teams、Google Meet、腾讯会议**、YouTube / B 站直播与网课。 |
| **零 GPU 开源自托管（BYOK）** | 安装 Docker 后 `./start.sh` 60 秒启动，自带 OpenAI Realtime / Google Gemini Live / 阿里云百炼 / Luna API 密钥即可运行，也可免密钥体验 `DEMO_MODE=true` 模拟模式。 |

### 怎么选：官方即用版 vs 开源自托管社区版

| 对比项 | **官方即用版（iOS / macOS / Android / 网页版）** | **开源自托管社区版（Apache-2.0）** |
| --- | --- | --- |
| **最适合谁** | 想在手机或电脑上立刻开箱使用同声传译的个人与会议用户 | 希望自带密钥（BYOK）、内网私有部署或二次开发的开发者与团队 |
| **上手耗时** | **10 秒** — App Store / Google Play 下载或打开官网即用，无需配置 API Key | **60 秒** — Docker Compose 启动，自行接入 OpenAI / Gemini / Luna / 百炼密钥 |
| **客户端形态** | 成品 iOS App Store（[**大陆**](https://apps.apple.com/cn/app/id6806330215) · [**香港**](https://apps.apple.com/hk/app/lunalingo-live-translation/id6851758132) · [**美区**](https://apps.apple.com/us/app/lunalingo-live-translation/id6851758132)）、[**Google Play**](https://play.google.com/store/apps/details?id=ai.vuilabs.simultrans)、[**macOS DMG**](https://simultrans.lunalabs.cn/api/downloads/macos/latest)、**Android APK**（[**大陆**](https://simultrans.lunalabs.cn/api/downloads/android/latest) / [**国际**](https://simultrans.vuilabs.ai/api/downloads/android/intl/latest)）与网页版（见[**官网**](https://simultrans.lunalabs.cn/welcome/?lang=zh-CN&utm_source=github)） | 全开源 Web、iOS（Xcode）、macOS（SwiftPM）、Linux（Rust/GTK4）、Windows（Rust/Win32+Direct2D）、Android（Gradle）与 Go 后端 |
| **核心能力** | 官方托管同传模型、源文纠错不断流零积压实时字幕、可定制 macOS 悬浮字幕、原声克隆、多端同步与持续版本更新 | BYOK OpenAI Realtime / Gemini Live / Luna API、进程外零崩溃 OBS `/overlay`、SRT/WebVTT 导出、历史搜索跳播与一键评测 CLI |
| **快速入口** | [**国内官网（`lunalabs.cn`）→**](https://simultrans.lunalabs.cn/welcome/?lang=zh-CN&utm_source=github) · [**国际官网（`vuilabs.ai`）→**](https://simultrans.vuilabs.ai/welcome/en/?utm_source=github) · **iOS：**[大陆](https://apps.apple.com/cn/app/id6806330215) / [香港](https://apps.apple.com/hk/app/lunalingo-live-translation/id6851758132) / [美区](https://apps.apple.com/us/app/lunalingo-live-translation/id6851758132) · [**macOS DMG**](https://simultrans.lunalabs.cn/api/downloads/macos/latest) · **Android：**[Google Play](https://play.google.com/store/apps/details?id=ai.vuilabs.simultrans) / [大陆 APK](https://simultrans.lunalabs.cn/api/downloads/android/latest) / [国际 APK](https://simultrans.vuilabs.ai/api/downloads/android/intl/latest) | [**60 秒 Docker 自托管指南 →**](#安装与快速开始) · **同传 API 文档：**[**中国大陆**](https://doc.vuilabs.cn/api-reference/live-translate/) / [**海外国际**](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret)（[获取 API Key](https://www.vuilabs.ai?referralCode=gh_interpret)） |

### 为什么选择 Luna Translator？（同类方案横向对比）

| 能力维度 | **Luna Translator（小月翻译）** | 本地 Whisper / 转写字幕工具 | 会议软件自带字幕（Zoom / Teams / 腾讯会议） | 单一模型 Realtime Demo |
| --- | :---: | :---: | :---: | :---: |
| **实时语音译音播报（S2ST）** | ✅ 双语字幕 + 低延迟译音 | ❌ 通常仅文字字幕 | ❌ 通常仅字幕无同传译音 | ⚠️ 绑定单一厂商 |
| **零本地 GPU 门槛** | ✅ 60 秒 Docker 或 10 秒官方版 | ❌ 吃显存 / CPU 发热高 | ✅ 云端托管 | ✅ 云端 API |
| **多模型自由切换（BYOK）** | ✅ Luna · OpenAI Realtime · Gemini Live · 百炼 | ❌ 仅本地 ASR 管线 | ❌ 锁定单一会议平台 | ❌ 写死单一接口 |
| **全平台原生客户端** | ✅ Web · iOS · macOS（系统音直采 + 悬浮字幕）· Linux（Daemon/CLI + GTK4）· Windows（Daemon/CLI + Win32/Direct2D）· Android | ⚠️ 多为命令行或单平台 | ❌ 仅限会议软件内 | ❌ 仅网页原型 |
| **OBS 直播双语字幕** | ✅ 进程外 `/overlay` 永不崩 OBS | ⚠️ 原生插件易致 OBS 崩溃 | ❌ 不支持 | ❌ 不支持 |
| **公开 `FLEURS` / `RealSI` 评测** | ✅ 一键 CLI（`xCOMET` · `MetricX-24`） | ❌ 无统一同传评测 | ❌ 封闭不可复现 | ❌ 无标准评测 |

> **说明**：**Luna 同传（Luna Translator）**由 [VUI Labs](https://simultrans.lunalabs.cn/welcome/?lang=zh-CN&utm_source=github) 团队开源维护，专注于**实时语音到语音同声传译**；与社区中用于日文视觉小说 / Galgame 的文本翻译工具 *LunaTranslator* 为不同项目。

## 边说，边译，边听

*In Real-time, one voice, every language.*

听一场外语分享，向不同语言的听众介绍想法，或与面前的人轮流交谈——Luna Translator 将输入语音转换为原文字幕、目标语言译文与译音，并保留会话，方便之后回听和分享。

这个仓库提供自托管 **Web 前端、Go 后端以及 iOS、macOS、Linux、Windows、Android 全平台社区客户端**，均可连接同一个自托管工作区。应用通过外部 API 完成实际识别与翻译，本机部署无需 GPU。

## 仓库规划

Luna Translator 正在围绕**模型无关的同传流式内核**（统一 Go 中继 `/ws/translate` + 开放协议），向**全场景开源同声传译解决方案**演进，覆盖跨国会议与双向通话、OBS 直播、1 对 N 听课与峰会、面对面对话及会后知识沉淀。

### 客户端开源与端位规划

| 客户端 | 状态 | 社区版范围 |
|---|---|---|
| Web | **已开源** | 单人同传、**中英自由对话**（Luna 公共中英互译 API / 模拟模式自动识别说话语言 + 手动锁定与轮流对话）、实时译音倍速（`0.75x–1.5x`）、连续音频 45 秒子句切段上限（`MAX_SEGMENT_SECONDS`）、历史关键词搜索与 `input.wav` 时间戳跳播、**双轨 SRT / WebVTT 导出**、切后台自动暂停、静音提醒、OBS `/overlay` 与可撤销分享。查看 [Web 源码](web/) 或 [自托管指南](#安装与快速开始)。 |
| iOS | **已开源** | 原生 SwiftUI 客户端，支持单人快速同传、麦克风收音、实时字幕和译音播放。查看 [iOS 源码](ios/) 或 [Xcode 构建指南](ios/README.md)。 |
| Android | **已开源** | Kotlin + Jetpack Compose 原生客户端，复用核心音频引擎（`AudioRecord` 重采样、`AudioTrack` 断流恢复与前台麦克风服务），直连自托管工作区。查看 [Android 源码](android/) 或 [构建指南](android/README.md)。 |
| macOS | **已开源** | 独立 Swift 5.9 工程（`LunaCommunityMac` 原生客户端 + `LunaAudioHelper` 音频与字幕引擎），支持麦克风、ScreenCaptureKit 系统音频直采与桌面置顶双语悬浮字幕。查看 [macOS 源码](macos/) 或 [构建指南](macos/README.md)。 |
| Linux | **已开源** | Rust Workspace（零图形依赖 `luna-community-daemon` / CLI + `luna-audio-helper` 音频引擎 + `luna-community-linux` GTK4 桌面客户端），支持 PipeWire / PulseAudio / WSLg 系统音频隔离捕获、`systemd --user` 常驻与置顶双语悬浮字幕。查看 [Linux 源码](linux/) 或 [构建指南](linux/README.md)。 |
| Windows | **已开源** | Rust Workspace（零图形依赖 `luna-community-daemon.exe` / CLI + `luna-audio-helper.exe` WASAPI 音频引擎 + `luna-community-windows.exe` Win32/Direct2D 桌面客户端），支持 WASAPI Process Loopback 进程树隔离系统音频捕获、owner-only Named Pipe DACL 与可穿透置顶双语悬浮字幕。查看 [Windows 源码](windows/) 或 [构建指南](windows/README.md)。 |
| Chrome 插件端 | **规划中**（[#77](https://github.com/VUILabsAI/Luna-Translator/issues/77)） | Manifest V3 浏览器扩展，基于 `chrome.tabCapture` + Offscreen AudioWorklet 免虚拟声卡直采标签页音频，在 YouTube、Google Meet、Zoom 网页版、网课与直播页提供可拖拽悬浮双语字幕与译音播放/原声压低，跨 Windows / macOS / Linux / ChromeOS 零驱动开箱即用。 |

全平台社区客户端都可以在模拟模式下运行。真实识别与翻译需要在社区后端配置模型服务。

### 全场景同声传译路线图

| 优先级 | 场景板块 | 已上架・已交付（☑️）与规划能力 | 关联 Issue |
|---|---|---|---|
| **P0** | **同传模型与流式引擎底座** | ☑️ **Gemini Live（BYOK）**（[#64](https://github.com/VUILabsAI/Luna-Translator/pull/64)）· ☑️ **字幕防闪烁稳定器与会话级延迟埋点**（[#180](https://github.com/VUILabsAI/Luna-Translator/pull/180)）· ☑️ **严格纯翻译指令护栏**（[#211](https://github.com/VUILabsAI/Luna-Translator/pull/211)）· ☑️ **Web/Android/iOS/macOS 草稿/定稿字幕区分与回滚 `Jump to live` 暂停跟随**（[#166](https://github.com/VUILabsAI/Luna-Translator/pull/166)、[#218](https://github.com/VUILabsAI/Luna-Translator/pull/218)、[#233](https://github.com/VUILabsAI/Luna-Translator/pull/233)–[#236](https://github.com/VUILabsAI/Luna-Translator/pull/236)）· ☑️ **离线 S2ST Docker Compose CPU/NVIDIA 参考方案与 Track A 四模型稳定性评测**（[#237](https://github.com/VUILabsAI/Luna-Translator/pull/237)、[#246](https://github.com/VUILabsAI/Luna-Translator/pull/246)）。**规划中**：原生 Go 本地 `ModelProvider` 适配器（Whisper/SenseVoice + 本地 LLM + Kokoro/Piper TTS）与可插拔 **TEN/Silero VAD** + OpenTelemetry 导出。 | [#46](https://github.com/VUILabsAI/Luna-Translator/issues/46), [#55](https://github.com/VUILabsAI/Luna-Translator/issues/55), [#144](https://github.com/VUILabsAI/Luna-Translator/issues/144), [#145](https://github.com/VUILabsAI/Luna-Translator/issues/145) |
| **P0** | **[跨国会议与双向通话同传](solutions/calls/README.md)** | ☑️ **免外置虚拟声卡桌面系统音隔离直采与 CLI 音频诊断（`list-devices` / `selftest-echo`）**：macOS（`ScreenCaptureKit`）、Linux（`PipeWire/PulseAudio/WSLg`，[#261](https://github.com/VUILabsAI/Luna-Translator/pull/261)）、Windows（`WASAPI Process Loopback`，[#264](https://github.com/VUILabsAI/Luna-Translator/pull/264)）。**规划中**：出向**虚拟麦克风路由**（`BlackHole` / `VB-CABLE` / `PipeWire`），将译音反向注入 Zoom、Teams、Google Meet、腾讯会议与飞书。 | [#49](https://github.com/VUILabsAI/Luna-Translator/issues/49) |
| **P0** | **[多语直播同传（OBS）](solutions/livestream/README.md)** | ☑️ **进程外 OBS Browser Source 透明双语字幕源**（`/overlay` + `/ws/overlay`，支持会话/语种隔离与纠错原地替换，[#75](https://github.com/VUILabsAI/Luna-Translator/pull/75)、[#105](https://github.com/VUILabsAI/Luna-Translator/pull/105)、[#167](https://github.com/VUILabsAI/Luna-Translator/pull/167)、[#173](https://github.com/VUILabsAI/Luna-Translator/pull/173)、[#214](https://github.com/VUILabsAI/Luna-Translator/pull/214)）。 | [#45](https://github.com/VUILabsAI/Luna-Translator/issues/45) |
| **P0** | **端位扩展（Chrome 插件/桌面）与字幕导出** | ☑️ **一键双轨 SRT / WebVTT 导出**（[#92](https://github.com/VUILabsAI/Luna-Translator/pull/92)、[#108](https://github.com/VUILabsAI/Luna-Translator/pull/108)）· ☑️ **macOS、Linux（[#261](https://github.com/VUILabsAI/Luna-Translator/pull/261)）与 Windows（[#264](https://github.com/VUILabsAI/Luna-Translator/pull/264)）原生桌面端、无头守护端/CLI 与置顶双语悬浮字幕** · ☑️ **5 种 Web 界面语言（`zh-CN`/`en`/`de`/`id`/`tr`）、8 种 README、阿语/乌尔都语 RTL 排版与耳机断开自动暂停/恢复**（[#162](https://github.com/VUILabsAI/Luna-Translator/pull/162)、[#164](https://github.com/VUILabsAI/Luna-Translator/pull/164)、[#223](https://github.com/VUILabsAI/Luna-Translator/pull/223)、[#228](https://github.com/VUILabsAI/Luna-Translator/pull/228)、[#232](https://github.com/VUILabsAI/Luna-Translator/pull/232)、[#239](https://github.com/VUILabsAI/Luna-Translator/pull/239)、[#241](https://github.com/VUILabsAI/Luna-Translator/pull/241)、[#257](https://github.com/VUILabsAI/Luna-Translator/pull/257)）。**规划中**：**Chrome 浏览器插件端**（`chrome.tabCapture` + Offscreen AudioWorklet）、桌面端**会中动态切换目标语言与多屏悬浮字幕固定**、**原生 Linux PipeWire / `xdg-desktop-portal` 捕获与 Linux/Windows `aarch64`（ARM64）构建**、会中术语表即时纠错。 | [#77](https://github.com/VUILabsAI/Luna-Translator/issues/77), [#74](https://github.com/VUILabsAI/Luna-Translator/issues/74), [#56](https://github.com/VUILabsAI/Luna-Translator/issues/56), [#42](https://github.com/VUILabsAI/Luna-Translator/issues/42), [#51](https://github.com/VUILabsAI/Luna-Translator/issues/51), [#124](https://github.com/VUILabsAI/Luna-Translator/issues/124) |
| **P1** | **[听课/峰会 1 对 N](solutions/classroom/README.md) 与面对面对话** | ☑️ **可撤销实时/历史会话链接分享**（[#156](https://github.com/VUILabsAI/Luna-Translator/pull/156)）与 **Web 中英自由对话 / 自动识别**（Luna 公共中英互译 API / 模拟模式 + 手动锁定与轮流模式）。**规划中**：**扫码免安装 1 对 N 多语广播房间**（观众浏览器自选语种）、移动端分屏面对面模式、更多粤语/东南亚/欧洲语种 **Auto-LID** 与蓝牙 TWS 双耳分声道路由。 | [#57](https://github.com/VUILabsAI/Luna-Translator/issues/57), [#58](https://github.com/VUILabsAI/Luna-Translator/issues/58), [#3](https://github.com/VUILabsAI/Luna-Translator/issues/3), [#25](https://github.com/VUILabsAI/Luna-Translator/issues/25) |
| **P1** | **[多人会议](solutions/meeting/README.md) 与会后知识沉淀** | ☑️ **会话音频归档、历史关键词搜索与 `input.wav` 时间戳跳播**（[#89](https://github.com/VUILabsAI/Luna-Translator/pull/89)、[#107](https://github.com/VUILabsAI/Luna-Translator/pull/107)、[#151](https://github.com/VUILabsAI/Luna-Translator/pull/151)）。**规划中**：**实时说话人分离**、混合会议回声去重、**结构化 AI 会议纪要**（双语原话定位 + 逐句录音回放）与会后二阶段字幕校准。 | [#59](https://github.com/VUILabsAI/Luna-Translator/issues/59), [#50](https://github.com/VUILabsAI/Luna-Translator/issues/50), [#51](https://github.com/VUILabsAI/Luna-Translator/issues/51) |
| **P1** | **声音克隆、OBS 独立音轨与开放分发** | ☑️ **官方商店与直装包已上架**（**iOS App Store** 大陆/香港/美区 [#248](https://github.com/VUILabsAI/Luna-Translator/pull/248)、**Google Play** [#259](https://github.com/VUILabsAI/Luna-Translator/pull/259)、**macOS DMG**、签名 **Android 大陆/国际 APK**，含托管声音克隆与热词；Track 4 噪声/热词评测 [#212](https://github.com/VUILabsAI/Luna-Translator/pull/212)）· ☑️ **多架构 GHCR Docker 镜像**（[#78](https://github.com/VUILabsAI/Luna-Translator/pull/78)）与 **GitHub Release 预编译包**（`macOS` Universal `.tar.gz`、`Linux x86_64` `.tar.gz` + `.deb` 构建、`Windows x86_64` `.zip` + `CLIENT-SHA256SUMS.txt`，[#76](https://github.com/VUILabsAI/Luna-Translator/pull/76)、[#261](https://github.com/VUILabsAI/Luna-Translator/pull/261)、[#264](https://github.com/VUILabsAI/Luna-Translator/pull/264)）。**规划中**：开源**零样本声音克隆 TTS** 适配器（`CosyVoice` / `F5-TTS` / `Chatterbox`）、**OBS 独立翻译音轨**、弱网端侧回退字幕，以及 **Homebrew Cask / WinGet &amp; Scoop / Flatpak &amp; AppImage / F-Droid** 分发。 | [#60](https://github.com/VUILabsAI/Luna-Translator/issues/60), [#61](https://github.com/VUILabsAI/Luna-Translator/issues/61), [#62](https://github.com/VUILabsAI/Luna-Translator/issues/62), [#51](https://github.com/VUILabsAI/Luna-Translator/issues/51) |
| **P1** | **开发者 SDK、无头自动化与 AI Agent 生态** | ☑️ **Go v3 快速开始示例**、**零图形依赖 Linux/Windows 无头守护端与 JSON-RPC CLI**（[#261](https://github.com/VUILabsAI/Luna-Translator/pull/261)、[#264](https://github.com/VUILabsAI/Luna-Translator/pull/264)）与 **零依赖 Node 22+ 评测 CLI**（[#97](https://github.com/VUILabsAI/Luna-Translator/pull/97)）。**规划中**：官方 **Python / TypeScript 流式 SDK**、**WebRTC / LiveKit / SIP 媒体网关连接器**，以及面向会议 Agent 与自动化管线的 **MCP（Model Context Protocol）** 桥接服务。 | [#90](https://github.com/VUILabsAI/Luna-Translator/issues/90), [Discussions #95](https://github.com/VUILabsAI/Luna-Translator/discussions/95) |
| **P2** | **垂直实时扩展场景** | 会议实时回复提词器、低占用游戏语音悬浮字幕与本地音视频批量转译配音。 | [#51](https://github.com/VUILabsAI/Luna-Translator/issues/51) |

[完整优先级路线图与需求来源](docs/roadmap.zh-CN.md)（[English](docs/roadmap.md)） · [现有场景指南](solutions/README.md) · [开放认领的 `help wanted` Issue](https://github.com/VUILabsAI/Luna-Translator/issues?q=is%3Aissue+is%3Aopen+label%3A%22help+wanted%22)

<details>
<summary><strong>社区版界面模拟演示（无需 API Key）</strong></summary>

[![Web 社区版模拟会话记录：中英示例字幕与音频回放控件](docs/assets/community-web-demo.jpg)](docs/assets/community-web-demo.mp4)

[观看模拟界面录屏（MP4）](docs/assets/community-web-demo.mp4)：在默认 `DEMO_MODE=true` 下用 WAV 输入体验字幕、历史记录和回放流程（示例字幕由模拟模式生成）。真实语音同传效果请直接查看顶部的 [真实同传演示](#真实同传演示)。

</details>

## 企业与开发者解决方案

除开箱即用的 C 端应用外，Luna Translator 同步提供面向**企业集成与行业场景**的实时同传 API 与可落地参考架构，覆盖服务端直连与私有工作区二次开发两种模式：

### 1. 两种接入路径与协议边界

| 接入模式 | 适用场景与鉴权协议 | 文档与可运行入口 |
|---|---|---|
| **模式 A：服务端直连官方同传 v3 API（推荐 B 端产品嵌入）** | 自有后端通过 WebSocket 直连 **`wss://api.vuilabs.cn/v1/interpret/stream`**（中国大陆）或 **`wss://api.vuilabs.ai/v1/interpret/stream`**（海外国际），握手使用 `X-API-Key`（密钥仅由业务服务端持有）。支持 14 输入 / 19 输出语种、预置音色/原声克隆、术语热词与 `request_id` 级用量计量。 | [国内同传 API（`doc.vuilabs.cn`）](https://doc.vuilabs.cn/api-reference/live-translate/) · [海外同传 API（`doc.vuilabs.ai`）](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret)（[获取 API Key](https://www.vuilabs.ai?referralCode=gh_interpret)） · [Go v3 示例](examples/quickstart/README.md) |
| **模式 B：私有部署开源 Go 中继与多端工作区（Apache-2.0 二次开发）** | Docker Compose 部署 `backend/`（`/ws/translate` + `/overlay`）与 `web/`，复用开源 Web / iOS / macOS / Linux / Windows / Android 客户端并自由切换 **Luna / OpenAI Realtime / Gemini Live / 百炼**。<br/>⚠️ *边界提示*：社区后端内置 Luna 适配器（`backend/providers/lunapublic/`）使用 `LUNA_WS_URL` + `Authorization: Bearer`，**请勿与直连 v3 API 的 `X-API-Key` 端点及凭据混用**。 | [模型服务与协议（`docs/providers.md`）](docs/providers.md) · [Docker 部署指南](docs/deployment.md) |

### 2. 四大行业场景落地方案（[`solutions/`](solutions/README.md)）

| 场景方案 | 开箱方案（C 端 / 开源自托管） | 企业系统集成（B 端业务接入 v3 API） | 详细文档 |
|---|---|---|---|
| **听课与大型峰会** | 单讲师开麦 / WAV 字幕译音；规划 1 对 N 扫码免安装广播房间（[#57](https://github.com/VUILabsAI/Luna-Translator/issues/57)） | 服务端接入讲师单路音轨，向多语种学生端/会场大屏分发译文与合成译音（含 13.81 s 实测音频与验收日志） | [`solutions/classroom/`](solutions/classroom/README.md) |
| **多语种会议** | Web 单路麦克风/WAV 字幕与译音，macOS ScreenCaptureKit、Linux PipeWire/PulseAudio 与 Windows WASAPI Process Loopback 捕获会议软件系统音 | 服务端隔离各参会人音轨独立推流，按听众语种分发字幕/译音（防回注与合规参考） | [`solutions/meeting/`](solutions/meeting/README.md) |
| **直播与推流（OBS）** | 进程外 OBS Browser Source 透明双语字幕源（`/overlay` + `/ws/overlay`，零崩 OBS） | 配合虚拟声卡/独立音轨路由，将原声与多语译音分轨推送至直播平台或导播台 | [`solutions/livestream/`](solutions/livestream/README.md) |
| **双向通话与客服** | 同一设备上中英面对面轮流对话与双轨回放 | 第三方 RTC / 电话 SIP 媒体网关接入双路独立音轨，互向注入译音并处理挂断收尾 | [`solutions/calls/`](solutions/calls/README.md) |

## 公开评测基准

**FLEURS · RealSI · xCOMET · MetricX-24** —— 我们认为「最快、最准、最贴合场景」必须用**公开可复现的数据说话**。Luna Translator 内置开放同传评测框架与零依赖 Node 22+ 自动化 CLI，可在同一套 `/ws/translate` 真实语速推流条件下横向对比 **Luna 公共 API**、**OpenAI Realtime API**、**Google Gemini Live API** 与 **阿里云百炼**。

| 评测赛道 | 公开数据集 / 场景 | 标准化指标 | 必交可审计产物 |
| --- | --- | --- | --- |
| **赛道 1 · 多语种基准** | **Google FLEURS**（102 种语言） | **xCOMET**（`[0, 1]` ↑）· **MetricX-24**（`[0, 25]` ↓） | `dataset-manifest.jsonl` + `raw-events.jsonl` |
| **赛道 2 · 实时同传延迟** | **RealSI**（真实同传流式场景） | **TTFT** / **TTFA** / **RTF**（P50 & P90） | `predictions.jsonl` + `scores-xcomet*.json` |
| **赛道 3 · 语音翻译语料** | **CoVoST 2 · MuST-C · CVSS** | 译文质量 + 流式稳定性与完整度 | `scores-metricx24.jsonl` + `summary.json` |
| **赛道 4 · 真实业务场景** | 会议、讲座、口音、中英夹杂与专有名词 | 延迟 + 术语准确率 + 人工听感回放 | 完整可复现结果包（`config.json` + `README.md`） |

```sh
# 零 npm 依赖一键跑通本地同传中继评测（Node 22+）：
node benchmarks/scripts/run-benchmark.mjs \
  --providers luna --track fleurs --source zh --target en \
  --password-file data/admin-password \
  --manifest path/to/dataset-manifest.jsonl --out results/luna-fleurs-zh-en
```

**[评测指南与数据规范](benchmarks/README.zh-CN.md)**（[English](benchmarks/README.md)） · **[同传模型评测专区（Discussion #95）](https://github.com/VUILabsAI/Luna-Translator/discussions/95)** · **[提交你的评测报告](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml)** · **[多 API 评测追踪（#90）](https://github.com/VUILabsAI/Luna-Translator/issues/90)**

### 核心实测成绩摘要（历史基线，详见 [`benchmarks/`](benchmarks/README.zh-CN.md)）

以下为 2026 年 9–10 月实测对比摘要（`XCOMET-XXL` ↑ 与有参考 `MetricX-24 Hybrid XXL v2p6` ↓；完整分组数据与复现规范见 [评测总览](benchmarks/README.zh-CN.md#五社区对比榜单基线与开放提交)）：

| 评测维度 | 样本规模 | **LunaLT（小月翻译）** | 主要对比系统 |
|---|---|---|---|
| **FLEURS 15 语向实时平均** | 2,250 条（15 方向 × 150 条） | **xCOMET `0.8699` (#1)** · **MetricX-24 `2.75` (#1)** · **LAAL `1.61 s` (#1)** | Qwen3.8-LiveTranslate（`0.8686` / `3.20` / `2.62 s`）· Gemini 3.5 Live（`0.7629` / `5.17` / `2.77 s`） |
| **RealSI 长讲话（`zh → en`）** | 10 段（3–7 分钟真实演讲） | **MetricX-24 `2.94` (#1)** · **LAAL `2.07 s` (#1)** · xCOMET `0.8988` | Qwen3.8（`0.9130` / `3.46` / `10.15 s`）· Hy-SimulMT（`2.21 s`）· Gemini 3.5（`2.94 s`）· GPT-Realtime（`4.28 s`） |
| **RealSI 长讲话（`en → zh`）** | 10 段（3–7 分钟真实演讲） | **LAAL `1.87 s` (#1)** · MetricX-24 `2.47` · xCOMET `0.8141` | Qwen3.8（`0.8302` / `2.44` / `5.50 s`）· Hy-SimulMT（`2.21 s`）· Gemini 3.5（`2.61 s`）· GPT-Realtime（`5.20 s`） |
| **ACL 60/60 术语命中（`en → zh`）** | 10 场演讲（2,552 次术语） | **开启术语表：`92.8%` (#1)** · **xCOMET `0.8640` (#1)**（关术语 `85.9%`） | Hy-SimulMT-30B（`84.1%` / `0.8041`）· Gemini 3.5 Live（`85.4%` / `0.7571`） |

## 最新动态

- **2027-01-02 · [v0.4.0](https://github.com/VUILabsAI/Luna-Translator/releases/tag/v0.4.0)** · **六端全面开源、自由对话与本地同传**——品牌升级为 **LunaLingo: Live Translation（小月翻译）**，官方 App 上架 **iOS App Store**（大陆/香港/美区，[#248](https://github.com/VUILabsAI/Luna-Translator/pull/248)）与 **Google Play**（[#259](https://github.com/VUILabsAI/Luna-Translator/pull/259)）；正式开源 **Linux**（`Rust/GTK4` + 零图形依赖守护端/CLI + PipeWire/PulseAudio/WSLg 系统音隔离采集，[#261](https://github.com/VUILabsAI/Luna-Translator/pull/261)）与 **Windows**（`Rust/Win32+Direct2D` + 零图形依赖守护端/CLI + WASAPI Process Loopback，[#264](https://github.com/VUILabsAI/Luna-Translator/pull/264)）原生桌面社区版；新增 **中英免按键自由对话与 Luna 公共双语 API**（附 Python 示例，[#258](https://github.com/VUILabsAI/Luna-Translator/pull/258)）及 **原生 Go 本地语音同传中继**（[#273](https://github.com/VUILabsAI/Luna-Translator/pull/273)，配合离线参考栈 [#237](https://github.com/VUILabsAI/Luna-Translator/pull/237)、[#246](https://github.com/VUILabsAI/Luna-Translator/pull/246)）；更新 **3 分 24 秒五节全场景实机同传与多模型横向实测视频**（[#275](https://github.com/VUILabsAI/Luna-Translator/pull/275)）；合入 **字幕防闪烁稳定器与延迟埋点**（[#180](https://github.com/VUILabsAI/Luna-Translator/pull/180)、[#271](https://github.com/VUILabsAI/Luna-Translator/pull/271)）、**严格纯翻译护栏**（[#211](https://github.com/VUILabsAI/Luna-Translator/pull/211)、[#272](https://github.com/VUILabsAI/Luna-Translator/pull/272)）、**全端草稿/定稿区分与 `Jump to live`**（[#166](https://github.com/VUILabsAI/Luna-Translator/pull/166)、[#218](https://github.com/VUILabsAI/Luna-Translator/pull/218)、[#233](https://github.com/VUILabsAI/Luna-Translator/pull/233)–[#236](https://github.com/VUILabsAI/Luna-Translator/pull/236)）、**可撤销实时会话分享**（[#156](https://github.com/VUILabsAI/Luna-Translator/pull/156)）、**耳机断开自动暂停/恢复**（[#228](https://github.com/VUILabsAI/Luna-Translator/pull/228)、[#232](https://github.com/VUILabsAI/Luna-Translator/pull/232)、[#239](https://github.com/VUILabsAI/Luna-Translator/pull/239)）、**Web 5 语种界面 / 8 语种 README / 阿语与乌尔都语 RTL**（[#162](https://github.com/VUILabsAI/Luna-Translator/pull/162)、[#164](https://github.com/VUILabsAI/Luna-Translator/pull/164)、[#223](https://github.com/VUILabsAI/Luna-Translator/pull/223)、[#241](https://github.com/VUILabsAI/Luna-Translator/pull/241)、[#254](https://github.com/VUILabsAI/Luna-Translator/pull/254)–[#257](https://github.com/VUILabsAI/Luna-Translator/pull/257)、[#267](https://github.com/VUILabsAI/Luna-Translator/pull/267)–[#269](https://github.com/VUILabsAI/Luna-Translator/pull/269)）、**Track 4 噪声鲁棒性与热词评测**（[#212](https://github.com/VUILabsAI/Luna-Translator/pull/212)）及 70 余项社区稳定性修复（[#260](https://github.com/VUILabsAI/Luna-Translator/pull/260)、[#270](https://github.com/VUILabsAI/Luna-Translator/pull/270)、[#274](https://github.com/VUILabsAI/Luna-Translator/pull/274)）。
- **2026-12-16 · [v0.3.4](https://github.com/VUILabsAI/Luna-Translator/releases/tag/v0.3.4)** · 登顶 **Trendshift 全语言日榜 `#1`**（与 **TypeScript 日榜 `#1`** 双榜第一），并合入 **7 位社区开发者贡献的 14 项稳定性与体验修复**：**Go 中继与上游适配器生命周期加固**（上游报错后不再误发 `finished` [#116](https://github.com/VUILabsAI/Luna-Translator/pull/116)、阿里云取消断连/收尾超时/空音频过滤 [#119](https://github.com/VUILabsAI/Luna-Translator/pull/119)、OpenAI 中途断连报错/错误帧去重/迟到转写等待窗口 [#125](https://github.com/VUILabsAI/Luna-Translator/pull/125)、连续无静音 45 秒切段上限 `MAX_SEGMENT_SECONDS=45` [#100](https://github.com/VUILabsAI/Luna-Translator/pull/100) `@JuanMCanchala`）、**Web 与历史回放/字幕修复**（Solo 切后台暂停与社区版入口收敛 [#117](https://github.com/VUILabsAI/Luna-Translator/pull/117) `@RinZ27`、双轨独立 SRT/WebVTT 时间轴 [#108](https://github.com/VUILabsAI/Luna-Translator/pull/108) 与社区版 `input.wav` 归档回放/搜词跳播 [#107](https://github.com/VUILabsAI/Luna-Translator/pull/107) `@RiyanshJaiswal`）、**OBS 字幕源与 macOS 优化**（多语种源字幕去重 [#121](https://github.com/VUILabsAI/Luna-Translator/pull/121) 与流式空格保留 [#105](https://github.com/VUILabsAI/Luna-Translator/pull/105) `@codemaster844`、已提交字幕防重复草稿 [#118](https://github.com/VUILabsAI/Luna-Translator/pull/118) `@RiyanshJaiswal`、macOS 播放收尾有界等待与收尾阶段允许取消 [#123](https://github.com/VUILabsAI/Luna-Translator/pull/123) `@hexwander`）、**镜像与评测 CLI 完善**（后端发布镜像写入 `BUILD_SHA` [#122](https://github.com/VUILabsAI/Luna-Translator/pull/122) `@Bilal-Tech18`、流式 `TTFT`/快照修复 [#106](https://github.com/VUILabsAI/Luna-Translator/pull/106) 及分提供商 xCOMET 路径 [#120](https://github.com/VUILabsAI/Luna-Translator/pull/120) `@tikyayl`），并上线[全球同传 API 文档站](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret)（[#114](https://github.com/VUILabsAI/Luna-Translator/pull/114)）。
- **2026-12-12 · [v0.3.3](https://github.com/VUILabsAI/Luna-Translator/releases/tag/v0.3.3)** · 合入 **5 项社区开发者贡献的 Web 实用升级**——一键导出 **SRT / WebVTT 字幕**（[#92](https://github.com/VUILabsAI/Luna-Translator/pull/92) `@Jaym-0`，关闭 [#42](https://github.com/VUILabsAI/Luna-Translator/issues/42)）、**历史会话关键词搜索与时间戳跳播**（[#89](https://github.com/VUILabsAI/Luna-Translator/pull/89) `@JuanMCanchala`，关闭 [#73](https://github.com/VUILabsAI/Luna-Translator/issues/73)）、**切后台 60 秒自动暂停对话采集**（[#83](https://github.com/VUILabsAI/Luna-Translator/pull/83) `@zy19940510`，关闭 [#67](https://github.com/VUILabsAI/Luna-Translator/issues/67)）、**开麦 5 秒静音非阻塞提示**（[#88](https://github.com/VUILabsAI/Luna-Translator/pull/88) `@TssHack`，关闭 [#71](https://github.com/VUILabsAI/Luna-Translator/issues/71)）及 **停止采集尾部补零防尾句截断**（[#82](https://github.com/VUILabsAI/Luna-Translator/pull/82) `@Gamttae`，关闭 [#68](https://github.com/VUILabsAI/Luna-Translator/issues/68)）；同步发布 **公开同传评测框架与一键自动化 CLI**（`FLEURS` · `RealSI` · `xCOMET` · `MetricX-24`，[#93](https://github.com/VUILabsAI/Luna-Translator/pull/93)、[#94](https://github.com/VUILabsAI/Luna-Translator/pull/94)、[#97](https://github.com/VUILabsAI/Luna-Translator/pull/97)、[Discussion #95](https://github.com/VUILabsAI/Luna-Translator/discussions/95)），并打通国内/国际双官网与美/港/大陆 iOS App Store 及 macOS/Android 官方直链。
- **2026-12-11 · [v0.3.2](https://github.com/VUILabsAI/Luna-Translator/releases/tag/v0.3.2)** · 交付进程外 **OBS Browser Source 透明双语字幕源**（`/overlay` + `/ws/overlay`，[#75](https://github.com/VUILabsAI/Luna-Translator/pull/75)，关闭 [#45](https://github.com/VUILabsAI/Luna-Translator/issues/45)），加固 `/ws/translate` 鉴权前会话槽位安全（[GHSA-w7vj-vf9m-5r9j](https://github.com/VUILabsAI/Luna-Translator/security/advisories/GHSA-w7vj-vf9m-5r9j)，[#81](https://github.com/VUILabsAI/Luna-Translator/pull/81)），新增 Web 实时译音倍速调节（`0.75x–1.5x`，[#79](https://github.com/VUILabsAI/Luna-Translator/pull/79) `@JuanMCanchala`），同步 macOS 悬浮字幕与 Web 长会话性能修复（[#80](https://github.com/VUILabsAI/Luna-Translator/pull/80)），并在 Release 自动附带 Android APK 与 macOS Universal 客户端包（[#76](https://github.com/VUILabsAI/Luna-Translator/pull/76)）。
- **2026-12-10 · [v0.3.1](https://github.com/VUILabsAI/Luna-Translator/releases/tag/v0.3.1)** · 新增 **Google Gemini Live API（BYOK）** 实时语音同传适配器（`backend/providers/gemini/`），由社区开发者 `@JuanMCanchala` 贡献合入（[#64](https://github.com/VUILabsAI/Luna-Translator/pull/64)，关闭 [#41](https://github.com/VUILabsAI/Luna-Translator/issues/41)），同步四端 `Gemini Live` 显示名（[#65](https://github.com/VUILabsAI/Luna-Translator/pull/65)）并发布多架构 `:0.3.1` GHCR 镜像。
- **2026-12-10 · [v0.3.0](https://github.com/VUILabsAI/Luna-Translator/releases/tag/v0.3.0)** · 正式开源原生 **macOS**（[`macos/`](macos/README.md)）与 **Android**（[`android/`](android/README.md)）社区版客户端，公开多架构 GHCR 容器镜像，并发布[全场景同声传译开源路线图](docs/roadmap.zh-CN.md)。
- **2026-12-10 · [v0.2.1](https://github.com/VUILabsAI/Luna-Translator/releases/tag/v0.2.1)** · 发布多架构 GHCR 容器镜像（`compose.images.yaml`）与 Web 实时同传快捷键（`M` 静音、`Space` 暂停/继续），由社区开发者 `@JuanMCanchala` 与 `@krsumit193-crypto` 贡献合入。
- **2026-12-09 · [v0.2.0](https://github.com/VUILabsAI/Luna-Translator/releases/tag/v0.2.0)** · 新增全球通用 **OpenAI Realtime API（BYOK）** 适配器、60 秒快速启动指南与流式架构延迟文档。

<details>
<summary>历史版本动态（v0.1.0–v0.1.5）</summary>

- **v0.1.5** · Web 中英德界面切换、百炼多语种输入，以及 Luna 粤语字幕、译音与回放。[发布说明](docs/archive/release-v0.1.5.md#中文)
- **2026-12-04 · [v0.1.4](https://github.com/VUILabsAI/Luna-Translator/releases/tag/v0.1.4)** · 社区版安全维护更新，升级 WebSocket 依赖和 Go 工具链。[发布说明](docs/archive/release-v0.1.4.md)
- **2026-12-03 · [v0.1.3](https://github.com/VUILabsAI/Luna-Translator/releases/tag/v0.1.3)** · 首次在发行包中提供 [iOS 社区版源码](ios/README.md)。社区 Web 按录音开始时间保存和排序历史记录，支持导出 TXT，并在语音识别中断或上游连接失败时显示提示。[发布说明](docs/archive/release-v0.1.3.md)
- **2026-11-29 · main** · 自托管 Web 的浏览器标题、登录页和会话分享入口统一使用「Luna 同传」，iOS 社区版同步更新简体中文工作区名称。
- **2026-11-27 · main** · 社区 Web 修复原文识别重连后字幕停止更新的问题，Welcome 页更新简繁品牌名。Go 后端的 Luna Bearer 适配器改用结构化术语词对，VAD 默认关闭。[模型配置与协议](docs/providers.md)
- **2026-11-24 · [v0.1.2](https://github.com/VUILabsAI/Luna-Translator/releases/tag/v0.1.2)** · 参考 iOS 1.0.11（131）与 Android 87 的历史加载优化，社区 Web 先显示服务端已有记录，在后台补存并刷新列表。历史详情可重新检查暂缺的音轨，保留已可播放的音频。晚到的浏览器检查点不会覆盖已完成的记录。社区 Web 沿用 iOS 1.0.11（128）的界面样式。
- **2026-11-23 · [v0.1.1](https://github.com/VUILabsAI/Luna-Translator/releases/tag/v0.1.1)** · 新增四个双语场景指南和 Go Quickstart。听课示例附带真实中译英的译文和译音。公开发行包已通过干净环境的 Docker Compose 启动、WAV 输入和浏览器回放验收。[验收记录](docs/validation.md#v011)
- **2026-10-30 · [v0.1.0](https://github.com/VUILabsAI/Luna-Translator/releases/tag/v0.1.0)**：发布首个 Web + Go 后端社区版，提供 Docker Compose 启动、Luna / 百炼适配、历史与音频归档、可撤销分享，以及独立的公开 CI。

</details>

## 从实时交流，到回听分享

| 场景 | 如何使用 |
|---|---|
| 单人同传 | 选择输入和目标语言，查看原译文并播放译音；一次最多选择 3 种目标语言。 |
| 面对面对话 | 中英双方轮流发言，切换当前发言方，上下两侧分别查看对应语言字幕。 |
| 会后回听 | 打开历史，查看已保存文字，播放或下载原音与译音 WAV。 |
| 分享记录 | 为**进行中的实时会话**或已保存历史生成可撤销快照链接（历史最长 30 天），接收者无需工作区密码即可查看。 |
| 开发与联调 | 无模型密钥时走模拟流程，也可用 PCM16 WAV 按实时速度复现同传链路。 |

### 核心能力

- **多语种实时字幕与译音**：Luna 公共 API 支持 14 种输入 / 19 种输出语言（单次最多 3 种目标语言，含粤语音轨与术语热词）；同时支持 OpenAI Realtime（18 种语言）、Google Gemini Live（16 kHz 直推）与百炼 LiveTranslate 欧洲语种输入。
- **六端原生客户端与 OBS 字幕源**：覆盖 Web（5 种界面语言 + 阿语/乌尔都语 RTL）、iOS、macOS / Linux / Windows（免外置虚拟声卡系统音隔离直采、置顶双语悬浮字幕及 Linux/Windows 无头守护端）、Android，以及进程外防崩溃 OBS `/overlay`。
- **单人与双向对话模式**：单人同传支持实时译音倍速（`0.75x–1.5x`）、草稿/定稿区分与 `Jump to live`；对话模式支持中英轮流发言，完整保留双方文本与音轨。
- **会话归档、检索与字幕导出**：本地数据卷持久保存历史及 `input.wav` / 译音 WAV，支持关键词搜索、时间戳跳播与双轨 SRT / WebVTT 一键导出。
- **可撤销实时与历史分享**：支持分享进行中的实时会话或最长 30 天的历史快照，无需暴露工作区密码；撤销链接或删除原会话后立即失效。
- **多模型可插拔与零 GPU 部署**：统一 Go 适配器接入 Luna、OpenAI Realtime、Gemini Live、百炼及离线 Docker Compose 参考栈；仅需两个容器与一个数据卷，无需外部数据库或短信平台。

## 参考架构

![Luna Translator 社区版全平台架构：Web、桌面与移动原生五端及 OBS 字幕源经同源网关接入 Go 流式中继，连接持久化数据卷与外部模型 API](docs/assets/architecture.svg)

模型凭据保留在后端。Web、桌面与移动原生客户端（iOS / macOS / Linux / Windows / Android）以及 OBS `/overlay` 统一接入 Go 流式中继，由后端编排 Luna 公共 API、OpenAI Realtime、Google Gemini Live 或可选百炼服务并持久化会话。完整接口与数据生命周期见 [架构说明](docs/architecture.md) 与 [服务协议](docs/providers.md)。

## 安装与快速开始

> 社区版可在本机运行模拟体验，无需模型 API Key。只需要直接调用同传 API 时，中国大陆用户请看 [国内同传 API 文档（`doc.vuilabs.cn`）](https://doc.vuilabs.cn/api-reference/live-translate/)，海外用户请看 [海外/国际同传 API 文档（`doc.vuilabs.ai`）](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret)（[获取海外 API Key](https://www.vuilabs.ai?referralCode=gh_interpret)）及 [Go API 快速开始](examples/quickstart/README.md)（使用 `X-API-Key`）。社区版通过 [Bearer 模型适配器](docs/providers.md#luna-公共-api首选专用同传)接入自己的模型服务。

### 1. 下载项目

安装 [Docker Engine / Docker Desktop 与 Compose](https://docs.docker.com/compose/install/)，然后克隆仓库：

```sh
git clone https://github.com/VUILabsAI/Luna-Translator.git
cd Luna-Translator
```

也可以从 [Releases](https://github.com/VUILabsAI/Luna-Translator/releases) 下载 ZIP 或 tar.gz 并解压；同页提供 SHA-256 校验文件。

### 2. 一条命令启动

**最快方式（直接拉取公开多架构 GHCR 镜像，支持 `linux/amd64` + `linux/arm64`，免本地编译）：**

```sh
docker compose -f compose.yaml -f compose.images.yaml up -d
```

**或本地源码构建启动**（脚本会自动等待健康检查并打印工作区密码）：

macOS / Linux：

```sh
sh ./start.sh
```

Windows PowerShell：

```powershell
./start.ps1
```

打开 <http://localhost:8088> 登录即可体验（使用 `compose.images.yaml` 时，可通过 `docker compose exec backend cat /data/admin-password` 查看自动生成的工作区密码）。

Docker 部署无需本机安装 Node.js 或 Go。需要自定义端口、远程 HTTPS、备份或升级时，参见 [部署指南](docs/deployment.md)。

> **默认模拟模式**只显示固定示例字幕和提示音，不会识别或翻译实际语音。模拟音频进入本机后端；接入真实服务后，音频才会发送给所配置的提供方。

### 3. 试用一次会话

选择输入和输出语言，点击「开始同传」，完成音频授权后开始说话。也可先选择无压缩 PCM16 WAV，按实时速度发送测试音频。会话完成后，可以查看历史、回放音频或生成分享链接；面对面交流时切换「对话」模式。

## 接入模型服务

各项能力可以按需配置：

| 能力 | 推荐服务 | 接入准备 | 在社区版中的用途 |
|---|---|---|---|
| **专用同传（首选）** | **[Luna 公共 API](https://simultrans.lunalabs.cn/api-docs)** | `LUNA_API_KEY`（注册即送约 10 分钟额度） | 支持 **14 种输入语言、19 种输出语言**（见 [社区版 Bearer 文档](https://simultrans.lunalabs.cn/api-docs)）；实时译文与合成语音（含粤语音轨）、术语热词与可选 VAD。直连 B 端 v3 `X-API-Key` 接口见 [国内文档（`doc.vuilabs.cn`）](https://doc.vuilabs.cn/api-reference/live-translate/) / [海外文档（`doc.vuilabs.ai`）](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret)（[获取海外 API Key](https://www.vuilabs.ai?referralCode=gh_interpret)）。 |
| 全球通用 BYOK 同传 | [OpenAI Realtime API](docs/providers.md#openai-realtime-api全球通用-byok) | `OPENAI_API_KEY` | 18 种输入/输出语言实时语音同传，服务端自动完成 `16 kHz → 24 kHz` 重采样与并行原文转写。 |
| 全球通用 BYOK 同传 | [Google Gemini Live API](docs/providers.md#google-gemini-live-api全球通用-byok) | `GEMINI_API_KEY` | 直接推流 `16 kHz` PCM16（`gemini-4-live-translate`），输出 24 kHz 译音，支持源语种自动识别与可选预设音色。 |
| 原文识别 | [百炼 `qwen3-asr-flash-realtime`](https://help.aliyun.com/zh/model-studio/real-time-speech-recognition-user-guide) | API Key、工作空间与地域 | 为 Luna 链路补充原文字幕。 |
| 可选翻译服务 | [百炼 Qwen LiveTranslate](https://help.aliyun.com/en/model-studio/qwen3-5-livetranslate-flash-realtime) | API Key、工作空间与地域 | Web 单人同传支持中、英、德、西、意、瑞典、法、荷兰和丹麦语输入。 |
| 向量评分 | [百炼 `text-embedding-v4`](https://help.aliyun.com/zh/model-studio/text-embedding-synchronous-api) | API Key 与 Embedding 完整接口地址 | 通过后端接口计算整段原译文相似度，供开发者调用与扩展。 |

先复制配置示例（macOS / Linux 使用 `cp .env.example .env`；PowerShell 使用 `Copy-Item .env.example .env`），再编辑 `.env`：

```dotenv
# 方案 1（首选，专用同传）：Luna 公共 API — 支持 14 种输入、19 种输出语言，含粤语音轨、术语热词与可选 VAD（注册即送约 10 分钟同传额度）。
# 社区版 Bearer 文档与密钥申请：https://simultrans.lunalabs.cn/api-docs
# 直连 B 端 v3 X-API-Key 文档：https://doc.vuilabs.cn/api-reference/live-translate/（国内） | https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret（海外：https://www.vuilabs.ai?referralCode=gh_interpret）
DEMO_MODE=false
LUNA_API_KEY=your-luna-api-key
# 可选热词与推理侧 VAD：
# LUNA_ENABLE_VAD=false
# LUNA_HOTWORDS='[{"source":"西湖","target":"West Lake"}]'

# 方案 2（全球通用 BYOK）：OpenAI Realtime API，只填 OPENAI_API_KEY 即可开箱跑通。
# OPENAI_API_KEY=your-openai-api-key
# OPENAI_REALTIME_MODEL=gpt-realtime
# OPENAI_REALTIME_VOICE=alloy

# 方案 3（全球通用 BYOK）：Google Gemini Live API，只填 GEMINI_API_KEY 即可开箱跑通。
# GEMINI_API_KEY=your-gemini-api-key
# GEMINI_LIVE_MODEL=gemini-4-live-translate
# GEMINI_LIVE_VOICE=

# 方案 4：可选百炼原文识别。设为 true 同时启用 LiveTranslate。
ENABLE_BAILIAN_TRANSLATE=false
DASHSCOPE_API_KEY=
DASHSCOPE_WORKSPACE_ID=
DASHSCOPE_REGION=cn-beijing
```

> [!NOTE]
> **欢迎参与多模型同传横向评测与数据集共建（`FLEURS` · `RealSI` · `CoVoST 2` · 真实场景）**：在 `.env` 中同时填入 `LUNA_API_KEY` 与其他服务商密钥后，即可在设置中自由切换、用同一段 16 kHz WAV 录音横向对比首字延迟（`TTFT`）、译音延迟（`TTFA`）、长流滞后（`StreamLAAL`）、术语命中率与 14 输入 / 19 输出语种表现。查看 [**同传模型评测框架（`benchmarks/`）**](benchmarks/README.zh-CN.md)、[**提交评测报告表单**](https://github.com/VUILabsAI/Luna-Translator/issues/new?template=model_benchmark.yml)，或参与 [**Issue #90**](https://github.com/VUILabsAI/Luna-Translator/issues/90) 与 [**Discussions 讨论区**](https://github.com/VUILabsAI/Luna-Translator/discussions)！

重新运行启动脚本以应用配置。更多参数（热词、VAD、粤语音轨、自定义 Realtime 网关与协议细节）见 [模型配置与协议](docs/providers.md)（[English](docs/providers.en.md)）及 [流式架构与延迟指南](docs/engineering-streaming.md)。自己的 `.env` 和密钥应留在本机，不提交到仓库或公开 Issue。

## 本地开发

需要 **Node.js 22.12+、Go 1.26.11+**。在仓库根目录安装依赖：

```sh
npm ci
```

macOS / Linux 在一个终端启动模拟后端：

```sh
DATA_DIR="$PWD/data" DEMO_MODE=true go -C backend run .
```

在另一个终端启动前端：

```sh
npm run dev --workspace web
```

打开 <http://localhost:5173>。首次生成的工作区密码位于 `data/admin-password`；前端通过 Vite 代理连接本机 `8080` 后端。

构建与检查：

```sh
npm run build
npm test
go -C backend test -race ./...
python3 scripts/check-public-content.py
```

| 目录 | 内容 |
|---|---|
| `web/` | Web 页面、音频交互、历史与分享界面。 |
| [`ios/`](ios/README.md) | SwiftUI iOS 客户端、原生音频和模拟器测试。 |
| [`macos/`](macos/README.md) | SwiftUI macOS 客户端、ScreenCaptureKit 系统音频捕获、悬浮双语字幕与原生音频引擎。 |
| [`linux/`](linux/README.md) | Rust Linux 社区版（零图形依赖无头守护端/CLI、`PROTOCOL.md` 音频引擎、GTK4 桌面端与置顶双语悬浮字幕）。 |
| [`windows/`](windows/README.md) | Rust Windows 社区版（零图形依赖无头守护端/CLI、WASAPI Process Loopback 音频引擎、Win32/Direct2D 桌面端与可穿透悬浮双语字幕）。 |
| [`android/`](android/README.md) | Kotlin + Jetpack Compose Android 客户端与原生音频核心引擎。 |
| `packages/core/`、`packages/ui-shared/` | 共享文本状态、协议与浏览器音频逻辑。 |
| `backend/community/` | 独立工作区 API、会话编排与持久化。 |
| `backend/providers/` | 外部模型服务客户端适配器。 |
| [`benchmarks/`](benchmarks/README.zh-CN.md) | 实时同传模型评测基准框架（`FLEURS`、`RealSI`、`CoVoST 2`）、报告模板与社区榜单。 |
| [`solutions/`](solutions/README.md) | 会议、听课、直播和通话的场景指南与接入范围。 |
| [`examples/quickstart/`](examples/quickstart/README.md) | 可运行的同传 v3 Go 示例（支持[中国大陆](https://doc.vuilabs.cn/api-reference/live-translate/)与[海外国际](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret)接口）。 |
| [`examples/bilingual/`](examples/bilingual/README.md) | 可运行的[中英自由对话（Bilingual）API](https://simultrans.lunalabs.cn/api-docs?doc=bilingual) Python 示例与离线单元测试。 |
| `docs/` | 架构、部署、服务接入、验收与路线图。 |

## 部署范围与验收说明

社区版面向**单工作区部署**。使用同一部署密码的人共享历史与模型额度。不同用户需要独立部署，远程浏览器麦克风需要有效 HTTPS。

已完成合成语音与 WAV 实时流、Web 历史与实时/历史分享、Docker 启动、六端 CI 以及 macOS / Linux（Ubuntu 24.04）/ Windows 11 桌面端系统音回环与自检管线验证；跨设备真机声学矩阵、Safari / Edge 兼容性与多小时长稳压测仍在持续扩展中，具体记录见 [验证说明](docs/validation.md) 与 [全场景同声传译路线图](docs/roadmap.zh-CN.md)。

## 官方网页版与产品介绍

| 地区 | 官方网站（Welcome） | 官方网页版 |
|---|---|---|
| 中国大陆（`lunalabs.cn`） | [国内官网（简体中文）](https://simultrans.lunalabs.cn/welcome/?lang=zh-CN&utm_source=github) | [打开大陆网页版](https://simultrans.lunalabs.cn/) |
| 国际通用（`vuilabs.ai`） | [国际官网（English）](https://simultrans.vuilabs.ai/welcome/en/?utm_source=github) | [打开国际网页版](https://simultrans.vuilabs.ai/) |
| 美国（北美） | [北美官网（English）](https://simultrans.vuilabs.ai/us/welcome/?lang=en&utm_source=github) | [打开北美网页版](https://simultrans.vuilabs.ai/us/) |

官方网页版与独立部署的社区工作区使用各自的账号和数据。国际和北美网页版需要先登录。官方同传 API 的能力和协议见[国内同传 API 文档（`doc.vuilabs.cn`）](https://doc.vuilabs.cn/api-reference/live-translate/)与[海外/国际同传 API 文档（`doc.vuilabs.ai`）](https://doc.vuilabs.ai/api-reference/live-translate/?referralCode=gh_interpret)（[海外控制台 / 获取 API Key](https://www.vuilabs.ai?referralCode=gh_interpret)）。

### 官方移动端预览

<p>
  <img src="docs/assets/official-android-preview.jpg" alt="Android 1.0.11（90）访客首页与快速同传入口（模拟器截图）" width="205" />
</p>

29 秒 iPhone 真机中译英实时同传演示请直接查看顶部 [真实同传演示](#真实同传演示)。上方 Android 图片来自 1.0.11（90）构建的模拟器。

官方 iOS App 现已上架 [**中国大陆 App Store**](https://apps.apple.com/cn/app/id6806330215)、[**中国香港 App Store**](https://apps.apple.com/hk/app/lunalingo-live-translation/id6851758132) 与 [**美区 App Store**](https://apps.apple.com/us/app/lunalingo-live-translation/id6851758132)；官方 Android App 现已上架 [**Google Play**](https://play.google.com/store/apps/details?id=ai.vuilabs.simultrans)，官方桌面与安卓安装包亦可直接下载 [**macOS DMG**](https://simultrans.lunalabs.cn/api/downloads/macos/latest)、[**Android 中国大陆版 APK**](https://simultrans.lunalabs.cn/api/downloads/android/latest) 与 [**Android 海外国际版 APK**](https://simultrans.vuilabs.ai/api/downloads/android/intl/latest)，完整产品详情请访问 [国内官网（`lunalabs.cn`）](https://simultrans.lunalabs.cn/welcome/?lang=zh-CN&utm_source=github) 或 [国际官网（`vuilabs.ai`）](https://simultrans.vuilabs.ai/welcome/en/?utm_source=github)。自托管开源客户端构建指南见 [iOS](ios/README.md)、[macOS](macos/README.md)、[Linux](linux/README.md)、[Windows](windows/README.md) 与 [Android](android/README.md)。

#### 官方 Android APK 签名校验

> 官方客户端连接 VUI Labs 托管服务并包含闭源商业组件，并非从本开源仓库构建。

- **Google Play 官方商店**：[`https://play.google.com/store/apps/details?id=ai.vuilabs.simultrans`](https://play.google.com/store/apps/details?id=ai.vuilabs.simultrans)
- **中国大陆版官方 APK**：[`https://simultrans.lunalabs.cn/api/downloads/android/latest`](https://simultrans.lunalabs.cn/api/downloads/android/latest)（[实时版本与文件 SHA-256 JSON](https://simultrans.lunalabs.cn/api/downloads/android/latest.json)）
- **海外国际版官方 APK（Android 7.0+）**：[`https://simultrans.vuilabs.ai/api/downloads/android/intl/latest`](https://simultrans.vuilabs.ai/api/downloads/android/intl/latest)（[实时版本与文件 SHA-256 JSON](https://simultrans.vuilabs.ai/api/downloads/android/intl/latest.json)）
- **官方签名证书 SHA-256 指纹**（跨版本固定）：
  ```text
  F1:C9:63:21:B6:0A:7A:14:1C:62:22:BB:FB:5E:DA:EB:F3:3A:A5:97:1B:DC:D0:7D:AF:B1:CC:1C:40:76:33:60
  ```
  安装前可用 `apksigner verify --print-certs <file.apk>` 核对签名证书指纹。

## FAQ 与排障

- **没有 API Key 能运行吗？** 可以。默认模拟模式无需模型凭据，可体验字幕、历史和分享流程；真实翻译见[模型接入](#接入模型服务)。
- **启动失败或端口被占用？** 用 `docker compose logs` 查日志，必要时在 `.env` 中修改 `PORT`。更多问题见[部署排障](docs/deployment.md#常见问题)。
- **无法使用麦克风？** 检查浏览器权限；远程访问需要 HTTPS。也可选择无压缩 PCM16 WAV 文件测试。

## 项目状态

<p>
  <a href="https://github.com/VUILabsAI/Luna-Translator/stargazers"><img src="https://img.shields.io/github/stars/VUILabsAI/Luna-Translator?style=flat-square&logo=github&label=Stars&color=6E40C9" alt="GitHub Stars" /></a>
  <a href="https://github.com/VUILabsAI/Luna-Translator/releases/latest"><img src="https://img.shields.io/github/v/release/VUILabsAI/Luna-Translator?style=flat-square&label=Release&color=6E40C9" alt="最新社区版发行版本" /></a>
  <a href="#安装与快速开始"><img src="https://img.shields.io/badge/Docker%20Compose-self--hosted-6E40C9?style=flat-square&logo=docker&logoColor=white" alt="通过 Docker Compose 自托管" /></a>
  <a href="https://github.com/VUILabsAI/Luna-Translator/actions/workflows/ci.yml"><img src="https://github.com/VUILabsAI/Luna-Translator/actions/workflows/ci.yml/badge.svg?branch=main" alt="Community checks" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-Apache_2.0-blue.svg" alt="License: Apache-2.0" /></a>
  <img src="https://img.shields.io/github/languages/top/VUILabsAI/Luna-Translator" alt="仓库主要语言" />
</p>

### 榜单记录

<!-- rankings:records:start -->
<!-- 由 scripts/readme-badges.mjs 生成，请修改 docs/rankings.json 后重新运行 -->

#### 官方成就榜单

由 [Trendshift 官方成就页](https://trendshift.io/repositories/379533#achievements) 认证并实时托管的平台成就徽章。

| 名次 | 获得时间（UTC） | 徽章 | 说明 |
|---:|---|---|---|
| **#1** | 2026-11-29 | <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/daily?language=TypeScript" alt="Trendshift 日榜 · TypeScript · 官方成就" width="230" /></a> | Trendshift 日榜 · TypeScript · 官方成就 |
| **#6** | [2026 年第 49 周](https://trendshift.io/weekly/2026/49?language=TypeScript) | <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/weekly?language=TypeScript" alt="Trendshift 周榜 · TypeScript · 官方成就" width="230" /></a> | Trendshift 周榜 · TypeScript · 官方成就 |
| **#12** | 2026-11-29 | <a href="https://trendshift.io/repositories/379533#achievements"><img src="https://trendshift.io/api/badge/trendshift/repositories/379533/daily" alt="Trendshift 日榜 · 全语言 · 官方成就" width="230" /></a> | Trendshift 日榜 · 全语言 · 官方成就 |

#### 实时热度榜单

Trendshift 与 GitHub Trending 日榜 / 周榜已核验的实时快照历史最佳（按名次从高到低排列，同名次优先展示全语言榜，再按获得时间从新到旧）。

| 名次 | 获得时间（UTC） | 徽章 | 说明 |
|---:|---|---|---|
| **#1** | 2026-12-13 00:30:10 | <a href="https://trendshift.io/"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/trendshift-daily-all-1-dark.svg" /><img src="docs/assets/badges/rankings/trendshift-daily-all-1.svg" alt="Trendshift daily · all languages #1" width="255" height="44" /></picture></a> | Trendshift 日榜 · 全语言 |
| **#1** | 2026-12-14 00:35:14 | <a href="https://trendshift.io/weekly?language=TypeScript"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/trendshift-weekly-typescript-1-dark.svg" /><img src="docs/assets/badges/rankings/trendshift-weekly-typescript-1.svg" alt="Trendshift weekly · TypeScript #1" width="255" height="44" /></picture></a> | Trendshift 周榜 · TypeScript |
| **#1** | 2026-11-27 01:33:34 | <a href="https://trendshift.io/?language=TypeScript"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/trendshift-daily-typescript-1-dark.svg" /><img src="docs/assets/badges/rankings/trendshift-daily-typescript-1.svg" alt="Trendshift daily · TypeScript #1" width="255" height="44" /></picture></a> | Trendshift 日榜 · TypeScript |
| **#4** | 2026-11-30 05:35:15 | <a href="https://trendshift.io/weekly"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/trendshift-weekly-all-4-dark.svg" /><img src="docs/assets/badges/rankings/trendshift-weekly-all-4.svg" alt="Trendshift weekly · all languages #4" width="255" height="44" /></picture></a> | Trendshift 周榜 · 全语言 |

#### 主题榜单

GitHub Topics 各同声传译相关主题按累计 Star 排序的已核验历史最佳。

| 名次 | 获得时间（UTC） | 徽章 | 说明 |
|---:|---|---|---|
| **#1** | 2026-12-10 04:46:11 | <a href="https://github.com/topics/ai-translator?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-ai-translator-1-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-ai-translator-1-zh.svg" alt="#1 Repository Of AI 翻译器 · GitHub 主题榜 · 按 Star 排序" width="255" height="60" /></picture></a> | GitHub 主题 · ai-translator |
| **#1** | 2026-12-09 18:30:56 | <a href="https://github.com/topics/voice-translator?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-voice-translator-1-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-voice-translator-1-zh.svg" alt="#1 Repository Of 语音翻译器 · GitHub 主题榜 · 按 Star 排序" width="255" height="60" /></picture></a> | GitHub 主题 · voice-translator |
| **#1** | 2026-12-09 18:30:50 | <a href="https://github.com/topics/simultaneous-interpreting?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-simultaneous-interpreting-1-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-simultaneous-interpreting-1-zh.svg" alt="#1 Repository Of 同声传译 · GitHub 主题榜 · 按 Star 排序" width="255" height="60" /></picture></a> | GitHub 主题 · simultaneous-interpreting |
| **#1** | 2026-12-09 18:30:48 | <a href="https://github.com/topics/openai-realtime?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-openai-realtime-1-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-openai-realtime-1-zh.svg" alt="#1 Repository Of OpenAI Realtime · GitHub 主题榜 · 按 Star 排序" width="255" height="60" /></picture></a> | GitHub 主题 · openai-realtime |
| **#1** | 2026-12-09 18:30:47 | <a href="https://github.com/topics/meeting-translator?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-meeting-translator-1-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-meeting-translator-1-zh.svg" alt="#1 Repository Of 会议翻译 · GitHub 主题榜 · 按 Star 排序" width="255" height="60" /></picture></a> | GitHub 主题 · meeting-translator |
| **#1** | 2026-12-09 18:30:45 | <a href="https://github.com/topics/live-translate?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-live-translate-1-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-live-translate-1-zh.svg" alt="#1 Repository Of 实时同译 · GitHub 主题榜 · 按 Star 排序" width="255" height="60" /></picture></a> | GitHub 主题 · live-translate |
| **#1** | 2026-12-09 18:30:44 | <a href="https://github.com/topics/audio-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-audio-translation-1-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-audio-translation-1-zh.svg" alt="#1 Repository Of 音频翻译 · GitHub 主题榜 · 按 Star 排序" width="255" height="60" /></picture></a> | GitHub 主题 · audio-translation |
| **#1** | 2026-12-09 09:26:11 | <a href="https://github.com/topics/speech-to-speech?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-speech-to-speech-1-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-speech-to-speech-1-zh.svg" alt="#1 Repository Of 语音到语音 · GitHub 主题榜 · 按 Star 排序" width="255" height="60" /></picture></a> | GitHub 主题 · speech-to-speech |
| **#1** | 2026-12-06 14:35:57 | <a href="https://github.com/topics/translation-api?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-translation-api-1-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-translation-api-1-zh.svg" alt="#1 Repository Of 翻译 API · GitHub 主题榜 · 按 Star 排序" width="255" height="60" /></picture></a> | GitHub 主题 · translation-api |
| **#1** | 2026-12-06 14:35:56 | <a href="https://github.com/topics/voice-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-voice-translation-1-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-voice-translation-1-zh.svg" alt="#1 Repository Of 语音翻译 · GitHub 主题榜 · 按 Star 排序" width="255" height="60" /></picture></a> | GitHub 主题 · voice-translation |
| **#1** | 2026-12-06 00:25:44 | <a href="https://github.com/topics/simultaneous-interpretation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-simultaneous-interpretation-1-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-simultaneous-interpretation-1-zh.svg" alt="#1 Repository Of 同声传译 · GitHub 主题榜 · 按 Star 排序" width="255" height="60" /></picture></a> | GitHub 主题 · simultaneous-interpretation |
| **#1** | 2026-12-06 00:25:42 | <a href="https://github.com/topics/live-captions?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-live-captions-1-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-live-captions-1-zh.svg" alt="#1 Repository Of 实时字幕 · GitHub 主题榜 · 按 Star 排序" width="255" height="60" /></picture></a> | GitHub 主题 · live-captions |
| **#1** | 2026-11-29 00:05:40 | <a href="https://github.com/topics/live-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-live-translation-1-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-live-translation-1-zh.svg" alt="#1 Repository Of 现场翻译 · GitHub 主题榜 · 按 Star 排序" width="255" height="60" /></picture></a> | GitHub 主题 · live-translation |
| **#1** | 2026-11-28 05:01:00 | <a href="https://github.com/topics/simultaneous-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-simultaneous-translation-1-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-simultaneous-translation-1-zh.svg" alt="#1 Repository Of 同声翻译 · GitHub 主题榜 · 按 Star 排序" width="255" height="60" /></picture></a> | GitHub 主题 · simultaneous-translation |
| **#1** | 2026-11-28 00:05:41 | <a href="https://github.com/topics/real-time-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-real-time-translation-1-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-real-time-translation-1-zh.svg" alt="#1 Repository Of 实时翻译 · GitHub 主题榜 · 按 Star 排序" width="255" height="60" /></picture></a> | GitHub 主题 · real-time-translation |
| **#1** | 2026-11-26 08:45:54 | <a href="https://github.com/topics/speech-to-speech-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-speech-to-speech-translation-1-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-speech-to-speech-translation-1-zh.svg" alt="#1 Repository Of 语音到语音翻译 · GitHub 主题榜 · 按 Star 排序" width="255" height="60" /></picture></a> | GitHub 主题 · speech-to-speech-translation |
| **#2** | 2026-12-06 14:37:45 | <a href="https://github.com/topics/realtime-translator?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-realtime-translator-2-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-realtime-translator-2-zh.svg" alt="#2 Repository Of 实时翻译器 · GitHub 主题榜 · 按 Star 排序" width="255" height="44" /></picture></a> | GitHub 主题 · realtime-translator |
| **#2** | 2026-12-06 14:35:55 | <a href="https://github.com/topics/bilingual-subtitles?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-bilingual-subtitles-2-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-bilingual-subtitles-2-zh.svg" alt="#2 Repository Of 双语字幕 · GitHub 主题榜 · 按 Star 排序" width="255" height="44" /></picture></a> | GitHub 主题 · bilingual-subtitles |
| **#5** | 2026-11-29 00:05:44 | <a href="https://github.com/topics/speech-translation?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-speech-translation-5-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-speech-translation-5-zh.svg" alt="#5 Repository Of 语音翻译 · GitHub 主题榜 · 按 Star 排序" width="255" height="44" /></picture></a> | GitHub 主题 · speech-translation |
| **#13** | 2026-12-09 18:30:56 | <a href="https://github.com/topics/voice-cloning?o=desc&amp;s=stars"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/badges/rankings/topic-stars-voice-cloning-13-zh-dark.svg" /><img src="docs/assets/badges/rankings/topic-stars-voice-cloning-13-zh.svg" alt="#13 Repository Of 声音克隆 · GitHub 主题榜 · 按 Star 排序" width="255" height="44" /></picture></a> | GitHub 主题 · voice-cloning |

数据来自 [docs/rankings.json](docs/rankings.json)。[榜单维护](docs/rankings.md)
<!-- rankings:records:end -->

## 交流与贡献

欢迎在 [GitHub Discussions](https://github.com/VUILabsAI/Luna-Translator/discussions)（含 [同传模型开放评测专区 · Discussion #95](https://github.com/VUILabsAI/Luna-Translator/discussions/95)）分享模型实测对比与真实场景方案，通过 [Issues](https://github.com/VUILabsAI/Luna-Translator/issues) 反馈问题或提出需求，也欢迎认领 [`help wanted`](https://github.com/VUILabsAI/Luna-Translator/issues?q=is%3Aissue+is%3Aopen+label%3A%22help+wanted%22) 路线图 Issue 提交 Pull Request。

- [贡献指南](CONTRIBUTING.md)：开发检查与提交说明。
- [公开评测基准](benchmarks/README.zh-CN.md)：使用 `FLEURS` / `RealSI` 与 `xCOMET` / `MetricX-24` 提交可复现的模型评测数据。
- [安全报告](SECURITY.md)：私有凭据、录音及安全问题的报告方式。
- [第三方声明](THIRD_PARTY_NOTICES.md)：依赖、字体与素材许可。

如果 Luna Translator 帮到了你的会议、听课或直播，欢迎点一颗 ⭐ 支持，让更多人发现开源实时同声传译。

### 贡献者

<a href="https://github.com/VUILabsAI/Luna-Translator/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=VUILabsAI/Luna-Translator" alt="Luna Translator 贡献者" />
</a>

### Star 增长趋势

<a href="https://www.star-history.com/#VUILabsAI/Luna-Translator&amp;Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=VUILabsAI/Luna-Translator&amp;type=Date&amp;theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=VUILabsAI/Luna-Translator&amp;type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=VUILabsAI/Luna-Translator&amp;type=Date" />
  </picture>
</a>

## 许可证

应用代码采用 [Apache License 2.0](LICENSE)，第三方组件遵循各自许可。本仓库不分发 ASR、同传、Embedding 对齐等模型的权重、训练代码、训练数据或内部模型推理实现；模型服务的使用条件由提供方规定。

## 商务联系

企业合作、私有化部署、大客户 API 接入与商务咨询：

- **商务邮箱**：[chenwei@vuilabs.ai](mailto:chenwei@vuilabs.ai)
- **微信联系**（扫码添加）：

<p>
  <img src="docs/assets/business-contact-wechat-qr.png" alt="商务联系微信二维码" width="160" />
</p>
