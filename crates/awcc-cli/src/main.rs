//! Công cụ dòng lệnh `awcc-cli` điều khiển Thermal, Fan, AlienFX RGB, Battery và Telemetry.

use awcc_core::alienfx::{AlienFxCommand, AlienFxEffect, AlienFxZone, RgbColor};
use awcc_core::backend::{AwccController, HardwareBackend, MockBackend};
use awcc_core::power::BatteryChargeMode;
use awcc_core::thermal::ThermalProfile;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "awcc", about = "Alienware Command Center mã nguồn mở cho Linux")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Đọc thông số cảm biến nhiệt độ, quạt và pin
    Telemetry,
    /// Đặt chế độ tản nhiệt (quiet, balanced, performance, full-speed, battery-saver)
    Profile {
        name: String,
    },
    /// Điều khiển đèn AlienFX RGB
    Rgb {
        #[arg(long, default_value = "all")]
        zone: String,
        #[arg(long)]
        color: String,
        #[arg(long, default_value = "static")]
        effect: String,
        #[arg(long, default_value_t = 100)]
        brightness: u8,
    },
    /// Thiết lập ngưỡng sạc pin tùy chỉnh (ví dụ: --start 55 --stop 80)
    Battery {
        #[arg(long)]
        start: u8,
        #[arg(long)]
        stop: u8,
    },
}

fn main() {
    let cli = Cli::parse();
    let mut ctrl = AwccController::new(MockBackend::default());

    let res = match cli.command {
        Commands::Telemetry => ctrl.backend.read_telemetry().map(|t| {
            println!("{}", serde_json::to_string_pretty(&t).unwrap());
        }),
        Commands::Profile { name } => ThermalProfile::parse(&name).and_then(|p| {
            ctrl.backend.set_thermal_profile(p)?;
            println!("Đã chuyển Thermal Profile sang {:?} (sysfs: {})", p, p.to_platform_profile());
            Ok(())
        }),
        Commands::Rgb {
            zone,
            color,
            effect,
            brightness,
        } => (|| {
            let z = AlienFxZone::parse(&zone)?;
            let c = RgbColor::from_hex(&color)?;
            let e = AlienFxEffect::parse(&effect)?;
            let cmd = AlienFxCommand::new(z, c, e, brightness)?;
            ctrl.apply_alienfx(&cmd)?;
            println!(
                "Đã áp dụng AlienFX: vùng={:?}, màu={}, hiệu ứng={:?}, sáng={}%",
                z,
                c.to_hex(),
                e,
                brightness
            );
            Ok(())
        })(),
        Commands::Battery { start, stop } => BatteryChargeMode::custom(start, stop).and_then(|m| {
            ctrl.backend.set_battery_mode(m)?;
            println!("Đã đặt ngưỡng sạc pin: {}% -> {}%", start, stop);
            Ok(())
        }),
    };

    if let Err(err) = res {
        eprintln!("Lỗi: {err}");
        std::process::exit(1);
    }
}
