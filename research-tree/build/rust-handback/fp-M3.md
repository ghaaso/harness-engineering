# fp-M3: hand-back
Cause confirmed: part 2 of the fix group reads `getElementById("l2").textContent`; the build has no #l2/#l3 (R-002 as approved), so it threw, stopping the run. A second cause sits in a file not mine: behaviour.mjs line 45 copies tool/src/shoot.mjs (today's) over checks/work/src/shoot.mjs before every run, so my file never runs.
Changed (commit 3a91497e): part 2 retired with its reason, citing fp1-0011; parts 1 and 3 each run in a guard, so a throw prints a WRONG line and the run goes on. Steps unchanged (git diff -w). Not in protected.sha256.
Tests: node --check passes. Committed driver against the build's server.exe (target-l2-gate-3, port 7493): part 1 11/11, walks 10/10, sweeps 3/3, 0 page errors, no stop.
run.mjs --only C-001,C-003,C-004,C-024: all four FAIL, "did not run", same TypeError (the copy overwrote the repair).
Open: behaviour.mjs:45 must run the checks' own driver. session-tool.exe is single-instance; targets point at server.exe, uncommitted.
Tokens 4.2 M.
