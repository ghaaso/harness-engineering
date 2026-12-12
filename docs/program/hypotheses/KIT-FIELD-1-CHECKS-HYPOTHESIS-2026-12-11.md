# The check for every place, taken through its field: a reasoned hypothesis (11 December 2026)

> **Read with `research-tree/build/KIT-CURRENT-FACTS.md` (note added 11 December 2026).** The figures in this file were worked out before the teammate's raw logs were measured, and were not computed again. Measured since on kit v3: the second model's look takes 5.7 s at the median and 7.6 s at the mean, not the fitted 33 s; a wave's own time is 84 s, not 29 s; each failed round failed on one place left without an accepted change, whose old text no longer built against the plan; accepted places always fitted (0 misfits in 1,005). Where this file and that one differ, that one is the later.

Written by session e292148f (field session F1; kind analyse, Fable). His words are in
`research-tree/build/briefs/KIT-BOTTLENECK-FIELDS-2026-12-11.md`, section 1, and outrank this file. State file:
`research-tree/build/KIT-FIELD-1-STATE.md`. Decisions D184 to D193 continue the kit's own numbers.

**Standing. A design on paper and a formula's arithmetic. Nothing was built, no model was called, no codebase was
run, and he has not passed it.** Every number is marked: [m] measured by the teammate's report; [c] computed by a
program; [fit] fitted to the kit v3 runs; [assumed]; [quoted] with its source; [mine] this session's reasoning. A
figure of the formula is an estimate, not a test.

Not reached by a graph of thoughts: one session read the teaching material itself, named the classical problem, took the decisions in the order of section 4 and computed the gain with one small program; no separate thoughts were generated or scored.

The learning notes behind every decision: `docs/program/learning/MECHANISMS-BUILD-AND-TEST-SELECTION.md` ("the
notes", with entry numbers). Program and output: `kit-sandbox/scripts/v2/formula/fields/F1/f1-checks.mjs`,
`kit-sandbox/runs2/formula/fields/F1/f1-checks.md`.

## 1. What was asked

To take one bottleneck of the kit, the test run for every place (with the whole check of each round, the scan and
each round's copy), to the field of computer science it belongs to, learn that field from teaching material at least
as wide as the problem, and solve the bottleneck from the principles that carry over, with the gain computed through
the repaired formula.

## 2. The answer in short

1. **The field and the classical problem.** Build systems and incremental computation. The problem is rebuilding
   with the least work: run a task at most once, and only if something it depends on changed (notes 1.2). The kit's
   check, as designed and as built, is that field's own counterexample, the build with no memory: a test that reaches
   several changed places is run again for each of them and for each of their tries.
2. **The mechanism carried over.** The job's checks are one build. The changed places are its inputs. A place gets a
   fast check of its own text alone, against the plan's outlines, in a worker that stays up. Every test is a task
   that runs once, when all the changed places it reaches are in, on the state that holds them all; its verdict goes
   back to those places by the map of which test reaches which place. The whole check runs once, on exactly what is
   handed back, as now.
3. **The gain by the formula** [c; the fast check's 0.3 to 3 s is assumed]. At 3,000 places the slot work falls from
   47,000 to 67,000 slot-seconds to 3,400 to 4,800 on three of the four kinds of job. Four slots then feed 127 to 167
   lanes where they fed 9 to 12. At 50 lanes and four slots the speed-up goes from 0.25, 0.58, 2.47, 0.82 to 0.59,
   1.54, 2.45, 2.40: four slots now do what sixteen did. Where sixteen slots were already assumed it goes from 0.54,
   1.35, 2.49, 2.00 to 0.59, 1.55, 2.48, 2.43. On a job that takes the plain session six hours, at 50 lanes and four
   slots: linked places 595 to 200 minutes (from 232 minutes lost against the session to 151 saved); places that
   need thought with slow checks 417 to 141 (from 77 lost to 199 saved); many like places 1,320 to 442, still 80
   slower than the session.
4. **What it does not move.** Jobs whose checks are already quick (2.47 to 2.45). Jobs of like places, which are
   lost on the lanes. A codebase whose tests are slow and reach everything: on the 57 counted large jobs the median
   goes from 0.39 to 0.48 at sixteen slots and from 0.17 to 0.46 at four (session at 7 s a place), and Black stays
   near 0.24, because every round still owes a few runs of a suite of 424 s.
5. **What it costs.** No tokens. Nothing faulty handed back is kept by construction: the whole check on the exact
   result stays. The risk is time: a verdict comes later for a place that shares its tests, and blame among several
   places can be wrong. If the share of places left in a round doubles, about a seventh of the gain is lost.
6. **Not known.** The fast check's seconds on any codebase; how many tests reach more than one changed place; whether
   late verdicts raise the share left; how often the map of reach misses.

## 3. The bottleneck in the field's terms

As built on f1: 1,377 checks at a median 14.3 s in four slots, 82 of the 162 minutes of writing [m]; each check a
build and the tests of the place's package on a frozen copy with that one change. The whole check of that codebase
takes 43.4 s [m]: one place's check costs a third of checking everything. The tests that reach one place take 6 to
13 s on Hono, 38 to 167 s on Vue core, 285 to 338 s on Black; a change's places checked one by one cost two to three
times one run of the union of their tests [c, `REACH.md`].

By the field's law the same work is one fast check for each written version of a place and one run of each reaching
test for each state that has to be judged. On f1's own counts that is about 1,440 fast checks and three runs of the
whole check a round: about 26 slot-minutes at 1 s a fast check against 328 [mine: arithmetic on her counts; the
second is assumed].

The scan is not this field's: its 145 s are waves of small model requests (state file). What programs make before
the plan is (D192).

## 4. The graph of decisions, and the decisions

D184 (what kind of thing the check is) decides D185 (the fast check of a place) and D186 (when a test runs). D186
needs D187 (the map of reach) and decides D188 (a failing test) and D189 (the whole check). D185 and D186 decide D190
(the slots). D185 and D189 decide D191 (copies). D187 and D189 decide D192 (what is made before the first place).
D185 to D192 decide D193 (the gain, the floor, the costs, the measurements).

### D184. The check is a build over the job's changes, not a server with one service time

**Depends on.** His words; the formula's term B = n v_c s / c; the record's c1 series; notes 1.1 to 1.3, 5.1, 6.

**Alternatives.** (a) Keep the check as a server of fixed time s for each place and act on the queue: more slots, a
shorter run, batches of places (the c1 series; the formula's own view). (b) Treat the checks of a job as one build:
places as inputs, the type check of each place and every test as tasks with their own dependences, run by the field's
two rules, at most once and only if an input changed. (c) Drop the per-place check and keep only the whole check.

**Ruled out.** (a) alone: it leaves the work itself untouched; more slots are more machine, and a batch is weighed
in D186. (c): a round of n places would learn of every fault at its end; the formula's share left would then be the
whole failure share of a write, not 0.33 % (D186 gives the law).

**Choice.** (b), with (a)'s queueing kept for sizing the slots (D190).

**Why.** A build is any store in which some keys are computed from others (notes 1.1); test results are such keys.
Minimality is the field's reason to exist (notes 1.2), and its counterexample is the build that recomputes a key once
for every key that depends on it. The per-place check is that build: a test reached by k changed places runs k times
and again for each try, on a state that holds one of the k (notes 5.1). The c1 series held the queueing side and did
not open the check (notes 6).

**Rests on.** record: `docs/program/learning/MECHANISMS-BUILD-AND-TEST-SELECTION.md` ;
record: `research-tree/build/units/formula-paper/REPAIR.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/REACH.md`

**Refuted if.** On real jobs nearly every reaching test reaches one changed place only: then the per-place check
already is the minimal build and only D185 is left to gain.

### D185. The fast check of a place: its own text against the plan's outlines, in a worker that stays up

**Depends on.** D184; the final design's template (outlines written first, applied as stubs that build); notes 1.4,
1.5, 1.10, 1.11.

**Alternatives.** (a) Build and test the place's package from a fresh process on a copy (as built). (b) Type-check
or compile the unit that holds the place, against the base, the plan's outlines and the texts accepted so far, by a
checker process kept up for each slot, with one cache of results keyed by content shared by all slots. (c) No check
by a program before the tests.

**Ruled out.** (a): it pays the start-up and the dependents' rebuild at every visit (notes 1.10), and rebuilds what
did not change. (c): the cheapest rejecting check would be skipped; a name that does not exist would be found by a
test run of many seconds.

**Choice.** (b). The slot visit of a place is the fast check alone. Its time s_f is measured on each codebase before
a job: the warm check of one changed unit, median of 50 places. The formula takes 0.3 to 3 s, centre 1 s [assumed].
Where the language has no checker, it is the parse and the check of names the design already makes.

**Why.** The plan fixes every outline before any place is written, and a place of kind body does not change its
outline. That is early cutoff by construction: when a task's result is unchanged, what depends on it need not run
again (notes 1.5). So a body's check does not reach its users, and its cost follows the size of the unit, not of the
codebase. A worker that stays up pays its start-up once (notes 1.10); a shared cache keyed on content is safe for
tasks that are functions of their inputs (notes 1.4, 1.6). The toolchains already hold the parts (notes 1.11).

**Rests on.** record: `docs/program/learning/MECHANISMS-BUILD-AND-TEST-SELECTION.md` ;
record: `harness-kit-final/ARCHITECTURE.md` ;
assumption: s_f of 0.3 to 3 s is not measured on any codebase; a worker that keeps state can leak it between
requests (notes 1.10), so a worker is started again after a failed check of form or a crash.

**Refuted if.** The warm check of one changed unit takes more than about 3 s at the median on a target codebase (at
50 lanes four slots then bind again: section 6); or its verdict differs from a cold build's on more than a few of
1,000 places.

### D186. A test runs once, when every changed place it reaches is in, on the state that holds them all

**Depends on.** D184; D185; his view on grouping (brief, section 1); notes 1.7, 1.8, 2.1, 2.2, 3.1 to 3.3, 5.2.

**Alternatives.** (a) The reaching tests for every place and every try, each on a copy with that one change (design
and build). (b) Tests only at the round's end (the stage-after of continuous integration taken whole). (c) Batches:
several places checked together in one run, a failing batch split (grouping, which he does not take as the answer;
weighed here on the field's law). (d) Readiness: a test is a task whose inputs are the changed places it reaches; it
is started when all of them have passed their fast check, runs once on the assembled state, and runs again only
after one of them is remade.

**Ruled out.** (a): not minimal (D184), and not sound for a job that changes behaviour: such a job is progressive,
old tests may be obsolete until the test place or a neighbour is changed too, and a failure on a state that holds
one new place of several does not say which is at fault (notes 2.1, 3.2, 5.2). The build met this as false blame
(the audit's B1). (b): it is (d) with every test made to wait for the last place; tests that reach one place lose
their early verdict for nothing. (c): the law of pooling is 1/k + 1 - (1 - p)^k runs an item; at the failure share
of a written place, 5 to 33 %, the best pool is 3 to 4 and saves 1 to 41 % (c1-0311, quoted there), and a failing
pool is split and run again. A pool is formed by count; it still runs a test once for each pool that reaches it.

**Choice.** (d). The rule: for each test t, R(t) is the set of the job's places that t reaches (D187), test places
and plan entries included. t is ready when every place of R(t) has passed its fast check; a place finally refused
holds t for the next round. Ready tests go to free slots, longest first. A test with one place in R(t) is ready as
soon as that place is, so it runs exactly when it does today. A place is accepted when its fast check passed, the
latest run of every test that reaches it passed on a state holding its accepted text, and its look passed.

**Why.** It is the parallel scheduler of the field: "whenever all dependencies of a task are complete, the task
itself can be started" (notes 1.8), and it is minimal: one run for each state to be judged (notes 5.1). It also puts
the verdict where the field says it belongs, on a state of the whole and not on a change taken alone (notes 3.2).
Grouping is ruled out on its own law, as he judged; what is kept of it is only that a test shared by several places
runs once, which is minimality and not pooling. The plain session works this way too: it edits many places and runs
the tests a few times.

**Rests on.** record: `docs/program/learning/MECHANISMS-BUILD-AND-TEST-SELECTION.md` ;
record: `research-tree/build/units/kit-v3-audit/AUDIT.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/REACH.md` ;
count first: on the 57 counted jobs, the share of reaching tests whose R(t) holds more than one place, and the sizes
of R(t).

**Refuted if.** With late verdicts the share of places left in a round rises above about twice the fitted 0.33 %
on jobs of 300 places or more (then the rounds take back the gain: section 6); or places wait for their tests longer
than one run of the whole check after the last place of R(t) is in.

### D187. The map of reach: what each test loaded, recorded from a run, kept by content hashes

**Depends on.** D186; the final design's map (test-reaches edges); notes 1.4, 1.7, 2.2 to 2.4.

**Alternatives.** (a) Reach by static dependence (imports, the build graph). (b) Reach recorded while the tests run:
for each test file the source files it loaded, with their checksums; the functions it executed where the runner gives
them. (c) A model's or a learned predictor's guess of the tests that matter.

**Ruled out.** (c): not safe; the record's c1-0330 has it relying on a later stage that runs everything. (a) alone:
blind to what is loaded at run time (notes 1.7, and Vitest's own limit in notes 1.11). Function-level reach as the
selecting grain: intersecting changed with executed functions is unsafe and its safe form costs more than it saves
(notes 2.4).

**Choice.** (b) at the grain of files for selecting (R(t) holds every place in a file t loaded), with (a) added for
files no recorded run touched, and the executed functions kept for blame only (D188). The record is a set of
verifying traces: a test's entry stands while the checksums of its files stand, and is made again by running that
test when one changes. A place in a file no test loaded has no reaching test and is marked so.

**Why.** Selecting every test that executes changed code is the safe selection of the field, under three stated
assumptions (notes 2.2); file grain is the grain at which safety is cheap (notes 2.4). The map is itself a build
product with dynamic dependences, so it is kept the way such products are (notes 1.4). A map read from one run is
never proved, only not yet refuted: a dependence the run did not exercise is not in it (notes 2.4), which is the
status of any dependency found from data (D 4.2). That is why D189 keeps the full suite at the end.

**Rests on.** record: `docs/program/learning/MECHANISMS-BUILD-AND-TEST-SELECTION.md` ;
record: `docs/program/evidence/round3-2026-11-18/papers/check/ekstazi/paper.txt` ; D 4.2 ;
assumption: the suite can be run once under a recorder on the person's codebase; where it cannot, R(t) falls back to
(a) and, failing that, to every place.

**Refuted if.** On past changes of a codebase, more than a few of 100 whole-check failures come from tests the map
did not select.

### D188. A failing test: blame by reach, remake, and only the tests that reach the remade place run again

**Depends on.** D186; D187; the final design's part 11 (substitution by halves); notes 3.1, 3.3.

**Alternatives.** (a) Blame every place of R(t) and remake them all. (b) Blame by what is known, cheapest first: one
place in R(t), that place; else the places of R(t) that the failure's own trace names, by the functions the test
executed; else a search that puts half of R(t) back and runs that one test again. (c) Send the failure to the plan
request.

**Ruled out.** (a): it throws away sound work in proportion to the size of R(t). (c): the audit's B2; one failure
sent the whole plan back.

**Choice.** (b). The remade place is told the failure, takes its fast check, and makes ready again only the tests
that reach it. A test that failed on the base is set aside, as now. Tries stay as the design has them (three).

**Why.** A batch "can obscure which change ... caused a test to break", and the field's answer is to split or to
search by halves (notes 3.3). Here the search runs one test, seconds, not the union; about log2 of the size of R(t)
runs. The later a failure is seen the more it costs to trace (notes 3.1), so blame uses first what costs nothing.

**Rests on.** record: `docs/program/learning/MECHANISMS-BUILD-AND-TEST-SELECTION.md` ;
record: `harness-kit-final/ARCHITECTURE.md` ;
assumption: a failure on the assembled state can be traced to the right place about as often as on a copy with one
change; not measured.

**Refuted if.** Blame names a sound place, or misses the faulty one, in more than about one failure in five on
recorded failures of real places.

### D189. The whole check: once, whole, on exactly what is handed back; none for a round known to be incomplete

**Depends on.** D186; D187; the kit's first limit (the person's files change only after the whole check passed on
the result that is landed); the formula's kf = 5.15; notes 1.4, 1.6, 2.2, 3.1, 3.5.

**Alternatives.** (a) A whole check after every round, with a search when it fails (as built: 5.15 times a passing
one on f1 [fit]). (b) No whole check: trust the verdicts already made. (c) The full suite once, on the assembled
result of the round in which every place is accepted; a round with a place left runs none; kept verdicts are used
again only for tests known to be hermetic.

**Ruled out.** (a): a round with a place left is known to be incomplete before any test runs; its whole check can
tell nothing the readiness runs have not told. (b): the map is not proved (D187), and the three assumptions of safe
selection fail on real suites (notes 2.2); reuse of a result across states needs deterministic tasks, and the field's
own counterexample shows what follows without them (notes 1.4).

**Choice.** (c). The formula's failed-round factor goes from 5.15 to 0; the passing round keeps the whole check C.
A failure at the whole check means the map missed: that test's entry is recorded again and D188 applies.

**Why.** It is the two stages of the field: fast and selected before, everything after (notes 3.1). The stage after
is what keeps the kit's one measured strength, and it is paid once a job.

**Rests on.** record: `docs/program/learning/MECHANISMS-BUILD-AND-TEST-SELECTION.md` ;
record: `research-tree/build/KIT-RESULTS-2026-12-10.md` ;
assumption: a round's incompleteness is always known from its places' states (the audit's f2 case, a stand-in left
in code no test reaches, is such a state).

**Refuted if.** Whole checks of complete rounds fail more often than about one job in ten for reasons the readiness
runs should have shown.

### D190. The slots: sized from the measured slot work, a worker each; fewer than before

**Depends on.** D185; D186; the formula's p* (the lanes the slots can feed); c1-0400; notes 1.8, 1.10.

**Alternatives.** (a) Sixteen slots, as the formula's best cells assume. (b) The count computed for each job:
c* = p x (v s_f + T / n) / l, rounded up, where l is a place's lane seconds, v its tries, T the test seconds of
D186, with one slot more for the longest test. (c) One slot.

**Ruled out.** (a): sixteen heavy runs at once on one person's machine was never measured (four gave 3.67 of four
[m]); after D185 and D186 they are not needed. (c): the tail of D186 runs in series.

**Choice.** (b). At the formula's inputs c* is 2 at 50 lanes [c]; the figures of section 6 are given at four.

**Why.** The slots stop binding when the lanes they can feed pass the lanes there are (the bottleneck law,
performance notes 2.3). After the change four slots feed 127 to 167 lanes on the kinds with slow checks and 128 on
the quick one, against 9 to 12 and 66 [c]. More workers than that only pay more cold starts and memory (notes 1.10).

**Rests on.** record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F1/f1-checks.md` ;
record: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md` ;
assumption: a check's time does not depend on how many run at once (the bound's own assumption; the plan's C3).

**Refuted if.** With the measured s_f and T, the slot work a place needs more than four slots at 50 lanes on a
target codebase.

### D191. Copies: a clone or an overlay; never the tree copied for a round or a check

**Depends on.** D185; D189; the formula's w (time in no phase: 8.6 % as built [fit], 5 % in the design [assumed]);
notes 4.1, 1.11.

**Alternatives.** (a) Copy the tree for each round and apply a change for each check (as built). (b) A clone that
shares storage and copies a block when it is written, where the file system has one. (c) No copy for the fast check:
the changed texts handed to the checker as an overlay. (d) One real tree for each slot, kept across checks, with
only the changed files written and put back.

**Ruled out.** (a): its cost follows the bytes of the tree at every round (notes 4.1).

**Choice.** (c) for the fast check where the tool has it; (b) for a state on which tests run; (d) where the file
system has no clone. The order is computed at set-up by a program that tries a clone of one file.

**Why.** A clone costs in proportion to the number of files, not their bytes, and a write costs the blocks written
(notes 4.1). It cannot cross a file system and needs one that supports it (notes 4.1), hence (d). The gain is small
and is not credited in section 6: w stays at 5 %, since the split of w between copies and the rest is in her logs.

**Rests on.** record: `docs/program/learning/MECHANISMS-BUILD-AND-TEST-SELECTION.md` ;
record: `research-tree/build/units/kit-v3-audit/AUDIT.md` ;
assumption: the share of w that is copying is not known.

**Refuted if.** With (b) to (d) in place the time in no phase stays above 5 % of the run.

### D192. Before the first place: the map of reach and the base's verdicts are kept, not made for the job

**Depends on.** D187; D189; the final design's part 1 (prepared ahead) and part 2 (the base's whole check before
the first request); the audit's T3; notes 1.4, 1.9.

**Alternatives.** (a) Make the map and run the base's whole check at the start of each job. (b) Keep both as build
products keyed by the hash of the base tree: made in idle time, made again only for what changed since.

**Ruled out.** (a): on the counted codebases a whole check before the first request is 275 to 1,256 s one file
after another [c], more than the scan.

**Choice.** (b). The scan's request waves are left to the fields of lanes and requests; nothing of the scan is
changed here.

**Why.** A kept result is valid while the hashes of what it was made from stand (notes 1.4); after a commit the work
is what lies downstream of the change (notes 1.2, 1.9). The formula's front holds no term for this (it was fitted on
a codebase whose whole check is 43 s), so no gain is credited; on a codebase with a suite of minutes it removes a
cost the formula does not show.

**Rests on.** record: `docs/program/learning/MECHANISMS-BUILD-AND-TEST-SELECTION.md` ;
record: `harness-kit-final/ARCHITECTURE.md` ;
assumption: the person's base changes little between jobs.

**Refuted if.** The base's verdicts kept from an earlier tree are found wrong for the present one in more than a
few tests of 1,000.

### D193. The gain, the floor, the costs, and what has to be measured

**Depends on.** D185 to D192; the repaired formula; the count of 57 large jobs; notes 5.3.

**Alternatives.** (a) State the gain as the field's reported figures. (b) Change only this field's terms in the
repaired formula, with every new value marked, and compute the same cells, in pairs on the same draws.

**Ruled out.** (a): a published gain is never a reason (the method rules); the notes carry none.

**Choice.** (b); sections 6 to 9.

**Why.** The formula is the round's common score. The counted codebases and the five test jobs are samples of
convenience (D 1.2): the figures say which term moves and by how much, not what a codebase will show.

**Rests on.** record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F1/f1-checks.md` ;
record: `research-tree/build/units/formula-paper/REPAIR.md` ;
record: `research-tree/build/units/formula-paper/COUNT-LARGE.md` ; D 1.2

**Refuted if.** A build with these changes, at four slots and 50 lanes, shows a writing phase outside the bound
computed from its own counts; or its slot-seconds a place stay above twice v s_f + T / n.

## 5. Consistency across the decisions

- D185 and D186 split the old slot visit in two and count each part once: the fast check for every write (v visits),
  the tests once a state. D189's whole check is not counted inside D186's tests.
- D186 needs D187's map to be on the safe side, and D189 is what covers the map's misses; without D189, D187's
  assumption would carry the kit's quality limit. With it, a miss costs time only.
- D188's blame uses function-level reach, which D187 refuses for selecting; the two uses differ: a wrong blame costs
  a remake, a wrong selection could cost a fault.
- D190's count rests on D185's s_f; if s_f is large, D190 asks for more slots and the gain at four slots shrinks
  (section 6, sensitivity). D191 and D192 change nothing in the formula's figures here.
- The chain is F4's term. Here it is kept on the careful side: a chained place still waits for one run of its own
  tests. Which of the look and a late test goes first is left to the joining session: by the field's rule for
  rejecting checks, the cheaper for each fault it catches goes first.
- Against his words: no form of grouping is the answer here. A test shared by several places runs once; nothing is
  pooled by count, and the look is not touched.

## 6. The gain through the formula

Program `f1-checks.mjs`; it imports `formula-v2.mjs` unchanged and reproduces its figures with the change off (to
4.4e-16, and the brief's eight cells exactly) [c].

| term | from | to | standing |
|---|---|---|---|
| slot seconds of one visit, s | 14.3 s (2 s on the quick kind) for every try [m] | s_f = 0.3 to 3 s, centre 1 s, for every try | [assumed]; measured before a job (D185) |
| test seconds of a round of m places | m v s | min(C, m s) once, then once more for each of at most two remake generations of m (1 - q)^g places | [mine] on D186; C is the whole check [m] |
| whole check of a round that leaves a place | 5.15 C [fit] | 0 | [mine] on D189 |
| whole check of the passing round | C | C | unchanged |
| a tail on every round | none | one run of the last tests, then for each remake generation a write, a fast check, a test run and a look | [mine], the careful side |
| chain, lanes, looks, tries, share left, front, w | | unchanged | |

Slot-seconds of a round of 3,000 places, fast checks plus tests, against before [c]: like places 3,295 + 132
(47,118); linked 4,080 + 132 (58,337); thought, quick checks 4,707 + 120 (9,414); thought, slow checks 4,707 + 132
(67,312).

**The baseline cells** (full formula, set-up in; median, 10th to 90th; kinds in the brief's order) [c]:

| lanes/slots | places | before | after |
|---|---|---|---|
| 16/4 | 350 | 0.23, 0.49, 1.00, 0.68 | 0.27 (0.18 to 0.40), 0.60 (0.39 to 0.92), 0.96 (0.62 to 1.43), 0.92 (0.60 to 1.39) |
| 16/4 | 1,000 | 0.23, 0.53, 1.15, 0.75 | 0.29 (0.20 to 0.42), 0.72 (0.50 to 1.08), 1.14 (0.77 to 1.69), 1.11 (0.76 to 1.65) |
| 16/4 | 3,000 | 0.24, 0.58, 1.33, 0.81 | 0.33 (0.23 to 0.49), 0.86 (0.59 to 1.30), 1.33 (0.91 to 2.00), 1.31 (0.90 to 1.99) |
| 50/4 | 350 | 0.22, 0.46, 1.36, 0.65 | 0.36 (0.24 to 0.59), 0.77 (0.49 to 1.35), 1.30 (0.83 to 2.14), 1.21 (0.78 to 2.05) |
| 50/4 | 1,000 | 0.23, 0.53, 1.89, 0.75 | 0.46 (0.30 to 0.69), 1.11 (0.71 to 1.67), 1.84 (1.18 to 2.78), 1.77 (1.14 to 2.66) |
| 50/4 | 3,000 | 0.25, 0.58, 2.47, 0.82 | 0.59 (0.38 to 0.89), 1.54 (1.00 to 2.31), 2.45 (1.60 to 3.70), 2.40 (1.56 to 3.62) |
| 50/16 | 350 | 0.37, 0.80, 1.40, 1.23 | 0.37 (0.25 to 0.58), 0.80 (0.51 to 1.35), 1.35 (0.87 to 2.20), 1.25 (0.81 to 2.05) |
| 50/16 | 1,000 | 0.44, 1.05, 1.90, 1.60 | 0.46 (0.31 to 0.70), 1.13 (0.74 to 1.73), 1.88 (1.22 to 2.88), 1.81 (1.17 to 2.77) |
| 50/16 | 3,000 | 0.54, 1.35, 2.49, 2.00 | 0.59 (0.39 to 0.90), 1.55 (1.03 to 2.39), 2.48 (1.64 to 3.81), 2.43 (1.61 to 3.74) |

With the front and the extra rounds out, 3,000 places: 50/16 from 1.32, 3.05, 6.48, 4.18 to 1.54, 3.99, 6.08, 6.02;
50/4 from 0.36, 0.80, 6.31, 1.10 to 1.55, 3.97, 6.09, 5.93 [c]. The quick kind loses a little because the tail is
counted in full and its checks had nothing to give.

**Minutes** (full formula; median) [c]:

| kind | session | lanes/slots | kit before | kit after | against the session: before, after (10th to 90th) |
|---|---|---|---|---|---|
| like places | 1 h (2,300 places) | 50/4 | 247 | 108 | -188, -47 (-87 to -15) |
| like places | 6 h (14,300) | 50/4 | 1,320 | 442 | -953, -80 (-238 to +72) |
| linked | 1 h (821) | 16/4 | 117 | 87 | -57, -27 (-55 to +1) |
| linked | 1 h (821) | 50/4 | 117 | 58 | -55, +3 (-22 to +28) |
| linked | 6 h (5,107) | 50/4 | 595 | 200 | -232, +151 (+44 to +294) |
| linked | 6 h (5,107) | 50/16 | 233 | 201 | +127, +158 (+45 to +292) |
| thought, quick checks | 1 h (493); 6 h (3,064) | 50/4 | 37; 136 | 39; 137 | +21, +19; +203, +203 |
| thought, slow checks | 1 h (493) | 16/4 | 84 | 61 | -26, -2 (-27 to +22) |
| thought, slow checks | 1 h (493) | 50/4 | 84 | 41 | -24, +17 (-6 to +41) |
| thought, slow checks | 6 h (3,064) | 16/4 | 418 | 258 | -79, +85 (-33 to +220) |
| thought, slow checks | 6 h (3,064) | 50/4 | 417 | 141 | -77, +199 (+94 to +337) |
| thought, slow checks | 6 h (3,064) | 50/16 | 167 | 141 | +167, +194 (+98 to +329) |

**Sensitivity** (central inputs, 3,000 places, 50/4, thought with slow checks; before 0.90) [c]: as proposed 2.48;
fast check 0.3 s 2.48, 3 s 2.32, 6 s 1.62; a whole check after every round 2.46; no tail 2.64; the share left
doubled 2.13, four times 1.68.

**The 57 counted large jobs** (central inputs, the repaired formula on both sides, check time by name; the brief's
0.24 came from the unrepaired formula's middle) [c]: at 50/16 and 7 s a place for the session, median 0.39 to 0.48,
jobs at 1 or more 4 to 7; at 50/4, 0.17 to 0.46, jobs at 1 or more 3 to 7; at 4.2 s a place and 50/16, 0.27 to 0.34.
By codebase at 7 s and 50/16: Hono 0.83 to 0.80, Vue core 0.39 to 0.49, Black 0.17 to 0.24. Of the nine jobs that
take the session an hour, the six Hono jobs go to 1.39 to 1.89 at four slots (from 0.30 to 1.43), the Vue core job
from 0.22 to 0.81, and the two Black jobs from about 0.07 to about 0.5: still lost.

## 7. The floor

Slot work cannot go below one check for every written version of a place plus one run, on the final state, of every
test that reaches a changed place: v s_f n + U, with U at most the whole check (notes 5.3). In time: the larger of
that over c and the longest single test. Below it lies only selection that is not safe. The formula's limit for
large jobs at four slots moves from 0.34, 0.78, 6.12, 1.12 to 1.41, 3.79, 6.12, 6.12 [c], set by the lanes from then
on. On a codebase whose suite is slow and reaches every place (Black: 424 s, 80 % of it reaching the median place),
a round owes about three runs of the suite and the job one more; the lever left there is to run the suite in parts
side by side, which this file does not credit: the count has the suite's time one file after another only.

## 8. What it costs elsewhere

- **Other terms.** Tries a place: unchanged in the formula. They could fall (no false blame from a neighbour's old
  text) or rise (wrong blame among several places): not known. The share left: the risk of this design; doubled, it
  takes back about a seventh of the gain. Looks: if a look runs before a late test, some looks are spent on places a
  test then rejects, at most the failure share of a write more. The chain: unchanged here.
- **Throughput.** Follows time; the same tokens a job.
- **Token count and token cost.** No request is added or removed by design.
- **Efficiency.** Slot-seconds a landed place fall 9 to 14 times on three kinds; four slots in place of sixteen, so
  less memory and processor on the person's machine.
- **Time.** Section 6.
- **Quality.** The whole check on exactly what is landed stays, whole. A miss of the map or a wrong kept verdict
  cannot land a fault the suite would catch; it costs a late failure. Nothing faulty handed back is kept as far as
  the suite sees, which is as far as it was measured.
- **Hallucinations.** A name that does not exist is refused by the fast check within about a second of the answer,
  where the check of form did not already refuse it. What lands is unchanged.

## 9. What must be measured before this is believed

| | measurement | size | pipeline needed | planned already |
|---|---|---|---|---|
| 1 | The warm fast check of one changed unit, on 50 changed places of each target codebase | machine minutes, no tokens | no | add to C3 |
| 2 | On the 57 counted jobs and the 900 changes: for each reaching test, how many of the job's places it reaches | a program over data already recorded | no | no; extends the count |
| 3 | The suite run in parts on 4 and 16 slots, and the longest test | machine hours | no | C3 |
| 4 | Of failed first tries, the share the fast check rejects and the share only a test rejects | 200 places, 8 to 17 M tokens | no (single requests) | C4, with one field added |
| 5 | On past changes, whole-check failures from tests the map did not select | 20 changes a codebase, machine hours | no | no |
| 6 | The share left in a round, and right blame, with verdicts by readiness | the repaired pipeline on jobs of 300 places or more | yes | D1 |
| 7 | A clone of the working tree on the person's file system | seconds | no | no |

Measurements 1 and 2 decide most: 1 sets the slots, 2 says how much of the tail and of the risk is real.

## 10. What was read, what was not, and the limits

Read by this session itself: the texts and record files listed in the state file. Not read: the survey's sections
on minimisation and prioritisation; the bounds of self-adjusting computation; the Google book's chapter on large
changes (fetched, kept out of the window); the related work of the file-dependency paper; most of the final design's
long record (its architecture file was read).

Limits. Every figure is the formula's. The fast check's time is assumed. The formula knows a codebase by two numbers
(s and C) and cannot show how tests share places. One build on one machine on five Go jobs fitted it; the three
counted codebases are TypeScript and Python. The tail and the chain are counted on the careful side; the sharding of
a suite and the kept base verdicts are not credited. Nothing here rules the family out or in: it says that the slot
term can be taken out of the kit's way, and that the lanes, the look and the rounds then decide.

DONE
