#!/bin/sh
# prepare.sh <job> <run name>: a fresh run folder by the packet's own prepare.sh, from the local clone, no install;
# then the local clone beside it removed (the session must not find the authors' history), and the request file
# written: the packet's REQUEST.md word for word, the known-failing tests, and the note on how to run commands here.
# Written 11 Dec 2026; not yet run.
set -e
. "$(dirname "$0")/common.sh"
job_vars "$1"; RUNNAME="$2"; W="$RUNS/work/$2"; mkdir -p "$W"
# fix of 11 Dec (session 17fa27e1): one parent folder a run (was one a job), so no run finds another run's folder beside it
C2_REPO_URL="$CODEBASES/$CB" C2_SKIP_INSTALL=1 sh "$JOBDIR/prepare.sh" "$W" "$RUNNAME"
rm -rf "$W/src-$CB"
KF="$KP/jobs/$1/known-failing.txt"; [ -f "$KF" ] || { echo "no known-failing.txt: run reference.sh $1 first"; exit 1; }
{ cat "$JOBDIR/REQUEST.md"; printf '\nTests that fail on the authors'"'"' own version too (they need not pass):\n'; cat "$KF"; printf '\n'; cat "$KP/jobs/$1/env-note.md"; } > "$W/$RUNNAME.request-final.md"
echo "prepared $W/$RUNNAME (request: $W/$RUNNAME.request-final.md, $(wc -c < "$W/$RUNNAME.request-final.md") bytes)"
