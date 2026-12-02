#!/bin/bash
# The PC half of the copy-back (CP 281), every 30 minutes. NOT RUN: it reaches the rented machine, so in this unit it
# exists only as text. The pod half (pod/copyback.py) writes copyback/<stamp>.sha256 and copyback/latest.
#   usage: POD_SSH="<ssh arguments of the pod>" bash pull-back.sh <local folder>
set -euo pipefail
D=${1:?usage: pull-back.sh <local folder>}
S=/workspace/run
M=$(cd "$(dirname "$0")/.." && pwd)   # the model root on the PC (for python -m pod.hashes)
mkdir -p "$D"
while true; do
  L=$(ssh $POD_SSH "cat $S/copyback/latest")
  ssh $POD_SSH "cat $S/$L" > "$D/manifest.sha256"
  sed -E 's/^[0-9a-f]{64}  [0-9]+  //; /^# files /d' "$D/manifest.sha256" > "$D/manifest.paths"
  ssh $POD_SSH "cd $S && tar -cf - -T -" < "$D/manifest.paths" | tar -xf - -C "$D"
  PYTHONPATH=$M python -m pod.hashes verify "$D" "$D/manifest.sha256" || { echo "copy-back $L: CHECK FAILED"; exit 1; }
  echo "$(date -u +%T) copy-back $L: every file and hash checked"
  sleep 1800
done
