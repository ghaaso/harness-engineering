#!/bin/sh
# reference.sh <job>: once per job, before its first run. The end commit's own tree, the job's test command in the
# job's image with the network off; writes $KP/jobs/<job>/known-failing.txt (the tests that fail on the authors' own
# version). The packet's reference.sh with the network off. Written 11 Dec 2026; not yet run.
set -e
. "$(dirname "$0")/common.sh"
job_vars "$1"
R="$RUNS/reference/$1"; [ ! -e "$R" ] || { echo "$R exists"; exit 1; }
mkdir -p "$R" "$KP/jobs/$1"; git -C "$CODEBASES/$CB" archive "$END" | tar -x -C "$R" || echo "tar reported errors (Black: 13 docs links to generated files Git Bash cannot make; not used by the tests)"
in_image "$R" "$(container_tests)" > "$R.failing-all.txt" 2> "$R.stderr.txt" || true
# fix of 11 Dec (session 17fa27e1): the authors' finished tree is removed, so no timed session can find it here
rm -rf "$R"
if grep -qx "NO RESULT FILE" "$R.failing-all.txt"; then echo "no result file on the authors' own version: the image is wrong; see $R.stderr.txt"; exit 1; fi
grep . "$R.failing-all.txt" > "$KP/jobs/$1/known-failing.txt" || : > "$KP/jobs/$1/known-failing.txt"
echo "known-failing.txt: $(grep -c . "$KP/jobs/$1/known-failing.txt") tests fail on the end commit itself"
