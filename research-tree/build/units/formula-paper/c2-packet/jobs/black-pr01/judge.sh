#!/bin/sh
# judge.sh for black-pr01. usage: sh judge.sh <run folder>
# Copies the run folder (without dependency folders), restores the given test files to the end commit's versions, installs,
# runs the tests with a result file, prints FINISHED or NOT FINISHED with the failing tests.
set -e
[ $# -eq 1 ] || { echo "usage: sh judge.sh <run folder>"; exit 2; }
HERE=$(cd "$(dirname "$0")" && pwd); RUN=$(cd "$1" && pwd); W=$(dirname "$RUN"); END=f2ea461e9e9fa5c47bb61fd72d512c748928badc; SRC="$W/src-black"
J="$RUN-judge-$(date -u +%Y%m%dT%H%M%SZ)"; mkdir -p "$J"
(cd "$RUN" && tar --exclude=./node_modules --exclude='./*/node_modules' --exclude=./.venv --exclude=__pycache__ -cf - .) | tar -x -C "$J"
cd "$J"
if [ -s "$HERE/given.txt" ]; then git -C "$SRC" archive "$END" $(cat "$HERE/given.txt") | tar -x -C "$J"; fi
python -m pip install -r test_requirements.txt && python -m pip install -e ".[d]"
OUT="$J/result.xml"; set +e
PYTHONPATH=src python -m pytest tests --run-optional no_python2 --junitxml="$OUT"
set -e
parse() { python -I -c 'import sys,xml.etree.ElementTree as E;f=[]
for t in E.parse(sys.argv[1]).iter("testcase"):
    if t.find("failure") is not None or t.find("error") is not None: f.append(t.get("classname","")+"::"+t.get("name",""))
print("\n".join(sorted(f)))' "$1"; }
if [ ! -f "$OUT" ]; then echo "NOT FINISHED: the test command produced no result file"; exit 1; fi
parse "$OUT" | grep -vxF -f "$HERE/known-failing.txt" - > "$J/failing.txt" || true
if [ -s "$J/failing.txt" ]; then echo "NOT FINISHED"; cat "$J/failing.txt"; exit 1; else echo FINISHED; fi
