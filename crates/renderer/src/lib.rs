use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GraphicsBackend {
    DirectX12,
    Vulkan,
    Auto,
}

impl GraphicsBackend {
    pub fn label(self) -> &'static str {
        match self {
            Self::DirectX12 => "DirectX 12",
            Self::Vulkan => "Vulkan",
            Self::Auto => "Auto (DX12 Preferred)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransitionKind {
    None,
    Crossfade,
    SoftWipe,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RendererStats {
    pub backend: GraphicsBackend,
    pub target_fps: u32,
    pub current_fps: f32,
    pub frame_time_ms: f32,
    pub dropped_frames: u64,
    pub hdr_active: bool,
    pub device_recoveries: u32,
}

pub struct FramePacer {
    target_fps: u32,
    last_frame: Instant,
    smoothed_fps: f32,
    last_frame_ms: f32,
    dropped_frames: u64,
}

impl FramePacer {
    pub fn new(target_fps: u32) -> Self {
        let clamped = target_fps.clamp(1, 240);
        Self {
            target_fps: clamped,
            last_frame: Instant::now(),
            smoothed_fps: clamped as f32,
            last_frame_ms: 1000.0 / clamped as f32,
            dropped_frames: 0,
        }
    }

    pub fn set_target_fps(&mut self, fps: u32) {
        self.target_fps = fps.clamp(1, 240);
    }

    pub fn target_fps(&self) -> u32 {
        self.target_fps
    }

    pub fn recommended_repaint_delay(&self) -> Duration {
        Duration::from_secs_f64(1.0 / self.target_fps.max(1) as f64)
    }

    pub fn tick(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame);
        self.last_frame = now;
        let ms = (dt.as_secs_f32() * 1000.0).max(0.1);
        self.last_frame_ms = ms;
        let inst_fps = (1000.0 / ms).min(360.0);
        self.smoothed_fps = self.smoothed_fps * 0.85 + inst_fps * 0.15;
        let budget_ms = 1000.0 / self.target_fps.max(1) as f32;
        if ms > budget_ms * 1.9 {
            self.dropped_frames = self.dropped_frames.saturating_add(1);
        }
    }

    pub fn stats(&self, hdr_active: bool, device_recoveries: u32) -> RendererStats {
        RendererStats {
            backend: GraphicsBackend::DirectX12,
            target_fps: self.target_fps,
            current_fps: self.smoothed_fps,
            frame_time_ms: self.last_frame_ms,
            dropped_frames: self.dropped_frames,
            hdr_active,
            device_recoveries,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TransitionState {
    pub kind: TransitionKind,
    pub progress: f32,
    pub duration_secs: f32,
    pub active: bool,
}

impl Default for TransitionState {
    fn default() -> Self {
        Self {
            kind: TransitionKind::Crossfade,
            progress: 1.0,
            duration_secs: 0.35,
            active: false,
        }
    }
}

impl TransitionState {
    pub fn trigger(&mut self, kind: TransitionKind) {
        self.kind = kind;
        self.progress = 0.0;
        self.active = !matches!(kind, TransitionKind::None);
    }

    pub fn step(&mut self, dt_secs: f32) {
        if !self.active {
            return;
        }
        self.progress = (self.progress + dt_secs / self.duration_secs.max(0.05)).min(1.0);
        if self.progress >= 1.0 {
            self.active = false;
        }
    }
}
