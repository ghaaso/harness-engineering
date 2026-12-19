#!/bin/sh
# unseen-prepare.sh <job> <run name>: a fresh run folder by the packet's own prepare script (the base with the end's tests
# laid over it and the removed ones deleted, from the local repository, no install), a git history of the start state only
# (so the changed lines can be counted), and the request file: the packet's REQUEST.md word for word, the known-failing
# tests, then the note on how to run commands here. 12 Dec 2026.
set -e
R=/c/Users/User/Documents/projects/research-runs/kit-plain-unseen; K=/c/Users/User/Documents/projects/research-runs/kit-jobs/packet
KP=/c/Users/User/Documents/projects/harness-engineering/research-tree/build/units/kit-plain
JOB=$1; RUN=$2; W="$R/work/$RUN"; mkdir -p "$W"
case "$JOB" in
  A-W8) sh "$K/tools/a-prepare.sh" A-W8 "$W" "$RUN" >/dev/null ;;   # makes $W/$RUN with a two-commit history
  B-W2) sh "$K/B-W2/prepare.sh" "$W/$RUN" >/dev/null
        (cd "$W/$RUN" && git init -q && git config user.name kitjobs && git config user.email kitjobs@example.invalid && git add -A && git commit -q -m "start state") ;;
  *) echo "unknown job $JOB"; exit 2 ;;
esac
{ cat "$K/$JOB/REQUEST.md"; printf '\nTests that fail on the authors'"'"' own version too (they need not pass):\n'
  if [ -s "$K/$JOB/known-failing.txt" ]; then cat "$K/$JOB/known-failing.txt"; else echo "(none)"; fi
  printf '\n'; cat "$KP/jobs-unseen/$JOB/env-note.md"; } > "$W/$RUN.request-final.md"
echo "prepared $W/$RUN (request: $W/$RUN.request-final.md, $(wc -c < "$W/$RUN.request-final.md") bytes)"
