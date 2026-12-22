use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use walllay_core::WallpaperKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallpaperEntry {
    pub id: String,
    pub title: String,
    pub category: String,
    pub kind: WallpaperKind,
    pub width: u32,
    pub height: u32,
    pub resolution: String,
    pub fps: u32,
    pub duration_sec: Option<f32>,
    pub duration_label: String,
    pub last_used: String,
    pub author: String,
    pub description: String,
    pub file_path: Option<PathBuf>,
    pub thumbnail_path: Option<PathBuf>,
    pub library_dir: Option<PathBuf>,
    pub palette: [[u8; 3]; 3],
    pub installed: bool,
    pub size_mb: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaCapabilities {
    pub ffmpeg_available: bool,
    pub ffprobe_available: bool,
    pub hw_decode_label: String,
    pub supported_extensions: Vec<String>,
}

fn silent_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Probes whether `ffmpeg` and `ffprobe` are available on PATH without spawning a console window.
pub fn detect_media_capabilities() -> MediaCapabilities {
    let ffmpeg_available = silent_command("ffmpeg")
        .arg("-version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    let ffprobe_available = silent_command("ffprobe")
        .arg("-version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    MediaCapabilities {
        ffmpeg_available,
        ffprobe_available,
        hw_decode_label: if ffmpeg_available {
            "FFmpeg Video Engine Ready (D3D/Pipe Decode)".into()
        } else {
            "Native Image / GIF / WebP (Install FFmpeg for video)".into()
        },
        supported_extensions: vec![
            "png", "jpg", "jpeg", "bmp", "webp", "gif", "apng", "mp4", "mkv", "webm", "mov",
            "avi", "m4v", "html", "wgsl", "lottie", "anima",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
    }
}

fn format_duration(secs: f32) -> String {
    let s = secs.max(0.0) as u64;
    let m = s / 60;
    let rem = s % 60;
    format!("{m:02}:{rem:02}")
}

fn probe_video_metadata(path: &Path) -> (u32, u32, u32, Option<f32>) {
    let output = silent_command("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height,r_frame_rate:format=duration",
            "-of",
            "json",
        ])
        .arg(path)
        .output();

    let Ok(out) = output else {
        return (0, 0, 0, None);
    };
    if !out.status.success() {
        return (0, 0, 0, None);
    }
    let Ok(json) = serde_json::from_slice::<serde_json::Value>(&out.stdout) else {
        return (0, 0, 0, None);
    };
    let stream = json
        .get("streams")
        .and_then(|s| s.as_array())
        .and_then(|a| a.first());
    let width = stream
        .and_then(|s| s.get("width"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    let height = stream
        .and_then(|s| s.get("height"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    let fps = stream
        .and_then(|s| s.get("r_frame_rate"))
        .and_then(|v| v.as_str())
        .map(|rate| {
            let mut parts = rate.split('/');
            let num: f64 = parts.next().and_then(|n| n.parse().ok()).unwrap_or(0.0);
            let den: f64 = parts.next().and_then(|d| d.parse().ok()).unwrap_or(1.0);
            if den > 0.0 {
                (num / den).round() as u32
            } else {
                0
            }
        })
        .unwrap_or(0);
    let duration = json
        .get("format")
        .and_then(|f| f.get("duration"))
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<f32>().ok());
    (width, height, fps, duration)
}

fn generate_video_thumbnail(video_path: &Path, thumb_out: &Path) -> bool {
    // Try frame at 1s first (avoids black fade-in frame 0); fallback to frame 0 for short clips.
    for seek in ["00:00:01", "00:00:00"] {
        let ok = silent_command("ffmpeg")
            .args(["-y", "-ss", seek, "-i"])
            .arg(video_path)
            .args(["-vframes", "1", "-vf", "scale=640:-2"])
            .arg(thumb_out)
            .output()
            .map(|o| o.status.success() && thumb_out.exists())
            .unwrap_or(false);
        if ok {
            return true;
        }
    }
    false
}

fn generate_image_thumbnail(img_path: &Path, thumb_out: &Path) -> bool {
    let Ok(img) = image::open(img_path) else {
        return false;
    };
    let thumb = img.thumbnail(640, 360);
    thumb.save(thumb_out).is_ok()
}

/// Real wallpaper import pipeline:
/// 1. Copies source file into `%LOCALAPPDATA%/Walllay/WalllayEngine/data/wallpapers/<id>/`
/// 2. Detects wallpaper type
/// 3. Extracts real resolution/FPS/duration metadata (via ffprobe or image crate)
/// 4. Generates real `thumbnail.png` from video frame or resized image
/// 5. Persists `manifest.json` inside the wallpaper directory
pub fn import_wallpaper_to_library(source: &Path, library_root: &Path) -> Result<WallpaperEntry, String> {
    let ext = source
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .ok_or_else(|| "File has no extension".to_string())?;
    let kind = WallpaperKind::from_extension(&ext)
        .ok_or_else(|| format!("Unsupported wallpaper format: .{ext}"))?;

    let id = format!("wp_{}", Uuid::new_v4().simple());
    let entry_dir = library_root.join(&id);
    fs::create_dir_all(&entry_dir).map_err(|e| format!("Failed creating library dir: {e}"))?;

    let dest_media = entry_dir.join(format!("media.{ext}"));
    fs::copy(source, &dest_media).map_err(|e| format!("Failed copying wallpaper file: {e}"))?;

    let title = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Imported Wallpaper")
        .replace(['_', '-'], " ");

    let size_mb = fs::metadata(&dest_media)
        .map(|m| (m.len() as f32) / (1024.0 * 1024.0))
        .unwrap_or(0.0);

    let thumb_path = entry_dir.join("thumbnail.png");
    let (width, height, fps, duration_sec, has_thumb) = match kind {
        WallpaperKind::Video => {
            let (w, h, f, d) = probe_video_metadata(&dest_media);
            let ok = generate_video_thumbnail(&dest_media, &thumb_path);
            (w, h, if f > 0 { f } else { 30 }, d, ok)
        }
        WallpaperKind::StaticImage
        | WallpaperKind::Gif
        | WallpaperKind::Apng
        | WallpaperKind::AnimatedWebp => {
            let (w, h) = image::image_dimensions(&dest_media).unwrap_or((0, 0));
            let ok = generate_image_thumbnail(&dest_media, &thumb_path);
            let default_fps = if matches!(kind, WallpaperKind::StaticImage) { 0 } else { 30 };
            (w, h, default_fps, None, ok)
        }
        _ => (0, 0, 60, None, false),
    };

    let resolution = if width > 0 && height > 0 {
        format!("{width}×{height}")
    } else {
        "Unknown".into()
    };
    let duration_label = duration_sec
        .map(format_duration)
        .unwrap_or_else(|| if matches!(kind, WallpaperKind::StaticImage) { "Static".into() } else { "Loop".into() });

    let entry = WallpaperEntry {
        id,
        title,
        category: kind.label().to_string(),
        kind,
        width,
        height,
        resolution,
        fps,
        duration_sec,
        duration_label,
        last_used: "Just imported".into(),
        author: "Local Library".into(),
        description: format!("{} wallpaper imported from local storage.", kind.label()),
        file_path: Some(dest_media),
        thumbnail_path: has_thumb.then_some(thumb_path),
        library_dir: Some(entry_dir.clone()),
        palette: [[22, 34, 48], [52, 84, 120], [12, 16, 22]],
        installed: true,
        size_mb,
    };

    let manifest_path = entry_dir.join("manifest.json");
    let json = serde_json::to_vec_pretty(&entry)
        .map_err(|e| format!("Failed serializing manifest: {e}"))?;
    fs::write(&manifest_path, json).map_err(|e| format!("Failed writing manifest: {e}"))?;

    tracing::info!(
        id = %entry.id,
        title = %entry.title,
        kind = entry.kind.label(),
        resolution = %entry.resolution,
        fps = entry.fps,
        has_thumb,
        "Imported wallpaper into library with real metadata & thumbnail"
    );
    Ok(entry)
}

/// Scans `%LOCALAPPDATA%/Walllay/WalllayEngine/data/wallpapers/*/manifest.json`
/// and returns all real installed library wallpapers.
pub fn scan_library(library_root: &Path) -> Vec<WallpaperEntry> {
    let mut entries = Vec::new();
    let Ok(read_dir) = fs::read_dir(library_root) else {
        return entries;
    };
    for item in read_dir.flatten() {
        let manifest = item.path().join("manifest.json");
        if manifest.exists() {
            if let Ok(raw) = fs::read_to_string(&manifest) {
                if let Ok(entry) = serde_json::from_str::<WallpaperEntry>(&raw) {
                    entries.push(entry);
                }
            }
        }
    }
    entries.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    entries
}

/// Removes an imported wallpaper and its generated thumbnail/manifest from disk.
pub fn remove_wallpaper_from_library(entry: &WallpaperEntry) -> Result<(), String> {
    if let Some(ref dir) = entry.library_dir {
        if dir.exists() {
            fs::remove_dir_all(dir).map_err(|e| format!("Failed removing wallpaper dir: {e}"))?;
        }
    }
    Ok(())
}

/// Kept empty by default so the library contains only real user-imported wallpapers
/// with real thumbnails — no fake placeholder cards.
pub fn starter_catalog() -> Vec<WallpaperEntry> {
    Vec::new()
}
