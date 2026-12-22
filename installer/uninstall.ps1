param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA "Programs\Walllay Engine")
)

$ErrorActionPreference = "SilentlyContinue"

# 1. Stop running instance cleanly
Get-Process walllay-engine -ErrorAction SilentlyContinue | ForEach-Object {
    $null = $_.CloseMainWindow()
    Start-Sleep -Seconds 1
    if (-not $_.HasExited) { $_.Kill() }
}

# 2. Remove shortcuts
$startShortcut = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Walllay Engine.lnk"
if (Test-Path $startShortcut) { Remove-Item -Path $startShortcut -Force }
$desktopShortcut = Join-Path ([Environment]::GetFolderPath("Desktop")) "Walllay Engine.lnk"
if (Test-Path $desktopShortcut) { Remove-Item -Path $desktopShortcut -Force }

# 3. Remove Uninstall registry entry
$regPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\WalllayEngine"
if (Test-Path $regPath) { Remove-Item -Path $regPath -Recurse -Force }

# 4. Remove installed files
if (Test-Path $InstallDir) {
    Remove-Item -Path $InstallDir -Recurse -Force
}

Write-Output "Uninstalled Walllay Engine cleanly."
