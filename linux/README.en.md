# Luna Translator Linux Community Edition

[中文](README.md) · [Repository Home](../README.md) · [IPC Protocol](../macos/PROTOCOL.md)

An open-source native Linux community client and audio/daemon engine built as a **Rust workspace** (headless daemon/helper compatible with Ubuntu 22.04/24.04 `x86_64` and Windows WSL2; GTK4 desktop GUI requires **Ubuntu 24.04+** / `libgtk-4-1 >= 4.10`). The **headless daemon** and **GTK4 desktop GUI** are strictly decoupled at both compile time and packaging time.

## Architecture & Executables

| Binary | Crate | GUI Dependencies | Purpose |
| :--- | :--- | :--- | :--- |
| **`luna-audio-helper`** | `crates/luna-audio-helper` | **None** | Native PulseAudio / PipeWire-Pulse / WSLg audio capture and playback engine using runtime `dlopen("libpulse-simple.so.0")`, self-excluded system-audio routing, headless Fake/WAV backend, and [`PROTOCOL.md`](../macos/PROTOCOL.md) Unix-socket IPC. |
| **`luna-community-daemon`** | `crates/luna-community-daemon` | **None** | Headless daemon (`0600` Unix socket), CLI controller, and `--smoke` E2E runner. Passwords are wiped from memory immediately after token exchange and never persisted. |
| **`luna-community-linux`** | `crates/luna-community-gtk` | GTK4 (optional `libgtk4-layer-shell0`) | Native GTK4 desktop window and draggable always-on-top translucent bilingual floating subtitle bar (Wayland layer-shell → X11/WSLg `_NET_WM_STATE_ABOVE` → GNOME Wayland floating fallback). |

## Release Archives & Checksums

Release builds attach `Luna-Translator-Community-Linux-<tag>-x86_64.tar.gz` and update `CLIENT-SHA256SUMS.txt`:

```sh
sha256sum --ignore-missing -c CLIENT-SHA256SUMS.txt
tar -xzf Luna-Translator-Community-Linux-<tag>-x86_64.tar.gz
```

[`packaging/build-deb.sh`](packaging/build-deb.sh) also produces two decoupled Debian packages:
- `luna-translator-community-daemon_<ver>_<arch>.deb` (zero GTK/X11/Wayland dependencies; ideal for servers & WSL2)
- `luna-translator-community-gtk_<ver>_<arch>.deb` (depends on the daemon package + `libgtk-4-1`)

## Quick Start

### 1. Headless Server / WSL2 (`systemd --user` + CLI)

```sh
# Build headless binaries without installing GTK4 / X11 / Wayland dev libraries
cargo build --manifest-path linux/Cargo.toml --release \
  -p luna-audio-helper -p luna-community-daemon

# Headless smoke test against self-hosted Go backend
./linux/target/release/luna-community-daemon --smoke \
  --url http://localhost:8088 --password "<ADMIN_PASSWORD>"

# Start daemon and drive it from the terminal
./linux/target/release/luna-community-daemon serve
printf '%s\n' "<ADMIN_PASSWORD>" | ./linux/target/release/luna-community-daemon connect --url http://localhost:8088 --password-stdin
./linux/target/release/luna-community-daemon configure --provider demo --input-wav solutions/classroom/sample-zh.wav
./linux/target/release/luna-community-daemon start
./linux/target/release/luna-community-daemon watch --until-finished
```

### 2. Ubuntu Desktop / WSLg (GTK4 GUI + Floating Subtitles)

```sh
sudo apt-get install -y build-essential pkg-config libpulse-dev pulseaudio-utils libgtk-4-dev libgtk-layer-shell-dev
cargo build --manifest-path linux/Cargo.toml --release --workspace
./linux/target/release/luna-community-linux
```

Shortcuts: `Ctrl+Shift+S` toggles floating subtitles, `Ctrl+M` mutes/unmutes translated audio, `Esc` stops/cancels.

### 3. Windows WSL2 / WSLg Notes

- When `PULSE_SERVER` is unset and `$XDG_RUNTIME_DIR/pulse/native` does not exist (such as over SSH), `luna-audio-helper` automatically detects `/mnt/wslg/PulseServer`.
- Under WSLg Wayland, launching the GTK4 client with `GSK_RENDERER=cairo` (e.g. `WAYLAND_DISPLAY=/mnt/wslg/runtime-dir/wayland-0 XDG_RUNTIME_DIR=/mnt/wslg/runtime-dir GSK_RENDERER=cairo ./linux/target/release/luna-community-linux`) avoids WSLg's default EGL/Zink probe warnings and starts cleanly in ~0.3 s.
- System audio capture automatically creates a temporary PulseAudio `module-null-sink` (`luna_capture_bus_<pid>`) looped back to the real output sink, temporarily switches the default sink and moves existing third-party streams onto it so ordinary desktop apps are captured cleanly while Luna's own TTS writes directly to the real sink, and restores the original default sink and streams on stop/exit. If `pactl` or a `.monitor` source is unavailable, system capture fails closed instead of falling back to the microphone.

## Automated Verification

```sh
bash scripts/check-linux-community.sh
```
