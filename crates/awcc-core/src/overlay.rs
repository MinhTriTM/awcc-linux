//! Cấu hình In-Game HUD Overlay (tương đương `AWCC Overlay`).

use crate::error::AwccError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OverlayPosition {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverlayConfig {
    pub enabled: bool,
    pub position: OverlayPosition,
    pub opacity_percent: u8,
    pub show_cpu_temp: bool,
    pub show_gpu_temp: bool,
    pub show_fan_rpm: bool,
    pub show_fps: bool,
}

impl Default for OverlayConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            position: OverlayPosition::TopRight,
            opacity_percent: 85,
            show_cpu_temp: true,
            show_gpu_temp: true,
            show_fan_rpm: true,
            show_fps: true,
        }
    }
}

impl OverlayConfig {
    pub fn set_opacity(&mut self, opacity_percent: u8) -> Result<(), AwccError> {
        if !(20..=100).contains(&opacity_percent) {
            return Err(AwccError::InvalidBrightness(opacity_percent));
        }
        self.opacity_percent = opacity_percent;
        Ok(())
    }
}
