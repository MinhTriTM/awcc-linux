//! Engine điều khiển đèn Per-Key RGB cho bàn phím laptop Alienware.

use crate::alienfx::{RgbColor, HID_PACKET_LEN, HID_REPORT_ID};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Định danh các nhóm phím và phím đơn phổ biến trên bàn phím Alienware.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct KeyId(pub String);

/// Bản đồ màu Per-Key RGB.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerKeyMap {
    pub keys: BTreeMap<String, RgbColor>,
}

impl PerKeyMap {
    pub fn new() -> Self {
        Self::default()
    }

    /// Gán màu cho một phím đơn (chuẩn hóa chữ hoa).
    pub fn set_key(&mut self, key: &str, color: RgbColor) {
        self.keys.insert(key.trim().to_ascii_uppercase(), color);
    }

    /// Gán màu nhanh cho cụm phím chơi game WASD + phím mũi tên.
    pub fn set_gaming_cluster(&mut self, wasd_color: RgbColor, arrow_color: RgbColor) {
        for k in ["W", "A", "S", "D"] {
            self.set_key(k, wasd_color);
        }
        for k in ["UP", "DOWN", "LEFT", "RIGHT"] {
            self.set_key(k, arrow_color);
        }
    }

    /// Đóng gói danh sách phím thành các gói tin HID 33-byte (mỗi gói chứa tối đa 7 phím).
    pub fn encode_hid_packets(&self) -> Vec<[u8; HID_PACKET_LEN]> {
        let mut packets = Vec::new();
        let entries: Vec<(&String, &RgbColor)> = self.keys.iter().collect();
        for (chunk_idx, chunk) in entries.chunks(7).enumerate() {
            let mut pkt = [0u8; HID_PACKET_LEN];
            pkt[0] = HID_REPORT_ID;
            pkt[1] = 0x25; // Opcode Per-Key batch
            pkt[2] = chunk_idx as u8;
            pkt[3] = chunk.len() as u8;
            for (i, (_, color)) in chunk.iter().enumerate() {
                let offset = 4 + i * 4;
                pkt[offset] = i as u8;
                pkt[offset + 1] = color.r;
                pkt[offset + 2] = color.g;
                pkt[offset + 3] = color.b;
            }
            packets.push(pkt);
        }
        packets
    }
}
