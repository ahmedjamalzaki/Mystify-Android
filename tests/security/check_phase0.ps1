$ErrorActionPreference = "Stop"

Write-Output "=== Phase 0 Security Gate (PowerShell) ==="
$failed = $false

function Pass([string]$msg) { Write-Output "[PASS] $msg" }
function Fail([string]$msg) { Write-Error "[FAIL] $msg" -ErrorAction Continue; $script:failed = $true }

# Ensure git is available if installed in default location
if (-not (Get-Command git -ErrorAction SilentlyContinue) -and (Test-Path "C:\Program Files\Git\cmd\git.exe")) {
    $env:PATH = "C:\Program Files\Git\cmd;$env:PATH"
}

# 1. License & attribution NOTICE files must remain present.
foreach ($f in @(
    "LICENSE",
    "crates/mystify-core/src/playplay/data/NOTICE.md",
    "crates/mystify-core/src/readings/data/NOTICE.md"
)) {
    if ((Test-Path $f) -and ((Get-Item $f).Length -gt 0)) {
        Pass "Required legal/notice file present: $f"
    } else {
        Fail "Missing or empty legal/notice file: $f"
    }
}

# 2. AndroidManifest hardening checks.
$manifest = "android/app/src/main/AndroidManifest.xml"
if (Test-Path $manifest) {
    $content = Get-Content -Raw $manifest
    if ($content -match 'android:allowBackup="false"') {
        Pass "Manifest disables backups (allowBackup=false)"
    } else {
        Fail 'Manifest missing android:allowBackup="false"'
    }
    if ($content -match 'android:usesCleartextTraffic="false"') {
        Pass "Manifest blocks cleartext HTTP (usesCleartextTraffic=false)"
    } else {
        Fail 'Manifest missing android:usesCleartextTraffic="false"'
    }
    $forbidden = @(
        "READ_EXTERNAL_STORAGE",
        "WRITE_EXTERNAL_STORAGE",
        "MANAGE_EXTERNAL_STORAGE",
        "RECORD_AUDIO",
        "ACCESS_FINE_LOCATION",
        "READ_CONTACTS"
    )
    $foundBadPerm = $false
    foreach ($perm in $forbidden) {
        if ($content -match $perm) {
            Fail "Forbidden broad permission found in manifest: $perm"
            $foundBadPerm = $true
        }
    }
    if (-not $foundBadPerm) { Pass "Manifest contains no forbidden broad permissions" }
} else {
    Fail "Missing manifest: $manifest"
}

# 3. .gitignore must block signing keys and sensitive runtime files.
if (Test-Path ".gitignore") {
    $gi = Get-Content -Raw ".gitignore"
    foreach ($entry in @("*.keystore", "*.jks", "session.json", "local.properties")) {
        if ($gi.Contains($entry)) {
            Pass ".gitignore blocks $entry"
        } else {
            Fail ".gitignore missing rule for $entry"
        }
    }
} else {
    Fail "Missing .gitignore"
}

# 4. Tracked files must never contain keystores, PEMs, session.json, or keystore.properties.
if (Get-Command git -ErrorAction SilentlyContinue) {
    $tracked = git ls-files
    $badFiles = $tracked | Where-Object {
        $_ -match '(\.keystore$|\.jks$|\.pem$|(^|/)session\.json$|(^|/)keystore\.properties$)'
    }
    if (-not $badFiles) {
        Pass "No sensitive keystore/session/key files tracked in git"
    } else {
        Fail "Sensitive files tracked in git: $($badFiles -join ', ')"
    }
} else {
    Fail "git unavailable to verify tracked files"
}

# 5. Hardcoded secret scan across newly added project directories.
$patGhp  = "ghp_" + "[A-Za-z0-9]{20,}"
$patGhfp = "github_pat_" + "[A-Za-z0-9_]{20,}"
$patAws  = "AKIA" + "[0-9A-Z]{16}"
$patKey  = "BEGIN (RSA |EC |OPENSSH |DSA )?" + "PRIVATE KEY"
$combined = "($patGhp|$patGhfp|$patAws|$patKey)"

$scanDirs = @("android", "crates/mystify-android", ".github", "tests", "docs") | Where-Object { Test-Path $_ }
$hits = @()
foreach ($dir in $scanDirs) {
    $files = Get-ChildItem -Path $dir -Recurse -File | Where-Object {
        $_.Name -notin @("check_phase0.sh", "check_phase0.ps1")
    }
    foreach ($file in $files) {
        $matches = Select-String -Path $file.FullName -Pattern $combined -ErrorAction SilentlyContinue
        if ($matches) { $hits += $matches }
    }
}
if ($hits.Count -eq 0) {
    Pass "No hardcoded secrets found in new Android/CI/tests/docs directories"
} else {
    Fail "Potential hardcoded secrets detected: $($hits | ForEach-Object { "$($_.Path):$($_.LineNumber)" } | Out-String)"
}

if ($failed) {
    Write-Output "=== Phase 0 Security Gate FAILED ==="
    exit 1
}

Write-Output "=== Phase 0 Security Gate PASSED ==="
