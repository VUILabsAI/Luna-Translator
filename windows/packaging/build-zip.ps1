param(
    [string]$Tag = "v0.1.0-dev",
    [string]$Arch = "x86_64",
    [string]$OutDir = ""
)

$ErrorActionPreference = "Stop"

if ($Tag -notmatch '^[A-Za-z0-9._-]+$') {
    throw "Invalid -Tag '$Tag': must match ^[A-Za-z0-9._-]+$"
}
if ($Arch -notmatch '^[A-Za-z0-9._-]+$') {
    throw "Invalid -Arch '$Arch': must match ^[A-Za-z0-9._-]+$"
}

$Root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot "..\..")).Path
$BinDir = Join-Path $Root "windows\target\release"
if ([string]::IsNullOrWhiteSpace($OutDir)) {
    $OutDir = Join-Path $Root "windows\dist"
}
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

foreach ($bin in @("luna-audio-helper.exe", "luna-community-daemon.exe", "luna-community-windows.exe")) {
    $p = Join-Path $BinDir $bin
    if (-not (Test-Path -LiteralPath $p)) {
        throw "Missing release binary: $p (run cargo build --manifest-path windows/Cargo.toml --release --workspace first)"
    }
}

$CommonDocs = @(
    @{ Src = (Join-Path $Root "LICENSE"); Dst = "LICENSE"; Required = $true },
    @{ Src = (Join-Path $Root "NOTICE"); Dst = "NOTICE"; Required = $true },
    @{ Src = (Join-Path $Root "windows\THIRD_PARTY_NOTICES.md"); Dst = "THIRD_PARTY_NOTICES.md"; Required = $true },
    @{ Src = (Join-Path $Root "windows\THIRD_PARTY_LICENSES.txt"); Dst = "THIRD_PARTY_LICENSES.txt"; Required = $true },
    @{ Src = (Join-Path $Root "windows\README.md"); Dst = "README.md"; Required = $true },
    @{ Src = (Join-Path $Root "windows\README.en.md"); Dst = "README.en.md"; Required = $true }
)
foreach ($doc in $CommonDocs) {
    if ($doc.Required -and -not (Test-Path -LiteralPath $doc.Src)) {
        throw "Missing required package document: $($doc.Src)"
    }
}

$StageBase = Join-Path ([System.IO.Path]::GetTempPath()) ("luna-win-pkg-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $StageBase | Out-Null

try {
    # 1. Headless package (zero GUI binary)
    $HeadlessName = "Luna-Translator-Community-Windows-$Tag-$Arch-headless"
    $HeadlessStage = Join-Path $StageBase $HeadlessName
    New-Item -ItemType Directory -Force -Path $HeadlessStage | Out-Null
    Copy-Item -LiteralPath (Join-Path $BinDir "luna-audio-helper.exe") -Destination $HeadlessStage
    Copy-Item -LiteralPath (Join-Path $BinDir "luna-community-daemon.exe") -Destination $HeadlessStage
    foreach ($doc in $CommonDocs) {
        Copy-Item -LiteralPath $doc.Src -Destination (Join-Path $HeadlessStage $doc.Dst)
    }
    $HeadlessZip = Join-Path $OutDir "$HeadlessName.zip"
    $HeadlessTmp = Join-Path $OutDir "$HeadlessName.staging.zip"
    if (Test-Path -LiteralPath $HeadlessTmp) { Remove-Item -LiteralPath $HeadlessTmp -Force }
    Compress-Archive -Path (Join-Path $HeadlessStage "*") -DestinationPath $HeadlessTmp
    Move-Item -LiteralPath $HeadlessTmp -Destination $HeadlessZip -Force
    Write-Output $HeadlessZip

    # 2. Full desktop package (headless daemon + audio helper + Win32/Direct2D GUI)
    $FullName = "Luna-Translator-Community-Windows-$Tag-$Arch"
    $FullStage = Join-Path $StageBase $FullName
    New-Item -ItemType Directory -Force -Path $FullStage | Out-Null
    Copy-Item -LiteralPath (Join-Path $BinDir "luna-audio-helper.exe") -Destination $FullStage
    Copy-Item -LiteralPath (Join-Path $BinDir "luna-community-daemon.exe") -Destination $FullStage
    Copy-Item -LiteralPath (Join-Path $BinDir "luna-community-windows.exe") -Destination $FullStage
    foreach ($doc in $CommonDocs) {
        Copy-Item -LiteralPath $doc.Src -Destination (Join-Path $FullStage $doc.Dst)
    }
    $Launcher = @"
@echo off
start "" /B "%~dp0luna-community-daemon.exe" serve
"@
    Set-Content -LiteralPath (Join-Path $FullStage "start-daemon.cmd") -Value $Launcher -Encoding ASCII
    $FullZip = Join-Path $OutDir "$FullName.zip"
    $FullTmp = Join-Path $OutDir "$FullName.staging.zip"
    if (Test-Path -LiteralPath $FullTmp) { Remove-Item -LiteralPath $FullTmp -Force }
    Compress-Archive -Path (Join-Path $FullStage "*") -DestinationPath $FullTmp
    Move-Item -LiteralPath $FullTmp -Destination $FullZip -Force
    Write-Output $FullZip
}
finally {
    if (Test-Path -LiteralPath $StageBase) {
        Remove-Item -LiteralPath $StageBase -Recurse -Force -ErrorAction SilentlyContinue
    }
}
