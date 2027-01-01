# 全场景同声传译开源路线图（Roadmap）

[English](roadmap.md) · 简体中文

**Luna Translator（Luna 同传）** 正在围绕**同传模型与实时语音流引擎**演进为**全场景开源同声传译平台**：以一套模型无关的 Go 流式转发内核（`/ws/translate`）和统一协议为底座，向上覆盖 **跨国会议与双向通话、OBS 多语直播、1 对 N 听课与峰会、面对面对话、会中纠错与会后知识沉淀**，以及全平台桌面/移动端客户端。

> **优先级说明**
> - **`P0`（近期核心）**：直接决定日常同传可靠性、模型自由度与跨平台触达的核心能力。
> - **`P1`（中期全场景扩展）**：补齐多人会议、直播多音轨、扫码广播、移动端双人对谈与会后纪要闭环。
> - **`P2`（远期生态探索）**：面向游戏、影音本地化与会议实时辅助的垂直扩展场景。
> - 欢迎社区开发者认领任意 `help wanted` Issue 并提交 PR。

---

## 已交付底座（`v0.3.0–v0.4.0`）

| 模块 | 已开源能力 |
| --- | --- |
| **流式同传内核、公开评测与自托管部署** | Go WebSocket 中继（`/ws/translate`），支持 **OpenAI Realtime API（BYOK）**、**Google Gemini Live API（BYOK）**（[#64](https://github.com/VUILabsAI/Luna-Translator/pull/64)）、Luna 公共 API 与阿里云百炼；字幕防闪烁稳定器与会话级延迟埋点（[#180](https://github.com/VUILabsAI/Luna-Translator/pull/180)）、严格纯翻译护栏（[#211](https://github.com/VUILabsAI/Luna-Translator/pull/211)）、离线 CPU/NVIDIA Compose 参考方案（[#237](https://github.com/VUILabsAI/Luna-Translator/pull/237)、[#246](https://github.com/VUILabsAI/Luna-Translator/pull/246)）；进程外 **OBS `/overlay` 透明字幕源**（[#75](https://github.com/VUILabsAI/Luna-Translator/pull/75)、[#105](https://github.com/VUILabsAI/Luna-Translator/pull/105)、[#167](https://github.com/VUILabsAI/Luna-Translator/pull/167)、[#173](https://github.com/VUILabsAI/Luna-Translator/pull/173)、[#214](https://github.com/VUILabsAI/Luna-Translator/pull/214)）、鉴权前槽位安全加固（[#81](https://github.com/VUILabsAI/Luna-Translator/pull/81)）、**`FLEURS` / `RealSI`（`xCOMET` · `MetricX-24`）公开评测框架与 Track 4 噪声/热词实测**（[#93](https://github.com/VUILabsAI/Luna-Translator/pull/93)、[#94](https://github.com/VUILabsAI/Luna-Translator/pull/94)、[#97](https://github.com/VUILabsAI/Luna-Translator/pull/97)、[#212](https://github.com/VUILabsAI/Luna-Translator/pull/212)）；60 秒 Docker Compose 启动（`./start.sh`）、公开多架构 GHCR 容器镜像（`compose.images.yaml`，[#78](https://github.com/VUILabsAI/Luna-Translator/pull/78)）以及 **macOS / Linux / Windows GitHub Release 预编译归档包**（附 `CLIENT-SHA256SUMS.txt`，[#76](https://github.com/VUILabsAI/Luna-Translator/pull/76)、[#261](https://github.com/VUILabsAI/Luna-Translator/pull/261)、[#264](https://github.com/VUILabsAI/Luna-Translator/pull/264)）。 |
| **六端开源社区客户端与官方上架应用** | **Web**（单人同传、**中英自由对话**〈Luna 公共中英互译 API / 模拟模式自动识别说话语言 + 手动锁定与轮流模式〉、5 种界面语言 `zh-CN`/`en`/`de`/`id`/`tr`、阿语/乌尔都语 RTL 字幕、快捷键、实时译音倍速 `0.75x–1.5x`、草稿/定稿区分与 `Jump to live` [#166](https://github.com/VUILabsAI/Luna-Translator/pull/166)、历史关键词搜索与 `input.wav` 时间戳跳播、**双轨 SRT / WebVTT 导出** [#92](https://github.com/VUILabsAI/Luna-Translator/pull/92)、切后台自动暂停、开麦 5 秒静音提示、尾部补零防尾句截断、回放与可撤销分享 [#156](https://github.com/VUILabsAI/Luna-Translator/pull/156)）、**iOS**（SwiftUI）、**macOS**（`LunaCommunityMac` + ScreenCaptureKit 系统音直采 + 悬浮双语字幕）、**Linux**（`linux/`：零图形依赖 `luna-community-daemon`/CLI、`PipeWire`/`PulseAudio`/`WSLg` 隔离捕获 + GTK4 悬浮双语字幕，[#261](https://github.com/VUILabsAI/Luna-Translator/pull/261)）、**Windows**（`windows/`：零图形依赖 `luna-community-daemon.exe`/CLI、`WASAPI Process Loopback` + Win32/Direct2D 可穿透悬浮双语字幕，[#264](https://github.com/VUILabsAI/Luna-Translator/pull/264)）、**Android**（Kotlin + Jetpack Compose + 前台服务 + 耳机断开自动暂停 [#239](https://github.com/VUILabsAI/Luna-Translator/pull/239)）。官方商店与直装包已上架 **iOS App Store**（大陆/香港/美区，[#248](https://github.com/VUILabsAI/Luna-Translator/pull/248)）、**Google Play**（[#259](https://github.com/VUILabsAI/Luna-Translator/pull/259)）、**macOS DMG** 与签名 **Android 大陆/国际 APK**。 |

---

## 1. 同传模型与流式引擎底座（Model & Streaming Core）

| 优先级 | 场景 / 模块 | 核心能力与开源交付物 | 需求来源 | 关联 Issue | 当前状态 |
| --- | --- | --- | --- | --- | --- |
| **P0** | **多模型 BYOK 适配器** | ☑️ 已合入 **Google Gemini Live API** 实时同传适配器（`backend/providers/gemini/`，[#64](https://github.com/VUILabsAI/Luna-Translator/pull/64)）；持续完善统一 `ModelProvider` 接口与自定义 API Base 配置。 | 社区 BYOK 呼声及开发者对“不锁定单一厂商、支持自定义实时网关”的高频诉求。 | [#41](https://github.com/VUILabsAI/Luna-Translator/issues/41) | ☑️ **已交付**（[#64](https://github.com/VUILabsAI/Luna-Translator/pull/64)） |
| **P0** | **全本地开源同传管线** | ☑️ 独立 **Docker Compose CPU/NVIDIA 参考方案与 Track A 四模型稳定性评测**（`solutions/local/`、`docs/local-offline-stacks.md`，[#237](https://github.com/VUILabsAI/Luna-Translator/pull/237)、[#246](https://github.com/VUILabsAI/Luna-Translator/pull/246)），以及 ☑️ **原生 Go 本地语音同传适配器**（`backend/providers/local/`，对接 OpenAI 兼容 ASR/LLM 与可选 TTS，[#273](https://github.com/VUILabsAI/Luna-Translator/pull/273)）。规划中：一键本地模型预设与硬件加速调优。 | 开源同传与实时字幕社区最高频诉求之一（零 API 费用与内网离线部署）。 | [#46](https://github.com/VUILabsAI/Luna-Translator/issues/46), [#144](https://github.com/VUILabsAI/Luna-Translator/issues/144), [#145](https://github.com/VUILabsAI/Luna-Translator/issues/145) | ☑️ **已交付**（[#237](https://github.com/VUILabsAI/Luna-Translator/pull/237)、[#273](https://github.com/VUILabsAI/Luna-Translator/pull/273)） |
| **P0** | **流式同传稳定性、VAD 与延迟观测** | ☑️ **字幕防闪烁稳定器与会话级延迟埋点**（[#180](https://github.com/VUILabsAI/Luna-Translator/pull/180)）、☑️ **可选严格纯翻译护栏**（[#211](https://github.com/VUILabsAI/Luna-Translator/pull/211)）与 ☑️ **草稿/定稿字幕区分及 `Jump to live` 暂停跟随**（[#166](https://github.com/VUILabsAI/Luna-Translator/pull/166)、[#218](https://github.com/VUILabsAI/Luna-Translator/pull/218)、[#233](https://github.com/VUILabsAI/Luna-Translator/pull/233)–[#236](https://github.com/VUILabsAI/Luna-Translator/pull/236)）。规划中：可插拔 **TEN VAD / Silero VAD** 与 OpenTelemetry 导出。 | 实时同传高频工程痛点：短句截断、字幕频繁跳动/重复、LLM 偏航回复与链路排障。 | [#55](https://github.com/VUILabsAI/Luna-Translator/issues/55) | 推进中（核心护栏 ☑️） |
| **P1** | **语种扩展与自动语种检测（Auto-LID）** | 扩展粤语、东南亚语种与更多欧洲语种支持；双语场景支持免手动切换的自动语种识别。 | 社区语种需求（`#3`、`#25`）及双向会议交互易用性反馈。 | [#3](https://github.com/VUILabsAI/Luna-Translator/issues/3), [#25](https://github.com/VUILabsAI/Luna-Translator/issues/25), [#58](https://github.com/VUILabsAI/Luna-Translator/issues/58) | 规划中 |
| **P1** | **原声保留与零样本声音克隆适配** | 对接支持音色保留的云端 API（含 Luna API），并定义可插拔流式 TTS 接口以接入开源声音克隆运行时（CosyVoice / F5-TTS / Chatterbox）。 | 语音同传用户对“用自己的声音说外语（One voice, every language）”的核心体验诉求。 | [#60](https://github.com/VUILabsAI/Luna-Translator/issues/60) | 规划中（开放 PR） |

---

## 2. 跨国会议与双向通话同传（Meetings, Hybrid Rooms & Call Interpreting）

| 优先级 | 场景 / 模块 | 核心能力与开源交付物 | 需求来源 | 关联 Issue | 当前状态 |
| --- | --- | --- | --- | --- | --- |
| **P0** | **虚拟麦克风与双向通话同传** | ☑️ **免外置虚拟声卡桌面系统音隔离直采与 CLI 音频诊断（`list-devices` / `selftest-echo`）**：macOS（`ScreenCaptureKit`）、Linux（`PipeWire/PulseAudio/WSLg`，[#261](https://github.com/VUILabsAI/Luna-Translator/pull/261)）、Windows（`WASAPI Process Loopback`，[#264](https://github.com/VUILabsAI/Luna-Translator/pull/264)）。规划中：通过 **BlackHole（macOS）/ VB-CABLE（Windows）/ PipeWire（Linux）** 将译音反向注入 **Zoom、Microsoft Teams、Google Meet、腾讯会议、飞书**。 | 远程跨国通话刚需，以及桌面端工具在 Teams 等会议软件中常见的无声/路由排障痛点。 | [#49](https://github.com/VUILabsAI/Luna-Translator/issues/49) | 推进中（入向直采 ☑️） |
| **P1** | **实时说话人分离（Speaker Diarization）** | 在流式字幕与归档记录中标注不同发言人角色，支持按发言人着色区分，提升多人会议可读性。 | 多人线上/圆桌会议实测反馈与会后待办归属需求。 | [#59](https://github.com/VUILabsAI/Luna-Translator/issues/59) | 规划中（开放 PR） |
| **P1** | **混合会议回声与跨源去重** | 针对“线上会议系统音频 + 会议室本地麦克风”同时拾音的场景，做跨源语义去重，避免同一句话重复翻译两遍。 | 线上线下混合会议室高频真实场景痛点。 | [#51](https://github.com/VUILabsAI/Luna-Translator/issues/51) | 规划中（开放 PR） |
| **P2** | **会议实时回复提词器（Reply Teleprompter）** | 基于会议双语上下文实时生成简短外语表达建议，帮助非母语者在跨国会议中快速开口回应。 | 开源会议字幕生态中的新兴实时辅助工作流。 | [Issues](https://github.com/VUILabsAI/Luna-Translator/issues) | 远期探索 |

---

## 3. 多语直播、推流与影音/游戏同传（OBS Livestreaming & Media）

| 优先级 | 场景 / 模块 | 核心能力与开源交付物 | 需求来源 | 关联 Issue | 当前状态 |
| --- | --- | --- | --- | --- | --- |
| **P0** | **进程外 OBS 透明字幕源（Browser Source）** | ☑️ 已提供开箱即用的 `/overlay` 透明背景双语字幕页与只读 `/ws/overlay` 广播通道（支持字号/行数/背景样式/单语过滤/会话隔离/纠错原地替换/`?demo=1` 预览与令牌轮换吊销），通过 Go Relay **进程外运行，彻底规避原生 C++ 插件导致 OBS 崩溃的问题**（[#75](https://github.com/VUILabsAI/Luna-Translator/pull/75)、[#105](https://github.com/VUILabsAI/Luna-Translator/pull/105)、[#167](https://github.com/VUILabsAI/Luna-Translator/pull/167)、[#173](https://github.com/VUILabsAI/Luna-Translator/pull/173)、[#214](https://github.com/VUILabsAI/Luna-Translator/pull/214)）。 | 跨语种直播字幕需求，以及开源 C++ OBS 插件频繁崩溃的行业痛点。 | [#45](https://github.com/VUILabsAI/Luna-Translator/issues/45) | ☑️ **已交付**（[接入指南](../solutions/livestream/README.md)） |
| **P1** | **OBS 独立翻译音轨与多语推流** | 通过进程外虚拟音频桥接将译音送入独立音轨，支持 Twitch / YouTube Live / B 站同步输出“原声轨 + 多语同传轨”。 | 多语主播、跨境直播与国际赛事/发布会转播场景。 | [#61](https://github.com/VUILabsAI/Luna-Translator/issues/61) | 规划中（开放 PR） |
| **P2** | **游戏语音悬浮字幕与本地音视频导入转译** | 低占用全屏无边框游戏双语字幕条，以及导入本地音视频文件批量生成双语字幕与配音轨。 | 跨服联机玩家、播客/视频创作者与后期本地化用户。 | [#51](https://github.com/VUILabsAI/Luna-Translator/issues/51) | 规划中（开放 PR） |

---

## 4. 听课、讲座、峰会与面对面同传（Lectures, 1-to-N Conferences & Face-to-Face）

| 优先级 | 场景 / 模块 | 核心能力与开源交付物 | 需求来源 | 关联 Issue | 当前状态 |
| --- | --- | --- | --- | --- | --- |
| **P1** | **1 对 N 多语房间广播（扫码旁听）** | ☑️ 已交付可撤销实时/历史会话链接分享（[#156](https://github.com/VUILabsAI/Luna-Translator/pull/156)）。规划中：主讲端一键开启房间并生成二维码/口令，观众用手机或电脑浏览器**免安装扫码加入**，各自选择目标语种看字幕或听译音。 | 留学听课、国际学术讲座、全员大会与线下峰会高价值场景（`solutions/classroom/`）。 | [#57](https://github.com/VUILabsAI/Luna-Translator/issues/57) | 规划中（分享 ☑️） |
| **P1** | **面对面双人分屏自由对话同传** | ☑️ Web 端中英自由对话与轮流同传（Luna 公共中英互译 API + 模拟模式，支持手动锁定/恢复自动与播报打断）。规划中：iOS / Android 上下翻转双屏对谈视图、更多语种自动语种检测（Auto-LID）与可选蓝牙 TWS 双耳分声道播报。 | 移动端开源同传最高频刚需场景（出境旅行、商务接待、医疗与政务窗口）。 | [#58](https://github.com/VUILabsAI/Luna-Translator/issues/58) | 推进中（Web 中英 ☑️） |

---

## 5. 会中纠错与会后知识沉淀（In-Session Refinement, Notes & Export）

| 优先级 | 场景 / 模块 | 核心能力与开源交付物 | 需求来源 | 关联 Issue | 当前状态 |
| --- | --- | --- | --- | --- | --- |
| **P0** | **标准双语字幕导出（`.srt` / `.vtt` / `.md`）** | ☑️ 会话结束一键导出带精确时间轴的双轨/单语 SRT 与 WebVTT 文件，直接对接剪辑软件与笔记工具（[#92](https://github.com/VUILabsAI/Luna-Translator/pull/92)、[#108](https://github.com/VUILabsAI/Luna-Translator/pull/108)，关闭 [#42](https://github.com/VUILabsAI/Luna-Translator/issues/42)）。 | 社区导出需求（`#2`、`#42`）及内容创作者工作流。 | [#42](https://github.com/VUILabsAI/Luna-Translator/issues/42) | ☑️ **已交付**（[#92](https://github.com/VUILabsAI/Luna-Translator/pull/92)） |
| **P0** | **会中术语表与热词即时纠错** | ☑️ 托管云端热词能力与 Track 4 噪声/热词消融评测（[#212](https://github.com/VUILabsAI/Luna-Translator/pull/212)）。规划中：自托管行业词典/人名热词表加载，会中一键修正误识别术语并自动回溯更新前文双语字幕。 | 技术评审、医疗与金融会议中的专有名词准确率痛点。 | [#51](https://github.com/VUILabsAI/Luna-Translator/issues/51) | 规划中（开放 PR） |
| **P1** | **AI 会议纪要、双语原话定位与二阶段字幕校准** | ☑️ 会话音频归档、历史关键词搜索与 `input.wav` 时间戳跳播（[#89](https://github.com/VUILabsAI/Luna-Translator/pull/89)、[#107](https://github.com/VUILabsAI/Luna-Translator/pull/107)、[#151](https://github.com/VUILabsAI/Luna-Translator/pull/151)）。规划中：生成结构化纪要/待办并支持**点击要点直达双语原话与逐句录音回放**，会后后台进行二阶段高精度字幕重校准。 | 形成“会中听得懂、会后可复盘可溯源”的完整同传闭环。 | [#50](https://github.com/VUILabsAI/Luna-Translator/issues/50), [#51](https://github.com/VUILabsAI/Luna-Translator/issues/51) | 推进中（搜索/跳播 ☑️） |

---

## 6. 全端客户端覆盖、弱网离线与开放分发（Clients & Distribution）

| 优先级 | 场景 / 模块 | 核心能力与开源交付物 | 需求来源 | 关联 Issue | 当前状态 |
| --- | --- | --- | --- | --- | --- |
| **P0** | **Chrome 浏览器插件端（`chrome.tabCapture`）** | 基于 Manifest V3 的 Chrome/Edge/Brave 扩展，通过 `chrome.tabCapture` + Offscreen `AudioWorklet` 免虚拟声卡直采网页标签页音频，在 YouTube、Google Meet、Zoom 网页版、网课与直播页叠加可拖拽 Shadow DOM 双语字幕，并支持译音播放与原声压低。 | 跨 Windows / macOS / Linux / ChromeOS 免安装桌面客户端、直接同传网页会议/视频/直播的高频诉求。 | [#77](https://github.com/VUILabsAI/Luna-Translator/issues/77) | 规划中（开放 PR） |
| **P0** | **Windows 与 Linux 桌面客户端** | ☑️ 基于 **WASAPI Process Loopback（Windows，`windows/`，[#264](https://github.com/VUILabsAI/Luna-Translator/pull/264)）** 与 **PipeWire / PulseAudio / WSLg（Linux，`linux/`，[#261](https://github.com/VUILabsAI/Luna-Translator/pull/261)）** 的无头守护端/CLI、自身译音隔离系统声音直采、音频源诊断与置顶双语透明浮窗（Linux GTK4 / Windows Win32+Direct2D 可穿透）。**后续演进**：会中动态切换目标语言与多屏悬浮字幕固定（[#74](https://github.com/VUILabsAI/Luna-Translator/issues/74)）、原生 Linux PipeWire / `xdg-desktop-portal` 捕获与 Linux/Windows `aarch64`（ARM64）构建。 | 对齐 `macos/` 体验，覆盖 Windows/Linux 桌面端会议、网课与直播用户。 | [#56](https://github.com/VUILabsAI/Luna-Translator/issues/56), [#74](https://github.com/VUILabsAI/Luna-Translator/issues/74) | ☑️ **已交付**（`linux/` + `windows/`） |
| **P1** | **弱网端侧字幕回退** | 云端断连或弱网波动时自动降级为端侧离线识别（如 macOS Apple Speech / MLX、Android 端侧模型），保证原文字幕不断流。 | 展会 Wi-Fi、移动场景与跨区网络波动下的可用性保障。 | [#51](https://github.com/VUILabsAI/Luna-Translator/issues/51) | 规划中（开放 PR） |
| **P1** | **开放包分发与官方商店上架** | ☑️ **官方商店与直装包**：iOS App Store（大陆/香港/美区，[#248](https://github.com/VUILabsAI/Luna-Translator/pull/248)）、**Google Play**（[#259](https://github.com/VUILabsAI/Luna-Translator/pull/259)）、macOS DMG 与签名 Android APK。☑️ **多架构 GHCR Docker 镜像**（[#78](https://github.com/VUILabsAI/Luna-Translator/pull/78)）与 **GitHub Release 预编译归档包**（附 `CLIENT-SHA256SUMS.txt`：`macOS` Universal `.tar.gz`、`Linux x86_64` `.tar.gz` + `.deb` 构建、`Windows x86_64` `.zip`，[#76](https://github.com/VUILabsAI/Luna-Translator/pull/76)、[#261](https://github.com/VUILabsAI/Luna-Translator/pull/261)、[#264](https://github.com/VUILabsAI/Luna-Translator/pull/264)）。**规划中**：**Homebrew Cask**、**WinGet / Scoop**、**Flatpak / AppImage** 与 **F-Droid 兼容**构建清单。 | 降低无 Xcode / Rust / Android Studio 环境用户的使用门槛，响应开源包管理器分发诉求。 | [#62](https://github.com/VUILabsAI/Luna-Translator/issues/62) | 推进中（商店与 Release 归档 ☑️） |

---

## 7. 开发者 SDK、无头自动化与 AI Agent 生态（SDKs, Automation & Agents）

| 优先级 | 场景 / 模块 | 核心能力与开源交付物 | 需求来源 | 关联 Issue | 当前状态 |
| --- | --- | --- | --- | --- | --- |
| **P1** | **多语言流式 SDK 与 WebRTC / SIP 网关连接器** | ☑️ 已提供可运行 **Go v3 快速开始示例**（`examples/quickstart/`）与**零依赖 Node 22+ 评测 CLI**（[#97](https://github.com/VUILabsAI/Luna-Translator/pull/97)）。规划中：官方 **Python / TypeScript 流式 SDK** 与 **WebRTC / LiveKit / SIP** 媒体网关参考连接器。 | B 端集成商、语音 Agent 开发者与多模型评测贡献者需求。 | [#90](https://github.com/VUILabsAI/Luna-Translator/issues/90), [Discussions #95](https://github.com/VUILabsAI/Luna-Translator/discussions/95) | 推进中（Go 与 CLI ☑️） |
| **P1** | **无头守护端自动化与 MCP Agent 桥接** | ☑️ 已交付**零图形依赖 Linux（`systemd --user` + Unix socket）与 Windows（Named Pipe DACL）无头守护端及 JSON-RPC CLI**（[#261](https://github.com/VUILabsAI/Luna-Translator/pull/261)、[#264](https://github.com/VUILabsAI/Luna-Translator/pull/264)）。规划中：**MCP（Model Context Protocol）** 桥接服务，使 AI 会议 Agent 与自动化管线可编程订阅双语字幕流并控制会话。 | 无头服务器/WSL2 运行、CI 自动化与新兴 AI 会议 Agent 生态。 | [Issues](https://github.com/VUILabsAI/Luna-Translator/issues) | 推进中（守护端 ☑️） |

---

## 参与共建

1. 直接浏览 [`help wanted`](https://github.com/VUILabsAI/Luna-Translator/issues?q=is%3Aissue+is%3Aopen+label%3A%22help+wanted%22) Issue 并在评论区认领或讨论方案。
2. 提交 PR 前可先阅读 [贡献指南](../CONTRIBUTING.md)、[架构说明](architecture.md)、[模型配置与协议](providers.md) 与 [流式架构与延迟指南](engineering-streaming.md)。
3. 如果你有新的同声传译场景需求，欢迎[新建 Issue](https://github.com/VUILabsAI/Luna-Translator/issues/new) 说明音频拓扑、目标平台与延迟预期。
