# Luna Translator Android 社区版

[English](README.en.md) · [仓库首页](../README.zh-CN.md)

> [!IMPORTANT]
> **只想在 Android 手机上直接开箱用同声传译（免自建后端、免配 API Key）？**  
> 请直接获取**官方正式版 Android 客户端**：[**Google Play**](https://play.google.com/store/apps/details?id=ai.vuilabs.simultrans) · **官方签名 APK**（[**中国大陆版**](https://simultrans.lunalabs.cn/api/downloads/android/latest) · [**海外国际版（Android 7.0+）**](https://simultrans.vuilabs.ai/api/downloads/android/intl/latest) · [查看官方签名证书 SHA-256 指纹](../README.zh-CN.md#官方-android-apk-签名校验)），或直接打开官方网页版。  
> 官方客户端连接 VUI Labs 托管服务并包含闭源商业组件，并非从本开源仓库构建。

基于 Kotlin 2.2、Jetpack Compose (Material 3) 与原生 `AudioRecord` / `AudioTrack` 构建的 Android（8.0+ / API 26+）自托管同传客户端。复用产品 Android 端核心纯 Kotlin 音频引擎（`Pcm16`、`FrameAssembler`、`LinearResampler`、`BoundedChunkQueue`、`RecoveringPcmWriter`、`AudioFocusPolicy`、`AudioStateMachine`、`PlaybackClock`、`PlaybackRate`、`MicrophoneServiceLifecycle`），移除全部商业账号、RTC 与自动更新依赖。

## 支持能力

- **自托管工作区连接**：直连社区 Go 后端（`/api/config`、`/api/community/login`、`/api/consumer/ws/session`、`/ws/translate`）。Android 模拟器默认使用 `http://10.0.2.2:8088` 指向宿主机 `./start.sh`；真机与远程工作区强制 `https://`（由 `network_security_config.xml` 与 `CommunityEndpointValidator` 双重约束）。
- **多提供方支持**：支持 `Simulation`（模拟体验，免麦克风权限与模型 Key）、**OpenAI Realtime (BYOK)**、**Luna** 与 **Qwen LiveTranslate**。
- **原生低延迟音频管线**：`AudioRecord` 优先原生 16 kHz 采集，设备不支持时自动通过有状态 `LinearResampler` 从 48/44.1 kHz 连续重采样至 16 kHz PCM16LE，麦克风中断（例如耳机断开）时由 `RecoveringPcmReader` 重新打开；`AudioTrack` 搭配有界队列 `BoundedChunkQueue` 与断流恢复 `RecoveringPcmWriter` 播放译音，耳机断开时暂停译音，重新连接耳机或点按 **Use Speaker** 后继续，并配备 Android 14+ 合规的 `FOREGROUND_SERVICE_MICROPHONE` 前台服务。

## 开发者 Debug APK（仅限自托管联调）

为避免普通用户误下需要自建后端和自备 API Key 的社区调试包，公开的 GitHub Releases **不再附带预编译 `debug.apk`**。

需要测试自托管 Android 社区版的开发者可以通过以下两种方式获取：
1. 本地通过 Gradle 从源码构建（`./gradlew assembleDebug`，见下方命令）；或
2. 登录 GitHub 后，从 [`Client release builds`](https://github.com/VUILabsAI/Luna-Translator/actions/workflows/client-builds.yml) 工作流运行记录中下载 `android-apk` 构件（保留 30 天自动过期）。

CI 构建的社区 APK 仅使用运行器临时生成的 **Debug 密钥签名**，不同构建之间无法互相覆盖升级；安装新构建前请先卸载旧版本。

## 构建与运行（Android Studio / 命令行）

环境要求：JDK 17+（推荐 JDK 21）与 Android SDK（`compileSdk = 36`）。

```sh
# 1. 在仓库根目录启动社区 Go 后端
./start.sh

# 2. 运行全部 JVM 单元测试（核心音频引擎 + 社区协议）
cd android
./gradlew testDebugUnitTest

# 3. 构建可安装的 Debug APK
./gradlew assembleDebug
# 输出位于 android/app/build/outputs/apk/debug/app-debug.apk
```

在 Android Studio 中直接打开 `android/` 目录并选择模拟器或真机点击 **Run** 即可：
- **模拟器联调**：工作区地址保持 `http://10.0.2.2:8088`，输入 `./start.sh` 显示的密码，提供方选 `Simulation`，点击 **Run Simulation Sample** 即可免权限验证字幕与译音播放链路。
- **真机使用**：填写自托管工作区的 `https://` 地址，点击 **Start Microphone** 并授予录音权限即可实时同传。

> 本目录不包含商业正式签名 keystore、第三方商业登录、自动更新分发与专有 RTC SDK；真机发布请使用开发者自己的签名配置。
