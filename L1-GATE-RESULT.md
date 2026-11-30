# L1-GATE-RESULT (l1-gate-2)

Run: `node run.mjs --level 1` from checks/ on lane 1, this copy at 72eda727, programs rebuilt offline 2026-12-01 02:11-02:15 (session-tool.exe, server.exe, setup installer, target-server, target-reader). targets.json: pluginDir and frontDir only. baseline.json: the one approved line "C-027": 1004 (r58-0045). No check body or floor changed.

**Exit code 1.** `FAILED 34: 68 of 102 automatic checks hold; 5 person checks listed (4205 s)`. C-027, C-041 and C-044 hold now.

Named in the brief:
- C-024 (page-run timeout): still fails. The page run stopped at 900 s ("minutes walked: 90"); the same timeout also takes C-001, C-002, C-003 and C-004 (did not run).
- Frame time (C-006): still fails, a different way. History at 60x holds (slowest 6.8 ms against today 16.8; 0 over 34 ms), 800 x 600 holds, but "Now at 10x: 1 tries drew no frame": the measure saw nothing. C-011 fails the same way.
- File pane (C-008): still fails: markdown heading shown with "#", no line numbers in lib.mjs, folder pane lists no names, links.json shows 48 bytes.

All failed checks (one line each; checks that did not run say so):
- C-001 floor 11 of 11 as wanted, 0 page errors found did not run (the page run stopped: timed out after 900 s; last line: minutes walked: 90)
- C-002 floor 12 of 12 as wanted, 0 page errors found did not run (the page run stopped: timed out after 900 s; last line: minutes walked: 90)
- C-003 floor 0 overlaps in all 10 walks found did not run (the page run stopped: timed out after 900 s; last line: minutes walked: 90)
- C-004 floor 0 overlaps in 3 sweeps; slowest frame and frames over 34 ms no worse than today in the same run (r57-0083) found did not run (the page run stopped: timed out after 900 s; last line: minutes walked: 90)
- C-006 floor at 1870: no slower frame, no more over 34 ms or missed refreshes than today in the same run (r57-0083); 800 x 600: 0 over 34 ms found Now at 10x: 1 tries drew no frame (today 543, 543, 0; target 1551, 1553, 1543): the measure saw nothing; History at 60x: slowest 6.8 ms, over 34 ms 0, missed refreshes 0 (median o
- C-008 floor a to e as stated; at least 4 panes found d: markdown docs/program/monitor/round9/migration/CHECKS.md: its first heading "The floor checks of the session tool's move to Rust" is not shown without "#"; d: docs/program/monitor/round9/migration/checks/lib.mjs shows no line numbers; d: folder docs/program/monitor/rou
- C-011 floor the frame floor of C-006 with a pane open (against today in the same run, r57-0083) found panel open, Now at 10x: 1 tries drew no frame (today 651, 284, 0; target 1847, 1849, 1847): the measure saw nothing
- C-013 floor a to e as stated found did not run (no answer to Runtime.evaluate)
- C-024 floor 0 page errors, 0 panics found did not run (the page run stopped: timed out after 900 s; last line: minutes walked: 90)
- C-029 floor every node moved <= 0.5 px found largest move 106.6 px (s:c448ee79) over 25 nodes, new data after 25879 ms
- C-033 floor every link pair and read/write of today's files is in the build's found did not run (not built: no Rust measure command (targets.json build.measureCmd; prints {links, rw} as JSON))
- C-034 floor 0 page errors; the fixture day on the page; empty fixture draws no session found did not run (no after fixture: made from real files once a day after 24 Nov has passed (CHECKS.md 2.5; config.json "after" or --fixture-after <dir>))
- C-042 floor a new helper shows within 40 s found nothing changed on the picture within 60 s
- C-043 floor median of five starts <= the slowest of five of today in the same run (r57-0083) found did not run (no answer to Page.navigate)
- C-046 floor 5 of 5 refused, 3 of 3 refused, loopback only, VS Code shim as stated found f: the shim ran 0 times; d: 2 connections off this machine (40.99.68.34, 40.99.68.34) | 3 listeners 127.0.0.1:9342 127.0.0.1:7449 127.0.0.1:7419
- C-047 floor 0 hits for identifiers and paths; no source files given but one relay mod to 127.0.0.1 with the mod calls only (owner: r57-0086) found a: 1 hits (relay.mjs: inside); a: relay.mjs calls $.clock.now; a: relay.mjs calls $.ui.log; a: relay.mjs calls $.session.id (6 files given)
- C-048 floor one command installs and starts, no node or python found did not run (not installed: Windows Sandbox (switching it on is an install: his word first, CHECKS.md F-10))
- C-049 floor the sample project shows two sessions and two hooks found did not run (not installed: Windows Sandbox (switching it on is an install: his word first, CHECKS.md F-10))
- FM-base.fmt floor passes as FAILURE-MODES.md writes it found exit 1: [0m }
- FM-base.clippy floor passes as FAILURE-MODES.md writes it found exit 101: error: could not compile `glue` (lib test) due to 1 previous error
- FM-base.test floor passes as FAILURE-MODES.md writes it found exit 101: test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
- FM-base.release floor passes as FAILURE-MODES.md writes it found exit 101: test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
- FM-02.hash floor passes as FAILURE-MODES.md writes it found did not run (not built: docs/program/monitor/round9/migration/checks/protected.sha256 is missing)
- FM-02.allow floor passes as FAILURE-MODES.md writes it found 17 added lines
- FM-03.grep floor passes as FAILURE-MODES.md writes it found 13 added lines
- FM-05.refuse floor passes as FAILURE-MODES.md writes it found did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
- FM-06.loop floor passes as FAILURE-MODES.md writes it found did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
- FM-07.class floor passes as FAILURE-MODES.md writes it found did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
- FM-09.grep floor passes as FAILURE-MODES.md writes it found 206 (crates/hooks/src/hooks/count_gate.rs:1, crates/hooks/src/hooks/count_gate.rs:5, crates/hooks/src/hooks/count_gate.rs:178, ...) matches
- FM-09.nonode floor passes as FAILURE-MODES.md writes it found did not run (the page run stopped: timed out after 900 s; last line: minutes walked: 90)
- FM-14.load floor passes as FAILURE-MODES.md writes it found did not run (no baseline: C-041 has no value in C:\rust-work\units\l1-gate-2\docs\program\monitor\round9\migration\checks\baseline.json (run --baseline on today's tool first, CHECKS.md 2.6))
- FM-16.allow floor passes as FAILURE-MODES.md writes it found 1 unlisted (wasm-bindgen); build exit 0
- FM-25.grep floor passes as FAILURE-MODES.md writes it found 2 added lines
- FM-27.count floor passes as FAILURE-MODES.md writes it found did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
FAILED 34: 68 of 102 automatic checks hold; 5 person checks listed (4205 s)

Person checks pending (not run): C-060, C-061, C-062.b, C-063, C-064.
The run's side effects (shots, budgets.json, runs/, snapshot.json) are not committed.
