# Luna Translator Linux 社区版

[English](README.en.md) · [仓库首页](../README.zh-CN.md) · [IPC 协议](../macos/PROTOCOL.md)

基于 **Rust Workspace** 构建的开源 Linux（无头守护端兼容 Ubuntu 22.04/24.04 x86_64 及 Windows WSL2；GTK4 桌面端需 **Ubuntu 24.04+** / `libgtk-4-1 >= 4.10`）自托管同传客户端与音频/守护引擎。核心守护端与桌面 GUI **完全解耦**，既可作为零图形依赖的 `systemd --user` 后台服务运行在无头服务器与 WSL2 中，也可通过原生 **GTK4 桌面客户端**提供置顶半透明双语悬浮字幕条。

## 架构与三个可执行目标

| 目标 | Crate | 图形依赖 | 用途 |
| :--- | :--- | :--- | :--- |
| **`luna-audio-helper`** | `crates/luna-audio-helper` | **无**（零 GTK/X11/Wayland） | 独立音频捕获/播放引擎，动态加载系统 `libpulse-simple.so.0`（支持 PipeWire-Pulse / PulseAudio / WSLg `/mnt/wslg/PulseServer`），并内置无声卡 Fake/WAV 后端与 [`PROTOCOL.md`](../macos/PROTOCOL.md) 二进制 Unix Socket IPC。 |
| **`luna-community-daemon`** | `crates/luna-community-daemon` | **无**（零 GTK/X11/Wayland） | 无头常驻守护进程、终端 CLI 控制端与 `--smoke` 端到端冒烟工具。通过权限 `0600` 的本地 Unix Socket 对外服务，密码仅用于换取内存 `accessToken`，用后即焚不落盘。 |
| **`luna-community-linux`** | `crates/luna-community-gtk` | GTK4（可选 `libgtk4-layer-shell0`） | 原生 GTK4 桌面主窗口与可拖动置顶双语悬浮字幕条（Wayland layer-shell → X11/WSLg `_NET_WM_STATE_ABOVE` → GNOME Wayland 浮动窗三级降级）。 |

## 预编译二进制与校验

Release 构建会附带 `Luna-Translator-Community-Linux-<tag>-x86_64.tar.gz` 并写入 `CLIENT-SHA256SUMS.txt`：

```sh
sha256sum --ignore-missing -c CLIENT-SHA256SUMS.txt
tar -xzf Luna-Translator-Community-Linux-<tag>-x86_64.tar.gz
```

也可通过 [`packaging/build-deb.sh`](packaging/build-deb.sh) 生成**两个解耦的 Debian 包**：
- `luna-translator-community-daemon_<ver>_<arch>.deb`：仅依赖 `libc6`（推荐 `libpulse0 | pipewire-pulse`），**零 GTK 依赖**，适合服务器与 WSL2。
- `luna-translator-community-gtk_<ver>_<arch>.deb`：依赖上述 daemon 包与 `libgtk-4-1`，适合 Ubuntu 桌面环境。

## 快速开始

### 1. 无头服务器 / WSL2（`systemd --user` + CLI）

```sh
# 仅构建无头组件（无需安装 GTK4 / X11 / Wayland 开发库）
cargo build --manifest-path linux/Cargo.toml --release \
  -p luna-audio-helper -p luna-community-daemon

# 端到端模拟冒烟验收
./linux/target/release/luna-community-daemon --smoke \
  --url http://localhost:8088 --password "<ADMIN_PASSWORD>"

# 启动后台守护服务（或安装 packaging/luna-community-daemon.service 到 ~/.config/systemd/user/）
./linux/target/release/luna-community-daemon serve

# 另开终端控制并实时观看双语字幕（密码通过 stdin 传入，避免命令行泄漏）
printf '%s\n' "<ADMIN_PASSWORD>" | ./linux/target/release/luna-community-daemon connect --url http://localhost:8088 --password-stdin
./linux/target/release/luna-community-daemon configure --provider demo --input-wav solutions/classroom/sample-zh.wav
./linux/target/release/luna-community-daemon start
./linux/target/release/luna-community-daemon watch --until-finished
```

### 2. Ubuntu 桌面 / WSLg（GTK4 + 悬浮双语字幕条）

安装系统依赖后编译并启动：

```sh
sudo apt-get install -y build-essential pkg-config libpulse-dev pulseaudio-utils libgtk-4-dev libgtk-layer-shell-dev
cargo build --manifest-path linux/Cargo.toml --release --workspace
./linux/target/release/luna-community-linux
```

- 快捷键：`Ctrl+Shift+S` 开关置顶双语悬浮字幕条，`Ctrl+M` 静音/取消静音译音，`Esc` 停止/取消当前会话。
- 在 GNOME Wayland（不支持 `zwlr_layer_shell_v1`）下，悬浮字幕会自动降级为无边框半透明浮动窗，也可配合后端 `/overlay` 浏览器源使用。

### 3. Windows WSL2 / WSLg 说明

- 在非交互 SSH 会话中，若未显式设置 `PULSE_SERVER` 且 `$XDG_RUNTIME_DIR/pulse/native` 不存在，`luna-audio-helper` 会自动探测 `/mnt/wslg/PulseServer`。
- 在 WSLg Wayland 下启动 GTK4 桌面端建议添加 `GSK_RENDERER=cairo`（如 `WAYLAND_DISPLAY=/mnt/wslg/runtime-dir/wayland-0 XDG_RUNTIME_DIR=/mnt/wslg/runtime-dir GSK_RENDERER=cairo ./linux/target/release/luna-community-linux`），可规避 WSLg 默认 EGL/Zink 渲染器报错并实现毫秒级冷启动。
- 系统音频捕获会自动创建临时隔离 `module-null-sink`（`luna_capture_bus_<pid>`）并挂载 loopback 回真实输出设备，临时将默认 Sink 指向该隔离总线、将已有第三方应用流迁入捕获（同时将自身译音直接路由回真实输出设备以避免回灌），停止或退出时自动恢复原默认 Sink、迁回应用流并卸载临时模块。若系统缺少 `pactl` 或无法解析 `.monitor` 源，将直接拒绝启动而非静默回退到麦克风。

## 一键自动化验证

```sh
bash scripts/check-linux-community.sh
```

该脚本依次执行：Workspace 单元测试（含复用 `macos/Tests/LunaAudioCoreTests/Fixtures/` 的跨端契约测试）、无头二进制 `ldd` 零图形依赖断言、`luna-audio-helper list-devices` / `capture` / `selftest-echo`、真实 Go 社区后端 `--smoke` 与 daemon CLI WAV 闭环、Xvfb 下 `luna-community-linux --self-check` 以及 `.tar.gz` + 解耦 `.deb` 包依赖校验。
