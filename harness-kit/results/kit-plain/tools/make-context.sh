#!/bin/sh
# make-context.sh <job> <context folder>: the build context of the job's image from the local clone (no network):
# the Dockerfile and, from the end commit, only the files the install needs. The context goes under $RUNS/images,
# outside every repository, and is deleted after the build. Written 11 Dec 2026; not yet run.
set -e
. "$(dirname "$0")/common.sh"
job_vars "$1"; C="$2"; mkdir -p "$C"; cp "$KP/images/$1/"* "$C/"
case "$1" in
  hono-w1-3) for f in package.json yarn.lock; do git -C "$CODEBASES/$CB" show "$END:$f" > "$C/$f"; done ;;
  core-w2-4) mkdir -p "$C/ctx"; for f in package.json yarn.lock; do git -C "$CODEBASES/$CB" show "$END:$f" > "$C/ctx/$f"; done
             for p in $(git -C "$CODEBASES/$CB" ls-tree --name-only "$END" packages/); do
               if git -C "$CODEBASES/$CB" cat-file -e "$END:$p/package.json" 2>/dev/null; then mkdir -p "$C/ctx/$p"; git -C "$CODEBASES/$CB" show "$END:$p/package.json" > "$C/ctx/$p/package.json"; fi
             done ;;
  black-w2-4) : ;;
esac
echo "context $C ready for: docker build -t $IMG $C"
