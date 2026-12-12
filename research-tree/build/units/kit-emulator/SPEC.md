# The kit emulator: specification (written before any code, 11 December 2026)

Session e39cdd82 (kind orchestrate, Opus). Brief `research-tree/build/briefs/KIT-EMULATOR-2026-12-11.md`; facts
`research-tree/build/KIT-CURRENT-FACTS.md`; method `docs/program/learning/MECHANISMS-SIMULATION.md` (cited below as
notes 1 to 6). Every figure the emulator gives is an **estimate**, never a measurement. Marks: [m] measured from the
four logged runs, [c] computed from measured values, [fit] fitted on runs, [assumed] a band with what would measure it.

## 1. Purpose and the questions it answers

Purpose (notes 4: a model is valid for a purpose): estimate, for kit v3 and the designs drawn from it, the time to
hand back a job on this kind of codebase, against a plain session, without building the pipeline. Questions:
(1) does the emulator reproduce the four logged runs; (2) which of the five repairs moves the time, alone and
joined, and by how much; (3) which architecture comes out ahead, the joined kit or the units design. Output
variables: the job's time and its phases (front, writing, checks, looks, whole checks, later rounds); counts of
events (waves a round, requests in flight, rounds, failed whole checks). Tokens are counted only where the logs give
tokens a request; time is the measure judged here.

## 2. Kind of emulator, and why (notes 1)

Alternatives: (a) Monte Carlo over closed expressions (the formula's kind: no queue, so it cannot know waves or
waits; its left-out error stays near 1.8 with true inputs); (b) pure trace replay (cannot try a policy that never
ran); (c) a fluid or analytic queue model (cannot represent a round that fails at the whole check and writes places
again); (d) **discrete-event simulation whose inputs are resampled from the traces**. Choice: (d). Rule from notes 1
(the trace must be independent of the system studied): only quantities that do not depend on the kit's scheduling
go in as inputs: a request's service time, a check's time and steps, a place-try's outcome, the job's shape (places,
levels, packages), the whole check's time, the plan request's time, program steps. **Waits, waves, requests in flight,
phase lengths and the number of rounds are never inputs**: they come out of the event logic and are the things
checked. Values are resampled from the measured samples (empirical bootstrap), not fitted to curves, except where
section 4 names a fit.

## 3. What an event is, and the state

The clock jumps from event to event (a binary heap; ties broken by insertion order, so a run is deterministic for a
seed). State: the queues of ready tasks for the request lanes and for the check slots; lanes and slots busy; per
place its level, try, variants, verdicts and whether accepted; per round its places, waves and whole check.
Kinds of event, each with one routine:

| event | what happens |
|---|---|
| job start | the scan's requests are queued (width 32 as built), or the units design's head starts |
| request start / end | a lane is taken / freed; roles: scan, plan (head), write, look, second start, warm |
| program step start / end | template, snapshot, split, the front's program time, landing: no lane, no slot |
| check start / end | a slot is taken / freed; per-place check, a package's build and tests (repair 1), a landing's tests |
| wave start / barrier | as built: a wave's writes, then its checks, then its looks; the next wave starts after all |
| whole check start / end | one a round; passes or fails (section 4.6) |
| round start / end | after a failed whole check: split or open place, then the next round's front |
| unit start / end, mend start / end | units design only |

A request's time = its CLI start (drawn by requests in flight at its spawn, section 4.2) + its own time (the rest of
the measured request). Repair 5 removes the CLI start. A lane counts every request in flight (writes and looks share
the 16 lanes as built; the extractor measures the largest number of looks and writes in flight to confirm).

## 4. Inputs: what is drawn, from what, and what is taken from a run's own record

Two modes. **Mode A (own counts)**: everything from the run's own record and its own samples. **Mode B (left out)**:
the job's shape that is known before it runs (places n, packages a place belongs to) from its own record; every time,
share and probability from the *other* jobs' samples (f3 is one job with two runs: both leave together).

| input | mode A | mode B | how |
|---|---|---|---|
| 4.1 write's own time | run's writes [m] | other jobs' writes [m] | resample (whole request less its CLI start) |
| 4.2 CLI start a request | run's requests by in-flight bucket 1-4, 5-8, 9-16, 17-24, 25+ [m] | others' | resample within the bucket at spawn; above 41 in flight: the 25+ bucket [assumed flat; band: flat to rising 0.25 s a request above 41] |
| 4.3 look's time | run's looks, real and planted [m] | others' | resample |
| 4.4 a place's check | run's checks with their steps [m] | others' | resample a whole check record (its steps kept, so repair 1 can take parts) |
| 4.5 place-try outcome | the run's own share of failed tries by try 1, 2, 3, and its share of stuck places (fail every try) [m] | others' pooled shares | Bernoulli per variant; a try fails when all its variants fail |
| 4.6 whole check fails | the run's own record: which rounds failed [m] | a round fails when at least one of its left places is one whose old text no longer builds against the plan (on the snapshot's stand-in list); each left place is such a one with the share counted on the other jobs (pooled over all runs: 3 of 39 left place-rounds) [m] | corrected 11 December before any comparison, from `research-tree/build/KIT-ROUNDS-REDO-STATE.md`, "The cause, from the logs": all 3 failed rounds failed on a left place, 5 of 5 without one passed, 0 of 1,005 accepted place-rounds misfitted. Left places: 23 of 39 from a check crashing in a neighbour's stand-in, 8 a place the plan no longer had, 4 outline outside the job, 2 plan contradiction, 2 unexplained |
| 4.7 whole check's time | the run's own: passing and failing [m] | others': passing ones resampled; failing ones resampled from failing [m] | |
| 4.8 after a failed round | the run's own: split (its time), places of the next round [m] | split with the share of failed rounds that split in others; next round's places = n x a share resampled from others' failed rounds (0.95, 0.05, 0.05) [m] | |
| 4.9 levels of a round | the run's own per_level [m] | round 1: one level (both large runs [m]); later rounds: per-level shares resampled from others' later rounds | |
| 4.10 the front | the run's own: scan, plan requests (count, times), program time before the template, snapshot [m] | scan resampled; plan requests a round resampled; program time and snapshot as a + b x places, least squares on others' rounds, held flat outside [fit] | |
| 4.11 looks a wave | the run's own: one real look a passing variant checked, planted per place as the run [m] | others' planted share a place | |
| 4.12 time in no phase | not added: the emulator has no free time; the measured share (4.8 to 13.7 %) is reported beside the miss | same | |
| 4.13 package of a place | from the place's check steps ("build (pkg)", "tests (pkg)") [m] | same | repair 1's tests-once |

Plain session, the baseline [m]: its start 166 s (f1), 198 s (f2), 125 and 46 s (f3); seconds a place beyond its start
1.47 (f1-like) and 3.98 (f2-like). For jobs of 350 to 3,000 places: start + b x n, with b at 1.47 and 3.98 (two kinds)
and start 166 to 198 s. **Not measured**: a plain session past 22 minutes, past about 200 K of window, past a
compaction; at 3,000 places it would pass all three. Its figure there is an extrapolation and is marked so.

## 5. What is not modelled, and why

- Token use, cost and quality: not the question; faults handed back are zero for both arms measured.
- The machine's load as a function of checks at once: checks never ran more than 4 at once [m], so slots above 4 run
  at the measured check times [assumed: no slowdown; band in section 7].
- Requests refused by the provider, rate windows: never seen in the logs.
- The three runs not handed back (stand-ins that crash): a build fault, not a property of the design (the audit).
- Writes outside a place, needs, places that ask for something not given (14 of 810): too rare to move time.
- The time in no phase (4.8 to 13.7 %): the program's own gaps are not traced, so the emulator does not invent them;
  its miss is read against that share.

## 6. The policies (configurations)

Widths as `lanes/slots`. Every configuration runs on the same seeds (common random numbers, notes 2).

| id | what | rule as its design states it (only the rule, never its figures) |
|---|---|---|
| RAN | kit v3 as it ran | 16/4; scan at 32; try 1 two writers, tries 2 and 3 one; at most 3 tries; a wave = writes, then all their checks, then all looks, a barrier between; a place left after its tries is left; a round's whole check after its last wave; failed: split or open place, then a new round (front: plan request, program time, snapshot) |
| DES16, DES50 | kit as designed, 16/4 and 50/16 | as RAN but one writer a place, 1.3 looks a place [the formula's design terms], the waves kept; at 50 lanes the CLI start drawn from the 17+ buckets [m to 41, assumed above] |
| F1 | repair 1, checks | a place's check = a fast check (0.3 to 3 s [assumed]) in a slot; a package's build and tests run once, when every place of the package passed its fast check, on a slot; times from the measured build and tests steps of that package [m]; a failing test sends its places back as a try |
| F2 | repair 2, look | the look off the path: a place is accepted for the next stage at its check; looks run beside, the round's whole check waits for every look to answer; planted faults about 57 a job instead of a share a place; the look's time: measured, or the witness form at measured + 0.9 to 2.7 s [assumed: 100 to 300 more output tokens at 0.9 s a 100] |
| F3 | repair 3, rounds (as designed; its premise, a round failing on a place left, is the measured cause after all) | a failure: one remake, then a session alternate at once (a session start 46 to 198 s [m] + its work); a later round only for what a fault touches: the 0.95 rewrite branch replaced by the touched share; the whole check's failure left as measured (the redo from cause has no design yet: section 8) |
| F4 | repair 4, lanes and plan | no wave and no barrier: one queue a resource, a task starts when its inputs are final and a lane or slot is free (writes, then their checks, then looks, per place); a level's places start when the previous level's places are accepted [assumed conservative; the design asks only for what a place reads]; places released as the plan streams (place i of n at plan start + (i / n) x the plan's time) |
| F5 | repair 5, requests | one sender: no CLI start; the lanes' width held by the provider, no slowdown above 16 [assumed]; the plan request at the fast output setting: its time x 1/1.5 to 1/2.5 [assumed]; the scan's requests without CLI start |
| ALL16, ALL50 | the five joined | F1 to F5 together on DES16 and DES50 |
| UNITS | the units design | a head session (planner) 223 to 356 s [m, the test by hand]; then up to 16 units, each a session: start 46 to 198 s [m] + its places x b x 1 to 1.15 [assumed]; the share t = 0.25 to 0.5 of each unit's time is tool time that takes a check slot (4 slots) [assumed on one run]; a landing per unit: its reaching tests, a package check [m, the per-place check's build and tests]; one whole check [m]; with chance 0.2 to 0.8 a mending session: start + 2 b x 1 to 5 % of n + a whole check [assumed]. Unit sizes: (i) the cut the test by hand measured (Hono 112, 50, 74, 92 of 328; Black 70, 88, 61 of 219), as shares; (ii) the counted cuts, trusting reading (largest piece 12 % of lines) and cautious (64 %); smallest unit 3 x start / b places |
| PLAIN | the plain session | start + b x n [m within 22 minutes; extrapolated above] |

## 7. Assumed inputs (each a band, run at both ends, with what would measure it)

| input | band | what would measure it |
|---|---|---|
| fast check of a place (F1) | 0.3 to 3 s | the fast check built and timed on one codebase |
| witness look's added time (F2) | 0.9 to 2.7 s | 20 looks of the witness form |
| plan request at fast output (F5) | time / 2.5 to / 1.5 | one plan request at the fast setting |
| CLI start above 41 in flight | flat to +0.25 s a request | 50 requests at once on this PC |
| level waits for the previous level (F4) | whole level to nothing | the plan's read edges on one job |
| units: work a place over b | 1 to 1.15 | the test by hand (its timed result) |
| units: tool share t | 0.25 to 0.5 | a unit's transcript |
| units: mending chance and size | 0.2 to 0.8; 1 to 5 % of n | landed jobs |
| slots above 4 | no slowdown to x 1.5 | 16 checks at once on this PC |
| plain session above 22 min | b flat | a plain session on a job of an hour or more |

## 8. Repairs that cannot be emulated as their designs state them, and what is done instead

- The repair of failed rounds **from its measured cause** has no design yet (its file does not exist on 11 December
  at writing): the measured whole-check failure is left in (brief, section 4.6), and the configuration is named so.
- F3's premise (a round fails on a place left) turned out to be the measured cause (correction of 11 December). Its
  rule D209 (a check crashing in a neighbour's stand-in is void, no try used, the place waits) removes the 23 of 39
  left place-rounds of that kind; the emulator applies it by that measured share.

## 9. Verification (notes 3), each a test of the program's own

1. Deterministic: every time a constant; the job time equals a hand computation (one wave, one round).
2. Simplified cases: one place, one lane, one slot.
3. Degeneracy: at 1 lane the writing equals the sum of request times; at unlimited slots the check stretch equals
   the slowest check.
4. Anti-bugging inside the program: every written variant checked once a try; no event before the clock; lanes and
   slots never above their width; places accepted + left = places of the round.
5. Seed independence: medians of RAN on two seed sets within 3 %.
6. Reprogramming: the extractor's measured phases agree with `kit.mjs`'s own figures where both compute them
   (writing stretch, waves, whole checks) to the second.
7. An event trace switchable on, read for one wave of f3 by eye.

## 10. Validation and its bar (fixed here, before the first comparison)

Phases, defined the same way for the log and the emulator: **front** = run start to the first write of round 1;
**writing** = over all waves, first write spawn to last write end; **checks** = over all waves, last write end to last
check end; **looks** = over all waves, last check end to last look end; **whole checks** = the whole checks plus splits;
**rounds** = from the end of round 1's whole check (or split) to the run's end. A phase is judged only where it is at
least 30 s in the log (a factor on a few seconds means nothing).

1. **Own counts (mode A)**: RAN, fed each run's own counts and samples, gives that run's time within a factor 1.3
   (median over 400 draws), and each judged phase within 1.5. All four runs.
2. **Left out (mode B)**: each job left out in turn (f1; f2; f3's two runs together), the error on the left-out runs,
   as exp(root mean square of the log of emulated median over real), below the formula's 1.8.
3. **What the formula got wrong**, from mode B without being told: (a) waves a round: the emulated median for each
   round of 250 places or more falls in the measured range 4 to 11; (b) requests in flight while writing, mean over
   each round's writing stretch, between 1 and 4 of 16 for the large runs; (c) rounds fail at the whole check on one
   place left (corrected before any comparison, see 4.6): the emulated share of large jobs (f1, f2) with at least one
   failed whole check is above one half, small jobs (f3) mostly pass, and no round fails without a left place.
4. **Internal validity**: the 10th to 90th band of RAN's time is reported beside the two runs of f3 (464 and 349 s).

If a part misses: it is said which, why, and every later figure that leans on that part is marked.

## 11. Outputs and analysis (notes 5)

Each figure is the median with its 10th and 90th over 400 independent draws (terminating runs; no warm-up). Sizes
350, 1,000 and 3,000 places on the two kinds the logs support (Fomi jobs like f1, b = 1.47; like f2, b = 3.98), and the
real jobs of the test by hand (Hono 328 places, Black 219, at Fomi's check times since none is measured there,
band x 0.5 to x 2). Each against PLAIN. A job's shape at a size it never ran is built from the measured shape: round 1
one level of n places, later rounds by section 4.9; packages: n split into packages of the measured mean size.

Before any timed result of the test by hand is read: `PREDICTION.md` beside this file, both arms (UNITS and PLAIN)
on both jobs, its SHA-256 in the state file.

## 12. Files

Code `C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/emulator/` (JavaScript on Node, as the sandbox: the
work is a few hundred thousand events a configuration, seconds of CPU; no measured split asks for another language).
It imports `../formula/logs/lib.mjs` and changes no existing program. Outputs `kit-sandbox/runs2/emulator/`. Inputs
file `inputs.json` (schema in the appendix). Tests `node --test`.

## Appendix: inputs.json (written by the extractor, read by the emulator)

```
{ runs: { "<run>": {
    job: "f1"|"f2"|"f3", places: n, realSeconds: run's row ms / 1000,
    phases: { front, writing, checks, looks, wholeChecks, rounds },           // measured, section 10's definitions
    events: { wavesByRound: [..], inFlightMeanByRound: [..], failedWholeChecks: k, rounds: r },
    samples: { writeOwn: [s], cliStartByBucket: { "1-4": [s], "5-8": [], "9-16": [], "17-24": [], "25+": [] },
               lookReal: [s], lookPlanted: [s], check: [ { total, steps: { parse, format, imports, build, tests }, pkg } ],
               scan: s, scanRequests: [s], plan: [ { round, seconds } ], programBeforeTemplate: [ { round, places, seconds } ],
               snapshot: [ { round, places, seconds } ], wholeCheck: [ { round, passed, seconds, changed } ],
               split: [ { round, seconds } ] },
    rounds: [ { round, places, perLevel: [..], wholeCheckPassed, nextRoundPlaces, split: bool,
                tryFail: { t1, t2, t3 }, stuckShare, plantedPerPlace, looksPerPlaceRun } ],
    packages: { "<pkg>": { places, buildMedian, testsMedian } } } } }
```
