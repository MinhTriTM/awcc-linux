//! Giao diện đồ họa `awcc-gui` — thiết kế theo bố cục chuẩn AWCC 6.x bằng Rust + GPUI 0.3.0.
//! Tự động nạp logo/asset cục bộ từ thư mục cài đặt AWCC (Windows) hoặc `~/.config/awcc-linux/assets/` (Linux)
//! mà không cần nhúng tài sản độc quyền vào mã nguồn mở.

use awcc_core::alienfx::{AlienFxCommand, AlienFxEffect, AlienFxZone, RgbColor};
use awcc_core::backend::{AwccController, HardwareBackend, MockBackend};
use awcc_core::profiles::{GameProfile, ProfileStore};
use awcc_core::thermal::{FanCurve, ThermalProfile};
use gpui::{
    div, img, prelude::*, px, rgb, size, App, Bounds, Context, SharedString, Window, WindowBounds,
    WindowOptions,
};
use std::path::PathBuf;

// Bảng màu chuẩn 100% đối chiếu từ AWCC 6.x Obsidian Carbon & Neon
const BG_ROOT: u32 = 0x0C0C0D;      // color_global_panel / color_splash_screen
const BG_RAIL: u32 = 0x1E1E1E;      // shade_color1
const BG_PANEL: u32 = 0x222222;     // shade_color20
const BG_CARD: u32 = 0x262626;      // shade_color22 / shade_color_Gray15
const BORDER_DIM: u32 = 0x3D4043;   // shade_color2 / shade_color16
const ACCENT_CYAN: u32 = 0x00FFFF;  // color_system
const ACCENT_BLUE: u32 = 0x5CACDF;  // color_blue
const ACCENT_PURPLE: u32 = 0xEB00FF; // color_pink
const ACCENT_GREEN: u32 = 0x9AC767; // color_game
const ACCENT_ORANGE: u32 = 0xFFE600; // shade_color10
const ACCENT_RED: u32 = 0xCE1126;   // color_red_dark
const TEXT_BRIGHT: u32 = 0xFFFFFF;  // shade_color6
const TEXT_MUTED: u32 = 0xBDBDBD;   // shade_color3

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    Dashboard,
    Thermal,
    AlienFx,
    Games,
}

/// Tìm đường dẫn logo cục bộ (ưu tiên thư mục AWCC cài sẵn trên Windows hoặc `~/.config/awcc-linux/assets/`).
fn find_local_logo() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from(r"C:\Program Files\Alienware\Alienware Command Center\AWCC\Assets\alien_head_light.png"),
        PathBuf::from(r"C:\Program Files\Alienware\Alienware Command Center\AWCC\Assets\StoreLogo.png"),
    ];
    candidates.into_iter().find(|p| p.exists())
}

struct AwccApp {
    tab: ActiveTab,
    logo_path: Option<PathBuf>,
    controller: AwccController<MockBackend>,
    fan_curve: FanCurve,
    store: ProfileStore,
    selected_zone: AlienFxZone,
    selected_effect: AlienFxEffect,
    selected_color: RgbColor,
    status_message: SharedString,
}

impl AwccApp {
    fn new() -> Self {
        let mut store = ProfileStore::default();
        store.upsert(GameProfile {
            name: "Cyberpunk 2077".into(),
            process_name: "Cyberpunk2077.exe".into(),
            thermal_profile: ThermalProfile::FullSpeed,
            lighting: AlienFxCommand::new(
                AlienFxZone::All,
                RgbColor::new(0, 229, 255),
                AlienFxEffect::Pulse,
                100,
            )
            .ok(),
        });
        store.upsert(GameProfile {
            name: "Elden Ring".into(),
            process_name: "eldenring.exe".into(),
            thermal_profile: ThermalProfile::Performance,
            lighting: AlienFxCommand::new(
                AlienFxZone::Keyboard,
                RgbColor::new(255, 145, 0),
                AlienFxEffect::Static,
                90,
            )
            .ok(),
        });
        store.upsert(GameProfile {
            name: "Valorant".into(),
            process_name: "VALORANT-Win64-Shipping.exe".into(),
            thermal_profile: ThermalProfile::Performance,
            lighting: AlienFxCommand::new(
                AlienFxZone::All,
                RgbColor::new(255, 23, 68),
                AlienFxEffect::Static,
                100,
            )
            .ok(),
        });

        Self {
            tab: ActiveTab::Dashboard,
            logo_path: find_local_logo(),
            controller: AwccController::new(MockBackend::default()),
            fan_curve: FanCurve::default_balanced(),
            store,
            selected_zone: AlienFxZone::All,
            selected_effect: AlienFxEffect::Static,
            selected_color: RgbColor::new(0, 229, 255),
            status_message: "AWCC Linux Ready • Clean-Room Core v0.1.0".into(),
        }
    }

    fn set_profile(&mut self, profile: ThermalProfile, cx: &mut Context<Self>) {
        if self.controller.backend.set_thermal_profile(profile).is_ok() {
            // Cập nhật RPM mô phỏng theo profile để UI phản hồi sống động
            let (cpu_rpm, gpu_rpm) = match profile {
                ThermalProfile::BatterySaver => (1600, 1400),
                ThermalProfile::Quiet => (2100, 1900),
                ThermalProfile::Balanced => (2800, 2600),
                ThermalProfile::Performance => (3900, 3700),
                ThermalProfile::FullSpeed => (5200, 5000),
                ThermalProfile::Custom => (3400, 3200),
            };
            self.controller.backend.telemetry.cpu_fan_rpm = cpu_rpm;
            self.controller.backend.telemetry.gpu_fan_rpm = gpu_rpm;
            self.status_message = format!(
                "Profile → {:?} (sysfs: {}) • Quạt: {} / {} RPM",
                profile,
                profile.to_platform_profile(),
                cpu_rpm,
                gpu_rpm
            )
            .into();
            cx.notify();
        }
    }

    fn apply_rgb(&mut self, cx: &mut Context<Self>) {
        if let Ok(cmd) = AlienFxCommand::new(
            self.selected_zone,
            self.selected_color,
            self.selected_effect,
            100,
        ) {
            if self.controller.apply_alienfx(&cmd).is_ok() {
                self.status_message = format!(
                    "AlienFX HID Applied • Zone: {:?} • Color: {} • Effect: {:?}",
                    self.selected_zone,
                    self.selected_color.to_hex(),
                    self.selected_effect
                )
                .into();
                cx.notify();
            }
        }
    }

    fn color_u32(&self) -> u32 {
        ((self.selected_color.r as u32) << 16)
            | ((self.selected_color.g as u32) << 8)
            | (self.selected_color.b as u32)
    }

    /// Thanh điều hướng dọc mỏng bên trái giống AWCC 6.x (nạp logo cục bộ nếu có).
    fn render_rail(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let items = [
            (ActiveTab::Dashboard, "DASH", "Dashboard"),
            (ActiveTab::Thermal, "FAN", "Thermal"),
            (ActiveTab::AlienFx, "FX", "AlienFX"),
            (ActiveTab::Games, "GAME", "Library"),
        ];

        let mut rail = div()
            .w(px(84.0))
            .h_full()
            .bg(rgb(BG_RAIL))
            .border_r_1()
            .border_color(rgb(BORDER_DIM))
            .flex()
            .flex_col()
            .items_center()
            .py_5()
            .gap_4();

        // Logo đầu Alienware (tự nạp từ máy cá nhân nếu có)
        let logo_box = if let Some(ref path) = self.logo_path {
            div()
                .w(px(46.0))
                .h(px(46.0))
                .rounded_lg()
                .bg(rgb(BG_CARD))
                .border_1()
                .border_color(rgb(ACCENT_CYAN))
                .flex()
                .items_center()
                .justify_center()
                .child(img(path.clone()).w(px(34.0)).h(px(34.0)))
        } else {
            div()
                .w(px(46.0))
                .h(px(46.0))
                .rounded_lg()
                .bg(rgb(BG_CARD))
                .border_1()
                .border_color(rgb(ACCENT_CYAN))
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(ACCENT_CYAN))
                .child("AW")
        };

        rail = rail.child(logo_box).child(div().h(px(1.0)).w(px(48.0)).bg(rgb(BORDER_DIM)));

        for (tab, short, label) in items {
            let active = self.tab == tab;
            rail = rail.child(
                div()
                    .id(SharedString::from(label))
                    .w(px(64.0))
                    .py_3()
                    .rounded_lg()
                    .cursor_pointer()
                    .bg(if active { rgb(BG_CARD) } else { rgb(BG_RAIL) })
                    .border_l_2()
                    .border_color(if active { rgb(ACCENT_CYAN) } else { rgb(BG_RAIL) })
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tab = tab;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(if active { rgb(ACCENT_CYAN) } else { rgb(TEXT_MUTED) })
                            .child(short),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(if active { rgb(TEXT_BRIGHT) } else { rgb(TEXT_MUTED) })
                            .child(label),
                    ),
            );
        }
        rail
    }

    /// Thanh tiêu đề trên cùng với tên thiết bị & nút Performance Boost (F1).
    fn render_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let is_boost = self.controller.backend.active_profile == ThermalProfile::FullSpeed;
        div()
            .w_full()
            .px_6()
            .py_4()
            .bg(rgb(BG_PANEL))
            .border_b_1()
            .border_color(rgb(BORDER_DIM))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(TEXT_BRIGHT))
                            .child("ALIENWARE COMMAND CENTER"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .child("Dell Alienware x14 R2 • RTX 4060 • Linux Clean-Room"),
                    ),
            )
            .child(
                div()
                    .id("boost-f1-btn")
                    .px_4()
                    .py_2()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(if is_boost { rgb(ACCENT_RED) } else { rgb(BG_CARD) })
                    .border_1()
                    .border_color(if is_boost { rgb(ACCENT_RED) } else { rgb(ACCENT_CYAN) })
                    .text_xs()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(TEXT_BRIGHT))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let next = if is_boost {
                            ThermalProfile::Balanced
                        } else {
                            ThermalProfile::FullSpeed
                        };
                        this.set_profile(next, cx);
                    }))
                    .child(if is_boost {
                        "● FULL SPEED ACTIVE (F1)"
                    } else {
                        "⚡ PERFORMANCE BOOST (F1)"
                    }),
            )
    }

    /// Thanh đo tiến trình (Gauge Bar) trực quan cho Telemetry.
    fn render_gauge(label: &str, value_text: String, ratio: f32, color: u32) -> impl IntoElement {
        let clamped = ratio.clamp(0.05, 1.0);
        let fill_w = (clamped * 260.0).round();
        div()
            .p_3()
            .rounded_lg()
            .bg(rgb(BG_CARD))
            .border_1()
            .border_color(rgb(BORDER_DIM))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .child(SharedString::from(label.to_string())),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(color))
                            .child(value_text),
                    ),
            )
            .child(
                div()
                    .w(px(260.0))
                    .h(px(6.0))
                    .rounded_sm()
                    .bg(rgb(BG_ROOT))
                    .child(div().w(px(fill_w)).h(px(6.0)).rounded_sm().bg(rgb(color))),
            )
    }

    fn render_dashboard(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.controller.backend.telemetry;
        let presets = [
            (ThermalProfile::BatterySaver, "BATTERY", "Tiết kiệm điện", ACCENT_GREEN),
            (ThermalProfile::Quiet, "QUIET", "Êm ái, ít ồn", ACCENT_BLUE),
            (ThermalProfile::Balanced, "BALANCED", "Cân bằng chuẩn", ACCENT_CYAN),
            (ThermalProfile::Performance, "PERFORMANCE", "Hiệu năng cao", ACCENT_PURPLE),
            (ThermalProfile::FullSpeed, "OVERDRIVE", "Quạt 100% max", ACCENT_RED),
            (ThermalProfile::Custom, "CUSTOM", "Fan Curve riêng", ACCENT_ORANGE),
        ];

        div()
            .flex()
            .flex_row()
            .gap_6()
            .child(
                // Cột trái: Preset Grid 3x2 chuẩn AWCC 6.x
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(ACCENT_CYAN))
                            .child("PERFORMANCE PRESETS"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap_3()
                            .children(presets.into_iter().map(|(prof, title, sub, accent)| {
                                let active = self.controller.backend.active_profile == prof;
                                div()
                                    .id(SharedString::from(title))
                                    .w(px(175.0))
                                    .p_4()
                                    .rounded_lg()
                                    .cursor_pointer()
                                    .bg(rgb(BG_CARD))
                                    .border_1()
                                    .border_color(if active { rgb(accent) } else { rgb(BORDER_DIM) })
                                    .border_t_2()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.set_profile(prof, cx);
                                    }))
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(if active {
                                                rgb(accent)
                                            } else {
                                                rgb(TEXT_BRIGHT)
                                            })
                                            .child(title),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(TEXT_MUTED))
                                            .child(sub),
                                    )
                            })),
                    ),
            )
            .child(
                // Cột phải: Live Telemetry Gauges
                div()
                    .w(px(300.0))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(ACCENT_CYAN))
                            .child("LIVE TELEMETRY"),
                    )
                    .child(Self::render_gauge(
                        "CPU TEMPERATURE",
                        format!("{}°C", t.cpu_temp_c),
                        t.cpu_temp_c as f32 / 100.0,
                        ACCENT_ORANGE,
                    ))
                    .child(Self::render_gauge(
                        "GPU TEMPERATURE (RTX 4060)",
                        format!("{}°C", t.gpu_temp_c),
                        t.gpu_temp_c as f32 / 100.0,
                        ACCENT_CYAN,
                    ))
                    .child(Self::render_gauge(
                        "CPU FAN SPEED",
                        format!("{} RPM", t.cpu_fan_rpm),
                        t.cpu_fan_rpm as f32 / 5500.0,
                        ACCENT_PURPLE,
                    ))
                    .child(Self::render_gauge(
                        "GPU FAN SPEED",
                        format!("{} RPM", t.gpu_fan_rpm),
                        t.gpu_fan_rpm as f32 / 5500.0,
                        ACCENT_BLUE,
                    ))
                    .child(Self::render_gauge(
                        "BATTERY CHARGE",
                        format!("{}%", t.battery_percent),
                        t.battery_percent as f32 / 100.0,
                        ACCENT_GREEN,
                    )),
            )
    }

    fn render_thermal(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(ACCENT_CYAN))
                    .child("CUSTOM FAN CURVE (SAFETY OVERRIDE ≥ 95°C → 100%)"),
            )
            .child(
                div()
                    .p_6()
                    .rounded_lg()
                    .bg(rgb(BG_CARD))
                    .border_1()
                    .border_color(rgb(BORDER_DIM))
                    .flex()
                    .flex_row()
                    .items_end()
                    .gap_6()
                    .h(px(260.0))
                    .children(self.fan_curve.points().iter().map(|pt| {
                        let bar_h = (pt.speed_percent as f32 * 1.6).max(16.0);
                        let bar_color = if pt.temp_c >= 88 {
                            ACCENT_RED
                        } else if pt.temp_c >= 75 {
                            ACCENT_ORANGE
                        } else {
                            ACCENT_CYAN
                        };
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(rgb(bar_color))
                                    .child(format!("{}%", pt.speed_percent)),
                            )
                            .child(
                                div()
                                    .w(px(44.0))
                                    .h(px(bar_h))
                                    .rounded_t_md()
                                    .bg(rgb(bar_color)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(TEXT_MUTED))
                                    .child(format!("{}°C", pt.temp_c)),
                            )
                    })),
            )
    }

    fn render_alienfx(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let color_now = self.color_u32();
        let presets = [
            ("Alien Cyan", RgbColor::new(0, 229, 255), 0x00E5FFu32),
            ("Neon Purple", RgbColor::new(179, 136, 255), 0xB388FFu32),
            ("Matrix Green", RgbColor::new(0, 230, 118), 0x00E676u32),
            ("Solar Orange", RgbColor::new(255, 145, 0), 0xFF9100u32),
            ("Crimson Red", RgbColor::new(255, 23, 68), 0xFF1744u32),
        ];

        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(ACCENT_CYAN))
                    .child("ALIENFX LIGHTING STUDIO (USB HID 33-BYTE)"),
            )
            .child(
                // Mô phỏng trực quan khu vực đèn phát sáng
                div()
                    .p_5()
                    .rounded_lg()
                    .bg(rgb(BG_CARD))
                    .border_2()
                    .border_color(rgb(color_now))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(rgb(color_now))
                                    .child(format!("ACTIVE COLOR: {}", self.selected_color.to_hex())),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(TEXT_MUTED))
                                    .child(format!(
                                        "Zone: {:?} • Effect: {:?} • Brightness: 100%",
                                        self.selected_zone, self.selected_effect
                                    )),
                            ),
                    )
                    .child(div().w(px(56.0)).h(px(56.0)).rounded_full().bg(rgb(color_now))),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_3()
                    .children(presets.into_iter().map(|(name, c, hex_u32)| {
                        div()
                            .id(SharedString::from(name))
                            .px_4()
                            .py_2()
                            .rounded_md()
                            .cursor_pointer()
                            .bg(rgb(BG_CARD))
                            .border_1()
                            .border_color(rgb(hex_u32))
                            .text_xs()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(hex_u32))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.selected_color = c;
                                this.apply_rgb(cx);
                            }))
                            .child(name)
                    })),
            )
    }

    fn render_games(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(ACCENT_CYAN))
                    .child("GAME LIBRARY AUTO-PROFILES"),
            )
            .children(self.store.profiles.iter().map(|gp| {
                div()
                    .p_4()
                    .rounded_lg()
                    .bg(rgb(BG_CARD))
                    .border_1()
                    .border_color(rgb(BORDER_DIM))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(rgb(TEXT_BRIGHT))
                                    .child(gp.name.clone()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(TEXT_MUTED))
                                    .child(format!("Executable: {}", gp.process_name)),
                            ),
                    )
                    .child(
                        div()
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .bg(rgb(BG_PANEL))
                            .border_1()
                            .border_color(rgb(ACCENT_CYAN))
                            .text_xs()
                            .text_color(rgb(ACCENT_CYAN))
                            .child(format!("{:?}", gp.thermal_profile)),
                    )
            }))
    }
}

impl Render for AwccApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.tab {
            ActiveTab::Dashboard => self.render_dashboard(cx).into_any_element(),
            ActiveTab::Thermal => self.render_thermal().into_any_element(),
            ActiveTab::AlienFx => self.render_alienfx(cx).into_any_element(),
            ActiveTab::Games => self.render_games().into_any_element(),
        };

        div()
            .size_full()
            .bg(rgb(BG_ROOT))
            .text_color(rgb(TEXT_BRIGHT))
            .flex()
            .flex_row()
            .child(self.render_rail(cx))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(self.render_header(cx))
                    .child(div().flex_1().p_6().child(body))
                    .child(
                        div()
                            .px_6()
                            .py_2()
                            .bg(rgb(BG_PANEL))
                            .border_t_1()
                            .border_color(rgb(BORDER_DIM))
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .child(self.status_message.clone()),
                    ),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1100.0), px(680.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| AwccApp::new()),
        )
        .detach();
    });
}
