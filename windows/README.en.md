# Luna Translator Windows Community Edition (Rust + WASAPI + Win32 / Direct2D)

This directory contains the open-source **Windows Community Edition** of Luna Translator, aligned with [macos/PROTOCOL.md](../macos/PROTOCOL.md) and the self-hosted Go workspace API. Headless audio/daemon services and the desktop GUI are strictly decoupled:

| Crate | Binary | Role |
| --- | --- | --- |
| `crates/luna-win-core` | library | Platform-free IPC framing (`0x01`/`0x02`/`0x03`), 16 kHz PCM uplink chunking, multi-chunk WAV parsing, streaming resampler, Goertzel tone ratio, strict Windows Named Pipe validation, control protocol parser, and hardened workspace HTTP/WS client (`rustls` + `Zeroizing` credentials). |
| `crates/luna-audio-helper` | `luna-audio-helper.exe` | Zero-GUI WASAPI / MMDevice audio engine using **`ActivateAudioInterfaceAsync(VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK)`** with **`PROCESS_LOOPBACK_MODE_EXCLUDE_TARGET_PROCESS_TREE`** for self-excluded system-audio capture — no virtual audio cable required and never alters the user's default playback device. |
| `crates/luna-community-daemon` | `luna-community-daemon.exe` | Zero-GUI Named Pipe daemon & CLI (`--smoke`, `serve`, `status`, `connect --password-stdin`, `disconnect`, `configure`, `start`, `stop`, `cancel`, `mute`, `watch --until-finished`) with protected owner/SYSTEM/Administrators DACL, `first_pipe_instance` hijack prevention, and `KILL_ON_JOB_CLOSE` Job Object lifecycle binding. |
| `crates/luna-community-win` | `luna-community-windows.exe` | Lightweight native Win32 + Direct2D + DirectWrite desktop client and always-on-top translucent bilingual floating subtitle bar (zero WebView2 / .NET dependency), with system tray menu, drag positioning, font scaling, and click-through lock (`WS_EX_TRANSPARENT`). |

## Requirements

- **Headless (Daemon + Audio Helper)**: Windows 10 Build 20348+ or Windows 11 (64-bit, `x86_64`).
- **Desktop GUI**: Windows 10 / 11 (64-bit). Uses built-in Direct2D / DirectWrite / `UpdateLayeredWindow`; no WebView2 runtime required.
- **Building from source**: Rust stable (MSVC toolchain), Visual Studio Build Tools (C++ / MSVC), and Windows 10/11 SDK.

## Build & Run

```powershell
# 1. Run core & workspace unit tests (includes macos/Tests/LunaAudioCoreTests/Fixtures)
cargo test --manifest-path windows/Cargo.toml --workspace

# 2. Build headless binaries only (default-members)
cargo build --manifest-path windows/Cargo.toml --release

# 3. Build all binaries (including Win32 + Direct2D desktop UI)
cargo build --manifest-path windows/Cargo.toml --release --workspace
```

### Audio Diagnostics & Echo Self-Test

```powershell
.\windows\target\release\luna-audio-helper.exe list-devices
.\windows\target\release\luna-audio-helper.exe capture --source system --seconds 2 --out sys.wav
.\windows\target\release\luna-audio-helper.exe selftest-echo
```

### Headless CLI & Daemon

```powershell
.\windows\target\release\luna-community-daemon.exe --smoke --url http://127.0.0.1:8088 --password "<ADMIN_PASSWORD>"
.\windows\target\release\luna-community-daemon.exe serve
```

In a second terminal:

```powershell
echo "<ADMIN_PASSWORD>" | .\windows\target\release\luna-community-daemon.exe connect --url http://127.0.0.1:8088 --password-stdin
.\windows\target\release\luna-community-daemon.exe configure --provider demo --audio-source system
.\windows\target\release\luna-community-daemon.exe start
.\windows\target\release\luna-community-daemon.exe watch --until-finished
```

### Desktop GUI & Floating Subtitles

```powershell
.\windows\target\release\luna-community-windows.exe
.\windows\target\release\luna-community-windows.exe --self-check
```

Use the system tray icon menu (**Toggle Click-Through Lock**) or the main window checkbox to unlock click-through mode at any time.

## Verification & Packaging

```powershell
powershell -ExecutionPolicy Bypass -File scripts/check-windows-community.ps1
pwsh windows/packaging/build-zip.ps1 -Tag v0.1.0 -Arch x86_64
```

See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt) for the full Windows Rust dependency license inventory.
