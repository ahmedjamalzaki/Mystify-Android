$ErrorActionPreference = "Stop"

# Run all Phase 0 security gates first.
powershell -ExecutionPolicy Bypass -File tests/security/check_phase0.ps1
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Output "=== Alpha A1 Security Gate (PowerShell) ==="
$failed = $false

function Pass([string]$msg) { Write-Output "[PASS] $msg" }
function Fail([string]$msg) { Write-Error "[FAIL] $msg" -ErrorAction Continue; $script:failed = $true }

# 1. Workspace reqwest must use pure-Rust rustls with default-features disabled.
$cargo = Get-Content -Raw "Cargo.toml"
if (($cargo -match '(?m)^reqwest\s*=.*default-features\s*=\s*false') -and ($cargo -match '(?m)^reqwest\s*=.*rustls-tls')) {
    Pass "Cargo.toml configures reqwest with default-features=false and rustls-tls"
} else {
    Fail "Cargo.toml must configure reqwest with default-features=false and rustls-tls"
}

# 2. Rust Android Keystore module must exist, zeroize buffers, and fail closed.
$ksRs = "crates/mystify-core/src/login/keystore.rs"
if (Test-Path $ksRs) {
    $content = Get-Content -Raw $ksRs
    foreach ($token in @("Zeroizing", "android_keystore_v1", "Android Keystore provider not initialized")) {
        if ($content.Contains($token)) {
            Pass "keystore.rs contains required security control: $token"
        } else {
            Fail "keystore.rs missing required security control: $token"
        }
    }
} else {
    Fail "Missing $ksRs"
}

# 3. Kotlin KeystoreBridge must use AndroidKeyStore + AES/GCM/NoPadding + 256-bit + randomized IV.
$ksKt = "android/app/src/main/kotlin/com/mystify/android/security/KeystoreBridge.kt"
if (Test-Path $ksKt) {
    $content = Get-Content -Raw $ksKt
    foreach ($token in @("AndroidKeyStore", "AES/GCM/NoPadding", "KEY_SIZE_BITS = 256", "setRandomizedEncryptionRequired(true)")) { # gitleaks:allow
        if ($content.Contains($token)) {
            Pass "KeystoreBridge.kt enforces: $token"
        } else {
            Fail "KeystoreBridge.kt missing: $token"
        }
    }
    if ($content -match 'ECB|SecretKeySpec\(') {
        Fail "KeystoreBridge.kt contains forbidden ECB mode or raw SecretKeySpec"
    } else {
        Pass "KeystoreBridge.kt has no ECB or raw SecretKeySpec"
    }
} else {
    Fail "Missing $ksKt"
}

# 4. Android main Kotlin sources must not log tokens or secrets.
$mainFiles = Get-ChildItem -Path "android/app/src/main" -Recurse -File
$logHits = @()
$tokHits = @()
foreach ($file in $mainFiles) {
    $l = Select-String -Path $file.FullName -Pattern '(Log\.[vdiwe]|println\().*(access_token|refresh_token|authorization|Bearer)' -ErrorAction SilentlyContinue
    if ($l) { $logHits += $l }
    $t = Select-String -Path $file.FullName -Pattern '(access_token|refresh_token)' -ErrorAction SilentlyContinue
    if ($t) { $tokHits += $t }
}
if ($logHits.Count -eq 0) {
    Pass "No token/auth logging found in android/app/src/main"
} else {
    Fail "Potential token logging in Android sources"
}
if ($tokHits.Count -eq 0) {
    Pass "No access_token/refresh_token references in android/app/src/main"
} else {
    Fail "Unexpected token references in android/app/src/main"
}

if ($failed) {
    Write-Output "=== Alpha A1 Security Gate FAILED ==="
    exit 1
}

Write-Output "=== Alpha A1 Security Gate PASSED ==="
