#!/bin/sh
# Host side of the session's commands (piece 2.3b): `ctree.sh file <path>` (one JSON entry in a file; 2.8) or
# `ctree.sh file` (on stdin), `ctree.sh show <id>`,
# `ctree.sh against <id> <because>` (a lens's). Passes them to the resident hook in the daemon container, as bridge.sh
# does for hook events, and prints its answer; the exit code is 0 when it worked, 1 when the entry was not filed or the
# id is not held, 2 when no server answered. Secret-like host variables are passed by name, as in bridge.sh.
D="${CTREE_HOOK_DAEMON:-ctree-hook}"
E=""
for n in $(env | sed -n 's/^\([A-Za-z_][A-Za-z0-9_]*\)=.*/\1/p' \
           | grep -iE 'PASSWORD|PASSWD|PASS|SECRET|TOKEN|API_?KEY|PRIVATE_?KEY|ACCESS_?KEY|CREDENTIAL|DSN'); do
  E="$E -e $n"
done
if [ "$1" = file ] && [ $# -ge 2 ]; then      # 2.8: `file <path>`, the entry in a file the session wrote
  [ -r "$2" ] || { echo "ctree: cannot read the entry file $2"; exit 1; }
  exec <"$2"
  set -- file
fi
exec docker exec -i $E "$D" python -I "$(dirname "$0")/client.py" cmd "$@"
