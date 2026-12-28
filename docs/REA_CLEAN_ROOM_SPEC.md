# Đặc Tả Clean-Room — Alienware Command Center (AWCC 6.x → Linux)

Tài liệu này mô tả đặc tả kỹ thuật sạch (Clean-Room Specification) đối chiếu các phân hệ của Alienware Command Center 6.x trên Windows sang giao diện phần cứng chuẩn Linux.

## 1. Giao diện Thermal & Fan Control
- **WMI GUID trên phần cứng Dell Alienware**: `A70591CE-A997-11DA-B012-B622A1EF5492` (được hỗ trợ trong Linux kernel module `alienware-wmi`).
- **Linux Sysfs Mapping**:
  - Thermal Profile: `/sys/firmware/acpi/platform_profile` (`quiet`, `balanced`, `performance`, `low-power`).
  - Cảm biến nhiệt độ & RPM quạt: `/sys/class/hwmon/hwmon*/temp*_input`, `/sys/class/hwmon/hwmon*/fan*_input`.
- **Quy tắc an toàn nhiệt (Thermal Safety Invariant)**:
  - Khi nhiệt độ CPU hoặc GPU đạt ngưỡng nguy hiểm (`>= 95°C`), hệ thống bắt buộc kích hoạt chế độ bảo vệ, đẩy tốc độ quạt mục tiêu lên `100%` bất kể Fan Curve tùy chỉnh đặt thấp hơn.

## 2. Giao diện AlienFX RGB (USB HID)
- **Vendor ID**: `0x187c` (Alienware Corporation) / `0x0d62` (Darfon Per-Key RGB trên một số dòng x14/m16).
- **Cơ chế gói tin**: Khung lệnh 33 byte (Report ID `0x02` + 32 byte payload) hỗ trợ các lệnh:
  - `0x21`: Reset / chuẩn bị phiên ghi màu
  - `0x22`: Set Color (Zone bitmask, R, G, B)
  - `0x23`: Set Effect (Static, Pulse, Morph, Spectrum)
  - `0x24`: Set Brightness (0–100%)
  - `0x26`: Execute / Apply

## 3. Quản lý Pin & Công suất (Power Management)
- **Linux Sysfs**: `/sys/class/power_supply/BAT0/charge_control_start_threshold` và `charge_control_end_threshold`.
- **Ràng buộc an toàn**: `start_threshold` ∈ `[50, 95]`, `end_threshold` ∈ `[55, 100]`, và `end_threshold - start_threshold >= 5`.

## 4. Game Profile Automation (Thay thế `AWCC.UCSubAgent` / `GameEyeApp`)
- Quét danh sách tiến trình từ `/proc/<pid>/comm` (trên Linux).
- Khi phát hiện tiến trình trùng khớp với Game Profile đã cấu hình → tự động chuyển Thermal Profile + AlienFX Theme.
- Khi game thoát → tự động khôi phục về Default Profile.
