#!/bin/sh
# host-side run of the steps of one order: reference and mutants. usage: sh build/all.sh ABC "F1 F2 F3 A1 ..." > log
cd "$(dirname "$0")/.."
o=$1
for s in $2; do
  echo "== $s ($o)"
  DEV=C:/ctt-runs/stage1-pre/proving-job1r/dev-$o node build/dev.mjs $o $s --mut 2>&1 | cut -c1-300
done
echo ALLDONE
