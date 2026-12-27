#!/usr/bin/env bash
set -euo pipefail

# Run all Phase 0, Alpha A1, Alpha A2, and Alpha A3 security gates first.
bash tests/security/check_a3.sh

echo "=== Beta B1 Security Gate ==="
FAIL=0

fail() {
  echo "[FAIL] $1" >&2
  FAIL=1
}

pass() {
  echo "[PASS] $1"
}

# 1. AudioFocusController must use ContextCompat.registerReceiver with RECEIVER_NOT_EXPORTED.
AFC_KT="android/app/src/main/kotlin/com/mystify/android/audio/AudioFocusController.kt"
if [[ -f "$AFC_KT" ]] && \
   grep -Fq "ContextCompat.registerReceiver(" "$AFC_KT" && \
   grep -Fq "ContextCompat.RECEIVER_NOT_EXPORTED" "$AFC_KT"; then
  pass "AudioFocusController uses ContextCompat.registerReceiver with RECEIVER_NOT_EXPORTED"
else
  fail "AudioFocusController missing Android 14+ RECEIVER_NOT_EXPORTED registration"
fi
if [[ -f "$AFC_KT" ]] && grep -Fq "appContext.registerReceiver(" "$AFC_KT"; then
  fail "AudioFocusController must not call bare appContext.registerReceiver"
else
  pass "AudioFocusController has no bare appContext.registerReceiver call"
fi

# 2. FLAC decoder must enforce catch_unwind, MAX_DECODED_SAMPLES, and MAX_FLAC_BITS.
FLAC_RS="crates/mystify-audio/src/flac.rs"
if grep -Fq "catch_unwind" "$FLAC_RS" && \
   grep -Fq "MAX_DECODED_SAMPLES" "$FLAC_RS" && \
   grep -Fq "MAX_FLAC_BITS" "$FLAC_RS"; then
  pass "FLAC decoder enforces catch_unwind, MAX_DECODED_SAMPLES, and MAX_FLAC_BITS"
else
  fail "FLAC decoder missing defensive bounds or panic guard"
fi

# 3. Ogg Vorbis decoder must enforce catch_unwind and MAX_OGG_SAMPLES.
OGG_RS="crates/mystify-audio/src/ogg.rs"
if grep -Fq "catch_unwind" "$OGG_RS" && \
   grep -Fq "MAX_OGG_SAMPLES" "$OGG_RS"; then
  pass "Ogg Vorbis decoder enforces catch_unwind and MAX_OGG_SAMPLES"
else
  fail "Ogg Vorbis decoder missing defensive bounds or panic guard"
fi

# 4. Local container decoder must retain MP4 table bomb protection and catch_unwind guard.
LOCAL_RS="crates/mystify-audio/src/local.rs"
if grep -Fq "mp4_tables_fit" "$LOCAL_RS" && grep -Fq "catch_unwind" "$LOCAL_RS"; then
  pass "Local decoder retains mp4_tables_fit and catch_unwind guard"
else
  fail "Local decoder missing mp4_tables_fit or catch_unwind"
fi

# 5. diagnostics.rs must contain zero unsafe blocks.
DIAG_RS="crates/mystify-audio/src/diagnostics.rs"
if [[ -f "$DIAG_RS" ]] && ! grep -q '\bunsafe\b' "$DIAG_RS"; then
  pass "diagnostics.rs contains zero unsafe blocks"
else
  fail "diagnostics.rs missing or contains unsafe block"
fi

# 6. ducked_volume must guard non-finite/muted values without a 0.05 floor.
MEDIA_RS="crates/mystify/src/media.rs"
if awk '/fn ducked_volume\(/{flag=1} /\}/{if(flag){print; exit}} flag' "$MEDIA_RS" | grep -Fq "is_finite" && \
   ! awk '/fn ducked_volume\(/{flag=1} /\}/{if(flag){print; exit}} flag' "$MEDIA_RS" | grep -Fq "clamp(0.05"; then
  pass "ducked_volume guards non-finite and muted volumes"
else
  fail "ducked_volume missing finite/zero guard or retains 0.05 floor"
fi

if [[ "$FAIL" -ne 0 ]]; then
  echo "=== Beta B1 Security Gate FAILED ===" >&2
  exit 1
fi

echo "=== Beta B1 Security Gate PASSED ==="
