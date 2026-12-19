# par-windows: the window checks on several copies of the program

Unit copy C:/rust-work/units/par-windows, tip 18f69db6 (base ebaf1cac). One run: `node run.mjs --level 2 --lanes 4`,
SESSION_TOOL_WINDOW=background, build folder C:/rust-work/target-par-windows/release. No check body, floor or baseline
changed. Nothing repaired (FM-02, r57-0083).

## The answer
- **The several copies work.** Four lanes ran side by side, each with its own server port, window port and data folder
  (lane 2: 54767/54768, and so on); no lane disturbed another; phase P (32 page checks and 7 cargo checks) ended in 366 s;
  workers exited 0, 0, 0, 75 (75 = failing checks).
- **The speed-up is NOT proven by this run.** 3340 s (phase P 366 s, phase Q 3338 s) against 2798 s for l2-gate-4. The two
  times cannot be compared: this tip's page checks all stop in 2 to 3 s on a Wasm fault (below), and five live-page checks
  waited 90 s each for data that never came; the run time is dominated by lane 1 (phase Q: quiet and fix checks, the live
  waits, the install-style starts), which this change keeps on one copy by design.
- **Holding: 44 of 102** (l2-gate-4: 74 of 99), 3 accepted by the owner and not counted, 5 person checks.

## Why the page checks fail (a change since, not a lane fault)
44 failing ids carry one error: `input: unknown kind "counts"` out of `/wasm/picture.js`. The committed Wasm pair
(`front/wasm/picture_bg.wasm`, last regenerated in f7da35a6, 01:46) is older than the glue source changes of fp-K4
(2fa86d36, 11:49) and later, and the page script `glue.js` is copied fresh at build. So the page asks for a kind the old
pair does not know. It fails the same on lanes 2, 3, 4, and in C-034 on its own fixture. Regenerating the pair is an
owner-recorded step (protected.sha256), so it is listed here and not done.
Ids: C-001 to C-005, C-007 to C-012, C-014 to C-019, C-022 to C-024, C-026, C-028, C-062, C-081 to C-086, C-090 to C-095
(the C-081 to C-095 ids are new since l2-gate-4), FM-15.calls, FM-29.grow, FM-30.errors; failing before too: C-004,
C-013, C-021, C-025, C-034, FM-01.picture, FM-09.nonode.

## Other ids that differ from l2-gate-4
- **Now holding (7):** C-033, FM-03.grep, FM-05.refuse, FM-07.class, FM-16.allow, FM-25.grep, FM-26.size. Not lane
  related; these are checks that read the source or the migration log, which moved since.
- **Environment, not lane:** C-006 "port 7419 is in use" (another program, pid 40544, held the old tool's port 7419);
  C-048 and C-049 "another copy of the session tool runs (pid 24900 holds port 7449)" (someone else's tool; gone by the
  end of the run). C-027, C-029, C-041, C-042, C-044 "the live page showed no data in 90 s" (the live page loads the same
  broken Wasm pair; the same fault as above, on lane 1).
- **Changed since:** FM-base.fmt (exit 1, rustfmt on `std::fs::remove_dir_all(&d).ok();`), FM-01.breakit (missed "a
  picture element removed"), FM-02.hash (5 protected files changed: data.mjs, drive.mjs, fm-more.mjs and others; drive.mjs
  is this unit's own change and needs an owner record), FM-02.allow (lines.rs:709), C-043 (starts did not finish),
  C-047 e (1 identifier of the logic in the JavaScript).
- **As the install note expected:** C-048/C-049 (installed folder older; not repaired).

## What was not tested
Whether four lanes make page checks faster when the page checks pass: with the Wasm pair stale they end in seconds, so
the time saved is not measured. A re-run of the page ids (`--failed-from`) after the pair is regenerated is the proof.
The 3340 s are with the live waits; they would shrink once the pair is whole.

## Tokens
This session: 3.0 M by `count-session.mjs` at the time of writing (cap 4 M).
