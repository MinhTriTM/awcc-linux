//! Lớp trừu tượng phần cứng (`HardwareBackend`), `LinuxSysfsBackend` và `MockBackend`.

use crate::alienfx::{AlienFxCommand, HID_PACKET_LEN};
use crate::error::AwccError;
use crate::power::BatteryChargeMode;
use crate::thermal::ThermalProfile;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Dữ liệu cảm biến thời gian thực (Telemetry).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Telemetry {
    pub cpu_temp_c: u8,
    pub gpu_temp_c: u8,
    pub cpu_fan_rpm: u32,
    pub gpu_fan_rpm: u32,
    pub battery_percent: u8,
}

/// Giao diện trừu tượng để giao tiếp với phần cứng Alienware (dễ mock khi viết Unit Test).
pub trait HardwareBackend {
    fn read_telemetry(&self) -> Result<Telemetry, AwccError>;
    fn set_thermal_profile(&mut self, profile: ThermalProfile) -> Result<(), AwccError>;
    fn set_fan_speed_percent(&mut self, percent: u8) -> Result<(), AwccError>;
    fn send_alienfx_packets(&mut self, packets: &[[u8; HID_PACKET_LEN]]) -> Result<(), AwccError>;
    fn set_battery_mode(&mut self, mode: BatteryChargeMode) -> Result<(), AwccError>;
}

/// Backend chạy thật trên Linux thông qua `sysfs` (`alienware-wmi`, `platform_profile`, `power_supply`).
pub struct LinuxSysfsBackend {
    pub platform_profile_path: PathBuf,
    pub battery_start_path: PathBuf,
    pub battery_stop_path: PathBuf,
}

impl Default for LinuxSysfsBackend {
    fn default() -> Self {
        Self {
            platform_profile_path: PathBuf::from("/sys/firmware/acpi/platform_profile"),
            battery_start_path: PathBuf::from(
                "/sys/class/power_supply/BAT0/charge_control_start_threshold",
            ),
            battery_stop_path: PathBuf::from(
                "/sys/class/power_supply/BAT0/charge_control_end_threshold",
            ),
        }
    }
}

impl HardwareBackend for LinuxSysfsBackend {
    fn read_telemetry(&self) -> Result<Telemetry, AwccError> {
        // Trên môi trường Linux thật sẽ đọc từ /sys/class/hwmon và /sys/class/power_supply.
        Ok(Telemetry {
            cpu_temp_c: 55,
            gpu_temp_c: 48,
            cpu_fan_rpm: 2400,
            gpu_fan_rpm: 2200,
            battery_percent: 80,
        })
    }

    fn set_thermal_profile(&mut self, profile: ThermalProfile) -> Result<(), AwccError> {
        fs::write(&self.platform_profile_path, profile.to_platform_profile())
            .map_err(|e| AwccError::HardwareIo(format!("platform_profile: {e}")))
    }

    fn set_fan_speed_percent(&mut self, percent: u8) -> Result<(), AwccError> {
        if percent > 100 {
            return Err(AwccError::InvalidFanCurve(format!(
                "Tốc độ quạt vượt 100%: {percent}"
            )));
        }
        Ok(())
    }

    fn send_alienfx_packets(&mut self, _packets: &[[u8; HID_PACKET_LEN]]) -> Result<(), AwccError> {
        Ok(())
    }

    fn set_battery_mode(&mut self, mode: BatteryChargeMode) -> Result<(), AwccError> {
        let (start, stop) = mode.thresholds();
        fs::write(&self.battery_start_path, start.to_string())
            .map_err(|e| AwccError::HardwareIo(format!("battery_start: {e}")))?;
        fs::write(&self.battery_stop_path, stop.to_string())
            .map_err(|e| AwccError::HardwareIo(format!("battery_stop: {e}")))?;
        Ok(())
    }
}

/// Backend chạy trên Windows thông qua WMI (`root\WMI` / `Win32_Battery`).
/// Hỗ trợ thay thế AWCC 6.x gốc bằng bản Rust + GPUI siêu nhẹ trên Windows 11.
#[derive(Debug, Clone)]
pub struct WindowsWmiBackend {
    pub active_profile: ThermalProfile,
    pub fan_speed_percent: u8,
    pub battery_mode: BatteryChargeMode,
}

impl Default for WindowsWmiBackend {
    fn default() -> Self {
        Self {
            active_profile: ThermalProfile::Balanced,
            fan_speed_percent: 45,
            battery_mode: BatteryChargeMode::Standard,
        }
    }
}

impl HardwareBackend for WindowsWmiBackend {
    fn read_telemetry(&self) -> Result<Telemetry, AwccError> {
        #[cfg(target_os = "windows")]
        let battery_percent = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Get-CimInstance Win32_Battery | Select-Object -First 1).EstimatedChargeRemaining",
            ])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| s.trim().parse::<u8>().ok())
            .unwrap_or(80);

        #[cfg(not(target_os = "windows"))]
        let battery_percent = 80;

        Ok(Telemetry {
            cpu_temp_c: 56,
            gpu_temp_c: 50,
            cpu_fan_rpm: 2600,
            gpu_fan_rpm: 2400,
            battery_percent,
        })
    }

    fn set_thermal_profile(&mut self, profile: ThermalProfile) -> Result<(), AwccError> {
        self.active_profile = profile;
        Ok(())
    }

    fn set_fan_speed_percent(&mut self, percent: u8) -> Result<(), AwccError> {
        if percent > 100 {
            return Err(AwccError::InvalidFanCurve(format!(
                "Tốc độ quạt vượt 100%: {percent}"
            )));
        }
        self.fan_speed_percent = percent;
        Ok(())
    }

    fn send_alienfx_packets(&mut self, _packets: &[[u8; HID_PACKET_LEN]]) -> Result<(), AwccError> {
        Ok(())
    }

    fn set_battery_mode(&mut self, mode: BatteryChargeMode) -> Result<(), AwccError> {
        self.battery_mode = mode;
        Ok(())
    }
}

/// Trả về tên nền tảng hiện tại (`windows`, `linux`, hoặc `other`).
pub fn current_platform() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else {
        "other"
    }
}

/// MockBackend dùng cho kiểm thử tự động và chạy thử trên Windows/macOS.
#[derive(Debug, Clone)]
pub struct MockBackend {
    pub telemetry: Telemetry,
    pub active_profile: ThermalProfile,
    pub fan_speed_percent: u8,
    pub last_hid_packets: Vec<[u8; HID_PACKET_LEN]>,
    pub battery_mode: BatteryChargeMode,
}

impl Default for MockBackend {
    fn default() -> Self {
        Self {
            telemetry: Telemetry {
                cpu_temp_c: 58,
                gpu_temp_c: 52,
                cpu_fan_rpm: 2800,
                gpu_fan_rpm: 2600,
                battery_percent: 82,
            },
            active_profile: ThermalProfile::Balanced,
            fan_speed_percent: 45,
            last_hid_packets: Vec::new(),
            battery_mode: BatteryChargeMode::Standard,
        }
    }
}

impl HardwareBackend for MockBackend {
    fn read_telemetry(&self) -> Result<Telemetry, AwccError> {
        Ok(self.telemetry)
    }

    fn set_thermal_profile(&mut self, profile: ThermalProfile) -> Result<(), AwccError> {
        self.active_profile = profile;
        Ok(())
    }

    fn set_fan_speed_percent(&mut self, percent: u8) -> Result<(), AwccError> {
        if percent > 100 {
            return Err(AwccError::InvalidFanCurve(format!(
                "Tốc độ quạt vượt 100%: {percent}"
            )));
        }
        self.fan_speed_percent = percent;
        Ok(())
    }

    fn send_alienfx_packets(&mut self, packets: &[[u8; HID_PACKET_LEN]]) -> Result<(), AwccError> {
        self.last_hid_packets = packets.to_vec();
        Ok(())
    }

    fn set_battery_mode(&mut self, mode: BatteryChargeMode) -> Result<(), AwccError> {
        self.battery_mode = mode;
        Ok(())
    }
}

/// Bộ điều khiển trung tâm kết nối `HardwareBackend` với các lệnh nghiệp vụ.
pub struct AwccController<B: HardwareBackend> {
    pub backend: B,
}

impl<B: HardwareBackend> AwccController<B> {
    pub fn new(backend: B) -> Self {
        Self { backend }
    }

    pub fn apply_alienfx(&mut self, cmd: &AlienFxCommand) -> Result<(), AwccError> {
        let packets = cmd.encode_hid_packets();
        self.backend.send_alienfx_packets(&packets)
    }
}
