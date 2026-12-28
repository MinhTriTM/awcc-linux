//! Giao diện `awcc-gui` — AWCC 6.x Fidelity Edition bằng Rust + GPUI 0.3.0.
//! Sử dụng bảng màu chuẩn từ `Colors.xaml`, đồng hồ tròn Radial Gauges vẽ vector (`gpui::canvas`),
//! đồ thị đường Fan Curve vector, nạp trực tiếp logo cục bộ và hỗ trợ đa nền tảng Windows + Linux.

use awcc_core::alienfx::{AlienFxCommand, AlienFxEffect, AlienFxZone, RgbColor};
use awcc_core::audio::{AudioConfig, AudioPreset};
use awcc_core::backend::{AwccController, HardwareBackend, MockBackend};
use awcc_core::overlay::{OverlayConfig, OverlayPosition};
use awcc_core::per_key::PerKeyMap;
use awcc_core::profiles::{GameProfile, ProfileStore};
use awcc_core::thermal::{FanCurve, ThermalProfile};
use gpui::{
    canvas, div, img, point, prelude::*, px, rgb, size, App, Bounds, Context, PathBuilder,
    SharedString, Window, WindowBounds, WindowOptions,
};
use std::f32::consts::PI;
use std::path::PathBuf;

// Bảng màu chuẩn 100% đối chiếu từ AWCC 6.x `Colors.xaml`
const BG_ROOT: u32 = 0x0C0C0D;      // color_global_panel
const BG_RAIL: u32 = 0x1E1E1E;      // shade_color1
const BG_PANEL: u32 = 0x222222;     // shade_color20
const BG_CARD: u32 = 0x262626;      // shade_color22
const BG_CARD_HOVER: u32 = 0x2D2D2D; // shade_color15
const BORDER_DIM: u32 = 0x3D4043;   // shade_color2
const ACCENT_CYAN: u32 = 0x00FFFF;  // color_system
const ACCENT_BLUE: u32 = 0x5CACDF;  // color_blue
const ACCENT_PURPLE: u32 = 0xEB00FF; // color_pink
const ACCENT_GREEN: u32 = 0x9AC767; // color_game
const ACCENT_YELLOW: u32 = 0xFFE600; // shade_color10
const ACCENT_RED: u32 = 0xCE1126;   // color_red_dark
const TEXT_BRIGHT: u32 = 0xFFFFFF;  // shade_color6
const TEXT_MUTED: u32 = 0xBDBDBD;   // shade_color3

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    Dashboard,
    Thermal,
    AlienFx,
    Audio,
    Overlay,
    Games,
}

fn find_local_logo() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from(r"D:\Projects\awcc-opens\awcc-origin\extracted\assets\AWCC\Assets\alien_head_light.png"),
        PathBuf::from(r"C:\Program Files\Alienware\Alienware Command Center\AWCC\Assets\alien_head_light.png"),
        PathBuf::from(r"C:\Program Files\Alienware\Alienware Command Center\AWCC\Assets\StoreLogo.png"),
    ];
    candidates.into_iter().find(|p| p.exists())
}

/// Vẽ đồng hồ tròn Radial Gauge 270° chuẩn AWCC 6.x bằng `gpui::canvas` + `PathBuilder`.
fn render_radial_gauge(
    title: &str,
    value_text: String,
    unit: &str,
    ratio: f32,
    accent: u32,
) -> impl IntoElement {
    let clamped = ratio.clamp(0.02, 1.0);
    let title_s = SharedString::from(title.to_string());
    let unit_s = SharedString::from(unit.to_string());

    div()
        .w(px(164.0))
        .h(px(178.0))
        .p_3()
        .rounded_lg()
        .bg(rgb(BG_CARD))
        .border_1()
        .border_color(rgb(BORDER_DIM))
        .flex()
        .flex_col()
        .items_center()
        .justify_between()
        .child(
            div()
                .relative()
                .w(px(124.0))
                .h(px(124.0))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let cx = bounds.origin.x + bounds.size.width / 2.0;
                            let cy = bounds.origin.y + bounds.size.height / 2.0;
                            let r = px(50.0);
                            let start_deg = 135.0_f32;
                            let sweep_deg = 270.0_f32;

                            // Vẽ vòng nền xám (track)
                            let mut bg_builder = PathBuilder::stroke(px(8.0));
                            let steps = 40;
                            for i in 0..=steps {
                                let angle = (start_deg + sweep_deg * (i as f32 / steps as f32))
                                    * PI
                                    / 180.0;
                                let pt = point(cx + r * angle.cos(), cy + r * angle.sin());
                                if i == 0 {
                                    bg_builder.move_to(pt);
                                } else {
                                    bg_builder.line_to(pt);
                                }
                            }
                            if let Ok(path) = bg_builder.build() {
                                window.paint_path(path, rgb(BORDER_DIM));
                            }

                            // Vẽ cung tiến độ neon (progress arc)
                            let mut fg_builder = PathBuilder::stroke(px(8.0));
                            let fg_steps = ((steps as f32) * clamped).max(2.0) as usize;
                            for i in 0..=fg_steps {
                                let angle = (start_deg
                                    + sweep_deg * clamped * (i as f32 / fg_steps as f32))
                                    * PI
                                    / 180.0;
                                let pt = point(cx + r * angle.cos(), cy + r * angle.sin());
                                if i == 0 {
                                    fg_builder.move_to(pt);
                                } else {
                                    fg_builder.line_to(pt);
                                }
                            }
                            if let Ok(path) = fg_builder.build() {
                                window.paint_path(path, rgb(accent));
                            }
                        },
                    )
                    .absolute()
                    .inset_0(),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .child(
                            div()
                                .text_xl()
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(rgb(TEXT_BRIGHT))
                                .child(value_text),
                        )
                        .child(div().text_xs().text_color(rgb(accent)).child(unit_s)),
                ),
        )
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(TEXT_MUTED))
                .child(title_s),
        )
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
    per_key: PerKeyMap,
    audio_config: AudioConfig,
    overlay_config: OverlayConfig,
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
                RgbColor::new(0, 255, 255),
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
                RgbColor::new(255, 230, 0),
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
                RgbColor::new(206, 17, 38),
                AlienFxEffect::Static,
                100,
            )
            .ok(),
        });

        let mut per_key = PerKeyMap::new();
        per_key.set_gaming_cluster(RgbColor::new(0, 255, 255), RgbColor::new(235, 0, 255));

        Self {
            tab: ActiveTab::Dashboard,
            logo_path: find_local_logo(),
            controller: AwccController::new(MockBackend::default()),
            fan_curve: FanCurve::default_balanced(),
            store,
            selected_zone: AlienFxZone::All,
            selected_effect: AlienFxEffect::Static,
            selected_color: RgbColor::new(0, 255, 255),
            per_key,
            audio_config: AudioConfig::default(),
            overlay_config: OverlayConfig::default(),
            status_message: "AWCC 6.x Open-Source • Rust + GPUI • Cross-Platform (Windows + Linux)"
                .into(),
        }
    }

    fn set_profile(&mut self, profile: ThermalProfile, cx: &mut Context<Self>) {
        if self.controller.backend.set_thermal_profile(profile).is_ok() {
            let (cpu_rpm, gpu_rpm, cpu_t, gpu_t) = match profile {
                ThermalProfile::BatterySaver => (1600, 1400, 46, 42),
                ThermalProfile::Quiet => (2100, 1900, 52, 47),
                ThermalProfile::Balanced => (2800, 2600, 58, 52),
                ThermalProfile::Performance => (3900, 3700, 68, 62),
                ThermalProfile::FullSpeed => (5200, 5000, 64, 58),
                ThermalProfile::Custom => (3400, 3200, 60, 55),
            };
            self.controller.backend.telemetry.cpu_fan_rpm = cpu_rpm;
            self.controller.backend.telemetry.gpu_fan_rpm = gpu_rpm;
            self.controller.backend.telemetry.cpu_temp_c = cpu_t;
            self.controller.backend.telemetry.gpu_temp_c = gpu_t;
            self.status_message = format!(
                "Active Preset → {:?} (sysfs: {}) • Fan: {} / {} RPM",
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
                self.per_key
                    .set_gaming_cluster(self.selected_color, RgbColor::new(235, 0, 255));
                self.status_message = format!(
                    "AlienFX Applied • Zone: {:?} • Color: {} • Effect: {:?}",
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

    fn render_rail(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let items = [
            (ActiveTab::Dashboard, "◈", "HOME"),
            (ActiveTab::Thermal, "◎", "PERF"),
            (ActiveTab::AlienFx, "✦", "FX"),
            (ActiveTab::Audio, "♪", "AUDIO"),
            (ActiveTab::Overlay, "▣", "HUD"),
            (ActiveTab::Games, "▤", "GAMES"),
        ];

        let mut rail = div()
            .w(px(74.0))
            .h_full()
            .bg(rgb(BG_RAIL))
            .border_r_1()
            .border_color(rgb(BORDER_DIM))
            .flex()
            .flex_col()
            .items_center()
            .py_4()
            .gap_3();

        let logo_box = if let Some(ref path) = self.logo_path {
            div()
                .w(px(46.0))
                .h(px(46.0))
                .rounded_md()
                .bg(rgb(BG_ROOT))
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
                .rounded_md()
                .bg(rgb(BG_ROOT))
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

        rail = rail
            .child(logo_box)
            .child(div().h(px(1.0)).w(px(44.0)).bg(rgb(BORDER_DIM)));

        for (tab, glyph, label) in items {
            let active = self.tab == tab;
            rail = rail.child(
                div()
                    .id(SharedString::from(label))
                    .w(px(58.0))
                    .py_2()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(if active { rgb(BG_CARD) } else { rgb(BG_RAIL) })
                    .hover(|s| s.bg(rgb(BG_CARD_HOVER)))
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
                            .text_base()
                            .text_color(if active { rgb(ACCENT_CYAN) } else { rgb(TEXT_MUTED) })
                            .child(glyph),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(if active { rgb(TEXT_BRIGHT) } else { rgb(TEXT_MUTED) })
                            .child(label),
                    ),
            );
        }
        rail
    }

    fn render_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let is_boost = self.controller.backend.active_profile == ThermalProfile::FullSpeed;
        div()
            .w_full()
            .px_6()
            .py_3()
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
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .text_base()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(TEXT_BRIGHT))
                            .child("ALIENWARE COMMAND CENTER"),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .bg(rgb(BG_CARD))
                            .border_1()
                            .border_color(rgb(BORDER_DIM))
                            .text_xs()
                            .text_color(rgb(ACCENT_CYAN))
                            .child("x14 R2 • RTX 4060"),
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
                    .hover(|s| s.bg(if is_boost { rgb(ACCENT_RED) } else { rgb(BG_CARD_HOVER) }))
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
                        "● OVERDRIVE ACTIVE (F1)"
                    } else {
                        "⚡ PERFORMANCE BOOST (F1)"
                    }),
            )
    }

    fn render_dashboard(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.controller.backend.telemetry;
        let glow = self.color_u32();
        let presets = [
            (ThermalProfile::BatterySaver, "BATTERY", ACCENT_GREEN),
            (ThermalProfile::Quiet, "QUIET", ACCENT_BLUE),
            (ThermalProfile::Balanced, "BALANCED", ACCENT_CYAN),
            (ThermalProfile::Performance, "PERFORMANCE", ACCENT_PURPLE),
            (ThermalProfile::FullSpeed, "OVERDRIVE", ACCENT_RED),
            (ThermalProfile::Custom, "CUSTOM", ACCENT_YELLOW),
        ];

        div()
            .flex()
            .flex_col()
            .gap_5()
            // Hàng 1: Hero Device Stage + 4 Đồng hồ tròn Radial Gauges chuẩn AWCC 6.x
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_4()
                    .child(
                        // Hero Device Card với logo siêu nét & viền phát sáng theo màu AlienFX
                        div()
                            .w(px(260.0))
                            .h(px(178.0))
                            .p_4()
                            .rounded_lg()
                            .bg(rgb(BG_CARD))
                            .border_1()
                            .border_color(rgb(glow))
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_between()
                            .child(if let Some(ref p) = self.logo_path {
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(img(p.clone()).w(px(88.0)).h(px(88.0)))
                            } else {
                                div()
                                    .text_2xl()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(rgb(glow))
                                    .child("ALIENWARE")
                            })
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(rgb(TEXT_BRIGHT))
                                            .child("Alienware x14 R2"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(ACCENT_GREEN))
                                            .child(format!(
                                                "Battery {}% • {:?}",
                                                t.battery_percent,
                                                self.controller.backend.active_profile
                                            )),
                                    ),
                            ),
                    )
                    .child(render_radial_gauge(
                        "CPU TEMP",
                        format!("{}", t.cpu_temp_c),
                        "°C",
                        t.cpu_temp_c as f32 / 100.0,
                        ACCENT_YELLOW,
                    ))
                    .child(render_radial_gauge(
                        "GPU TEMP",
                        format!("{}", t.gpu_temp_c),
                        "°C",
                        t.gpu_temp_c as f32 / 100.0,
                        ACCENT_CYAN,
                    ))
                    .child(render_radial_gauge(
                        "CPU FAN",
                        format!("{}", t.cpu_fan_rpm),
                        "RPM",
                        t.cpu_fan_rpm as f32 / 5500.0,
                        ACCENT_PURPLE,
                    ))
                    .child(render_radial_gauge(
                        "GPU FAN",
                        format!("{}", t.gpu_fan_rpm),
                        "RPM",
                        t.gpu_fan_rpm as f32 / 5500.0,
                        ACCENT_BLUE,
                    )),
            )
            // Hàng 2: Thanh Performance Presets ngang chuẩn AWCC 6.x
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(TEXT_MUTED))
                            .child("PERFORMANCE PRESETS"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_3()
                            .children(presets.into_iter().map(|(prof, title, accent)| {
                                let active = self.controller.backend.active_profile == prof;
                                div()
                                    .id(SharedString::from(title))
                                    .flex_1()
                                    .py_4()
                                    .px_3()
                                    .rounded_lg()
                                    .cursor_pointer()
                                    .bg(rgb(BG_CARD))
                                    .hover(|s| s.bg(rgb(BG_CARD_HOVER)))
                                    .border_1()
                                    .border_color(if active { rgb(accent) } else { rgb(BORDER_DIM) })
                                    .border_b_2()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap_1()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.set_profile(prof, cx);
                                    }))
                                    .child(
                                        div()
                                            .text_xs()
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
                                            .child(prof.to_platform_profile()),
                                    )
                            })),
                    ),
            )
    }

    /// Tab Thermal: Đồ thị đường Fan Curve vẽ vector bằng `gpui::canvas` + bảng điểm.
    fn render_thermal(&self) -> impl IntoElement {
        let pts = self.fan_curve.points().to_vec();
        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(ACCENT_CYAN))
                    .child("THERMAL FAN CURVE (VECTOR CHART • OVERHEAT SAFETY ≥ 95°C → 100%)"),
            )
            .child(
                div()
                    .w_full()
                    .h(px(260.0))
                    .p_5()
                    .rounded_lg()
                    .bg(rgb(BG_CARD))
                    .border_1()
                    .border_color(rgb(BORDER_DIM))
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| {
                                let x0 = bounds.origin.x + px(24.0);
                                let y0 = bounds.origin.y + px(16.0);
                                let w = bounds.size.width - px(48.0);
                                let h = bounds.size.height - px(32.0);

                                // Lưới ngang 4 dòng
                                for i in 0..=4 {
                                    let gy = y0 + h * (i as f32 / 4.0);
                                    let mut grid = PathBuilder::stroke(px(1.0));
                                    grid.move_to(point(x0, gy));
                                    grid.line_to(point(x0 + w, gy));
                                    if let Ok(p) = grid.build() {
                                        window.paint_path(p, rgb(BORDER_DIM));
                                    }
                                }

                                // Đường nối Fan Curve màu Cyan #00FFFF
                                let mut curve_path = PathBuilder::stroke(px(3.0));
                                for (idx, pt) in pts.iter().enumerate() {
                                    let tx = ((pt.temp_c as f32 - 30.0) / 70.0).clamp(0.0, 1.0);
                                    let ty = 1.0 - (pt.speed_percent as f32 / 100.0);
                                    let p = point(x0 + w * tx, y0 + h * ty);
                                    if idx == 0 {
                                        curve_path.move_to(p);
                                    } else {
                                        curve_path.line_to(p);
                                    }
                                }
                                if let Ok(p) = curve_path.build() {
                                    window.paint_path(p, rgb(ACCENT_CYAN));
                                }
                            },
                        )
                        .size_full(),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_3()
                    .children(self.fan_curve.points().iter().map(|pt| {
                        div()
                            .flex_1()
                            .p_3()
                            .rounded_md()
                            .bg(rgb(BG_CARD))
                            .border_1()
                            .border_color(rgb(BORDER_DIM))
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(rgb(ACCENT_CYAN))
                                    .child(format!("{}%", pt.speed_percent)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(TEXT_MUTED))
                                    .child(format!("@ {}°C", pt.temp_c)),
                            )
                    })),
            )
    }

    fn render_alienfx(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let color_now = self.color_u32();
        let presets = [
            ("Alien Cyan", RgbColor::new(0, 255, 255), ACCENT_CYAN),
            ("AlienFX Pink", RgbColor::new(235, 0, 255), ACCENT_PURPLE),
            ("Game Green", RgbColor::new(154, 199, 103), ACCENT_GREEN),
            ("Solar Yellow", RgbColor::new(255, 230, 0), ACCENT_YELLOW),
            ("Thermal Red", RgbColor::new(206, 17, 38), ACCENT_RED),
        ];
        let keys_preview = ["W", "A", "S", "D", "UP", "DOWN", "LEFT", "RIGHT"];

        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(ACCENT_CYAN))
                    .child("ALIENFX LIGHTING & PER-KEY RGB STUDIO"),
            )
            .child(
                div()
                    .p_5()
                    .rounded_lg()
                    .bg(rgb(BG_CARD))
                    .border_1()
                    .border_color(rgb(color_now))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .child(format!(
                                "PER-KEY CLUSTER PREVIEW • ACTIVE: {} • EFFECT: {:?}",
                                self.selected_color.to_hex(),
                                self.selected_effect
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_2()
                            .children(keys_preview.into_iter().map(|k| {
                                let key_col = self
                                    .per_key
                                    .keys
                                    .get(k)
                                    .map(|c| {
                                        ((c.r as u32) << 16)
                                            | ((c.g as u32) << 8)
                                            | (c.b as u32)
                                    })
                                    .unwrap_or(color_now);
                                div()
                                    .w(px(54.0))
                                    .h(px(46.0))
                                    .rounded_md()
                                    .bg(rgb(BG_ROOT))
                                    .border_1()
                                    .border_color(rgb(key_col))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(rgb(key_col))
                                    .child(k)
                            })),
                    ),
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
                            .hover(|s| s.bg(rgb(BG_CARD_HOVER)))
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

    fn render_audio(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let presets = [
            (AudioPreset::Game, "GAME", [2, 1, 0, 2, 3]),
            (AudioPreset::Movie, "MOVIE", [3, 2, 0, 1, 2]),
            (AudioPreset::Music, "MUSIC", [1, 2, 1, 2, 2]),
            (AudioPreset::Voice, "VOICE", [-2, 0, 4, 3, 0]),
            (AudioPreset::Dynamic, "DYNAMIC", [1, 1, 1, 1, 1]),
            (AudioPreset::Off, "OFF", [0, 0, 0, 0, 0]),
        ];
        let bands = ["60Hz", "230Hz", "910Hz", "3.6kHz", "14kHz"];

        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(ACCENT_CYAN))
                    .child("DOLBY / AUDIO PROFILES & 5-BAND EQ"),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_3()
                    .children(presets.into_iter().map(|(p, label, eq)| {
                        let active = self.audio_config.preset == p;
                        div()
                            .id(SharedString::from(label))
                            .px_4()
                            .py_2()
                            .rounded_md()
                            .cursor_pointer()
                            .bg(rgb(BG_CARD))
                            .hover(|s| s.bg(rgb(BG_CARD_HOVER)))
                            .border_1()
                            .border_color(if active { rgb(ACCENT_CYAN) } else { rgb(BORDER_DIM) })
                            .text_xs()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(if active { rgb(ACCENT_CYAN) } else { rgb(TEXT_BRIGHT) })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Ok(cfg) = AudioConfig::new(p, eq) {
                                    this.audio_config = cfg;
                                    this.status_message =
                                        format!("Audio Preset → {:?} • EQ: {:?}", p, eq).into();
                                    cx.notify();
                                }
                            }))
                            .child(label)
                    })),
            )
            .child(
                div()
                    .p_5()
                    .rounded_lg()
                    .bg(rgb(BG_CARD))
                    .border_1()
                    .border_color(rgb(BORDER_DIM))
                    .flex()
                    .flex_row()
                    .items_end()
                    .gap_6()
                    .h(px(200.0))
                    .children(bands.iter().enumerate().map(|(i, label)| {
                        let db = self.audio_config.eq_bands_db[i];
                        let h = ((db as f32 + 12.0) * 5.0).max(12.0);
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(ACCENT_CYAN))
                                    .child(format!("{:+} dB", db)),
                            )
                            .child(
                                div()
                                    .w(px(36.0))
                                    .h(px(h))
                                    .rounded_t_sm()
                                    .bg(rgb(ACCENT_PURPLE)),
                            )
                            .child(div().text_xs().text_color(rgb(TEXT_MUTED)).child(*label))
                    })),
            )
    }

    fn render_overlay(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let positions = [
            (OverlayPosition::TopLeft, "Top-Left"),
            (OverlayPosition::TopRight, "Top-Right"),
            (OverlayPosition::BottomLeft, "Bottom-Left"),
            (OverlayPosition::BottomRight, "Bottom-Right"),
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
                    .child("IN-GAME HUD OVERLAY"),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_3()
                    .child(
                        div()
                            .id("toggle-hud")
                            .px_4()
                            .py_2()
                            .rounded_md()
                            .cursor_pointer()
                            .bg(if self.overlay_config.enabled {
                                rgb(ACCENT_GREEN)
                            } else {
                                rgb(BG_CARD)
                            })
                            .text_xs()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(if self.overlay_config.enabled {
                                rgb(BG_ROOT)
                            } else {
                                rgb(TEXT_BRIGHT)
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.overlay_config.enabled = !this.overlay_config.enabled;
                                this.status_message = format!(
                                    "In-Game Overlay: {}",
                                    if this.overlay_config.enabled { "BẬT" } else { "TẮT" }
                                )
                                .into();
                                cx.notify();
                            }))
                            .child(if self.overlay_config.enabled {
                                "HUD: ENABLED"
                            } else {
                                "HUD: DISABLED"
                            }),
                    )
                    .children(positions.into_iter().map(|(pos, label)| {
                        let active = self.overlay_config.position == pos;
                        div()
                            .id(SharedString::from(label))
                            .px_4()
                            .py_2()
                            .rounded_md()
                            .cursor_pointer()
                            .bg(rgb(BG_CARD))
                            .border_1()
                            .border_color(if active { rgb(ACCENT_CYAN) } else { rgb(BORDER_DIM) })
                            .text_xs()
                            .text_color(if active { rgb(ACCENT_CYAN) } else { rgb(TEXT_BRIGHT) })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.overlay_config.position = pos;
                                this.status_message =
                                    format!("Vị trí HUD Overlay → {:?}", pos).into();
                                cx.notify();
                            }))
                            .child(label)
                    })),
            )
            .child(
                div()
                    .p_4()
                    .rounded_lg()
                    .bg(rgb(BG_CARD))
                    .border_1()
                    .border_color(rgb(BORDER_DIM))
                    .text_sm()
                    .text_color(rgb(TEXT_MUTED))
                    .child(format!(
                        "Live HUD Preview: [CPU {}°C | GPU {}°C | FAN {} RPM | 144 FPS] • {:?} • Opacity {}%",
                        self.controller.backend.telemetry.cpu_temp_c,
                        self.controller.backend.telemetry.gpu_temp_c,
                        self.controller.backend.telemetry.cpu_fan_rpm,
                        self.overlay_config.position,
                        self.overlay_config.opacity_percent
                    )),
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
            ActiveTab::Audio => self.render_audio(cx).into_any_element(),
            ActiveTab::Overlay => self.render_overlay(cx).into_any_element(),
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
        let bounds = Bounds::centered(None, size(px(1140.0), px(660.0)), cx);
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
