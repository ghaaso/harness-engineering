#!/usr/bin/env bash
# Audit 2: lookup as a session would use it. Prints, per query, the count line and the first lines (cut).
cd "$(git rev-parse --show-toplevel)" || exit 1
L="bash library/lookup.sh"
run() { # run <lines to show> <words...>
  local n="$1"; shift
  echo "### $*"
  local t0=$(date +%s%N)
  out=$($L "$@" 2>&1); rc=$?
  local t1=$(date +%s%N)
  echo "rc=$rc ms=$(( (t1 - t0) / 1000000 )) bytes=${#out}"
  printf '%s\n' "$out" | head -n "$n" | cut -c1-210
}
run 4 proof of concept
run 4 unknown fact
run 3 lying
run 4 teaching material
run 4 plateau
run 3 target folders
run 3 rust-work
run 3 Topaz
run 3 license
run 4 glance
run 4 estimate test
run 4 speed-up work itself
run 4 structural patches
run 3 Excel
run 3 docker
run 3 watchdog
run 4 unseen repositories
run 4 push limit
run 3 bilal/build
run 4 fable line
run 4 mac
run 4 drag
run 17 session tool
run 6 kit
run 4 library coverage
run 2 869
run 2 429
run 3 first-page
run 3 first page
run 3 "B+ tree"
run 3 b-tree
run 3 GMODEL
run 3 mb-GMODEL
run 3 fp-B6
run 3 replay
run 3 hook eval
run 4 context tree pipeline
run 4 one model
run 3 weekly meter line
run 3 r58-0015
echo "### -a KIT-DECISION-LAYER"; $L -a KIT-DECISION-LAYER-2026-12-01.md | head -3 | cut -c1-200
echo "### default KIT-DECISION-LAYER"; $L KIT-DECISION-LAYER-2026-12-01.md | head -3 | cut -c1-200
echo "### timing with a stale catalogue (touch -d) and with none"
cat_file=.harness/library-catalogue.tsv
ls -la $cat_file | cut -c1-120; wc -l < $cat_file
touch -d '10 minutes ago' $cat_file; t0=$(date +%s%N); $L hook > /dev/null; t1=$(date +%s%N); echo "stale catalogue: $(( (t1 - t0) / 1000000 )) ms"
t0=$(date +%s%N); $L hook > /dev/null; t1=$(date +%s%N); echo "fresh catalogue: $(( (t1 - t0) / 1000000 )) ms"
echo "### sizes: session tool / kit / hook, default and -n 0"
for w in "session tool" "kit" "hook" "tree"; do a=$($L $w | wc -c); b=$($L -n 0 $w | wc -c); echo "$w: default $a bytes, all $b bytes"; done
