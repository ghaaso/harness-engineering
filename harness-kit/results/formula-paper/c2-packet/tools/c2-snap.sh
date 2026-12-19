#!/bin/sh
# c2-snap.sh <run folder> <log folder>
# Every 60 s, until <log folder>/STOP exists (or the script is killed), records the run folder's
# working tree as a commit on refs/c2/snap, without touching the session's index or files.
# On stop: one last snapshot, then a bundle of the snapshots in <log folder>/snapshots.bundle.
# The log folder must be outside the run folder.
set -u
RUN=${1:?usage: c2-snap.sh <run folder> <log folder>}
LOG=${2:?usage: c2-snap.sh <run folder> <log folder>}
mkdir -p "$LOG"
LOG=$(cd "$LOG" && pwd)
RUN=$(cd "$RUN" && pwd)
case "$LOG/" in "$RUN"/*) echo "log folder must be outside the run folder" >&2; exit 1;; esac
rm -f "$LOG/STOP"
export GIT_INDEX_FILE="$LOG/snap.index"
BASE=$(git -C "$RUN" rev-parse HEAD) || exit 1      # the "tests given" commit
PREV=$BASE
LASTTREE=$(git -C "$RUN" rev-parse "$BASE^{tree}")
echo "$BASE" > "$LOG/base-commit.txt"

snap() {
  git -C "$RUN" add -A >/dev/null 2>&1
  T=$(git -C "$RUN" write-tree) || return 0
  if [ "$T" != "$LASTTREE" ]; then
    NOW=$(date -u +%Y-%m-%dT%H:%M:%SZ)
    C=$(printf '%s\n' "$NOW" | git -C "$RUN" -c user.name=c2-snap -c user.email=c2-snap@localhost commit-tree "$T" -p "$PREV") || return 0
    git -C "$RUN" update-ref refs/c2/snap "$C"
    echo "$NOW $C $T" >> "$LOG/snapshots.log"
    PREV=$C
    LASTTREE=$T
  fi
}
finish() {
  snap
  if git -C "$RUN" rev-parse -q --verify refs/c2/snap >/dev/null; then
    git -C "$RUN" bundle create "$LOG/snapshots.bundle" refs/c2/snap "^$BASE" >/dev/null 2>&1
  fi
  exit 0
}
trap finish TERM INT
while [ ! -f "$LOG/STOP" ]; do
  snap
  i=0
  while [ $i -lt 60 ] && [ ! -f "$LOG/STOP" ]; do sleep 1; i=$((i+1)); done
done
finish
# DONE
