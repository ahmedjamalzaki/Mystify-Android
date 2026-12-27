$ErrorActionPreference = "Stop"

# Run all Phase 0, Alpha A1, Alpha A2, and Alpha A3 security gates first.
powershell -ExecutionPolicy Bypass -File tests/security/check_a3.ps1
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Output "=== Beta B1 Security Gate (PowerShell) ==="
$failed = $false

function Pass([string]$msg) { Write-Output "[PASS] $msg" }
function Fail([string]$msg) { Write-Error "[FAIL] $msg" -ErrorAction Continue; $script:failed = $true }

# 1. AudioFocusController must use ContextCompat.registerReceiver with RECEIVER_NOT_EXPORTED.
$afcKt = "android/app/src/main/kotlin/com/mystify/android/audio/AudioFocusController.kt"
if (Test-Path $afcKt) {
    $afc = Get-Content -Raw $afcKt
    if ($afc.Contains("ContextCompat.registerReceiver(") -and $afc.Contains("ContextCompat.RECEIVER_NOT_EXPORTED")) {
        Pass "AudioFocusController uses ContextCompat.registerReceiver with RECEIVER_NOT_EXPORTED"
    } else {
        Fail "AudioFocusController missing Android 14+ RECEIVER_NOT_EXPORTED registration"
    }
    if ($afc.Contains("appContext.registerReceiver(")) {
        Fail "AudioFocusController must not call bare appContext.registerReceiver"
    } else {
        Pass "AudioFocusController has no bare appContext.registerReceiver call"
    }
} else {
    Fail "Missing $afcKt"
}

# 2. FLAC decoder must enforce catch_unwind, MAX_DECODED_SAMPLES, and MAX_FLAC_BITS.
$flac = Get-Content -Raw "crates/mystify-audio/src/flac.rs"
if ($flac.Contains("catch_unwind") -and $flac.Contains("MAX_DECODED_SAMPLES") -and $flac.Contains("MAX_FLAC_BITS")) {
    Pass "FLAC decoder enforces catch_unwind, MAX_DECODED_SAMPLES, and MAX_FLAC_BITS"
} else {
    Fail "FLAC decoder missing defensive bounds or panic guard"
}

# 3. Ogg Vorbis decoder must enforce catch_unwind and MAX_OGG_SAMPLES.
$ogg = Get-Content -Raw "crates/mystify-audio/src/ogg.rs"
if ($ogg.Contains("catch_unwind") -and $ogg.Contains("MAX_OGG_SAMPLES")) {
    Pass "Ogg Vorbis decoder enforces catch_unwind and MAX_OGG_SAMPLES"
} else {
    Fail "Ogg Vorbis decoder missing defensive bounds or panic guard"
}

# 4. Local container decoder must retain MP4 table bomb protection and catch_unwind guard.
$local = Get-Content -Raw "crates/mystify-audio/src/local.rs"
if ($local.Contains("mp4_tables_fit") -and $local.Contains("catch_unwind")) {
    Pass "Local decoder retains mp4_tables_fit and catch_unwind guard"
} else {
    Fail "Local decoder missing mp4_tables_fit or catch_unwind"
}

# 5. diagnostics.rs must contain zero unsafe blocks.
$diagPath = "crates/mystify-audio/src/diagnostics.rs"
if ((Test-Path $diagPath) -and -not ((Get-Content -Raw $diagPath) -match '\bunsafe\b')) {
    Pass "diagnostics.rs contains zero unsafe blocks"
} else {
    Fail "diagnostics.rs missing or contains unsafe block"
}

# 6. ducked_volume must guard non-finite/muted values without a 0.05 floor.
$media = Get-Content -Raw "crates/mystify/src/media.rs"
if ($media -match 'fn ducked_volume\(current: f32\) -> f32 \{[\s\S]*?is_finite[\s\S]*?\}' -and
    -not ($media -match 'fn ducked_volume\(current: f32\) -> f32 \{[^}]*clamp\(0\.05')) {
    Pass "ducked_volume guards non-finite and muted volumes"
} else {
    Fail "ducked_volume missing finite/zero guard or retains 0.05 floor"
}

if ($failed) {
    Write-Output "=== Beta B1 Security Gate FAILED ==="
    exit 1
}

Write-Output "=== Beta B1 Security Gate PASSED ==="
