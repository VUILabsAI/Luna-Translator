param(
    [int]$Port = $(if ($env:LUNA_WINDOWS_TEST_PORT) { [int]$env:LUNA_WINDOWS_TEST_PORT } else { 18088 }),
    [string]$Password = $(if ($env:LUNA_WINDOWS_TEST_PASSWORD) { $env:LUNA_WINDOWS_TEST_PASSWORD } else { "windows-smoke-secret-123456" }),
    [string]$TestBackendExe = $(if ($env:LUNA_WINDOWS_TEST_BACKEND) { $env:LUNA_WINDOWS_TEST_BACKEND } else { "" })
)

$ErrorActionPreference = "Stop"
$Utf8NoBom = New-Object System.Text.UTF8Encoding($false)
[Console]::OutputEncoding = $Utf8NoBom
[Console]::InputEncoding = $Utf8NoBom
$OutputEncoding = $Utf8NoBom

# Ensure Cargo is on PATH when running over SSH / non-login shells.
$CargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if ((Test-Path $CargoBin) -and ($env:PATH -notlike "*$CargoBin*")) {
    $env:PATH = "$CargoBin;$env:PATH"
}
$GoLocalBin = Join-Path $env:USERPROFILE "go-sdk\go\bin"
if ((Test-Path $GoLocalBin) -and ($env:PATH -notlike "*$GoLocalBin*")) {
    $env:PATH = "$GoLocalBin;$env:PATH"
}

$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$Manifest = Join-Path $Root "windows\Cargo.toml"
$BinDir = Join-Path $Root "windows\target\release"
$TmpWork = Join-Path ([System.IO.Path]::GetTempPath()) ("luna-win-check-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $TmpWork | Out-Null

$BackendProc = $null
$DaemonProc = $null

function Invoke-Cleanup {
    if ($script:DaemonProc -and -not $script:DaemonProc.HasExited) {
        Stop-Process -Id $script:DaemonProc.Id -Force -ErrorAction SilentlyContinue
        $script:DaemonProc.WaitForExit(3000) | Out-Null
    }
    if ($script:BackendProc -and -not $script:BackendProc.HasExited) {
        Stop-Process -Id $script:BackendProc.Id -Force -ErrorAction SilentlyContinue
        $script:BackendProc.WaitForExit(3000) | Out-Null
    }
    if (Test-Path $TmpWork) {
        Remove-Item $TmpWork -Recurse -Force -ErrorAction SilentlyContinue
    }
}

try {
    Write-Output "=== [1/7] Workspace unit tests (luna-win-core + workspace) ==="
    cargo test --manifest-path $Manifest --workspace
    if ($LASTEXITCODE -ne 0) { throw "cargo test failed with exit $LASTEXITCODE" }

    Write-Output "=== [2/7] Build release binaries ==="
    cargo build --manifest-path $Manifest --release --workspace
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed with exit $LASTEXITCODE" }

    Write-Output "=== [3/7] Verify zero GUI DLL imports on headless binaries ==="
    $PeParser = @'
import struct, sys

def list_imports(path):
    data = open(path, "rb").read()
    pe_off = struct.unpack_from("<I", data, 0x3C)[0]
    assert data[pe_off:pe_off+4] == b"PE\x00\x00"
    num_sec = struct.unpack_from("<H", data, pe_off + 6)[0]
    opt_size = struct.unpack_from("<H", data, pe_off + 20)[0]
    opt_off = pe_off + 24
    magic = struct.unpack_from("<H", data, opt_off)[0]
    dd_off = opt_off + (112 if magic == 0x20B else 96)
    imp_rva, imp_size = struct.unpack_from("<II", data, dd_off + 8)
    if imp_rva == 0:
        return []
    sec_off = opt_off + opt_size
    sections = []
    for i in range(num_sec):
        s = sec_off + i * 40
        vsize, vaddr, rsize, rptr = struct.unpack_from("<IIII", data, s + 8)
        sections.append((vaddr, max(vsize, rsize), rptr))
    def rva_to_off(rva):
        for va, sz, rp in sections:
            if va <= rva < va + sz:
                return rp + (rva - va)
        raise ValueError(f"RVA 0x{rva:x} not mapped")
    off = rva_to_off(imp_rva)
    dlls = []
    while True:
        ilt, ts, fwd, name_rva, iat = struct.unpack_from("<IIIII", data, off)
        if name_rva == 0:
            break
        noff = rva_to_off(name_rva)
        end = data.index(b"\x00", noff)
        dlls.append(data[noff:end].decode("ascii", "ignore").lower())
        off += 20
    return dlls

banned = {"user32.dll", "gdi32.dll", "d2d1.dll", "dwrite.dll", "dwmapi.dll", "comctl32.dll"}
path = sys.argv[1]
dlls = list_imports(path)
print(f"--- imports {path} ---")
print(", ".join(sorted(set(dlls))))
bad = sorted(set(dlls) & banned)
if bad:
    raise SystemExit(f"ERROR: {path} must NOT import GUI DLLs: {bad}")
'@
    $ParserFile = Join-Path $TmpWork "pe_imports.py"
    Set-Content -Path $ParserFile -Value $PeParser -Encoding ASCII
    foreach ($bin in @("luna-audio-helper.exe", "luna-community-daemon.exe")) {
        python $ParserFile (Join-Path $BinDir $bin)
        if ($LASTEXITCODE -ne 0) { throw "PE import decoupling check failed for $bin" }
    }

    Write-Output "=== [4/7] Test luna-audio-helper.exe (list-devices, capture, selftest-echo) ==="
    $HelperExe = Join-Path $BinDir "luna-audio-helper.exe"
    $DevJson = & $HelperExe list-devices
    if ($LASTEXITCODE -ne 0) { throw "list-devices failed" }
    $Devs = $DevJson | ConvertFrom-Json
    $HasRealOutput = ($Devs.outputs.Count -gt 0)
    Write-Output ("list-devices backend=" + $Devs.audioBackend + " inputs=" + $Devs.inputs.Count + " outputs=" + $Devs.outputs.Count)

    $CapWav = Join-Path $TmpWork "cap-sample.wav"
    $CapJson = & $HelperExe capture --source mic --seconds 0.6 --out $CapWav --input-wav (Join-Path $Root "solutions\classroom\sample-zh.wav")
    if ($LASTEXITCODE -ne 0) { throw "capture --input-wav failed: $CapJson" }
    $CapObj = $CapJson | ConvertFrom-Json
    if (-not $CapObj.ok -or $CapObj.pcmBytes -le 0 -or $CapObj.frames -le 0) { throw "unexpected capture output: $CapJson" }
    Write-Output ("capture WAV OK: " + $CapObj.pcmBytes + " bytes, " + $CapObj.frames + " frames")

    $SessionId = [System.Diagnostics.Process]::GetCurrentProcess().SessionId
    if ($HasRealOutput -and $SessionId -gt 0) {
        $SysCapWav = Join-Path $TmpWork "cap-real-sys.wav"
        $SysCapJson = & $HelperExe capture --source system --seconds 0.6 --out $SysCapWav
        if ($LASTEXITCODE -ne 0) { throw "real WASAPI system capture failed: $SysCapJson" }
        Write-Output ("real WASAPI system capture OK: " + $SysCapJson)

        $EchoJson = & $HelperExe selftest-echo --seconds 1.6
        if ($LASTEXITCODE -ne 0) { throw "real selftest-echo FAILED: $EchoJson" }
        $EchoObj = $EchoJson | ConvertFrom-Json
        if (-not $EchoObj.pass) { throw "selftest-echo pass=false: $EchoJson" }
        Write-Output ("selftest-echo PASS: " + $EchoJson)
    } elseif ($HasRealOutput) {
        # Non-interactive Session 0 (e.g. OpenSSH without logged-in desktop): AudioSrv mutes Session 0 render/loopback.
        $SysCapWav = Join-Path $TmpWork "cap-real-sys.wav"
        $SysCapJson = & $HelperExe capture --source system --seconds 0.6 --out $SysCapWav
        if ($LASTEXITCODE -ne 0) { throw "real WASAPI system capture activation failed in Session 0: $SysCapJson" }
        Write-Output ("real WASAPI process-loopback activation OK (Session 0): " + $SysCapJson)
        $EchoJson = & $HelperExe selftest-echo --fake
        if ($LASTEXITCODE -ne 0) { throw "fake selftest-echo failed: $EchoJson" }
        Write-Output ("selftest-echo (Session 0 audio muted by Windows; fake check) PASS: " + $EchoJson)
    } else {
        Write-Output "No physical audio output endpoint detected; running fake selftest-echo check"
        $EchoJson = & $HelperExe selftest-echo --fake
        if ($LASTEXITCODE -ne 0) { throw "fake selftest-echo failed: $EchoJson" }
        Write-Output ("selftest-echo (fake) PASS: " + $EchoJson)
    }

    Write-Output "=== [5/7] Start Go community backend (DEMO_MODE=true) on 127.0.0.1:$Port and run --smoke + daemon CLI ==="
    $BackendExe = $TestBackendExe
    if ([string]::IsNullOrWhiteSpace($BackendExe) -or -not (Test-Path $BackendExe)) {
        if (-not (Get-Command go -ErrorAction SilentlyContinue)) {
            throw "go.exe not found and -TestBackendExe not provided"
        }
        $SrvDir = Join-Path $TmpWork "test-srv"
        New-Item -ItemType Directory -Force -Path $SrvDir | Out-Null
        Copy-Item (Join-Path $Root "backend\go.sum") (Join-Path $SrvDir "go.sum")
        $BackendRootFwd = (Join-Path $Root "backend").Replace("\", "/")
        $GoMod = @"
module luna-win-test-srv

go 1.26.11

require simultrans v0.0.0

require (
	github.com/gorilla/websocket v1.5.4-0.20240701034025-d67f41855da4 // indirect
	golang.org/x/net v0.63.0 // indirect
)

replace simultrans => $BackendRootFwd
"@
        $MainGo = @'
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
'@
        Set-Content -Path (Join-Path $SrvDir "go.mod") -Value $GoMod -Encoding ASCII
        Set-Content -Path (Join-Path $SrvDir "main.go") -Value $MainGo -Encoding ASCII
        $BackendExe = Join-Path $TmpWork "luna-backend.exe"
        Push-Location $SrvDir
        try {
            go build -o $BackendExe .
            if ($LASTEXITCODE -ne 0) { throw "go build test backend failed" }
        } finally {
            Pop-Location
        }
    }

    $DataDir = Join-Path $TmpWork "backend-data"
    New-Item -ItemType Directory -Force -Path $DataDir | Out-Null
    $env:DATA_DIR = $DataDir
    $env:TEST_LISTEN_ADDR = "127.0.0.1:$Port"
    $env:DEMO_MODE = "true"
    $env:ADMIN_PASSWORD = $Password
    $BackendProc = Start-Process -FilePath $BackendExe -PassThru -NoNewWindow -RedirectStandardOutput (Join-Path $TmpWork "backend.out.log") -RedirectStandardError (Join-Path $TmpWork "backend.err.log")

    $Healthy = $false
    for ($i = 0; $i -lt 50; $i++) {
        try {
            $resp = Invoke-WebRequest -Uri "http://127.0.0.1:$Port/health" -UseBasicParsing -TimeoutSec 2
            if ($resp.StatusCode -eq 200) { $Healthy = $true; break }
        } catch {
            Start-Sleep -Milliseconds 100
        }
    }
    if (-not $Healthy) {
        $errLog = if (Test-Path (Join-Path $TmpWork "backend.err.log")) { Get-Content (Join-Path $TmpWork "backend.err.log") -Raw } else { "" }
        throw "Go test backend did not become healthy on 127.0.0.1:$Port. $errLog"
    }

    $DaemonExe = Join-Path $BinDir "luna-community-daemon.exe"
    $SmokeOut = & $DaemonExe --smoke --url "http://127.0.0.1:$Port" --password $Password
    if ($LASTEXITCODE -ne 0) { throw "daemon --smoke failed: $SmokeOut" }
    $SmokeObj = $SmokeOut | ConvertFrom-Json
    if (-not $SmokeObj.ok -or -not $SmokeObj.original -or -not $SmokeObj.translation -or $SmokeObj.receivedAudioChunks -le 0) {
        throw "unexpected smoke result: $SmokeOut"
    }
    Write-Output ("daemon --smoke OK: " + $SmokeObj.provider + " " + $SmokeObj.sourceLanguage + " -> " + $SmokeObj.targetLanguage + " chunks=" + $SmokeObj.receivedAudioChunks)

    $PipeName = "\\.\pipe\luna-win-check-" + [guid]::NewGuid().ToString("N")
    $DaemonProc = Start-Process -FilePath $DaemonExe -ArgumentList @("--pipe", $PipeName, "serve", "--fake-audio") -PassThru -NoNewWindow -RedirectStandardError (Join-Path $TmpWork "daemon.err.log")
    Start-Sleep -Milliseconds 400
    if ($DaemonProc.HasExited) {
        throw ("daemon exited prematurely: " + (Get-Content (Join-Path $TmpWork "daemon.err.log") -Raw))
    }

    # Security regression P0-1: reject embedded URL credentials and never echo them in status.
    $TestScheme = "https://"
    $TestUser = "demoUser"
    $TestCred = "secretpass"
    $BadUrl = "$TestScheme$TestUser`:$TestCred@example.com"
    $BadReply = (& $DaemonExe --pipe $PipeName connect --url $BadUrl --password "x" | Out-String)
    if ($BadReply -match "secretpass") { throw "SECURITY: credential leaked in connect reply!" }
    $StReply = (& $DaemonExe --pipe $PipeName status | Out-String)
    if ($StReply -match "secretpass") { throw "SECURITY: credential leaked in status!" }
    Write-Output "Security P0-1 regression OK: embedded URL credentials not stored"

    # Codex regression: Unicode pipe name must not panic (no UTF-8 byte boundary slice crash).
    $UnicodePipeErr = & { $ErrorActionPreference = "Continue"; (& $DaemonExe --pipe "12345678$([char]0x754C)abc" status 2>&1 | Out-String) }
    $UnicodeRc = $LASTEXITCODE
    if ($UnicodeRc -eq 101 -or $UnicodePipeErr -match "panicked") {
        throw "Unicode pipe name panicked: $UnicodePipeErr"
    }
    if ($UnicodeRc -eq 0) { throw "Unicode invalid pipe name must be rejected" }
    Write-Output "Unicode pipe validation regression OK: rejected cleanly without panic"

    # Codex regression: ADMIN_PASSWORD must NOT appear in --help output.
    $OldAdminPw = $env:ADMIN_PASSWORD
    try {
        $env:ADMIN_PASSWORD = "qa-help-canary-secret"
        $HelpTop = & { $ErrorActionPreference = "Continue"; (& $DaemonExe --help 2>&1 | Out-String) }
        $HelpConn = & { $ErrorActionPreference = "Continue"; (& $DaemonExe connect --help 2>&1 | Out-String) }
        if ($HelpTop -match "qa-help-canary-secret" -or $HelpConn -match "qa-help-canary-secret") {
            throw "SECURITY: ADMIN_PASSWORD leaked in --help output!"
        }
    } finally {
        $env:ADMIN_PASSWORD = $OldAdminPw
    }
    Write-Output "Security --help env redaction regression OK"

    # Codex regression: helper must reject flag-like --input-wav values instead of silently opening mic.
    $FlagWavOut = & { $ErrorActionPreference = "Continue"; (& $HelperExe capture --source mic --seconds 0.2 --out (Join-Path $TmpWork "flag.wav") --input-wav --qa-missing.wav 2>&1 | Out-String) }
    if ($LASTEXITCODE -eq 0) { throw "Helper must reject missing/invalid --input-wav --qa-missing.wav!" }
    Write-Output "Helper strict --input-wav flag regression OK"

    # Codex regression: daemon configure must reject invalid audioSource (never silently keep microphone).
    $BadSrcOut = & { $ErrorActionPreference = "Continue"; (& $DaemonExe --pipe $PipeName configure --audio-source bogus 2>&1 | Out-String) }
    if ($LASTEXITCODE -eq 0) { throw "Daemon configure must reject invalid audioSource: $BadSrcOut" }
    Write-Output "Daemon configure invalid audioSource regression OK"

    # Codex regression: synchronous clearPlayback ack resets queuedMs immediately while preserving post-clear PCM.
    $ClearTestPy = @'
import ctypes, json, struct, subprocess, sys, time, uuid
from ctypes import wintypes

helper = sys.argv[1]
pipe = r"\\.\pipe\luna-clear-" + uuid.uuid4().hex
k32 = ctypes.WinDLL("kernel32", use_last_error=True)
k32.CreateNamedPipeW.restype = wintypes.HANDLE
h = k32.CreateNamedPipeW(pipe, 3, 0, 1, 65536, 65536, 0, None)
if h in (-1, wintypes.HANDLE(-1).value):
    raise SystemExit(f"CreateNamedPipeW failed {ctypes.get_last_error()}")
p = subprocess.Popen([helper, "--pipe", pipe, "--fake"], stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
try:
    if not k32.ConnectNamedPipe(h, None):
        err = ctypes.get_last_error()
        if err != 535: # ERROR_PIPE_CONNECTED
            raise SystemExit(f"ConnectNamedPipe failed {err}")
    def send_frame(t, payload):
        hdr = struct.pack(">IB", len(payload), t)
        buf = hdr + payload
        wr = wintypes.DWORD(0)
        if not k32.WriteFile(h, buf, len(buf), ctypes.byref(wr), None):
            raise SystemExit(f"WriteFile failed {ctypes.get_last_error()}")
    def read_exact(n):
        out = bytearray()
        while len(out) < n:
            chunk = ctypes.create_string_buffer(n - len(out))
            rd = wintypes.DWORD(0)
            if not k32.ReadFile(h, chunk, n - len(out), ctypes.byref(rd), None) or rd.value == 0:
                raise SystemExit("ReadFile EOF")
            out.extend(chunk.raw[:rd.value])
        return bytes(out)
    def recv_json_for_id(want_id):
        while True:
            n, t = struct.unpack(">IB", read_exact(5))
            body = read_exact(n)
            if t == 1:
                ev = json.loads(body.decode("utf-8"))
                if ev.get("id") == want_id:
                    return ev
    def recv_ready():
        while True:
            n, t = struct.unpack(">IB", read_exact(5))
            body = read_exact(n)
            if t == 1:
                ev = json.loads(body.decode("utf-8"))
                if ev.get("event") == "ready":
                    return ev
    ready = recv_ready()
    assert "echoCancellation" not in ready.get("capabilities", []), ready
    send_frame(1, json.dumps({"cmd": "play", "sampleRate": 24000, "id": 1}).encode())
    assert recv_json_for_id(1)["ok"] is True
    send_frame(3, b"\x00" * 60000) # 1250 ms of 24kHz PCM16
    send_frame(1, json.dumps({"cmd": "clearPlayback", "id": 2}).encode())
    clr = recv_json_for_id(2)
    assert clr["ok"] is True, clr
    send_frame(3, b"\x00" * 14400) # 300 ms post-clear PCM16
    send_frame(1, json.dumps({"cmd": "ping", "id": 3}).encode())
    ping = recv_json_for_id(3)
    qms = ping["result"]["queuedMs"]
    assert qms <= 350, f"expected pre-clear 1250ms drained immediately, got queuedMs={qms}"
    assert qms > 0, f"expected post-clear PCM preserved, got queuedMs={qms}"
    print(f"Helper clearPlayback sync drain + post-clear preserve OK: queuedMs={qms}")
finally:
    k32.CloseHandle(h)
    p.terminate()
    try: p.wait(timeout=3)
    except subprocess.TimeoutExpired: p.kill()
'@
    $ClearFile = Join-Path $TmpWork "clear_test.py"
    Set-Content -Path $ClearFile -Value $ClearTestPy -Encoding ASCII
    python $ClearFile $HelperExe
    if ($LASTEXITCODE -ne 0) { throw "Helper clearPlayback regression failed" }

    # Security regression 2a: refuse regular file path instead of Named Pipe.
    $Sentinel = Join-Path $TmpWork "sentinel.txt"
    Set-Content -Path $Sentinel -Value "KEEP" -NoNewline
    $BadServe = Start-Process -FilePath $DaemonExe -ArgumentList @("--pipe", $Sentinel, "serve", "--fake-audio") -PassThru -Wait -NoNewWindow -RedirectStandardError (Join-Path $TmpWork "badserve.err.log")
    if ($BadServe.ExitCode -eq 0) { throw "SECURITY: daemon must refuse non-pipe file path!" }
    if ((Get-Content $Sentinel -Raw) -ne "KEEP") { throw "SECURITY: sentinel file modified!" }
    Write-Output "Security Pipe-Path regression OK: non-pipe file preserved"

    # Security regression 2b: refuse second daemon hijacking active Named Pipe (first_pipe_instance).
    $DupServe = Start-Process -FilePath $DaemonExe -ArgumentList @("--pipe", $PipeName, "serve", "--fake-audio") -PassThru -Wait -NoNewWindow -RedirectStandardError (Join-Path $TmpWork "dupserve.err.log")
    if ($DupServe.ExitCode -eq 0) { throw "SECURITY: duplicate daemon must be refused by first_pipe_instance!" }
    Write-Output "Security First-Pipe-Instance regression OK: duplicate owner rejected"

    # Security regression 2c: verify Named Pipe DACL excludes Everyone / Users / Authenticated Users.
    $AclCheckPy = @'
import ctypes, sys
from ctypes import wintypes

pipe_name = sys.argv[1]
kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
advapi32 = ctypes.WinDLL("advapi32", use_last_error=True)
# Open pipe with READ_CONTROL (0x20000)
h = kernel32.CreateFileW(pipe_name, 0x00020000, 0, None, 3, 0, None)
if h == wintypes.HANDLE(-1).value or h == -1:
    raise SystemExit(f"CreateFileW(READ_CONTROL) failed err={ctypes.get_last_error()}")
try:
    p_dacl = ctypes.c_void_p()
    p_sd = ctypes.c_void_p()
    res = advapi32.GetSecurityInfo(h, 6, 4, None, None, ctypes.byref(p_dacl), None, ctypes.byref(p_sd))
    if res != 0:
        raise SystemExit(f"GetSecurityInfo failed res={res}")
    sddl_ptr = wintypes.LPWSTR()
    sddl_len = wintypes.ULONG()
    ok = advapi32.ConvertSecurityDescriptorToStringSecurityDescriptorW(p_sd, 1, 4, ctypes.byref(sddl_ptr), ctypes.byref(sddl_len))
    if not ok:
        raise SystemExit(f"ConvertSDToStringSD failed err={ctypes.get_last_error()}")
    sddl = sddl_ptr.value
    kernel32.LocalFree(sddl_ptr)
    kernel32.LocalFree(p_sd)
    print(f"pipe DACL SDDL: {sddl}")
    for forbidden in (";;;WD)", ";;;BU)", ";;;AU)", ";;;AN)"):
        if forbidden in sddl:
            raise SystemExit(f"SECURITY: overly permissive ACE {forbidden} in {sddl}")
finally:
    kernel32.CloseHandle(h)
'@
    $AclFile = Join-Path $TmpWork "check_pipe_acl.py"
    Set-Content -Path $AclFile -Value $AclCheckPy -Encoding ASCII
    python $AclFile $PipeName
    if ($LASTEXITCODE -ne 0) { throw "Named Pipe DACL check failed" }

    # CLI WAV E2E flow.
    $ConnectOut = ($Password | & $DaemonExe --pipe $PipeName connect --url "http://127.0.0.1:$Port" --password-stdin 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0) { throw "daemon connect failed: $ConnectOut" }
    & $DaemonExe --pipe $PipeName configure --provider demo --audio-source mic --input-wav (Join-Path $Root "solutions\classroom\sample-zh.wav") | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "daemon configure failed" }
    & $DaemonExe --pipe $PipeName mute --on | Out-Null
    & $DaemonExe --pipe $PipeName start | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "daemon start failed" }
    $WatchOut = (& $DaemonExe --pipe $PipeName watch --until-finished | Out-String)
    Write-Output $WatchOut
    if ($LASTEXITCODE -ne 0) { throw "daemon watch failed" }
    if ($WatchOut -notmatch "\[ORIGINAL\]" -or $WatchOut -notmatch "\[TRANSLATION\]" -or $WatchOut -notmatch "\[DONE\]") {
        throw "daemon watch output missing expected markers"
    }
    & $DaemonExe --pipe $PipeName disconnect | Out-Null
    Write-Output "daemon CLI WAV E2E OK"

    Write-Output "=== [6/7] Run Win32 + Direct2D/DirectWrite GUI & floating subtitle overlay --self-check + launch check ==="
    $GuiExe = Join-Path $BinDir "luna-community-windows.exe"
    $GuiOut = & $GuiExe --self-check
    if ($LASTEXITCODE -ne 0) { throw "GUI --self-check failed: $GuiOut" }
    $GuiObj = $GuiOut | ConvertFrom-Json
    if (-not $GuiObj.ok -or -not $GuiObj.overlayVisible -or -not $GuiObj.clickThroughVerified -or $GuiObj.mainWidth -le 0 -or $GuiObj.mainHeight -le 0) {
        throw "unexpected GUI --self-check output: $GuiOut"
    }
    Write-Output ("Win32/Direct2D --self-check OK: " + $GuiOut)

    # Codex P0 regression: verify real GUI attach AND cold launch stay alive (zero Tokio reactor panic).
    $AttachErr = Join-Path $TmpWork "gui-attach.err"
    $GuiAttach = Start-Process -FilePath $GuiExe -ArgumentList @("--pipe", $PipeName) -PassThru -NoNewWindow -RedirectStandardError $AttachErr
    Start-Sleep -Milliseconds 1200
    if ($GuiAttach.HasExited) {
        throw ("GUI attach crashed on launch (exit=" + $GuiAttach.ExitCode + "): " + (Get-Content $AttachErr -Raw))
    }
    Stop-Process -Id $GuiAttach.Id -Force -ErrorAction SilentlyContinue
    $GuiAttach.WaitForExit(3000) | Out-Null

    $ColdPipe = "\\.\pipe\luna-win-cold-" + [guid]::NewGuid().ToString("N")
    $ColdErr = Join-Path $TmpWork "gui-cold.err"
    $GuiCold = Start-Process -FilePath $GuiExe -ArgumentList @("--pipe", $ColdPipe) -PassThru -NoNewWindow -RedirectStandardError $ColdErr
    Start-Sleep -Milliseconds 1500
    if ($GuiCold.HasExited) {
        throw ("GUI cold launch crashed (exit=" + $GuiCold.ExitCode + "): " + (Get-Content $ColdErr -Raw))
    }
    Stop-Process -Id $GuiCold.Id -Force -ErrorAction SilentlyContinue
    $GuiCold.WaitForExit(3000) | Out-Null
    # Clean up any daemon auto-spawned for ColdPipe.
    Get-CimInstance Win32_Process -Filter "Name='luna-community-daemon.exe'" | Where-Object { $_.CommandLine -like "*$ColdPipe*" } | ForEach-Object {
        Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue
    }
    Write-Output "GUI attach + cold launch OK (no Tokio reactor panic)"

    Write-Output "=== [7/7] Build decoupled headless + full ZIP packages and verify contents ==="
    $DistDir = Join-Path $TmpWork "dist"
    & (Join-Path $Root "windows\packaging\build-zip.ps1") -Tag "v0.0.0-test" -Arch "x86_64" -OutDir $DistDir | Out-Null
    $HeadlessZip = Join-Path $DistDir "Luna-Translator-Community-Windows-v0.0.0-test-x86_64-headless.zip"
    $FullZip = Join-Path $DistDir "Luna-Translator-Community-Windows-v0.0.0-test-x86_64.zip"
    if (-not (Test-Path $HeadlessZip) -or -not (Test-Path $FullZip)) {
        throw "Expected ZIP archives missing under $DistDir"
    }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $HZ = [System.IO.Compression.ZipFile]::OpenRead($HeadlessZip)
    $HNames = $HZ.Entries | ForEach-Object { $_.Name }
    $HZ.Dispose()
    if ($HNames -contains "luna-community-windows.exe") {
        throw "Headless ZIP must NOT contain luna-community-windows.exe!"
    }
    foreach ($req in @("luna-audio-helper.exe", "luna-community-daemon.exe")) {
        if ($HNames -notcontains $req) { throw "Headless ZIP missing $req" }
    }
    $FZ = [System.IO.Compression.ZipFile]::OpenRead($FullZip)
    $FNames = $FZ.Entries | ForEach-Object { $_.Name }
    $FZ.Dispose()
    foreach ($req in @("luna-audio-helper.exe", "luna-community-daemon.exe", "luna-community-windows.exe")) {
        if ($FNames -notcontains $req) { throw "Full ZIP missing $req" }
    }
    Write-Output ("Headless ZIP verified: " + ($HNames -join ", "))
    Write-Output ("Full ZIP verified: " + ($FNames -join ", "))
    Write-Output "=== ALL WINDOWS COMMUNITY CHECKS PASSED ==="
}
finally {
    Invoke-Cleanup
}
