# Register or unregister .hpdeck and .odkit file associations under HKCU (no admin required).
param(
    [string]$ExePath = (Join-Path $PSScriptRoot "opendeck.exe"),
    [switch]$Unregister
)

$ErrorActionPreference = "Stop"

function Notify-Shell {
    $sig = @'
[DllImport("shell32.dll")]
public static extern void SHChangeNotify(int eventId, int flags, IntPtr item1, IntPtr item2);
'@
    Add-Type -Namespace Win32 -Name ShellNotify -MemberDefinition $sig -ErrorAction SilentlyContinue
    [Win32.ShellNotify]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero)
}

if ($Unregister) {
    foreach ($k in @(
        "HKCU:\Software\Classes\.hpdeck",
        "HKCU:\Software\Classes\OpenDeck.DeckPackage",
        "HKCU:\Software\Classes\.odkit",
        "HKCU:\Software\Classes\OpenDeck.BrandKit"
    )) {
        if (Test-Path $k) { Remove-Item $k -Recurse -Force }
    }
    Notify-Shell
    Write-Host "Unregistered .hpdeck and .odkit associations."
    exit 0
}

$resolved = (Resolve-Path $ExePath).Path
if (-not (Test-Path $resolved)) {
    throw "opendeck.exe not found at: $resolved"
}

$assoc = @(
    @{ Ext = ".hpdeck"; ProgId = "OpenDeck.DeckPackage"; Label = "OpenDeck Slide Package" },
    @{ Ext = ".odkit";  ProgId = "OpenDeck.BrandKit";    Label = "OpenDeck Brand Kit" }
)

foreach ($a in $assoc) {
    New-Item -Path "HKCU:\Software\Classes\$($a.Ext)" -Force | Out-Null
    Set-ItemProperty -Path "HKCU:\Software\Classes\$($a.Ext)" -Name "(Default)" -Value $a.ProgId
    New-Item -Path "HKCU:\Software\Classes\$($a.ProgId)" -Force | Out-Null
    Set-ItemProperty -Path "HKCU:\Software\Classes\$($a.ProgId)" -Name "(Default)" -Value $a.Label
    New-Item -Path "HKCU:\Software\Classes\$($a.ProgId)\DefaultIcon" -Force | Out-Null
    Set-ItemProperty -Path "HKCU:\Software\Classes\$($a.ProgId)\DefaultIcon" -Name "(Default)" -Value "$resolved,0"
    New-Item -Path "HKCU:\Software\Classes\$($a.ProgId)\shell\open\command" -Force | Out-Null
    Set-ItemProperty -Path "HKCU:\Software\Classes\$($a.ProgId)\shell\open\command" -Name "(Default)" -Value "`"$resolved`" `"%1`""
}

Notify-Shell
Write-Host "Registered .hpdeck and .odkit -> $resolved"
