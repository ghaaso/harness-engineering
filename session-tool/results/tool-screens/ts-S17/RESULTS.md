# ts-S17 results: the closing run of the screens

Copy `C:/rust-work/units/ts-S17`, build folder `C:/rust-work/target-ts-S0`, head fb7d8ceb plus my commit 33fe035f (the pair and the stamp).

## Breaking finding (read first)
`app/src-tauri/front/index.html` line 699 has a broken regular expression: `replace(/\/g, '/')` where it should read
`replace(/\\/g, '/')` (added by ts-F2, commit 20ab0280, `openPathFile`). The page's script does not parse
("Uncaught SyntaxError: missing ) after argument list", seen in headless Edge on the built program), so the page draws only
the header, "Now" and "What needs you: not known" (`shots/page-1870.png`, `shots/page-1000.png`). The one-character repair was
refused by the permission classifier (my brief: nothing else in the code); I stopped that line. 23 of the level 2 checks fail
on it with "did not run (in the page: Uncaught TypeError...)". Because the page is dead, the fourteen screens could not be
screenshotted beside the approved pictures: not done.

## 1. Wasm pair
Rebuilt once from package `glue` (`cargo build -p glue --target wasm32-unknown-unknown --release --locked`, then
`wasm-bindgen 0.2.130 --target web --no-typescript --out-name picture`); picture_bg.wasm 1,669,416 to 2,248,328 bytes, picture.js
changed (+48 lines). `picture.stamp` renewed with `WASM_STAMP_WRITE=1`. Commit 33fe035f. The renewal of
`checks/protected.sha256` (two lines, `checks/page.mjs` and `checks/run.mjs`, changed by the screen units) was refused by the
migration gate: "this command may write checks/page.mjs: only a build-invariant helper changes the floor check (FM-02)". Not
worked round; owed to a build-invariant helper (FM-02.hash fails on those two lines).

## 2. Suite
fmt clean; clippy `-D warnings` clean (workspace, all targets). Tests debug and release, `--no-fail-fast`: 1,222 pass, 4 fail in
each: glue `fp_waits_counts` (the box words are now "asks you", the test still expects "waits for you" and "2 wait inside"; a
stale test of an earlier unit), reader `fp_oracle`, `fp_convert`, `fp_starter` (the first page against the oracle; fp_starter:
1 of 64 starters differs, 1e12e9ae got "not known", oracle "recorded"; the same three reader tests were owed in tr-U15).
Node tests in `checks/*.test.mjs`: 147 of 150 pass; 3 attach tests fail because `C:/rust-work/target-l2-gate-3/release/session-tool.exe` does not exist.

## 3. Level 2 (`--level 2 --lanes 2`, targets file here)
37 of 119 automatic checks hold, 82 fail, 4 accepted by the owner, 5 for a person (1,351 s). Full lines: `level2-output.log.txt`;
by cause: `level2-by-cause.txt`.
- Not judged, 27: the program did not answer on 7419: the owner's program (process 41340) holds the one-copy port 7449; a
  start of this program on lane 1 exits at once (shown by hand). C-041 and C-043 among them. Not stopped.
- Not judged, 5: no installer or installed folder.
- Not judged, 15: C-101 to C-115 had no reader data (`build.screensData` unset in my targets file; I made the data
  afterwards, `screens-data.json` and `screens-data-03.json` here, but did not rerun, as the page is dead).
- Fail on the page error above, 23.
- Others, 12: C-029 (no data in 90 s on the live page), C-033 and C-034 (frozen fixtures absent), C-101.b and C-116 (bodies not
  written: owed), C-090 (reader did not run on the planted fixture), FM-base.test and .release (the four tests above), FM-01.oracle
  (3 oracle files changed or missing), FM-02.hash (the refused renewal), FM-04.grep (`crates/picture/src/screens/session.rs`
  lines 518 and 561: a narrowing cast), FM-05.refuse (hook test exit 1).
- Held: C-040 median 811 ms (today's slowest 7,139); C-053 at rest 0.4 % of a core, steady read 291,467 bytes for an
  847-byte line (floor 292,235): met, down from 788,267.

## 4. Figures (real store 12.8 GB, 7,307 files; program copy on 7463, lane 2; scripts of tr-U15)
| figure | tr-U15 | now | floor | result |
|---|---|---|---|---|
| Rest, fixture, 0 bytes appended | 0.36 % | 0.4 % | under 3 % | met |
| Rest, real store, first start, 3 x 30 s | 23.4 %, 16.3 %, 1.4 % | 20.0 % (47 MB read, 0 appended), 1.6 %, 1.5 % | under 3 % | not met in window 1 (after the first read) |
| Rest, real store, second start | 1.3, 1.6, 1.1 % | 1.2, 1.2, 1.3 % (0 bytes read) | under 3 % | met |
| First read, whole | 17.5 s, 6.2 GB | 15.0 s, 0.27 GB read (first data 3.2 s) | none | recorded |
| Second start | 16.9 s, 6.2 GB read | 12.1 s, 0.27 GB read (first data 2.7 s) | start cache cuts bytes | met |
| C-053 steady read | 788,267 | 291,467 | 292,235 | met |
Caveat: my first start was not cold (earlier runs of the program had run on this machine); the 0.27 GB may owe to the start
cache already holding the store. Sessions-writing figure not taken (no write script run).

## 5. Program
`C:/rust-work/ts-S17-program/` (session-tool.exe, server.exe, reader.exe, harness-hooks.exe, release build of this head).
Two tries on 7463, each closed by its own process id; nothing is left running. The owner's 7461 and tr-U15's program were not touched.

## Owed
C-101.b body (build-invariant helper); C-116 body; renewal of two lines of `protected.sha256`; the repair of index.html line 699;
the stale `fp_waits_counts` test; screenshots of the screens once the page runs; the C-101 to C-115 rerun with `screensData`;
C-041 and C-043 and the lane-1 rows with the owner's program closed.
