#!/usr/bin/env bash
set -euo pipefail

cleanup() {
  adb shell cmd connectivity airplane-mode disable >/dev/null 2>&1 || true
}
trap cleanup EXIT

echo "=== Beta B3 Performance, Stress, Sandbox & Connect Emulator Smoke Test ==="
adb install -r apk/app-debug.apk
adb logcat -c

START_OUT=$(adb shell am start -W -n com.mystify.android/.MainActivity)
echo "$START_OUT"

# Wait up to 75s for full crates/mystify + Beta B3 stress/sandbox self-test + first GPU frame.
FRAME_LINE=""
for _ in $(seq 1 75); do
  LOGS=$(adb logcat -d -s MystifyAndroid:I || true)
  if echo "$LOGS" | grep -q 'MYSTIFY_B3_FRAME'; then
    FRAME_LINE=$(echo "$LOGS" | grep 'MYSTIFY_B3_FRAME' | head -n 1)
    break
  fi
  sleep 1
done

if [ -z "$FRAME_LINE" ]; then
  echo "::error::Did not observe MYSTIFY_B3_FRAME within 75s!"
  adb logcat -d -t 250
  exit 1
fi
echo "FIRST_FRAME: $FRAME_LINE"

for field in \
  '"ok":true' \
  '"stage":"beta-b3"' \
  '"storage_ok":true' \
  '"keystore_ok":true' \
  '"tls_ok":true' \
  '"playplay_ok":true' \
  '"audio_host":"AAudio"' \
  '"audio_b1_ok":true' \
  '"player_b1_ok":true' \
  '"lyrics_ok":true' \
  '"readings_ok":true' \
  '"offline_ok":true' \
  '"local_saf_ok":true' \
  '"discover_ok":true' \
  '"stats_ok":true' \
  '"friends_ok":true' \
  '"dj_ok":true' \
  '"canvas_ok":true' \
  '"connect_ok":true' \
  '"themes_css_ok":true' \
  '"quickjs_ok":true' \
  '"quickjs_sandbox_ok":true' \
  '"i18n_13_ok":true' \
  '"security_b3_ok":true' \
  '"ui_stress_ok":true'; do
  echo "$FRAME_LINE" | grep -Fq "$field" || {
    echo "::error::Missing expected Beta B3 self_test field: $field"
    adb logcat -d -s MystifyAndroid:I
    exit 1
  }
done

DSP_US=$(echo "$FRAME_LINE" | grep -oE '"dsp_10ms_us":[0-9]+' | cut -d: -f2 || echo "n/a")
READINGS_MS=$(echo "$FRAME_LINE" | grep -oE '"readings_ms":[0-9]+' | cut -d: -f2 || echo "n/a")
CANVAS_MS=$(echo "$FRAME_LINE" | grep -oE '"canvas_ms":[0-9]+' | cut -d: -f2 || echo "n/a")
UI_STRESS_P95=$(echo "$FRAME_LINE" | grep -oE '"ui_stress_p95_us":[0-9]+' | cut -d: -f2 || echo "n/a")
BE_STRESS_MS=$(echo "$FRAME_LINE" | grep -oE '"backend_stress_ms":[0-9]+' | cut -d: -f2 || echo "n/a")

# Capture screenshot #1 (launch screen).
sleep 2
adb shell screencap -p /sdcard/mystify_b3_launch.png || true
adb pull /sdcard/mystify_b3_launch.png mystify_b3_launch.png || true

# Interactive UI Stress Burst: 15 rapid taps/swipes across the viewport + Back key.
WM_SIZE=$(adb shell wm size | grep -oE '[0-9]+x[0-9]+' | tail -n 1 || echo "1080x1920")
W=$(echo "$WM_SIZE" | cut -dx -f1)
H=$(echo "$WM_SIZE" | cut -dx -f2)
MID_X=$((W / 2))
TOP_Y=$((H * 30 / 100))
BOT_Y=$((H * 75 / 100))
STRESS_START_MS=$(date +%s%3N)
for i in $(seq 1 5); do
  adb shell input swipe "$MID_X" "$BOT_Y" "$MID_X" "$TOP_Y" 180
  adb shell input swipe "$MID_X" "$TOP_Y" "$MID_X" "$BOT_Y" 180
  TAP_Y=$((H * (32 + (i * 5)) / 100))
  adb shell input tap "$MID_X" "$TAP_Y"
done
adb shell input keyevent KEYCODE_BACK
STRESS_END_MS=$(date +%s%3N)
STRESS_ELAPSED_MS=$((STRESS_END_MS - STRESS_START_MS))

sleep 2
adb shell screencap -p /sdcard/mystify_b3_after_stress.png || true
adb pull /sdcard/mystify_b3_after_stress.png mystify_b3_after_stress.png || true

# Collect rolling frame stress telemetry if emitted.
STRESS_STATS=$(adb logcat -d -s MystifyAndroid:I | grep 'MYSTIFY_B3_STRESS_STATS' | tail -n 3 || true)

# Test Android background -> suspend -> resume lifecycle.
adb shell input keyevent KEYCODE_HOME
sleep 3
SUSP_LINE=""
for _ in $(seq 1 10); do
  SUSP_LINE=$(adb logcat -d -s MystifyAndroid:I | grep 'MYSTIFY_B3_SUSPENDED' | head -n 1 || true)
  if [ -n "$SUSP_LINE" ]; then
    break
  fi
  sleep 1
done
test -n "$SUSP_LINE" || {
  echo "::error::Did not observe MYSTIFY_B3_SUSPENDED"
  adb logcat -d -t 150
  exit 1
}

adb shell am start -W -n com.mystify.android/.MainActivity
RESUME_LINE=""
for _ in $(seq 1 25); do
  LOGS=$(adb logcat -d -s MystifyAndroid:I || true)
  if echo "$LOGS" | grep -q 'MYSTIFY_B3_RESUMED_FRAME'; then
    RESUME_LINE=$(echo "$LOGS" | grep 'MYSTIFY_B3_RESUMED_FRAME' | head -n 1)
    break
  fi
  sleep 1
done
test -n "$RESUME_LINE" || {
  echo "::error::Did not observe MYSTIFY_B3_RESUMED_FRAME"
  adb logcat -d -t 150
  exit 1
}

PERF_LINE=$(adb logcat -d -s MystifyAndroid:I | grep 'MYSTIFY_B3_PERF' | head -n 1 || true)
MEMINFO=$(adb shell dumpsys meminfo com.mystify.android | grep -E 'TOTAL PSS|TOTAL RSS|Graphics|GL mtrack|Native Heap' || true)
PID=$(adb shell pidof com.mystify.android | tr -d '\r')
test -n "$PID" || { echo "::error::App process died!"; exit 1; }

# Verify Airplane Mode offline cold launch.
adb shell cmd connectivity airplane-mode enable
AIRPLANE_STATE=$(adb shell cmd connectivity airplane-mode | tr -d '\r' || echo "unknown")
adb shell am force-stop com.mystify.android
adb logcat -c
OFFLINE_START=$(adb shell am start -W -n com.mystify.android/.MainActivity)
OFFLINE_FRAME=""
for _ in $(seq 1 60); do
  LOGS=$(adb logcat -d -s MystifyAndroid:I || true)
  if echo "$LOGS" | grep -q 'MYSTIFY_B3_FRAME'; then
    OFFLINE_FRAME=$(echo "$LOGS" | grep 'MYSTIFY_B3_FRAME' | head -n 1)
    break
  fi
  sleep 1
done
adb shell cmd connectivity airplane-mode disable
test -n "$OFFLINE_FRAME" || {
  echo "::error::Airplane Mode offline launch did not produce MYSTIFY_B3_FRAME!"
  adb logcat -d -t 200
  exit 1
}
echo "$OFFLINE_FRAME" | grep -Fq '"offline_ok":true' || {
  echo "::error::Airplane Mode offline_ok check failed!"
  exit 1
}

FULL_LOG=$(adb logcat -d)
if echo "$FULL_LOG" | grep -qE 'FATAL EXCEPTION|SIGSEGV|SIGABRT|ANR in com\.mystify\.android'; then
  echo "::error::Crash or ANR detected in logcat!"
  echo "$FULL_LOG" | grep -E -A 10 'FATAL EXCEPTION|SIGSEGV|SIGABRT|ANR in com\.mystify\.android'
  exit 1
fi
if echo "$FULL_LOG" | grep -qE '(access_token|refresh_token|selftest-access-probe|selftest-refresh-probe)'; then
  echo "::error::Token/secret leaked into logcat!"
  exit 1
fi

{
  echo "### Beta B3 Performance, Stress & Security — Android Emulator Smoke Test (API 34, x86_64 SwiftShader)"
  echo "- **Cold Start (am start -W):**"
  echo '```'
  echo "$START_OUT"
  echo '```'
  echo "- **First GPU Frame (Full Mystify + B3 Self-Test):** $FRAME_LINE"
  echo "- **On-Device DSP 10ms Callback Avg:** ${DSP_US} us (budget: 10000 us)"
  echo "- **On-Device Offline Readings (JP/KR/CH):** ${READINGS_MS} ms"
  echo "- **On-Device H.264 Canvas Decode (288x512 NV12):** ${CANVAS_MS} ms"
  echo "- **On-Device UI Planner/Damage Stress (p95):** ${UI_STRESS_P95} us (budget: 8000 us)"
  echo "- **On-Device Backend Stress (Connect + CSS + QuickJS Watchdog + 13 Langs):** ${BE_STRESS_MS} ms"
  echo "- **Interactive Stress Burst (15 rapid swipes/taps + Back on ${WM_SIZE}):** ${STRESS_ELAPSED_MS} ms"
  echo "- **Rolling Stress Frame Telemetry:**"
  echo '```'
  echo "${STRESS_STATS:-no 30-frame window reached}"
  echo '```'
  echo "- **Frame Timing (frame #2):** ${PERF_LINE:-n/a}"
  echo "- **Suspend Lifecycle:** $SUSP_LINE"
  echo "- **Resume GPU Frame:** $RESUME_LINE"
  echo "- **Airplane Mode (${AIRPLANE_STATE}) Cold Launch:**"
  echo '```'
  echo "$OFFLINE_START"
  echo "$OFFLINE_FRAME"
  echo '```'
  echo "- **Process Alive PID:** $PID (0 crashes, 0 ANRs, 0 token leaks)"
  echo "- **Memory Footprint (dumpsys meminfo):**"
  echo '```'
  echo "$MEMINFO"
  echo '```'
} | tee -a "$GITHUB_STEP_SUMMARY"

echo "=== Beta B3 Emulator Smoke Test PASSED ==="
