# l2-gate-4: the last full level 2 run

Copy at build tip ab805122. `node run.mjs --level 2 --lanes 4`, SESSION_TOOL_WINDOW=background. Exit 1: 74 of 99 automatic
checks hold (25 fail), 5 person checks listed. 2798 s (the first start, 2413 s, waited for lane 1 behind the level 1 re-run
and ran nothing; this is the second start, the run record is runs/last-level2.json). Build folder
C:/rust-work/target-l2-fix-layout (window, server, reader, NSIS installer rebuilt offline from this copy), installed into
C:/rust-work/install-test-l2-fix-layout. No check body, floor or baseline changed. Free space on C: 85 G before, 73 G mid-run.

## Held now (74)
Every id not listed below.

## Failing (25), first error line
- C-004: 2 of 3 as wanted (WRONG frames ...; 1 overlap in the samples, M6 label against a hook).
- C-013: did not run (no answer to Runtime.evaluate).
- C-021: 3 things of today not on show in 68 states.
- C-025: most arrows in the air 6, cap from the data 4.
- C-027: 1071 px (today 1004).
- C-033: 201 of today's link or read/write facts missing.
- C-034: did not run (no after fixture).
- C-042: nothing changed on the picture within 60 s.
- C-043: did not run (no answer to Page.navigate).
- C-047: a: relay.mjs calls $.session.id; e: 1 identifier of the logic in the JavaScript (6 files given). c now holds.
- C-048, C-049: did not run (Windows Sandbox not installed, his word first).
- FM-01.picture: 16 elements of the 88 frozen JavaScript layouts missing in the Wasm ones (stored data after the frozen sets).
- FM-02.hash: 1 protected file changed (rust/.cargo/config.toml, the --remap-path-prefix of l2-fix-layout; needs an owner record).
- FM-02.allow 17 added lines; FM-03.grep 13; FM-25.grep 5; FM-09.grep 276 matches; FM-16.allow 1 unlisted (wasm-bindgen).
- FM-09.nonode: the reader exits 0 without node on the PATH.
- FM-05.refuse, FM-06.loop, FM-07.class, FM-27.count: did not run (no log of the migration hook).
- FM-26.size: session-tool.exe 12739584, picture_bg.wasm 1160039, page 1509813 bytes.

## Changed against l2-gate-3 (70 of 99 held)
Now holding: C-010, C-012, C-017, C-018, C-041.
Newly failing: FM-02.hash (the protected .cargo/config.toml, changed by l2-fix-layout for C-047 c).
Failing differently: C-047 (c fixed; a and e remain), FM-09.grep 269 to 276, FM-26 sizes.
All else the same. The expected owner items still fail as listed in the row's note.
