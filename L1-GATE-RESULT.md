# L1-GATE-RESULT (l1-gate-4)

Command: node run.mjs --level 1 --lanes 4 (SESSION_TOOL_WINDOW=background, offline, build folder C:/rust-work/target-l1-gate-4). Exit 1: FAILED, 75 of 102 automatic checks hold, 27 fail, 5 person checks listed (2761 s). Phase P 1554 s. Lane 1 was free throughout, so no --only re-run. No check body, floor or baseline changed.

## Against l1-gate-3 (68 of 102 held, 34 failed)
- Now hold (were failing): C-001, C-002, C-003, C-010, C-012, C-017, C-018, C-024, C-025, C-029, FM-22.grep (no more 900 s page-run timeout; C-027 still fails at 1071 px vs 1004).
- Newly failing: C-006 and C-011 (Now at 10x slowest frame 20.7/20.8 ms vs today 16.8 ms, same run); C-045 and FM-09.install (did not run: no installed folder C:/rust-work/install-test-l1-gate-4, targets.json build.installedDir).
- Same failures: C-004, C-013, C-021, C-027, C-033, C-034, C-042, C-043, C-047, C-048, C-049, FM-02.allow, FM-03.grep, FM-05/06/07/27, FM-09.grep, FM-09.nonode, FM-14.load, FM-16.allow, FM-25.grep, FM-26.size.

## All failed checks (first line each)
- C-004 floor 0 overlaps in 3 sweeps; slowest frame and frames over 34 ms no worse than today in the same run (r57-0083) found 2 of 3 as wanted, 0 page errors (WRONG frames, History played back at 60x, Hooks, panel open | hook rows 3 | clock 10:36 | samples 24 labels seen 13 most at once 3 | overlaps {"M6 let through over h:hook
- C-006 floor at 1870: no slower frame, no more over 34 ms or missed refreshes than today in the same run (r57-0083); 800 x 600: 0 over 34 ms found Now at 10x: slowest 20.7 ms, over 34 ms 0, missed refreshes 0 (median of 3); today 16.8, 0, 0 (worst of 3): worse in slowest; History at 60x: slowest 20.8 ms, over 34 ms 0, missed re
- C-011 floor the frame floor of C-006 with a pane open (against today in the same run, r57-0083) found panel open, Now at 10x: slowest 20.8 ms, over 34 ms 0, missed refreshes 0 (median of 3); today 16.8, 0, 0 (worst of 3): worse in slowest
- C-013 floor a to e as stated found did not run (no answer to Runtime.evaluate)
- C-021 floor the build's set contains the baseline's set found 3 things of today not on show (v2 BR1 | 1870x1050: hp:ae4b26; v2 BR1 | 1870x1050 | panel: hp:a0a112; v2 BR1 | 1870x1050 | panel: p:tool:agent) in 68 states
- C-027 floor page height <= the baseline found 1071 px (today 1004)
- C-033 floor every link pair and read/write of today's files is in the build's found 201 of today's link or read/write facts missing
- C-034 floor 0 page errors; the fixture day on the page; empty fixture draws no session found did not run (no after fixture: made from real files once a day after 24 Nov has passed (CHECKS.md 2.5; config.json "after" or --fixture-after <dir>))
- C-042 floor a new helper shows within 40 s found nothing changed on the picture within 60 s
- C-043 floor median of five starts <= the slowest of five of today in the same run (r57-0083) found did not run (no answer to Page.navigate)
- C-045 floor at most 94,709,377 bytes; a pane page at most 500,000 found did not run (not built: no installed folder (targets.json build.installedDir))
- C-047 floor 0 hits for identifiers and paths; no source files given but one relay mod to 127.0.0.1 with the mod calls only (owner: r57-0086) found did not run (not built: no installed folder (targets.json build.installedDir))
- C-048 floor one command installs and starts, no node or python found did not run (not installed: Windows Sandbox (switching it on is an install: his word first, CHECKS.md F-10))
- C-049 floor the sample project shows two sessions and two hooks found did not run (not installed: Windows Sandbox (switching it on is an install: his word first, CHECKS.md F-10))
- FM-02.allow floor passes as FAILURE-MODES.md writes it found 17 added lines
- FM-03.grep floor passes as FAILURE-MODES.md writes it found 13 added lines
- FM-05.refuse floor passes as FAILURE-MODES.md writes it found did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
- FM-06.loop floor passes as FAILURE-MODES.md writes it found did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
- FM-07.class floor passes as FAILURE-MODES.md writes it found did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
- FM-09.grep floor passes as FAILURE-MODES.md writes it found 276 (crates/hooks/src/hooks/count_gate.rs:1, crates/hooks/src/hooks/count_gate.rs:5, crates/hooks/src/hooks/count_gate.rs:178, ...) matches
- FM-09.nonode floor passes as FAILURE-MODES.md writes it found behaviour fails, the reader exits 0 without node on the PATH
- FM-09.install floor passes as FAILURE-MODES.md writes it found did not run (not built: no installed folder (targets.json build.installedDir))
- FM-14.load floor passes as FAILURE-MODES.md writes it found did not run (no baseline: C-041 has no value in C:\rust-work\units\l1-gate-4\docs\program\monitor\round9\migration\checks\baseline.json (run --baseline on today's tool first, CHECKS.md 2.6))
- FM-16.allow floor passes as FAILURE-MODES.md writes it found 1 unlisted (wasm-bindgen); build exit 0
- FM-25.grep floor passes as FAILURE-MODES.md writes it found 5 added lines
- FM-26.size floor passes as FAILURE-MODES.md writes it found session-tool.exe 12744192 (4211325 gzip), picture_bg.wasm 1160167 (429713 gzip); the page 1509941 bytes
- FM-27.count floor passes as FAILURE-MODES.md writes it found did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)

## Left uncommitted
budgets.json, runs/, shots/, work/ changed by the run.
