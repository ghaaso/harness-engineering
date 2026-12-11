#!/bin/sh
# reference.sh for hono-w1-3. usage: sh reference.sh <work folder>
# Runs the end commit's own tests and writes known-failing.txt (the tests that fail on the authors' own version).
set -e
[ $# -eq 1 ] || { echo "usage: sh reference.sh <work folder>"; exit 2; }
HERE=$(cd "$(dirname "$0")" && pwd); W=$(cd "$1" && pwd); END=9da10ac44ba01b1c9f058a9deae6c94f56bbaf12; SRC="$W/src-hono"; R="$W/hono-w1-3-reference"
[ -d "$SRC/.git" ] || git clone "https://github.com/honojs/hono.git" "$SRC"
[ ! -e "$R" ] || { echo "$R exists"; exit 1; }
mkdir -p "$R"; git -C "$SRC" archive "$END" | tar -x -C "$R"; cd "$R"
yarn install --frozen-lockfile
OUT="$R/result.json"; set +e
npx jest --json --outputFile="$OUT"
set -e
[ -f "$OUT" ] || { echo "no result file: the test command did not run to the end"; exit 1; }
parse() { node -e 'const r=JSON.parse(require("fs").readFileSync(process.argv[1],"utf8"));const f=[];for(const s of r.testResults){const a=s.assertionResults||[];for(const t of a)if(t.status==="failed")f.push(s.name.replace(/\\/g,"/").replace(/^.*\/(src|test|packages)\//,"$1/")+" :: "+t.fullName);if(s.status==="failed"&&!a.some(t=>t.status==="failed"))f.push(s.name.replace(/\\/g,"/").replace(/^.*\/(src|test|packages)\//,"$1/")+" :: SUITE FAILED TO RUN");}console.log(f.sort().join("\n"))' "$1"; }
parse "$OUT" > "$HERE/known-failing.txt"
echo "known-failing.txt: $(grep -c . "$HERE/known-failing.txt") tests fail on the end commit itself"
