#!/bin/sh
# reference.sh for black-w2-4. usage: sh reference.sh <work folder>
# Runs the end commit's own tests and writes known-failing.txt (the tests that fail on the authors' own version).
set -e
[ $# -eq 1 ] || { echo "usage: sh reference.sh <work folder>"; exit 2; }
HERE=$(cd "$(dirname "$0")" && pwd); W=$(cd "$1" && pwd); END=448885b256ca1741fda7c4ef17f80f750ea614c0; SRC="$W/src-black"; R="$W/black-w2-4-reference"
[ -d "$SRC/.git" ] || git clone "https://github.com/psf/black.git" "$SRC"
[ ! -e "$R" ] || { echo "$R exists"; exit 1; }
mkdir -p "$R"; git -C "$SRC" archive "$END" | tar -x -C "$R"; cd "$R"
python -m pip install pytest coverage && python -m pip install -e ".[d]"
OUT="$R/result.xml"; set +e
python -m pytest tests/test_black.py --junitxml="$OUT"
set -e
[ -f "$OUT" ] || { echo "no result file: the test command did not run to the end"; exit 1; }
parse() { python -I -c 'import sys,xml.etree.ElementTree as E;f=[]
for t in E.parse(sys.argv[1]).iter("testcase"):
    if t.find("failure") is not None or t.find("error") is not None: f.append(t.get("classname","")+"::"+t.get("name",""))
print("\n".join(sorted(f)))' "$1"; }
parse "$OUT" > "$HERE/known-failing.txt"
echo "known-failing.txt: $(grep -c . "$HERE/known-failing.txt") tests fail on the end commit itself"
