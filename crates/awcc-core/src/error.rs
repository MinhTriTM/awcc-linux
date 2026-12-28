//! Định nghĩa các kiểu lỗi chuẩn cho toàn bộ hệ thống `awcc-core`.

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum AwccError {
    #[error("Fan curve không hợp lệ: {0}")]
    InvalidFanCurve(String),

    #[error("Mã màu RGB không hợp lệ: {0}")]
    InvalidColor(String),

    #[error("Độ sáng phải nằm trong khoảng 0..=100, nhận được: {0}")]
    InvalidBrightness(u8),

    #[error("Cấu hình ngưỡng sạc pin không hợp lệ: {0}")]
    InvalidBatteryThreshold(String),

    #[error("TCC offset phải nằm trong khoảng 0..=15°C, nhận được: {0}")]
    InvalidTccOffset(u8),

    #[error("Không tìm thấy profile có tên: {0}")]
    ProfileNotFound(String),

    #[error("Lỗi giao tiếp phần cứng/sysfs: {0}")]
    HardwareIo(String),

    #[error("Lỗi tuần tự hóa/giải tuần tự JSON: {0}")]
    Serialization(String),
}
