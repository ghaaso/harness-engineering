#!/bin/sh
# dev.sh <dir> <step...>: a work copy of start/ with the references of the given steps applied in turn (scratch use)
J="$(cd "$(dirname "$0")/.." && pwd)"; D="$1"; shift
rm -rf "$D"; mkdir -p "$D"; cp -r "$J/start/." "$D/"; cd "$D"
git init -q; git config core.autocrlf false; git add -A; git -c user.name=d -c user.email=d@x commit -q -m start
for s in "$@"; do node "$J/reference/apply.mjs" "$D" "$s" >/dev/null || echo "apply $s failed"; done
