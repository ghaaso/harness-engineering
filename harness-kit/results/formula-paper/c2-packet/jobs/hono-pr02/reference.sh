#!/bin/sh
# reference.sh for hono-pr02. usage: sh reference.sh <work folder>
# Runs the end commit's own tests and writes known-failing.txt (the tests that fail on the authors' own version).
set -e
[ $# -eq 1 ] || { echo "usage: sh reference.sh <work folder>"; exit 2; }
HERE=$(cd "$(dirname "$0")" && pwd); W=$(cd "$1" && pwd); END=b877827fccde0be4ee78457ae8b65db2436139f9; SRC="$W/src-hono"; R="$W/hono-pr02-reference"
[ -d "$SRC/.git" ] || git clone "https://github.com/honojs/hono.git" "$SRC"
[ ! -e "$R" ] || { echo "$R exists"; exit 1; }
mkdir -p "$R"; git -C "$SRC" archive "$END" | tar -x -C "$R"; cd "$R"
pnpm install --frozen-lockfile
OUT="$R/result.json"; set +e
pnpm run test --reporter=json --outputFile="$OUT"
set -e
[ -f "$OUT" ] || { echo "no result file: the test command did not run to the end"; exit 1; }
parse() { node -e 'const r=JSON.parse(require("fs").readFileSync(process.argv[1],"utf8"));const f=[];for(const s of r.testResults){const a=s.assertionResults||[];for(const t of a)if(t.status==="failed")f.push(s.name.replace(/\\/g,"/").replace(/^.*\/(src|packages|adapters|runtime-tests)\//,"$1/")+" :: "+t.fullName);if(s.status==="failed"&&!a.some(t=>t.status==="failed"))f.push(s.name.replace(/\\/g,"/")+" :: SUITE FAILED TO RUN");}console.log(f.sort().join("\n"))' "$1"; }
parse "$OUT" > "$HERE/known-failing.txt"
echo "known-failing.txt: $(grep -c . "$HERE/known-failing.txt") tests fail on the end commit itself"
