#!/bin/sh
# judge.sh for hono-pr02. usage: sh judge.sh <run folder>
# Copies the run folder (without dependency folders), restores the given test files to the end commit's versions, installs,
# runs the tests with a result file, prints FINISHED or NOT FINISHED with the failing tests.
set -e
[ $# -eq 1 ] || { echo "usage: sh judge.sh <run folder>"; exit 2; }
HERE=$(cd "$(dirname "$0")" && pwd); RUN=$(cd "$1" && pwd); W=$(dirname "$RUN"); END=b877827fccde0be4ee78457ae8b65db2436139f9; SRC="$W/src-hono"
J="$RUN-judge-$(date -u +%Y%m%dT%H%M%SZ)"; mkdir -p "$J"
(cd "$RUN" && tar --exclude=./node_modules --exclude='./*/node_modules' --exclude=./.venv --exclude=__pycache__ -cf - .) | tar -x -C "$J"
cd "$J"
if [ -s "$HERE/given.txt" ]; then git -C "$SRC" archive "$END" $(cat "$HERE/given.txt") | tar -x -C "$J"; fi
pnpm install --frozen-lockfile
OUT="$J/result.json"; set +e
pnpm run test --reporter=json --outputFile="$OUT"
set -e
parse() { node -e 'const r=JSON.parse(require("fs").readFileSync(process.argv[1],"utf8"));const f=[];for(const s of r.testResults){const a=s.assertionResults||[];for(const t of a)if(t.status==="failed")f.push(s.name.replace(/\\/g,"/").replace(/^.*\/(src|packages|adapters|runtime-tests)\//,"$1/")+" :: "+t.fullName);if(s.status==="failed"&&!a.some(t=>t.status==="failed"))f.push(s.name.replace(/\\/g,"/")+" :: SUITE FAILED TO RUN");}console.log(f.sort().join("\n"))' "$1"; }
if [ ! -f "$OUT" ]; then echo "NOT FINISHED: the test command produced no result file"; exit 1; fi
parse "$OUT" | grep -vxF -f "$HERE/known-failing.txt" - > "$J/failing.txt" || true
if [ -s "$J/failing.txt" ]; then echo "NOT FINISHED"; cat "$J/failing.txt"; exit 1; else echo FINISHED; fi
