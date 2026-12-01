# L2-GATE-RESULT (step 2.4, level 2 gate)

Run: node run.mjs --level 2 --lanes 4, target build, 2026-12-01, build tip fba7fa23, programs rebuilt offline from this copy (server.exe, reader.exe in target-server/target-reader; session-tool.exe and installer in C:/rust-work/target-l2-gate, because target-inst/session-tool.exe was held by a running process, pid 536, not mine). targets.json points at this copy (exe, installer, pluginDir, frontDir).

**Exit 1 (FAILED 37): 62 of 99 automatic checks hold, 37 fail, 5 person checks pending. 2697 s (phase P 1584 s).**

## Findings for the top (not repaired)
- The window build rewrote front/index.html from the tool page (as l1-fix-quiet-window said): the built exe serves a page without glue; the C-081..086 checks find window.__tool.plan absent, FM-15/20/29/30 find no window.__wasm / __wasmCalls / __wasmReady. The committed file was put back after the run.
- front/wasm holds picture.js and picture_bg.wasm only; the committed page loads /wasm/glue.js, which is not in front/wasm.
- No plan-view screenshot: it needs the plan view, which the rebuilt program does not show for the reason above.
- harness-kit kit-queue.exe was copied from the main checkout into the copy (untracked) for --lanes.

## Held (62)
C-001, C-002, C-003, C-004, C-008, C-009, C-010, C-011, C-014, C-015, C-016, C-017, C-018, C-019, C-020, C-021, C-022, C-023, C-024, C-026, C-027, C-028, C-029, C-030, C-031, C-032, C-040, C-041, C-044, C-045, C-062, C-070, FM-base.clippy, FM-base.test, FM-base.release, FM-base.lints, FM-01.picture, FM-01.breakit, FM-01.oracle, FM-02.count, FM-04.cases, FM-06.mask, FM-07.preflight, FM-08.floor, FM-09.nonode, FM-09.install, FM-11.hostile, FM-11.feature, FM-12.nopanic, FM-13.profile, FM-15.canvas, FM-17.lock, FM-17.wbg, FM-18.v1, FM-20.csp, FM-21.where, FM-24.features, FM-24.wasm, FM-29.grep, FM-30.hook, FM-36.none, C-035

## Failed (37), first error line
- C-005: did not run (the Rust program did not answer at http://127.0.0.1:7419 ())
- C-006: Now at 10x: slowest 20.9 ms, over 34 ms 0, missed refreshes 0 (median of 3); today 16.8, 0, 0 (worst of 3): worse in slowest; History at 60x: slowest 4.5 ms, over 34 ms 0, missed refreshes 0 (median of 3); today 16.8, 0, 0 (worst of 3); 800 x 600 1733 frames i
- C-007: did not run (the Rust program did not answer at http://127.0.0.1:7419 ())
- C-012: b: 0| (wanted 1|) (a 2|BR2, b 0|, c 2|HAP+UX, d1 1|, d2 1|)
- C-013: did not run (no answer to Runtime.evaluate)
- C-025: most arrows in the air 6 (view 0 at 8812.98), cap from the data 4, 90 minutes in two views
- C-033: 201 of today's link or read/write facts missing
- C-034: did not run (no after fixture: made from real files once a day after 24 Nov has passed (CHECKS.md 2.5; config.json "after" or --fixture-after <dir>))
- C-042: nothing changed on the picture within 60 s
- C-043: did not run (no answer to Page.navigate)
- C-046: d: 2 connections off this machine (40.100.7.128, 40.100.7.128) | 3 listeners 127.0.0.1:9342 127.0.0.1:7449 127.0.0.1:7419
- C-047: a: relay.mjs calls $.session.id; e: 1 identifiers of the logic in the JavaScript; e: picture_bg.wasm has a name section (6 files given)
- C-048: did not run (not installed: Windows Sandbox (switching it on is an install: his word first, CHECKS.md F-10))
- C-049: did not run (not installed: Windows Sandbox (switching it on is an install: his word first, CHECKS.md F-10))
- FM-base.fmt: exit 1:      let fixture = rust_dir().join("crates/reader/oracle/plan/fixture");
- FM-02.hash: did not run (not built: docs/program/monitor/round9/migration/checks/protected.sha256 is missing)
- FM-02.allow: 17 added lines
- FM-03.grep: 13 added lines
- FM-04.grep: 1 (crates/picture/src/planview/draw.rs:1336) matches
- FM-05.refuse: did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
- FM-06.loop: did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
- FM-07.class: did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
- FM-09.grep: 225 (crates/hooks/src/hooks/count_gate.rs:1, crates/hooks/src/hooks/count_gate.rs:5, crates/hooks/src/hooks/count_gate.rs:178, ...) matches
- FM-15.calls: the glue does not count its calls (window.__wasmCalls)
- FM-16.allow: 1 unlisted (wasm-bindgen); build exit 0
- FM-20.ready: window.__wasmReady not true within 2 s
- FM-25.grep: 5 added lines
- FM-26.size: session-tool.exe 12863488 (4253910 gzip), picture_bg.wasm 1158715 (429801 gzip); the page 1570169 bytes
- FM-27.count: did not run (no log of the migration hook at .claude/logs/migration-gate.jsonl)
- FM-29.grow: the page offers no window.__wasm.memory, __tool.drawList(), __tool.freshDrawList()
- FM-30.errors: the page exposes no Wasm exports (window.__wasm)
- C-081: no plan view (window.__tool.plan is absent)
- C-082: no plan view (window.__tool.plan is absent)
- C-083: no plan view (window.__tool.plan is absent)
- C-084: no plan view (window.__tool.plan is absent)
- C-085: no plan view (window.__tool.plan is absent)
- C-086: no plan view (window.__tool.plan is absent)
