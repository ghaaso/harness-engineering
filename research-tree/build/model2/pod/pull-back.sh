#!/bin/bash
# The PC half of the copy-back (CP 281), every 30 minutes. It reaches the rented machine, so in this unit it has run only
# against a stand-in for ssh on processors (tests/pod/test_hash_check.py). The pod half (pod/copyback.py) writes a frozen
# copy copyback/<stamp>/, its manifest copyback/<stamp>.sha256 and copyback/latest.
#   usage: POD_SSH="<ssh arguments of the pod>" bash pull-back.sh <local folder>
# Each period the files the latest manifest names are pulled into <local>/<stamp>.part and every size and sha256 is
# checked; only then is the folder renamed <local>/<stamp> and the older pulls removed, so the last good pull stays until
# a newer one is good. A failed period is said, and the next period tries again with the then latest manifest.
set -uo pipefail
D=${1:?usage: pull-back.sh <local folder>}
: "${POD_SSH:?set POD_SSH to the ssh arguments of the pod}"
S=/workspace/run
M=$(cd "$(dirname "$0")/.." && pwd)   # the model root on the PC (for python -m pod.hashes)
mkdir -p "$D"

pull() {
  local L stamp P old
  L=$(ssh $POD_SSH "cat $S/copyback/latest") && [ -n "$L" ] || { echo "no latest manifest on the pod"; return 1; }
  stamp=$(basename "$L" .sha256)
  P="$D/$stamp.part"
  rm -rf "$P" && mkdir -p "$P" || return 1
  ssh $POD_SSH "cat $S/$L" > "$P.sha256" || return 1
  sed -E 's/^[0-9a-f]{64}  [0-9]+  //; /^# files /d' "$P.sha256" > "$P.paths"
  ssh $POD_SSH "cd $S/copyback/$stamp && tar -cf - -T -" < "$P.paths" | tar -xf - -C "$P" || return 1
  PYTHONPATH=$M python -m pod.hashes verify "$P" "$P.sha256" || return 1
  rm -rf "$D/$stamp" "$D/$stamp.sha256" && mv "$P" "$D/$stamp" && mv "$P.sha256" "$D/$stamp.sha256" || return 1
  rm -f "$P.paths"
  for old in "$D"/2*; do
    case "$old" in "$D/$stamp" | "$D/$stamp.sha256") ;; *) rm -rf "$old" ;; esac
  done
  echo "$stamp" > "$D/LAST-GOOD"
  echo "$(date -u +%T) copy-back $L: every file and hash checked; the last good pull is $D/$stamp"
}

while true; do
  if ! pull; then
    rm -rf "$D"/*.part "$D"/*.part.sha256 "$D"/*.part.paths
    echo "$(date -u +%T) copy-back: CHECK FAILED this period; the last good pull ($(cat "$D/LAST-GOOD" 2>/dev/null || echo none)) stays; tried again at the next period"
  fi
  sleep 1800
done
