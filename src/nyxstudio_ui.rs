//! Nyxstudio-specific preferences, diagnostics, onboarding and help.
//! This intentionally layers over the existing Studio Settings dialog.

use egui::{Color32, RichText, Vec2};
use rustudio_core::rustudio_settings;
use rustudio_engine::theme;
use serde_json::Value;

const KEY_THEME: &str = "nyx_theme";
const KEY_ACCENT: &str = "nyx_accent";
const KEY_LAYOUT: &str = "nyx_layout";
const KEY_MOTION: &str = "nyx_reduced_motion";
const KEY_PERF_MODE: &str = "nyx_performance_mode";
const KEY_ONBOARDING: &str = "nyx_onboarding_seen";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Preferences,
    Tour,
    WhatIsNew,
    Shortcuts,
    Gestures,
}

pub struct State {
    pub open: bool,
    pub page: Page,
    pub onboarding: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            open: false,
            page: Page::Preferences,
            onboarding: !bool_value(KEY_ONBOARDING),
        }
    }
}

fn string_value(key: &str, default: &str) -> String {
    rustudio_settings::saved_value(key)
        .and_then(|v| v.as_str().map(ToOwned::to_owned))
        .unwrap_or_else(|| default.to_owned())
}

fn float_value(key: &str, default: f32) -> f32 {
    rustudio_settings::saved_value(key)
        .and_then(|v| v.as_f64())
        .map(|v| v as f32)
        .filter(|v| v.is_finite())
        .unwrap_or(default)
}

fn bool_value(key: &str) -> bool {
    rustudio_settings::saved_value(key)
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

fn save_string(key: &str, value: &str, default: &str) {
    rustudio_settings::set(
        key,
        (value != default).then(|| Value::String(value.to_owned())),
    );
    rustudio_settings::flush();
}

fn save_float(key: &str, value: f32, default: f32) {
    let value = value.clamp(0.55, 1.45);
    rustudio_settings::set(
        key,
        ((value - default).abs() > 0.001).then(|| serde_json::json!(value)),
    );
    rustudio_settings::flush();
}

fn save_bool(key: &str, value: bool) {
    rustudio_settings::set(key, value.then(|| Value::Bool(true)));
    rustudio_settings::flush();
}

impl State {
    pub fn open(&mut self, page: Page) {
        self.page = page;
        self.open = true;
    }

    pub fn dismiss_onboarding(&mut self) {
        self.onboarding = false;
        save_bool(KEY_ONBOARDING, true);
    }

    pub fn ui(
        &mut self,
        ctx: &egui::Context,
        fps: f32,
        work_ms: f32,
        assets_busy: bool,
        asset_queue: usize,
    ) {
        if self.onboarding {
            self.tour(ctx, fps, work_ms, assets_busy, asset_queue);
        }
        if !self.open || self.onboarding {
            return;
        }
        let mut open = true;
        egui::Window::new("Nyxstudio Preferences")
            .id(egui::Id::new("nyxstudio_preferences"))
            .open(&mut open)
            .resizable(true)
            .default_size(
                Vec2::new(620.0, 570.0).min(ctx.content_rect().size() - Vec2::splat(24.0)),
            )
            .show(ctx, |ui| {
                self.body(ui, fps, work_ms, assets_busy, asset_queue)
            });
        self.open = open;
    }

    fn body(
        &mut self,
        ui: &mut egui::Ui,
        fps: f32,
        work_ms: f32,
        assets_busy: bool,
        asset_queue: usize,
    ) {
        let compact = ui.available_width() < 520.0;
        let header = ui.available_rect_before_wrap();
        let header = egui::Rect::from_min_size(header.min, Vec2::new(header.width(), 72.0));
        ui.allocate_rect(header, egui::Sense::hover());
        theme::rounded_gradient(
            ui.painter(),
            header,
            14.0,
            theme::PANEL_DARK,
            theme::ACCENT.gamma_multiply(0.72),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(header.shrink(14.0)), |ui| {
            ui.label(
                RichText::new("NYXSTUDIO")
                    .size(20.0)
                    .strong()
                    .color(Color32::WHITE),
            );
            ui.label(
                RichText::new("Performance, personalization and help")
                    .color(Color32::from_white_alpha(205)),
            );
        });
        ui.horizontal_wrapped(|ui| {
            for (page, label) in [
                (Page::Preferences, "Preferences"),
                (Page::Tour, "Tour"),
                (Page::WhatIsNew, "What’s new"),
                (Page::Shortcuts, "Shortcuts"),
                (Page::Gestures, "Android gestures"),
            ] {
                if ui.selectable_label(self.page == page, label).clicked() {
                    self.page = page;
                }
            }
        });
        ui.separator();
        match self.page {
            Page::Preferences => {
                self.preferences(ui, compact, fps, work_ms, assets_busy, asset_queue)
            }
            Page::Tour => self.tour_page(ui),
            Page::WhatIsNew => self.whats_new(ui),
            Page::Shortcuts => self.shortcuts(ui),
            Page::Gestures => self.gestures(ui),
        }
    }

    fn preferences(
        &mut self,
        ui: &mut egui::Ui,
        compact: bool,
        fps: f32,
        work_ms: f32,
        assets_busy: bool,
        asset_queue: usize,
    ) {
        ui.heading("Performance mode");
        ui.label("Use a preset for Android, or fine-tune the existing graphics controls below.");
        let mut mode = string_value(KEY_PERF_MODE, "balanced");
        ui.horizontal_wrapped(|ui| {
            for (id, label) in [
                ("battery", "Battery saver"),
                ("balanced", "Balanced"),
                ("quality", "Quality"),
            ] {
                if ui.selectable_label(mode == id, label).clicked() {
                    mode = id.to_owned();
                    save_string(KEY_PERF_MODE, id, "balanced");
                    apply_preset(id);
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("FPS: {:.0}   Frame time: {:.1} ms", fps, work_ms));
            ui.label(if assets_busy {
                format!("Assets downloading · {asset_queue} queued")
            } else {
                "Assets ready".to_owned()
            });
        });
        if assets_busy {
            ui.add(
                egui::ProgressBar::new(0.35)
                    .animate(true)
                    .text("Loading assets…"),
            );
        }
        ui.separator();
        ui.heading("Theme and layout");
        let mut style = string_value(KEY_THEME, "mono");
        ui.horizontal_wrapped(|ui| {
            for (id, label) in [
                ("mono", "Mono gradient"),
                ("silver", "Silver gradient"),
                ("ink", "Ink gradient"),
            ] {
                if ui.selectable_label(style == id, label).clicked() {
                    style = id.to_owned();
                    save_string(KEY_THEME, id, "mono");
                    theme::apply(ui.ctx());
                }
            }
        });
        let mut intensity = float_value(KEY_ACCENT, 1.0);
        if ui
            .add(egui::Slider::new(&mut intensity, 0.55..=1.45).text("Accent intensity"))
            .changed()
        {
            save_float(KEY_ACCENT, intensity, 1.0);
            theme::apply(ui.ctx());
        }
        let mut layout = string_value(KEY_LAYOUT, "comfortable");
        ui.horizontal_wrapped(|ui| {
            for (id, label) in [
                ("compact", "Compact layout"),
                ("comfortable", "Comfortable layout"),
            ] {
                if ui.selectable_label(layout == id, label).clicked() {
                    layout = id.to_owned();
                    save_string(KEY_LAYOUT, id, "comfortable");
                    theme::apply(ui.ctx());
                }
            }
        });
        let mut reduced = bool_value(KEY_MOTION);
        if ui
            .checkbox(&mut reduced, "Reduce motion and non-essential animation")
            .changed()
        {
            save_bool(KEY_MOTION, reduced);
            theme::apply(ui.ctx());
        }
        ui.separator();
        ui.heading("Existing graphics controls");
        ui.label("Advanced resolution, shading, shadows, grass, glow and FPS controls remain available in File → Studio Settings → Nyxstudio.");
        if compact {
            ui.label(
                RichText::new(
                    "Tip: rotate your Android device or use the touch toolbar for more room.",
                )
                .italics()
                .color(theme::TEXT_DIM),
            );
        }
    }

    fn tour(
        &mut self,
        ctx: &egui::Context,
        fps: f32,
        work_ms: f32,
        assets_busy: bool,
        asset_queue: usize,
    ) {
        let mut open = true;
        egui::Window::new("Welcome to Nyxstudio")
            .id(egui::Id::new("nyxstudio_first_launch"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_size(Vec2::new(480.0, 390.0).min(ctx.content_rect().size() - Vec2::splat(24.0)))
            .show(ctx, |ui| {
                theme::rounded_gradient(ui.painter(), ui.available_rect_before_wrap(), 16.0, theme::BG, theme::ACCENT.gamma_multiply(0.60));
                ui.heading("Welcome to Nyxstudio");
                ui.label("A touch-friendly Roblox editor with a focused black-and-white gradient workspace.");
                ui.separator();
                for (title, body) in [("1 · Start", "Create or open a place from the Start Page. On Android, use the large touch buttons and swipe the viewport to orbit."), ("2 · Play", "Use the gradient Play controls to preview your experience. Sign in from Account with a Roblox device code."), ("3 · Tune", "Open Nyxstudio Preferences any time to change performance, theme, layout, motion, and help guides."), ("4 · Watch", &format!("Live diagnostics: {:.0} FPS, {:.1} ms frame time, {} asset queue.", fps, work_ms, asset_queue))] {
                    ui.label(RichText::new(title).strong());
                    ui.label(body);
                    ui.add_space(4.0);
                }
                if assets_busy { ui.label(RichText::new("Assets are still loading; you can continue exploring.").color(theme::WARN)); }
                ui.horizontal(|ui| {
                    if ui.button("Open Preferences").clicked() { self.dismiss_onboarding(); self.open(Page::Preferences); }
                    if ui.button("Show tour later").clicked() { self.dismiss_onboarding(); }
                });
            });
        if !open {
            self.dismiss_onboarding();
        }
    }

    fn tour_page(&self, ui: &mut egui::Ui) {
        ui.heading("Start here");
        ui.label("Nyxstudio keeps the familiar editor workflow while making the first steps clearer on desktop and Android.");
        ui.add_space(8.0);
        ui.label("Start Page → choose a recent file, template, or Roblox experience. Account → sign in with a device code. Play → preview your place. Preferences → tune the experience.");
    }

    fn whats_new(&self, ui: &mut egui::Ui) {
        ui.heading("What’s new in Nyxstudio");
        for item in [
            "Performance mode with Battery saver, Balanced and Quality presets.",
            "Live FPS, frame-time and asset queue diagnostics.",
            "Mono, Silver and Ink black/white gradient styles with accent intensity.",
            "Compact and Comfortable layouts plus reduced-motion accessibility.",
            "Built-in keyboard shortcuts and Android gesture guidance.",
        ] {
            ui.label(format!("• {item}"));
        }
    }

    fn shortcuts(&self, ui: &mut egui::Ui) {
        ui.heading("Keyboard shortcuts");
        for (key, action) in [
            ("Ctrl+N", "New place"),
            ("Ctrl+O", "Open file"),
            ("Ctrl+S", "Save"),
            ("Ctrl+Z / Ctrl+Y", "Undo / redo"),
            ("F5", "Play test"),
            ("Shift+F5", "Stop play test"),
            ("F11", "Viewport fullscreen"),
            ("Ctrl+J", "AI Assistant"),
        ] {
            ui.horizontal(|ui| {
                ui.monospace(key);
                ui.label(action);
            });
        }
    }

    fn gestures(&self, ui: &mut egui::Ui) {
        ui.heading("Android gestures");
        for (gesture, action) in [
            ("One-finger drag", "Orbit or pan in the viewport"),
            ("Two-finger pinch", "Zoom the viewport"),
            ("Two-finger drag", "Pan the viewport"),
            ("Tap a selected tool again", "Clear the active tool"),
            ("Swipe the touch toolbar", "Reveal more tools and panels"),
            ("Back gesture", "Close a popup or return to the Start Page"),
        ] {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(gesture).strong());
                ui.label(format!("— {action}"));
            });
        }
    }
}

fn apply_preset(id: &str) {
    let (quality, detail, shadows, ssao, bloom, grass, resolution, fps) = match id {
        "battery" => ("manual", "low", "off", "off", "off", "off", "50", "30"),
        "quality" => ("manual", "high", "full", "on", "on", "full", "100", "60"),
        _ => (
            "manual", "medium", "reduced", "off", "off", "reduced", "75", "60",
        ),
    };
    for (key, value, default) in [
        ("quality", quality, "manual"),
        ("detail", detail, "high"),
        ("shadows", shadows, "full"),
        ("ssao", ssao, "on"),
        ("bloom", bloom, "on"),
        ("grass", grass, "full"),
        ("resolution", resolution, "100"),
        ("fps", fps, "unlimited"),
    ] {
        rustudio_settings::set_choice(key, value, default);
    }
    rustudio_settings::flush();
}
