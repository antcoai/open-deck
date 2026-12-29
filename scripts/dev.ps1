# Developer helper script for OpenDeck (Rust) on Windows 11.
# Automatically loads MSVC vcvars64.bat and Windows SDK um\x64 lib/include paths.
# Always runs cargo with -j 2 to prevent paging-file exhaustion (os error 1455).
param(
    [ValidateSet("run", "test", "build", "release", "bridge")]
    [string]$Task = "run",
    [switch]$Sandbox,
    [string[]]$ExtraArgs = @()
)

$ErrorActionPreference = "Stop"
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
$RsRoot = $RepoRoot

# Load MSVC x64 environment
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$vs = $null
if (Test-Path $vswhere) {
    $vs = & $vswhere -latest -property installationPath
}
if (-not $vs) {
    $vs = "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools"
}
$vcvars = Join-Path $vs "VC\Auxiliary\Build\vcvars64.bat"
if (-not (Test-Path $vcvars)) {
    throw "Cannot find vcvars64.bat at: $vcvars"
}
cmd /c "`"$vcvars`" >nul 2>&1 && set" | ForEach-Object {
    if ($_ -match '^([^=]+)=(.*)$') {
        [System.Environment]::SetEnvironmentVariable($matches[1], $matches[2], "Process")
    }
}

# Append Windows SDK um\x64 and um;shared if missing
$sdkRoot = "C:\Program Files (x86)\Windows Kits\10\Lib"
if (Test-Path $sdkRoot) {
    $sdk = (Get-ChildItem $sdkRoot | Where-Object { Test-Path (Join-Path $_.FullName "um\x64\kernel32.lib") } | Sort-Object Name -Descending | Select-Object -First 1).Name
    if ($sdk) {
        $umLib = "C:\Program Files (x86)\Windows Kits\10\Lib\$sdk\um\x64"
        if ($env:LIB -notlike "*$umLib*") { $env:LIB = "$umLib;$env:LIB" }
        $umInc = "C:\Program Files (x86)\Windows Kits\10\Include\$sdk\um;C:\Program Files (x86)\Windows Kits\10\Include\$sdk\shared"
        if ($env:INCLUDE -notlike "*$sdk\um*") { $env:INCLUDE = "$umInc;$env:INCLUDE" }
    }
}

if ($Sandbox) {
    $sbDir = Join-Path $RepoRoot ".sandbox-home"
    New-Item -ItemType Directory -Path $sbDir -Force | Out-Null
    $env:OPENDECK_HOME = $sbDir
    Write-Host "[dev.ps1] Using isolated OPENDECK_HOME=$sbDir"
}

Push-Location $RsRoot
try {
    $extra = @($ExtraArgs | ForEach-Object { $_ -split '\s+' } | Where-Object { $_ -ne '' })
    switch ($Task) {
        "bridge"  { & (Join-Path $RsRoot "scripts\build-bridge.ps1") }
        "build"   { cargo build -j 2 @extra }
        "release" { cargo build --release -j 2 -p opendeck -p relay @extra }
        "test"    { cargo test -j 2 --no-fail-fast @extra }
        "run"     { cargo run -j 2 -p opendeck @extra }
    }
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    Pop-Location
}
