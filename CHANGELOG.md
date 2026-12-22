# Changelog

## v0.3.0 (2026-12-22) — Focused Live Wallpaper Engine Release

### Reworked Product Architecture (Separate UI & Background Runtime)
- Added dedicated headless **`walllay-runtime.exe`** background service (`apps/runtime`):
  - Applies active wallpaper behind Windows desktop icons via `SystemParametersInfoW(SPI_SETDESKWALLPAPER)`.
  - Renders clean high-res starter scenes to cached BMPs when no local image is imported.
  - Uses single-instance Win32 mutex (`Local\WalllayEngineRuntimeV1`) and low-CPU idle loop (750 ms poll).
  - Keeps running after `walllay-engine.exe` UI closes, and auto-restores after Windows login via `HKCU\...\Run\WalllayEngineRuntime`.
  - Cleanly shuts down on `runtime.stop` signal or uninstall.

### Rebuilt Premium Dark UI (`crates/ui`)
- Refocused completely on core live wallpaper workflows inspired by Wallpaper Engine, Steam Library, Spotify, and Windows 11 Settings:
  - **Library** (default): Large 16:9 artwork cards, responsive 2/3/4-column grid, search, filter pills (`All`, `Favorites`, `Static`, `Animated`, `Video`), `+ Import File`, favorite hearts.
  - **Preview**: Dedicated hero preview page with **Apply to Desktop**, Favorite button, color grade, brightness, speed, volume, FPS limit, loop, parallax, and audio-reactive toggles.
  - **Discover**: Curated starter scenes with one-click `Apply`.
  - **Displays**: Multi-monitor cards showing detected displays and active wallpaper.
  - **Playlists**: Rotation queue, interval dropdown, shuffle, crossfade.
  - **Settings**: Clean Windows 11 Settings-style cards for Startup, Fullscreen pause, Battery pause, Hardware video acceleration, FPS limit, and About.
- Removed unfinished editor/widget/pet/admin clutter from the main app.
- Fixed all 25 `float_literal_f32_fallback` warnings (**0 compiler warnings**).

### Windows Start Menu & Installed Apps Integration
- Generated crisp `assets/walllay.ico` app icon embedded into Start Menu shortcut, Desktop shortcut, and Installed Apps (`DisplayIcon`).
- Registered full `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\WalllayEngine` metadata (`DisplayName`, `DisplayVersion`, `Publisher`, `DisplayIcon`, `EstimatedSize`, `InstallLocation`, `UninstallString`).
- Registered background runtime login auto-start (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run\WalllayEngineRuntime`).

## v0.2.0 (2026-12-22) — Stability Release
- Explicit `VULKAN | DX12` backend selection, stepped startup logs, Win32 `MessageBoxW` error dialog, double-click installer wrapper.

## v0.1.1 (2026-12-22) — Hotfix
- Excluded `GL` backend to eliminate AMD OpenGL `atio6axx.dll` `0xc0000005` startup crash.

## v0.1.0 (2026-12-22) — Initial Phase 1 Foundation (Superseded)
- Initial modular workspace scaffold (superseded by `v0.2.0` and `v0.3.0`).
