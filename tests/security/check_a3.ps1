$ErrorActionPreference = "Stop"

# Run all Phase 0, Alpha A1, and Alpha A2 security gates first.
powershell -ExecutionPolicy Bypass -File tests/security/check_a2.ps1
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Output "=== Alpha A3 Security Gate (PowerShell) ==="
$failed = $false

function Pass([string]$msg) { Write-Output "[PASS] $msg" }
function Fail([string]$msg) { Write-Error "[FAIL] $msg" -ErrorAction Continue; $script:failed = $true }

# 1. AndroidManifest must register MystifyMediaService non-exported with mediaPlayback FGS type.
$manifest = Get-Content -Raw "android/app/src/main/AndroidManifest.xml"
if ($manifest.Contains('android:name=".media.MystifyMediaService"') -and
    $manifest.Contains('android:exported="false"') -and
    $manifest.Contains('android:foregroundServiceType="mediaPlayback"')) {
    Pass "Manifest registers non-exported MystifyMediaService (mediaPlayback)"
} else {
    Fail "Manifest missing hardened MystifyMediaService declaration"
}

# 2. MystifyMediaService must use PendingIntent.FLAG_IMMUTABLE and never FLAG_MUTABLE.
$svcKt = "android/app/src/main/kotlin/com/mystify/android/media/MystifyMediaService.kt"
if (Test-Path $svcKt) {
    $content = Get-Content -Raw $svcKt
    if ($content.Contains("PendingIntent.FLAG_IMMUTABLE")) {
        Pass "MystifyMediaService enforces PendingIntent.FLAG_IMMUTABLE"
    } else {
        Fail "MystifyMediaService missing PendingIntent.FLAG_IMMUTABLE"
    }
    if ($content.Contains("FLAG_MUTABLE")) {
        Fail "MystifyMediaService must not use FLAG_MUTABLE"
    } else {
        Pass "MystifyMediaService contains no FLAG_MUTABLE"
    }
} else {
    Fail "Missing $svcKt"
}

# 3. Connect must report SMARTPHONE on Android.
$connRs = Get-Content -Raw "crates/mystify/src/connect/mod.rs"
if ($connRs.Contains("DeviceType::SMARTPHONE")) {
    Pass "Connect reports DeviceType::SMARTPHONE on Android"
} else {
    Fail "Connect missing DeviceType::SMARTPHONE"
}

# 4. MediaServiceBridge must sanitize metadata strings.
$msbKt = "android/app/src/main/kotlin/com/mystify/android/media/MediaServiceBridge.kt"
if ((Test-Path $msbKt) -and (Get-Content -Raw $msbKt).Contains("sanitizeMetadataText")) {
    Pass "MediaServiceBridge sanitizes metadata strings"
} else {
    Fail "MediaServiceBridge missing sanitizeMetadataText"
}

# 5. android_media module must have zero unsafe blocks.
$mediaLines = Get-Content "crates/mystify/src/media.rs"
$inMod = $false
$foundUnsafe = $false
foreach ($line in $mediaLines) {
    if ($line -match 'pub mod android_media \{') { $inMod = $true }
    elseif ($inMod -and $line -match '^#\[cfg\(target_os = "android"\)\]') { break }
    if ($inMod -and $line -match '\bunsafe\b') { $foundUnsafe = $true }
}
if ($foundUnsafe) {
    Fail "android_media contains unsafe block"
} else {
    Pass "android_media contains zero unsafe blocks"
}

if ($failed) {
    Write-Output "=== Alpha A3 Security Gate FAILED ==="
    exit 1
}

Write-Output "=== Alpha A3 Security Gate PASSED ==="
