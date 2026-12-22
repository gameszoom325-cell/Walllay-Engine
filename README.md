# Walllay Engine

A clean, lightweight, modular **live wallpaper engine** written in **Rust** for **Windows 10 (21H2+)** and **Windows 11 (22H2 / 23H2 / 24H2+)**.

---

## Architecture (Two-Process Design)

1. **`walllay-engine.exe` (Library & Settings UI)**
   - Clean dark desktop app inspired by **Wallpaper Engine**, **Steam Library**, **Spotify**, and **Windows 11 Settings**.
   - Browse, search, filter, preview, customize, and apply wallpapers across multiple monitors.
   - **Can be closed completely** while your wallpaper remains active.
2. **`walllay-runtime.exe` (Headless Background Service)**
   - Runs silently (`WINDOWS_GUI` subsystem, zero console windows).
   - Applies wallpapers behind Windows desktop icons (`SPI_SETDESKWALLPAPER` + Win10/11 24H2 shell detection).
   - Single-instance mutex prevents duplicates; low-CPU idle polling (`750 ms` sleep).
   - Auto-starts at Windows login so your active wallpaper restores automatically after reboot.

---

## Install (Windows)

1. Download **`Walllay-Engine-v0.3.0-Windows-Installer.zip`** from [Releases](https://github.com/gameszoom325-cell/Walllay-Engine/releases/latest).
2. Extract the ZIP.
3. Double-click **`Install-Walllay-Engine.cmd`**.

This installs both `walllay-engine.exe` and `walllay-runtime.exe` to `%LOCALAPPDATA%\Programs\Walllay Engine`, adds the **Walllay Engine** shortcut with icon to **Windows Start Menu**, registers it in **Installed Apps / Apps & Features**, and sets up automatic wallpaper restore on login.

---

## Build from Source

```powershell
# Run unit tests
cargo test

# Build optimized Release binaries (walllay-engine.exe + walllay-runtime.exe)
cargo build --release
```

---

## License

Dual-licensed under **MIT** or **Apache-2.0** (see [LICENSE](LICENSE)).
