$ErrorActionPreference = "Stop"

# Run all Phase 0, Alpha A1-A3, and Beta B1 security gates first.
powershell -ExecutionPolicy Bypass -File tests/security/check_b1.ps1
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Output "=== Beta B2 Security Gate (PowerShell) ==="
$failed = $false

function Pass([string]$msg) { Write-Output "[PASS] $msg" }
function Fail([string]$msg) { Write-Error "[FAIL] $msg" -ErrorAction Continue; $script:failed = $true }

# 1. Android SAF bridge must use scoped document pickers and enforce canonical containment.
$safKt = "android/app/src/main/kotlin/com/mystify/android/platform/SafBridge.kt"
if (Test-Path $safKt) {
    $saf = Get-Content -Raw $safKt
    if ($saf.Contains("ACTION_OPEN_DOCUMENT_TREE") -and $saf.Contains("ACTION_OPEN_DOCUMENT") -and
        $saf.Contains("canonicalFile") -and $saf.Contains("sanitizeSegment") -and $saf.Contains("maxBytesFor")) {
        Pass "SafBridge enforces scoped SAF pickers, canonical containment, segment sanitization, and size caps"
    } else {
        Fail "SafBridge missing scoped SAF picker or path traversal guards"
    }
} else {
    Fail "Missing $safKt"
}

# 2. AndroidManifest must not request broad storage permissions.
$manifest = Get-Content -Raw "android/app/src/main/AndroidManifest.xml"
if ($manifest -match "READ_EXTERNAL_STORAGE|WRITE_EXTERNAL_STORAGE|READ_MEDIA_AUDIO|MANAGE_EXTERNAL_STORAGE") {
    Fail "AndroidManifest must not request broad storage permissions (use SAF instead)"
} else {
    Pass "AndroidManifest requests zero broad storage permissions"
}

# 3. MainActivity must attach and detach SafBridge cleanly.
$mainKt = Get-Content -Raw "android/app/src/main/kotlin/com/mystify/android/MainActivity.kt"
if ($mainKt.Contains("SafBridge.attach(") -and $mainKt.Contains("SafBridge.detach(")) {
    Pass "MainActivity attaches and detaches SafBridge"
} else {
    Fail "MainActivity missing SafBridge attach/detach wiring"
}

# 4. android_jni.rs must cache SAF_CLASS_REF as GlobalRef and register android_saf hooks.
$jni = Get-Content -Raw "crates/mystify-android/src/android_jni.rs"
if ($jni.Contains("SAF_CLASS_REF") -and $jni.Contains("register_saf_hooks")) {
    Pass "android_jni.rs caches SAF_CLASS_REF GlobalRef and registers SAF hooks"
} else {
    Fail "android_jni.rs missing SAF_CLASS_REF or register_saf_hooks"
}

# 5. native.rs must route Android pickers through android_saf and never spawn desktop tools on Android.
$native = Get-Content -Raw "crates/mystify/src/native.rs"
if ($native.Contains("android_saf::pick_folder()") -and $native.Contains("validate_android_picked_path") -and
    $native.Contains("image clipboard is not supported on Android")) {
    Pass "native.rs routes Android pickers via android_saf with path validation"
} else {
    Fail "native.rs missing Android SAF routing or path validation"
}

# 6. offline.rs must use data_dir().join("Downloads") on Android.
$offline = Get-Content -Raw "crates/mystify/src/offline.rs"
if ($offline.Contains('user_data::data_dir().join("Downloads")') -and $offline.Contains('target_os = "android"')) {
    Pass "offline.rs uses Android filesDir data_dir for default downloads"
} else {
    Fail "offline.rs missing Android default_download_dir override"
}

# 7. canvas.rs must enforce HTTPS URL allowlist and MAX_CANVAS_BYTES.
$canvas = Get-Content -Raw "crates/mystify-core/src/canvas.rs"
if ($canvas.Contains("is_safe_canvas_url") -and $canvas.Contains("MAX_CANVAS_BYTES")) {
    Pass "canvas.rs enforces is_safe_canvas_url and MAX_CANVAS_BYTES"
} else {
    Fail "canvas.rs missing URL allowlist or size cap"
}

# 8. canvas_codec.rs must enforce catch_unwind and stts/ctts entries() table bounds.
$codec = Get-Content -Raw "crates/mystify/src/canvas_codec.rs"
if ($codec.Contains("catch_unwind") -and $codec.Contains("entries(data, stts, 8)") -and $codec.Contains("entries(data, ctts, 8)")) {
    Pass "canvas_codec.rs enforces catch_unwind and stts/ctts bounds checks"
} else {
    Fail "canvas_codec.rs missing panic guard or table bounds checks"
}

# 9. dj.rs must reject percent-encoded traversal and authority confusion in page_url().
$dj = Get-Content -Raw "crates/mystify-core/src/dj.rs"
if ($dj.Contains("%2e") -and $dj.Contains("is_trusted_page_url")) {
    Pass "dj.rs rejects encoded traversal and exposes is_trusted_page_url"
} else {
    Fail "dj.rs missing hardened page_url traversal checks"
}

if ($failed) {
    Write-Output "=== Beta B2 Security Gate FAILED ==="
    exit 1
}

Write-Output "=== Beta B2 Security Gate PASSED ==="
