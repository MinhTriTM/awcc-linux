//! Engine điều khiển đèn AlienFX RGB và đóng gói khung tin USB HID 33-byte.

use crate::error::AwccError;
use serde::{Deserialize, Serialize};

/// Độ dài chuẩn của khung lệnh USB HID AlienFX (1 byte Report ID + 32 byte payload).
pub const HID_PACKET_LEN: usize = 33;
pub const HID_REPORT_ID: u8 = 0x02;

/// Mã màu RGB 24-bit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl RgbColor {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Phân tích chuỗi màu hex dạng `#RRGGBB` hoặc `RRGGBB`.
    pub fn from_hex(hex: &str) -> Result<Self, AwccError> {
        let cleaned = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
        if cleaned.len() != 6 || !cleaned.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(AwccError::InvalidColor(hex.to_string()));
        }
        let r = u8::from_str_radix(&cleaned[0..2], 16)
            .map_err(|_| AwccError::InvalidColor(hex.to_string()))?;
        let g = u8::from_str_radix(&cleaned[2..4], 16)
            .map_err(|_| AwccError::InvalidColor(hex.to_string()))?;
        let b = u8::from_str_radix(&cleaned[4..6], 16)
            .map_err(|_| AwccError::InvalidColor(hex.to_string()))?;
        Ok(Self { r, g, b })
    }

    /// Xuất ra chuỗi hex chuẩn `#RRGGBB`.
    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
}

/// Các vùng đèn AlienFX trên laptop Alienware.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AlienFxZone {
    Keyboard,
    Logo,
    Lightbar,
    Tron,
    All,
}

impl AlienFxZone {
    /// Bitmask đại diện vùng đèn trong gói tin HID.
    pub fn zone_mask(self) -> u8 {
        match self {
            AlienFxZone::Keyboard => 0x01,
            AlienFxZone::Logo => 0x02,
            AlienFxZone::Lightbar => 0x04,
            AlienFxZone::Tron => 0x08,
            AlienFxZone::All => 0x0F,
        }
    }

    pub fn parse(s: &str) -> Result<Self, AwccError> {
        match s.trim().to_ascii_lowercase().as_str() {
            "keyboard" | "kbd" => Ok(Self::Keyboard),
            "logo" => Ok(Self::Logo),
            "lightbar" | "bar" => Ok(Self::Lightbar),
            "tron" | "stadium" => Ok(Self::Tron),
            "all" => Ok(Self::All),
            other => Err(AwccError::InvalidColor(format!("Vùng đèn không hợp lệ: {other}"))),
        }
    }
}

/// Các hiệu ứng ánh sáng AlienFX.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AlienFxEffect {
    Off,
    Static,
    Pulse,
    Morph,
    Spectrum,
}

impl AlienFxEffect {
    pub fn opcode(self) -> u8 {
        match self {
            AlienFxEffect::Off => 0x00,
            AlienFxEffect::Static => 0x01,
            AlienFxEffect::Pulse => 0x02,
            AlienFxEffect::Morph => 0x03,
            AlienFxEffect::Spectrum => 0x04,
        }
    }

    pub fn parse(s: &str) -> Result<Self, AwccError> {
        match s.trim().to_ascii_lowercase().as_str() {
            "off" => Ok(Self::Off),
            "static" => Ok(Self::Static),
            "pulse" => Ok(Self::Pulse),
            "morph" => Ok(Self::Morph),
            "spectrum" | "rainbow" => Ok(Self::Spectrum),
            other => Err(AwccError::InvalidColor(format!("Hiệu ứng không hợp lệ: {other}"))),
        }
    }
}

/// Cấu hình ánh sáng cho một vùng đèn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlienFxCommand {
    pub zone: AlienFxZone,
    pub color: RgbColor,
    pub effect: AlienFxEffect,
    pub brightness: u8,
}

impl AlienFxCommand {
    pub fn new(
        zone: AlienFxZone,
        color: RgbColor,
        effect: AlienFxEffect,
        brightness: u8,
    ) -> Result<Self, AwccError> {
        if brightness > 100 {
            return Err(AwccError::InvalidBrightness(brightness));
        }
        Ok(Self {
            zone,
            color,
            effect,
            brightness,
        })
    }

    /// Đóng gói thành chuỗi các gói tin USB HID 33-byte sẵn sàng ghi xuống `/dev/hidraw*`.
    pub fn encode_hid_packets(&self) -> Vec<[u8; HID_PACKET_LEN]> {
        let mut reset = [0u8; HID_PACKET_LEN];
        reset[0] = HID_REPORT_ID;
        reset[1] = 0x21; // Reset

        let mut set_color = [0u8; HID_PACKET_LEN];
        set_color[0] = HID_REPORT_ID;
        set_color[1] = 0x22; // Set Color
        set_color[2] = self.zone.zone_mask();
        set_color[3] = self.color.r;
        set_color[4] = self.color.g;
        set_color[5] = self.color.b;
        set_color[6] = self.effect.opcode();

        let mut set_brightness = [0u8; HID_PACKET_LEN];
        set_brightness[0] = HID_REPORT_ID;
        set_brightness[1] = 0x24; // Set Brightness
        set_brightness[2] = self.brightness;

        let mut apply = [0u8; HID_PACKET_LEN];
        apply[0] = HID_REPORT_ID;
        apply[1] = 0x26; // Execute / Apply

        vec![reset, set_color, set_brightness, apply]
    }
}
