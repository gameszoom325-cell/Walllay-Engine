use serde::{Deserialize, Serialize};

/// Normalized stereo FFT / audio-reactive snapshot.
/// Ready to be fed by WASAPI loopback capture without changing downstream consumers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioSnapshot {
    pub bands: Vec<f32>,
    pub bass_energy: f32,
    pub beat_detected: bool,
    pub capture_active: bool,
    pub source_label: String,
}

impl Default for AudioSnapshot {
    fn default() -> Self {
        Self {
            bands: vec![0.0; 16],
            bass_energy: 0.0,
            beat_detected: false,
            capture_active: false,
            source_label: "Idle (no loopback active)".into(),
        }
    }
}

pub struct AudioReactiveEngine {
    smoothing: f32,
    enabled: bool,
    snapshot: AudioSnapshot,
}

impl Default for AudioReactiveEngine {
    fn default() -> Self {
        Self {
            smoothing: 0.82,
            enabled: false,
            snapshot: AudioSnapshot::default(),
        }
    }
}

impl AudioReactiveEngine {
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        self.snapshot.capture_active = enabled;
        self.snapshot.source_label = if enabled {
            "Audio Reactive Ready".into()
        } else {
            "Idle (disabled)".into()
        };
        if !enabled {
            self.snapshot.bands.fill(0.0);
            self.snapshot.bass_energy = 0.0;
            self.snapshot.beat_detected = false;
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn snapshot(&self) -> &AudioSnapshot {
        &self.snapshot
    }

    /// Updates bands from an external FFT buffer with exponential smoothing.
    pub fn ingest_bands(&mut self, raw: &[f32]) {
        if !self.enabled || raw.is_empty() {
            return;
        }
        if self.snapshot.bands.len() != raw.len() {
            self.snapshot.bands.resize(raw.len(), 0.0);
        }
        for (dst, &src) in self.snapshot.bands.iter_mut().zip(raw.iter()) {
            *dst = *dst * self.smoothing + src.clamp(0.0, 1.0) * (1.0 - self.smoothing);
        }
        let bass_count = 3.min(self.snapshot.bands.len());
        let bass: f32 = self.snapshot.bands[..bass_count].iter().sum::<f32>() / bass_count as f32;
        self.snapshot.beat_detected = bass > self.snapshot.bass_energy + 0.14 && bass > 0.35;
        self.snapshot.bass_energy = bass;
    }
}
