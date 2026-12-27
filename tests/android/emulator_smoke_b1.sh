#!/usr/bin/env bash
set -euo pipefail

echo "=== Beta B1 Audio, DSP & Playback Emulator Smoke & Lifecycle Test ==="
adb install -r apk/app-debug.apk
adb logcat -c

START_OUT=$(adb shell am start -W -n com.mystify.android/.MainActivity)
echo "$START_OUT"

# Wait up to 60s for full crates/mystify + Beta B1 audio self-test + first GPU frame.
FRAME_LINE=""
for _ in $(seq 1 60); do
  LOGS=$(adb logcat -d -s MystifyAndroid:I || true)
  if echo "$LOGS" | grep -q 'MYSTIFY_B1_FRAME'; then
    FRAME_LINE=$(echo "$LOGS" | grep 'MYSTIFY_B1_FRAME' | head -n 1)
    break
  fi
  sleep 1
done

if [ -z "$FRAME_LINE" ]; then
  echo "::error::Did not observe MYSTIFY_B1_FRAME within 60s!"
  adb logcat -d -t 250
  exit 1
fi
echo "FIRST_FRAME: $FRAME_LINE"

for field in \
  '"ok":true' \
  '"stage":"beta-b1"' \
  '"storage_ok":true' \
  '"keystore_ok":true' \
  '"tls_ok":true' \
  '"playplay_ok":true' \
  '"audio_host":"AAudio"' \
  '"audio_b1_ok":true' \
  '"flac24_ok":true' \
  '"ogg_ok":true' \
  '"eq12_ok":true' \
  '"spectrum_ok":true' \
  '"crossfade_ok":true' \
  '"loudness_ok":true' \
  '"fuzz_ok":true' \
  '"player_b1_ok":true'; do
  echo "$FRAME_LINE" | grep -Fq "$field" || {
    echo "::error::Missing expected Beta B1 self_test field: $field"
    adb logcat -d -s MystifyAndroid:I
    exit 1
  }
done

DSP_US=$(echo "$FRAME_LINE" | grep -oE '"dsp_10ms_us":[0-9]+' | cut -d: -f2 || echo "n/a")

# Capture screenshot #1 (first real Mystify screen).
sleep 2
adb shell screencap -p /sdcard/mystify_b1_launch.png || true
adb pull /sdcard/mystify_b1_launch.png mystify_b1_launch.png || true

# Tap center-upper Liquid Glass skin card to verify interactive touch navigation.
WM_SIZE=$(adb shell wm size | grep -oE '[0-9]+x[0-9]+' | tail -n 1 || echo "1080x1920")
W=$(echo "$WM_SIZE" | cut -dx -f1)
H=$(echo "$WM_SIZE" | cut -dx -f2)
TAP_X=$((W / 2))
TAP_Y=$((H * 38 / 100))
adb shell input tap "$TAP_X" "$TAP_Y"
sleep 2
adb shell screencap -p /sdcard/mystify_b1_after_tap.png || true
adb pull /sdcard/mystify_b1_after_tap.png mystify_b1_after_tap.png || true

# Verify Android Back key handling doesn't crash the app.
adb shell input keyevent KEYCODE_BACK
sleep 1

# Test Android background -> suspend -> resume lifecycle.
adb shell input keyevent KEYCODE_HOME
sleep 3
SUSP_LINE=""
for _ in $(seq 1 10); do
  SUSP_LINE=$(adb logcat -d -s MystifyAndroid:I | grep 'MYSTIFY_B1_SUSPENDED' | head -n 1 || true)
  if [ -n "$SUSP_LINE" ]; then
    break
  fi
  sleep 1
done
test -n "$SUSP_LINE" || {
  echo "::error::Did not observe MYSTIFY_B1_SUSPENDED"
  adb logcat -d -t 150
  exit 1
}

adb shell am start -W -n com.mystify.android/.MainActivity
RESUME_LINE=""
for _ in $(seq 1 25); do
  LOGS=$(adb logcat -d -s MystifyAndroid:I || true)
  if echo "$LOGS" | grep -q 'MYSTIFY_B1_RESUMED_FRAME'; then
    RESUME_LINE=$(echo "$LOGS" | grep 'MYSTIFY_B1_RESUMED_FRAME' | head -n 1)
    break
  fi
  sleep 1
done
test -n "$RESUME_LINE" || {
  echo "::error::Did not observe MYSTIFY_B1_RESUMED_FRAME"
  adb logcat -d -t 150
  exit 1
}

# Verify process alive, zero fatal crashes/ANRs, zero token leaks.
PID=$(adb shell pidof com.mystify.android | tr -d '\r')
test -n "$PID" || { echo "::error::App process died!"; exit 1; }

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

PERF_LINE=$(adb logcat -d -s MystifyAndroid:I | grep 'MYSTIFY_B1_PERF' | head -n 1 || true)
MEMINFO=$(adb shell dumpsys meminfo com.mystify.android | grep -E 'TOTAL PSS|TOTAL RSS|Graphics|GL mtrack|Native Heap' || true)
{
  echo "### Beta B1 Full Audio & DSP — Android Emulator Smoke Test (API 34, x86_64 SwiftShader)"
  echo "- **Cold Start (am start -W):**"
  echo '```'
  echo "$START_OUT"
  echo '```'
  echo "- **First GPU Frame (Full Mystify + B1 Audio Self-Test):** $FRAME_LINE"
  echo "- **On-Device DSP 10ms Callback Avg:** ${DSP_US} us (budget: 10000 us)"
  echo "- **Frame Timing (frame #2):** ${PERF_LINE:-n/a}"
  echo "- **Touch Test:** tapped (${TAP_X}, ${TAP_Y}) on ${WM_SIZE}"
  echo "- **Suspend Lifecycle:** $SUSP_LINE"
  echo "- **Resume GPU Frame:** $RESUME_LINE"
  echo "- **Process Alive PID:** $PID (0 crashes, 0 ANRs, 0 token leaks)"
  echo "- **Memory Footprint (dumpsys meminfo):**"
  echo '```'
  echo "$MEMINFO"
  echo '```'
} | tee -a "$GITHUB_STEP_SUMMARY"

echo "=== Beta B1 Emulator Smoke Test PASSED ==="
