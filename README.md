# Walllay Engine

A modern, lightweight, modular **live wallpaper and desktop overlay engine** written in **Rust** for **Windows 10 (21H2+)** and **Windows 11 (22H2 / 23H2 / 24H2+)**.

> **Clean-room & original:** Inspired by public documentation of live wallpaper systems and our original architecture blueprint. Zero copied proprietary code, assets, file formats, or DRM.

---

## Features (Phase 1 Foundation)

- **Native Rust Performance:** `eframe`/`egui` GPU-accelerated interface backed by `wgpu` (**DirectX 12** primary, Vulkan-ready) with zero console windows in release builds (`windows_subsystem = "windows"`).
- **Windows 10 & 11 24H2-Ready Shell Detection:** Probes `Progman` / `WorkerW` / `SHELLDLL_DefView` dynamically and exposes `TaskbarCreated` Explorer-restart recovery hooks.
- **Multi-Monitor & Power Awareness:** Enumerates physical displays, checks battery state (`GetSystemPowerStatus`), and detects foreground fullscreen applications without intrusive global hooks.
- **Complete 13-Screen Studio UI:** Preserves the Obsidian Dark design system across Welcome, Library, Wallpaper Details, Customization, Marketplace, Playlist, Desktop Pets, Widgets, Editor Home, Scene Editor (with Hierarchy, Viewport, Inspector, Timeline, Node Editor tab), Performance Monitor, Plugin Manager, and Settings.
- **Structured Logging & Crash Recovery:** Daily rolling debug/release logs via `tracing` + JSON panic crash reports written to `%LOCALAPPDATA%\Walllay\WalllayEngine\data\logs\crashes\`.
- **Atomic Settings Persistence:** Safe write-temp → backup (`.bak`) → rename persistence with corrupt-file fallback recovery.
- **Format Classification & Local Import:** Supports importing PNG, JPEG, BMP, WebP, GIF, APNG, MP4, MKV, WebM, MOV, AVI, Lottie, HTML, WGSL, and `.anima` descriptors. Probes `ffmpeg` silently (`CREATE_NO_WINDOW`) when available.

---

## UI Preview

| Welcome | Library |
| :---: | :---: |
| ![Welcome](docs/ui-reference/01-welcome.png) | ![Library](docs/ui-reference/02-library.png) |

| Customization | Performance Monitor |
| :---: | :---: |
| ![Customize](docs/ui-reference/04-customize.png) | ![Performance](docs/ui-reference/09-performance.png) |

| Scene Editor | Settings |
| :---: | :---: |
| ![Editor](docs/ui-reference/13-editor.png) | ![Settings](docs/ui-reference/08-settings.png) |

---

## Workspace Architecture

```text
Walllay-Engine/
├── apps/walllay/        # Native GUI binary (walllay-engine.exe)
├── crates/
│   ├── core/            # App paths, WallpaperId, WallpaperKind, tracing logs, panic hook, atomic IO
│   ├── settings/        # Typed settings schema, playlists, app rules, customization presets
│   ├── platform/        # Win32 monitors, battery, fullscreen detection, Win11 24H2 shell probe
│   ├── renderer/        # FramePacer, FPS limiter, transition state machine, backend enums
│   ├── media/           # Catalog, local file importer, silent FFmpeg probe
│   ├── audio/           # Audio-reactive FFT band smoothing & beat detection interface
│   ├── scene/           # Scene graph layers, blend modes, timeline, desktop pets & widgets models
│   ├── plugins/         # Plugin manifest, permissions, update/enable lifecycle state
│   ├── runtime/         # Multi-monitor orchestrator, telemetry, playlist rotation, clean shutdown
│   └── ui/              # Obsidian Dark design tokens, reusable widgets, all 13 screens
└── docs/ui-reference/   # Reference UI captures
```

---

## Prerequisites

- **Windows 10 (21H2+)** or **Windows 11 (22H2 / 23H2 / 24H2+)**
- **Rust (stable)** — install via [rustup](https://rustup.rs/)
- *(Optional)* `ffmpeg` on `PATH` for future hardware-accelerated video decoding

---

## Build & Run

```powershell
# Run unit tests
cargo test

# Debug build
cargo build

# Release build (optimized, no console window)
cargo build --release

# Headless smoke test (verifies logging, runtime bootstrap, monitor probe, clean shutdown)
.\target\release\walllay-engine.exe --smoke-test

# Launch application
.\target\release\walllay-engine.exe
```

---

## Known Limitations (Phase 1)

- Live background video frame decoding (FFmpeg `libavcodec` / `D3D12VA`), Chromium/WebView2 HTML/WebGL/WebGPU sandboxing, and native Lottie vector rasterization are architecturally modeled and ready for Phase 2 integration.
- Explorer `WorkerW`/`Progman` attachment currently runs in non-invasive **probe & verify** mode; live background desktop window injection behind icons ships with the Phase 2 multi-process host.
- Marketplace & Plugin Manager display curated starter metadata locally until the remote `IContentStore` backend is enabled.

---

## License

Dual-licensed under **MIT** or **Apache-2.0** (see [LICENSE](LICENSE)).
