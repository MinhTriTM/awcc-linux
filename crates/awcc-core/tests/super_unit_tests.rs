//! Bộ siêu Unit Test kiểm chứng toàn diện mọi module và bất biến an toàn của `awcc-core`.

use awcc_core::alienfx::{
    AlienFxCommand, AlienFxEffect, AlienFxZone, RgbColor, HID_PACKET_LEN, HID_REPORT_ID,
};
use awcc_core::backend::{
    current_platform, AwccController, HardwareBackend, LinuxSysfsBackend, MockBackend,
    WindowsWmiBackend,
};
use awcc_core::error::AwccError;
use awcc_core::power::{BatteryChargeMode, PowerConfig};
use awcc_core::profiles::{GameProfile, ProfileStore};
use awcc_core::thermal::{FanCurve, FanPoint, ThermalProfile, CRITICAL_TEMP_C};
use std::env;
use std::fs;

// ============================================================================
// 1. THERMAL PROFILE & FAN CURVE TESTS
// ============================================================================

#[test]
fn thermal_profile_parse_all_aliases() {
    assert_eq!(ThermalProfile::parse("quiet").unwrap(), ThermalProfile::Quiet);
    assert_eq!(ThermalProfile::parse("BALANCED").unwrap(), ThermalProfile::Balanced);
    assert_eq!(ThermalProfile::parse("performance").unwrap(), ThermalProfile::Performance);
    assert_eq!(ThermalProfile::parse("full-speed").unwrap(), ThermalProfile::FullSpeed);
    assert_eq!(ThermalProfile::parse("max").unwrap(), ThermalProfile::FullSpeed);
    assert_eq!(ThermalProfile::parse("low-power").unwrap(), ThermalProfile::BatterySaver);
    assert_eq!(ThermalProfile::parse("custom").unwrap(), ThermalProfile::Custom);
    assert!(matches!(ThermalProfile::parse("turbo-invalid"), Err(AwccError::ProfileNotFound(_))));
}

#[test]
fn thermal_profile_maps_to_linux_platform_profile() {
    assert_eq!(ThermalProfile::BatterySaver.to_platform_profile(), "low-power");
    assert_eq!(ThermalProfile::Quiet.to_platform_profile(), "quiet");
    assert_eq!(ThermalProfile::Balanced.to_platform_profile(), "balanced");
    assert_eq!(ThermalProfile::Performance.to_platform_profile(), "performance");
    assert_eq!(ThermalProfile::FullSpeed.to_platform_profile(), "performance");
}

#[test]
fn fan_curve_rejects_invalid_configurations() {
    // Ít hơn 2 điểm
    assert!(FanCurve::new(vec![FanPoint { temp_c: 50, speed_percent: 40 }]).is_err());
    // Tốc độ > 100%
    assert!(FanCurve::new(vec![
        FanPoint { temp_c: 40, speed_percent: 20 },
        FanPoint { temp_c: 80, speed_percent: 105 },
    ])
    .is_err());
    // Nhiệt độ không tăng nghiêm ngặt
    assert!(FanCurve::new(vec![
        FanPoint { temp_c: 60, speed_percent: 40 },
        FanPoint { temp_c: 60, speed_percent: 60 },
    ])
    .is_err());
    // Tốc độ giảm khi nhiệt độ tăng
    assert!(FanCurve::new(vec![
        FanPoint { temp_c: 50, speed_percent: 70 },
        FanPoint { temp_c: 70, speed_percent: 50 },
    ])
    .is_err());
}

#[test]
fn fan_curve_linear_interpolation_and_clamping() {
    let curve = FanCurve::new(vec![
        FanPoint { temp_c: 40, speed_percent: 20 },
        FanPoint { temp_c: 60, speed_percent: 60 },
        FanPoint { temp_c: 80, speed_percent: 80 },
    ])
    .unwrap();

    // Dưới điểm đầu -> giữ nguyên tốc độ điểm đầu
    assert_eq!(curve.evaluate(25), 20);
    assert_eq!(curve.evaluate(40), 20);
    // Trung điểm 50°C -> (20+60)/2 = 40%
    assert_eq!(curve.evaluate(50), 40);
    // Trung điểm 70°C -> (60+80)/2 = 70%
    assert_eq!(curve.evaluate(70), 70);
    // Trên điểm cuối nhưng dưới ngưỡng nguy hiểm -> giữ tốc độ điểm cuối
    assert_eq!(curve.evaluate(90), 80);
}

#[test]
fn fan_curve_enforces_critical_thermal_safety_invariant() {
    // Ngay cả khi người dùng đặt curve tối đa chỉ 30%, chạm >= 95°C phải ép 100%
    let low_curve = FanCurve::new(vec![
        FanPoint { temp_c: 40, speed_percent: 10 },
        FanPoint { temp_c: 90, speed_percent: 30 },
    ])
    .unwrap();

    for temp in CRITICAL_TEMP_C..=120 {
        assert_eq!(
            low_curve.evaluate(temp),
            100,
            "Nhiệt độ {temp}°C phải ép quạt 100% để bảo vệ phần cứng"
        );
    }
}

#[test]
fn fan_curve_monotonicity_property_across_all_temperatures() {
    let curve = FanCurve::default_balanced();
    let mut prev = 0u8;
    for temp in 0..=110 {
        let speed = curve.evaluate(temp);
        assert!(speed <= 100);
        assert!(
            speed >= prev,
            "Fan curve vi phạm tính đơn điệu tại {temp}°C: {speed}% < {prev}%"
        );
        prev = speed;
    }
}

// ============================================================================
// 2. ALIENFX RGB & USB HID PACKET TESTS
// ============================================================================

#[test]
fn rgb_color_hex_roundtrip_and_validation() {
    let cyan = RgbColor::from_hex("#00ffff").unwrap();
    assert_eq!(cyan, RgbColor::new(0, 255, 255));
    assert_eq!(cyan.to_hex(), "#00FFFF");

    let bare = RgbColor::from_hex("1a2b3c").unwrap();
    assert_eq!(bare, RgbColor::new(0x1a, 0x2b, 0x3c));

    assert!(RgbColor::from_hex("#FFF").is_err());
    assert!(RgbColor::from_hex("#GGGGGG").is_err());
    assert!(RgbColor::from_hex("").is_err());
}

#[test]
fn alienfx_hid_packet_framing_and_opcodes() {
    let cmd = AlienFxCommand::new(
        AlienFxZone::Keyboard,
        RgbColor::new(0x10, 0x80, 0xFF),
        AlienFxEffect::Morph,
        75,
    )
    .unwrap();

    let packets = cmd.encode_hid_packets();
    assert_eq!(packets.len(), 4);
    for pkt in &packets {
        assert_eq!(pkt.len(), HID_PACKET_LEN);
        assert_eq!(pkt[0], HID_REPORT_ID);
    }

    // Gói 0: Reset (0x21)
    assert_eq!(packets[0][1], 0x21);
    // Gói 1: Set Color (0x22, zone=0x01, R, G, B, effect=0x03)
    assert_eq!(packets[1][1..7], [0x22, 0x01, 0x10, 0x80, 0xFF, 0x03]);
    // Gói 2: Set Brightness (0x24, 75)
    assert_eq!(packets[2][1..3], [0x24, 75]);
    // Gói 3: Apply (0x26)
    assert_eq!(packets[3][1], 0x26);
}

#[test]
fn alienfx_rejects_invalid_brightness_zone_and_effect() {
    assert_eq!(
        AlienFxCommand::new(
            AlienFxZone::All,
            RgbColor::new(255, 255, 255),
            AlienFxEffect::Static,
            101
        ),
        Err(AwccError::InvalidBrightness(101))
    );
    assert!(AlienFxZone::parse("invalid-zone").is_err());
    assert!(AlienFxEffect::parse("fireworks").is_err());
}

// ============================================================================
// 3. POWER & BATTERY THRESHOLD TESTS
// ============================================================================

#[test]
fn battery_charge_custom_boundaries() {
    assert_eq!(
        BatteryChargeMode::custom(50, 55).unwrap().thresholds(),
        (50, 55)
    );
    assert_eq!(
        BatteryChargeMode::custom(55, 80).unwrap().thresholds(),
        (55, 80)
    );
    assert_eq!(
        BatteryChargeMode::custom(95, 100).unwrap().thresholds(),
        (95, 100)
    );

    // Các trường hợp vi phạm ràng buộc Dell BIOS
    assert!(BatteryChargeMode::custom(49, 80).is_err()); // start < 50
    assert!(BatteryChargeMode::custom(96, 100).is_err()); // start > 95
    assert!(BatteryChargeMode::custom(50, 54).is_err()); // stop - start < 5
    assert!(BatteryChargeMode::custom(80, 101).is_err()); // stop > 100
}

#[test]
fn power_config_tcc_offset_validation() {
    assert!(PowerConfig::new(BatteryChargeMode::PrimarilyAc, 0).is_ok());
    assert!(PowerConfig::new(BatteryChargeMode::Adaptive, 15).is_ok());
    assert_eq!(
        PowerConfig::new(BatteryChargeMode::Standard, 16),
        Err(AwccError::InvalidTccOffset(16))
    );
}

// ============================================================================
// 4. GAME PROFILES & ATOMIC STORAGE TESTS
// ============================================================================

#[test]
fn profile_store_upsert_case_insensitive_match_and_atomic_io() {
    let mut store = ProfileStore::default();
    store.upsert(GameProfile {
        name: "Elden Ring".into(),
        process_name: "eldenring.exe".into(),
        thermal_profile: ThermalProfile::Performance,
        lighting: None,
    });
    // Upsert cập nhật lại profile trùng tên
    store.upsert(GameProfile {
        name: "Elden Ring".into(),
        process_name: "eldenring.exe".into(),
        thermal_profile: ThermalProfile::FullSpeed,
        lighting: None,
    });
    assert_eq!(store.profiles.len(), 1);
    assert_eq!(store.profiles[0].thermal_profile, ThermalProfile::FullSpeed);

    // Khớp không phân biệt hoa/thường
    let matched = store
        .match_running_processes(&["chrome".into(), "ELDENRING.EXE".into()])
        .unwrap();
    assert_eq!(matched.name, "Elden Ring");
    assert!(store.match_running_processes(&["bash".into()]).is_none());

    // Lưu và đọc lại nguyên tử (atomic write)
    let tmp_file = env::temp_dir().join("awcc_linux_super_test_profiles.json");
    store.save_atomic(&tmp_file).unwrap();
    let loaded = ProfileStore::load(&tmp_file).unwrap();
    assert_eq!(loaded, store);
    let _ = fs::remove_file(&tmp_file);
}

// ============================================================================
// 5. HARDWARE BACKEND (MOCK + LINUX SYSFS SIMULATION) TESTS
// ============================================================================

#[test]
fn controller_and_linux_sysfs_backend_write_expected_files() {
    let dir = env::temp_dir().join("awcc_linux_sysfs_mock_dir");
    fs::create_dir_all(&dir).unwrap();
    let prof_path = dir.join("platform_profile");
    let start_path = dir.join("charge_start");
    let stop_path = dir.join("charge_stop");

    let mut sysfs = LinuxSysfsBackend {
        platform_profile_path: prof_path.clone(),
        battery_start_path: start_path.clone(),
        battery_stop_path: stop_path.clone(),
    };
    sysfs.set_thermal_profile(ThermalProfile::Quiet).unwrap();
    sysfs
        .set_battery_mode(BatteryChargeMode::custom(60, 85).unwrap())
        .unwrap();

    assert_eq!(fs::read_to_string(&prof_path).unwrap(), "quiet");
    assert_eq!(fs::read_to_string(&start_path).unwrap(), "60");
    assert_eq!(fs::read_to_string(&stop_path).unwrap(), "85");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn mock_backend_controller_applies_alienfx_and_rejects_bad_fan() {
    let mut ctrl = AwccController::new(MockBackend::default());
    let fx = AlienFxCommand::new(
        AlienFxZone::Logo,
        RgbColor::from_hex("#00FF88").unwrap(),
        AlienFxEffect::Static,
        100,
    )
    .unwrap();
    ctrl.apply_alienfx(&fx).unwrap();
    assert_eq!(ctrl.backend.last_hid_packets.len(), 4);
    assert!(ctrl.backend.set_fan_speed_percent(101).is_err());
}

#[test]
fn cross_platform_windows_wmi_backend_and_platform_detection() {
    let plat = current_platform();
    assert!(plat == "windows" || plat == "linux" || plat == "other");

    let mut win_backend = WindowsWmiBackend::default();
    win_backend
        .set_thermal_profile(ThermalProfile::Performance)
        .unwrap();
    assert_eq!(win_backend.active_profile, ThermalProfile::Performance);
    win_backend.set_fan_speed_percent(85).unwrap();
    assert_eq!(win_backend.fan_speed_percent, 85);
    assert!(win_backend.set_fan_speed_percent(105).is_err());
}

// ============================================================================
// 6. PER-KEY RGB, TELEMETRY HISTORY, AUDIO/DOLBY & OVERLAY HUD TESTS
// ============================================================================

#[test]
fn per_key_rgb_cluster_and_hid_batch_encoding() {
    use awcc_core::per_key::PerKeyMap;
    let mut map = PerKeyMap::new();
    map.set_gaming_cluster(RgbColor::new(0, 255, 255), RgbColor::new(235, 0, 255));
    assert_eq!(map.keys.len(), 8); // 4 WASD + 4 Arrows
    let pkts = map.encode_hid_packets();
    assert_eq!(pkts.len(), 2); // 7 phím gói 1 + 1 phím gói 2
    assert_eq!(pkts[0][1], 0x25);
    assert_eq!(pkts[0][3], 7);
    assert_eq!(pkts[1][3], 1);
}

#[test]
fn telemetry_history_ring_buffer_stats() {
    use awcc_core::backend::Telemetry;
    use awcc_core::history::TelemetryHistory;
    let mut hist = TelemetryHistory::new(3);
    for (cpu, gpu) in [(50, 40), (60, 50), (80, 60), (70, 70)] {
        hist.push(Telemetry {
            cpu_temp_c: cpu,
            gpu_temp_c: gpu,
            cpu_fan_rpm: 3000,
            gpu_fan_rpm: 2800,
            battery_percent: 80,
        });
    }
    assert_eq!(hist.samples().len(), 3); // Đẩy mẫu cũ nhất (50, 40) ra ngoài
    assert_eq!(hist.max_cpu_temp(), 80);
    assert_eq!(hist.avg_gpu_temp(), 60); // (50 + 60 + 70) / 3
}

#[test]
fn audio_dolby_eq_and_overlay_hud_validation() {
    use awcc_core::audio::{AudioConfig, AudioPreset};
    use awcc_core::overlay::{OverlayConfig, OverlayPosition};

    assert!(AudioConfig::new(AudioPreset::Game, [2, 1, 0, 2, 3]).is_ok());
    assert!(AudioConfig::new(AudioPreset::Music, [13, 0, 0, 0, 0]).is_err());

    let mut hud = OverlayConfig::default();
    hud.position = OverlayPosition::BottomLeft;
    assert!(hud.set_opacity(70).is_ok());
    assert!(hud.set_opacity(10).is_err());
    assert!(hud.set_opacity(101).is_err());
}
