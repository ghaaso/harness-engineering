# L1-GATE-RESULT (l1-gate-3)

Run: `SESSION_TOOL_WINDOW=background node run.mjs --level 1 --lanes 4` from checks/, this copy at 978f7436 (repo-root, base-lint, window-net-2 and the glue page landed). Programs rebuilt offline into C:/rust-work/target-l1-gate-3 only (`cargo tauri build --ci -- --locked`, then `cargo build --release --locked -p server -p reader`; exes dated 2026-12-01 06:33; nothing fetched). front/index.html unchanged by the build. kit-queue.exe copied into this copy's harness-kit/rust/target/release (untracked build output; run.mjs --lanes needs it there). Clock: started 06:35, ended about 07:39 (3833 s).

**Exit code 1** (the run ends with `FAILED 34`). `FAILED 34: 68 of 102 automatic checks hold; 5 person checks listed (3833 s)`. Same count as l1-gate-2 (68 of 102, 4205 s), but not the same set.

## Against l1-gate-2
- Now hold (were failing): C-006, C-008, C-011, C-046, and the build checks FM-base.fmt, FM-base.clippy, FM-base.test, FM-base.release, FM-02.hash.
- Now fail (held in l1-gate-2): C-010, C-012, C-017, C-018, C-021, C-025, C-027 (page height 1071 px against the 1004 baseline: a regression since l1-gate-2), FM-22.grep, FM-26.size.
- Same failures: C-001..004 and C-024 (900 s page-run timeout; last line now "WRONG opened with level=2 and no session named -> level 0 open"), C-013, C-029 (largest move 620 px, was 106.6), C-033 (now "201 facts missing", was not built), C-034, C-042, C-043, C-047, C-048, C-049, FM-02.allow, FM-03.grep, FM-05/06/07/27 (no hook log), FM-09.grep (269 matches, was 206), FM-09.nonode, FM-14.load, FM-16.allow, FM-25.grep (5, was 2).
- No id came back "lane 1 was never free"; every "did not run" has its own cause (below), so no --only re-run was made.

## All failed checks (first line each)
- C-001 floor 11 of 11 as wanted, 0 page errors found did not run (the page run stopped: timed out after 900 s; last line: WRONG opened with level=2 and no session named -> level 0 open "" (wanted 1|))
- C-002 floor 12 of 12 as wanted, 0 page errors found did not run (the page run stopped: timed out after 900 s; last line: WRONG opened with level=2 and no session named -> level 0 open "" (wanted 1|))
- C-003 floor 0 overlaps in all 10 walks found did not run (the page run stopped: timed out after 900 s; last line: WRONG opened with level=2 and no session named -> level 0 open "" (wanted 1|))
- C-004 floor 0 overlaps in 3 sweeps; slowest frame and frames over 34 ms no worse than today in the same run (r57-0083) found did not run (the page run stopped: timed out after 900 s; last line: WRONG opened with level=2 and no session named -> level 0 open "" (wanted 1|))
- C-010 floor each failure opens a pane with the "what it failed on" text found refused tag: "what it failed on" empty; refused tag: no time named; refused tag: session UX not named | UX failure tag: No record of it was found in the hook’s log or the session’s transcrip | red chip: No record of it was found in the hook’s l
- C-012 floor a to d as stated found b: 0| (wanted 1|) (a 2|BR2, b 0|, c 2|HAP+UX, d1 1|, d2 1|)
- C-013 floor a to e as stated found did not run (no answer to Runtime.evaluate)
- C-017 floor each state equals the baseline; label names BR2 and refused found 10 states (v3 is {"level":1,"open":"","page":"now","rails":false}, today {"level":3,"open":"BR1","page":"now","rails":false}; v3sel is {"level":1,"open":"","page":"now","rails":false}, today {"level":3,"open":"BR1","page":"now","rails":false})
- C-018 floor lines + outlined + folded = linked; no line crosses a box found state().links gives no counts for the picked file
- C-021 floor the build's set contains the baseline's set found 3 things of today not on show (v2 BR1 | 1870x1050: hp:ae4b26; v2 BR1 | 1870x1050 | panel: hp:a0a112; v2 BR1 | 1870x1050 | panel: p:tool:agent) in 68 states
- C-024 floor 0 page errors, 0 panics found did not run (the page run stopped: timed out after 900 s; last line: WRONG opened with level=2 and no session named -> level 0 open "" (wanted 1|))
- C-025 floor arrows in the air <= the cap found most arrows in the air 6 (view 0 at 8812.98), cap from the data 4, 90 minutes in two views
- C-027 floor page height <= the baseline found 1071 px (today 1004)
- C-029 floor every node moved <= 0.5 px found largest move 620.1 px (s:b2aba103) over 16 nodes, new data after 1557 ms
- C-033 floor every link pair and read/write of today's files is in the build's found 201 of today's link or read/write facts missing
- C-034 floor 0 page errors; the fixture day on the page; empty fixture draws no session found did not run (no after fixture: made from real files once a day after 24 Nov has passed (CHECKS.md 2.5; config.json "after" or --fixture-after <dir>))
- C-042 floor a new helper shows within 40 s found nothing changed on the picture within 60 s
- C-043 floor median of five starts <= the slowest of five of today in the same run (r57-0083) found did not run (no answer to Page.navigate)
- C-047 floor 0 hits for identifiers and paths; no source files given but one relay mod to 127.0.0.1 with the mod calls only (owner: r57-0086) found a: relay.mjs calls $.session.id (6 files given)
- C-048 floor one command installs and starts, no node or python found did not run (not installed: Windows Sandbox (switching it on is an install: his word first, CHECKS.md F-10))
- C-049 floor the sample project shows two sessions and two hooks found did not run (not installed: Windows Sandbox (switching it on is an install: his word first, CHECKS.md F-10))
- FM-02.allow floor passes as FAILURE-MODES.md writes it found 17 added lines
- FM-03.grep floor passes as FAILURE-MODES.md writes it found 13 added lines
- FM-05.refuse floor passes as FAILURE-MODES.md writes it found did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
- FM-06.loop floor passes as FAILURE-MODES.md writes it found did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
- FM-07.class floor passes as FAILURE-MODES.md writes it found did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
- FM-09.grep floor passes as FAILURE-MODES.md writes it found 269 (crates/hooks/src/hooks/count_gate.rs:1, crates/hooks/src/hooks/count_gate.rs:5, crates/hooks/src/hooks/count_gate.rs:178, ...) matches
- FM-09.nonode floor passes as FAILURE-MODES.md writes it found behaviour fails, the reader exits 0 without node on the PATH
- FM-14.load floor passes as FAILURE-MODES.md writes it found did not run (no baseline: C-041 has no value in C:\rust-work\units\l1-gate-3\docs\program\monitor\round9\migration\checks\baseline.json (run --baseline on today's tool first, CHECKS.md 2.6))
- FM-16.allow floor passes as FAILURE-MODES.md writes it found 1 unlisted (wasm-bindgen); build exit 0
- FM-22.grep floor passes as FAILURE-MODES.md writes it found 2 (crates/picture/src/planview/draw.rs:1194, crates/reader/src/measure.rs:723) matches
- FM-25.grep floor passes as FAILURE-MODES.md writes it found 5 added lines
- FM-26.size floor passes as FAILURE-MODES.md writes it found session-tool.exe 12770304 (4225281 gzip), picture_bg.wasm 1158715 (429801 gzip); the page 1507667 bytes
- FM-27.count floor passes as FAILURE-MODES.md writes it found did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
FAILED 34: 68 of 102 automatic checks hold; 5 person checks listed (3833 s)

Person checks listed (not run): C-060, C-061, C-062.b, C-063, C-064.

## Left uncommitted
budgets.json, runs/last-level*.json and shots/ changed by the run. Raw log: C:/rust-work/logs/l1-gate-3-run.log.
