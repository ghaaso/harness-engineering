# Brief: the first-page repair round, one repair row (coordinator 9cc60a4e, 2026-12-02 about 11:30)

Skills table: fp1-0003
Design case: build

## His words outrank this brief and every file
Read first, in full: `research-tree/build/FIRST-PAGE-BUILD-STATE.md` section "His words";
`docs/program/monitor/round9/first-page-poc/OWNER-WORDS-2026-12-01-EVENING.md`;
`research-tree/build/briefs/TOOL-REVIEW-2026-12-01.md` (his ten points; point 10, truth, outranks the rest).
The round is his yes fp1-0017: the live-page audit failed the built first page on 12 breaking points and the level-2 run
found checks that fell. The approved picture: `docs/program/monitor/round9/first-page-poc/first-page-v3-approved.png`
and its `page.html`.

## You are one repair row `fp-K<n>`, cut by fp-K0
Read, and only these:
1. Your row `research-tree/build/rust-plan/<unit>.json` (files you may write, tests, oracle, needs, SRS and FM rows,
   skills, design skills, target, start_note). Write only your row's files, plus your hand-back.
2. The cut's README `C:/rust-work/units/fp-K0/_cut/README.md`: the cause table lines of your items, your PLAN line and
   the landing order.
3. The items your row names: the audit `docs/program/monitor/round9/first-page-poc/BUILD-AUDIT.md` (in build) with its
   screenshots in `C:/rust-work/units/fp-F7/shots/`, and the failing checks' lines in
   `docs/program/monitor/round9/migration/checks/runs/last-level2.json` (in build).
4. Your PLAN.md step (`docs/program/monitor/round9/migration/PLAN.md`) and the rows of `SRS.md` and `FAILURE-MODES.md`
   (same folder) your row names, searched by id.
5. Your skill files by letter, paths as `research-tree/build/briefs/RUST-PHASE-A.md` "Common" gives them (R =
   rust-best-practices, M = the Microsoft rust-guidelines excerpt, N = wasm-note.md, P = tauri-knowledge-patch). A row
   with design skills: Read `C:/Users/User/.claude/skills/<name>/SKILL.md` for each before you change what is seen.

## Steps
1. Your copy `C:/rust-work/units/<unit>`: `harness-kit/rust/target/release/kit-unit.exe start <unit>` if absent (it
   starts from build). A row with needs starts once they are in `C:/rust-work/units/_landed/`; then
   `git -C <copy> merge --no-edit build` (allowed only for this: build into your copy's own branch).
2. Confirm the cause the cut names, in the code, before you change anything; if it is wrong, say so in the hand-back and
   repair the cause you found, inside your row's files. Repair at the structural cause, never one if-statement per case.
   A program fault is repaired in the program. A check body, floor or baseline is changed only where your row says a
   ruling names that id (fp1-0011); any other check stays as it is (FM-02). A cause in a file that is not yours: stop
   that line and say so; do not edit it.
3. Cargo through the lane, offline, `--locked`, `CARGO_BUILD_JOBS=4`, your row's `target` folder (never a new one; a
   folder shared with another row waits on cargo's lock, which is fine). `cargo clippy -D warnings` after a clean check;
   `cargo fmt` on the files you change. Your row's tests and oracle; where the row asks, show the new test fails on the
   old code (break-it).
4. Screen rows: headless Edge screenshots at 1870 x 1050 and 600 x 900, a profile and ports of your own (never 7449,
   7419, 9341 or 7479), before and after, beside the approved picture; look at each before you hand back. Page checks:
   only your row's ids, `node run.mjs --level 2 --only <ids>` from checks/ through the lane queue,
   `SESSION_TOOL_WINDOW=background` (owner r58-0050), with targets.json pointed at your own build as a working change you
   do not commit (`research-tree/build/briefs/RUST-FINISH.md` lines 34 to 37). Build the Wasm pair in your copy as a
   working change if your test needs it; do not commit `app/src-tauri/front/wasm/` (the closing run rebuilds it).
5. Landing order (the README): if it puts rows before you, wait until they are in `_landed/` (one call:
   `for i in $(seq 1 20); do [ -e C:/rust-work/units/_landed/<u> ] && break; sleep 10; done`, under 240 s; repeat; after
   40 minutes hand back what is done and say what you wait on), then merge build into your copy and rerun your tests.
6. Commit in your copy. Write the ready file `C:/rust-work/units/_ready/<unit>`: EMPTY for a Rust unit (no text at
   all); for a check unit, the test file paths one a line and nothing else. A sentence in it fails the landing.
7. The hand-back `research-tree/build/rust-handback/<unit>.md` (under 150 words: the cause found, what changed, tests
   and their result, the check ids your row turns green, what is still open; tokens from
   `node research-tree/build/tools/tokens-self.mjs "<your description>"`). Return its text.

No git commit outside your copy; no stash, reset or merge on `build`; no download; a hook refusal is never worked round
(stop that line, quote it in the hand-back). Every foreground call under 180 s: a long run goes to the background with a
log you read in short calls. At your token limit, stop and write the hand-back with what is left.
