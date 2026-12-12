# The run of the Rust move: schedule and enforcement (2026-11-30, evening)

This is the one document the top follows. It replaces the order, the units and the times of `RUST-ORCH.md` sections 8, 12
and 13 and the hand-over sections of `RUST-TOP-STATE.md`; the numbers, caps and approvals of `RUST-ORCH.md` sections 2, 9, 10
and 11 stand. **His words outrank it** (`briefs/RUST-ALL-LEVELS.md` section 1, and these of 2026-11-30, in full):

> "Even 3 hours doesn't look like maximum speed up to me. Okay, that is it. It's still, I think you're being insufficient
> with this. I need you to like be proper and thorough with this. We have so many algorithms imported from so many papers,
> so much stuff that we've done. Even after that, if we're having to spend 3 hours on this, it's ridiculous. Without
> compromising on quality or stuff like that, or cost, by the way. Secondly, there has to be some way to enforce these
> things. If we're not enforcing it, there is no way to tell if it's actually working or not, if it actually uses the
> harness or not. That is a big problem. I think it's a flaw even in the harness kit itself."

Read for it, in full, by the session that wrote it: `harness-kit/parallel/DECISION-RULE-v2.md`, `harness-kit/ORCHESTRATION.md`,
`harness-kit/parallel/SPEEDUPS.md` (the two measured runs), `research-tree/build/ENFORCEMENT-TABLE.md`, the plan gate's and
count gate's headers, `kit-unit`'s header, PLAN.md's rows of levels 2 and 3, `checks/run.mjs`.

## 1. What limits the clock (decision rule v2, step 1: a number per resource; step 2: run at the smallest)

| Resource | Its number here | Basis | What is done about it |
|---|---|---|---|
| **The page checks** | one at a time today (fixed ports 7419 and 9341). One level's page run took 901 s (run of 2026-11-24), the 29 page tests 42 min. Level 1's gate, level 2's baselines, level 2's gate and the plan view's checks in a row: over 2 hours | measured | **The longest chain of the whole run, and the earlier plans missed it.** Four lanes: the server already takes `--port` (`crates/server/src/app.rs`), the driver's Edge port becomes a setting, the page suite runs in four shards (the kit's measured lever: 596 s to 120 s by running files side by side, r57-0159). Expected: 15 min becomes about 5, 42 becomes about 12 |
| The app | 20 helpers at once, helpers of helpers counted | measured, t8-0109 | units are cut so about 20 run together; no child sessions (their coordinators cost more than the 10 minutes they save, r57-0418) |
| Ready work | 12 pieces in the preparation; about 24 units after it | this plan | everything ready starts in one message (r57-0006) |
| Cargo's lock | **units that share one build folder run their cargo calls one at a time** (cargo locks the build folder). Section 12's "one build folder a crate" would have put level 2's units in a queue | how cargo works | one build folder a unit, copied from the skeleton's warm one, so dependencies are still compiled once |
| Processor | 24 threads; `lane-cargo` 6 slots of 4 jobs | hypothesis (4 slots measured for Node tests, r57-0159) | measured in the first 10 minutes of the units: if the median wait in the lane passes 30 s, 8 slots of 3 jobs |
| Memory | 15.7 GB free, a compile 1-2 GB | estimate | the lane bounds compiles at once |
| The landing check | one landing at a time (the kit's lock); a landing runs only its unit's named tests, side by side. Workers it can feed: (S + Z)/S (c1-0300): S about 1.5 min, Z about 25 min gives 17 | computed; S measured at the first landing | a lander script lands units in the order they finish; no session waits in the queue |
| The top's own turns | one at a time, about a minute each | observed | fewer wakes (decision rule step 9): every start of a phase in one message; landings by the script; the top wakes for a finished helper, a failed landing or the end |
| Token windows | fresh tokens are about 4 % of all (level 1: 5.4 M of 129.9 M); the 5-hour window's size is not published (a1-0327) | measured, quoted | the meter is read before each phase; its rise over the preparation gives points a phase; if the units do not fit before the reset, they go in value order and the rest at the reset (decision 1 and 2 of the rule) |
| The owner | four moments: the restart, the relay's click, the picture's yes, the approve: of the hook switch | this plan | all asked in the first 40 minutes, while builders build |

## 2. The schedule (clock from the top's first message; computed, one level's helpers as the basis: about 4 min a million tokens)

| Phase | Clock | What runs | What ends it |
|---|---|---|---|
| **A. Preparation** | 0:00-0:30 | 12 pieces at once (section 3). Nothing compiles for the first 20 minutes: the timings need a quiet machine | every piece handed back |
| A to B | 0:30-0:38 | one script: the base through the kit (`kit-unit start base`, the Rust and migration folders copied in, committed, `kit-unit land base` with the workspace build as its check: this also measures S), then `kit-unit start` for every unit and its build folder copied from the skeleton's | the copies exist |
| **B. Units** | 0:38-1:15 | about 24 units, 20 at once, none over about 6 M expected (about 25 min); landings by the lander as they finish; each level's gate starts the moment its last unit lands (level 3 and level 1 first: their gates are short) | every unit landed |
| **C. Gates and repairs** | 1:15-1:50 | level 2's gate on four page lanes; one repair round (the kit's own run: 3 of 25 landings undone, 2 conflicts; a done claim was wrong for 7 of 20 units, t7-0100: the gates are what catches it, so they are not cut); the repaired checks run again | each `run.mjs --level N` exits 0 on the landing line |
| **D. Level commits** | 1:50-2:00 | the three commits on `bilal/rust-move` (the migration hook takes the recorded pass of these exact files; no second run) | done |
| Plan view | from his yes | its four units and its checks; inside the two hours if his yes on the picture comes by about 0:50, else about 30 minutes after his yes | its checks pass |

**About 2 hours for the three levels** [computed]. What it rests on, each seen in the run's report (section 4): the page checks
really run four at a time; one repair round, not two; his four answers within minutes. Why not less: the units phase is
bounded by the app's 20 helpers (about 420 helper-minutes of building: 21 minutes even if packed perfectly); the gates and
one repair round are the quality of the result; the first 30 minutes are the reading of 120 K bytes of today's JavaScript
that the cut into units rests on, and the timings that need a quiet machine.

## 3. The pieces

Helper types: `lean-build`, `lean-run`, `lean-read`; the design helper `general-purpose`. Descriptions start
`<kind>: Rust <id>`. Every brief: `Deliverable:` first, the unit's rows of PLAN.md, SRS.md and FAILURE-MODES.md by name (the
migration hook asks for them) with **only the unit's own rows to read**, its skill files by letter (RUST-ORCH section 13
list), the limit line with its basis, a call budget, shell calls under 240 s, a hand-back under 150 words written last.

**Phase A (all at once):**
| Id | Kind, model | Expected / limit | What |
|---|---|---|---|
| A-scope | build-invariant, Opus | 3.5 / 4.6 M | the migration hook's commit rule only on `bilal/rust-move`, `bilal/build`, `main` (owner: r58-0037); the FM-05 "reset --hard" case (owner: r58-0034); tests both ways |
| A-gate | build-invariant, Opus | 5 / 6.5 M | the unit gate, section 4 rules U1 to U4 and U6, with its test file |
| A-floor | build-invariant, Opus | 2.5 / 3.3 M | the floor, section 4 rule U5, its own file and test file |
| A-tools | build, Sonnet | 1.5 / 2 M | the lander script and the run report (section 4), `.harness/kit.json` (copies outside Documents, landing line `build`, units `u/`, the landing check per crate), the A-to-B script, the disk count (sparse copies if full ones pass 60 % of the free disk) |
| A-lanes | build-invariant, Opus | 5 / 6.5 M | page checks on four lanes: ports from the lane slot (never 9342), the page suite in four shards, `lane-page` capacity 4; no check body changed (FM-02); proof: level 1's page suite gives the same results on one lane and on four |
| A-time | run, Sonnet | 1.55 / 2.3 M | step 0.2 part 2 with F2 first (step 3.0's go or stop within 10 minutes), holding `C:/rust-work/QUIET` |
| A-skel-layout | build-invariant, Opus | 3.5 / 4.6 M | level 2's layout skeleton from `draw.js`: modules, types, signatures, **and the cut into units by its own function groups, each unit with a JavaScript oracle for its own output**; a group with no callable oracle stays with its caller. Writes one row file a unit |
| A-skel-logic | build-invariant, Opus | 3 / 3.9 M | the same for the page logic of `app.js` and for the glue |
| A-skel-checks | build-invariant, Opus | 3 / 3.9 M | level 2's checks and baselines cut into units; the baseline runs listed for the page lanes |
| A-skel-hooks | build-invariant, Opus | 3 / 3.9 M | `crates/hooks`: one program, the shared reading and printing code, one module a hook; one unit a hook (PLAN.md's 11; the six the kit has ported are small take-overs; a hook over about 6 M is cut by its rule families) |
| A-picture | design, Fable high | 8 / 11 M | the plan view's proof of concept (`briefs/PLANVIEW-POC.md`) |
| A-note, A-install | read, run, Sonnet | 2.05 + 1.2 / 2.7 + 1.6 M | the Wasm note; level 2's installs exactly as r58-0031 |
Beside them: the relay server and the probe session (`RUST-TOP-STATE.md` has the call).
Skeleton writers write for 20 minutes and compile when QUIET is gone. They work in the main checkout, in new folders only.

**Phase B:** level 1 `relay` (after the probe), `l1-gate`; level 2 the units the three skeleton writers cut (about 9);
level 3 one unit a hook (11, if step 3.0 says go); then the plan view's four on his yes. Units over about 6 M expected are
cut in two by their skeleton writer. A unit ends with its work committed in its copy, its own tests passing there, and a
file `C:/rust-work/units/_ready/<unit>` naming its test files; the lander takes it from there.

**Tokens** (expected, all tokens): the units as `RUST-ORCH.md` section 11 (the same work, cut finer: about +10 M of fixed
reading, taken back by briefs that name only a unit's own rows); new: the gate, the floor, the tools and the page lanes,
14 M. **About 170 M to come**, under the approved caps (16 + 104 + 46 + 39 = 205 M; r58-0036), so the top's state file
carries `Cap 205 M tokens` for the flat tree. Fresh tokens about 7 M. Meter line 28 % until the preparation has measured it.

## 4. Enforcement: what refuses a break, and what proves the method ran

The gap, in the record's own words (`ENFORCEMENT-TABLE.md`, ruling 0006, "what can run together starts together"):
"written ... the plan gate's width is a ceiling, not a floor". Every gate here and in the kit refuses too much (the 21st
helper, a start past the cap, a window past its line). Nothing refuses too little, nothing holds a builder to its copy, and
nothing reports how wide a run really was: the kit's own run had 7 at once for 36 of 547 minutes and nobody saw it until
the log was read afterwards. Built in phase A, before any unit starts:

| Rule | Refused at | From what | Cannot see |
|---|---|---|---|
| **U1** a builder is a planned unit: its row exists (`research-tree/build/rust-plan/<unit>.json`), kind and model as the row, the units it needs have landed, no second helper for it, its prompt names its copy as `Deliverable:`, its row's skill files and no other, its row's limit | the helper's start | the row files, `kit-unit list`, `landings.jsonl`, the count gate's files | a wrong row |
| **U2** no building of the Rust folders outside a unit | the helper's start | the prompt's paths | a helper whose prompt hides the path |
| **U3** a unit's helper writes only in its copy, its build folder and its hand-back file | Write and Edit | the helper's id to its unit (the gate's own log) | writes through the shell: these never land (only the unit's branch does) and the report lists any change in the main checkout |
| **U4** the landing line moves only through `kit-unit land` | a shell command that commits, merges or resets on `build` | the command and its folder | a script that hides the git call: the report compares every commit on `build` with `landings.jsonl` |
| **U5 the floor** the top cannot end a turn while a unit is ready (its needs landed, not started, not held) and a slot is free (under 20, under the lane's number) | the top's Stop (the app forces it to go on, at most 8 in a row) | the row files, the count gate's files, lines `Hold <unit or all>: <reason with a number>` in the top's state file (the meter line, the cap, QUIET, waiting on him) | a hold written without cause: every hold is in the report |
| **U6** a finished helper is not revived; a repair is a fresh helper | SendMessage | the count gate's files | none |
| **The run report** `research-tree/build/tools/run-report.mjs`: from the gates' logs, `landings.jsonl`, the lanes' logs and the transcripts, never from a session's account: helpers running minute by minute against ready units (the minutes a ready unit waited with a slot free), each unit's clock and tokens, landings landed, undone and in conflict with their waits, commits on `build` that are not landings, changes outside copies, every hold, the whole clock against section 2. One page for him (a lane a unit over time), the numbers behind it as a file | after each phase and at the end | the logs | what was never logged |

All of it acts only while `research-tree/build/rust-plan/` exists and only on this run's top and its helpers; for every other
session it lets the call through and logs an error (his other sessions are never blocked). They are wired in
`.claude/settings.json` by the top when A-gate and A-floor hand back with their tests passing (his word above is the word
for it). **The kit:** the same three things are missing there; they go into the kit as programs after this run has shown
them working (level 3 ports this repository's hooks to Rust, the new ones with them).

## 5. The top's steps (an Opus session, kind orchestrate, opened by him after the restart)

1. `RUST-TOP-STATE.md`: put its own `Session <first 8>` line, `Cap 205 M tokens`, `Meter line 28 %`. Check that
   `C:/Windows/System32/WindowsSandbox.exe` exists (if not, tell him: level 1's two sandbox checks then wait for a restart
   at the end). Start the relay server if port 7459 is silent. Read the meter in a message of its own.
2. Phase A: every piece of section 3 in one message, and the probe session. Write the rows of the units known now (level
   1's two, the prep pieces) as row files. Ask him for the relay's click when the probe says ready.
3. When A-picture hands back: show him the three screenshots; on his yes record it (`node tools/journal.mjs`, prefix r58)
   and start the plan view's units when their copies exist.
4. When A-gate and A-floor hand back: wire them; from here the floor holds the top to this plan.
5. When all of phase A is back and QUIET is gone: the A-to-B script as one background command; read the meter; then every
   ready unit in one message, the lander as a background command. Refill a free slot at each wake.
6. A failed landing or gate check: a fresh repair helper with the unit's copy and the failure's last 40 lines.
7. A level's gate passes on `build`: its commit on `bilal/rust-move` (r58-0035), level 1 first. Nothing pushed.
8. Step 3.2 (the hook switch) only on his approve:. Then the run report as a page, and the report to him.
Tripwires: `RUST-ORCH.md` section 9. A hook's refusal is never worked round: it is written in the state file and told to him.
