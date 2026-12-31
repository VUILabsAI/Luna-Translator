# Luna Translator Android Community Edition

[简体中文](README.md) · [Repository Home](../README.md)

> [!IMPORTANT]
> **Just want to use Luna on Android without running a backend or configuring API keys?**  
> Download the **official signed Luna Android app** instead: [**Google Play**](https://play.google.com/store/apps/details?id=ai.vuilabs.simultrans) · [**Global APK (Android 7.0+)**](https://simultrans.vuilabs.ai/api/downloads/android/intl/latest) ([Mainland China APK](https://simultrans.lunalabs.cn/api/downloads/android/latest) · [Verify Signing Certificate SHA-256](../README.md#official-android-apk-verification)), or start immediately in your browser at [**vuilabs.ai**](https://simultrans.vuilabs.ai/welcome/en/?utm_source=github).  
> The official apps connect to VUI Labs' hosted service and include proprietary components; they are not built from this open-source repository.

Native Android (8.0+ / API 26+) self-hosted simultaneous interpreting client built with Kotlin 2.2, Jetpack Compose (Material 3), and native `AudioRecord` / `AudioTrack`. Reuses Luna's tested pure-Kotlin audio core (`Pcm16`, `FrameAssembler`, `LinearResampler`, `BoundedChunkQueue`, `RecoveringPcmWriter`, `AudioFocusPolicy`, `AudioStateMachine`, `PlaybackClock`, `PlaybackRate`, `MicrophoneServiceLifecycle`) with zero proprietary RTC, commercial login, or auto-updater dependencies.

## Features

- **Self-Hosted Workspace Protocol**: Connects directly to the community Go backend (`/api/config`, `/api/community/login`, `/api/consumer/ws/session`, `/ws/translate`). Defaults to `http://10.0.2.2:8088` for Android Emulator host loopback; remote workspaces require `https://` (enforced by both `network_security_config.xml` and `CommunityEndpointValidator`).
- **Multi-Provider Support**: Works with `Simulation` (zero permissions / zero API keys), **OpenAI Realtime (BYOK)**, **Luna**, and **Qwen LiveTranslate**.
- **Native Low-Latency Audio Bridge**: `AudioRecord` captures 16 kHz mono PCM16LE natively with stateful `LinearResampler` fallback from 48/44.1 kHz, and `RecoveringPcmReader` opens the microphone again when it is lost, for example with a headset; `AudioTrack` streams translated speech via `BoundedChunkQueue` + `RecoveringPcmWriter` and pauses when the headphones are disconnected, until headphones are connected again or **Use Speaker** is tapped, backed by an Android 14+ `FOREGROUND_SERVICE_MICROPHONE` foreground service.

## Developer Debug APK (Self-Hosted Only)

To prevent end users from accidentally installing a self-hosted debug build that requires a custom backend and API key, prebuilt `debug.apk` files are **not attached to public GitHub Releases**.

Developers testing the self-hosted Android client can either:
1. Build locally from source with Gradle (`./gradlew assembleDebug`, see below), or
2. Download the `android-apk` workflow artifact from a [`Client release builds`](https://github.com/VUILabsAI/Luna-Translator/actions/workflows/client-builds.yml) GitHub Actions run (requires GitHub sign-in; artifacts expire automatically after 30 days).

CI debug APKs are **debug-signed** with a throwaway runner key and are not update-compatible across builds: uninstall any previous community debug build first.

## Build & Run

Requirements: JDK 17+ (JDK 21 recommended) and Android SDK (`compileSdk = 36`).

```sh
# 1. Start the self-hosted Go backend from the repository root
./start.sh

# 2. Run JVM unit tests (audio core + community protocol)
cd android
./gradlew testDebugUnitTest

# 3. Build an installable Debug APK
./gradlew assembleDebug
# Output: android/app/build/outputs/apk/debug/app-debug.apk
```

Or open the `android/` directory directly in Android Studio and press **Run**:
- **Android Emulator**: Keep `http://10.0.2.2:8088`, enter your workspace password, select `Simulation`, and tap **Run Simulation Sample** to verify captions and playback without microphone permissions.
- **Physical Device**: Enter your self-hosted `https://` workspace URL, tap **Start Microphone**, and grant audio permission for live interpreting.

> Commercial release signing keystores, third-party sign-in SDKs, auto-updater feeds, and proprietary RTC modules are intentionally excluded.
