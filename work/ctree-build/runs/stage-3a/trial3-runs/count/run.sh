#!/bin/sh
# usage: run.sh <script.py> [args]   one container, network off; runs, build copy and transcripts read-only; only count/ is writable
H=$HOME/ctree-build; B=$H/repo-units/_landing/research-tree/build; P=$HOME/.claude/projects; C=$H/trial3-runs/count
M=""
for r in A-S1 A-S2 A-C1 A-C2 A-W1 A-W2 B-S1 B-S2 B-C1 B-C2 B-W1 B-W2; do
  case $r in A-*) s=he;; *) s=mt;; esac
  M="$M -v $P/-Users-eash-ctree-build-trial3-runs-$r-$s:/t/$r:ro"
done
S=$1; shift
exec docker run --rm --network none --name ctree-count35 --memory 4g \
 -v "$H/trial3-runs:$H/trial3-runs:ro" -v "$C:$C" -v "$B:$B:ro" $M \
 -e GIT_NO_LAZY_FETCH=1 -e GIT_CONFIG_COUNT=1 -e GIT_CONFIG_KEY_0=safe.directory -e GIT_CONFIG_VALUE_0='*' \
 -e PYTHONPATH="$C:$B/ctree" -e PYTHONDONTWRITEBYTECODE=1 -e PYTHONHASHSEED=0 \
 -w "$C" ctree-counts:1 python "$C/$S" "$@"
