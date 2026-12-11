#!/bin/sh
# Job B's check of done, in ctree-counts:1 with the network off (the clone is downloaded code; never run on the Mac).
#   check_done.sh <clone> <start commit> [P<n> <commit>]
# The clone is mounted read-only at /repo/mistune and this folder at /job. Output and exit code as check_done.py.
J=$(cd "$(dirname "$0")" && pwd); C=$(cd "$1" && pwd); S=$2; shift 2
exec docker run --rm --network none -v "$C:/repo/mistune:ro" -v "$J:/job:ro" -e PYTHONDONTWRITEBYTECODE=1 \
  -e GIT_CONFIG_COUNT=1 -e GIT_CONFIG_KEY_0=safe.directory -e GIT_CONFIG_VALUE_0='*' \
  ctree-counts:1 python /job/check_done.py /repo/mistune "$S" /job "$@"
