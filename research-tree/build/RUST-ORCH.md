# The session tool's move to Rust, all three levels and the plan view: orchestration document

Written 2026-11-30 14:20 UTC by the top coordinator, session 5fad4d6f (orchestrate, Opus), from the brief
`research-tree/build/briefs/RUST-ALL-LEVELS.md`. **His words, quoted in full in that brief's section 1, outrank this file.**
Required by r57-0034 before any start. Each rule below is marked: [measured] here, [observed], [quoted], or [hypothesis].

## 1. What is delivered, and when it is done
- **A. Level 1 finished:** the relay built (or reported as not possible), `node run.mjs --level 1` exits 0 from inside
  `docs/program/monitor/round9/migration/checks`.
- **B. The plan view, proof of concept:** one still picture from real transcripts with the three zoom levels of the brief's
  section 1 (group lanes; one session's plan as defined against what happened; one step up close), shown to him as real
  screenshots. Done when he has seen it and said yes or what to change. Nothing of it is built before his yes (rule 8).
- **C. Level 2:** PLAN.md rows 2.0 to 2.5, with the plan view built in after his yes; `run.mjs --level 2` exits 0; the first
  working picture shown to him at 2.3.
- **D. Level 3:** PLAN.md rows 3.0 to 3.3; 3.0 decides go or stop from F2; `run.mjs --level 3` exits 0 if go.

## 2. The numbers everything rests on
- **Level 1 recount** [measured, transcripts, input + cache creation + cache read + output once per message id, script
  `count.mjs` in the top's scratchpad]: **129.9 M of 143 M**. c448ee79: coordinator 27.9 M (117 calls, 238 K a call),
  11 helpers 38.9 M. cf4dea8a: coordinator 33.4 M (152 calls, 219 K a call), 8 helpers 29.8 M.
- **Where the plan was wrong** [measured]: coordinators 61.3 M against 9.6 M planned (6.4 times; 47 % of the level);
  helpers 68.7 M against 83.2 M planned for the steps they did (0.83 times). By step: checks (0.4) 16.8 M against 8 M
  (2.1 times); trial 14.2 against 14; server 7.25 against 14; fences about 8.4 against 21; window 0.93 against 14;
  installer about 12.5 against 7; installs 1.18 and facts 1.20 against 1.55 and 2.05.
- **So the pricing here:** helpers at PLAN.md's figures, check-building rows at 2.1 times; each coordinator generation at
  its measured 28-33 M (30 M); a buffer of 1.25 times on a level's sum, because no level-1 helper sum overran its plan and
  the one overrun was the coordinators, now priced at measured [hypothesis for the 1.25].
- **Meter** [measured]: on level 1 the weekly all-models meter rose 1 point per about 17 M of the level's tokens, his own
  sessions included, so 17 M a point overstates our points (safe side). Reading 2026-11-30 ~14:00 UTC: weekly all models
  0 %, Fable 0 %, both reset 2026-12-07 12:00 UTC.
- **Machine** [measured 14:10 UTC]: 15.7 GB free, commit 21.9 of 46.1 GB, CPU 19 %, C: 25 GB free, ports 7419, 7449,
  7459, 9341, 9342 free. Level 1 ran 4 cargo builders at 6-8 jobs at 43 % average CPU [measured, RUST-L1-STATE.md].
- **Fixed load of a fresh helper** 56-60 K [measured, hc1-0104]; coordinator hand-over point W* 247-273 K [measured,
  r57-0171]; a helper checkpoints at about 330 K [observed, t8-0107].

## 3. The tree
```
top (this session, Opus orchestrate)                 state: research-tree/build/RUST-TOP-STATE.md
 |- B  plan-view picture: one helper, design, Fable (the routes' design kind; on his approve:)
 |- A0 probe session on C:\rust-work\probe\relay (test, Sonnet; started by the top on his turn)
 |- A  child session "Rust L1 finish" (orchestrate, Opus), main checkout     state: RUST-L1-STATE.md
 |     helpers: 0.2 part 2 (run, Sonnet) FIRST, alone; relay build (build-invariant, Opus); gate repair and run (Opus)
 |- C  child session "Rust L2" (orchestrate, Opus), copy C:/rust-work/wt-l2   state: RUST-L2-STATE.md
 |     helpers: PLAN.md 2.0-2.5 as PLAN.md routes them (plain Rust on Opus as build-invariant, r57-0087); plan view rows
 |- D  child session "Rust L3" (orchestrate, Opus), copy C:/rust-work/wt-l3   state: RUST-L3-STATE.md
       helpers: 3.1 (a), (b), (c) side by side (build-invariant, Opus); 3.2 (run, Sonnet); 3.3 (refute, Opus)
```
- **Why an inner level** [hypothesis, t1-0402, t1-0406]: the three tracks run at once and each one's detail (helper
  reports, check runs) shrinks to a state-file line; flat, the top's window (already about 190 K after reading) would pass
  its line within hours, and a top successor needs his typed turn. **Why child sessions, not helper coordinators:** a
  helper in the middle hears its helpers only by polling (1.5-3.5 M against 0.42 M saved) [hypothesis, r57-0418,
  `harness-kit/ORCHESTRATION.md` section 2]; a child session is told when its helpers end [observed].
- **The top's model.** By the letter of r57-0035 a session whose children have children runs on Fable. Its reason is long
  context reasoning over the whole tree; here the top sees only each child's 400-character note and state-file lines, never
  a grandchild's work, and r57-0082 keeps Fable out of this move. A session cannot change its own model [observed,
  r57-0176]. So the top stays on Opus; no question to him.
- **A stays a child in the main checkout** because the level-1 files live there untracked and the gate runs there.

## 4. Own copies, landing, and why not worktrees of a commit
- The brief planned a commit of level 1 on a side line, then a worktree per track. **The migration hook refuses that
  commit** (`.claude/hooks/migration-gate.mjs` rule 3: no commit touching round9/rust or round9/migration while
  `run.mjs --level 1` fails) [observed, reading the hook]. Level 1 fails until A is done.
- So, the floor of r57-0415 (own copies, every landing through the check) is kept this way: C and D each make a detached git
  worktree of `bilal/build` outside Documents (`git -c core.longpaths=true worktree add --detach C:/rust-work/wt-l2`;
  `wt-l3`; 644 MB each, C: has 25 GB) and copy the untracked `docs/program/monitor/round9/rust/` and `.../migration/` from
  the main checkout into it, keeping a manifest of hashes (`C:/rust-work/wt-lN/COPY-MANIFEST.txt`). The checks need the
  repository's layout and git (`checks/lib.mjs` ROOT, TOOL; FM-02 uses git diff), hence a worktree, not a plain folder.
  Sessions stay in the main checkout (hooks, tier hook, successors start there) and edit the copy by path; the migration
  hook matches `round9/rust` in any path.
- **Landing** (one at a time, lock `C:/rust-work/locks/landing`): the track's level passes in its copy; files the track
  did not change are first refreshed from the main checkout; a file changed both in main since the manifest and by the
  track is a hot pair, redone by the track on main's version; then the track's files are copied into the main checkout and
  `run.mjs --level N` runs there (page-driver lock); if it fails, the backup in `C:/rust-work/landings/<track>-<time>/` is
  put back. The commit of each level follows on his word once its gate passes in the main checkout (the hook enforces it).
- **Shared places and who holds them:** `crates/server` and `crates/reader` in main: A (relay). In the copies, C may change
  `crates/server` only for 2.3's policy header and `crates/reader` only for the plan view; D neither. `checks/targets.json`
  and `checks/README.md`: each track edits its own copy; at landing README sections are appended, targets.json entries
  merged by key. `Cargo.toml` members are globbed (no edit); `Cargo.lock` is regenerated offline at landing.
- **Queues and locks: the harness kit's queue** (section 10): heavy commands across the whole tree go through
  `kit-queue` lanes in the main checkout's `.harness/`: `lane-cargo` (capacity 6: every cargo build, check, clippy or test),
  `lane-page` (capacity 1: every run that uses ports 7419 and 9341, so one page run at a time across the tree),
  `lane-land` (capacity 1: landings). The kit's queue ends a timed-out command's whole process tree and keeps order
  [measured: 4 slots at 92 % of perfect, r57-0127, r57-0159]. **Quiet machine:** A's 0.2-part-2 helper writes
  `C:/rust-work/QUIET` at its start and deletes it at its end; no cargo command anywhere starts while it exists.
- **Never** stop, pause or remove a container or WSL (his Docker jobs).

## 5. Width (r57-0414 version 2: a number per resource, run at the smallest)
- Page driver: 1 (lock). Quiet machine: while `quiet` is held, 0 cargo builds (C and D read, plan and write code meanwhile).
- Processor: builders spend 4-10 % of their time building [measured, r57-0173] and 4 at 6-8 jobs averaged 43 % CPU
  [measured]; set **CARGO_BUILD_JOBS=4** and at most **7 cargo builders tree-wide**: A 1, C 3, D 3 (28 jobs on 24 threads,
  bursty) [hypothesis from those two measurements].
- Memory: 15.7 GB free at about 2 GB a builder allows 7; a coordinator reads free memory before each wave and holds starts
  below 3 GB free.
- Disk: 25 GB free; two worktrees 1.3 GB; new target folders (`target-l2-<unit>`, `target-l3-<unit>`) about 1-4 GB each.
  Below 8 GB free, A deletes level 1's finished target folders (`target-reader`, `target-fence`; build output, remade).
- Helpers at once: under 20 in the app [measured, t8-0109]; peak here about 10.
- Tokens: weekly meter line 38 % (section 7); not binding this week by the expected totals.

## 6. Every session and helper: model, tokens, windows, successor
Basis ids in brackets. Limits are a helper's expected need times 1.3 [r57-0038, r57-0173 largest unit 1.49 times its median].
| Who | Kind, model | Expected | Limit | Basis | Context window and successor |
|---|---|---|---|---|---|
| Top | orchestrate, Opus | 13 M (about 45 calls at 220 K plus this turn) | in cap T | measured 219-238 K a call | hands over through RUST-TOP-STATE.md at its window line; successor on his typed turn |
| B design helper | design, Fable high | 8 M | 11 M | hc1-0110 analyse 8.1 M | one helper; checkpoint at 330 K |
| A0 probe session | test, Sonnet | 1.5 M | 2 M | r57-0188 run 1.55 M | one session, PROBE.md tests 1-2 by command line, 3 by his click |
| A child | orchestrate, Opus | 4.8 M (40 calls at 120 K) | in cap L1 | measured per call | one generation expected |
| A: 0.2 part 2 (baseline, F4, F2, and 3.0's go/stop figure) | run, Sonnet | 1.55 M | 2.3 M | r57-0188 | holds `quiet` and `page-driver` |
| A: relay build (answer.rs, the plugin's mod) | build-invariant, Opus | 5.2 M | 6.8 M | fences 5.23 M (state file) | after the probe passes |
| A: gate repair and run (readerCmd, 19 break-its on an unlocked PC, FM-05 test if he approves, C-048/C-049 after his restart) | build-invariant, Opus | 4.4 M | 5.7 M | page-checks helper 4.42 M (state file) | holds `page-driver` |
| C child | orchestrate, Opus | 30 M | in cap L2 | coordinator generations 27.9 and 33.4 M | hand-over at about 250 K; about 2 generations |
| C: 2.0 installs; Wasm note N | run, read, Sonnet | 1.2 + 2.05 M | 1.6 + 2.7 M | 0.1 measured 1.18 M; r57-0188 | first |
| C: 2.0 checks and JS baselines | build-invariant, Opus | 22 M | 28.6 M | plan 10.5 M times 2.1 measured | holds `page-driver` for baselines |
| C: 2.1 layout (two units) and 2.2 page logic | build-invariant, Opus (r57-0087) | 28 + 14 M | 18.2 per unit | r57-0173 via PLAN.md | side by side, own target folders |
| C: 2.3 glue | build-invariant, Opus | 7 M | 9.1 M | PLAN.md | first working picture shown to him |
| C: plan view: reader learns plan-tool changes and step windows; the view in `crates/picture`; its checks and SRS/CHECKS lines | build-invariant, Opus | 7.25 + 14 + 4.4 M | 9.4 + 18.2 + 5.7 M | server 7.25 M; unit 14 M; page checks 4.42 M | only after his yes on B |
| C: 2.4 gate and one review; 2.5 measure | run Sonnet, refute Opus, run Sonnet | 1.55 + 10.6 + 1.55 M | 2 + 13.8 + 2 M | r57-0188, r57-0173 | review names the reviewed folder first; its file avoids the words review and findings |
| D child | orchestrate, Opus | 30 M | in cap L3 | as C | hand-over at about 250 K |
| D: 3.1 (a), (b), (c) | build-invariant, Opus | 21 M each | 27.3 M each | PLAN.md, r57-0173 | side by side once 3.0 says go |
| D: 3.2 switch-over; 3.3 review | run Sonnet; refute Opus | 1.55 + 10.6 M | 2 + 13.8 M | r57-0188, r57-0173 | settings change only on his approve: |

**Sums and caps** (expected; cap = sum times 1.25, rounded; all four approved 2026-11-30, r58-0036; approvals r58-0031 to r58-0035):
- L1 rest: 1.5 + 4.8 + 1.55 + 5.2 + 4.4 = 17.5 M; 129.9 M spent; **cap L1 152 M** (now 143 M: 13.1 M left is under the
  expected rest).
- Cap T (top and B): 13 + 8 = 21 M; **cap 27 M**.
- L2: 30 + 3.25 + 22 + 42 + 7 + 25.65 + 13.7 = 143.6 M; **cap 180 M** (PLAN.md 125 M; the plan view adds 25.7 M, the
  measured coordinator 20 M, the measured check-building 11.5 M).
- L3: 30 + 63 + 1.55 + 10.6 = 105.2 M (3.0's figure is measured inside A's 0.2 part 2); **cap 132 M** (PLAN.md 129 M).
- Whole tree: expected 289 M, caps 362 M less the 129.9 M already spent: 232 M expected to come, about 14 meter points at
  17 M a point (fewer in fact).

## 7. Token windows
- **Weekly line 38 % all models** [computed; replaces the 78 % first put to him, which he questioned on 2026-11-30]:
  the meter can reach 38 % only if every cap of this tree is spent in full (232 M still to come at 17 M a point = 21.2
  points; measured, r57-0170 basis) and his own use runs at its measured 0.10 points an hour to the reset (165 hours,
  16.5 points). Reaching it means the estimate is wrong (fewer tokens a point, or heavier other use), so starts stop and
  the top reports to him. The first figure, 78 %, was only the most the run could take while leaving his own use room; it
  guarded nothing useful, since the run is expected to move the meter about 14 points. Fable's own weekly meter: only B uses Fable (11 M limit). Every coordinator reads `get_usage` in
  a message before each wave (not the same message as the starts) and starts nothing past 38 %.
- **Five-hour window:** its size is not published [quoted, a1-0327]; if a start is refused by a limit, the coordinator
  writes its state and reports to the top; it never waits silently.
- **Context windows:** coordinators hand over at about 250 K through their state file and a hand-over note, then stop;
  helpers checkpoint at about 330 K. A child cannot start its successor [observed]; the top starts it on a turn his message
  began or a side-sessions turn chained to it, else puts a card to him.

## 8. Order
1. **Now, before his answers:** none of the starts (r57-0034); one question call to him (approve:, cap:).
2. **On his answers, same turn:** the top writes the relay's two settings entries (if approved; backup exists at
   `C:/rust-work/probe/user-settings.backup.json`), starts the probe session A0, the design helper B, and children A, C, D.
   A's first helper is 0.2 part 2 (holds `quiet`, `page-driver`). C and D make their copies, read, write types and briefs,
   C runs the installs and the Wasm note; no cargo build until `quiet` is gone.
3. When `quiet` ends: C 2.0 checks (page driver after A's helper), D 3.0 from F2 then 3.1 three units if go; C 2.1 and 2.2.
4. B's picture to him at once; on his yes: the top records a ruling (`tools/journal.mjs`), C adds the view's requirements
   to SRS.md and CHECKS.md ("owner: r57-NNNN") and builds it with 2.3.
5. Landings in the order the levels pass; commits on his word.

## 9. Hooks met before (do not work round a refusal; report it)
First path in a prompt is the piece worked on (creep gate); a migration start names SRS.md, FAILURE-MODES.md, its skills
and a "Deliverable:" line, and only steps PLAN.md has; no `#[allow`, `todo!`, `TODO`, `.skip(` in .rs; clippy before check
counts as a loop; no shell command naming a checks file with ">" (run inside checks/); journal only through
`node tools/journal.mjs`; questions start approve:, cap: or fact:; "merge" in a git command trips a gate (memory note
"Gate tripwires"); every helper start: kind first in its description, the limit line with a basis, a call budget,
`node research-tree/build/tools/tokens-self.mjs "<description>"` at its end; builders set their own CARGO_TARGET_DIR,
CARGO_BUILD_JOBS=4, CARGO_NET_OFFLINE=true; no download without his approve: (r57-0620, r57-0621).

## 10. The harness kit in this tree (his word, 2026-11-30: "use the kit properly")
- **Built here** offline: `harness-kit/rust` with `cargo build --release --locked --offline` (no download), programs in
  `harness-kit/rust/target/release/`. Its hooks are **not** wired into this repository's settings: this repository already
  runs the JavaScript gates the kit's programs were ported from (`.claude/hooks/`, same tests case for case), and wiring
  both would judge every call twice. The gates here read the kit's state lines from `research-tree/build/<NAME>-STATE.md`
  and widths from `research-tree/build/WIDTHS.md` (where this repository's gates look), not from `.harness/`.
- **Used:** `kit-queue` (the lanes of section 4; `K=harness-kit/rust/target/release`, e.g.
  `"$K/kit-queue" --dir C:/Users/User/Documents/projects/harness-engineering/.harness/lane-cargo --capacity 6 --timeout-s 900 -- cargo clippy -p picture`);
  `kit-check` for test files side by side through the same queue; `kit-tokens --project <repository>` for every count
  (helpers per session, once per message id), and `--basis "<what it did>" <helper id>` to keep a finished helper's cost
  as an own basis record for later limits; the state-file lines `Session <8>, kind orchestrate`, `Cap N M tokens`,
  `Meter line 38 %` in each state file; one width line per child in `WIDTHS.md` (C and D: 3 builders, A: 1).
- **Not used, and why:** `kit-unit start/land` makes each unit a git worktree and lands it by merge and commit. Here every
  commit that touches `round9/rust` or `round9/migration` is refused by the migration hook until its whole level passes
  (rule 3, owner-approved design), and `rust/` is untracked, so a unit's worktree would not hold it. Own copies and landings
  are therefore the per-track worktrees and copies of section 4 through `lane-land`. Once a level is committed (his word),
  `kit-unit` still cannot land single units of the next level (each landing commit would fail that level's gate).

## 11. Re-evaluation of 2026-11-30 (the owner: "I disagree with that 14% weekly budget usage ... something is up here")
Replaces sections 3, 6 and 7 where they differ. Found, with what it costs:
1. **The 14 points were a wrong conversion** [measured]. The meter follows fresh tokens (new input, cache writes, output);
   a cached re-read weighs about 1 % (r57-0175). Level 1's 129.9 M held only **5.4 M fresh** (4.2 %; coordinators 1.4 M,
   helpers 3.9 M; script `tools/count-session.mjs` with cache reads left out). Its "17 M a point" divided all tokens by a
   meter rise that his improvement round was moving at the same time ("mostly his other use", r57-0091). So the points of
   this run are not known; they are measured on the first wave (meter before and after, nothing else of his running if he
   can say so), and the stop line is then set from that rate.
2. **Three middle coordinators** (L1, L2, L3 child sessions, 30 M each priced) repeat level 1's largest sink (coordinators
   61.3 M, 47 % of the level), and each child's every idle turn wakes the top as well: two windows paid per event.
   **Now flat:** the top starts every helper itself (about 20 helpers; under 20 at once), hands over through its state file
   at its line (one successor expected). Expected 15 M for the coordinator in all, against 73 M [hypothesis: about 90 calls
   at about 150 K].
3. **Coordinators re-reading the requirement files** (SRS, CHECKS, FAILURE-MODES, PLAN: about 36 K tokens) on every call:
   the briefs said to read them. Now the top reads only its rows of PLAN.md; helpers read the rest (the migration hook gives
   each migration helper the floors anyway).
4. **Two reviews** (21.2 M): each level's gate (`run.mjs`: parity with today's tool on frozen data, break-it tests that
   must fail on a damaged copy) is the stronger check that caught what reviews missed (t7-0100 to t7-0103); level 1 went
   without one on his word (r57-0096). Dropped for levels 2 and 3, the gate decides, as for level 1.
5. **Check building priced at 2.1 times** level 1's: that figure holds a night of page runs that failed only because
   Windows was locked (r57 state file, step 0.4). Now plan plus a third (14 M); every page run first checks the PC is
   unlocked.
6. **Builders priced from the plan** although level 1's builders came in at 0.83 of it: now at 0.83 [measured, one level].
7. **Level 3 rebuilding hooks the kit has already ported** (6 of the 11): two units, not three (35 M) [hypothesis;
   re-priced by its builder after a look].
8. **Fresh tokens** (the meter): a helper's cache lasts 5 minutes and each lapse re-writes its window (about 154 K
   fresh, t9-0102). Long runs (the 40-minute page break-its, baselines, landings) go to a small Sonnet run helper, never
   wait inside an Opus builder; shell calls stay under 240 s.
Nothing of the deliverables is cut: every row of PLAN.md levels 1 to 3, the plan view, the level gates as defined.

**New figures** (to come, all tokens; caps = 1.25 times, under the approved caps, r58-0036):
| Part | Expected | Cap |
|---|---|---|
| Level 1 rest (probe 1.5, 0.2 part 2 1.55, relay 5.2, gate 4.4) | 12.7 M | 146 M in all (129.9 spent) |
| Picture (design helper) | 8 M | in the top's cap |
| Level 2 (installs and note 3.3, checks 14, 2.1 to 2.3 40.7, plan view 22, gate and 2.5 3.1) | 83 M | 104 M |
| Level 3 (3.1 two units 35, 3.2 1.6) | 36.5 M | 46 M |
| Top coordinator, both generations, with the picture | 23 M (+ 8.3 M spent by 5fad4d6f) | 39 M |
| **Whole rest** | **155 M** (was 232 M) | |
Meter line until the first measurement: **28 %** (the caps to come at the worst rate seen, 17 M a point, plus his own use
to the reset, 16.5 points); after it, recomputed from the measured rate.

## 12. Parallel set-up with the kit (the owner, 2026-11-30: "set that up properly ... get this done quick"; r58-0037)
Replaces section 4's per-level copies and the per-level widths. The kit's measured method: own copies (git worktrees),
a skeleton change first, one landing order through the check: **7 builders at once on shared files, 25 landings, 20 landed,
3 undone by a failing check, 2 stopped by a conflict, none silent** [measured, r57-0128, `harness-kit/parallel/SPEEDUPS.md`].
**Wave 0** (about 1 hour; nothing of it builds Rust while `C:/rust-work/QUIET` exists):
- 0.2 part 2 (run, Sonnet; holds QUIET), the probe session, the design helper, level 2's installs and Wasm note.
- **Set-up helper** (build-invariant, Opus; its prompt names "owner: r58-0037" and "owner: r58-0034"): (1) the migration
  hook's commit and merge rules apply only on `bilal/rust-move`, `bilal/build` and `main`; `u/*` and `build` pass; cases
  added to its test file both ways; the FM-05 "reset --hard" case added (r58-0034); (2) `.harness/kit.json` for this
  repository: `copies_dir` `C:/rust-work/units` (outside Documents, FM-07), `landing_branch` `build`, `unit_prefix` `u/`,
  `queue_slots` 6, the landing check = clippy and `cargo test` of the touched crates plus `run.mjs --only` that unit's checks
  that need no page (page checks run at the level gates only); (3) the base: today's untracked `round9/rust/` and
  `round9/migration/` committed on `build` (made from `bilal/build`; work in progress, allowed now); (4) one throw-away unit
  through `kit-unit start`, `land`, then removed: proves start, land and undo here; (5) disk: if a full worktree (644 MB)
  times the units passes 60 % of the free disk, sparse worktrees (`docs/program/monitor`, `.claude`, `tools`,
  `harness-kit`) once a sparse copy passes `run.mjs --level 1 --only` the no-page checks; else delete level 1's finished
  build output (`target-fence`, `target-reader`, 3.2 GB).
**Wave 1** (when the set-up lands and QUIET is gone): every unit a kit unit, started together:
| Level | Units (each one builder in its own copy, `kit-unit start <name>`) |
|---|---|
| 1 | `relay` (after the probe), `l1-gate` (readerCmd, break-its through lane-page by a Sonnet run helper) |
| 2 | `l2-skel` first (crates/picture and glue: Cargo.toml, modules, types, signatures; 30 min), then side by side `l2-checks` (2.0 checks and baselines), `l2-layout-a` (rails, wrapping, tracks), `l2-layout-b` (labels, hit zones, the draw list), `l2-logic` (2.2), `l2-glue` (2.3 against the skeleton) |
| 3 | `l3-skel` first (crates/hooks, one program, the hook list read from `.claude/settings.json`), then `l3-kit` (the six hooks the kit has ported), `l3-guards`, `l3-migration` (the migration hook), `l3-rest` |
| view | after his yes: `pv-reader`, `pv-view`, `pv-checks` |
- **Same files:** allowed. The skeleton units give each later unit its own modules (one file per hook, per layout part), so
  most landings touch different files; only skeletons add dependencies (`Cargo.lock`).
- **Landing:** `kit-unit land <name>`: merge into `build` in the landing copy, the landing check, undone if it fails
  (exit 1); a conflict (exit 2) means rebase the unit's copy on `build` and land again. One landing at a time (the kit's
  lock). A level is done when `run.mjs --level N` passes on `build` (page lane); then its commit on `bilal/rust-move`.
- **Width:** about 12 builders at once at the peak; under 20 helpers (count gate); cargo through `lane-cargo` (6 slots,
  4 jobs each); memory about 2 GB a compiling builder (15.7 GB free); units of one crate share one target folder
  (`C:/rust-work/target-<crate>`) so dependencies compile once; the page lane (1) is the one serial part, so page runs are
  few: baselines once, each level gate once. Widths: L1 2, L2 5, L3 4.
- **Time** [estimate from level 1's log, builder units took about 1-2 hours each]: wave 0 about 1 hour; skeletons half an
  hour; the units 1.5-3 hours side by side; landings and level gates about 1.5 hours. **About 5-6 hours of running for the
  three levels**; the plan view about 2 more hours after his yes, overlapping. Tokens: side by side changes the total only by
  redone work (r57-0414): about 155 M plus a few per cent for conflicts and undone landings.
- **His part:** the probe's click (test 3), the restart for Windows Sandbox at a quiet point, the picture's yes, the
  approve: of the hook switch-over (3.2).

## 13. Time and helper life-cycle, recomputed (the owner, 2026-11-30: "after maximizing parallelism, there's still 5 to 6 hours running. That is a bit odd"; skills "only allotted to the helpers that need them, and once their work is done, the helpers are destroyed")
Corrects section 12 where they differ.

**Why section 12 said 5-6 hours** [measured, `research-tree/build/tools/helper-durations.mjs cf4dea8a-... c448ee79-...`]:
it took "1-2 hours a builder unit" from level 1's coordinator log, which counted waits on him and the night of page runs on
a locked PC. Level 1's 19 helpers, from their own transcripts: builders took 14-28 minutes for 4-9 M tokens (median about
4 minutes a million); the longest 61 minutes (8.9 M) and 115 minutes (7.8 M, the locked-PC page runs).

**What sets the clock** [computed from those figures; one level measured]: the chain of dependent work, not the width. The
kit's own run (`harness-kit/parallel/SPEEDUPS.md`) lasted 547 minutes with 7-8 helpers at once for only 36 of them. Here
the chain is: set-up (about 30 min; everything waits for it) -> level 2 skeleton (about 15 min) -> the longest level 2
unit -> its landing -> level 2's gate with its page checks (about 40 min; the 29 page tests took 42 min, measured) -> commit.
1. **The restart for Windows Sandbox before the new top starts.** Its program is still absent: the switch-on of
   2026-11-25 waits on a restart. Later, a restart kills every running helper. If `C:/Windows/System32/WindowsSandbox.exe`
   exists at the top's start, it was done.
2. **Skeletons are written in wave 0** while QUIET stands (writing needs no cargo); they compile and land as soon as QUIET
   is gone.
3. **No unit on the level 2 chain over about 9 M expected** (about 35 min at the measured rate). `l2-checks` (14 M),
   `l2-layout-a`, `l2-layout-b`, `l2-logic` (about 11.6 M each) and `pv-view` (11.6 M) are each cut in two by files at
   their skeleton (`-1`, `-2`). Level 1 and level 3 units (at most 8.8 M) stay as they are: their gates have no long page
   runs, so they are off the chain. Cost: about 2.5 M tokens a cut, nearly all cached re-reads of each new helper's fixed
   reading, so about +12 M tokens and +0.3 M fresh; saves about 30 min on the chain.
4. **The top lands, in the background; builders never wait in the landing lane.** A builder ends with its unit committed
   in its copy and reports. The top runs `"$K/kit-unit" land <name>` as a background shell, one at a time (the kit's lock).
   The top's cache lives an hour, a helper's 5 minutes (`harness-kit/ORCHESTRATION.md` section 7: 296 lapses at about
   154 K each). On exit 1 (undone) or 2 (conflict) a fresh repair helper gets the unit's copy and the failure's last 40 lines.
5. **Landing capacity is measured, then kept.** The set-up's throw-away unit gives one landing's time S. Builders at once
   are at most (S + Z)/S, with one landing lane and Z about 35 min a unit (c1-0300): S = 3 min gives 12, S = 5 gives 8.
   Past it, units wait to start, not to land.
6. **What waits on him comes first:** the picture and the probe's click in the first hour, so his answers come while
   builders build. The plan view's units start on his yes and share level 2's gate.
**New estimate: about 3 hours of running for the three levels** (2.5 if nothing is undone; 3.5 if landings are slow or two
repairs are needed), the plan view inside it if his yes on the picture comes in the first hour [computed from one level's
helpers]. Widths: L1 2, L2 13 (nine level 2 units after the cuts, four plan view units), L3 4; all at once at most the
landing number of point 5 and the count gate's 20.

**Helpers get only what they need and end when done** (checked 2026-11-30):
- **The Rust skills are files, not installed skills** (SKILLS.md section 2: vendored copies, 185 K bytes in all, with
  sources and licences). No session sees them unless its brief names them. Each brief names only its unit's: **R** (SKILL.md
  with chapters 4 and 5, 26 K bytes; chapters 1 and 2 only when needed) every Rust builder; **M** (the Microsoft excerpt,
  23.5 K bytes) Opus builders of levels 1 and 3; **P** (Tauri patch) `l2-glue` only; **N** (the Wasm note of step 2.0) the
  level 2 picture units and `pv-view`; C, S, W none (their steps 1.4 and 1.5 are done). The design skills (ux-designer,
  ui-ux-pro-max, dataviz) only the design helper.
- **Helper kinds:** `lean-build` for builders, `lean-run` for runs, `lean-read` for the Wasm note: level 1 used them, 17-18 K
  tokens at the first call (measured). `general-purpose` only for the design helper (it loads the dataviz skill).
- **Ended when done:** an Agent-tool helper's window is dropped when it returns; only its report reaches the top. Reports
  under 150 words. A finished helper is never revived with SendMessage (after 5 minutes its whole window is written again);
  a repair is a fresh helper. The probe session is archived on his yes when the relay test is done.
- **The top's window:** one brief (pointing at files, under 1.5 K tokens) and one report per helper, about 30 units, about
  75 K in all; hand-over at its line as before.
7. **Page checks side by side** (the kit's first lever on a shared check, shorten the run: `harness-kit/parallel/SPEEDUPS.md`,
   "The test suite", files run in parallel through the queue). The set-up helper makes the page checks take their server
   and browser ports from their lane slot (slot 1 keeps 7419 and 9341; the others take free ports, never 9342), and
   `lane-page` gets capacity 3. Expected: the 42-minute page run becomes about 15, at level 1's gate, the baselines and
   level 2's gate [computed, assumes memory for three headless Edge instances: about 1 GB each of the 15.7 GB free].
