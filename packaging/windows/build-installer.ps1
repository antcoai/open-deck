# Build Windows Portable ZIP and (if makensis is on PATH) NSIS Setup EXE.
param(
    [string]$Version = "2.0.0",
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$RsRoot = Resolve-Path (Join-Path $PSScriptRoot "..\..")
$DistDir = Join-Path $RsRoot "dist"
$ReleaseDir = Join-Path $RsRoot "target\release"

if (-not $SkipBuild) {
    $dev = Join-Path $RsRoot "scripts\dev.ps1"
    & $dev -Task bridge
    & $dev -Task release
}

$appExe = Join-Path $ReleaseDir "opendeck.exe"
$relayExe = Join-Path $ReleaseDir "opendeck-relay.exe"
if (-not (Test-Path $appExe)) { throw "Missing $appExe" }
if (-not (Test-Path $relayExe)) { throw "Missing $relayExe" }

New-Item -ItemType Directory -Path $DistDir -Force | Out-Null

# 1) Portable ZIP
$stage = Join-Path $DistDir "portable-stage"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Path $stage -Force | Out-Null

Copy-Item $appExe (Join-Path $stage "opendeck.exe")
Copy-Item $relayExe (Join-Path $stage "opendeck-relay.exe")
Copy-Item (Join-Path $PSScriptRoot "register-file-assoc.ps1") (Join-Path $stage "register-file-assoc.ps1")

$readme = @"
OpenDeck (Rust) v$Version - Portable Windows x64
=================================================
1. Run opendeck.exe directly (requires WebView2 Runtime, built into Windows 11).
2. Optional: run PowerShell:
     .\register-file-assoc.ps1
   to associate .hpdeck and .odkit files with this executable.
3. Optional: run opendeck-relay.exe to host a local/LAN room server.
"@
[System.IO.File]::WriteAllText((Join-Path $stage "README.txt"), $readme, [System.Text.UTF8Encoding]::new($false))

$zipPath = Join-Path $DistDir "OpenDeck-win-x64-portable.zip"
if (Test-Path $zipPath) { Remove-Item $zipPath -Force }
Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zipPath -CompressionLevel Optimal
Remove-Item $stage -Recurse -Force
Write-Host ("PORTABLE_ZIP=" + $zipPath + " (" + [math]::Round((Get-Item $zipPath).Length / 1MB, 2) + " MB)")

# 2) NSIS Installer (auto-discover PATH and standard install folders)
$makensisPath = $null
$makensisCmd = Get-Command makensis -ErrorAction SilentlyContinue
if ($makensisCmd) {
    $makensisPath = $makensisCmd.Source
} else {
    foreach ($cand in @(
        "C:\Program Files (x86)\NSIS\makensis.exe",
        "C:\Program Files\NSIS\makensis.exe"
    )) {
        if (Test-Path $cand) {
            $makensisPath = $cand
            break
        }
    }
}
if ($makensisPath) {
    $nsi = Join-Path $PSScriptRoot "opendeck.nsi"
    $iconPath = Join-Path $RsRoot "crates\app\assets\opendeck.ico"
    $outExe = Join-Path $DistDir "OpenDeck-Setup-win-x64.exe"
    & $makensisPath "/INPUTCHARSET" "UTF8" "/DVERSION=$Version" "/DDIST_DIR=$ReleaseDir" "/DOUT_FILE=$outExe" "/DICON_FILE=$iconPath" $nsi
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Write-Host ("NSIS_EXE=" + $outExe + " (" + [math]::Round((Get-Item $outExe).Length / 1MB, 2) + " MB)")
} else {
    Write-Host "SKIP_NSIS=makensis not found on PATH or standard Program Files folders (portable zip built successfully)"
}
