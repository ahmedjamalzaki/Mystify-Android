//! Android native bridge crate for Mystify (`v0.2.0-beta.3`).
//!
//! Beta B3 delivers budget-phone performance optimizations across
//! `vendor/rust-glass` and `crates/mystify`, Spotify Connect (`SMARTPHONE`),
//! Liquid Glass & Flat themes + hardened custom CSS, sandboxed `rquickjs`
//! extensions, 13-language Android locale detection, and the permanent
//! UI + Backend stress & security suite.

#[cfg(target_os = "android")]
mod android_jni;
#[cfg(target_os = "android")]
mod android_ui;

pub const APP_NAME: &str = "Mystify";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const ANDROID_STAGE: &str = "beta-b3";

/// Returns a short diagnostic string describing the linked Mystify core.
pub fn bridge_summary() -> String {
    format!(
        "{APP_NAME} v{APP_VERSION} ({ANDROID_STAGE}) — eq_bands={}",
        mystify_player::EQ_BANDS
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_is_populated() {
        assert_eq!(APP_NAME, "Mystify");
        assert!(!APP_VERSION.is_empty());
        assert_eq!(ANDROID_STAGE, "beta-b3");
        assert!(bridge_summary().contains(APP_VERSION));
    }

    #[test]
    fn core_and_app_crates_link_cleanly() {
        assert!(mystify_proto::endpoints::SPCLIENT_BASE.starts_with("https://"));
        assert!(mystify_core::login::DEFAULT_SCOPES.contains("streaming"));
        assert!(mystify_player::EQ_BANDS > 0);
        mystify::set_device_name("Pixel 9 Pro".into());
    }

    #[test]
    fn rustls_http_client_builds_cleanly() {
        let client = mystify_core::proxy::ProxySettings::default()
            .client_builder()
            .build();
        assert!(client.is_ok());
    }

    #[test]
    fn rust_glass_android_context_defaults() {
        let ctx = rust_glass::Context::new();
        assert_eq!(ctx.safe_insets, [0.0; 4]);
    }

    #[test]
    fn audio_b1_diagnostics_pass() {
        let report = mystify_audio::diagnostics::run_b1_self_test();
        assert!(report.all_ok(), "audio B1 self-test failed: {report:?}");
    }

    #[test]
    fn b2_subsystems_self_test_pass() {
        assert!(mystify::canvas_b2_self_test().0);
        assert!(mystify::discover_b2_self_test());
        assert!(mystify::stats_account_key_safe("../../someone"));
        assert!(mystify::android_saf::validate_android_picked_path("/data/user/0/../etc").is_none());
        assert!(mystify_core::canvas::is_safe_canvas_url("https://canvaz.scdn.co/a.mp4"));
        assert!(!mystify_core::canvas::is_safe_canvas_url("http://canvaz.scdn.co/a.mp4"));
    }

    #[test]
    fn b3_stress_and_security_pass() {
        mystify::set_system_locale("ja-JP".into());
        assert_eq!(mystify::Language::detect(), mystify::Language::English); // cfg!(test) returns English
        let ui = mystify::stress::run_ui_stress(20);
        assert!(ui.ok, "UI stress failed: {ui:?}");
        let be = mystify::stress::run_backend_stress();
        assert!(be.ok, "Backend stress failed: {be:?}");
    }
}
