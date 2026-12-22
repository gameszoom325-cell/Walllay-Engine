use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlendMode {
    Normal,
    Screen,
    Additive,
    Multiply,
    Overlay,
}

impl BlendMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Screen => "Screen",
            Self::Additive => "Additive",
            Self::Multiply => "Multiply",
            Self::Overlay => "Overlay",
        }
    }

    pub const ALL: [Self; 5] = [
        Self::Normal,
        Self::Screen,
        Self::Additive,
        Self::Multiply,
        Self::Overlay,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayerKind {
    Camera,
    Mist,
    Water,
    Image,
    Particle,
    Shader,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneLayer {
    pub id: String,
    pub name: String,
    pub kind: LayerKind,
    pub visible: bool,
    pub x: f32,
    pub y: f32,
    pub opacity: f32,
    pub blend_mode: BlendMode,
    pub drift_speed: f32,
    pub parallax_depth: f32,
    pub track_start_sec: f32,
    pub track_end_sec: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneDocument {
    pub name: String,
    pub resolution: String,
    pub fps: u32,
    pub duration_sec: f32,
    pub current_time_sec: f32,
    pub playing: bool,
    pub layers: Vec<SceneLayer>,
}

impl Default for SceneDocument {
    fn default() -> Self {
        Self {
            name: "Alpine Mist — Scene".into(),
            resolution: "3840×2160".into(),
            fps: 60,
            duration_sec: 30.0,
            current_time_sec: 4.12,
            playing: false,
            layers: vec![
                SceneLayer {
                    id: "main-camera".into(),
                    name: "Main Camera".into(),
                    kind: LayerKind::Camera,
                    visible: true,
                    x: 0.0,
                    y: 0.0,
                    opacity: 1.0,
                    blend_mode: BlendMode::Normal,
                    drift_speed: 0.0,
                    parallax_depth: 0.08,
                    track_start_sec: 0.0,
                    track_end_sec: 30.0,
                },
                SceneLayer {
                    id: "drifting-mist".into(),
                    name: "Drifting Mist".into(),
                    kind: LayerKind::Mist,
                    visible: true,
                    x: 0.0,
                    y: 120.0,
                    opacity: 0.64,
                    blend_mode: BlendMode::Screen,
                    drift_speed: 0.35,
                    parallax_depth: 0.18,
                    track_start_sec: 0.0,
                    track_end_sec: 19.5,
                },
                SceneLayer {
                    id: "lake-surface".into(),
                    name: "Lake Surface".into(),
                    kind: LayerKind::Water,
                    visible: true,
                    x: 0.0,
                    y: 260.0,
                    opacity: 0.88,
                    blend_mode: BlendMode::Normal,
                    drift_speed: 0.22,
                    parallax_depth: 0.12,
                    track_start_sec: 0.0,
                    track_end_sec: 30.0,
                },
                SceneLayer {
                    id: "alpine-backdrop".into(),
                    name: "Alpine Backdrop".into(),
                    kind: LayerKind::Image,
                    visible: true,
                    x: 0.0,
                    y: 0.0,
                    opacity: 1.0,
                    blend_mode: BlendMode::Normal,
                    drift_speed: 0.0,
                    parallax_depth: 0.04,
                    track_start_sec: 0.0,
                    track_end_sec: 14.0,
                },
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesktopPetState {
    pub id: String,
    pub name: String,
    pub species: String,
    pub active: bool,
    pub animation: String,
    pub monitor: String,
    pub wander_taskbar: bool,
    pub sleep_idle: bool,
    pub click_to_drag: bool,
    pub window_edge_physics: bool,
    pub sound_effects: bool,
    pub scale_pct: f32,
    pub accent_rgb: [u8; 3],
}

pub fn starter_pets() -> Vec<DesktopPetState> {
    vec![
        DesktopPetState {
            id: "mochi".into(),
            name: "Mochi".into(),
            species: "Shiba Inu".into(),
            active: true,
            animation: "Idle".into(),
            monitor: "Display 1".into(),
            wander_taskbar: true,
            sleep_idle: true,
            click_to_drag: true,
            window_edge_physics: true,
            sound_effects: false,
            scale_pct: 100.0,
            accent_rgb: [212, 134, 72],
        },
        DesktopPetState {
            id: "bento".into(),
            name: "Bento".into(),
            species: "Tuxedo Cat".into(),
            active: false,
            animation: "Idle".into(),
            monitor: "Display 2".into(),
            wander_taskbar: true,
            sleep_idle: true,
            click_to_drag: true,
            window_edge_physics: true,
            sound_effects: false,
            scale_pct: 95.0,
            accent_rgb: [96, 108, 128],
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetState {
    pub id: String,
    pub title: String,
    pub enabled: bool,
    pub placement: String,
    pub primary_value: String,
    pub secondary_value: String,
}

pub fn starter_widgets() -> Vec<WidgetState> {
    vec![
        WidgetState {
            id: "clock".into(),
            title: "Clock".into(),
            enabled: true,
            placement: "Display 1 • Top Right".into(),
            primary_value: "09:42".into(),
            secondary_value: "Tuesday, Dec 22".into(),
        },
        WidgetState {
            id: "weather".into(),
            title: "Weather".into(),
            enabled: true,
            placement: "Display 1 • Top Left".into(),
            primary_value: "12°C".into(),
            secondary_value: "Partly Cloudy • Seattle".into(),
        },
        WidgetState {
            id: "music".into(),
            title: "Music & Spotify".into(),
            enabled: true,
            placement: "Display 1 • Bottom Left".into(),
            primary_value: "Midnight City".into(),
            secondary_value: "Spotify • Playing".into(),
        },
        WidgetState {
            id: "sysmon".into(),
            title: "CPU, GPU & RAM".into(),
            enabled: false,
            placement: "Disabled".into(),
            primary_value: "Live Telemetry".into(),
            secondary_value: "Updates every 2s".into(),
        },
        WidgetState {
            id: "calendar".into(),
            title: "Calendar".into(),
            enabled: false,
            placement: "Disabled".into(),
            primary_value: "Design Review".into(),
            secondary_value: "10:30 AM — 11:15 AM".into(),
        },
        WidgetState {
            id: "notes".into(),
            title: "Notes".into(),
            enabled: true,
            placement: "Display 2 • Top Right".into(),
            primary_value: "Quick Note".into(),
            secondary_value: "Export 4K loop for winter playlist before Friday.".into(),
        },
        WidgetState {
            id: "discord".into(),
            title: "Discord".into(),
            enabled: false,
            placement: "Disabled".into(),
            primary_value: "Voice Channel: Studio".into(),
            secondary_value: "3 members active".into(),
        },
        WidgetState {
            id: "rss".into(),
            title: "RSS Feed".into(),
            enabled: false,
            placement: "Disabled".into(),
            primary_value: "2 unread articles".into(),
            secondary_value: "Updated 12m ago".into(),
        },
    ]
}
