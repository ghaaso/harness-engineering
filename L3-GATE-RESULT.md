# L3-GATE-RESULT (l3-gate-2)
Command: `node run.mjs --level 3 --lane 1` in migration/checks, build at ad96332b, hookBin = C:/rust-work/target-l3-gate-2/release/harness-hooks.exe (release build, 32 s).
Result: **exit 1**. FAILED 25: 34 of 59 automatic checks hold; 1 person check listed (C-063, pending). 546 s.
No change to .claude/settings.json, any check body, floor or baseline. Only targets.json build.hookBin changed.

## Failed or cannot check (one line each)
- C-032 : did not run (port 7419 is in use: stop the running tool (or the other check) first)
- C-033 : did not run (not built: no Rust measure command (targets.json build.measureCmd; prints {links, rw} as JSON))
- C-041 : did not run (port 7419 is in use: stop the running tool (or the other check) first)
- C-046 : f: the shim ran 0 times; d: 4 connections off this machine (40.99.70.178, 40.99.70.178) | 3 listeners 127.0.0.1:56089 127.0.0.1:9342 127.0.0.1:7449
- C-047 : a: 1 hits (relay.mjs: inside); a: relay.mjs calls $.clock.now; a: relay.mjs calls $.ui.log; a: relay.mjs calls $.session.id (6 files given)
- C-048 : did not run (not installed: Windows Sandbox (switching it on is an install: his word first, CHECKS.md F-10))
- C-049 : did not run (not installed: Windows Sandbox (switching it on is an install: his word first, CHECKS.md F-10))
- C-050 : did not run (the hook tests printed no count)
- C-051 : 154 of 215 equal (count-gate-PreToolUse_Agent.json tier-hook: node 0/allow, rust 2/deny; count-gate-PreToolUse_Agent.json hypothesis-gate: node 0/allow, rust 1/allow); 0 runs changed files today's hooks do not
- FM-base.fmt : exit 1: assert_eq!(g.page.view.level, Level::Hooks);
- FM-base.test : exit 101: test result: FAILED. 6 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.65s
- FM-base.release : exit 101: test result: FAILED. 6 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
- FM-01.hooks : 158 of 215 equal (count-gate-PreToolUse_Agent.json tier-hook: node 0/allow, rust 2/deny; count-gate-PreToolUse_Agent.json hypothesis-gate: node 0/allow, rust 1/allow); 0 runs changed files today's hooks do not
- FM-02.hash : did not run (not built: docs/program/monitor/round9/migration/checks/protected.sha256 is missing)
- FM-02.allow : 17 added lines
- FM-03.grep : 13 added lines
- FM-05.refuse : did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
- FM-06.loop : did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
- FM-07.class : did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
- FM-09.grep : 207 (crates/hooks/src/hooks/count_gate.rs:1, crates/hooks/src/hooks/count_gate.rs:5, crates/hooks/src/hooks/count_gate.rs:178, ...) matches
- FM-09.nonode : behaviour fails, the reader exits 0 without node on the PATH
- FM-16.allow : 1 unlisted (wasm-bindgen); build exit 0
- FM-25.grep : 5 added lines
- FM-26.tree : did not run (not built: budgets.json has no hooksTree number (set at the first pass))
- FM-27.count : did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)

## Did not run (inside the list above)
- C-032, C-041: port 7419 in use (another run's tool on that port, likely l2-checks-3; not stopped).
- C-033: no build.measureCmd. C-048, C-049: Windows Sandbox not installed (needs his word). C-050: hook tests printed no count.
- FM-02.hash: protected.sha256 missing. FM-05/06/07/27: no .claude/logs/migration-gate.jsonl. FM-26: budgets.json has no hooksTree number.
- C-024 is not in the list now (build.logFile no longer the cause).

## Main finding
C-051 is 154 of 215 equal: Rust hook differs from Node (e.g. tier-hook and hypothesis-gate on count-gate-PreToolUse_Agent payloads: node allow, rust deny/other); same cause in FM-01.hooks (158 of 215). The crash of l3-gate (undici assert) did not recur.
Side effects of the run (budgets.json, shots, runs/last-level3.json, work/) are uncommitted.

## Re-run l3-gate-4 (2026-12-01): `node run.mjs --level 3 --lanes 4 --only C-041,C-046`
No rebuild; hookBin target-l3-gate-3/release/harness-hooks.exe. Exit 1: 1 of 2 hold (218 s, lane queue waited, no port clash).
- C-046: held.
- C-041: FAIL floor to the event and to the page: median of five <= slowest of five of today (r57-0083); to the event: median 103 of (72, 107, 103, 67, 110), today slowest 228 of (28, 66, 65, 2, 228); to the page: a run did not finish ([null,121,113,83,121] against [null,2640,72,1891,2310]).
