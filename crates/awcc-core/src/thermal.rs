//! Quản lý Thermal Profile, Fan Curve đa điểm và bảo vệ quá nhiệt.

use crate::error::AwccError;
use serde::{Deserialize, Serialize};

/// Ngưỡng nhiệt độ nguy hiểm (°C): vượt ngưỡng này hệ thống ép quạt 100%.
pub const CRITICAL_TEMP_C: u8 = 95;

/// Các chế độ tản nhiệt chuẩn tương đương AWCC 6.x.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThermalProfile {
    BatterySaver,
    Quiet,
    Balanced,
    Performance,
    FullSpeed,
    Custom,
}

impl ThermalProfile {
    /// Ánh xạ sang giá trị chuẩn của Linux `/sys/firmware/acpi/platform_profile`.
    pub fn to_platform_profile(self) -> &'static str {
        match self {
            ThermalProfile::BatterySaver => "low-power",
            ThermalProfile::Quiet => "quiet",
            ThermalProfile::Balanced => "balanced",
            ThermalProfile::Performance | ThermalProfile::FullSpeed | ThermalProfile::Custom => {
                "performance"
            }
        }
    }

    /// Phân tích chuỗi đầu vào từ CLI/config sang `ThermalProfile`.
    pub fn parse(s: &str) -> Result<Self, AwccError> {
        match s.trim().to_ascii_lowercase().as_str() {
            "battery" | "battery-saver" | "low-power" => Ok(Self::BatterySaver),
            "quiet" => Ok(Self::Quiet),
            "balanced" => Ok(Self::Balanced),
            "performance" => Ok(Self::Performance),
            "full-speed" | "fullspeed" | "max" => Ok(Self::FullSpeed),
            "custom" => Ok(Self::Custom),
            other => Err(AwccError::ProfileNotFound(other.to_string())),
        }
    }
}

/// Một điểm trên đường cong quạt (nhiệt độ °C → phần trăm tốc độ quạt 0..=100).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FanPoint {
    pub temp_c: u8,
    pub speed_percent: u8,
}

/// Đường cong điều khiển quạt tùy chỉnh với nội suy tuyến tính.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FanCurve {
    points: Vec<FanPoint>,
}

impl FanCurve {
    /// Tạo `FanCurve` mới và kiểm tra nghiêm ngặt các bất biến an toàn.
    pub fn new(points: Vec<FanPoint>) -> Result<Self, AwccError> {
        if points.len() < 2 {
            return Err(AwccError::InvalidFanCurve(
                "Cần ít nhất 2 điểm nhiệt độ".into(),
            ));
        }
        for p in &points {
            if p.speed_percent > 100 {
                return Err(AwccError::InvalidFanCurve(format!(
                    "Tốc độ quạt {}% vượt quá 100%",
                    p.speed_percent
                )));
            }
        }
        for pair in points.windows(2) {
            if pair[1].temp_c <= pair[0].temp_c {
                return Err(AwccError::InvalidFanCurve(
                    "Nhiệt độ giữa các điểm phải tăng nghiêm ngặt".into(),
                ));
            }
            if pair[1].speed_percent < pair[0].speed_percent {
                return Err(AwccError::InvalidFanCurve(
                    "Tốc độ quạt không được giảm khi nhiệt độ tăng".into(),
                ));
            }
        }
        Ok(Self { points })
    }

    /// Đường cong mặc định cân bằng cho laptop Alienware.
    pub fn default_balanced() -> Self {
        Self {
            points: vec![
                FanPoint { temp_c: 40, speed_percent: 20 },
                FanPoint { temp_c: 60, speed_percent: 45 },
                FanPoint { temp_c: 75, speed_percent: 70 },
                FanPoint { temp_c: 88, speed_percent: 95 },
                FanPoint { temp_c: 95, speed_percent: 100 },
            ],
        }
    }

    /// Trả về danh sách các điểm của đường cong.
    pub fn points(&self) -> &[FanPoint] {
        &self.points
    }

    /// Tính toán tốc độ quạt mục tiêu (%) tại nhiệt độ `temp_c`.
    /// Bất biến an toàn: nếu `temp_c >= CRITICAL_TEMP_C` (95°C) luôn trả về 100%.
    pub fn evaluate(&self, temp_c: u8) -> u8 {
        if temp_c >= CRITICAL_TEMP_C {
            return 100;
        }
        if temp_c <= self.points[0].temp_c {
            return self.points[0].speed_percent;
        }
        let last = self.points[self.points.len() - 1];
        if temp_c >= last.temp_c {
            return last.speed_percent;
        }

        for pair in self.points.windows(2) {
            let (p0, p1) = (pair[0], pair[1]);
            if temp_c >= p0.temp_c && temp_c <= p1.temp_c {
                let dt = (p1.temp_c - p0.temp_c) as f32;
                let ds = (p1.speed_percent - p0.speed_percent) as f32;
                let ratio = (temp_c - p0.temp_c) as f32 / dt;
                return (p0.speed_percent as f32 + ds * ratio).round() as u8;
            }
        }
        100
    }
}
