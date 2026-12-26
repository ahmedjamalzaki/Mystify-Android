//! Android native bridge crate for Mystify.
//!
//! Phase 0 provides a host-testable skeleton linking the shared Rust core crates
//! (`mystify-proto`, `mystify-core`, `mystify-audio`, `mystify-player`).
//! Alpha phases (A1–A3) add JNI hooks, Android Keystore session storage,
//! `android-activity` / `rust-glass` startup, and media foreground service control.

pub const APP_NAME: &str = "Mystify";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const ANDROID_STAGE: &str = "phase-0";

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
        assert_eq!(ANDROID_STAGE, "phase-0");
        assert!(bridge_summary().contains(APP_VERSION));
    }

    #[test]
    fn core_crates_link_cleanly() {
        assert!(mystify_proto::endpoints::SPCLIENT_BASE.starts_with("https://"));
        assert!(mystify_core::login::DEFAULT_SCOPES.contains("streaming"));
        assert!(mystify_player::EQ_BANDS > 0);
    }
}
