#!/bin/sh
# prepare.sh for hono-w1-3. usage: sh prepare.sh <work folder> <run name>
# Clones https://github.com/honojs/hono whole into <work folder>/src-hono if absent, makes <work folder>/<run name> from the base
# commit's tree (a fresh git history of two commits), lays the given test files over it, installs, writes <run name>.request-final.md.
# For a check without network: C2_REPO_URL=<local clone> C2_SKIP_INSTALL=1 sh prepare.sh ...
set -e
[ $# -eq 2 ] || { echo "usage: sh prepare.sh <work folder> <run name>"; exit 2; }
HERE=$(cd "$(dirname "$0")" && pwd); W="$1"; RUN="$2"; BASE=00adeb7bcb90761ab567b8b0cfd464e278eebdd5; END=9da10ac44ba01b1c9f058a9deae6c94f56bbaf12
URL="${C2_REPO_URL:-https://github.com/honojs/hono.git}"; mkdir -p "$W"; W=$(cd "$W" && pwd); SRC="$W/src-hono"; D="$W/$RUN"
[ -d "$SRC/.git" ] || git clone "$URL" "$SRC"
git -C "$SRC" cat-file -e "$END^{commit}" 2>/dev/null || git -C "$SRC" fetch origin
[ ! -e "$D" ] || { echo "$D exists"; exit 1; }
mkdir -p "$D"; git -C "$SRC" archive "$BASE" | tar -x -C "$D"
cd "$D"; git init -q; git config user.name c2; git config user.email c2@example.invalid; git add -A; git commit -q -m base
while read -r p; do [ -n "$p" ] && rm -f "$p"; done < "$HERE/removed.txt"
if [ -s "$HERE/given.txt" ]; then git -C "$SRC" archive "$END" $(cat "$HERE/given.txt") | tar -x -C "$D"; fi
git add -A; git commit -q --allow-empty -m "tests given"
[ -n "$C2_SKIP_INSTALL" ] || { yarn install --frozen-lockfile; }
{ cat "$HERE/REQUEST.md"; printf '\nTests that fail on the authors'"'"' own version too (they need not pass):\n'; [ -f "$HERE/known-failing.txt" ] && cat "$HERE/known-failing.txt"; } > "$W/$RUN.request-final.md"
echo "prepared $D (request: $W/$RUN.request-final.md)"
