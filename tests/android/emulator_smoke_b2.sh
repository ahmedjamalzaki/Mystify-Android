#!/usr/bin/env bash
set -euo pipefail

cleanup() {
  adb shell cmd connectivity airplane-mode disable >/dev/null 2>&1 || true
}
trap cleanup EXIT

echo "=== Beta B2 Full Features & Airplane Mode Emulator Smoke Test ==="
adb install -r apk/app-debug.apk
adb logcat -c

START_OUT=$(adb shell am start -W -n com.mystify.android/.MainActivity)
echo "$START_OUT"

# Wait up to 60s for full crates/mystify + Beta B2 self-test + first GPU frame.
FRAME_LINE=""
for _ in $(seq 1 60); do
  LOGS=$(adb logcat -d -s MystifyAndroid:I || true)
  if echo "$LOGS" | grep -q 'MYSTIFY_B2_FRAME'; then
    FRAME_LINE=$(echo "$LOGS" | grep 'MYSTIFY_B2_FRAME' | head -n 1)
    break
  fi
  sleep 1
done

if [ -z "$FRAME_LINE" ]; then
  echo "::error::Did not observe MYSTIFY_B2_FRAME within 60s!"
  adb logcat -d -t 250
  exit 1
fi
echo "FIRST_FRAME: $FRAME_LINE"

for field in \
  '"ok":true' \
  '"stage":"beta-b2"' \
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
  '"canvas_ok":true'; do
  echo "$FRAME_LINE" | grep -Fq "$field" || {
    echo "::error::Missing expected Beta B2 self_test field: $field"
    adb logcat -d -s MystifyAndroid:I
    exit 1
  }
done

DSP_US=$(echo "$FRAME_LINE" | grep -oE '"dsp_10ms_us":[0-9]+' | cut -d: -f2 || echo "n/a")
READINGS_MS=$(echo "$FRAME_LINE" | grep -oE '"readings_ms":[0-9]+' | cut -d: -f2 || echo "n/a")
CANVAS_MS=$(echo "$FRAME_LINE" | grep -oE '"canvas_ms":[0-9]+' | cut -d: -f2 || echo "n/a")

# Capture screenshot #1 (launch screen).
sleep 2
adb shell screencap -p /sdcard/mystify_b2_launch.png || true
adb pull /sdcard/mystify_b2_launch.png mystify_b2_launch.png || true

# Tap center-upper Liquid Glass skin card to verify interactive touch navigation.
WM_SIZE=$(adb shell wm size | grep -oE '[0-9]+x[0-9]+' | tail -n 1 || echo "1080x1920")
W=$(echo "$WM_SIZE" | cut -dx -f1)
H=$(echo "$WM_SIZE" | cut -dx -f2)
TAP_X=$((W / 2))
TAP_Y=$((H * 38 / 100))
adb shell input tap "$TAP_X" "$TAP_Y"
sleep 2
adb shell screencap -p /sdcard/mystify_b2_after_tap.png || true
adb pull /sdcard/mystify_b2_after_tap.png mystify_b2_after_tap.png || true

# Verify Android Back key handling doesn't crash the app.
adb shell input keyevent KEYCODE_BACK
sleep 1

# Test Android background -> suspend -> resume lifecycle.
adb shell input keyevent KEYCODE_HOME
sleep 3
SUSP_LINE=""
for _ in $(seq 1 10); do
  SUSP_LINE=$(adb logcat -d -s MystifyAndroid:I | grep 'MYSTIFY_B2_SUSPENDED' | head -n 1 || true)
  if [ -n "$SUSP_LINE" ]; then
    break
  fi
  sleep 1
done
test -n "$SUSP_LINE" || {
  echo "::error::Did not observe MYSTIFY_B2_SUSPENDED"
  adb logcat -d -t 150
  exit 1
}

adb shell am start -W -n com.mystify.android/.MainActivity
RESUME_LINE=""
for _ in $(seq 1 25); do
  LOGS=$(adb logcat -d -s MystifyAndroid:I || true)
  if echo "$LOGS" | grep -q 'MYSTIFY_B2_RESUMED_FRAME'; then
    RESUME_LINE=$(echo "$LOGS" | grep 'MYSTIFY_B2_RESUMED_FRAME' | head -n 1)
    break
  fi
  sleep 1
done
test -n "$RESUME_LINE" || {
  echo "::error::Did not observe MYSTIFY_B2_RESUMED_FRAME"
  adb logcat -d -t 150
  exit 1
}

PERF_LINE=$(adb logcat -d -s MystifyAndroid:I | grep 'MYSTIFY_B2_PERF' | head -n 1 || true)
MEMINFO=$(adb shell dumpsys meminfo com.mystify.android | grep -E 'TOTAL PSS|TOTAL RSS|Graphics|GL mtrack|Native Heap' || true)
PID=$(adb shell pidof com.mystify.android | tr -d '\r')
test -n "$PID" || { echo "::error::App process died!"; exit 1; }

# Verify Airplane Mode offline cold launch & pinned audio manifest integrity.
adb shell cmd connectivity airplane-mode enable
AIRPLANE_STATE=$(adb shell cmd connectivity airplane-mode | tr -d '\r' || echo "unknown")
adb shell am force-stop com.mystify.android
adb logcat -c
OFFLINE_START=$(adb shell am start -W -n com.mystify.android/.MainActivity)
OFFLINE_FRAME=""
for _ in $(seq 1 45); do
  LOGS=$(adb logcat -d -s MystifyAndroid:I || true)
  if echo "$LOGS" | grep -q 'MYSTIFY_B2_FRAME'; then
    OFFLINE_FRAME=$(echo "$LOGS" | grep 'MYSTIFY_B2_FRAME' | head -n 1)
    break
  fi
  sleep 1
done
adb shell cmd connectivity airplane-mode disable
test -n "$OFFLINE_FRAME" || {
  echo "::error::Airplane Mode offline launch did not produce MYSTIFY_B2_FRAME!"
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
  echo "### Beta B2 Full Features & Airplane Mode — Android Emulator Smoke Test (API 34, x86_64 SwiftShader)"
  echo "- **Cold Start (am start -W):**"
  echo '```'
  echo "$START_OUT"
  echo '```'
  echo "- **First GPU Frame (Full Mystify + B2 Self-Test):** $FRAME_LINE"
  echo "- **On-Device DSP 10ms Callback Avg:** ${DSP_US} us (budget: 10000 us)"
  echo "- **On-Device Offline Readings (JP/KR/CH):** ${READINGS_MS} ms"
  echo "- **On-Device H.264 Canvas Decode (288x512 NV12):** ${CANVAS_MS} ms"
  echo "- **Frame Timing (frame #2):** ${PERF_LINE:-n/a}"
  echo "- **Touch Test:** tapped (${TAP_X}, ${TAP_Y}) on ${WM_SIZE}"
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

echo "=== Beta B2 Emulator Smoke Test PASSED ==="
