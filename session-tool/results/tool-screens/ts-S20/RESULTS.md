# ts-S20 results: the closing run of the screens, again

Copy `C:/rust-work/units/ts-S20` (build 2b2b2d87, with ts-S19's two parse repairs), build folder `C:/rust-work/target-ts-S0`.
No code changed; no commit; the Wasm pair was not rebuilt.

## 1. Program
- Stamp test (`cargo test -p session-tool --locked --test stamp`): 6 of 6 pass, so the pair stays as ts-S17 left it.
- Release build of session-tool, server, reader, harness-hooks: 2 m 16 s, copied to `C:/rust-work/ts-S20-program/`.

## 2. Console (the pass)
Opened on 7463 with `SESSION_TOOL_LANE=2`, once on the real store and once on the screens fixture, in headless Edge (own profile,
DevTools protocol, 15 s). Exceptions: none. Console errors: one, `favicon.ico` 404 (the program serves no icon). The page draws its
header, Now, the head buttons and the boxes. Pass: no script error (the ts-S17 syntax error at line 699 is gone).

## 3. Screenshots
`shots/`: 01-now, 02-tree, 03-question, 04-away, 05-session, 06-refused, 07-tokens, 08-find, 09-handover, 11-stop, 14-older at
1870 and at 1000 px, and 12-now-view1/2/3 (the Now views by the view buttons; 1000 px views 2 and 3 were cut by my script
stopping, so only view1 at 1000 exists). Taken on the fixture of the approved pictures (`--now` = the reading), beside
`docs/program/session-tool-picture-2026-12-08/shots/`. `run-log.txt` is from the first pass.
What the shots show: Now (01, 12) draws boxes, hooks, refusals and the question line. Screens 02 to 09, 11 and 14 DRAW their
frames and titles but every statement reads "not known" (tokens, refused calls, plan, files, helpers). Screen 11 draws its dialog.
So the screens are reachable and parse, but are not filled with the reader's data on the live page. Not diagnosed (no code
changes in a run); a seen fact, with 5 s waits after each navigation and the page's own "Reading your sessions..." note on.
Not matched against the approved pictures: the pictures hold facts, the screens hold none. Screens 10, 12 and 13 as pictured
(1000 px Now; one layer; every layer) were not reached by an address; 12-now-view* are the nearest.

## 4. Level 2 (`--level 2 --lanes 2`, main checkout's run.mjs, targets file here)
Exit 1. 55 of 102 automatic checks hold, 47 fail, 3 accepted by the owner, 5 for a person (1,216 s). Full lines:
`level2-output.log.txt`.
- CAVEAT, read first: this run used the MAIN checkout's check set (105 results; it has no `screens-oracle.mjs`, so none of
  C-101 to C-116 and no C-053). The copy's check set (the one ts-S17 ran, 119 checks) was not run: my command that started it from
  `C:/rust-work/units/ts-S20` was refused by the migration gate ("this command may write checks/run.mjs: only a build-invariant
  helper changes the floor check (FM-02)"). Not worked round. The cargo checks (FM-base.*) also ran in the main checkout's Rust
  source, not the copy's: FM-base.clippy/test/release fail there (`picture` lib test does not compile: 1 error); that is not a
  finding about this head.
- Not judged, 23: the program did not answer on 7419 (lane 1; the owner's program holds one-copy port 7449): C-001, C-003, C-004,
  C-006, C-011, C-013, C-024, C-041, C-043, C-044, C-094, FM-01.picture, FM-09.nonode, FM-15.calls, FM-20.ready, FM-29.grow,
  FM-30.errors, C-081 to C-086. Not stopped.
- Not judged: C-045, C-047, C-048, C-049, FM-09.install (no installer or installed folder), C-033, C-034 (frozen fixtures absent),
  C-090 (reader exit 1 on the planted fixture).
- Failing on their numbers: C-007, C-008, C-012, C-016, C-021 (1,524 things of today not on show), C-022 (smallest text 11.1 px),
  C-027 (1,644 px, today 1,004), C-042 (nothing changed within 60 s of a new helper), C-091 (66.3 px moved), C-092, FM-01.oracle,
  FM-02.count, FM-05.refuse. Held: C-020, C-023, C-025 to C-029, C-040 (median 840 ms, today's slowest 7,001), FM-02.hash,
  FM-04.grep, C-093, C-095.
- Figures of ts-S17 not retaken (C-053, real-store rest): the check set had no C-053 and no write or rest script was run.

## 5. Program, closed
`C:/rust-work/ts-S20-program/` holds the four exes. My two starts on 7463 were each closed by their own process id (47520,
34104); the level run's own programs ended with it. The owner's 7461 (41340), tr-U15 and ts-S17 programs untouched.
The level run rewrote tracked files in the main checkout (`checks/runs/last-level2.json`, `checks/shots/2/*.png`, a new run file
`runs/2026-12-08T13-52-29-120Z-level2.json`): not restored (no restore allowed).

## Owed
Level 2 from the copy's check set (needs a build-invariant helper or the owner to start it); the screens filled with data
(02 to 09, 11, 14 read "not known" on the live page); screenshots of 10 and 13 as pictured; C-101 to C-116 and C-053 on this head.
