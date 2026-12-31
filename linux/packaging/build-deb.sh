#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-0.1.0}"
ARCH="${2:-$(dpkg --print-architecture)}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
BIN_DIR="${BIN_DIR:-${ROOT}/linux/target/release}"
OUT_DIR="${OUT_DIR:-${ROOT}/linux/dist}"
WORK="${OUT_DIR}/deb-work-$$"

trap 'rm -rf "${WORK}"' EXIT
mkdir -p "${OUT_DIR}"

for bin in luna-community-linux luna-community-daemon luna-audio-helper; do
  if [[ ! -x "${BIN_DIR}/${bin}" ]]; then
    echo "Missing release binary: ${BIN_DIR}/${bin}" >&2
    exit 1
  fi
done

# 1. Headless server / WSL2 daemon package (ZERO GTK / X11 / Wayland dependencies).
DAEMON_PKG="${WORK}/luna-translator-community-daemon_${VERSION}_${ARCH}"
mkdir -p "${DAEMON_PKG}/DEBIAN" \
         "${DAEMON_PKG}/usr/bin" \
         "${DAEMON_PKG}/usr/lib/systemd/user" \
         "${DAEMON_PKG}/usr/share/doc/luna-translator-community-daemon"

install -m 0755 "${BIN_DIR}/luna-community-daemon" "${DAEMON_PKG}/usr/bin/"
install -m 0755 "${BIN_DIR}/luna-audio-helper" "${DAEMON_PKG}/usr/bin/"
install -m 0644 "${ROOT}/linux/packaging/luna-community-daemon.service" "${DAEMON_PKG}/usr/lib/systemd/user/"
install -m 0644 "${ROOT}/LICENSE" "${ROOT}/NOTICE" "${ROOT}/THIRD_PARTY_NOTICES.md" "${DAEMON_PKG}/usr/share/doc/luna-translator-community-daemon/"
install -m 0644 "${ROOT}/linux/THIRD_PARTY_NOTICES.md" "${DAEMON_PKG}/usr/share/doc/luna-translator-community-daemon/LINUX_THIRD_PARTY_NOTICES.md"
install -m 0644 "${ROOT}/linux/THIRD_PARTY_LICENSES.txt" "${DAEMON_PKG}/usr/share/doc/luna-translator-community-daemon/LINUX_THIRD_PARTY_LICENSES.txt"

cat > "${DAEMON_PKG}/DEBIAN/control" <<EOF
Package: luna-translator-community-daemon
Version: ${VERSION}
Section: sound
Priority: optional
Architecture: ${ARCH}
Depends: libc6
Recommends: libpulse0 | pipewire-pulse, pulseaudio-utils
Maintainer: VUI Labs <opensource@vuilabs.ai>
Description: Luna Translator community headless daemon and audio helper
 Self-hosted real-time speech translation daemon, CLI controller, and
 PulseAudio/PipeWire-Pulse audio helper with zero GTK/X11/Wayland dependencies.
EOF

dpkg-deb --build --root-owner-group "${DAEMON_PKG}" "${OUT_DIR}/luna-translator-community-daemon_${VERSION}_${ARCH}.deb"

# 2. Desktop GUI package (depends on the headless daemon + GTK4).
GTK_PKG="${WORK}/luna-translator-community-gtk_${VERSION}_${ARCH}"
mkdir -p "${GTK_PKG}/DEBIAN" \
         "${GTK_PKG}/usr/bin" \
         "${GTK_PKG}/usr/share/applications" \
         "${GTK_PKG}/usr/share/icons/hicolor/scalable/apps" \
         "${GTK_PKG}/usr/share/doc/luna-translator-community-gtk"

install -m 0755 "${BIN_DIR}/luna-community-linux" "${GTK_PKG}/usr/bin/"
install -m 0644 "${ROOT}/linux/packaging/ai.vuilabs.luna.Community.desktop" "${GTK_PKG}/usr/share/applications/"
install -m 0644 "${ROOT}/linux/packaging/luna-translator.svg" "${GTK_PKG}/usr/share/icons/hicolor/scalable/apps/luna-translator.svg"
install -m 0644 "${ROOT}/LICENSE" "${ROOT}/NOTICE" "${ROOT}/THIRD_PARTY_NOTICES.md" "${GTK_PKG}/usr/share/doc/luna-translator-community-gtk/"
install -m 0644 "${ROOT}/linux/THIRD_PARTY_NOTICES.md" "${GTK_PKG}/usr/share/doc/luna-translator-community-gtk/LINUX_THIRD_PARTY_NOTICES.md"
install -m 0644 "${ROOT}/linux/THIRD_PARTY_LICENSES.txt" "${GTK_PKG}/usr/share/doc/luna-translator-community-gtk/LINUX_THIRD_PARTY_LICENSES.txt"

cat > "${GTK_PKG}/DEBIAN/control" <<EOF
Package: luna-translator-community-gtk
Version: ${VERSION}
Section: sound
Priority: optional
Architecture: ${ARCH}
Depends: luna-translator-community-daemon (= ${VERSION}), libgtk-4-1
Recommends: libgtk4-layer-shell0
Maintainer: VUI Labs <opensource@vuilabs.ai>
Description: Luna Translator community GTK4 desktop client
 Native GTK4 desktop interface and floating bilingual subtitle overlay
 connecting to luna-translator-community-daemon.
EOF

dpkg-deb --build --root-owner-group "${GTK_PKG}" "${OUT_DIR}/luna-translator-community-gtk_${VERSION}_${ARCH}.deb"

echo "${OUT_DIR}/luna-translator-community-daemon_${VERSION}_${ARCH}.deb"
echo "${OUT_DIR}/luna-translator-community-gtk_${VERSION}_${ARCH}.deb"
