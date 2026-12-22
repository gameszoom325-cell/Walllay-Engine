# Changelog

## v0.2.0 (2026-12-22) — Stability Release

### Fixed
- Eliminated the `v0.1.0` native startup crash (`0xc0000005` Access Violation in AMD OpenGL ICD `atio6axx.dll`) by explicitly selecting `wgpu::Backends::VULKAN | wgpu::Backends::DX12` and excluding `GL`.
- Bumped package version from `0.1.0` to `0.2.0` so the window title, logs, installer metadata, and release tag match.
- Fixed all 25 `float_literal_f32_fallback` compiler warnings in `walllay-ui`.

### Added
- Numbered startup lifecycle logging (`[STEP 1/6]` through `[STEP 6/6]`) for unambiguous diagnosis of every startup phase.
- Native Win32 error dialog (`MessageBoxW`) fallback so GUI-subsystem startup errors are never silently swallowed.
- Double-click installer launcher (`installer/Install-Walllay-Engine.cmd`) alongside `install.ps1`, `uninstall.ps1`, and `walllay-engine.iss`.

## v0.1.1 (2026-12-22) — Hotfix
- Excluded `GL` backend in `apps/walllay/src/main.rs` to prevent AMD `atio6axx.dll` crash on hybrid dual-GPU laptops.
- Added PowerShell installer/uninstaller scripts and Inno Setup source script.

## v0.1.0 (2026-12-22) — Initial Phase 1 Foundation (Superseded)
- Initial modular Rust workspace (`core`, `settings`, `platform`, `renderer`, `media`, `audio`, `scene`, `plugins`, `runtime`, `ui`, `apps/walllay`).
- Complete 13-screen Obsidian Dark UI matching design tokens.
- **Known issue (fixed in v0.1.1 / v0.2.0):** Crashed on startup on AMD hybrid laptops due to default `wgpu` OpenGL probing.
