//! Bộ đệm vòng (Ring Buffer) lưu lịch sử Telemetry cho biểu đồ thời gian thực.

use crate::backend::Telemetry;
use std::collections::VecDeque;

/// Lưu tối đa `capacity` mẫu Telemetry gần nhất.
#[derive(Debug, Clone)]
pub struct TelemetryHistory {
    capacity: usize,
    samples: VecDeque<Telemetry>,
}

impl TelemetryHistory {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            samples: VecDeque::with_capacity(capacity.max(1)),
        }
    }

    pub fn push(&mut self, sample: Telemetry) {
        if self.samples.len() == self.capacity {
            self.samples.pop_front();
        }
        self.samples.push_back(sample);
    }

    pub fn samples(&self) -> &VecDeque<Telemetry> {
        &self.samples
    }

    /// Trả về nhiệt độ CPU lớn nhất trong lịch sử hiện tại.
    pub fn max_cpu_temp(&self) -> u8 {
        self.samples.iter().map(|s| s.cpu_temp_c).max().unwrap_or(0)
    }

    /// Trả về nhiệt độ GPU trung bình (làm tròn).
    pub fn avg_gpu_temp(&self) -> u8 {
        if self.samples.is_empty() {
            return 0;
        }
        let sum: u32 = self.samples.iter().map(|s| s.gpu_temp_c as u32).sum();
        (sum / self.samples.len() as u32) as u8
    }
}
