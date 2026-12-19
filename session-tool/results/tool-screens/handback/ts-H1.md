# ts-H1 hand-back (2026-12-08)

Done, not landed. Commit b34fe0dc on u/ts-H1: one line changed, crates-allow.txt 7af594f6... to 522f83d3... (sha256 of raw bytes, as FM-02.hash computes it; tt2-0004). FM-02.hash: FAIL before (1 protected file changed, crates-allow.txt), PASS after; git diff one line.

Landing failed (09:52 UTC, merge undone): the lander ran the row's `tests` text as a bash command ("syntax error near unexpected token `('"). Fault in ts-H1.json, not the change: the row's test needs a command, e.g. `node docs/program/monitor/round9/migration/checks/run.mjs --only FM-02.hash`; then write _ready/ts-H1 again.

Tokens 0.39 M of 2.5 M.
