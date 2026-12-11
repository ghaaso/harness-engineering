#!/bin/zsh
# usage: setup_clone_B.sh <dir>  -- JOBS.md B.5 step 1: mistune at the base, no later history, no remote, in <dir>/mt
export GIT_NO_LAZY_FETCH=1
D=$1; B=bf95c3291731d4c014461b60650e582f3bddd8c9
mkdir -p $D
git init -q -b fixes $D/mt || exit 1
git -C $D/mt -c uploadpack.allowAnySHA1InWant=true fetch -q --no-tags $HOME/ctree-build/trial3/candidates/mistune "${B}:refs/tags/base" || exit 1
git -C $D/mt checkout -q -B fixes base && git -C $D/mt tag -d base >/dev/null
git -C $D/mt rev-parse HEAD; git -C $D/mt status --porcelain | head -3
