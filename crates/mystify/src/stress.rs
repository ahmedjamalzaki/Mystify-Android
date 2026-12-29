//! Permanent UI & Backend Stress, Performance, and Security Benchmark Suite.
//! Executed both as host `--release` CI benchmarks and on-device inside Android `run_self_test()`.

use crate::{connect, css, extensions, i18n, model::Skin, session, themes};
use std::time::Instant;

/// Metrics returned by [`run_ui_stress`].
#[derive(Clone, Copy, Debug, Default)]
pub struct UiStressReport {
    pub ok: bool,
    pub avg_us: u64,
    pub p95_us: u64,
    pub max_us: u64,
}

/// Metrics returned by [`run_backend_stress`].
#[derive(Clone, Copy, Debug, Default)]
pub struct BackendStressReport {
    pub ok: bool,
    pub connect_ok: bool,
    pub themes_css_ok: bool,
    pub quickjs_ok: bool,
    pub quickjs_watchdog_ok: bool,
    pub quickjs_ssrf_ok: bool,
    pub i18n_13_ok: bool,
    pub security_b3_ok: bool,
    pub quickjs_watchdog_ms: u64,
    pub css_parse_us: u64,
    pub i18n_13langs_us: u64,
    pub total_ms: u64,
}

/// Exercises the real `rust-glass` `Grid` overlap planner and `Damage` differ
/// across stacked Liquid Glass panels + scrolling rows at high-DPI phone resolution.
pub fn run_ui_stress(frames: usize) -> UiStressReport {
    // 1080x2400 @ 3x DPI: 6 stacked Liquid Glass layers + 120 scrolling rows.
    let (avg_us, p95_us, max_us) =
        rust_glass::bench_plan_and_damage(1080.0, 2400.0, 3.0, 6, 120, frames.max(10));
    let budget_p95_us = if cfg!(debug_assertions) { 50_000 } else { 8_000 };
    UiStressReport {
        ok: p95_us < budget_p95_us,
        avg_us,
        p95_us,
        max_us,
    }
}

/// Builds a heavy 500-rule stylesheet to stress-test the custom CSS parser and size guard.
fn synthetic_css(rules: usize) -> String {
    let mut s = String::with_capacity(rules * 40 + 64);
    s.push_str(":root { --accent: #1ed760; --blur: 28px; --glass-opacity: 0.24; }\n");
    for i in 0..rules {
        let hex = (i * 2654435761u32 as usize) & 0x00ff_ffff;
        s.push_str(&format!(".item-{i} {{ --accent: #{hex:06x}; }}\n"));
    }
    s
}

/// Exercises Beta B3 backend subsystems under load + verifies security invariants.
pub fn run_backend_stress() -> BackendStressReport {
    let total_start = Instant::now();

    // 1. Spotify Connect SMARTPHONE protobuf + device identity.
    let connect_ok = connect::b3_connect_self_test();

    // 2. Liquid Glass & Flat themes + custom CSS stress + MAX_CSS_BYTES DoS guard + plain_name traversal guard.
    let heavy_css = synthetic_css(500);
    let css_start = Instant::now();
    let (parsed, count) = css::parse_css_with_stats(&heavy_css);
    let css_parse_us = css_start.elapsed().as_micros() as u64;
    let oversized_css = "a".repeat(css::MAX_CSS_BYTES + 1024);
    let (_, oversized_count) = css::parse_css_with_stats(&oversized_css);
    let skin_ok = Skin::ALL.len() == 2 && !themes::PRESETS.is_empty();
    let theme_path_ok = themes::files::b3_themes_path_ok();
    let themes_css_ok =
        parsed.accent.is_some() && count >= 500 && oversized_count == 0 && skin_ok && theme_path_ok;

    // 3. rquickjs sandbox execution + infinite-loop watchdog + SSRF/header-injection guard.
    let (quickjs_ok, quickjs_watchdog_ok, quickjs_ssrf_ok, quickjs_watchdog_ms) =
        extensions::b3_sandbox_self_test();

    // 4. All 13 languages catalog load + locale mapping stress.
    let i18n_start = Instant::now();
    let i18n_13_ok = i18n::b3_i18n_self_test()
        && i18n::Language::from_locale("ar-EG") == i18n::Language::English
        && i18n::Language::from_locale("zh-CN") == i18n::Language::Chinese
        && i18n::Language::from_locale("ja-JP") == i18n::Language::Japanese
        && i18n::Language::from_locale("hi-IN") == i18n::Language::Hindi;
    let i18n_13langs_us = i18n_start.elapsed().as_micros() as u64;

    // 5. Security invariants across B3 (HTTPS-only remote images, CSS DoS cap, theme traversal, QuickJS SSRF/headers).
    let remote_img_ok = session::remote_image_url_safe("https://i.scdn.co/image/abc123")
        && !session::remote_image_url_safe("http://i.scdn.co/image/abc123")
        && !session::remote_image_url_safe("javascript:alert(1)")
        && !session::remote_image_url_safe("https://user:pass@i.scdn.co/a");
    let security_b3_ok =
        remote_img_ok && oversized_count == 0 && theme_path_ok && quickjs_ssrf_ok && quickjs_watchdog_ok;

    let ok = connect_ok
        && themes_css_ok
        && quickjs_ok
        && quickjs_watchdog_ok
        && quickjs_ssrf_ok
        && i18n_13_ok
        && security_b3_ok;

    BackendStressReport {
        ok,
        connect_ok,
        themes_css_ok,
        quickjs_ok,
        quickjs_watchdog_ok,
        quickjs_ssrf_ok,
        i18n_13_ok,
        security_b3_ok,
        quickjs_watchdog_ms,
        css_parse_us,
        i18n_13langs_us,
        total_ms: total_start.elapsed().as_millis() as u64,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perf_ui_stress_benchmark() {
        let r = run_ui_stress(60);
        println!(
            "ui_stress_avg_us={} ui_stress_p95_us={} ui_stress_max_us={}",
            r.avg_us, r.p95_us, r.max_us
        );
        assert!(r.ok, "UI stress benchmark exceeded budget: {r:?}");
    }

    #[test]
    fn perf_backend_stress_benchmark() {
        let r = run_backend_stress();
        println!(
            "backend_stress_ms={} quickjs_watchdog_ms={} css_parse_us={} i18n_13langs_us={}",
            r.total_ms, r.quickjs_watchdog_ms, r.css_parse_us, r.i18n_13langs_us
        );
        assert!(r.ok, "Backend stress benchmark failed: {r:?}");
    }
}
