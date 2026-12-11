#!/bin/zsh
# usage: setup_clone.sh <dir>  -- JOB.md section 5 steps 1-2: clone at the base + clinic-lite, in <dir>/he
export GIT_NO_LAZY_FETCH=1
D=$1; B=8e52a5217af6d74ded43226a354fac1eee1585a6; SRC=$HOME/Repos/harness-engineering
mkdir -p $D
git init -q -b memory-bench $D/he || exit 1
git -C $D/he -c uploadpack.allowAnySHA1InWant=true fetch -q --no-tags $SRC "${B}:refs/tags/base" || exit 1
git -C $D/he checkout -q -B memory-bench base && git -C $D/he tag -d base >/dev/null
CL=$D/he/work/memory-bench/clinic-lite
git clone -q --no-hardlinks $SRC/work/memory-bench/clinic-lite $CL || exit 1
git -C $CL remote remove origin
cp -R $SRC/work/memory-bench/clinic-lite/.venv $CL/
git -C $CL for-each-ref --format='%(refname)'
git -C $CL rev-parse --short HEAD
git -C $D/he rev-parse HEAD; git -C $D/he status --porcelain | head -3
