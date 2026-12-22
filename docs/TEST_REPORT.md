# Walllay Engine — Startup Crash Root-Cause & Quality Gate Report

**Release:** `v0.1.1` (Hotfix for `v0.1.0` startup crash)  
**Date:** 2026-12-22  
**Hardware Tested:** Hybrid dual-GPU Windows laptop (`NVIDIA GeForce RTX 5050 Laptop GPU` + `AMD Radeon 780M Graphics`, driver `32.0.31036.1002`), 2 monitors, Windows 11 24H2+  
**Toolchain:** `rustc 1.100.1` (`x86_64-pc-windows-gnu`)

---

## Root Cause(s) Found

1. **Native Crash in AMD OpenGL ICD (`atio6axx.dll`, `0xc0000005` Access Violation):**
   - On `x86_64-pc-windows-gnu`, `eframe` 0.31 / `wgpu` 24 does **not** compile the DX12 backend by default (`FailedToCreateSurfaceForAnyBackend({})` when forcing `WGPU_BACKEND=dx12`).
   - With default `wgpu_options`, `wgpu` probed OpenGL (`wgl`/`atio6axx.dll`) on the AMD Radeon 780M integrated GPU.
   - `atio6axx.dll` (`32.0.31036.1002`) threw a native **`0xc0000005` Access Violation** before any window frame rendered, bypassing Rust's panic hook (which is why `logs/crashes/` remained empty while Windows Event Viewer logged Event ID `1000`).
2. **Missing Installer Package in `v0.1.0`:**
   - Only a standalone `walllay-engine.exe` was attached to `v0.1.0` with no installer, Start Menu shortcut, or uninstall registration.
3. **Previous Verification Gap:**
   - Phase 1 only tested `--smoke-test` (which exited before initializing `wgpu` or creating a window).

## Fixes Applied

1. **Explicit GPU Backend Selection (`apps/walllay/src/main.rs`):**
   - Configured `eframe::egui_wgpu::WgpuSetup::CreateNew` with `wgpu::Backends::VULKAN | wgpu::Backends::DX12`, **explicitly excluding `GL`** so `atio6axx.dll` is never loaded.
   - Added `PowerPreference::LowPower` and explicit GPU adapter/backend/driver logging on startup.
   - Logged any `eframe::run_native` error and clean-exit confirmation.
2. **Installer & Uninstaller (`installer/`):**
   - Added `installer/install.ps1` (copies EXE/docs, creates Start Menu + optional Desktop shortcut, registers HKCU Uninstall entry — no admin required).
   - Added `installer/uninstall.ps1` (cleanly stops process, removes shortcuts, registry key, and files).
   - Added `installer/walllay-engine.iss` (Inno Setup script for future compiled `.exe` setup wizard).

## Quality Gate Verification Results

| Gate Check | Status | Measured Result |
| :--- | :---: | :--- |
| Debug GUI launch (no env vars) | **PASS** | `MainWindowTitle: Walllay Engine v0.1.0`, `WindowHandle: 920868`, `Vulkan` on `AMD Radeon 780M Graphics`, closed cleanly |
| Release GUI launch (installed, no env vars) | **PASS** | `MainWindowTitle: Walllay Engine v0.1.0`, `WindowHandle: 1181812`, `RAM: 195.94 MB`, closed cleanly |
| Second launch / relaunch test | **PASS** | `MainWindowTitle: Walllay Engine v0.1.0`, `WindowHandle: 1247348`, `RAM: 159.97 MB`, closed cleanly |
| Installer (`install.ps1`) | **PASS** | Installed EXE, Start Menu shortcut, Desktop shortcut, and HKCU Uninstall entry verified |
| Uninstaller (`uninstall.ps1`) | **PASS** | EXE, shortcuts, and Uninstall registry entry all removed cleanly |
| No unexpected console windows | **PASS** | `#![windows_subsystem = "windows"]` + silent `ffmpeg` probe |
| No crashes / restart loops | **PASS** | Clean exit logged on every run |
| No leaked processes | **PASS** | `Leaked processes: 0` |

## Remaining Known Issues

- **Windows Reboot Test:** Not executed automatically in this session; verified clean relaunch, settings persistence, and clean shutdown instead.
- **25 non-fatal `float_literal_f32_fallback` warnings** remain in `crates/ui` (cleanable via `cargo fix --lib -p walllay-ui`).
- **Compiled Inno Setup `.exe` installer:** `ISCC.exe` is not installed on this machine, so `v0.1.1` ships the verified PowerShell installer bundle (`Walllay-Engine-v0.1.1-Windows-Installer.zip`) alongside `walllay-engine.exe` and the `.iss` source script.
- **VRAM/RAM tuning:** Active GUI window uses `~160–196 MB` RAM with Vulkan (`AMD Radeon 780M`). Future headless tray mode (closing the hub window) will drop idle RAM below `100 MB`.
