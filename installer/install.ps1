param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA "Programs\Walllay Engine"),
    [switch]$CreateDesktopShortcut,
    [switch]$LaunchAfterInstall
)

$ErrorActionPreference = "Stop"

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$exeSource = Join-Path $scriptDir "walllay-engine.exe"
if (-not (Test-Path $exeSource)) {
    $exeSource = Join-Path (Split-Path -Parent $scriptDir) "target\release\walllay-engine.exe"
}
if (-not (Test-Path $exeSource)) {
    throw "walllay-engine.exe not found next to install.ps1 or in target\release\"
}

# 1. Stop any running instance cleanly
Get-Process walllay-engine -ErrorAction SilentlyContinue | ForEach-Object {
    $null = $_.CloseMainWindow()
    Start-Sleep -Seconds 1
    if (-not $_.HasExited) { $_.Kill() }
}

# 2. Copy application files
New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
Copy-Item -Path $exeSource -Destination (Join-Path $InstallDir "walllay-engine.exe") -Force
foreach ($doc in @("README.md", "LICENSE")) {
    $srcDoc = Join-Path $scriptDir $doc
    if (-not (Test-Path $srcDoc)) { $srcDoc = Join-Path (Split-Path -Parent $scriptDir) $doc }
    if (Test-Path $srcDoc) { Copy-Item -Path $srcDoc -Destination (Join-Path $InstallDir $doc) -Force }
}
Copy-Item -Path (Join-Path $scriptDir "uninstall.ps1") -Destination (Join-Path $InstallDir "uninstall.ps1") -Force

$installedExe = Join-Path $InstallDir "walllay-engine.exe"
$uninstaller = Join-Path $InstallDir "uninstall.ps1"

# 3. Create Start Menu (and optional Desktop) shortcuts
$wsh = New-Object -ComObject WScript.Shell
$startMenuDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
$startShortcut = $wsh.CreateShortcut((Join-Path $startMenuDir "Walllay Engine.lnk"))
$startShortcut.TargetPath = $installedExe
$startShortcut.WorkingDirectory = $InstallDir
$startShortcut.Description = "Walllay Engine — Live Wallpaper & Desktop Overlay"
$startShortcut.Save()

if ($CreateDesktopShortcut) {
    $desktopShortcut = $wsh.CreateShortcut((Join-Path ([Environment]::GetFolderPath("Desktop")) "Walllay Engine.lnk"))
    $desktopShortcut.TargetPath = $installedExe
    $desktopShortcut.WorkingDirectory = $InstallDir
    $desktopShortcut.Description = "Walllay Engine — Live Wallpaper & Desktop Overlay"
    $desktopShortcut.Save()
}

# 4. Register Uninstall entry in HKCU (no admin required)
$regPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\WalllayEngine"
New-Item -Path $regPath -Force | Out-Null
Set-ItemProperty -Path $regPath -Name "DisplayName" -Value "Walllay Engine"
Set-ItemProperty -Path $regPath -Name "DisplayVersion" -Value "0.1.1"
Set-ItemProperty -Path $regPath -Name "Publisher" -Value "Walllay Engine Contributors"
Set-ItemProperty -Path $regPath -Name "InstallLocation" -Value $InstallDir
Set-ItemProperty -Path $regPath -Name "DisplayIcon" -Value $installedExe
Set-ItemProperty -Path $regPath -Name "UninstallString" -Value "powershell.exe -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$uninstaller`""
Set-ItemProperty -Path $regPath -Name "NoModify" -Value 1 -Type DWord
Set-ItemProperty -Path $regPath -Name "NoRepair" -Value 1 -Type DWord

Write-Output "Installed Walllay Engine to: $InstallDir"

if ($LaunchAfterInstall) {
    Start-Process -FilePath $installedExe -WorkingDirectory $InstallDir
}
