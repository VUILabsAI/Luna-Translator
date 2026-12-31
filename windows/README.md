# Luna Translator Windows 社区版（Rust + WASAPI + Win32 / Direct2D）

本目录提供独立于 macOS / Linux 的 **Windows 社区版开源实现**，对齐 [macos/PROTOCOL.md](../macos/PROTOCOL.md) 协议与自托管工作区 API，并将**无头后台服务 / 音频引擎**与**桌面 GUI / 悬浮双语字幕**严格解耦：

| Crate | 二进制 | 说明 |
| --- | --- | --- |
| `crates/luna-win-core` | 库 | 纯跨平台 IPC 帧编解码（`0x01`/`0x02`/`0x03`）、16 kHz PCM 上行分块、多块 WAV 解析、流式重采样、Goertzel 音调比、Named Pipe 名称安全校验、严格控制协议解析与自托管 HTTP/WS 客户端（`rustls` + `Zeroizing` 凭据擦除）。 |
| `crates/luna-audio-helper` | `luna-audio-helper.exe` | 零 GUI 依赖原生 WASAPI / MMDevice 音频引擎。使用 **`ActivateAudioInterfaceAsync(VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK)`** + **`PROCESS_LOOPBACK_MODE_EXCLUDE_TARGET_PROCESS_TREE`** 按进程树排除自身译音，免虚拟声卡直采系统声音，且不篡改系统默认播放设备。 |
| `crates/luna-community-daemon` | `luna-community-daemon.exe` | 零 GUI 依赖无头守护服务与 CLI（`--smoke`、`serve`、`status`、`connect --password-stdin`、`disconnect`、`configure`、`start`、`stop`、`cancel`、`mute`、`watch --until-finished`），使用严格 owner/SYSTEM/Administrators DACL 与 `first_pipe_instance` 防抢占的 Windows Named Pipe，并通过 Job Object（`KILL_ON_JOB_CLOSE`）绑定子进程生命周期。 |
| `crates/luna-community-win` | `luna-community-windows.exe` | 纯原生 Win32 + Direct2D + DirectWrite 轻量桌面端与置顶透明双语悬浮字幕条（零 WebView2 / .NET 依赖）。支持系统托盘常驻、拖拽定位、字号缩放、双语/仅译文切换，以及一键鼠标穿透锁定（`WS_EX_TRANSPARENT`）。 |

## 系统要求

- **无头模式（Daemon + Audio Helper）**：Windows 10 Build 20348+ 或 Windows 11（64-bit，x86_64），无需 WebView2 或额外驱动。
- **桌面 GUI 模式**：Windows 10 / 11（64-bit），内置 Direct2D / DirectWrite / `UpdateLayeredWindow` 渲染，无需安装 WebView2 Runtime。
- **源码构建**：Rust stable（MSVC toolchain）、Visual Studio Build Tools（C++ / MSVC）与 Windows 10/11 SDK。

## 构建与运行

```powershell
# 1. 运行跨平台核心契约与单元测试（含 macos/Tests/LunaAudioCoreTests/Fixtures）
cargo test --manifest-path windows/Cargo.toml --workspace

# 2. 仅构建零 GUI 无头二进制（default-members）
cargo build --manifest-path windows/Cargo.toml --release

# 3. 构建全部二进制（含 Win32 + Direct2D 桌面端）
cargo build --manifest-path windows/Cargo.toml --release --workspace
```

### 音频诊断与自检

```powershell
.\windows\target\release\luna-audio-helper.exe list-devices
.\windows\target\release\luna-audio-helper.exe capture --source system --seconds 2 --out sys.wav
.\windows\target\release\luna-audio-helper.exe selftest-echo
```

### 无头 CLI / 后台守护端

```powershell
# 端到端模拟冒烟测试（连接本地 DEMO_MODE=true 后端）
.\windows\target\release\luna-community-daemon.exe --smoke --url http://127.0.0.1:8088 --password "<ADMIN_PASSWORD>"

# 启动 Named Pipe 守护进程
.\windows\target\release\luna-community-daemon.exe serve

# 另开终端连接并实时查看双语字幕
echo "<ADMIN_PASSWORD>" | .\windows\target\release\luna-community-daemon.exe connect --url http://127.0.0.1:8088 --password-stdin
.\windows\target\release\luna-community-daemon.exe configure --provider demo --audio-source system
.\windows\target\release\luna-community-daemon.exe start
.\windows\target\release\luna-community-daemon.exe watch --until-finished
```

### 桌面端与悬浮双语字幕

```powershell
.\windows\target\release\luna-community-windows.exe

# 无交互自检（创建主窗 + Direct2D 悬浮双语字幕窗 + 验证鼠标穿透切换）
.\windows\target\release\luna-community-windows.exe --self-check
```

- **解锁鼠标穿透**：勾选「Lock Click-Through」后悬浮字幕条将允许鼠标穿透到底层会议/视频窗口；可通过系统托盘图标右键菜单「Toggle Click-Through Lock」或主窗口随时解锁。

## 打包与自动化校验

```powershell
# 一键运行 7 阶段校验（单测、构建、PE 导入表零 GUI 检查、WASAPI 实机自检、安全回归、GUI 自检、解耦 ZIP 校验）
powershell -ExecutionPolicy Bypass -File scripts/check-windows-community.ps1

# 构建解耦无头包与完整桌面包
pwsh windows/packaging/build-zip.ps1 -Tag v0.1.0 -Arch x86_64
```

第三方 Rust 依赖清单与上游许可证全文分别位于 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) 与 [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt)。
