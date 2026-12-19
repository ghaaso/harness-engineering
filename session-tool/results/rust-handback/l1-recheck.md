# l1-recheck hand-back (2026-12-01)

Run: `node run.mjs --level 1 --only C-006,C-011,C-045,FM-09.install`, SESSION_TOOL_WINDOW=background, in C:/rust-work/units/l1-recheck (build 544bf657), targets.json unchanged (l2-fix-layout build and install folder both present). Log: C:/rust-work/logs/l1-recheck.log. Exit: not captured; log line: "PASSED: 4 of 4 automatic checks hold; 0 person checks listed (207 s)".

- C-006: held
- C-011: held (the run printed no frame time and wrote no result file, so no figure to set beside 20.7 ms vs 16.8 ms)
- C-045: held
- FM-09.install: held

Machine not fully quiet: a `lander.mjs run` node process (another unit) was running; no other run.mjs, cargo or session-tool at start. No hook refused anything. No files changed (git shows only the tracked live snapshot.json, not by me).
