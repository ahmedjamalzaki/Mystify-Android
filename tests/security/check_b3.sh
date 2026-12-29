#!/usr/bin/env bash
set -euo pipefail

# Run all Phase 0, Alpha A1-A3, Beta B1, and Beta B2 security gates first.
bash tests/security/check_b2.sh

echo "=== Beta B3 Security & Performance Gate ==="
FAIL=0

fail() {
  echo "[FAIL] $1" >&2
  FAIL=1
}

pass() {
  echo "[PASS] $1"
}

# 1. Android swapchain triple buffering & per-frame upload budget & CPU AutoQuality fallback.
APP_RS="vendor/rust-glass/src/app.rs"
if grep -Fq "desired_maximum_frame_latency = if cfg!(target_os = \"android\") { 2 } else { 1 }" "$APP_RS" && \
   grep -Fq "cached_safe_insets_px()" "$APP_RS" && \
   grep -Fq "feed_frame_time_ms(" "$APP_RS" && \
   grep -Fq "max_uploads = if cfg!(target_os = \"android\") { 2 }" "$APP_RS"; then
  pass "rust-glass app.rs enables triple buffering, cached safe insets, upload cap, and CPU AutoQuality"
else
  fail "rust-glass app.rs missing Android performance optimizations"
fi

# 2. Zero-JNI-per-frame insets wired from Kotlin MainActivity -> NativeBridge -> android_jni.rs.
MAIN_KT="android/app/src/main/kotlin/com/mystify/android/MainActivity.kt"
JNI_RS="crates/mystify-android/src/android_jni.rs"
if grep -Fq "NativeBridge.updateSafeInsets(" "$MAIN_KT" && \
   grep -Fq "nativeUpdateSafeInsets" "$JNI_RS" && \
   grep -Fq "set_cached_safe_insets_px" "$JNI_RS"; then
  pass "Zero-JNI-per-frame safe insets wired end-to-end"
else
  fail "Missing nativeUpdateSafeInsets / set_cached_safe_insets_px wiring"
fi

# 3. Async coalesced Desk::save() worker to eliminate UI-thread disk stalls.
SESSION_RS="crates/mystify/src/session.rs"
if grep -Fq "save_worker_enqueue(" "$SESSION_RS" && grep -Fq "save_worker_flush(" "$SESSION_RS"; then
  pass "session.rs uses async coalesced SaveWorker with shutdown flush"
else
  fail "session.rs missing async SaveWorker"
fi

# 4. remote_image_url must block plaintext http:// and userinfo/traversal.
if grep -Fq "fn remote_image_url(" "$SESSION_RS" && \
   grep -Fq "remote_image_url_blocks_http_and_traversal" "$SESSION_RS" && \
   ! grep -Fq 'raw.starts_with("http://")' "$SESSION_RS"; then
  pass "session.rs remote_image_url enforces HTTPS-only and rejects traversal/userinfo"
else
  fail "session.rs remote_image_url still allows http:// or lacks guard test"
fi

# 5. CSS parser DoS size cap & zero xdg-open subprocess calls on Android.
CSS_RS="crates/mystify/src/css.rs"
if grep -Fq "MAX_CSS_BYTES" "$CSS_RS" && \
   grep -Fq 'cfg(target_os = "android")' "$CSS_RS" && \
   grep -Fq 'not(target_os = "android")' "$CSS_RS"; then
  pass "css.rs enforces MAX_CSS_BYTES cap and disables xdg-open on Android"
else
  fail "css.rs missing MAX_CSS_BYTES cap or Android xdg-open guard"
fi

# 6. Theme plain_name must reject parent traversal (..) and control chars.
THEMES_RS="crates/mystify/src/themes/files.rs"
if grep -Fq 'contains("..")' "$THEMES_RS" && grep -Fq "is_control" "$THEMES_RS"; then
  pass "themes/files.rs plain_name blocks .. and control characters"
else
  fail "themes/files.rs plain_name missing traversal or control-char guard"
fi

# 7. QuickJS sandbox Android memory cap, userinfo SSRF rejection, and forbidden header filter.
EXT_ENGINE="crates/mystify/src/extensions/engine.rs"
EXT_MOD="crates/mystify/src/extensions/mod.rs"
if grep -Fq "32 << 20" "$EXT_ENGINE" && \
   grep -Fq "sandbox_probe" "$EXT_ENGINE" && \
   grep -Fq "url.username()" "$EXT_MOD" && \
   grep -Fq "is_forbidden_extension_header" "$EXT_MOD"; then
  pass "QuickJS sandbox enforces 32 MB Android cap, watchdog probe, userinfo block, and header filter"
else
  fail "QuickJS sandbox missing B3 memory, SSRF, or header-injection guard"
fi

# 8. Android system locale auto-detection wired for all 13 languages.
BRIDGE_KT="android/app/src/main/kotlin/com/mystify/android/NativeBridge.kt"
I18N_RS="crates/mystify/src/i18n/mod.rs"
if grep -Fq "Locale.getDefault().toLanguageTag()" "$BRIDGE_KT" && \
   grep -Fq "set_system_locale" "$JNI_RS" && \
   grep -Fq "pub fn set_system_locale" "$I18N_RS"; then
  pass "Android system locale wired to i18n for all 13 languages"
else
  fail "Missing Android system locale wiring"
fi

# 9. Permanent UI + Backend stress benchmark suite present.
STRESS_RS="crates/mystify/src/stress.rs"
if [[ -f "$STRESS_RS" ]] && \
   grep -Fq "perf_ui_stress_benchmark" "$STRESS_RS" && \
   grep -Fq "perf_backend_stress_benchmark" "$STRESS_RS"; then
  pass "Permanent UI + Backend stress benchmark suite present"
else
  fail "Missing crates/mystify/src/stress.rs benchmark suite"
fi

if [[ "$FAIL" -ne 0 ]]; then
  echo "=== Beta B3 Security & Performance Gate FAILED ===" >&2
  exit 1
fi

echo "=== Beta B3 Security & Performance Gate PASSED ==="
