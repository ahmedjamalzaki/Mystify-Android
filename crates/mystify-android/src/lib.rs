//! Android native bridge crate for Mystify (`v0.2.0-beta.1`).
//!
//! Beta B1 hardens and verifies the complete audio/DSP/playback stack on
//! Android (`FLAC 24-bit`, `Ogg Vorbis`, 12-band EQ + 8 effects + Spectrum FFT,
//! Smart Crossfade/Blender, Loudness BS.1770, Shuffle styles, A-B Repeat,
//! Sessions/Undo, hardened `AudioFocusController`, and malformed-audio safety).

#[cfg(target_os = "android")]
mod android_jni;
#[cfg(target_os = "android")]
mod android_ui;

pub const APP_NAME: &str = "Mystify";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const ANDROID_STAGE: &str = "beta-b1";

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
        assert_eq!(ANDROID_STAGE, "beta-b1");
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
}
