use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use chrono::{DateTime, Utc};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::prelude::*;
use tracing_subscriber::{fmt, EnvFilter};
use uuid::Uuid;

pub const APP_NAME: &str = "Walllay Engine";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Error, Debug)]
pub enum CoreError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Path resolution error: {0}")]
    PathError(String),
    #[error("Not found: {0}")]
    NotFound(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WallpaperId(pub Uuid);

impl WallpaperId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for WallpaperId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for WallpaperId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WallpaperKind {
    StaticImage,
    Video,
    Gif,
    Apng,
    AnimatedWebp,
    Lottie,
    Html,
    WebGl,
    WebGpu,
    Shader,
    Scene2D,
    Scene3D,
    Interactive,
}

impl WallpaperKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::StaticImage => "Static Image",
            Self::Video => "Video",
            Self::Gif => "GIF",
            Self::Apng => "APNG",
            Self::AnimatedWebp => "Animated WebP",
            Self::Lottie => "Lottie",
            Self::Html => "HTML",
            Self::WebGl => "WebGL",
            Self::WebGpu => "WebGPU",
            Self::Shader => "Shader",
            Self::Scene2D => "2D Scene",
            Self::Scene3D => "3D Scene",
            Self::Interactive => "Interactive",
        }
    }

    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_ascii_lowercase().as_str() {
            "png" | "jpg" | "jpeg" | "bmp" | "tga" | "tiff" => Some(Self::StaticImage),
            "mp4" | "mkv" | "webm" | "mov" | "avi" | "m4v" => Some(Self::Video),
            "gif" => Some(Self::Gif),
            "apng" => Some(Self::Apng),
            "webp" => Some(Self::AnimatedWebp),
            "json" | "lottie" => Some(Self::Lottie),
            "html" | "htm" => Some(Self::Html),
            "wgsl" | "hlsl" | "glsl" | "frag" => Some(Self::Shader),
            "anima" => Some(Self::Scene2D),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppPaths {
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub logs_dir: PathBuf,
    pub crash_logs_dir: PathBuf,
    pub wallpapers_dir: PathBuf,
    pub settings_file: PathBuf,
}

impl AppPaths {
    pub fn discover() -> Result<Self, CoreError> {
        let proj = ProjectDirs::from("com", "Walllay", "WalllayEngine")
            .ok_or_else(|| CoreError::PathError("Unable to locate OS app directories".into()))?;
        let config_dir = proj.config_dir().to_path_buf();
        let data_dir = proj.data_local_dir().to_path_buf();
        let cache_dir = proj.cache_dir().to_path_buf();
        let logs_dir = data_dir.join("logs");
        let crash_logs_dir = logs_dir.join("crashes");
        let wallpapers_dir = data_dir.join("wallpapers");
        let settings_file = config_dir.join("settings.json");

        Ok(Self {
            config_dir,
            data_dir,
            cache_dir,
            logs_dir,
            crash_logs_dir,
            wallpapers_dir,
            settings_file,
        })
    }

    pub fn ensure_dirs(&self) -> Result<(), CoreError> {
        for dir in [
            &self.config_dir,
            &self.data_dir,
            &self.cache_dir,
            &self.logs_dir,
            &self.crash_logs_dir,
            &self.wallpapers_dir,
        ] {
            fs::create_dir_all(dir)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrashReport {
    pub timestamp: DateTime<Utc>,
    pub version: String,
    pub message: String,
    pub location: String,
    pub backtrace: String,
}

static LOG_GUARD: OnceLock<WorkerGuard> = OnceLock::new();

/// Initializes structured file + stderr/release logging and installs a panic hook
/// that writes structured crash logs without crashing silently.
pub fn init_logging(paths: &AppPaths) -> Result<(), CoreError> {
    paths.ensure_dirs()?;

    let log_name = if cfg!(debug_assertions) {
        "walllay-debug.log"
    } else {
        "walllay-release.log"
    };

    let file_appender = tracing_appender::rolling::daily(&paths.logs_dir, log_name);
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);
    let _ = LOG_GUARD.set(guard);

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| {
            if cfg!(debug_assertions) {
                EnvFilter::new("info,walllay=debug")
            } else {
                EnvFilter::new("info")
            }
        });

    let file_layer = fmt::layer()
        .with_writer(non_blocking)
        .with_ansi(false)
        .with_target(true)
        .with_level(true);

    let subscriber = tracing_subscriber::registry().with(filter).with(file_layer);
    let _ = tracing::subscriber::set_global_default(subscriber);

    install_panic_hook(paths.crash_logs_dir.clone());
    tracing::info!(
        app = APP_NAME,
        version = APP_VERSION,
        debug = cfg!(debug_assertions),
        logs_dir = %paths.logs_dir.display(),
        "Structured logging initialized"
    );
    Ok(())
}

fn install_panic_hook(crash_dir: PathBuf) {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let message = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| (*s).to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "Unknown panic payload".to_string());
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown".to_string());

        let report = CrashReport {
            timestamp: Utc::now(),
            version: APP_VERSION.to_string(),
            message: message.clone(),
            location: location.clone(),
            backtrace: format!("{:?}", std::backtrace::Backtrace::force_capture()),
        };

        let _ = fs::create_dir_all(&crash_dir);
        let filename = format!("crash-{}.json", report.timestamp.format("%Y%m%d-%H%M%S"));
        let path = crash_dir.join(filename);
        if let Ok(json) = serde_json::to_string_pretty(&report) {
            let _ = fs::write(&path, json);
        }

        tracing::error!(
            location = %location,
            message = %message,
            crash_log = %path.display(),
            "Application panic captured"
        );
        prev(info);
    }));
}

pub fn write_atomic(path: &Path, contents: &[u8]) -> Result<(), CoreError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    let bak = path.with_extension("bak");
    fs::write(&tmp, contents)?;
    if path.exists() {
        let _ = fs::copy(path, &bak);
    }
    if fs::rename(&tmp, path).is_err() {
        let _ = fs::remove_file(path);
        fs::rename(&tmp, path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_wallpaper_extensions() {
        assert_eq!(WallpaperKind::from_extension("png"), Some(WallpaperKind::StaticImage));
        assert_eq!(WallpaperKind::from_extension("MP4"), Some(WallpaperKind::Video));
        assert_eq!(WallpaperKind::from_extension("gif"), Some(WallpaperKind::Gif));
        assert_eq!(WallpaperKind::from_extension("webp"), Some(WallpaperKind::AnimatedWebp));
        assert_eq!(WallpaperKind::from_extension("html"), Some(WallpaperKind::Html));
        assert_eq!(WallpaperKind::from_extension("wgsl"), Some(WallpaperKind::Shader));
        assert_eq!(WallpaperKind::from_extension("lottie"), Some(WallpaperKind::Lottie));
        assert_eq!(WallpaperKind::from_extension("exe"), None);
    }

    #[test]
    fn atomic_write_creates_file_and_backup() {
        let dir = std::env::temp_dir().join(format!("walllay-core-test-{}", Uuid::new_v4()));
        let file = dir.join("config.json");
        write_atomic(&file, b"{\"v\":1}").unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "{\"v\":1}");
        write_atomic(&file, b"{\"v\":2}").unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "{\"v\":2}");
        assert_eq!(fs::read_to_string(file.with_extension("bak")).unwrap(), "{\"v\":1}");
        let _ = fs::remove_dir_all(&dir);
    }
}
