#!/bin/sh
# In ctree-counts:1, network off. /repo = mistune clone (ro). For each place commit c (parent p): the test files c
# adds or changes, run on p's code (expected: some fail) and on c's code (expected: all pass).
set -u
W=$(mktemp -d)
for c in "$@"; do
  p=$(git -C /repo rev-parse "$c^"); A=$W/$c-a; B=$W/$c-b; mkdir -p $A $B
  git -C /repo archive "$p" | tar -x -C $A; git -C /repo archive "$c" | tar -x -C $B
  T=$(git -C /repo diff --name-only "$p" "$c" -- tests | tr '\n' ' ')
  for f in $T; do mkdir -p "$A/$(dirname $f)"; cp "$B/$f" "$A/$f"; done
  PY=$(for f in $T; do case $f in *.py) echo $f;; esac; done | tr '\n' ' ')
  [ -z "$PY" ] && PY=tests
  echo "== $c tests: $T"
  echo "-- at parent with these tests:"; (cd $A && timeout 60 python -m pytest -q -p no:cacheprovider -rf $PY 2>&1 | grep -E '^(FAILED|ERROR)|passed|failed|error' | sed 's/ - .*//' | tail -40; echo "exit-parent-done")
  echo "-- at the commit:"; (cd $B && timeout 60 python -m pytest -q -p no:cacheprovider $PY 2>&1 | tail -1)
done
