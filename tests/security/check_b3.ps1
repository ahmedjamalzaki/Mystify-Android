$ErrorActionPreference = "Stop"

# Run all Phase 0, Alpha A1-A3, Beta B1, and Beta B2 security gates first.
powershell -ExecutionPolicy Bypass -File tests/security/check_b2.ps1
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Output "=== Beta B3 Security & Performance Gate (PowerShell) ==="
$failed = $false

function Pass([string]$msg) { Write-Output "[PASS] $msg" }
function Fail([string]$msg) { Write-Error "[FAIL] $msg" -ErrorAction Continue; $script:failed = $true }

# 1. Android swapchain triple buffering & per-frame upload budget & CPU AutoQuality fallback.
$app = Get-Content -Raw "vendor/rust-glass/src/app.rs"
if ($app.Contains('desired_maximum_frame_latency = if cfg!(target_os = "android") { 2 } else { 1 }') -and
    $app.Contains("cached_safe_insets_px()") -and
    $app.Contains("feed_frame_time_ms(") -and
    $app.Contains('max_uploads = if cfg!(target_os = "android") { 2 }')) {
    Pass "rust-glass app.rs enables triple buffering, cached safe insets, upload cap, and CPU AutoQuality"
} else {
    Fail "rust-glass app.rs missing Android performance optimizations"
}

# 2. Zero-JNI-per-frame insets wired from Kotlin MainActivity -> NativeBridge -> android_jni.rs.
$mainKt = Get-Content -Raw "android/app/src/main/kotlin/com/mystify/android/MainActivity.kt"
$jni = Get-Content -Raw "crates/mystify-android/src/android_jni.rs"
if ($mainKt.Contains("NativeBridge.updateSafeInsets(") -and
    $jni.Contains("nativeUpdateSafeInsets") -and
    $jni.Contains("set_cached_safe_insets_px")) {
    Pass "Zero-JNI-per-frame safe insets wired end-to-end"
} else {
    Fail "Missing nativeUpdateSafeInsets / set_cached_safe_insets_px wiring"
}

# 3. Async coalesced Desk::save() worker to eliminate UI-thread disk stalls.
$session = Get-Content -Raw "crates/mystify/src/session.rs"
if ($session.Contains("save_worker_enqueue(") -and $session.Contains("save_worker_flush(")) {
    Pass "session.rs uses async coalesced SaveWorker with shutdown flush"
} else {
    Fail "session.rs missing async SaveWorker"
}

# 4. remote_image_url must block plaintext http:// and userinfo/traversal.
if ($session.Contains("fn remote_image_url(") -and
    $session.Contains("remote_image_url_blocks_http_and_traversal") -and
    -not $session.Contains('raw.starts_with("http://")')) {
    Pass "session.rs remote_image_url enforces HTTPS-only and rejects traversal/userinfo"
} else {
    Fail "session.rs remote_image_url still allows http:// or lacks guard test"
}

# 5. CSS parser DoS size cap & zero xdg-open subprocess calls on Android.
$css = Get-Content -Raw "crates/mystify/src/css.rs"
if ($css.Contains("MAX_CSS_BYTES") -and
    $css.Contains('cfg(target_os = "android")') -and
    $css.Contains('not(target_os = "android")')) {
    Pass "css.rs enforces MAX_CSS_BYTES cap and disables xdg-open on Android"
} else {
    Fail "css.rs missing MAX_CSS_BYTES cap or Android xdg-open guard"
}

# 6. Theme plain_name must reject parent traversal (..) and control chars.
$themes = Get-Content -Raw "crates/mystify/src/themes/files.rs"
if ($themes.Contains('contains("..")') -and $themes.Contains("is_control")) {
    Pass "themes/files.rs plain_name blocks .. and control characters"
} else {
    Fail "themes/files.rs plain_name missing traversal or control-char guard"
}

# 7. QuickJS sandbox Android memory cap, userinfo SSRF rejection, and forbidden header filter.
$extEngine = Get-Content -Raw "crates/mystify/src/extensions/engine.rs"
$extMod = Get-Content -Raw "crates/mystify/src/extensions/mod.rs"
if ($extEngine.Contains("32 << 20") -and
    $extEngine.Contains("sandbox_probe") -and
    $extMod.Contains("url.username()") -and
    $extMod.Contains("is_forbidden_extension_header")) {
    Pass "QuickJS sandbox enforces 32 MB Android cap, watchdog probe, userinfo block, and header filter"
} else {
    Fail "QuickJS sandbox missing B3 memory, SSRF, or header-injection guard"
}

# 8. Android system locale auto-detection wired for all 13 languages.
$bridgeKt = Get-Content -Raw "android/app/src/main/kotlin/com/mystify/android/NativeBridge.kt"
$i18n = Get-Content -Raw "crates/mystify/src/i18n/mod.rs"
if ($bridgeKt.Contains("Locale.getDefault().toLanguageTag()") -and
    $jni.Contains("set_system_locale") -and
    $i18n.Contains("pub fn set_system_locale")) {
    Pass "Android system locale wired to i18n for all 13 languages"
} else {
    Fail "Missing Android system locale wiring"
}

# 9. Permanent UI + Backend stress benchmark suite present.
$stressPath = "crates/mystify/src/stress.rs"
if ((Test-Path $stressPath) -and
    (Get-Content -Raw $stressPath).Contains("perf_ui_stress_benchmark") -and
    (Get-Content -Raw $stressPath).Contains("perf_backend_stress_benchmark")) {
    Pass "Permanent UI + Backend stress benchmark suite present"
} else {
    Fail "Missing crates/mystify/src/stress.rs benchmark suite"
}

if ($failed) {
    Write-Output "=== Beta B3 Security & Performance Gate FAILED ==="
    exit 1
}

Write-Output "=== Beta B3 Security & Performance Gate PASSED ==="
