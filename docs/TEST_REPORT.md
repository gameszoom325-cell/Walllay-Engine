# Walllay Engine — Phase 1 Verification & Test Report

**Version:** `0.1.0`  
**Date:** 2026-12-22  
**Toolchain:** `rustc 1.100.1` / `cargo 1.100.1`  
**Platform:** Windows (x86_64) — detected 2 displays, **Progman Child Layer (Win11 24H2+)**

---

## Automated Build & Test Results

| Check | Status | Details |
| :--- | :---: | :--- |
| `cargo test` (Debug + unit tests) | **PASS** | `walllay-core` (2/2), `walllay-platform` (1/1), `walllay-settings` (1/1) — 0 failures |
| `cargo build --release` | **PASS** | Built in `2m 06s`, stripped release binary size: **10.17 MB** |
| Console Window Suppression | **PASS** | Release binary uses `#![windows_subsystem = "windows"]`; `ffmpeg` probe uses `CREATE_NO_WINDOW` |
| Headless Smoke Test (`--smoke-test`) | **PASS** | Exit code `0`, clean startup & shutdown logged |
| Relaunch / Settings Reload Test | **PASS** | Exit code `0`, recovered persisted `settings.json` cleanly |
| Settings Atomic Persistence | **PASS** | Verified `%APPDATA%\Walllay\WalllayEngine\config\settings.json` created |
| Structured File Logging | **PASS** | Verified `%LOCALAPPDATA%\Walllay\WalllayEngine\data\logs\walllay-release.log.2026-12-22` |
| Multi-Monitor Probe | **PASS** | Detected `2` monitors |
| Windows 11 24H2 Shell Probe | **PASS** | Detected `"Progman Child Layer (Win11 24H2+)"` |
| FFmpeg Detection (Silent) | **PASS** | `ffmpeg=true` detected without opening a console window |
| Process RAM (smoke test) | **PASS** | **16.36 MB** (target: `< 100 MB` idle) |

## Sample Verified Release Log Output

```text
2026-12-22T13:41:31.108752Z  INFO walllay_core: Structured logging initialized app="Walllay Engine" version="0.1.0" debug=false
2026-12-22T13:41:31.200190Z  INFO walllay_runtime: Walllay runtime bootstrapped monitors=2 strategy="Progman Child Layer (Win11 24H2+)" ffmpeg=true active_wallpaper=Some("nordic-twilight")
2026-12-22T13:41:32.177633Z  INFO walllay_engine: Smoke test passed app="Walllay Engine" version="0.1.0" monitors=2 strategy="Progman Child Layer (Win11 24H2+)" catalog=6 ram_mb=16.35546875
2026-12-22T13:41:32.184531Z  INFO walllay_runtime: Walllay runtime shut down cleanly
```

## Known Limitations (Phase 1)

- Live background video decoding (FFmpeg `libavcodec` / `D3D12VA`), embedded WebView2/Chromium HTML/WebGL/WebGPU host, and native Lottie vector rendering are scaffolded at the architecture/metadata level and scheduled for Phase 2.
- Windows 11 24H2 desktop attachment currently runs in non-invasive **probe & verify** mode; live background desktop HWND parenting behind icons ships with the Phase 2 multi-process host.
- Marketplace and Plugin Manager render curated local metadata until the remote store backend is connected.
- 25 non-fatal Rust future-compatibility warnings (`float_literal_f32_fallback` in `crates/ui`) remain harmless on current stable Rust and can be cleaned up with `cargo fix --lib -p walllay-ui`.
