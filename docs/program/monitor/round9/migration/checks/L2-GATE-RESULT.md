# L2-GATE-RESULT (step 2.4, level 2 gate, l2-gate-3)

Run: node run.mjs --level 2 --lanes 4, target build, 2026-12-01, build tip 93bc0461. Window rebuilt offline (cargo tauri build, nsis) into C:/rust-work/target-l2-gate-3; server.exe and reader.exe rebuilt there; installer run silently into C:/rust-work/install-test-l2-3 (so C-047 ran). targets.json build fields point at this copy. SESSION_TOOL_WINDOW=background. No check body, floor or baseline changed.

**Exit 1 (FAILED 29): 70 of 99 automatic checks hold, 29 fail, 5 person checks pending. 2662 s (phase P 1542 s).**

## Changed against l2-gate-2 (gate 1 plus its re-run: 78 held, 21 failing)
- Newly holding: FM-15.calls, FM-20.ready, FM-29.grow, FM-30.errors, C-084, C-085 (the plan view and the Wasm pair now serve; FM-15/20/29/30 are in gate-2's list as FM-15, FM-20, FM-29, FM-30, they held in its re-run, and hold again).
- Newly failing (held at l2-gate-2): C-004, C-010, C-012, C-017, C-018, C-021, C-027, C-041, FM-01.picture, FM-09.nonode. First error lines below.
- C-047: a, c, e fail now (b and the name section part of e are fixed by the pair); see its line.
- Expected owner items still failing: C-033, C-034, C-048, C-049, FM-02.allow, FM-03, FM-05/06/07/27, FM-09.grep, FM-16, FM-25, FM-26.
- Also still failing as in l2-gate-2: C-013, C-025, C-042, C-043.

## Failed (29), first error line
- C-004 (NEW): 2 of 3 as wanted, 0 page errors (WRONG frames, History played back at 60x, Hooks, panel open | hook rows 3 | clock 10:36 | samples 24 labels seen 13 most at once 3 | overlaps {"M6 let through over h:hook:fanout-gate":1,"M6 let throug); sweeps: slowest 16.8 ms,
- C-010 (NEW): refused tag: "what it failed on" empty; refused tag: no time named; refused tag: session UX not named | UX failure tag: No record of it was found in the hook’s log or the session’s transcrip | red chip: No record of it was found in the hook’s log or the sessio
- C-012 (NEW): b: 0| (wanted 1|) (a 2|BR2, b 0|, c 2|HAP+UX, d1 1|, d2 1|)
- C-013: did not run (no answer to Runtime.evaluate)
- C-017 (NEW): 10 states (v3 is {"level":1,"open":"","page":"now","rails":false}, today {"level":3,"open":"BR1","page":"now","rails":false}; v3sel is {"level":1,"open":"","page":"now","rails":false}, today {"level":3,"open":"BR1","page":"now","rails":false})
- C-018 (NEW): state().links gives no counts for the picked file
- C-021 (NEW): 3 things of today not on show (v2 BR1 | 1870x1050: hp:ae4b26; v2 BR1 | 1870x1050 | panel: hp:a0a112; v2 BR1 | 1870x1050 | panel: p:tool:agent) in 68 states
- C-025: most arrows in the air 6 (view 0 at 8812.98), cap from the data 4, 90 minutes in two views
- C-027 (NEW): 1071 px (today 1004)
- C-033: 201 of today's link or read/write facts missing
- C-034: did not run (no after fixture: made from real files once a day after 24 Nov has passed (the checks document 2.5; config.json "after" or --fixture-after <dir>))
- C-041 (NEW): to the event: median 101 of (101, 107, 23, 108, 33), today slowest 219 of (197, 219, 168, 147, 63); to the page: a run did not finish ([null,116,null,121,49] against [2788,2802,3757,5278,2125])
- C-042: nothing changed on the picture within 60 s
- C-043: did not run (no answer to Page.navigate)
- C-047: a: relay.mjs calls $.session.id; c: 1 hits (session-tool.exe: C:\Users\User); e: 1 identifiers of the logic in the JavaScript (6 files given)
- C-048: did not run (not installed: Windows Sandbox (switching it on is an install: his word first, the checks document F-10))
- C-049: did not run (not installed: Windows Sandbox (switching it on is an install: his word first, the checks document F-10))
- FM-01.picture (NEW): 16 elements of the 88 frozen JavaScript layouts missing in the Wasm ones (3: label Briefs: names 33 files · 6 name it; 7: label Briefs: names 33 files · 6 name it; 11: label Briefs: names 33 files · 6 name it); the 36 behaviour checks fail
- FM-02.allow: 17 added lines
- FM-03.grep: 13 added lines
- FM-05.refuse: did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
- FM-06.loop: did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
- FM-07.class: did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
- FM-09.grep: 276 (crates/hooks/src/hooks/count_gate.rs:1, crates/hooks/src/hooks/count_gate.rs:5, crates/hooks/src/hooks/count_gate.rs:178, ...) matches
- FM-09.nonode (NEW): behaviour fails, the reader exits 0 without node on the PATH
- FM-16.allow: 1 unlisted (wasm-bindgen); build exit 0
- FM-25.grep: 5 added lines
- FM-26.size: session-tool.exe 12740608 (4210708 gzip), picture_bg.wasm 1158479 (429187 gzip); the page 1507435 bytes
- FM-27.count: did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)

## Held (70)
C-001, C-002, C-003, C-005, C-006, C-007, C-008, C-009, C-011, C-014, C-015, C-016, C-019, C-020, C-022, C-023, C-024, C-026, C-028, C-029, C-030, C-031, C-032, C-040, C-044, C-045, C-046, C-062, C-070, FM-base.fmt, FM-base.clippy, FM-base.test, FM-base.release, FM-base.lints, FM-01.breakit, FM-01.oracle, FM-02.hash, FM-02.count, FM-04.grep, FM-04.cases, FM-06.mask, FM-07.preflight, FM-08.floor, FM-09.install, FM-11.hostile, FM-11.feature, FM-12.nopanic, FM-13.profile, FM-15.calls, FM-15.canvas, FM-17.lock, FM-17.wbg, FM-18.v1, FM-20.csp, FM-20.ready, FM-21.where, FM-24.features, FM-24.wasm, FM-29.grep, FM-29.grow, FM-30.hook, FM-30.errors, FM-36.none, C-081, C-082, C-083, C-084, C-085, C-086, C-035

Pending by a person: C-060, C-061, C-062.b, C-063, C-064.
