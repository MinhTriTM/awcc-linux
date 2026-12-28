//! Quản lý Game/App Profiles (thay thế `AWCC.UCSubAgent` / `GameEyeApp`) với ghi file nguyên tử.

use crate::alienfx::AlienFxCommand;
use crate::error::AwccError;
use crate::thermal::ThermalProfile;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Một profile gắn liền với tên tiến trình game hoặc ứng dụng.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameProfile {
    pub name: String,
    pub process_name: String,
    pub thermal_profile: ThermalProfile,
    pub lighting: Option<AlienFxCommand>,
}

/// Kho lưu trữ danh sách Game Profiles và profile mặc định.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileStore {
    pub default_thermal: ThermalProfile,
    pub profiles: Vec<GameProfile>,
}

impl Default for ProfileStore {
    fn default() -> Self {
        Self {
            default_thermal: ThermalProfile::Balanced,
            profiles: Vec::new(),
        }
    }
}

impl ProfileStore {
    /// Thêm hoặc cập nhật một GameProfile theo `name`.
    pub fn upsert(&mut self, profile: GameProfile) {
        if let Some(existing) = self.profiles.iter_mut().find(|p| p.name == profile.name) {
            *existing = profile;
        } else {
            self.profiles.push(profile);
        }
    }

    /// Tìm profile đầu tiên khớp với danh sách tiến trình đang chạy (không phân biệt hoa/thường).
    pub fn match_running_processes<'a>(&'a self, running: &[String]) -> Option<&'a GameProfile> {
        self.profiles.iter().find(|profile| {
            let target = profile.process_name.to_ascii_lowercase();
            running
                .iter()
                .any(|proc_name| proc_name.to_ascii_lowercase() == target)
        })
    }

    /// Lưu cấu hình ra file JSON một cách nguyên tử (ghi `.tmp` rồi `rename`).
    pub fn save_atomic(&self, path: &Path) -> Result<(), AwccError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| AwccError::HardwareIo(e.to_string()))?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| AwccError::Serialization(e.to_string()))?;
        let tmp_path = path.with_extension("json.tmp");
        fs::write(&tmp_path, json).map_err(|e| AwccError::HardwareIo(e.to_string()))?;
        fs::rename(&tmp_path, path).map_err(|e| AwccError::HardwareIo(e.to_string()))?;
        Ok(())
    }

    /// Đọc cấu hình từ file JSON.
    pub fn load(path: &Path) -> Result<Self, AwccError> {
        let content = fs::read_to_string(path).map_err(|e| AwccError::HardwareIo(e.to_string()))?;
        serde_json::from_str(&content).map_err(|e| AwccError::Serialization(e.to_string()))
    }
}
