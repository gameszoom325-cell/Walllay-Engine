#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Arc;

use eframe::wgpu;
use walllay_core::{init_logging, AppPaths, APP_NAME, APP_VERSION};
use walllay_runtime::WalllayRuntime;
use walllay_ui::WalllayApp;

fn build_wgpu_options() -> eframe::egui_wgpu::WgpuConfiguration {
    let mut cfg = eframe::egui_wgpu::WgpuConfiguration::default();
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(mut setup) = cfg.wgpu_setup {
        // Explicitly exclude GL on Windows so hybrid AMD OpenGL ICD drivers (atio6axx.dll)
        // are never probed during startup. Prefer Vulkan (available on both GNU & MSVC builds)
        // and DX12 (available on MSVC builds).
        setup.instance_descriptor.backends = wgpu::Backends::VULKAN | wgpu::Backends::DX12;
        setup.power_preference = wgpu::PowerPreference::LowPower;
        setup.device_descriptor = Arc::new(|adapter| {
            let info = adapter.get_info();
            tracing::info!(
                adapter = %info.name,
                backend = ?info.backend,
                driver = %info.driver,
                driver_info = %info.driver_info,
                device_type = ?info.device_type,
                "Selected GPU adapter"
            );
            wgpu::DeviceDescriptor {
                label: Some("walllay-device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::downlevel_defaults()
                    .using_resolution(adapter.limits()),
                memory_hints: wgpu::MemoryHints::MemoryUsage,
            }
        });
        cfg.wgpu_setup = eframe::egui_wgpu::WgpuSetup::CreateNew(setup);
    }
    cfg
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let smoke_test = args.iter().any(|a| a == "--smoke-test");

    let paths = match AppPaths::discover() {
        Ok(p) => p,
        Err(err) => {
            eprintln!("Failed to resolve app paths: {err}");
            return Ok(());
        }
    };

    if let Err(err) = init_logging(&paths) {
        eprintln!("Warning: logging init failed: {err}");
    }

    let mut runtime = match WalllayRuntime::bootstrap() {
        Ok(r) => r,
        Err(err) => {
            tracing::error!(error = %err, "Runtime bootstrap failed");
            return Ok(());
        }
    };

    if smoke_test {
        tracing::info!(
            app = APP_NAME,
            version = APP_VERSION,
            monitors = runtime.platform.monitors.len(),
            strategy = runtime.platform.attachment_strategy.label(),
            catalog = runtime.catalog.len(),
            ram_mb = runtime.telemetry.process_ram_mb,
            "Smoke test passed"
        );
        runtime.shutdown();
        return Ok(());
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(format!("{APP_NAME} v{APP_VERSION}"))
            .with_inner_size([1320.0, 860.0])
            .with_min_inner_size([960.0, 640.0]),
        wgpu_options: build_wgpu_options(),
        ..Default::default()
    };

    tracing::info!("Launching native window with Vulkan/DX12 backend (GL disabled)");
    let result = eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| Ok(Box::new(WalllayApp::new(cc, runtime)))),
    );

    if let Err(ref err) = result {
        tracing::error!(error = %err, "Native application exited with error");
    } else {
        tracing::info!("Native application exited cleanly");
    }
    result
}
