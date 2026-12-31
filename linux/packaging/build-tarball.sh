#!/usr/bin/env bash
set -euo pipefail

TAG="${1:-v0.1.0}"
ARCH="${2:-$(uname -m)}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
BIN_DIR="${BIN_DIR:-${ROOT}/linux/target/release}"
OUT_DIR="${OUT_DIR:-${ROOT}/linux/dist}"
NAME="Luna-Translator-Community-Linux-${TAG}-${ARCH}"
STAGE="${OUT_DIR}/${NAME}"

for bin in luna-community-linux luna-community-daemon luna-audio-helper; do
  if [[ ! -x "${BIN_DIR}/${bin}" ]]; then
    echo "Missing release binary: ${BIN_DIR}/${bin}" >&2
    exit 1
  fi
done

rm -rf "${STAGE}"
mkdir -p "${STAGE}"
cp "${BIN_DIR}/luna-community-linux" "${STAGE}/"
cp "${BIN_DIR}/luna-community-daemon" "${STAGE}/"
cp "${BIN_DIR}/luna-audio-helper" "${STAGE}/"
cp "${ROOT}/linux/packaging/luna-community-daemon.service" "${STAGE}/"
cp "${ROOT}/linux/packaging/ai.vuilabs.luna.Community.desktop" "${STAGE}/"
cp "${ROOT}/linux/packaging/luna-translator.svg" "${STAGE}/"
cp "${ROOT}/LICENSE" "${ROOT}/NOTICE" "${ROOT}/THIRD_PARTY_NOTICES.md" "${STAGE}/"
cp "${ROOT}/linux/THIRD_PARTY_NOTICES.md" "${STAGE}/LINUX_THIRD_PARTY_NOTICES.md"
cp "${ROOT}/linux/THIRD_PARTY_LICENSES.txt" "${STAGE}/LINUX_THIRD_PARTY_LICENSES.txt"

tar -C "${OUT_DIR}" -czf "${OUT_DIR}/${NAME}.tar.gz" "${NAME}"
rm -rf "${STAGE}"
echo "${OUT_DIR}/${NAME}.tar.gz"
