#!/usr/bin/env bash
set -euo pipefail

# Run all Phase 0, Alpha A1, and Alpha A2 security gates first.
bash tests/security/check_a2.sh

echo "=== Alpha A3 Security Gate ==="
FAIL=0

fail() {
  echo "[FAIL] $1" >&2
  FAIL=1
}

pass() {
  echo "[PASS] $1"
}

# 1. AndroidManifest must register MystifyMediaService non-exported with mediaPlayback FGS type.
MANIFEST="android/app/src/main/AndroidManifest.xml"
if grep -q 'android:name=".media.MystifyMediaService"' "$MANIFEST" && \
   grep -q 'android:exported="false"' "$MANIFEST" && \
   grep -q 'android:foregroundServiceType="mediaPlayback"' "$MANIFEST"; then
  pass "Manifest registers non-exported MystifyMediaService (mediaPlayback)"
else
  fail "Manifest missing hardened MystifyMediaService declaration"
fi

# 2. MystifyMediaService must use PendingIntent.FLAG_IMMUTABLE and never FLAG_MUTABLE.
SVC_KT="android/app/src/main/kotlin/com/mystify/android/media/MystifyMediaService.kt"
if [[ -f "$SVC_KT" ]]; then
  if grep -Fq "PendingIntent.FLAG_IMMUTABLE" "$SVC_KT"; then
    pass "MystifyMediaService enforces PendingIntent.FLAG_IMMUTABLE"
  else
    fail "MystifyMediaService missing PendingIntent.FLAG_IMMUTABLE"
  fi
  if grep -Fq "FLAG_MUTABLE" "$SVC_KT"; then
    fail "MystifyMediaService must not use FLAG_MUTABLE"
  else
    pass "MystifyMediaService contains no FLAG_MUTABLE"
  fi
else
  fail "Missing $SVC_KT"
fi

# 3. Connect must report SMARTPHONE on Android.
CONN_RS="crates/mystify/src/connect/mod.rs"
if grep -Fq "DeviceType::SMARTPHONE" "$CONN_RS"; then
  pass "Connect reports DeviceType::SMARTPHONE on Android"
else
  fail "Connect missing DeviceType::SMARTPHONE"
fi

# 4. MediaServiceBridge must sanitize metadata strings.
MSB_KT="android/app/src/main/kotlin/com/mystify/android/media/MediaServiceBridge.kt"
if [[ -f "$MSB_KT" ]] && grep -Fq "sanitizeMetadataText" "$MSB_KT"; then
  pass "MediaServiceBridge sanitizes metadata strings"
else
  fail "MediaServiceBridge missing sanitizeMetadataText"
fi

# 5. android_media module must have zero unsafe blocks.
MEDIA_RS="crates/mystify/src/media.rs"
if awk '/pub mod android_media \{/{flag=1} /^#\[cfg\(target_os = "android"\)\]/{if(flag)exit} flag' "$MEDIA_RS" | grep -q '\bunsafe\b'; then
  fail "android_media contains unsafe block"
else
  pass "android_media contains zero unsafe blocks"
fi

if [[ "$FAIL" -ne 0 ]]; then
  echo "=== Alpha A3 Security Gate FAILED ===" >&2
  exit 1
fi

echo "=== Alpha A3 Security Gate PASSED ==="
