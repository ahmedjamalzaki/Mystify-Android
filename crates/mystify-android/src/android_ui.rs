//! Android `GameActivity` entry point running `rust-glass` natively on mobile GPU.
//!
//! Alpha A2 verifies the real Liquid Glass renderer, bundled Spotify Mix fonts,
//! touch input, IME soft keyboard, clipboard bridge, safe-area insets, and
//! Android `Suspended` -> `Resumed` surface lifecycle before Alpha A3 mounts the
//! full `crates/mystify` application UI.

use crate::android_jni;
use rust_glass::context::HostCommand;
use rust_glass::prelude::*;

const LOG_TAG: &str = "MystifyAndroid";

const FONT_REGULAR: &[u8] = include_bytes!("../../../assets/fonts/SpotifyMixUI-Regular.ttf");
const FONT_BOLD: &[u8] = include_bytes!("../../../assets/fonts/SpotifyMixUI-Bold.ttf");
const FONT_TITLE: &[u8] = include_bytes!("../../../assets/fonts/SpotifyMixUITitle-Bold.ttf");

struct A2GlassHost {
    self_test: String,
    input_text: String,
    status_line: String,
    frames_drawn: u64,
    suspended: bool,
    logged_first_frame: bool,
    logged_resumed: bool,
}

impl A2GlassHost {
    fn new() -> Self {
        Self {
            self_test: String::new(),
            input_text: String::new(),
            status_line: "Ready — Alpha A2 Liquid Glass host".into(),
            frames_drawn: 0,
            suspended: false,
            logged_first_frame: false,
            logged_resumed: false,
        }
    }
}

impl App for A2GlassHost {
    fn setup(&mut self, ctx: &mut Context) {
        ctx.text.add_font(FONT_REGULAR.to_vec());
        ctx.text.add_font(FONT_BOLD.to_vec());
        ctx.text.add_font(FONT_TITLE.to_vec());
        ctx.theme.dark = true;
        ctx.clear_color = Color::rgba(0.043, 0.043, 0.063, 1.0);
        self.self_test = android_jni::run_self_test();
        android_jni::android_log_info(
            LOG_TAG,
            &format!("MYSTIFY_A2_READY backend={} self_test={}", ctx.graphics, self.self_test),
        );
    }

    fn window_dropped(&mut self) {
        self.suspended = true;
        self.logged_resumed = false;
        android_jni::android_log_info(LOG_TAG, "MYSTIFY_A2_SUSPENDED");
    }

    fn update(&mut self, ctx: &mut Context, info: &FrameInfo) {
        self.frames_drawn += 1;

        let [top, right, bottom, left] = ctx.safe_insets;
        let pad = 18.0;
        let w = (ctx.screen.width() - left - right - pad * 2.0).max(200.0);
        let h = (ctx.screen.height() - top - bottom - pad * 2.0).max(200.0);
        let top_h = (h * 0.42).clamp(160.0, 240.0);
        let bot_h = (h - top_h - 14.0).max(160.0);

        // Ambient gradient backdrop so Liquid Glass refraction/blur is visible immediately.
        let bg_layer = ctx.layer(Id::new("a2_bg"), Order::Background);
        let screen = ctx.screen;
        {
            let mut p = ctx.painter(bg_layer, Rect::EVERYTHING);
            p.fill(screen, 0.0, Color::rgba(0.05, 0.05, 0.08, 1.0));
            p.fill(
                Rect::from_min_size(vec2(screen.width() * 0.08, screen.height() * 0.05), vec2(280.0, 280.0)),
                140.0,
                Color::rgba(0.45, 0.25, 0.90, 0.35),
            );
            p.fill(
                Rect::from_min_size(vec2(screen.width() * 0.32, screen.height() * 0.48), vec2(320.0, 320.0)),
                160.0,
                Color::rgba(0.11, 0.72, 0.55, 0.28),
            );
        }

        let top_rect = Rect::from_min_size(vec2(left + pad, top + pad), vec2(w, top_h));
        let bot_rect = Rect::from_min_size(vec2(left + pad, top + pad + top_h + 14.0), vec2(w, bot_h));

        let summary = crate::bridge_summary();
        let gpu_label = ctx.graphics.clone();
        Panel::new("a2_header", top_rect)
            .corner(Corner::Radius(24.0))
            .padding(18.0)
            .show(ctx, |ui| {
                ui.heading("Mystify Android");
                ui.secondary(&summary);
                ui.space(8.0);
                ui.label(&format!(
                    "Frame #{} | ui {:.2} ms | encode {:.2} ms",
                    self.frames_drawn, info.last.ui_ms, info.last.encode_ms
                ));
                ui.caption(&format!("GPU: {gpu_label}"));
                ui.caption(&format!(
                    "Safe insets (pt): T={top:.0} R={right:.0} B={bottom:.0} L={left:.0}"
                ));
            });

        let mut copy_clicked = false;
        let mut open_clicked = false;
        Panel::new("a2_controls", bot_rect)
            .corner(Corner::Radius(24.0))
            .padding(18.0)
            .show(ctx, |ui| {
                ui.strong("Core Self-Test (A1 + A2)");
                ui.caption(&self.self_test);
                ui.space(10.0);
                ui.strong("Touch / IME / Clipboard");
                ui.add(TextEdit::new(&mut self.input_text).hint("Tap to test soft keyboard..."));
                ui.space(10.0);
                ui.horizontal(|ui| {
                    copy_clicked = ui.prominent_button("Copy").clicked();
                    ui.space(8.0);
                    open_clicked = ui.button("Open GitHub").clicked();
                });
                ui.space(8.0);
                ui.caption(&self.status_line);
            });

        if copy_clicked {
            ctx.copy_text(self.input_text.clone());
            self.status_line = "Copied text to Android clipboard".into();
        }
        if open_clicked {
            ctx.host_commands
                .push(HostCommand::OpenUrl("https://github.com/ahmedjamalzaki/Mystify-Android".into()));
            self.status_line = "Launched Chrome Custom Tabs".into();
        }

        if !self.logged_first_frame {
            self.logged_first_frame = true;
            ctx.request_repaint();
            android_jni::android_log_info(
                LOG_TAG,
                &format!(
                    "MYSTIFY_A2_FRAME frame={} ui_ms={:.2} encode_ms={:.2} backend={} self_test={}",
                    self.frames_drawn, info.last.ui_ms, info.last.encode_ms, ctx.graphics, self.self_test
                ),
            );
        } else if self.frames_drawn == 2 {
            android_jni::android_log_info(
                LOG_TAG,
                &format!(
                    "MYSTIFY_A2_PERF frame={} ui_ms={:.2} encode_ms={:.2} interval_ms={:.2}",
                    self.frames_drawn, info.last.ui_ms, info.last.encode_ms, info.last.interval_ms
                ),
            );
        } else if self.suspended && !self.logged_resumed {
            self.suspended = false;
            self.logged_resumed = true;
            android_jni::android_log_info(
                LOG_TAG,
                &format!(
                    "MYSTIFY_A2_RESUMED_FRAME frame={} ui_ms={:.2} encode_ms={:.2}",
                    self.frames_drawn, info.last.ui_ms, info.last.encode_ms
                ),
            );
        }
    }
}

#[no_mangle]
pub fn android_main(app: android_activity::AndroidApp) {
    android_jni::android_log_info(LOG_TAG, "MYSTIFY_A2_BOOT");
    let options = Options {
        title: "Mystify".into(),
        min_size: (320.0, 480.0),
        low_power: true,
        ..Default::default()
    };
    if let Err(err) = rust_glass::run_android(app, options, A2GlassHost::new()) {
        android_jni::android_log_info(LOG_TAG, &format!("MYSTIFY_A2_ERROR {err}"));
    }
}
