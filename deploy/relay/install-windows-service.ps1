# Register opendeck-relay.exe as a background Windows scheduled task (starts at boot).
# Run from an elevated PowerShell prompt on Windows Server / mini-PC.
param(
    [string]$ExePath = (Join-Path $PSScriptRoot "..\..\target\release\opendeck-relay.exe"),
    [string]$DataDir = "C:\ProgramData\OpenDeckRelay",
    [string]$ListenAddr = "0.0.0.0:8787",
    [string]$PublicUrl = "",
    [string]$AdminToken = "",
    [switch]$Uninstall
)

$ErrorActionPreference = "Stop"
$TaskName = "OpenDeckRelay"

if ($Uninstall) {
    Unregister-ScheduledTask -TaskName $TaskName -Confirm:$false -ErrorAction SilentlyContinue
    Write-Host "Removed scheduled task: $TaskName"
    exit 0
}

$resolved = (Resolve-Path $ExePath).Path
New-Item -ItemType Directory -Path $DataDir -Force | Out-Null

$envLines = @(
    "`$env:RELAY_ADDR='$ListenAddr'",
    "`$env:RELAY_DATA='$DataDir'"
)
if ($PublicUrl) { $envLines += "`$env:RELAY_PUBLIC='$PublicUrl'" }
if ($AdminToken) { $envLines += "`$env:RELAY_ADMIN_TOKEN='$AdminToken'" }
$envLines += "& '$resolved'"

$runner = Join-Path $DataDir "run-relay.ps1"
[System.IO.File]::WriteAllText($runner, ($envLines -join "`r`n"), [System.Text.UTF8Encoding]::new($false))

$action = New-ScheduledTaskAction -Execute "powershell.exe" -Argument "-NoProfile -ExecutionPolicy Bypass -File `"$runner`""
$trigger = New-ScheduledTaskTrigger -AtStartup
$settings = New-ScheduledTaskSettingsSet -RestartCount 999 -RestartInterval (New-TimeSpan -Minutes 1) -StartWhenAvailable
$principal = New-ScheduledTaskPrincipal -UserId "SYSTEM" -LogonType ServiceAccount -RunLevel Highest

Register-ScheduledTask -TaskName $TaskName -Action $action -Trigger $trigger -Settings $settings -Principal $principal -Force | Out-Null
Write-Host "Registered scheduled task '$TaskName' -> $runner"
