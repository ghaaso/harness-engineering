#!/bin/sh
# common.sh: the job table and the folders, sourced by the other scripts. Written 11 Dec 2026, not yet run.
KP=/c/Users/User/Documents/projects/harness-engineering/research-tree/build/units/kit-plain
PACKET="$KP/../formula-paper/c2-packet"                     # the first packet, used as it stands
CODEBASES=/c/Users/User/Documents/projects/kit-sandbox-codebases
RUNS=/c/Users/User/Documents/projects/research-runs/kit-plain-pace   # outside every repository
job_vars() {
  case "$1" in
    hono-w1-3)  CB=hono;  END=9da10ac44ba01b1c9f058a9deae6c94f56bbaf12; IMG=kitplain-hono:1;  LANG_=js ;;
    core-w2-4)  CB=core;  END=98e79943d2e3043f9880e59218189b8a25d94ccf; IMG=kitplain-core:1;  LANG_=js ;;
    black-w2-4) CB=black; END=448885b256ca1741fda7c4ef17f80f750ea614c0; IMG=kitplain-black:1; LANG_=py ;;
    *) echo "unknown job $1" >&2; exit 2 ;;
  esac
  JOBDIR="$PACKET/jobs/$1"; JOB_="$1"
}
# the test command run inside the container in /t; prints the failing tests, one a line, or NO RESULT FILE
container_tests() {
  # fix of 11 Dec (session 17fa27e1): Hono's tests load dist/index.js (miniflare), so the end commit's CI order is kept:
  # build, then test. A failed build leaves the suites failing, as in its CI. Build output goes to stderr's tail.
  PRE=''; [ "$JOB_" = hono-w1-3 ] && PRE='yarn build >/tmp/build.txt 2>&1 || { echo "BUILD FAILED" >&2; tail -20 /tmp/build.txt >&2; }; '
  if [ "$LANG_" = js ]; then
    echo "$PRE"'node_modules/.bin/jest --json --outputFile=/tmp/result.json >/tmp/out.txt 2>&1; if [ -f /tmp/result.json ]; then node /kp/parse-jest.js /tmp/result.json; else echo "NO RESULT FILE"; tail -40 /tmp/out.txt >&2; fi'
  else
    echo 'python -m pytest tests/test_black.py -p no:cacheprovider --junitxml=/tmp/result.xml >/tmp/out.txt 2>&1; if [ -f /tmp/result.xml ]; then python -I /kp/parse-junit.py /tmp/result.xml; else echo "NO RESULT FILE"; tail -40 /tmp/out.txt >&2; fi'
  fi
}
# copy a folder into /t inside the job's image with the network off, link the installed packages, run a command
in_image() {  # in_image <folder> '<command>'
  DIRW=$(cd "$1" && (pwd -W 2>/dev/null || pwd)); KPW=$(cd "$RUNS/tools" && (pwd -W 2>/dev/null || pwd))
  MSYS_NO_PATHCONV=1 docker run --rm --network none -v "$DIRW:/src:ro" -v "$KPW:/kp:ro" "$IMG" sh -c '
mkdir -p /t && cd /src && tar --exclude=./node_modules --exclude="./*/node_modules" --exclude="./*/*/node_modules" --exclude=./.venv --exclude=__pycache__ --exclude=./.git -cf - . | tar -xf - -C /t
[ -d /work/node_modules ] && [ ! -e /t/node_modules ] && ln -s /work/node_modules /t/node_modules
cd /t && '"$2"
}
