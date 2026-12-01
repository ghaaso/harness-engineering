# l2-gate-2: level 2 re-run of the 37 ids that did not pass at l2-gate

Copy at build tip 978f7436. Run: `node run.mjs --level 2 --lanes 4 --only <37 ids>`, SESSION_TOOL_WINDOW=background,
lanes 4, phase P 124 s, phase Q 525 s. Build folder C:/rust-work/target-l2-gate-2 (window, server, reader built offline,
release). Result: 16 of 37 hold. No check body, floor or baseline changed. last-level2.json is not rewritten by an
--only run; the figures are from the lane results (%TEMP%/checks-lanes-clTOCy/res-*.jsonl, C:/rust-work/logs/l2g2-run.log).
Side effect of the run: budgets.json gained a 978f7436 entry (the size check records sizes); left unstaged, not committed.
The lane queue binary kit-queue.exe was copied from the l2-gate copy into harness-kit/rust/target/release (untracked build output).

## Held now (16), failed at l2-gate
C-005, C-006 (Now at 10x slowest 7 ms), C-007, C-012 (b 1|), C-046, FM-base.fmt, FM-02.hash, FM-04.grep, FM-15.calls,
FM-20.ready, FM-29.grow, FM-30.errors, C-081, C-082, C-083, C-086.

## Still failing (21), first error line
- C-013: did not run (no answer to Runtime.evaluate). Same as l2-gate.
- C-025: most arrows in the air 6 (view 0 at 8812.98), cap 4. Same as l2-gate, now with the Wasm page.
- C-033: 201 of today's link or read/write facts missing (live tree against the stored snapshot, per l2-triage-run).
- C-034: did not run (no after fixture, the checks document section 2.5).
- C-042: nothing changed on the picture within 60 s.
- C-043: did not run (no answer to Page.navigate).
- C-047: did not run (no installed folder: build.installedDir C:/rust-work/install-test-l2 is empty). At l2-gate it ran and failed on a and e; now not reached.
- C-048, C-049: did not run (Windows Sandbox not installed, his word first).
- FM-02.allow 17 added lines; FM-03.grep 13; FM-25.grep 5; FM-09.grep 269 matches (was 225); FM-16.allow 1 unlisted (wasm-bindgen).
- FM-05.refuse, FM-06.loop, FM-07.class, FM-27.count: did not run (no log of the migration hook).
- FM-26.size: session-tool.exe 12771328, picture_bg.wasm 1158715, page 1507667 bytes (page was 1570169).
- C-084: 9 differences from the transcript over 1 views. C-085: 2 items missing from the step (l2-fix-planview-content).

## Changed against l2-gate
Now holding: C-005, C-006, C-007, C-012, C-046, FM-base.fmt, FM-02.hash, FM-04.grep, FM-15, FM-20, FM-29, FM-30, C-081 to C-083, C-086.
Failing differently: C-047 (not reached), FM-09.grep 225 to 269, FM-26 sizes. All else the same.
