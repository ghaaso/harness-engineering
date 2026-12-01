# L3-GATE-RESULT (l3-gate-3)
Command: `node run.mjs --level 3` (no --lanes) in migration/checks, build at 978f7436, hookBin = C:/rust-work/target-l3-gate-3/release/harness-hooks.exe (release build, 68 s).
Result: **exit 1**. FAILED 22: 37 of 59 automatic checks hold; 1 person check listed. 734 s.
No change to .claude/settings.json, any check body, floor or baseline. Only targets.json build.hookBin changed. (The run itself appended a 978f7436 size entry to budgets.json; not committed.)

## Failed (first line each)
- C-033: 201 of today's link or read/write facts missing
- C-041: did not run (port 7419 is in use)
- C-046: did not run (port 9342 in use)
- C-047: relay.mjs calls $.session.id (6 files given)
- C-048, C-049: did not run (Windows Sandbox not installed; needs his word)
- C-050: did not run (the hook tests printed no count)
- C-051: 215 of 215 equal; 97 runs changed files today's hooks do not (window-ceiling state/log files)
- FM-01.hooks: same as C-051
- FM-02.allow: 17 added lines
- FM-03.grep: 13 added lines
- FM-05.refuse, FM-06.loop, FM-07.class, FM-27.count: did not run (no .claude/logs/migration-gate.jsonl)
- FM-09.grep: 269 matches (crates/hooks/src/hooks/count_gate.rs:1, ...)
- FM-09.nonode: did not run (page run stopped: Inspected target navigated or closed)
- FM-16.allow: 1 unlisted (wasm-bindgen)
- FM-22.grep: 2 matches (picture/src/planview/draw.rs:1194, reader/src/measure.rs:723)
- FM-25.grep: 5 added lines
- FM-26.tree: did not run (budgets.json has no hooksTree number)
- FM-26.size: session-tool.exe 12863488, picture_bg.wasm 1158715, page 1475043 bytes over budget

## Changed against l3-gate-2 (25 failed -> 22)
- Now pass: FM-base.fmt, FM-base.test, FM-base.release, FM-02.hash, C-032.
- C-051 / FM-01.hooks: equal 154 -> 215 of 215 (the tier-hook and hypothesis-gate differences are gone); the remaining fault is 97 runs changing files.
- C-033: no longer "no measure command", now 201 facts missing.
- New: FM-09.nonode (page run stopped), FM-22.grep, FM-26.size.
- Unchanged: C-048/049 install, C-050, FM-05/06/07/27 logs, FM-26.tree, FM-02/03/25/16 lines, C-047.
