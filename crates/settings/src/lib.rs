use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use walllay_core::{write_atomic, CoreError};

pub const SETTINGS_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FullscreenPolicy {
    KeepRunning,
    Pause,
    StopFreeMemory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorGradePreset {
    Natural,
    Warm,
    Cool,
    Monochrome,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayAssignment {
    pub monitor_id: String,
    pub wallpaper_id: Option<String>,
    pub paused: bool,
    pub fps_limit: u32,
    pub volume: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppRule {
    pub id: String,
    pub name: String,
    pub description: String,
    pub enabled: bool,
    pub executable_pattern: String,
    pub action: FullscreenPolicy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistConfig {
    pub shuffle: bool,
    pub interval_minutes: u32,
    pub crossfade_transition: bool,
    pub active_display_index: usize,
    pub queue: Vec<String>,
}

impl Default for PlaylistConfig {
    fn default() -> Self {
        Self {
            shuffle: true,
            interval_minutes: 30,
            crossfade_transition: true,
            active_display_index: 0,
            queue: vec![
                "nordic-twilight".into(),
                "kyoto-rain".into(),
                "sahara-dusk".into(),
                "redwood-morning".into(),
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallpaperCustomization {
    pub color_grade: ColorGradePreset,
    pub brightness: f32,
    pub blur_px: f32,
    pub playback_speed: f32,
    pub volume: f32,
    pub fps_limit: u32,
    pub seamless_loop: bool,
    pub random_start: bool,
    pub mouse_parallax: bool,
    pub audio_reactive: bool,
}

impl Default for WallpaperCustomization {
    fn default() -> Self {
        Self {
            color_grade: ColorGradePreset::Natural,
            brightness: 0.92,
            blur_px: 0.0,
            playback_speed: 1.0,
            volume: 0.35,
            fps_limit: 60,
            seamless_loop: true,
            random_start: false,
            mouse_parallax: true,
            audio_reactive: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub schema_version: u32,
    pub launch_at_login: bool,
    pub language: String,
    pub downloads_folder: String,
    pub pause_on_fullscreen: FullscreenPolicy,
    pub pause_on_battery: bool,
    pub hardware_video_accel: bool,
    pub hdr_enabled: bool,
    pub overlay_mode_enabled: bool,
    pub transparent_widgets_enabled: bool,
    pub global_fps_limit: u32,
    pub auto_throttle: bool,
    pub telemetry_opt_in: bool,
    pub selected_theme: String,
    pub active_wallpaper_id: Option<String>,
    #[serde(default)]
    pub active_wallpaper_path: Option<String>,
    pub active_paused: bool,
    pub favorites: Vec<String>,
    pub assignments: HashMap<String, DisplayAssignment>,
    pub customization: HashMap<String, WallpaperCustomization>,
    pub playlist: PlaylistConfig,
    pub app_rules: Vec<AppRule>,
}

impl Default for AppSettings {
    fn default() -> Self {
        let mut custom = HashMap::new();
        custom.insert("kyoto-rain".to_string(), WallpaperCustomization::default());
        Self {
            schema_version: SETTINGS_SCHEMA_VERSION,
            launch_at_login: true,
            language: "English (US)".to_string(),
            downloads_folder: "%LOCALAPPDATA%\\WalllayEngine\\wallpapers".to_string(),
            pause_on_fullscreen: FullscreenPolicy::Pause,
            pause_on_battery: true,
            hardware_video_accel: true,
            hdr_enabled: false,
            overlay_mode_enabled: false,
            transparent_widgets_enabled: true,
            global_fps_limit: 60,
            auto_throttle: true,
            telemetry_opt_in: false,
            selected_theme: "Obsidian Dark".to_string(),
            active_wallpaper_id: Some("nordic-twilight".to_string()),
            active_wallpaper_path: None,
            active_paused: false,
            favorites: vec!["nordic-twilight".to_string()],
            assignments: HashMap::new(),
            customization: custom,
            playlist: PlaylistConfig::default(),
            app_rules: vec![
                AppRule {
                    id: "steam-games".into(),
                    name: "Steam & Fullscreen Games".into(),
                    description: "Pause all wallpapers & pets".into(),
                    enabled: true,
                    executable_pattern: "*.exe (fullscreen)".into(),
                    action: FullscreenPolicy::Pause,
                },
                AppRule {
                    id: "night-hours".into(),
                    name: "Night Hours (21:00 - 06:00)".into(),
                    description: "Switch to low-brightness dark scenes".into(),
                    enabled: true,
                    executable_pattern: "schedule:21:00-06:00".into(),
                    action: FullscreenPolicy::KeepRunning,
                },
            ],
        }
    }
}

impl AppSettings {
    pub fn load_or_default(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(raw) => match serde_json::from_str::<Self>(&raw) {
                Ok(mut settings) => {
                    if settings.schema_version < SETTINGS_SCHEMA_VERSION {
                        settings.schema_version = SETTINGS_SCHEMA_VERSION;
                    }
                    settings
                }
                Err(err) => {
                    tracing::warn!(error = %err, path = %path.display(), "Corrupt settings file; falling back to backup or defaults");
                    let bak = path.with_extension("bak");
                    if let Ok(bak_raw) = fs::read_to_string(&bak) {
                        if let Ok(recovered) = serde_json::from_str::<Self>(&bak_raw) {
                            tracing::info!(path = %bak.display(), "Recovered settings from backup");
                            return recovered;
                        }
                    }
                    Self::default()
                }
            },
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), CoreError> {
        let json = serde_json::to_vec_pretty(self)?;
        write_atomic(path, &json)?;
        tracing::debug!(path = %path.display(), "Settings persisted atomically");
        Ok(())
    }

    pub fn is_favorite(&self, id: &str) -> bool {
        self.favorites.iter().any(|f| f == id)
    }

    pub fn toggle_favorite(&mut self, id: &str) {
        if let Some(idx) = self.favorites.iter().position(|f| f == id) {
            self.favorites.remove(idx);
        } else {
            self.favorites.push(id.to_string());
        }
    }

    pub fn customization_for(&self, id: &str) -> WallpaperCustomization {
        self.customization.get(id).cloned().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn settings_round_trip() {
        let dir = std::env::temp_dir().join(format!("walllay-settings-{}", Uuid::new_v4()));
        let path = dir.join("settings.json");
        let mut s = AppSettings::default();
        s.global_fps_limit = 120;
        s.toggle_favorite("kyoto-rain");
        s.save(&path).unwrap();

        let loaded = AppSettings::load_or_default(&path);
        assert_eq!(loaded.global_fps_limit, 120);
        assert!(loaded.is_favorite("kyoto-rain"));
        let _ = fs::remove_dir_all(&dir);
    }
}
