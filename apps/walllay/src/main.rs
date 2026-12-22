#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use walllay_core::{init_logging, AppPaths, APP_NAME, APP_VERSION};
use walllay_runtime::WalllayRuntime;
use walllay_ui::WalllayApp;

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
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| Ok(Box::new(WalllayApp::new(cc, runtime)))),
    )
}
