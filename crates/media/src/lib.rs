use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use walllay_core::WallpaperKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallpaperEntry {
    pub id: String,
    pub title: String,
    pub category: String,
    pub kind: WallpaperKind,
    pub resolution: String,
    pub fps: u32,
    pub last_used: String,
    pub author: String,
    pub description: String,
    pub file_path: Option<PathBuf>,
    pub palette: [[u8; 3]; 3],
    pub installed: bool,
    pub size_mb: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaCapabilities {
    pub ffmpeg_available: bool,
    pub hw_decode_label: String,
    pub supported_extensions: Vec<String>,
}

/// Probes whether `ffmpeg` is available on PATH without ever spawning a console window.
pub fn detect_media_capabilities() -> MediaCapabilities {
    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-version");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let ffmpeg_available = cmd.output().map(|o| o.status.success()).unwrap_or(false);
    MediaCapabilities {
        ffmpeg_available,
        hw_decode_label: if ffmpeg_available {
            "FFmpeg + D3D12VA/DXVA Ready".into()
        } else {
            "Native Image/GIF/WebP (Install FFmpeg for HW video)".into()
        },
        supported_extensions: vec![
            "png", "jpg", "jpeg", "bmp", "webp", "gif", "apng", "mp4", "mkv", "webm", "mov",
            "avi", "lottie", "json", "html", "wgsl", "anima",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
    }
}

/// Validates and classifies a user-imported wallpaper file.
pub fn inspect_import_file(path: &Path) -> Option<WallpaperEntry> {
    let ext = path.extension()?.to_str()?;
    let kind = WallpaperKind::from_extension(ext)?;
    let title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Imported Wallpaper")
        .replace(['_', '-'], " ");
    let resolution = if matches!(kind, WallpaperKind::StaticImage | WallpaperKind::Gif | WallpaperKind::AnimatedWebp) {
        image::image_dimensions(path)
            .map(|(w, h)| format!("{w}×{h}"))
            .unwrap_or_else(|_| "Unknown".to_string())
    } else {
        "Adaptive".to_string()
    };
    let size_mb = std::fs::metadata(path)
        .map(|m| (m.len() as f32) / (1024.0 * 1024.0))
        .unwrap_or(0.0);

    Some(WallpaperEntry {
        id: format!("local-{}", title.to_lowercase().replace(' ', "-")),
        title,
        category: "Local".into(),
        kind,
        resolution,
        fps: match kind {
            WallpaperKind::StaticImage => 0,
            _ => 60,
        },
        last_used: "Just imported".into(),
        author: "Local File".into(),
        description: format!("Imported {} wallpaper from local storage.", kind.label()),
        file_path: Some(path.to_path_buf()),
        palette: [[26, 48, 72], [58, 92, 128], [16, 20, 28]],
        installed: true,
        size_mb,
    })
}

/// Built-in curated starter catalog mirroring the supplied UI design.
pub fn starter_catalog() -> Vec<WallpaperEntry> {
    vec![
        WallpaperEntry {
            id: "nordic-twilight".into(),
            title: "Nordic Twilight".into(),
            category: "Nature".into(),
            kind: WallpaperKind::Scene2D,
            resolution: "3840×2160".into(),
            fps: 60,
            last_used: "18 minutes ago".into(),
            author: "Walllay Originals".into(),
            description: "Misty alpine lake with subtle drifting fog, twilight reflection, and low-contrast ambient motion designed for focused workspaces.".into(),
            file_path: None,
            palette: [[18, 36, 44], [52, 82, 92], [11, 17, 22]],
            installed: true,
            size_mb: 14.2,
        },
        WallpaperEntry {
            id: "kyoto-rain".into(),
            title: "Kyoto Rain".into(),
            category: "Ambient".into(),
            kind: WallpaperKind::Video,
            resolution: "3840×2160".into(),
            fps: 60,
            last_used: "2 hours ago".into(),
            author: "Kuro Visuals".into(),
            description: "Warm lantern-lit alley during evening rain with wet stone reflections and optional audio-reactive drizzle.".into(),
            file_path: None,
            palette: [[44, 24, 16], [194, 108, 42], [18, 16, 22]],
            installed: true,
            size_mb: 28.6,
        },
        WallpaperEntry {
            id: "sahara-dusk".into(),
            title: "Sahara Dusk".into(),
            category: "Minimal".into(),
            kind: WallpaperKind::StaticImage,
            resolution: "3840×2160".into(),
            fps: 60,
            last_used: "Yesterday".into(),
            author: "Dune Lab".into(),
            description: "Sculpted golden desert ridges bathed in late afternoon light with crisp minimal contrast.".into(),
            file_path: None,
            palette: [[148, 102, 54], [218, 168, 102], [28, 22, 18]],
            installed: true,
            size_mb: 6.4,
        },
        WallpaperEntry {
            id: "orbital-horizon".into(),
            title: "Orbital Horizon".into(),
            category: "Space".into(),
            kind: WallpaperKind::Shader,
            resolution: "5120×2880".into(),
            fps: 60,
            last_used: "3 days ago".into(),
            author: "Helios FX".into(),
            description: "Low-Earth orbit curvature illuminated by atmospheric scatter and night city lights.".into(),
            file_path: None,
            palette: [[10, 26, 56], [56, 138, 245], [5, 7, 14]],
            installed: true,
            size_mb: 9.8,
        },
        WallpaperEntry {
            id: "redwood-morning".into(),
            title: "Redwood Morning".into(),
            category: "Nature".into(),
            kind: WallpaperKind::Scene2D,
            resolution: "3840×2160".into(),
            fps: 60,
            last_used: "5 days ago".into(),
            author: "Canopy Studio".into(),
            description: "Sunbeams piercing through ancient coastal redwoods with gentle volumetric dust drift.".into(),
            file_path: None,
            palette: [[36, 46, 28], [132, 118, 72], [14, 18, 12]],
            installed: true,
            size_mb: 16.5,
        },
        WallpaperEntry {
            id: "obsidian-silk".into(),
            title: "Obsidian Silk".into(),
            category: "Minimal".into(),
            kind: WallpaperKind::Shader,
            resolution: "3840×2160".into(),
            fps: 120,
            last_used: "1 week ago".into(),
            author: "Form & Light".into(),
            description: "Flowing monochrome carbon ribbons engineered for high-refresh OLED monitors.".into(),
            file_path: None,
            palette: [[28, 28, 32], [86, 86, 94], [10, 10, 12]],
            installed: true,
            size_mb: 4.1,
        },
    ]
}
