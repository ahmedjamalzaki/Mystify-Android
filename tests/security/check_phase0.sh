#!/usr/bin/env bash
set -euo pipefail

echo "=== Phase 0 Security Gate ==="
FAIL=0

fail() {
  echo "[FAIL] $1" >&2
  FAIL=1
}

pass() {
  echo "[PASS] $1"
}

# 1. License & attribution NOTICE files must remain present.
for f in \
  "LICENSE" \
  "crates/mystify-core/src/playplay/data/NOTICE.md" \
  "crates/mystify-core/src/readings/data/NOTICE.md"; do
  if [[ -f "$f" && -s "$f" ]]; then
    pass "Required legal/notice file present: $f"
  else
    fail "Missing or empty legal/notice file: $f"
  fi
done

# 2. AndroidManifest hardening checks.
MANIFEST="android/app/src/main/AndroidManifest.xml"
if [[ -f "$MANIFEST" ]]; then
  if grep -q 'android:allowBackup="false"' "$MANIFEST"; then
    pass "Manifest disables backups (allowBackup=false)"
  else
    fail "Manifest missing android:allowBackup=\"false\""
  fi

  if grep -q 'android:usesCleartextTraffic="false"' "$MANIFEST"; then
    pass "Manifest blocks cleartext HTTP (usesCleartextTraffic=false)"
  else
    fail "Manifest missing android:usesCleartextTraffic=\"false\""
  fi

  for perm in \
    "READ_EXTERNAL_STORAGE" \
    "WRITE_EXTERNAL_STORAGE" \
    "MANAGE_EXTERNAL_STORAGE" \
    "RECORD_AUDIO" \
    "ACCESS_FINE_LOCATION" \
    "READ_CONTACTS"; do
    if grep -q "$perm" "$MANIFEST"; then
      fail "Forbidden broad permission found in manifest: $perm"
    fi
  done
  pass "Manifest contains no forbidden broad permissions"
else
  fail "Missing manifest: $MANIFEST"
fi

# 3. .gitignore must block signing keys and sensitive runtime files.
if [[ -f ".gitignore" ]]; then
  for entry in '*.keystore' '*.jks' 'session.json' 'local.properties'; do
    if grep -Fq "$entry" ".gitignore"; then
      pass ".gitignore blocks $entry"
    else
      fail ".gitignore missing rule for $entry"
    fi
  done
else
  fail "Missing .gitignore"
fi

# 4. Tracked files must never contain keystores, PEMs, session.json, or keystore.properties.
if command -v git >/dev/null 2>&1 && git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  BAD_FILES=$(git ls-files | grep -E '(\.keystore$|\.jks$|\.pem$|(^|/)session\.json$|(^|/)keystore\.properties$)' || true)
  if [[ -z "$BAD_FILES" ]]; then
    pass "No sensitive keystore/session/key files tracked in git"
  else
    fail "Sensitive files tracked in git:\n$BAD_FILES"
  fi
else
  fail "git unavailable to verify tracked files"
fi

# 5. Hardcoded secret scan across newly added project directories.
SCAN_DIRS=()
for d in android crates/mystify-android .github tests docs; do
  [[ -d "$d" ]] && SCAN_DIRS+=("$d")
done

if [[ ${#SCAN_DIRS[@]} -gt 0 ]]; then
  # Build patterns without triggering self-matches in check_phase0.*
  PAT_GHP="ghp_[A-Za-z0-9]{20,}"
  PAT_GHFP="github_pat_[A-Za-z0-9_]{20,}"
  PAT_AWS="AKIA[0-9A-Z]{16}"
  PAT_KEY="BEGIN (RSA |EC |OPENSSH |DSA )?PRIVATE KEY"
  HITS=$(grep -rnE --exclude='check_phase0.sh' --exclude='check_phase0.ps1' \
    "(${PAT_GHP}|${PAT_GHFP}|${PAT_AWS}|${PAT_KEY})" "${SCAN_DIRS[@]}" || true)
  if [[ -z "$HITS" ]]; then
    pass "No hardcoded secrets found in new Android/CI/tests/docs directories"
  else
    fail "Potential hardcoded secrets detected:\n$HITS"
  fi
fi

if [[ "$FAIL" -ne 0 ]]; then
  echo "=== Phase 0 Security Gate FAILED ===" >&2
  exit 1
fi

echo "=== Phase 0 Security Gate PASSED ==="
