param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA "Programs\Walllay Engine"),
    [switch]$CreateDesktopShortcut,
    [switch]$LaunchAfterInstall
)

$ErrorActionPreference = "Stop"

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$repoRoot = Split-Path -Parent $scriptDir

function Find-File($name, $fallbackRel) {
    $a = Join-Path $scriptDir $name
    if (Test-Path $a) { return $a }
    $b = Join-Path $repoRoot $fallbackRel
    if (Test-Path $b) { return $b }
    return $null
}

$uiSrc = Find-File "walllay-engine.exe" "target\release\walllay-engine.exe"
$rtSrc = Find-File "walllay-runtime.exe" "target\release\walllay-runtime.exe"
$icoSrc = Find-File "walllay.ico" "assets\walllay.ico"

if (-not $uiSrc) { throw "walllay-engine.exe not found" }
if (-not $rtSrc) { throw "walllay-runtime.exe not found" }

# 1. Stop any running instances cleanly
$stopFile = Join-Path $env:LOCALAPPDATA "Walllay\WalllayEngine\data\runtime.stop"
if (Test-Path (Split-Path $stopFile)) { Set-Content -Path $stopFile -Value "stop" -ErrorAction SilentlyContinue }
Start-Sleep -Milliseconds 400
foreach ($proc in @("walllay-engine", "walllay-runtime")) {
    Get-Process $proc -ErrorAction SilentlyContinue | ForEach-Object {
        $null = $_.CloseMainWindow()
        Start-Sleep -Milliseconds 600
        if (-not $_.HasExited) { $_.Kill() }
    }
}

# 2. Copy application files
New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
Copy-Item -Path $uiSrc -Destination (Join-Path $InstallDir "walllay-engine.exe") -Force
Copy-Item -Path $rtSrc -Destination (Join-Path $InstallDir "walllay-runtime.exe") -Force
if ($icoSrc) {
    Copy-Item -Path $icoSrc -Destination (Join-Path $InstallDir "walllay.ico") -Force
}
foreach ($doc in @("README.md", "CHANGELOG.md", "LICENSE")) {
    $d = Find-File $doc $doc
    if ($d) { Copy-Item -Path $d -Destination (Join-Path $InstallDir $doc) -Force }
}
Copy-Item -Path (Join-Path $scriptDir "uninstall.ps1") -Destination (Join-Path $InstallDir "uninstall.ps1") -Force

$installedUi = Join-Path $InstallDir "walllay-engine.exe"
$installedRt = Join-Path $InstallDir "walllay-runtime.exe"
$installedIco = Join-Path $InstallDir "walllay.ico"
$uninstaller = Join-Path $InstallDir "uninstall.ps1"
$iconPath = if (Test-Path $installedIco) { $installedIco } else { $installedUi }

# 3. Create Start Menu (and optional Desktop) shortcuts with proper icon
$wsh = New-Object -ComObject WScript.Shell
$startMenuDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
$startShortcut = $wsh.CreateShortcut((Join-Path $startMenuDir "Walllay Engine.lnk"))
$startShortcut.TargetPath = $installedUi
$startShortcut.WorkingDirectory = $InstallDir
$startShortcut.IconLocation = $iconPath
$startShortcut.Description = "Walllay Engine — Live Wallpaper & Desktop Overlay"
$startShortcut.Save()

if ($CreateDesktopShortcut) {
    $desktopShortcut = $wsh.CreateShortcut((Join-Path ([Environment]::GetFolderPath("Desktop")) "Walllay Engine.lnk"))
    $desktopShortcut.TargetPath = $installedUi
    $desktopShortcut.WorkingDirectory = $InstallDir
    $desktopShortcut.IconLocation = $iconPath
    $desktopShortcut.Description = "Walllay Engine — Live Wallpaper & Desktop Overlay"
    $desktopShortcut.Save()
}

# 4. Register Uninstall / Installed Apps entry in HKCU (no admin required)
$totalBytes = (Get-ChildItem $InstallDir -Recurse -File | Measure-Object -Property Length -Sum).Sum
$sizeKb = [Math]::Max(1, [int]($totalBytes / 1024))
$regPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\WalllayEngine"
New-Item -Path $regPath -Force | Out-Null
Set-ItemProperty -Path $regPath -Name "DisplayName" -Value "Walllay Engine"
Set-ItemProperty -Path $regPath -Name "DisplayVersion" -Value "0.4.0"
Set-ItemProperty -Path $regPath -Name "Publisher" -Value "Walllay Engine Contributors"
Set-ItemProperty -Path $regPath -Name "InstallLocation" -Value $InstallDir
Set-ItemProperty -Path $regPath -Name "DisplayIcon" -Value $iconPath
Set-ItemProperty -Path $regPath -Name "EstimatedSize" -Value $sizeKb -Type DWord
Set-ItemProperty -Path $regPath -Name "URLInfoAbout" -Value "https://github.com/gameszoom325-cell/Walllay-Engine"
Set-ItemProperty -Path $regPath -Name "UninstallString" -Value "powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$uninstaller`""
Set-ItemProperty -Path $regPath -Name "NoModify" -Value 1 -Type DWord
Set-ItemProperty -Path $regPath -Name "NoRepair" -Value 1 -Type DWord

# 5. Register background runtime auto-start at Windows login so wallpaper restores after reboot
Set-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name "WalllayEngineRuntime" -Value "`"$installedRt`""

Write-Output "Installed Walllay Engine v0.4.0 to: $InstallDir"

if ($LaunchAfterInstall) {
    Start-Process -FilePath $installedRt -WorkingDirectory $InstallDir
    Start-Process -FilePath $installedUi -WorkingDirectory $InstallDir
}
