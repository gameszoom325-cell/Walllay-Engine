use std::path::Path;
use std::time::{Duration, Instant};

use sysinfo::{ProcessesToUpdate, System};
use walllay_audio::AudioReactiveEngine;
use walllay_core::{AppPaths, CoreError};
use walllay_media::{
    detect_media_capabilities, import_wallpaper_to_library, remove_wallpaper_from_library,
    scan_library, MediaCapabilities, WallpaperEntry,
};
use walllay_platform::{probe_platform, PlatformStatus};
use walllay_plugins::{starter_plugins, PluginEntry};
use walllay_renderer::{FramePacer, TransitionKind, TransitionState};
use walllay_scene::{starter_pets, starter_widgets, DesktopPetState, SceneDocument, WidgetState};
use walllay_settings::{AppSettings, FullscreenPolicy};

#[derive(Debug, Clone)]
pub struct TelemetrySnapshot {
    pub process_cpu_pct: f32,
    pub process_ram_mb: f32,
    pub total_ram_gb: f32,
    pub used_ram_gb: f32,
    pub current_fps: f32,
    pub frame_time_ms: f32,
    pub dropped_frames: u64,
    pub paused_reason: Option<String>,
}

pub struct WalllayRuntime {
    pub paths: AppPaths,
    pub settings: AppSettings,
    pub platform: PlatformStatus,
    pub media_caps: MediaCapabilities,
    pub catalog: Vec<WallpaperEntry>,
    pub pets: Vec<DesktopPetState>,
    pub widgets: Vec<WidgetState>,
    pub plugins: Vec<PluginEntry>,
    pub scene: SceneDocument,
    pub audio: AudioReactiveEngine,
    pub pacer: FramePacer,
    pub transition: TransitionState,
    pub telemetry: TelemetrySnapshot,
    sys: System,
    last_sys_poll: Instant,
    last_platform_poll: Instant,
    last_playlist_switch: Instant,
    dirty_settings: bool,
    status_toast: Option<(String, Instant)>,
}

impl WalllayRuntime {
    pub fn bootstrap() -> Result<Self, CoreError> {
        let paths = AppPaths::discover()?;
        paths.ensure_dirs()?;
        let settings = AppSettings::load_or_default(&paths.settings_file);
        let platform = probe_platform();
        let media_caps = detect_media_capabilities();
        let catalog = scan_library(&paths.wallpapers_dir);
        let pets = starter_pets();
        let widgets = starter_widgets();
        let plugins = starter_plugins();
        let scene = SceneDocument::default();
        let pacer = FramePacer::new(settings.global_fps_limit);

        let mut sys = System::new();
        sys.refresh_memory();
        let pid = sysinfo::get_current_pid().ok();
        if let Some(p) = pid {
            sys.refresh_processes(ProcessesToUpdate::Some(&[p]), true);
        }

        let total_ram_gb = sys.total_memory() as f32 / (1024.0 * 1024.0 * 1024.0);
        let used_ram_gb = sys.used_memory() as f32 / (1024.0 * 1024.0 * 1024.0);
        let process_ram_mb = pid
            .and_then(|p| sys.process(p))
            .map(|proc| proc.memory() as f32 / (1024.0 * 1024.0))
            .unwrap_or(0.0);

        tracing::info!(
            monitors = platform.monitors.len(),
            strategy = platform.attachment_strategy.label(),
            ffmpeg = media_caps.ffmpeg_available,
            active_wallpaper = ?settings.active_wallpaper_id,
            "Walllay runtime bootstrapped"
        );

        Ok(Self {
            paths,
            settings,
            platform,
            media_caps,
            catalog,
            pets,
            widgets,
            plugins,
            scene,
            audio: AudioReactiveEngine::default(),
            pacer,
            transition: TransitionState::default(),
            telemetry: TelemetrySnapshot {
                process_cpu_pct: 0.2,
                process_ram_mb,
                total_ram_gb,
                used_ram_gb,
                current_fps: 60.0,
                frame_time_ms: 16.6,
                dropped_frames: 0,
                paused_reason: None,
            },
            sys,
            last_sys_poll: Instant::now(),
            last_platform_poll: Instant::now(),
            last_playlist_switch: Instant::now(),
            dirty_settings: false,
            status_toast: None,
        })
    }

    pub fn active_wallpaper(&self) -> Option<&WallpaperEntry> {
        let id = self.settings.active_wallpaper_id.as_deref()?;
        self.catalog.iter().find(|w| w.id == id)
    }

    pub fn apply_wallpaper(&mut self, id: &str) {
        if let Some(entry) = self.catalog.iter().find(|w| w.id == id).cloned() {
            self.settings.active_wallpaper_id = Some(id.to_string());
            self.settings.active_wallpaper_path = entry
                .file_path
                .as_ref()
                .map(|p| p.to_string_lossy().to_string());
            self.settings.active_paused = false;
            self.transition.trigger(if self.settings.playlist.crossfade_transition {
                TransitionKind::Crossfade
            } else {
                TransitionKind::None
            });
            self.dirty_settings = true;
            // Persist immediately and kick the background desktop runtime
            if let Err(err) = self.settings.save(&self.paths.settings_file) {
                tracing::error!(error = %err, "Failed to persist settings on apply");
            } else {
                self.dirty_settings = false;
            }
            self.ensure_background_runtime();
            if let Some(w) = self.catalog.iter().find(|w| w.id == id) {
                self.notify(format!("Applied \"{}\" to desktop", w.title));
            }
            tracing::info!(wallpaper_id = id, "Wallpaper applied");
        }
    }

    pub fn toggle_pause(&mut self) {
        self.settings.active_paused = !self.settings.active_paused;
        self.dirty_settings = true;
        let msg = if self.settings.active_paused {
            "Playback paused"
        } else {
            "Playback resumed"
        };
        self.notify(msg);
    }

    pub fn import_local_file(&mut self, path: &Path) -> bool {
        match import_wallpaper_to_library(path, &self.paths.wallpapers_dir) {
            Ok(entry) => {
                let id = entry.id.clone();
                let title = entry.title.clone();
                self.catalog.insert(0, entry);
                self.apply_wallpaper(&id);
                self.notify(format!("Imported \"{title}\""));
                true
            }
            Err(err) => {
                tracing::error!(error = %err, path = %path.display(), "Wallpaper import failed");
                self.notify(format!("Import failed: {err}"));
                false
            }
        }
    }

    pub fn remove_wallpaper(&mut self, id: &str) {
        if let Some(pos) = self.catalog.iter().position(|w| w.id == id) {
            let entry = self.catalog.remove(pos);
            let title = entry.title.clone();
            if let Err(err) = remove_wallpaper_from_library(&entry) {
                tracing::error!(error = %err, id = %id, "Failed removing wallpaper from disk");
            }
            if self.settings.active_wallpaper_id.as_deref() == Some(id) {
                self.settings.active_wallpaper_id = None;
                self.settings.active_wallpaper_path = None;
                self.dirty_settings = true;
            }
            self.settings.favorites.retain(|f| f != id);
            self.settings.playlist.queue.retain(|q| q != id);
            self.dirty_settings = true;
            self.notify(format!("Removed \"{title}\""));
        }
    }

    pub fn mark_settings_dirty(&mut self) {
        self.pacer.set_target_fps(self.settings.global_fps_limit);
        self.dirty_settings = true;
    }

    pub fn notify(&mut self, message: impl Into<String>) {
        self.status_toast = Some((message.into(), Instant::now()));
    }

    pub fn active_toast(&self) -> Option<&str> {
        let (msg, ts) = self.status_toast.as_ref()?;
        if ts.elapsed() < Duration::from_secs(3) {
            Some(msg.as_str())
        } else {
            None
        }
    }

    pub fn tick(&mut self, dt_secs: f32) {
        self.transition.step(dt_secs);

        // Refresh clock widget text lazily once per second
        if self.last_sys_poll.elapsed() >= Duration::from_secs(2) {
            self.last_sys_poll = Instant::now();
            self.sys.refresh_memory();
            let pid = sysinfo::get_current_pid().ok();
            if let Some(p) = pid {
                self.sys.refresh_processes(ProcessesToUpdate::Some(&[p]), true);
                if let Some(proc) = self.sys.process(p) {
                    self.telemetry.process_ram_mb = proc.memory() as f32 / (1024.0 * 1024.0);
                    self.telemetry.process_cpu_pct = proc.cpu_usage();
                }
            }
            self.telemetry.used_ram_gb =
                self.sys.used_memory() as f32 / (1024.0 * 1024.0 * 1024.0);

            if let Some(clock) = self.widgets.iter_mut().find(|w| w.id == "clock") {
                let now = chrono::Local::now();
                clock.primary_value = now.format("%H:%M").to_string();
                clock.secondary_value = now.format("%A, %b %e").to_string();
            }
        }

        // Low-frequency platform check (avoid busy polling!)
        if self.last_platform_poll.elapsed() >= Duration::from_secs(3) {
            self.last_platform_poll = Instant::now();
            self.platform = probe_platform();
            let auto_reason = if self.settings.active_paused {
                Some("Manually paused".into())
            } else if self.settings.pause_on_battery && self.platform.is_on_battery {
                Some("Paused (On battery power)".into())
            } else if self.platform.fullscreen_app_active
                && !matches!(
                    self.settings.pause_on_fullscreen,
                    FullscreenPolicy::KeepRunning
                )
            {
                Some("Paused (Fullscreen window active)".into())
            } else {
                None
            };
            self.telemetry.paused_reason = auto_reason;
        }

        // Playlist rotation check
        if !self.settings.active_paused && !self.settings.playlist.queue.is_empty() {
            let interval =
                Duration::from_secs(self.settings.playlist.interval_minutes.max(1) as u64 * 60);
            if self.last_playlist_switch.elapsed() >= interval {
                self.last_playlist_switch = Instant::now();
                let current_idx = self
                    .settings
                    .active_wallpaper_id
                    .as_ref()
                    .and_then(|id| self.settings.playlist.queue.iter().position(|q| q == id))
                    .unwrap_or(0);
                let next_idx = (current_idx + 1) % self.settings.playlist.queue.len();
                let next_id = self.settings.playlist.queue[next_idx].clone();
                self.apply_wallpaper(&next_id);
            }
        }

        // Scene timeline playback
        if self.scene.playing {
            self.scene.current_time_sec += dt_secs;
            if self.scene.current_time_sec >= self.scene.duration_sec {
                self.scene.current_time_sec = 0.0;
            }
        }

        // Persist settings lazily when modified
        if self.dirty_settings {
            if let Err(err) = self.settings.save(&self.paths.settings_file) {
                tracing::error!(error = %err, "Failed to persist settings");
            }
            self.dirty_settings = false;
        }

        let stats = self
            .pacer
            .stats(self.settings.hdr_enabled, 0);
        self.telemetry.current_fps = if self.telemetry.paused_reason.is_some() {
            0.0
        } else {
            stats.current_fps
        };
        self.telemetry.frame_time_ms = stats.frame_time_ms;
        self.telemetry.dropped_frames = stats.dropped_frames;
    }

    /// Spawns the headless `walllay-runtime.exe` background process (detached, no console)
    /// if located next to the UI executable. Single-instance mutex ensures no duplicates.
    pub fn ensure_background_runtime(&self) {
        if let Ok(cur_exe) = std::env::current_exe() {
            if let Some(dir) = cur_exe.parent() {
                let rt = dir.join("walllay-runtime.exe");
                if rt.exists() {
                    let mut cmd = std::process::Command::new(&rt);
                    #[cfg(windows)]
                    {
                        use std::os::windows::process::CommandExt;
                        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                        const DETACHED_PROCESS: u32 = 0x0000_0008;
                        cmd.creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS);
                    }
                    let _ = cmd.spawn();
                }
            }
        }
    }

    pub fn shutdown(&mut self) {
        if let Err(err) = self.settings.save(&self.paths.settings_file) {
            tracing::error!(error = %err, "Failed saving settings during shutdown");
        }
        tracing::info!("Walllay runtime shut down cleanly");
    }
}
