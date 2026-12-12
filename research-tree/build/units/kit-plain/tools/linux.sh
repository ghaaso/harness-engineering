#!/bin/sh
# linux.sh <job> <folder> '<command>': what the timed session uses for every install, build or test command.
# Copies <folder> (without node_modules, .venv, __pycache__, .git) to /t in the job's image, network off, the job's
# installed packages linked in; runs the command; nothing is copied back. Logs start, end (UTC ms) and exit of each
# call to $RUNS/logs/wrapper-<folder name>.log, so the time spent in the wrapper can be reported beside the pace.
# Written 11 Dec 2026 from the test by hand's in-container.sh; not yet run. Copied to $RUNS/tools at set-up.
set -e
. "$(dirname "$0")/common.sh"
job_vars "$1"
mkdir -p "$RUNS/logs"; LOG="$RUNS/logs/wrapper-$(basename "$(cd "$2" && pwd)").log"
S=$(node -e 'console.log(Date.now())'); set +e
in_image "$2" "$3"; X=$?
set -e; echo "$S $(node -e 'console.log(Date.now())') $X" >> "$LOG"; exit $X
