use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginEntry {
    pub id: String,
    pub name: String,
    pub version: String,
    pub update_version: Option<String>,
    pub description: String,
    pub permissions: Vec<String>,
    pub enabled: bool,
    pub verified: bool,
}

pub fn starter_plugins() -> Vec<PluginEntry> {
    vec![
        PluginEntry {
            id: "audio-spectrum-bridge".into(),
            name: "Audio Spectrum Bridge".into(),
            version: "2.4.1".into(),
            update_version: Some("2.5.0".into()),
            description: "Low-latency system audio capture for music-reactive wallpapers and desktop widgets.".into(),
            permissions: vec!["System Audio Loopback".into()],
            enabled: true,
            verified: true,
        },
        PluginEntry {
            id: "openweather-sync".into(),
            name: "OpenWeather Sync".into(),
            version: "1.8.0".into(),
            update_version: None,
            description: "Provides live temperature, daylight phase, and precipitation data for dynamic weather scenes.".into(),
            permissions: vec!["Network Access".into(), "Approximate Location".into()],
            enabled: true,
            verified: true,
        },
        PluginEntry {
            id: "spotify-now-playing".into(),
            name: "Spotify Now Playing".into(),
            version: "1.3.2".into(),
            update_version: None,
            description: "Reads current track title, artist, and album artwork for media widgets.".into(),
            permissions: vec!["Media Session Read".into()],
            enabled: true,
            verified: true,
        },
        PluginEntry {
            id: "discord-rich-presence".into(),
            name: "Discord Rich Presence".into(),
            version: "1.0.4".into(),
            update_version: None,
            description: "Optional integration to display active voice channel status on desktop widgets.".into(),
            permissions: vec!["Local IPC".into()],
            enabled: false,
            verified: true,
        },
    ]
}
