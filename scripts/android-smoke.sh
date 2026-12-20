#!/usr/bin/env bash
# Install Writiq on a running emulator, walk through the main flows the way a person would, and
# record what the screen shows. Every check is written to <out>/summary.txt as PASS or FAIL.
# Usage: android-smoke.sh <apk> <out-dir>
set -u
APK="$1"
OUT="$2"
mkdir -p "$OUT"
SUMMARY="$OUT/summary.txt"
: > "$SUMMARY"
UI="$(dirname "$0")/android-ui.py"
failed=0

pass() { echo "PASS $*" | tee -a "$SUMMARY"; }
fail() { echo "FAIL $*" | tee -a "$SUMMARY"; failed=1; }
dump() {
  adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1
  adb pull /sdcard/ui.xml "$OUT/ui.xml" > /dev/null 2>&1
}
# CI emulators often show "System UI / Pixel Launcher isn't responding" while they settle. That
# dialog belongs to the emulator, not to Writiq; answer "Wait" so the test can see the app.
dismiss_system_dialogs() {
  local w
  if python3 "$UI" "$OUT/ui.xml" find "n.t responding" > /dev/null; then
    if w=$(python3 "$UI" "$OUT/ui.xml" find "^Wait$"); then
      # shellcheck disable=SC2086
      set -- $w
      adb shell input tap "$1" "$2"
      echo "NOTE dismissed an emulator 'not responding' dialog" >> "$SUMMARY"
      sleep 1
      dump
    fi
  fi
}
# wait_for <regex> <seconds>: prints "x y label" once a node matches.
wait_for() {
  for _ in $(seq 1 "$2"); do
    dump
    dismiss_system_dialogs
    if python3 "$UI" "$OUT/ui.xml" find "$1"; then return 0; fi
    sleep 1
  done
  return 1
}
tap() {
  local r
  r=$(wait_for "$1" "${2:-15}") || return 1
  # shellcheck disable=SC2086
  set -- $r
  adb shell input tap "$1" "$2"
}
label() { echo "$1" | cut -d' ' -f3-; }
shot() { adb exec-out screencap -p > "$OUT/$1.png"; }
screen_text() { dump; python3 "$UI" "$OUT/ui.xml" texts > "$OUT/$1.txt"; }

# Let the freshly booted emulator settle before measuring anything.
adb shell settings put global hide_error_dialogs 1 > /dev/null 2>&1 || true
sleep 20
adb shell input keyevent KEYCODE_HOME
adb shell am broadcast -a android.intent.action.CLOSE_SYSTEM_DIALOGS > /dev/null 2>&1 || true

adb install -r "$APK" > "$OUT/install.txt" 2>&1 && pass "Installed the APK" || { fail "Install: $(tail -1 "$OUT/install.txt")"; exit 1; }
if adb shell dumpsys package app.writiq > "$OUT/package.txt" && [ -s "$OUT/package.txt" ]; then
  if grep -Eq 'android\.accessibilityservice\.AccessibilityService|android\.permission\.BIND_ACCESSIBILITY_SERVICE' "$OUT/package.txt"; then
    fail "The Android APK declares an Accessibility service"
  else
    pass "The Android APK does not declare an Accessibility service"
  fi
else
  fail "Could not verify the installed package services"
fi
adb logcat -c

start=$(date +%s%N)
adb shell am start -W -n app.writiq/.ui.MainActivity > "$OUT/launch.txt" 2>&1
if wait_for "Which English do you write" 30 > /dev/null; then
  pass "First launch shows the welcome screen"
else
  fail "Welcome screen did not appear"
fi
shot 1-welcome
screen_text 1-welcome
if grep -Eq '^(Download|Enable Advanced AI|Set up local AI)$' "$OUT/1-welcome.txt"; then
  fail "Onboarding prompted for AI setup"
else
  pass "Onboarding opens without an AI download prompt"
fi

tap "^Indian English$" && pass "Chose Indian English" || fail "Could not choose Indian English"
tap "^Start writing$" && pass "Tapped Start writing" || fail "Could not tap Start writing"
if r=$(wait_for "suggestions?: " 60); then
  ms=$(( ($(date +%s%N) - start) / 1000000 ))
  pass "Sample letter checked on the device (${ms} ms from launch, including the welcome screen): $(label "$r")"
else
  fail "No suggestions appeared for the sample letter"
fi
shot 2-editor
screen_text 2-editor
# The bottom bar summary must stay one line high.
summary_box=$(python3 "$UI" "$OUT/ui.xml" bounds "suggestions?: ")
size=$(adb shell wm size | tr -d '\r' | awk '{print $NF}')
density=$(adb shell wm density | tr -d '\r' | awk '{print $NF}')
echo "NOTE screen $size at density $density; summary $summary_box" >> "$SUMMARY"
if grep -Eq '^(Set up local AI|Download)$' "$OUT/2-editor.txt"; then
  fail "The editor exposed AI setup before opt-in"
else
  pass "The editor checks text without exposing AI setup"
fi
if [ -n "$summary_box" ]; then
  h=$(echo "$summary_box" | python3 -c "import re,sys; v=list(map(int,re.findall(r'\d+',sys.stdin.read()))); print(v[3]-v[1])")
  if [ "$h" -le $(( density * 80 / 160 )) ]; then pass "Bottom bar summary fits on one line (${h}px)"; else fail "Bottom bar summary is ${h}px tall"; fi
fi

if tap "suggestions?: "; then
  sleep 1
  if r=$(wait_for "^Next suggestion$" 10); then
    dump
    title=$(python3 "$UI" "$OUT/ui.xml" texts | grep -A2 -E "^(Correctness|Clarity|Style|Audience)$" | head -3 | tr '\n' ' ')
    pass "Tapping the summary opens a suggestion card: $title"
  else
    fail "Suggestion card did not open"
  fi
fi
shot 3-card
screen_text 3-card

if tap "^Fix [0-9]+$" 5; then
  if r=$(wait_for "^Fixed [0-9]+ mistakes?$" 10); then pass "Fix all: $(label "$r")"; else fail "Fix all gave no confirmation"; fi
else
  fail "No Fix all button"
fi
shot 4-fixed
screen_text 4-fixed

# "Fix with Writiq" from another app's text-selection menu sends this same intent.
adb shell "am start -a android.intent.action.PROCESS_TEXT -t text/plain --es android.intent.extra.PROCESS_TEXT 'I am knowing the answer and I recieved the letter yesterday.' -n app.writiq/.ui.ProcessTextActivity" > "$OUT/panel-launch.txt" 2>&1
if r=$(wait_for "suggestions?: " 30); then pass "Fix with Writiq panel checked the selected text: $(label "$r")"; else fail "Fix with Writiq panel did not check the text"; fi
shot 5-panel
screen_text 5-panel
if grep -Eq '^(Set up local AI|Download)$' "$OUT/5-panel.txt"; then
  fail "The Fix with Writiq panel exposed AI setup before opt-in"
else
  pass "The Fix with Writiq panel checks text without exposing AI setup"
fi
if tap "^Fix [0-9]+$" 5 && wait_for "^Replace$" 10 > /dev/null; then pass "Panel fixed the text and offers Replace"; else fail "Panel did not offer Replace after fixing"; fi
shot 6-panel-fixed

if adb shell dumpsys textservices | grep -q "app.writiq"; then
  pass "Writiq is available as a system spell checker"
else
  fail "Spell checker service is not registered"
fi

# ---- The Writiq keyboard: turn it on, then type with it by tapping its keys ------------------
IME="app.writiq/.keyboard.KeyboardService"
adb shell ime enable "$IME" > "$OUT/ime.txt" 2>&1
adb shell ime set "$IME" >> "$OUT/ime.txt" 2>&1
if [ "$(adb shell settings get secure default_input_method | tr -d '\r')" = "$IME" ]; then
  pass "Writiq keyboard can be enabled and chosen as the keyboard"
else
  fail "Could not choose the Writiq keyboard: $(tail -1 "$OUT/ime.txt")"
fi
# Android's shell `uiautomator dump` cannot see an input method's window, so the keyboard reports
# its key positions to the log when log.tag.WritiqKeys is DEBUG (off on normal phones).
adb shell setprop log.tag.WritiqKeys DEBUG
keylog() { adb logcat -d -s WritiqKeys:D -v raw > "$OUT/keys.txt" 2>/dev/null; }
# key_wait <regex> [seconds]: prints "x y label" once the keyboard shows a matching key or slot.
key_wait() {
  local end=$(( $(date +%s) + ${2:-5} ))
  while [ "$(date +%s)" -le "$end" ]; do
    keylog
    python3 "$UI" "$OUT/keys.txt" keyfind "$1" && return 0
    sleep 0.4
  done
  return 1
}
key() {
  local r
  r=$(key_wait "(?i)^$1\$" 5) || { fail "Keyboard key '$1' not found"; return 1; }
  # shellcheck disable=SC2086
  set -- $r
  adb shell input tap "$1" "$2"
  sleep 0.35
}
type_keys() { local w="$1" i; for ((i = 0; i < ${#w}; i++)); do key "${w:$i:1}" || return 1; done; }
editor_text() { dump; python3 "$UI" "$OUT/ui.xml" texts | tr '\n' ' '; }

adb shell am start -W -n app.writiq/.ui.MainActivity > /dev/null 2>&1
sleep 2
adb logcat -c
# Tap into the letter so the keyboard opens, then put the caret at the end.
if r=$(wait_for "Dear|Thank|Hi |Hello" 15); then
  # shellcheck disable=SC2086
  set -- $r
  adb shell input tap "$1" "$2"
fi
sleep 1
adb shell input keycombination KEYCODE_CTRL_LEFT KEYCODE_MOVE_END > /dev/null 2>&1 || adb shell input keyevent KEYCODE_MOVE_END
if key_wait "^Writiq tools$" 15 > /dev/null; then
  pass "Writiq keyboard opens in a text field"
else
  fail "Writiq keyboard did not open ($(adb shell dumpsys input_method | grep -oE 'mInputShown=[a-z]+' | head -1))"
fi
shot 7-keyboard

key "Space"
if type_keys "tha" && r=$(key_wait "(?i)^Suggestion: (thank|thanks|that)" 10); then
  pass "Keyboard predicts the word being typed: $(label "$r")"
  # shellcheck disable=SC2086
  set -- $r
  adb shell input tap "$1" "$2"
  sleep 1
  if editor_text | grep -qiE "(thank|thanks|that) "; then pass "Tapping a prediction inserts the word"; else fail "Prediction was not inserted"; fi
else
  fail "No prediction for 'tha'"
fi
shot 8-keyboard-predict

if type_keys "teh" && r=$(key_wait "(?i)^Correction: the$" 15); then
  pass "Keyboard shows the engine's correction: $(label "$r")"
  shot 9-keyboard-correction
  key "Space"
  sleep 1
  if editor_text | grep -qi "teh"; then fail "Space did not autocorrect 'teh'"; else pass "Space autocorrected 'teh' to 'the'"; fi
  # Delete straight after an autocorrect puts the typed word back.
  key "Delete"
  sleep 1
  if editor_text | grep -qi "teh"; then pass "Delete right after autocorrect restores the typed word"; else fail "Delete did not undo the autocorrect"; fi
else
  fail "No correction shown for 'teh' (strip: $(python3 "$UI" "$OUT/keys.txt" keyfind '^(Suggestion|Correction|Keep)' || echo none))"
  shot 9-keyboard-correction
fi

crashes=$(adb logcat -d -b crash)
if [ -z "$crashes" ]; then
  pass "No crashes"
else
  fail "Crash log:"
  echo "$crashes" | head -40 | tee -a "$SUMMARY"
fi
adb logcat -d > "$OUT/logcat.txt"
exit $failed
