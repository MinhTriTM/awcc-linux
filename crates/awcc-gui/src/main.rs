//! Giao diện đồ họa `awcc-gui` viết bằng Rust + GPUI (GPU-accelerated, siêu nhẹ RAM).
//! Thiết kế Sci-Fi Dark Theme sạch bản quyền (MIT) với 4 phân hệ:
//! Dashboard, Thermal & Fan, AlienFX RGB và Game Profiles.

use awcc_core::alienfx::{AlienFxCommand, AlienFxEffect, AlienFxZone, RgbColor};
use awcc_core::backend::{AwccController, HardwareBackend, MockBackend};
use awcc_core::profiles::{GameProfile, ProfileStore};
use awcc_core::thermal::{FanCurve, ThermalProfile};
use gpui::{
    div, prelude::*, px, rgb, size, App, Bounds, Context, SharedString, Window, WindowBounds,
    WindowOptions,
};

// Bảng màu Sci-Fi Dark Theme
const BG_ROOT: u32 = 0x0B0E14;
const BG_SIDEBAR: u32 = 0x101520;
const BG_CARD: u32 = 0x151C2B;
const BORDER_SUBTLE: u32 = 0x222E45;
const ACCENT_CYAN: u32 = 0x00F0FF;
const ACCENT_PURPLE: u32 = 0xB026FF;
const ACCENT_GREEN: u32 = 0x00E676;
const ACCENT_ORANGE: u32 = 0xFF9100;
const TEXT_PRIMARY: u32 = 0xE6EDF7;
const TEXT_MUTED: u32 = 0x8A9BB8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    Dashboard,
    Thermal,
    AlienFx,
    Games,
}

struct AwccApp {
    tab: ActiveTab,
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
                RgbColor::new(0, 240, 255),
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

        Self {
            tab: ActiveTab::Dashboard,
            controller: AwccController::new(MockBackend::default()),
            fan_curve: FanCurve::default_balanced(),
            store,
            selected_zone: AlienFxZone::Keyboard,
            selected_effect: AlienFxEffect::Static,
            selected_color: RgbColor::new(0, 240, 255),
            status_message: "Sẵn sàng • Backend: MockBackend (Clean-Room Linux Ready)".into(),
        }
    }

    fn set_profile(&mut self, profile: ThermalProfile, cx: &mut Context<Self>) {
        if let Ok(()) = self.controller.backend.set_thermal_profile(profile) {
            self.status_message = format!(
                "Đã chuyển Thermal Profile → {:?} (sysfs: {})",
                profile,
                profile.to_platform_profile()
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
                    "Đã gửi 4 gói HID AlienFX → vùng {:?}, màu {}, hiệu ứng {:?}",
                    self.selected_zone,
                    self.selected_color.to_hex(),
                    self.selected_effect
                )
                .into();
                cx.notify();
            }
        }
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let tabs = [
            (ActiveTab::Dashboard, "Dashboard"),
            (ActiveTab::Thermal, "Thermal & Fan"),
            (ActiveTab::AlienFx, "AlienFX RGB"),
            (ActiveTab::Games, "Game Profiles"),
        ];

        div()
            .w(px(220.0))
            .h_full()
            .bg(rgb(BG_SIDEBAR))
            .border_r_1()
            .border_color(rgb(BORDER_SUBTLE))
            .flex()
            .flex_col()
            .p_4()
            .gap_3()
            .child(
                div()
                    .pb_4()
                    .border_b_1()
                    .border_color(rgb(BORDER_SUBTLE))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(ACCENT_CYAN))
                            .child("AWCC LINUX"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .child("Open-Source • Rust + GPUI"),
                    ),
            )
            .children(tabs.into_iter().map(|(tab, label)| {
                let is_active = self.tab == tab;
                div()
                    .id(SharedString::from(label))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(if is_active {
                        rgb(BG_CARD)
                    } else {
                        rgb(BG_SIDEBAR)
                    })
                    .border_1()
                    .border_color(if is_active {
                        rgb(ACCENT_CYAN)
                    } else {
                        rgb(BG_SIDEBAR)
                    })
                    .text_sm()
                    .text_color(if is_active {
                        rgb(ACCENT_CYAN)
                    } else {
                        rgb(TEXT_PRIMARY)
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.tab = tab;
                        cx.notify();
                    }))
                    .child(label)
            }))
    }

    fn render_metric_card(title: &str, value: String, accent: u32) -> impl IntoElement {
        div()
            .flex_1()
            .p_4()
            .rounded_lg()
            .bg(rgb(BG_CARD))
            .border_1()
            .border_color(rgb(BORDER_SUBTLE))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(TEXT_MUTED))
                    .child(SharedString::from(title.to_string())),
            )
            .child(
                div()
                    .text_2xl()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(accent))
                    .child(value),
            )
    }

    fn render_dashboard(&self) -> impl IntoElement {
        let t = self.controller.backend.telemetry;
        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .text_xl()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(TEXT_PRIMARY))
                    .child("System Telemetry Dashboard"),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_4()
                    .child(Self::render_metric_card(
                        "CPU TEMP",
                        format!("{}°C", t.cpu_temp_c),
                        ACCENT_ORANGE,
                    ))
                    .child(Self::render_metric_card(
                        "GPU TEMP",
                        format!("{}°C", t.gpu_temp_c),
                        ACCENT_CYAN,
                    ))
                    .child(Self::render_metric_card(
                        "BATTERY",
                        format!("{}%", t.battery_percent),
                        ACCENT_GREEN,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_4()
                    .child(Self::render_metric_card(
                        "CPU FAN",
                        format!("{} RPM", t.cpu_fan_rpm),
                        ACCENT_PURPLE,
                    ))
                    .child(Self::render_metric_card(
                        "GPU FAN",
                        format!("{} RPM", t.gpu_fan_rpm),
                        ACCENT_CYAN,
                    ))
                    .child(Self::render_metric_card(
                        "ACTIVE PROFILE",
                        format!("{:?}", self.controller.backend.active_profile),
                        ACCENT_GREEN,
                    )),
            )
    }

    fn render_thermal(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let profiles = [
            (ThermalProfile::BatterySaver, "Battery Saver"),
            (ThermalProfile::Quiet, "Quiet"),
            (ThermalProfile::Balanced, "Balanced"),
            (ThermalProfile::Performance, "Performance"),
            (ThermalProfile::FullSpeed, "Full Speed"),
            (ThermalProfile::Custom, "Custom"),
        ];

        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .text_xl()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(TEXT_PRIMARY))
                    .child("Thermal Profiles & Fan Curve"),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap_3()
                    .children(profiles.into_iter().map(|(prof, name)| {
                        let active = self.controller.backend.active_profile == prof;
                        div()
                            .id(SharedString::from(name))
                            .px_4()
                            .py_2()
                            .rounded_md()
                            .cursor_pointer()
                            .bg(rgb(BG_CARD))
                            .border_1()
                            .border_color(if active {
                                rgb(ACCENT_CYAN)
                            } else {
                                rgb(BORDER_SUBTLE)
                            })
                            .text_sm()
                            .text_color(if active {
                                rgb(ACCENT_CYAN)
                            } else {
                                rgb(TEXT_PRIMARY)
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_profile(prof, cx);
                            }))
                            .child(name)
                    })),
            )
            .child(
                div()
                    .p_4()
                    .rounded_lg()
                    .bg(rgb(BG_CARD))
                    .border_1()
                    .border_color(rgb(BORDER_SUBTLE))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(ACCENT_CYAN))
                            .child("Fan Curve (Bảo vệ quá nhiệt ≥ 95°C → 100%)"),
                    )
                    .children(self.fan_curve.points().iter().map(|pt| {
                        div()
                            .text_sm()
                            .text_color(rgb(TEXT_PRIMARY))
                            .child(format!("• {}°C  →  {}% tốc độ quạt", pt.temp_c, pt.speed_percent))
                    })),
            )
    }

    fn render_alienfx(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let presets = [
            ("Alien Cyan", RgbColor::new(0, 240, 255), 0x00F0FFu32),
            ("Neon Purple", RgbColor::new(176, 38, 255), 0xB026FFu32),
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
                    .text_xl()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(TEXT_PRIMARY))
                    .child("AlienFX RGB Lighting (USB HID)"),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_3()
                    .children(presets.into_iter().map(|(name, color, hex_u32)| {
                        let active = self.selected_color == color;
                        div()
                            .id(SharedString::from(name))
                            .px_4()
                            .py_2()
                            .rounded_md()
                            .cursor_pointer()
                            .bg(rgb(BG_CARD))
                            .border_1()
                            .border_color(if active {
                                rgb(hex_u32)
                            } else {
                                rgb(BORDER_SUBTLE)
                            })
                            .text_sm()
                            .text_color(rgb(hex_u32))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.selected_color = color;
                                this.apply_rgb(cx);
                            }))
                            .child(name)
                    })),
            )
            .child(
                div()
                    .p_4()
                    .rounded_lg()
                    .bg(rgb(BG_CARD))
                    .border_1()
                    .border_color(rgb(BORDER_SUBTLE))
                    .text_sm()
                    .text_color(rgb(TEXT_MUTED))
                    .child(format!(
                        "Vùng đang chọn: {:?} • Hiệu ứng: {:?} • Mã màu: {}",
                        self.selected_zone,
                        self.selected_effect,
                        self.selected_color.to_hex()
                    )),
            )
    }

    fn render_games(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .text_xl()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(TEXT_PRIMARY))
                    .child("Game Profiles (Tự động chuyển qua awccd)"),
            )
            .children(self.store.profiles.iter().map(|gp| {
                div()
                    .p_4()
                    .rounded_lg()
                    .bg(rgb(BG_CARD))
                    .border_1()
                    .border_color(rgb(BORDER_SUBTLE))
                    .flex()
                    .flex_row()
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
                                    .text_color(rgb(TEXT_PRIMARY))
                                    .child(gp.name.clone()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(TEXT_MUTED))
                                    .child(format!("Process: {}", gp.process_name)),
                            ),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(ACCENT_CYAN))
                            .child(format!("{:?}", gp.thermal_profile)),
                    )
            }))
    }
}

impl Render for AwccApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = match self.tab {
            ActiveTab::Dashboard => self.render_dashboard().into_any_element(),
            ActiveTab::Thermal => self.render_thermal(cx).into_any_element(),
            ActiveTab::AlienFx => self.render_alienfx(cx).into_any_element(),
            ActiveTab::Games => self.render_games().into_any_element(),
        };

        div()
            .size_full()
            .bg(rgb(BG_ROOT))
            .text_color(rgb(TEXT_PRIMARY))
            .flex()
            .flex_row()
            .child(self.render_sidebar(cx))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .justify_between()
                    .p_6()
                    .child(content)
                    .child(
                        div()
                            .pt_3()
                            .border_t_1()
                            .border_color(rgb(BORDER_SUBTLE))
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .child(self.status_message.clone()),
                    ),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1024.0), px(640.0)), cx);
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
