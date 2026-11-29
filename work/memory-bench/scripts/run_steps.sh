#!/usr/bin/env bash
# Runs the memory-bench step sessions one after another, with nobody at the keyboard.
# Each session is a fresh Claude session given STATE.md's start prompt, as if pasted by hand.
# It stops when: every step is [x]; a session did not tick its step AND commit;
# MAX sessions have run; or the file work/memory-bench/STOP exists (checked between sessions).
# Usage, from anywhere:  work/memory-bench/scripts/run_steps.sh [MAX]
set -euo pipefail
# Keep the Mac awake until the script ends.
[ -z "${RUN_STEPS_AWAKE:-}" ] && RUN_STEPS_AWAKE=1 exec caffeinate -i "$0" "$@"

cd "$(dirname "$0")/../../.."   # repo root: the start prompt's paths begin here
STATE=work/memory-bench/STATE.md
STOPFILE=work/memory-bench/STOP
LOCK=work/memory-bench/.run_steps.lock
MAX=${1:-99}

say() { echo "== $*"; osascript -e "display notification \"$*\" with title \"memory-bench\"" >/dev/null 2>&1 || true; }

[ "$(git branch --show-current)" = memory-bench ] || { echo "Switch to branch memory-bench first."; exit 1; }
mkdir "$LOCK" 2>/dev/null || { echo "run_steps.sh is already running (or delete $LOCK)."; exit 1; }
trap 'rmdir "$LOCK"' EXIT

PROMPT=$(awk '/^## Start prompt/{f=1;next} f&&/^```/{if(++n==2)exit;next} f&&n==1' "$STATE")
[ -n "$PROMPT" ] || { say "No start prompt found in $STATE"; exit 1; }

# Live view: the session's text, plus one line per tool call.
SHOW='if .type=="assistant" then (.message.content[]? |
  if .type=="text" then "\n\(.text)\n"
  elif .type=="tool_use" then "  > \(.name) \((.input.description // .input.command // .input.file_path // .input.pattern // "") | tostring | .[0:100])\n"
  else empty end)
elif .type=="result" then "== session ended (\(.subtype)) after \((.duration_ms // 0) / 60000 | floor) min\n"
else empty end'

for ((i = 1; i <= MAX; i++)); do
  [ -e "$STOPFILE" ] && { say "Stopped because $STOPFILE exists. Delete it to run again."; exit 0; }
  STEP=$(grep -m1 '^- \[ \] ' "$STATE" | awk '{print $4}' || true)
  [ -n "$STEP" ] || { say "All steps are done."; exit 0; }
  BEFORE=$(git rev-parse HEAD)
  echo "== Step $STEP: session starts at $(date +%H:%M)"
  # Print mode kills a session's background jobs 10 min after its last turn; steps run 40+ min jobs, so wait for them.
  # shortcut: a hung background job now hangs the runner too; stop it with Ctrl-C if a step sits silent for hours.
  CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0 claude -p "$PROMPT" -n "memory-bench step $STEP" --permission-mode auto \
    --output-format stream-json --verbose | jq -rj --unbuffered "$SHOW" || true
  if grep -q "^- \[x\] $STEP " "$STATE" && [ "$(git rev-parse HEAD)" != "$BEFORE" ]; then
    echo "== Step $STEP done: $(git log -1 --format=%s)"
  else
    say "Step $STEP did not finish (no tick or no commit). Read its last message above."
    exit 1
  fi
done
say "Ran $MAX sessions. Stopping."
