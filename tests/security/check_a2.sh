#!/usr/bin/env bash
set -euo pipefail

# Run all Phase 0 and Alpha A1 security gates first.
bash tests/security/check_a1.sh

echo "=== Alpha A2 Security Gate ==="
FAIL=0

fail() {
  echo "[FAIL] $1" >&2
  FAIL=1
}

pass() {
  echo "[PASS] $1"
}

# 1. AndroidManifest must configure GameActivity native lib name safely.
MANIFEST="android/app/src/main/AndroidManifest.xml"
if grep -q 'android:name="android.app.lib_name"' "$MANIFEST" && \
   grep -q 'android:value="mystify_android"' "$MANIFEST"; then
  pass "Manifest binds android.app.lib_name=mystify_android"
else
  fail "Manifest missing android.app.lib_name=mystify_android metadata"
fi

# 2. AndroidPlatformBridge must enforce strict URL allowlist and avoid WebView.
PB_KT="android/app/src/main/kotlin/com/mystify/android/platform/AndroidPlatformBridge.kt"
if [[ -f "$PB_KT" ]]; then
  if grep -Fq "isAllowedExternalUrl(url)" "$PB_KT"; then
    pass "AndroidPlatformBridge validates external URLs"
  else
    fail "AndroidPlatformBridge missing isAllowedExternalUrl guard"
  fi
  if grep -qE 'WebView|setJavaScriptEnabled' "$PB_KT"; then
    fail "AndroidPlatformBridge must not embed WebView/JS"
  else
    pass "AndroidPlatformBridge embeds no WebView or JS engine"
  fi
else
  fail "Missing $PB_KT"
fi

# 3. rust-glass open_url must route Android through android_hooks with https/http check.
APP_RS="vendor/rust-glass/src/app.rs"
if grep -Fq "crate::android_hooks::open_url(u)" "$APP_RS" && \
   grep -Fq 'u.starts_with("https://") || u.starts_with("http://")' "$APP_RS"; then
  pass "rust-glass open_url enforces scheme guard and Android hook"
else
  fail "rust-glass open_url missing Android hook or scheme guard"
fi

# 4. android_jni.rs must NOT double-initialize ndk_context (android-activity owns it).
JNI_RS="crates/mystify-android/src/android_jni.rs"
if grep -Fq "ndk_context::initialize_android_context" "$JNI_RS"; then
  fail "android_jni.rs must not call ndk_context::initialize_android_context (owned by android-activity)"
else
  pass "android_jni.rs avoids double ndk_context initialization"
fi

# 5. Zero token logging in crates/mystify-android/src.
LOG_HITS=$(grep -rnE '(android_log_info|println!|eprintln!).*(access_token|refresh_token|authorization|Bearer)' crates/mystify-android/src || true)
if [[ -z "$LOG_HITS" ]]; then
  pass "No token/auth logging found in crates/mystify-android/src"
else
  fail "Potential token logging in crates/mystify-android/src:\n$LOG_HITS"
fi

if [[ "$FAIL" -ne 0 ]]; then
  echo "=== Alpha A2 Security Gate FAILED ===" >&2
  exit 1
fi

echo "=== Alpha A2 Security Gate PASSED ==="
