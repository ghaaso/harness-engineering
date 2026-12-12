#!/bin/sh
# judge.sh <job> <run folder>: the packet's judge with the network off. Copies the run folder (without dependency
# folders) to $RUNS/judge/ (outside the work folder, so a resumed session does not see it), lays the given test files
# over it at the end commit's versions, runs the job's test command in the job's image with the end commit's packages,
# prints FINISHED or NOT FINISHED with the failing tests that are not known-failing. Written 11 Dec 2026; not yet run.
# Differs from the packet's judge in one point: the packages are the end commit's, installed in the image, not an
# install of the session's own lockfile (no network; the brief, section 4).
set -e
. "$(dirname "$0")/common.sh"
job_vars "$1"; RUN=$(cd "$2" && pwd)
J="$RUNS/judge/$(basename "$RUN")-$(date -u +%Y%m%dT%H%M%SZ)"; mkdir -p "$J"
(cd "$RUN" && tar --exclude=./node_modules --exclude='./*/node_modules' --exclude=./.venv --exclude=__pycache__ -cf - .) | tar -x -C "$J"
git -C "$CODEBASES/$CB" archive "$END" $(cat "$JOBDIR/given.txt") | tar -x -C "$J"
in_image "$J" "$(container_tests)" > "$J.failing-all.txt" 2> "$J.stderr.txt" || true
rm -rf "$J"   # fix of 11 Dec (session 17fa27e1): the copy is not left where a later run could find it; snapshots keep the work
KF="$KP/jobs/$1/known-failing.txt"; [ -f "$KF" ] || { echo "no known-failing.txt: run reference.sh $1 first"; exit 1; }
if grep -qx "NO RESULT FILE" "$J.failing-all.txt"; then echo "NOT FINISHED: the test command produced no result file"; exit 1; fi
grep -vxF -f "$KF" "$J.failing-all.txt" | grep . > "$J.failing.txt" || true
if [ -s "$J.failing.txt" ]; then echo "NOT FINISHED"; cat "$J.failing.txt"; exit 1; else echo FINISHED; fi
