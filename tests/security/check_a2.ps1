$ErrorActionPreference = "Stop"

# Run all Phase 0 and Alpha A1 security gates first.
powershell -ExecutionPolicy Bypass -File tests/security/check_a1.ps1
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Output "=== Alpha A2 Security Gate (PowerShell) ==="
$failed = $false

function Pass([string]$msg) { Write-Output "[PASS] $msg" }
function Fail([string]$msg) { Write-Error "[FAIL] $msg" -ErrorAction Continue; $script:failed = $true }

# 1. AndroidManifest must configure GameActivity native lib name safely.
$manifest = Get-Content -Raw "android/app/src/main/AndroidManifest.xml"
if ($manifest.Contains('android:name="android.app.lib_name"') -and $manifest.Contains('android:value="mystify_android"')) {
    Pass "Manifest binds android.app.lib_name=mystify_android"
} else {
    Fail "Manifest missing android.app.lib_name=mystify_android metadata"
}

# 2. AndroidPlatformBridge must enforce strict URL allowlist and avoid WebView.
$pbKt = "android/app/src/main/kotlin/com/mystify/android/platform/AndroidPlatformBridge.kt"
if (Test-Path $pbKt) {
    $content = Get-Content -Raw $pbKt
    if ($content.Contains("isAllowedExternalUrl(url)")) {
        Pass "AndroidPlatformBridge validates external URLs"
    } else {
        Fail "AndroidPlatformBridge missing isAllowedExternalUrl guard"
    }
    if ($content -match 'WebView|setJavaScriptEnabled') {
        Fail "AndroidPlatformBridge must not embed WebView/JS"
    } else {
        Pass "AndroidPlatformBridge embeds no WebView or JS engine"
    }
} else {
    Fail "Missing $pbKt"
}

# 3. rust-glass open_url must route Android through android_hooks with https/http check.
$appRs = Get-Content -Raw "vendor/rust-glass/src/app.rs"
if ($appRs.Contains("crate::android_hooks::open_url(u)") -and $appRs.Contains('u.starts_with("https://") || u.starts_with("http://")')) {
    Pass "rust-glass open_url enforces scheme guard and Android hook"
} else {
    Fail "rust-glass open_url missing Android hook or scheme guard"
}

# 4. android_jni.rs must NOT double-initialize ndk_context (android-activity owns it).
$jniRs = Get-Content -Raw "crates/mystify-android/src/android_jni.rs"
if ($jniRs.Contains("ndk_context::initialize_android_context")) {
    Fail "android_jni.rs must not call ndk_context::initialize_android_context (owned by android-activity)"
} else {
    Pass "android_jni.rs avoids double ndk_context initialization"
}

# 5. Zero token logging in crates/mystify-android/src.
$srcFiles = Get-ChildItem -Path "crates/mystify-android/src" -Recurse -File
$logHits = @()
foreach ($file in $srcFiles) {
    $hits = Select-String -Path $file.FullName -Pattern '(android_log_info|println!|eprintln!).*(access_token|refresh_token|authorization|Bearer)' -ErrorAction SilentlyContinue
    if ($hits) { $logHits += $hits }
}
if ($logHits.Count -eq 0) {
    Pass "No token/auth logging found in crates/mystify-android/src"
} else {
    Fail "Potential token logging in crates/mystify-android/src"
}

if ($failed) {
    Write-Output "=== Alpha A2 Security Gate FAILED ==="
    exit 1
}

Write-Output "=== Alpha A2 Security Gate PASSED ==="
