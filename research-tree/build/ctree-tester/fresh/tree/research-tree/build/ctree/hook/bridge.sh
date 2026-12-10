#!/bin/sh
# Host side of the hook (piece 1.2): passes the hook's JSON on stdin to the daemon container and prints its reply.
# The daemon is a long-lived ctree-counts:1 container with the network off whose main process is the resident hook
# (hook.server; NOTES-1.2.md, "The daemon"); client.py, run in it, hands the event over on the server's socket.
# Host variables whose names look like secrets are passed by name (docker exec -e NAME: the value never appears on
# a command line) so the scrubber inside knows them. Fails open: no daemon, no output, exit 0.
D="${CTREE_HOOK_DAEMON:-ctree-hook}"
E=""
for n in $(env | sed -n 's/^\([A-Za-z_][A-Za-z0-9_]*\)=.*/\1/p' \
           | grep -iE 'PASSWORD|PASSWD|PASS|SECRET|TOKEN|API_?KEY|PRIVATE_?KEY|ACCESS_?KEY|CREDENTIAL|DSN'); do
  E="$E -e $n"
done
exec 2>>"${CTREE_HOOK_ERR:-/dev/null}"
docker exec -i $E "$D" python -I "$(dirname "$0")/client.py" || true
