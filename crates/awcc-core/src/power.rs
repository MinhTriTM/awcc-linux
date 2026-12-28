//! Quản lý Pin (Dell Battery Charge Thresholds) và giới hạn nhiệt độ CPU (TCC Offset).

use crate::error::AwccError;
use serde::{Deserialize, Serialize};

/// Chế độ sạc pin chuẩn của Dell BIOS/AWCC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "kebab-case")]
pub enum BatteryChargeMode {
    Standard,
    ExpressCharge,
    PrimarilyAc,
    Adaptive,
    Custom { start_percent: u8, stop_percent: u8 },
}

impl BatteryChargeMode {
    /// Tạo chế độ sạc tùy chỉnh có kiểm tra ràng buộc phần cứng Dell.
    pub fn custom(start_percent: u8, stop_percent: u8) -> Result<Self, AwccError> {
        if !(50..=95).contains(&start_percent) {
            return Err(AwccError::InvalidBatteryThreshold(format!(
                "Ngưỡng bắt đầu sạc phải nằm trong 50..=95%, nhận được: {start_percent}%"
            )));
        }
        if !(55..=100).contains(&stop_percent) {
            return Err(AwccError::InvalidBatteryThreshold(format!(
                "Ngưỡng dừng sạc phải nằm trong 55..=100%, nhận được: {stop_percent}%"
            )));
        }
        if stop_percent < start_percent.saturating_add(5) {
            return Err(AwccError::InvalidBatteryThreshold(
                "Ngưỡng dừng sạc phải lớn hơn ngưỡng bắt đầu ít nhất 5%".into(),
            ));
        }
        Ok(Self::Custom {
            start_percent,
            stop_percent,
        })
    }

    /// Trả về cặp `(start_percent, stop_percent)` tương ứng để ghi xuống sysfs.
    pub fn thresholds(self) -> (u8, u8) {
        match self {
            BatteryChargeMode::Standard => (0, 100),
            BatteryChargeMode::ExpressCharge => (0, 100),
            BatteryChargeMode::PrimarilyAc => (75, 80),
            BatteryChargeMode::Adaptive => (50, 90),
            BatteryChargeMode::Custom {
                start_percent,
                stop_percent,
            } => (start_percent, stop_percent),
        }
    }
}

/// Cấu hình nguồn và giới hạn nhiệt TCC Offset (0..=15°C dưới TjMax).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PowerConfig {
    pub battery_mode: BatteryChargeMode,
    pub tcc_offset_c: u8,
}

impl PowerConfig {
    pub fn new(battery_mode: BatteryChargeMode, tcc_offset_c: u8) -> Result<Self, AwccError> {
        if tcc_offset_c > 15 {
            return Err(AwccError::InvalidTccOffset(tcc_offset_c));
        }
        Ok(Self {
            battery_mode,
            tcc_offset_c,
        })
    }
}
