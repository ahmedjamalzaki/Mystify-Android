//! Android native bridge crate for Mystify.
//!
//! Alpha A1 adds JNI initialization (`ndk-context` for `cpal` AAudio), Android
//! `filesDir`/`cacheDir` overrides, hardware-backed Android Keystore session
//! encryption, and pure-Rust `rustls` TLS across the shared core crates.

#[cfg(target_os = "android")]
mod android_jni;

pub const APP_NAME: &str = "Mystify";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const ANDROID_STAGE: &str = "alpha-a1";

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
        assert_eq!(ANDROID_STAGE, "alpha-a1");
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
}
