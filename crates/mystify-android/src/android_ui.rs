//! Android `GameActivity` entry point launching the full `crates/mystify` app.

use crate::android_jni;

const LOG_TAG: &str = "MystifyAndroid";

#[no_mangle]
pub fn android_main(app: android_activity::AndroidApp) {
    android_jni::android_log_info(LOG_TAG, "MYSTIFY_B2_BOOT");
    mystify::set_android_telemetry_logger(|msg| {
        android_jni::android_log_info(LOG_TAG, msg);
    });
    mystify::set_android_self_test(android_jni::run_self_test());
    if let Err(err) = mystify::run_android(app) {
        android_jni::android_log_info(LOG_TAG, &format!("MYSTIFY_B2_ERROR {err}"));
    }
}
