#!/bin/bash
# P1 (trees + second pass from their own top files), CPU only, network off, 4 CPUs, 12 GB. usage: run.sh <args to python>
# Mounts: /code = this folder, /t2code = T2's code, /u4code = U4's code, /card = runbig/card/d4, /cardout = CR/d4/out,
#         /data = CR/improve/U4/data, /u4 = CR/improve/U4, /t2 = CR/improve/T2 (all read-only); /out = CR/improve/P1.
export MSYS_NO_PATHCONV=1
H="C:/Users/User/Documents/projects/harness-engineering/research-tree/build"
CR="C:/Users/User/Documents/projects/card-run-2026-11"
mkdir -p "$CR/improve/P1"
docker run --rm --network none --cpus 4 -m 12g -e D4_DATA=/data -e D4_OUT=/out/d4out -e U4_ROOT=/u4 \
  -e PYTHONPATH=/code:/t2code:/card:/u4code -e PYTHONDONTWRITEBYTECODE=1 -e OMP_NUM_THREADS=4 \
  -v "$H/improve/code/P1:/code:ro" -v "$H/improve/code/T2:/t2code:ro" -v "$H/improve/code/U4:/u4code:ro" \
  -v "$H/runbig/card/d4:/card:ro" -v "$CR/d4/out:/cardout:ro" -v "$CR/improve/U4/data:/data:ro" -v "$CR/improve/U4:/u4:ro" \
  -v "$CR/improve/T2:/t2:ro" -v "$CR/improve/P1:/out" -w /code d2-embed-gpu:3 python -u "$@"
