#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime};

use walllay_core::{init_logging, AppPaths, APP_VERSION};
use walllay_platform::{
    enumerate_monitors, is_fullscreen_app_active, is_on_battery, set_desktop_wallpaper,
};
use walllay_settings::{AppSettings, FullscreenPolicy};

/// Generates a clean 1920x1080 BMP wallpaper matching a built-in scene's color palette
/// so even built-in starter wallpapers visibly apply behind Windows desktop icons.
fn render_palette_bmp(out_path: &Path, palette: [[u8; 3]; 3]) -> Result<(), String> {
    let w = 1280u32;
    let h = 720u32;
    let mut img = image::RgbImage::new(w, h);
    let top = palette[0];
    let mid = palette[1];
    let bot = palette[2];

    for y in 0..h {
        let ty = y as f32 / (h as f32 - 1.0);
        for x in 0..w {
            let tx = x as f32 / (w as f32 - 1.0);
            // Smooth atmospheric gradient + subtle horizon ridge silhouette
            let ridge = 0.56
                + 0.08 * (tx * 6.28).sin()
                + 0.04 * (tx * 15.7 + 1.2).sin()
                + 0.02 * (tx * 31.4).cos();
            let px = if ty > ridge {
                let d = ((ty - ridge) / (1.0 - ridge)).clamp(0.0, 1.0);
                [
                    lerp_u8(bot[0], 8, d * 0.65),
                    lerp_u8(bot[1], 10, d * 0.65),
                    lerp_u8(bot[2], 14, d * 0.65),
                ]
            } else {
                let g = (ty / ridge).clamp(0.0, 1.0);
                let glow = (1.0 - ((tx - 0.52).abs() * 2.2).clamp(0.0, 1.0)) * g * g;
                [
                    lerp_u8(lerp_u8(top[0], mid[0], g * 0.8), mid[0], glow * 0.55),
                    lerp_u8(lerp_u8(top[1], mid[1], g * 0.8), mid[1], glow * 0.55),
                    lerp_u8(lerp_u8(top[2], mid[2], g * 0.8), mid[2], glow * 0.55),
                ]
            };
            img.put_pixel(x, y, image::Rgb(px));
        }
    }

    if let Some(parent) = out_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    img.save(out_path).map_err(|e| e.to_string())
}

fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t.clamp(0.0, 1.0)) as u8
}

fn extract_video_frame(video_path: &Path, out_bmp: &Path) -> bool {
    let mut cmd = std::process::Command::new("ffmpeg");
    cmd.args(["-y", "-i"])
        .arg(video_path)
        .args(["-vframes", "1", "-q:v", "2"])
        .arg(out_bmp);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.output().map(|o| o.status.success() && out_bmp.exists()).unwrap_or(false)
}

fn ensure_wallpaper_image(paths: &AppPaths, settings: &AppSettings) -> Option<PathBuf> {
    // 1. Prefer explicit persisted file path (for user-imported images/videos)
    if let Some(ref raw_path) = settings.active_wallpaper_path {
        let p = PathBuf::from(raw_path);
        if p.exists() {
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if matches!(ext.as_str(), "mp4" | "mkv" | "webm" | "mov" | "avi" | "m4v") {
                let target = paths.cache_dir.join("active-video-frame.bmp");
                if extract_video_frame(&p, &target) {
                    return Some(target);
                }
            } else {
                return Some(p);
            }
        }
    }

    let active_id = settings.active_wallpaper_id.as_deref()?;
    let library = walllay_media::scan_library(&paths.wallpapers_dir);
    if let Some(entry) = library.iter().find(|w| w.id == active_id) {
        if let Some(ref fp) = entry.file_path {
            if fp.exists() {
                let ext = fp
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if matches!(ext.as_str(), "mp4" | "mkv" | "webm" | "mov" | "avi" | "m4v") {
                    let target = paths.cache_dir.join(format!("{}.bmp", entry.id));
                    if target.exists() || extract_video_frame(fp, &target) {
                        return Some(target);
                    }
                } else {
                    return Some(fp.clone());
                }
            }
        }
        if let Some(ref tp) = entry.thumbnail_path {
            if tp.exists() {
                return Some(tp.clone());
            }
        }
    }

    None
}

fn acquire_single_instance() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
        use windows_sys::Win32::System::Threading::CreateMutexW;
        let name: Vec<u16> = "Local\\WalllayEngineRuntimeV1"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        unsafe {
            let handle = CreateMutexW(std::ptr::null(), 1, name.as_ptr());
            if handle.is_null() {
                return false;
            }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                return false;
            }
            // Keep mutex alive for process lifetime by intentionally leaking the handle
            let _ = handle;
        }
    }
    true
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let once = args.iter().any(|a| a == "--once");

    let Ok(paths) = AppPaths::discover() else {
        return;
    };
    let _ = init_logging(&paths);

    if !once && !acquire_single_instance() {
        tracing::info!("Walllay Runtime already running; exiting duplicate instance");
        return;
    }

    let stop_file = paths.data_dir.join("runtime.stop");
    let _ = fs::remove_file(&stop_file);

    tracing::info!(
        version = APP_VERSION,
        once,
        "Walllay Runtime background service started"
    );

    let mut last_settings_mtime: Option<SystemTime> = None;
    let mut last_applied_id: Option<String> = None;
    let mut last_paused = false;

    loop {
        if stop_file.exists() {
            let _ = fs::remove_file(&stop_file);
            tracing::info!("Stop signal received; shutting down Walllay Runtime cleanly");
            break;
        }

        let current_mtime = fs::metadata(&paths.settings_file)
            .and_then(|m| m.modified())
            .ok();

        if last_settings_mtime != current_mtime || once {
            last_settings_mtime = current_mtime;
            let settings = AppSettings::load_or_default(&paths.settings_file);
            let monitors = enumerate_monitors();
            let primary = monitors.iter().find(|m| m.is_primary).or(monitors.first());
            let should_pause = settings.active_paused
                || (settings.pause_on_battery && is_on_battery())
                || (is_fullscreen_app_active(primary)
                    && !matches!(settings.pause_on_fullscreen, FullscreenPolicy::KeepRunning));

            if should_pause != last_paused {
                last_paused = should_pause;
                tracing::info!(paused = should_pause, "Runtime playback state updated");
            }

            if settings.active_wallpaper_id != last_applied_id || once {
                if let Some(img_path) = ensure_wallpaper_image(&paths, &settings) {
                    let ok = set_desktop_wallpaper(&img_path);
                    tracing::info!(
                        wallpaper = ?settings.active_wallpaper_id,
                        path = %img_path.display(),
                        applied = ok,
                        "Applied wallpaper behind desktop icons"
                    );
                }
                last_applied_id = settings.active_wallpaper_id.clone();
            }
        }

        if once {
            break;
        }

        // Ultra-low CPU idle sleep — never busy-wait
        thread::sleep(Duration::from_millis(750));
    }
}
