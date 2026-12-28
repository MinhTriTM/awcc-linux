# awcc-linux (Cross-Platform: Linux & Windows)

**Alienware Command Center mã nguồn mở cho cả Linux và Windows** — viết bằng **Rust + GPUI**, siêu nhẹ RAM (~40 MB), kiến trúc Clean-Room hỗ trợ đầy đủ Thermal Profiles, Custom Fan Curve, AlienFX RGB, Quản lý Pin/Công suất và Game Profile tự động.

## Hỗ trợ đa nền tảng
- **Linux**: `LinuxSysfsBackend` (`/sys/firmware/acpi/platform_profile`, `hwmon`, `power_supply/BAT0`, USB HID `/dev/hidraw*`), đi kèm `systemd` & `udev` rules.
- **Windows 11**: `WindowsWmiBackend` (WMI + Direct3D11 GPUI), thay thế gọn nhẹ cho AWCC 6.x gốc.

## Tính năng chính
- **Thermal & Fan Control**: Hỗ trợ `Quiet`, `Balanced`, `Performance`, `FullSpeed`, `BatterySaver`, `Custom` với bộ nội suy Fan Curve đa điểm và cơ chế bảo vệ quá nhiệt (`>= 95°C` tự ép quạt 100%).
- **AlienFX RGB Engine**: Bộ mã hóa gói tin USB HID 33-byte chuẩn cho các vùng đèn (Keyboard, Logo, Lightbar, Tron) với hiệu ứng Static, Pulse, Morph, Spectrum.
- **Power & Battery**: Cấu hình ngưỡng sạc pin Dell (`Standard`, `ExpressCharge`, `PrimarilyAC`, `Custom`) và TCC Offset.
- **Game Profiles**: Tự động chuyển cấu hình khi mở game và khôi phục khi thoát.
- **Đóng gói chuẩn Linux**: Đi kèm `systemd` service (`awccd.service`) và `udev` rules (`99-alienware-fx.rules`).

## Build & Kiểm thử
```bash
cargo build --workspace
cargo test --workspace
```

## Sử dụng CLI nhanh
```bash
cargo run -p awcc-cli -- telemetry
cargo run -p awcc-cli -- profile set performance
cargo run -p awcc-cli -- rgb set --zone keyboard --color "#00FFFF" --effect static
cargo run -p awcc-cli -- battery set-custom --start 55 --stop 80
```
