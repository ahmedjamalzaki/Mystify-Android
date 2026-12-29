#!/usr/bin/env bash
set -euo pipefail

# Run all Phase 0, Alpha A1-A3, and Beta B1 security gates first.
bash tests/security/check_b1.sh

echo "=== Beta B2 Security Gate ==="
FAIL=0

fail() {
  echo "[FAIL] $1" >&2
  FAIL=1
}

pass() {
  echo "[PASS] $1"
}

# 1. Android SAF bridge must use scoped document pickers and enforce canonical containment.
SAF_KT="android/app/src/main/kotlin/com/mystify/android/platform/SafBridge.kt"
if [[ -f "$SAF_KT" ]] && \
   grep -Fq "ACTION_OPEN_DOCUMENT_TREE" "$SAF_KT" && \
   grep -Fq "ACTION_OPEN_DOCUMENT" "$SAF_KT" && \
   grep -Fq "canonicalFile" "$SAF_KT" && \
   grep -Fq "sanitizeSegment" "$SAF_KT" && \
   grep -Fq "maxBytesFor" "$SAF_KT"; then
  pass "SafBridge enforces scoped SAF pickers, canonical containment, segment sanitization, and size caps"
else
  fail "SafBridge missing scoped SAF picker or path traversal guards"
fi

# 2. AndroidManifest must not request broad storage permissions.
MANIFEST="android/app/src/main/AndroidManifest.xml"
if grep -qE "READ_EXTERNAL_STORAGE|WRITE_EXTERNAL_STORAGE|READ_MEDIA_AUDIO|MANAGE_EXTERNAL_STORAGE" "$MANIFEST"; then
  fail "AndroidManifest must not request broad storage permissions (use SAF instead)"
else
  pass "AndroidManifest requests zero broad storage permissions"
fi

# 3. MainActivity must attach and detach SafBridge cleanly.
MAIN_KT="android/app/src/main/kotlin/com/mystify/android/MainActivity.kt"
if grep -Fq "SafBridge.attach(" "$MAIN_KT" && grep -Fq "SafBridge.detach(" "$MAIN_KT"; then
  pass "MainActivity attaches and detaches SafBridge"
else
  fail "MainActivity missing SafBridge attach/detach wiring"
fi

# 4. android_jni.rs must cache SAF_CLASS_REF as GlobalRef and register android_saf hooks.
JNI_RS="crates/mystify-android/src/android_jni.rs"
if grep -Fq "SAF_CLASS_REF" "$JNI_RS" && grep -Fq "register_saf_hooks" "$JNI_RS"; then
  pass "android_jni.rs caches SAF_CLASS_REF GlobalRef and registers SAF hooks"
else
  fail "android_jni.rs missing SAF_CLASS_REF or register_saf_hooks"
fi

# 5. native.rs must route Android pickers through android_saf and never spawn desktop tools on Android.
NATIVE_RS="crates/mystify/src/native.rs"
if grep -Fq "android_saf::pick_folder()" "$NATIVE_RS" && \
   grep -Fq "validate_android_picked_path" "$NATIVE_RS" && \
   grep -Fq "image clipboard is not supported on Android" "$NATIVE_RS"; then
  pass "native.rs routes Android pickers via android_saf with path validation"
else
  fail "native.rs missing Android SAF routing or path validation"
fi

# 6. offline.rs must use data_dir().join("Downloads") on Android.
OFFLINE_RS="crates/mystify/src/offline.rs"
if grep -Fq 'user_data::data_dir().join("Downloads")' "$OFFLINE_RS" && grep -Fq 'target_os = "android"' "$OFFLINE_RS"; then
  pass "offline.rs uses Android filesDir data_dir for default downloads"
else
  fail "offline.rs missing Android default_download_dir override"
fi

# 7. canvas.rs must enforce HTTPS URL allowlist and MAX_CANVAS_BYTES.
CANVAS_RS="crates/mystify-core/src/canvas.rs"
if grep -Fq "is_safe_canvas_url" "$CANVAS_RS" && grep -Fq "MAX_CANVAS_BYTES" "$CANVAS_RS"; then
  pass "canvas.rs enforces is_safe_canvas_url and MAX_CANVAS_BYTES"
else
  fail "canvas.rs missing URL allowlist or size cap"
fi

# 8. canvas_codec.rs must enforce catch_unwind and stts/ctts entries() table bounds.
CODEC_RS="crates/mystify/src/canvas_codec.rs"
if grep -Fq "catch_unwind" "$CODEC_RS" && \
   grep -Fq "entries(data, stts, 8)" "$CODEC_RS" && \
   grep -Fq "entries(data, ctts, 8)" "$CODEC_RS"; then
  pass "canvas_codec.rs enforces catch_unwind and stts/ctts bounds checks"
else
  fail "canvas_codec.rs missing panic guard or table bounds checks"
fi

# 9. dj.rs must reject percent-encoded traversal and authority confusion in page_url().
DJ_RS="crates/mystify-core/src/dj.rs"
if grep -Fq "%2e" "$DJ_RS" && grep -Fq "is_trusted_page_url" "$DJ_RS"; then
  pass "dj.rs rejects encoded traversal and exposes is_trusted_page_url"
else
  fail "dj.rs missing hardened page_url traversal checks"
fi

if [[ "$FAIL" -ne 0 ]]; then
  echo "=== Beta B2 Security Gate FAILED ===" >&2
  exit 1
fi

echo "=== Beta B2 Security Gate PASSED ==="
