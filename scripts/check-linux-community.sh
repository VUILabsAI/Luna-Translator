#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
export PATH="${HOME}/.cargo/bin:/usr/local/go/bin:${PATH}"

MANIFEST="${ROOT}/linux/Cargo.toml"
BIN_DIR="${ROOT}/linux/target/release"
PORT="${LUNA_LINUX_TEST_PORT:-18088}"
TEST_PW="${LUNA_LINUX_TEST_PASSWORD:-linux-smoke-secret-123456}"
TMPDIR_WORK="$(mktemp -d)"
BACKEND_PID=""
DAEMON_PID=""
FAIL_DAEMON_PID=""
PULSE_PID=""

cleanup() {
  local rc=$?
  set +e
  if [[ -n "${FAIL_DAEMON_PID}" ]]; then kill "${FAIL_DAEMON_PID}" 2>/dev/null || true; wait "${FAIL_DAEMON_PID}" 2>/dev/null || true; fi
  if [[ -n "${DAEMON_PID}" ]]; then kill "${DAEMON_PID}" 2>/dev/null || true; wait "${DAEMON_PID}" 2>/dev/null || true; fi
  if [[ -n "${BACKEND_PID}" ]]; then kill "${BACKEND_PID}" 2>/dev/null || true; wait "${BACKEND_PID}" 2>/dev/null || true; fi
  if [[ -n "${PULSE_PID}" ]]; then kill "${PULSE_PID}" 2>/dev/null || true; wait "${PULSE_PID}" 2>/dev/null || true; fi
  rm -rf "${TMPDIR_WORK}"
  exit "${rc}"
}
trap cleanup EXIT

echo "=== [1/7] Workspace unit tests (luna-linux-core + workspace) ==="
cargo test --manifest-path "${MANIFEST}" --workspace

echo "=== [2/7] Build release binaries ==="
cargo build --manifest-path "${MANIFEST}" --release --workspace

echo "=== [3/7] Verify zero GUI/X11/Wayland dynamic dependencies on headless binaries ==="
for bin in luna-audio-helper luna-community-daemon; do
  deps="$(ldd "${BIN_DIR}/${bin}")"
  echo "--- ldd ${bin} ---"
  echo "${deps}"
  if echo "${deps}" | grep -iE 'libgtk|libgdk|libwayland|libX11'; then
    echo "ERROR: ${bin} must NOT link against GTK/Wayland/X11!" >&2
    exit 1
  fi
done

echo "=== [4/7] Test luna-audio-helper (list-devices, capture, selftest-echo) ==="
if ! pactl info >/dev/null 2>&1; then
  if [[ -S /mnt/wslg/PulseServer ]]; then
    export PULSE_SERVER="unix:/mnt/wslg/PulseServer"
  fi
fi
if ! pactl info >/dev/null 2>&1; then
  echo "Starting isolated PulseAudio daemon for audio self-test..."
  PULSE_DIR="${TMPDIR_WORK}/pulse"
  mkdir -p "${PULSE_DIR}"
  pulseaudio --daemonize=no --exit-idle-time=-1 --disallow-exit \
    --load="module-null-sink sink_name=ci_default_sink" \
    --load="module-native-protocol-unix socket=${PULSE_DIR}/native auth-anonymous=1" \
    >"${TMPDIR_WORK}/pulse.log" 2>&1 &
  PULSE_PID=$!
  export PULSE_SERVER="unix:${PULSE_DIR}/native"
  for _ in $(seq 1 30); do
    pactl info >/dev/null 2>&1 && break
    sleep 0.1
  done
fi

"${BIN_DIR}/luna-audio-helper" list-devices | python3 -c 'import json,sys; d=json.load(sys.stdin); assert d["ok"] is True; print("list-devices OK:", d["audioBackend"], "inputs=", len(d["inputs"]), "outputs=", len(d["outputs"]))'
"${BIN_DIR}/luna-audio-helper" capture --source mic --seconds 0.6 --out "${TMPDIR_WORK}/cap.wav" --input-wav "${ROOT}/solutions/classroom/sample-zh.wav" | python3 -c 'import json,sys; d=json.load(sys.stdin); assert d["ok"] is True and d["frames"] >= 5, d; print("capture WAV OK:", d["bytes"], "bytes,", d["frames"], "frames")'
"${BIN_DIR}/luna-audio-helper" selftest-echo --seconds 1.0 | tee "${TMPDIR_WORK}/echo.json" | python3 -c 'import json,sys; d=json.load(sys.stdin); assert d["ok"] is True and d["verdict"] == "pass", d; print("selftest-echo PASS:", "self=", d["selfToneRatio"], "ctrl=", d["selfNotExcludedRatio"], "foreign=", d["foreignNotExcludedRatio"])'

# Zero-config default-sink system audio capture + self-TTS exclusion + default-sink restoration test.
python3 - "${BIN_DIR}/luna-audio-helper" "${TMPDIR_WORK}" <<'PY'
import json, math, os, socket, struct, subprocess, sys, time, wave

helper_bin, workdir = sys.argv[1], sys.argv[2]

def default_sink():
    out = subprocess.check_output(["pactl", "info"], text=True, stderr=subprocess.DEVNULL)
    for line in out.splitlines():
        if line.startswith("Default Sink:"):
            return line.split(":", 1)[1].strip()
    return ""

def enc(t, payload):
    return struct.pack(">IB", len(payload), t) + payload

def goertzel_ratio(samples, rate, freq, block=1600):
    if len(samples) < block:
        return 0.0
    omega = 2.0 * math.pi * freq / rate
    coeff = 2.0 * math.cos(omega)
    tone_e = total_e = 0.0
    for start in range(0, len(samples) - block + 1, block):
        s1 = s2 = e = 0.0
        for raw in samples[start:start + block]:
            x = raw / 32768.0
            e += x * x
            s0 = x + coeff * s1 - s2
            s2, s1 = s1, s0
        p = s1 * s1 + s2 * s2 - coeff * s1 * s2
        tone_e += 2.0 * p / block
        total_e += e
    return 0.0 if total_e <= 1e-9 else min(1.0, tone_e / total_e)

orig_sink = default_sink()
assert orig_sink, "expected non-empty PulseAudio default sink"

# Prepare 1 kHz app tone WAV (played via ordinary paplay WITHOUT --device) and 440 Hz TTS PCM.
sr = 16000
app_wav = os.path.join(workdir, "app_1k.wav")
app_samples = [int(0.35 * 32767 * math.sin(2.0 * math.pi * 1000.0 * i / sr)) for i in range(sr * 3)]
with wave.open(app_wav, "wb") as wf:
    wf.setnchannels(1)
    wf.setsampwidth(2)
    wf.setframerate(sr)
    wf.writeframes(struct.pack(f"<{len(app_samples)}h", *app_samples))
tts_pcm = struct.pack(f"<{sr * 2}h", *[int(0.35 * 32767 * math.sin(2.0 * math.pi * 440.0 * i / sr)) for i in range(sr * 2)])

sp = os.path.join(workdir, "sys_cap.sock")
srv = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
srv.bind(sp)
srv.listen(1)
proc = subprocess.Popen([helper_bin, "--socket", sp], stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
paplay = None
captured = bytearray()
try:
    conn, _ = srv.accept()
    conn.settimeout(0.2)
    conn.sendall(enc(0x01, json.dumps({"cmd": "start", "source": "system", "id": 1}).encode()))
    # Wait for started ack before launching default-sink playback.
    buf = bytearray()
    started = False
    t_start = time.time()
    while not started and time.time() - t_start < 5.0:
        try:
            chunk = conn.recv(65536)
            if not chunk:
                break
            buf.extend(chunk)
        except socket.timeout:
            continue
        while len(buf) >= 5:
            n, t = struct.unpack(">IB", buf[:5])
            if len(buf) < 5 + n:
                break
            payload = bytes(buf[5:5 + n])
            del buf[:5 + n]
            if t == 0x01:
                ev = json.loads(payload)
                if ev.get("id") == 1:
                    assert ev.get("ok") is True, ev
                    started = True
    assert started, "helper did not reply ok to start"

    # Play 440 Hz TTS through helper + 1 kHz app audio through DEFAULT sink (no --device).
    conn.sendall(enc(0x01, json.dumps({"cmd": "play", "sampleRate": sr, "id": 2}).encode()))
    for off in range(0, len(tts_pcm), 3200):
        conn.sendall(enc(0x03, tts_pcm[off:off + 3200]))
    paplay = subprocess.Popen(["paplay", app_wav], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

    deadline = time.time() + 3.0
    while time.time() < deadline and len(captured) < sr * 2:
        try:
            chunk = conn.recv(65536)
            if not chunk:
                break
            buf.extend(chunk)
        except socket.timeout:
            continue
        while len(buf) >= 5:
            n, t = struct.unpack(">IB", buf[:5])
            if len(buf) < 5 + n:
                break
            payload = bytes(buf[5:5 + n])
            del buf[:5 + n]
            if t == 0x02 and len(payload) > 1 and payload[0] == 1:
                captured.extend(payload[1:])

    conn.sendall(enc(0x01, json.dumps({"cmd": "stop", "id": 3}).encode()))
    time.sleep(0.3)
    conn.close()
finally:
    if paplay is not None:
        paplay.terminate()
        try:
            paplay.wait(timeout=2)
        except subprocess.TimeoutExpired:
            paplay.kill()
    srv.close()
    proc.terminate()
    try:
        proc.wait(timeout=3)
    except subprocess.TimeoutExpired:
        proc.kill()

# Verify default sink restored and zero luna_capture_bus_* sinks remain.
restored = default_sink()
assert restored == orig_sink, f"default sink not restored: expected {orig_sink}, got {restored}"
sinks = subprocess.check_output(["pactl", "list", "sinks", "short"], text=True)
assert "luna_capture_bus_" not in sinks, f"leftover capture bus sink:\n{sinks}"

count = len(captured) // 2
samples = struct.unpack(f"<{count}h", bytes(captured[:count * 2])) if count else ()
r_1k = goertzel_ratio(samples, sr, 1000.0)
r_440 = goertzel_ratio(samples, sr, 440.0)
assert r_1k > 0.4, f"default-sink 1kHz app audio not captured (r_1k={r_1k:.4f}, r_440={r_440:.4f}, bytes={len(captured)})"
assert r_440 < 0.05, f"self 440Hz TTS leaked into capture (r_440={r_440:.4f}, r_1k={r_1k:.4f})"
print(f"default-sink capture PASS: r_1k={r_1k:.4f} r_440={r_440:.4f} restored={restored}")

# Mute must also act on queued speech: two sentences, each in one chunk, the second at another rate.
sp = os.path.join(workdir, "mute.sock")
srv = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
srv.bind(sp)
srv.listen(1)
rec = subprocess.Popen(["timeout", "20", "parec", f"--device={orig_sink}.monitor", "--format=s16le", f"--rate={sr}", "--channels=1", "--latency-msec=20"], stdout=subprocess.PIPE)
proc = subprocess.Popen([helper_bin, "--socket", sp])
try:
    conn, _ = srv.accept()
    for rate in (sr, 24000):
        conn.sendall(enc(0x01, json.dumps({"cmd": "play", "sampleRate": rate, "volume": 1.0}).encode()))
        conn.sendall(enc(0x03, tts_pcm))
    while max(struct.unpack("<160h", rec.stdout.read(320))) < 3000:
        pass  # not heard yet
    conn.sendall(enc(0x01, json.dumps({"cmd": "setVolume", "volume": 0.0}).encode()))
    conn.shutdown(socket.SHUT_WR)  # the helper plays what is queued and exits
    proc.wait(timeout=10)
finally:
    proc.kill()
    rec.terminate()
    recorded = rec.communicate()[0]
    srv.close()
samples = struct.unpack(f"<{len(recorded) // 2}h", recorded[:len(recorded) // 2 * 2])
heard = sum(max(samples[i:i + 160]) > 3000 for i in range(0, len(samples), 160)) / 100
assert heard < 1.0, f"{heard:.2f} of 3.33 s of speech heard after mute"
print(f"mute of queued speech PASS: {heard:.2f} of 3.33 s heard after mute")
PY

echo "=== [5/7] Start Go community backend (DEMO_MODE=true) on 127.0.0.1:${PORT} and run --smoke + daemon CLI ==="
mkdir -p "${TMPDIR_WORK}/backend-data" "${TMPDIR_WORK}/test-srv"
cp "${ROOT}/backend/go.sum" "${TMPDIR_WORK}/test-srv/go.sum"
cat > "${TMPDIR_WORK}/test-srv/go.mod" <<EOF
module luna-linux-test-srv

go 1.26.11

require simultrans v0.0.0

require (
	github.com/gorilla/websocket v1.5.4-0.20240701034025-d67f41855da4 // indirect
	golang.org/x/net v0.63.0 // indirect
)

replace simultrans => ${ROOT}/backend
EOF
cat > "${TMPDIR_WORK}/test-srv/main.go" <<'EOF'
package main

import (
	"log"
	"net/http"
	"os"
	"simultrans/community"
	"time"
)

func main() {
	app, err := community.New(community.FromEnv())
	if err != nil {
		log.Fatal(err)
	}
	addr := os.Getenv("TEST_LISTEN_ADDR")
	if addr == "" {
		addr = "127.0.0.1:18088"
	}
	server := &http.Server{
		Addr:              addr,
		Handler:           app,
		ReadHeaderTimeout: 10 * time.Second,
		IdleTimeout:       2 * time.Minute,
	}
	log.Fatal(server.ListenAndServe())
}
EOF
(cd "${TMPDIR_WORK}/test-srv" && go build -o "${TMPDIR_WORK}/luna-backend" .)
DATA_DIR="${TMPDIR_WORK}/backend-data" \
  TEST_LISTEN_ADDR="127.0.0.1:${PORT}" \
  DEMO_MODE="true" \
  ADMIN_PASSWORD="${TEST_PW}" \
  "${TMPDIR_WORK}/luna-backend" >"${TMPDIR_WORK}/backend.log" 2>&1 &
BACKEND_PID=$!

for _ in $(seq 1 50); do
  curl -sf "http://127.0.0.1:${PORT}/health" >/dev/null && break
  sleep 0.1
done
curl -sf "http://127.0.0.1:${PORT}/health" >/dev/null

"${BIN_DIR}/luna-community-daemon" --smoke --url "http://127.0.0.1:${PORT}" --password "${TEST_PW}" | python3 -c '
import json, sys
d = json.load(sys.stdin)
assert d["ok"] is True and d["original"] and d["translation"] and d["receivedAudioChunks"] > 0, d
print("daemon --smoke OK:", d["provider"], d["sourceLanguage"], "->", d["targetLanguage"], "chunks=", d["receivedAudioChunks"])
'

SOCK="${TMPDIR_WORK}/daemon.sock"
"${BIN_DIR}/luna-community-daemon" --socket "${SOCK}" serve --fake-audio >"${TMPDIR_WORK}/daemon.log" 2>&1 &
DAEMON_PID=$!
for _ in $(seq 1 40); do
  [[ -S "${SOCK}" ]] && break
  sleep 0.1
done
test "$(stat -c '%a' "${SOCK}")" = "600"

# Security regression check (P0-1): embedded URL credentials rejected and NEVER echoed in status.
TEST_SCHEME="https://"
TEST_USER="demoUser"
TEST_CRED="secretpass"
BAD_URL="${TEST_SCHEME}${TEST_USER}:${TEST_CRED}@example.com"
"${BIN_DIR}/luna-community-daemon" --socket "${SOCK}" connect --url "${BAD_URL}" --password "x" | python3 -c '
import sys
txt = sys.stdin.read()
assert "secretpass" not in txt, f"Credential leaked in connect reply: {txt}"
' || true
"${BIN_DIR}/luna-community-daemon" --socket "${SOCK}" status | python3 -c '
import sys
txt = sys.stdin.read()
assert "secretpass" not in txt, f"Credential leaked in status: {txt}"
print("Security P0-1 regression OK: embedded URL credentials not stored")
'

# Security regression check (P0-4): refuse to overwrite an existing non-socket file.
SENTINEL="${TMPDIR_WORK}/sentinel.sock"
echo "KEEP" > "${SENTINEL}"
if "${BIN_DIR}/luna-community-daemon" --socket "${SENTINEL}" serve --fake-audio >/dev/null 2>&1; then
  echo "ERROR: daemon must refuse to overwrite non-socket file!" >&2
  exit 1
fi
test "$(cat "${SENTINEL}")" = "KEEP"
echo "Security P0-4 regression OK: existing non-socket file preserved"

# Privacy regression check (P0-2): fail closed for system capture when pactl is unavailable.
if env PATH="/nonexistent" "${BIN_DIR}/luna-audio-helper" capture --source system --seconds 0.2 --out "${TMPDIR_WORK}/sys-nope.wav" >/dev/null 2>&1; then
  echo "ERROR: capture --source system must fail closed without pactl!" >&2
  exit 1
fi
echo "Privacy P0-2 regression OK: system capture fails closed without pactl"

# Helper start rejection propagation check: real-audio daemon under empty PATH must NOT hang in streaming.
FAIL_SOCK="${TMPDIR_WORK}/failprop.sock"
env PATH="/nonexistent" "${BIN_DIR}/luna-community-daemon" --socket "${FAIL_SOCK}" serve >"${TMPDIR_WORK}/failprop.log" 2>&1 &
FAIL_DAEMON_PID=$!
for _ in $(seq 1 40); do
  [[ -S "${FAIL_SOCK}" ]] && break
  sleep 0.1
done
test -S "${FAIL_SOCK}"
printf '%s\n' "${TEST_PW}" | "${BIN_DIR}/luna-community-daemon" --socket "${FAIL_SOCK}" connect --url "http://127.0.0.1:${PORT}" --password-stdin >/dev/null
"${BIN_DIR}/luna-community-daemon" --socket "${FAIL_SOCK}" configure --provider demo --audio-source system >/dev/null
"${BIN_DIR}/luna-community-daemon" --socket "${FAIL_SOCK}" start >/dev/null || true
python3 - "${BIN_DIR}/luna-community-daemon" "${FAIL_SOCK}" <<'PY'
import json, subprocess, sys, time
bin_path, sock = sys.argv[1], sys.argv[2]
deadline = time.time() + 3.0
last = None
while time.time() < deadline:
    out = subprocess.check_output([bin_path, "--socket", sock, "status"], text=True)
    d = json.loads(out)
    last = d
    state = d.get("state") or {}
    phase = state.get("phase")
    err = (state.get("error") or "").lower()
    if phase == "ready" and ("pactl" in err or "start rejected" in err):
        print(f"Helper start rejection propagation OK: phase={phase} error={state.get('error')!r}")
        sys.exit(0)
    time.sleep(0.1)
raise AssertionError(f"daemon did not propagate helper start rejection: {last}")
PY
kill "${FAIL_DAEMON_PID}" 2>/dev/null || true
wait "${FAIL_DAEMON_PID}" 2>/dev/null || true
FAIL_DAEMON_PID=""

printf '%s\n' "${TEST_PW}" | "${BIN_DIR}/luna-community-daemon" --socket "${SOCK}" connect --url "http://127.0.0.1:${PORT}" --password-stdin >/dev/null
"${BIN_DIR}/luna-community-daemon" --socket "${SOCK}" configure --provider demo --audio-source mic --input-wav "${ROOT}/solutions/classroom/sample-zh.wav" >/dev/null
"${BIN_DIR}/luna-community-daemon" --socket "${SOCK}" mute --on >/dev/null
"${BIN_DIR}/luna-community-daemon" --socket "${SOCK}" start >/dev/null
"${BIN_DIR}/luna-community-daemon" --socket "${SOCK}" watch --until-finished | tee "${TMPDIR_WORK}/watch.log"
grep -q "\[ORIGINAL\]" "${TMPDIR_WORK}/watch.log"
grep -q "\[TRANSLATION\]" "${TMPDIR_WORK}/watch.log"
grep -q "\[DONE\]" "${TMPDIR_WORK}/watch.log"
"${BIN_DIR}/luna-community-daemon" --socket "${SOCK}" disconnect >/dev/null
echo "daemon CLI WAV E2E OK"

echo "=== [6/7] Run GTK4 GUI + floating subtitle overlay self-check ==="
xvfb-run -a env GDK_BACKEND=x11 GSK_RENDERER=cairo NO_AT_BRIDGE=1 "${BIN_DIR}/luna-community-linux" --self-check 2>"${TMPDIR_WORK}/gtk.stderr" | tee "${TMPDIR_WORK}/gtk.stdout" | python3 -c '
import json, sys
lines = [l.strip() for l in sys.stdin if l.strip().startswith("{")]
assert lines, "no JSON output from luna-community-linux --self-check"
d = json.loads(lines[-1])
assert d["ok"] is True and d["overlayVisible"] is True and d["mainWidth"] > 0 and d["mainHeight"] > 0, d
print("GTK4 --self-check OK:", d)
'

echo "=== [7/7] Build tarball + decoupled .deb packages and verify dependencies ==="
OUT_DIR="${TMPDIR_WORK}/dist" bash "${ROOT}/linux/packaging/build-tarball.sh" "v0.0.0-test" "$(uname -m)"
OUT_DIR="${TMPDIR_WORK}/dist" bash "${ROOT}/linux/packaging/build-deb.sh" "0.0.0~test"
DAEMON_DEB="$(ls "${TMPDIR_WORK}"/dist/luna-translator-community-daemon_*.deb)"
GTK_DEB="$(ls "${TMPDIR_WORK}"/dist/luna-translator-community-gtk_*.deb)"
DAEMON_DEPS="$(dpkg-deb -f "${DAEMON_DEB}" Depends)"
GTK_DEPS="$(dpkg-deb -f "${GTK_DEB}" Depends)"
echo "daemon.deb Depends: ${DAEMON_DEPS}"
echo "gtk.deb Depends: ${GTK_DEPS}"
if echo "${DAEMON_DEPS}" | grep -iE 'gtk|wayland|x11'; then
  echo "ERROR: daemon .deb must NOT depend on GTK/Wayland/X11!" >&2
  exit 1
fi
echo "${GTK_DEPS}" | grep -q "luna-translator-community-daemon"
echo "${GTK_DEPS}" | grep -q "libgtk-4-1"
echo "=== ALL LINUX COMMUNITY CHECKS PASSED ==="
