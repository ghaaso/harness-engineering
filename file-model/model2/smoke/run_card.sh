#!/bin/bash
# run_card.sh <label> <card MiB> <VM MiB> <python args...>: one card job of the smoke run, admitted by the card gate
# (research-tree/build/improve/code/cardgate.sh: gate_admit before, gate_release after), network off, the PC's RTX 5070,
# the copy mounted at /w, the local models read-only at /models, results in /out (= C:/model-build/target-mb-SMOKE/card).
# Declares the job's need (measured by the first run: the peak is printed at the end of each job as PEAK_MIB). The
# gate's hang watch is on for this unit (GATE_HANG_T seconds without an output line with the card idle: killed).
# Everything printed goes to /out/<label>.log (flushed, python -u).
export MSYS_NO_PATHCONV=1
H=C:/Users/User/Documents/projects/harness-engineering/research-tree/build
HU=/c/Users/User/Documents/projects/harness-engineering/research-tree/build
COPY=C:/model-build/units/mb-SMOKE
OUT=C:/model-build/target-mb-SMOKE/card
OUTU=/c/model-build/target-mb-SMOKE/card
MODELS=C:/Users/User/Documents/projects/card-run-2026-11/models
mkdir -p $OUTU
label=$1; NEED_C=$2; NEED_V=$3; shift 3
. $HU/improve/code/cardgate.sh
export GATE_HANG_T=${GATE_HANG_T:-900}
trap 'gate_release' EXIT
gate_admit SMOKE "$label" $NEED_C $NEED_V
echo "$(date -u +%FT%TZ) SMOKE $label start ($*)" >> $OUTU/_jobs.log
T0=$SECONDS
gate_watch_start SMOKE "$label"
docker run --rm --gpus all --name $GATE_NAME --network none --memory 8g --shm-size 2g -e HF_HUB_OFFLINE=1 -e TRANSFORMERS_OFFLINE=1 \
  -e PYTHONDONTWRITEBYTECODE=1 -e PYTHONUNBUFFERED=1 -e GATE_TORCH_MIB=$GATE_TORCH_MIB \
  -e PYTHONPATH=/gatesite:/w/research-tree/build/model2 -v "$GATE_SITE:/gatesite:ro" -v $COPY:/w:ro -v $MODELS:/models:ro \
  -v $OUT:/out -w /w --entrypoint python d2-embed-gpu:4 -u "$@" > $OUTU/$label.log 2>&1
RC=$?
gate_watch_stop SMOKE "$label" $RC
echo "$(date -u +%FT%TZ) SMOKE $label end exit=$RC secs=$((SECONDS-T0))" >> $OUTU/_jobs.log
exit $RC
