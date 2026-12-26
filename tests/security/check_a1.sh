#!/usr/bin/env bash
set -euo pipefail

# Run all Phase 0 security gates first.
bash tests/security/check_phase0.sh

echo "=== Alpha A1 Security Gate ==="
FAIL=0

fail() {
  echo "[FAIL] $1" >&2
  FAIL=1
}

pass() {
  echo "[PASS] $1"
}

# 1. Workspace reqwest must use pure-Rust rustls with default-features disabled.
if grep -qE '^reqwest\s*=.*default-features\s*=\s*false' Cargo.toml && \
   grep -qE '^reqwest\s*=.*rustls-tls' Cargo.toml; then
  pass "Cargo.toml configures reqwest with default-features=false and rustls-tls"
else
  fail "Cargo.toml must configure reqwest with default-features=false and rustls-tls"
fi

# 2. Rust Android Keystore module must exist, zeroize buffers, and fail closed.
KS_RS="crates/mystify-core/src/login/keystore.rs"
if [[ -f "$KS_RS" ]]; then
  for token in "Zeroizing" "android_keystore_v1" "Android Keystore provider not initialized"; do
    if grep -Fq "$token" "$KS_RS"; then
      pass "keystore.rs contains required security control: $token"
    else
      fail "keystore.rs missing required security control: $token"
    fi
  done
else
  fail "Missing $KS_RS"
fi

# 3. Kotlin KeystoreBridge must use AndroidKeyStore + AES/GCM/NoPadding + 256-bit + randomized IV.
KS_KT="android/app/src/main/kotlin/com/mystify/android/security/KeystoreBridge.kt"
if [[ -f "$KS_KT" ]]; then
  for token in "AndroidKeyStore" "AES/GCM/NoPadding" "KEY_SIZE_BITS = 256" "setRandomizedEncryptionRequired(true)"; do # gitleaks:allow
    if grep -Fq "$token" "$KS_KT"; then
      pass "KeystoreBridge.kt enforces: $token"
    else
      fail "KeystoreBridge.kt missing: $token"
    fi
  done
  if grep -qE 'ECB|SecretKeySpec\(' "$KS_KT"; then
    fail "KeystoreBridge.kt contains forbidden ECB mode or raw SecretKeySpec"
  else
    pass "KeystoreBridge.kt has no ECB or raw SecretKeySpec"
  fi
else
  fail "Missing $KS_KT"
fi

# 4. Android main Kotlin sources must not log tokens or secrets.
LOG_HITS=$(grep -rnE '(Log\.[vdiwe]|println\().*(access_token|refresh_token|authorization|Bearer)' android/app/src/main || true)
if [[ -z "$LOG_HITS" ]]; then
  pass "No token/auth logging found in android/app/src/main"
else
  fail "Potential token logging in Android sources:\n$LOG_HITS"
fi

# 5. Android main Kotlin sources must not contain raw access_token / refresh_token literals.
TOK_HITS=$(grep -rnE '(access_token|refresh_token)' android/app/src/main || true)
if [[ -z "$TOK_HITS" ]]; then
  pass "No access_token/refresh_token references in android/app/src/main"
else
  fail "Unexpected token references in android/app/src/main:\n$TOK_HITS"
fi

if [[ "$FAIL" -ne 0 ]]; then
  echo "=== Alpha A1 Security Gate FAILED ===" >&2
  exit 1
fi

echo "=== Alpha A1 Security Gate PASSED ==="
