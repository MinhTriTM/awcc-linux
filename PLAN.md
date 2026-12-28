# Kế Hoạch Kiến Trúc & Triển Khai — `awcc-linux`

Dự án mã nguồn mở tái tạo toàn diện **Alienware Command Center (AWCC 6.x)** cho hệ điều hành **Linux** theo phương pháp **Clean-Room Engineering**, tối ưu cho dòng máy Dell Alienware (x14 R2, x16, m16, m18, Aurora).

---

## 1. Đối Chiếu Kiến Trúc (AWCC 6.x Windows → `awcc-linux`)

| Module gốc (Windows AWCC 6.x) | Chức năng cốt lõi | Thành phần tương đương trên Linux |
|---|---|---|
| `AWCC.SCSubAgent` + `DellTechHub` | Điều khiển Thermal Profile, tốc độ quạt, giới hạn công suất, pin | `awccd` (Systemd Daemon) + `awcc-core::thermal` + `awcc-core::power` |
| `Subsystems` (AlienFX) | Điều khiển đèn RGB (bàn phím, logo, lightbar), hiệu ứng động | `awcc-core::alienfx` (USB HID packet encoder + `hidraw` backend) |
| `AWCC.UCSubAgent` (`GameEyeApp`) | Tự nhận diện game/ứng dụng đang chạy để chuyển profile | `awcc-core::profiles` + `awccd` process watcher (`/proc`) |
| `AWCC` (GUI) + `AWCC Overlay` | Bảng điều khiển, biểu đồ nhiệt độ/RPM, chỉnh Fan Curve & RGB | `awcc-cli` (CLI đầy đủ) + Desktop UI (Tauri/GTK4 — Giai đoạn 4) |

---

## 2. Cấu Trúc Mã Nguồn (Rust Workspace)

- `crates/awcc-core`: Thư viện lõi độc lập phần cứng (trait `HardwareBackend`), bao gồm:
  - `thermal`: Thermal Profile (`Quiet`, `Balanced`, `Performance`, `FullSpeed`, `BatterySaver`, `Custom`), nội suy tuyến tính Fan Curve đa điểm, kiểm tra an toàn nhiệt độ (Thermal Safety Override ≥ 95°C → ép quạt 100%).
  - `alienfx`: Bộ mã hóa gói tin USB HID cho AlienFX (Static, Pulse, Morph, Spectrum, Off), quản lý nhiều vùng đèn (Keyboard, Logo, Lightbar, Tron) và kiểm tra hợp lệ màu RGB/độ sáng.
  - `power`: Quản lý ngưỡng sạc pin Dell (`Standard`, `ExpressCharge`, `PrimarilyAC`, `Adaptive`, `Custom(start, stop)`), giới hạn công suất CPU PL1/PL2 & TCC Offset.
  - `profiles`: Quản lý Game/App Profiles (khớp tên tiến trình → tự động áp dụng Thermal + AlienFX + Power preset) và lưu/đọc JSON nguyên tử.
  - `backend`: Trait `HardwareBackend` + `LinuxSysfsBackend` (đọc/ghi `/sys/firmware/acpi/platform_profile`, `/sys/class/hwmon`, `/sys/class/power_supply/BAT0`) + `MockBackend` cho kiểm thử tự động đa nền tảng.
- `crates/awccd`: Daemon chạy nền Linux (`systemd`), điều khiển vòng lặp fan curve theo nhiệt độ thực tế và tự động chuyển profile theo game.
- `crates/awcc-cli`: Công cụ dòng lệnh `awcc` đầy đủ tính năng.

---

## 3. Lộ Trình 4 Giai Đoạn

- [x] **Giai đoạn 1**: Khảo sát cấu trúc AWCC 6.x, lập đặc tả Clean-Room (`docs/REA_CLEAN_ROOM_SPEC.md`) và khởi tạo Rust Workspace.
- [x] **Giai đoạn 2**: Xây dựng hoàn chỉnh `awcc-core`, `awccd`, `awcc-cli` kèm bộ siêu Unit Test (bao phủ 100% logic cốt lõi, edge cases, property/invariant checks, thermal safety, HID packet framing, atomic config I/O).
- [ ] **Giai đoạn 3**: Tích hợp trực tiếp `hidapi`/`rusb` cho AlienFX USB HID trên phần cứng thật + giao diện D-Bus (`zbus`) cho `awccd`.
- [ ] **Giai đoạn 4**: Xây dựng Desktop GUI (`crates/awcc-gui`) bằng **Rust + GPUI** (GPU-accelerated, Vulkan/Wayland/X11, siêu nhẹ RAM ~30–60 MB) + đóng gói `.deb`, `.rpm`, `PKGBUILD` (Arch AUR).
