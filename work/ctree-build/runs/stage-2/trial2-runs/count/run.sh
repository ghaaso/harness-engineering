#!/bin/sh
# usage: run.sh <script.py> [args]   one container, network off; the runs, landing copy and transcripts read-only; only count/ is writable
H=$HOME/ctree-build; B=$H/repo-units/_landing/research-tree/build; P=$HOME/.claude/projects; C=$H/trial2-runs/count
M=""
for r in T1 L1 L2 T2; do M="$M -v $P/-Users-eash-ctree-build-trial2-runs-$r-he:/t/$r:ro"; done
S=$1; shift
exec docker run --rm --network none --name ctree-count26 --memory 4g \
 -v "$H/trial2-runs:$H/trial2-runs:ro" -v "$C:$C" -v "$B:$B:ro" -v "$H/trial2:$H/trial2:ro" -v "$H/arm-2.3c:$H/arm-2.3c:ro" \
 -v "$H/trial-runs-2/count:/c17:ro" $M \
 -e GIT_NO_LAZY_FETCH=1 -e GIT_CONFIG_COUNT=1 -e GIT_CONFIG_KEY_0=safe.directory -e GIT_CONFIG_VALUE_0='*' \
 -e CTREE_MAPS_DIR=$H/trial2-runs/map -e PYTHONPATH="$C:/c17:$B/model2:$B/ctree" -e PYTHONDONTWRITEBYTECODE=1 -e PYTHONHASHSEED=0 \
 -w "$C" ctree-counts:1 python "$C/$S" "$@"
