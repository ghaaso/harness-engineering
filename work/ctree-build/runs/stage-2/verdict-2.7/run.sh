#!/bin/sh
# usage: run.sh <script.py> [args]  one container, network off; the four runs' transcript folders, the runs and counts read-only; only verdict-2.7/ writable
H=$HOME/ctree-build; P=$HOME/.claude/projects; V=$H/verdict-2.7
M=""
for r in T1 L1 L2 T2; do M="$M -v $P/-Users-eash-ctree-build-trial2-runs-$r-he:/t/$r:ro"; done
S=$1; shift
exec docker run --rm --network none --name ctree-verdict27 --memory 4g \
 -v "$H/trial2-runs:$H/trial2-runs:ro" -v "$H/trial2:$H/trial2:ro" -v "$H/arm-2.3c:$H/arm-2.3c:ro" -v "$V:$V" $M \
 -e GIT_NO_LAZY_FETCH=1 -e GIT_CONFIG_COUNT=1 -e GIT_CONFIG_KEY_0=safe.directory -e GIT_CONFIG_VALUE_0='*' \
 -e PYTHONDONTWRITEBYTECODE=1 -w "$V" ctree-counts:1 python "$V/$S" "$@"
