#!/usr/bin/env bash
set -euo pipefail

echo "=== Alpha A2 Android Emulator Smoke & Lifecycle Test ==="
adb install -r apk/app-debug.apk
adb logcat -c

START_OUT=$(adb shell am start -W -n com.mystify.android/.MainActivity)
echo "$START_OUT"

# Wait up to 40s for first real rust-glass GPU frame.
FRAME_LINE=""
for _ in $(seq 1 40); do
  LOGS=$(adb logcat -d -s MystifyAndroid:I || true)
  if echo "$LOGS" | grep -q 'MYSTIFY_A2_FRAME'; then
    FRAME_LINE=$(echo "$LOGS" | grep 'MYSTIFY_A2_FRAME' | head -n 1)
    break
  fi
  sleep 1
done

if [ -z "$FRAME_LINE" ]; then
  echo "::error::Did not observe MYSTIFY_A2_FRAME within 40s!"
  adb logcat -d -t 250
  exit 1
fi
echo "FIRST_FRAME: $FRAME_LINE"
echo "$FRAME_LINE" | grep -q '"ok":true' || {
  echo "::error::self_test ok != true"
  adb logcat -d -s MystifyAndroid:I
  exit 1
}

# Capture screenshot of the live Liquid Glass UI on Android 14!
sleep 2
adb shell screencap -p /sdcard/mystify_a2.png || true
adb pull /sdcard/mystify_a2.png mystify_a2_screen.png || true

# Test Android background -> suspend -> resume lifecycle.
adb shell input keyevent KEYCODE_HOME
sleep 3
SUSP_LINE=""
for _ in $(seq 1 10); do
  SUSP_LINE=$(adb logcat -d -s MystifyAndroid:I | grep 'MYSTIFY_A2_SUSPENDED' | head -n 1 || true)
  if [ -n "$SUSP_LINE" ]; then
    break
  fi
  sleep 1
done
test -n "$SUSP_LINE" || {
  echo "::error::Did not observe MYSTIFY_A2_SUSPENDED"
  adb logcat -d -t 150
  exit 1
}

adb shell am start -W -n com.mystify.android/.MainActivity

RESUME_LINE=""
for _ in $(seq 1 25); do
  LOGS=$(adb logcat -d -s MystifyAndroid:I || true)
  if echo "$LOGS" | grep -q 'MYSTIFY_A2_RESUMED_FRAME'; then
    RESUME_LINE=$(echo "$LOGS" | grep 'MYSTIFY_A2_RESUMED_FRAME' | head -n 1)
    break
  fi
  sleep 1
done
test -n "$RESUME_LINE" || {
  echo "::error::Did not observe MYSTIFY_A2_RESUMED_FRAME"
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

PERF_LINE=$(adb logcat -d -s MystifyAndroid:I | grep 'MYSTIFY_A2_PERF' | head -n 1 || true)
MEMINFO=$(adb shell dumpsys meminfo com.mystify.android | grep -E 'TOTAL PSS|TOTAL RSS|Graphics|GL mtrack|Native Heap' || true)
{
  echo "### Alpha A2 Android Emulator Smoke Test (API 34, x86_64 SwiftShader)"
  echo "- **Cold Start (am start -W):**"
  echo '```'
  echo "$START_OUT"
  echo '```'
  echo "- **First GPU Frame (rust-glass):** $FRAME_LINE"
  echo "- **Frame Timing (frame #2):** ${PERF_LINE:-n/a}"
  echo "- **Suspend Lifecycle:** $SUSP_LINE"
  echo "- **Resume GPU Frame:** $RESUME_LINE"
  echo "- **Process Alive PID:** $PID (0 crashes, 0 ANRs, 0 token leaks)"
  echo "- **Memory Footprint (dumpsys meminfo):**"
  echo '```'
  echo "$MEMINFO"
  echo '```'
} | tee -a "$GITHUB_STEP_SUMMARY"

echo "=== Alpha A2 Emulator Smoke Test PASSED ==="
