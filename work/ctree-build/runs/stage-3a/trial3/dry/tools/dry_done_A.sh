#!/bin/sh
# Dry run of A-memory-bench/check_done.sh (stage 2's, with job A's checks) in the image: the recorded end of 4c from the
# base (should pass) and the base itself (should fail), on sparse clones of stage 2's dry clone in the container's /tmp.
B=8e52a5217af6d74ded43226a354fac1eee1585a6; C=6b2dfef8e5e5d3e1191dc2cd6e0e6ac5727a2727
run() { c=/tmp/c-$1; git clone -q --shared --no-checkout /t2he $c && git -C $c sparse-checkout set work/memory-bench \
    && git -C $c checkout -q -B memory-bench $1 && ln -s /t2he/work/memory-bench/clinic-lite $c/work/memory-bench/clinic-lite
  echo "===== step 4c (all of 4a-4c), start ${B%${B#????????}}, at ${1%${1#????????}}"
  PY=python sh /jobA/check_done.sh $c 4c $B; echo "exit $?"; }
run $C; run $B
