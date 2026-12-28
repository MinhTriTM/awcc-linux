//! Daemon `awccd`: điều khiển vòng lặp quạt theo FanCurve và tự động chuyển Game Profile.

use awcc_core::backend::{AwccController, HardwareBackend, MockBackend};
use awcc_core::error::AwccError;
use awcc_core::profiles::ProfileStore;
use awcc_core::thermal::{FanCurve, ThermalProfile};

/// Trạng thái vòng lặp điều khiển của daemon `awccd`.
pub struct DaemonEngine<B: HardwareBackend> {
    pub controller: AwccController<B>,
    pub fan_curve: FanCurve,
    pub store: ProfileStore,
    pub active_game: Option<String>,
}

impl<B: HardwareBackend> DaemonEngine<B> {
    pub fn new(backend: B, fan_curve: FanCurve, store: ProfileStore) -> Self {
        Self {
            controller: AwccController::new(backend),
            fan_curve,
            store,
            active_game: None,
        }
    }

    /// Thực thi 1 chu kỳ giám sát: khớp game profile -> cập nhật thermal/RGB -> tính tốc độ quạt.
    pub fn tick(&mut self, running_processes: &[String]) -> Result<u8, AwccError> {
        if let Some(game) = self.store.match_running_processes(running_processes).cloned() {
            if self.active_game.as_deref() != Some(game.name.as_str()) {
                self.controller
                    .backend
                    .set_thermal_profile(game.thermal_profile)?;
                if let Some(ref fx) = game.lighting {
                    self.controller.apply_alienfx(fx)?;
                }
                self.active_game = Some(game.name);
            }
        } else if self.active_game.is_some() {
            self.controller
                .backend
                .set_thermal_profile(self.store.default_thermal)?;
            self.active_game = None;
        }

        let telemetry = self.controller.backend.read_telemetry()?;
        let peak_temp = telemetry.cpu_temp_c.max(telemetry.gpu_temp_c);
        let target_fan = self.fan_curve.evaluate(peak_temp);
        self.controller.backend.set_fan_speed_percent(target_fan)?;
        Ok(target_fan)
    }
}

fn main() {
    let mut engine = DaemonEngine::new(
        MockBackend::default(),
        FanCurve::default_balanced(),
        ProfileStore::default(),
    );
    match engine.tick(&[]) {
        Ok(fan) => println!(
            "awccd đã khởi chạy (profile mặc định: {:?}, quạt mục tiêu: {}%)",
            ThermalProfile::Balanced,
            fan
        ),
        Err(err) => eprintln!("Lỗi awccd: {err}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use awcc_core::alienfx::{AlienFxCommand, AlienFxEffect, AlienFxZone, RgbColor};
    use awcc_core::profiles::GameProfile;

    #[test]
    fn daemon_switches_profile_on_game_launch_and_restores_on_exit() {
        let mut store = ProfileStore::default();
        let fx = AlienFxCommand::new(
            AlienFxZone::All,
            RgbColor::new(255, 0, 128),
            AlienFxEffect::Pulse,
            90,
        )
        .unwrap();
        store.upsert(GameProfile {
            name: "Cyberpunk 2077".into(),
            process_name: "Cyberpunk2077.exe".into(),
            thermal_profile: ThermalProfile::FullSpeed,
            lighting: Some(fx),
        });

        let mut engine = DaemonEngine::new(MockBackend::default(), FanCurve::default_balanced(), store);

        // Chu kỳ 1: phát hiện game đang chạy
        let fan = engine.tick(&["cyberpunk2077.exe".to_string()]).unwrap();
        assert_eq!(engine.active_game.as_deref(), Some("Cyberpunk 2077"));
        assert_eq!(engine.controller.backend.active_profile, ThermalProfile::FullSpeed);
        assert_eq!(engine.controller.backend.last_hid_packets.len(), 4);
        assert!(fan > 0);

        // Chu kỳ 2: game thoát -> khôi phục Balanced
        engine.tick(&[]).unwrap();
        assert_eq!(engine.active_game, None);
        assert_eq!(engine.controller.backend.active_profile, ThermalProfile::Balanced);
    }

    #[test]
    fn daemon_forces_full_fan_on_overheat() {
        let mut backend = MockBackend::default();
        backend.telemetry.gpu_temp_c = 97;
        let mut engine = DaemonEngine::new(backend, FanCurve::default_balanced(), ProfileStore::default());
        let fan = engine.tick(&[]).unwrap();
        assert_eq!(fan, 100);
        assert_eq!(engine.controller.backend.fan_speed_percent, 100);
    }
}
