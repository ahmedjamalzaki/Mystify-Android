//! Android native bridge crate for Mystify.
//!
//! Alpha A2 integrates `vendor/rust-glass` natively through Android `GameActivity`,
//! Vulkan/GLES3 surface lifecycle management, JNI hooks (clipboard, IME, Chrome
//! Custom Tabs, safe-area insets), and the A1 core stack (`rustls`, Keystore,
//! `cpal`/AAudio, PlayPlay VM).

#[cfg(target_os = "android")]
mod android_jni;
#[cfg(target_os = "android")]
mod android_ui;

pub const APP_NAME: &str = "Mystify";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const ANDROID_STAGE: &str = "alpha-a2";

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
        assert_eq!(ANDROID_STAGE, "alpha-a2");
        assert!(bridge_summary().contains(APP_VERSION));
    }

    #[test]
    fn core_crates_link_cleanly() {
        assert!(mystify_proto::endpoints::SPCLIENT_BASE.starts_with("https://"));
        assert!(mystify_core::login::DEFAULT_SCOPES.contains("streaming"));
        assert!(mystify_player::EQ_BANDS > 0);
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
}
