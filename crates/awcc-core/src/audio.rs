//! Quản lý Audio / Dolby Profiles và bộ cân bằng âm thanh EQ 5 băng tần.

use crate::error::AwccError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AudioPreset {
    Game,
    Movie,
    Music,
    Voice,
    Dynamic,
    Off,
}

/// Cấu hình âm thanh với 5 băng tần EQ (mỗi băng trong khoảng -12..=+12 dB).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioConfig {
    pub preset: AudioPreset,
    pub eq_bands_db: [i8; 5],
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            preset: AudioPreset::Game,
            eq_bands_db: [2, 1, 0, 2, 3],
        }
    }
}

impl AudioConfig {
    pub fn new(preset: AudioPreset, eq_bands_db: [i8; 5]) -> Result<Self, AwccError> {
        for &db in &eq_bands_db {
            if !(-12..=12).contains(&db) {
                return Err(AwccError::HardwareIo(format!(
                    "Giá trị EQ {db} dB vượt ngoài khoảng -12..=+12 dB"
                )));
            }
        }
        Ok(Self {
            preset,
            eq_bands_db,
        })
    }
}
