# The design in plain words

For the person who built kit v3. It says what kit v3 was, what its audit found, what the final pipeline is, and what
changed on what ground.

**Standing, in one sentence: this design is on paper; it is not built, not run, and not passed by the owner.**

Marks on facts: [m] measured, [c] counted or computed by a program, [assumed], [quoted]. Every figure of the formula
is an estimate, not a test. The one source of facts is `FINDINGS.md` beside this file; the full documents are in
`design/` (list at the end).

About paths: the documents in `design/` name paths of the owner's PC and other files of the repository they came
from. Such paths are the record of where things lay there. They are not needed to run anything in this folder.

## 1. What kit v3 was

Kit v3 is the kit you built. It cut a job into places (one definition each), had a head model write a template (the
plan) for the whole job first, then wrote every place as one request to a model with no tools, checked each written
place, had a second model look at each passing place, and ran rounds until the whole check passed or the third round
ended.

Its one real test: eight pairs on five Go jobs, one Mac, against a plain Claude Code session started at the same moment
from the same request, judged by one function [m, her report]:

| | kit v3 | plain session |
|---|---|---|
| jobs handed back | 5 of 8 | 8 of 8 |
| faults in what was handed back | 0 | 0 |
| minutes, all eight runs | 454.8 | 102.3 |
| tokens, all runs | 98.5 M | 29.9 M |

The test is sound in its main lines: both sides started together, one request word for word, one judge, and every
total recomputes [m, the audit]. Three faults of the test leaned against the kit and could not carry the gap (section
2, "faults of the test").

## 2. The faults the audit found, by cause

Source: the audit of kit v3's build and test (read from her branch, code and report; no run). Estimates in the audit
are marked [c].

**Faults of the build** (not the design's):

1. **Stand-in bodies that crash.** Each round's frozen copy gave a crashing stand-in body to every place whose old
   text no longer built. A place's check ran against it, and a neighbour's stand-in that crashed at package start was
   charged to the place under check. This caused all three runs not handed back (two on one project, one more). Set
   aside at the place as they are at the whole check, two or three of the three would likely have been handed back [c].
2. **One place left sends the whole plan back.** A place that failed all its tries made the head write the whole
   template again. On the longest job this redid 329 of 348 places and cost about 60 to 100 of 199 minutes [c].
3. **Extra writers on other models.** Her own table (92 places tried by three models) showed all three failing
   together on 33, where 6.5 are expected if they fail independently; the second model passed no place the first
   failed. They stayed on [m for the table; the cost is [c]].
4. **A barrier inside each wave.** All writes, then all checks, then all looks; checks idle while writers wrote and the
   reverse. Perhaps 30 to 80 minutes on the longest job [c].
5. **The small-job path was never built.** The design had one; the code recorded the flag and never used it.
6. **The third round a hard stop**, and **widths below what the design asked** (16 requests, 4 check slots).

**Faults of the test** (they lean against the kit; none carries the gap): the two arms did not meet the same machine
load on the longest job; the report's lead figure "149 of 199 minutes thrown away" counted a round whose work was kept
(the loss was about 63 to 90 minutes); the kit's clock held its set-up and stock's did not (at most 28.7 of 454.8
minutes). The judge could not see quality on three jobs of five, which leans the other way.

**Costs of the design as written** (these stay unless the design changes): a build-and-test check for every written
change in a few slots (1,377 checks on the longest job, median 14.3 s, four at once, about 82 minutes); a front of 18
and 26 minutes before the first place on the two big jobs, longer than a plain session's whole run (11.4 and 21.8
minutes); a second-model look on every passing change; the head on the strongest model; about four write requests a
place where one to one and a half had been assumed.

**What the later measurement of her logs added** [m, four of her eight runs, measured on the owner's PC]: rounds
failed 3 of 8 times, each on one place left without an accepted change; accepted places always fitted (0 of 1,005
misfitted). 39 of 1,044 place-rounds were left: 23 through the stand-in fault, 8 for a place the plan no longer had, 4
for an outline outside the job, 2 for a contradiction in the plan, 2 unexplained. The second model's look took 5.7 s at
the median, not 33 s. A wave's own time was 84 s. Requests in flight averaged 1.1 to 3.9 of 16 allowed.

The audit's answer: the loss on the longest job is mostly the design's own cost as built, and the stand-ins are the
build's fault. This is one build of one design on five jobs on one busy machine. It does not rule out the family of
methods.

## 3. The final pipeline: seven stages

One design at two grains. The cut by positions is the given: a place depends on its neighbour's outline, not its
inside, with four listed exceptions. Reads that go one way make an order. Reads that close a circle make a ring, which
goes to one hand. Everything else stands alone. The cut reports, before any work: the places, the largest connected
piece's share of the work, and the longest chain of orders.

| stage | what runs | what stands under it |
|---|---|---|
| 0. Between jobs | programs keep the map of positions, the map of which test reaches what, the base's test verdicts, warm checkers; all kept by content hashes | a floor for calls and writes the index leaves open; effects in the outline; links across runtimes; a kept answer falls when a fact it read changes |
| 1. First reading, cut, gate | the head reads the request and names the places; a program cuts them; the formula computes three routes (plain, fine grain, coarse grain) | the cut reports work, heaviest chain, widest set of places none waiting, doubts that bridge pieces looked at first; groups are clusters with an order; only a ring goes to one hand |
| 2. Plan | the head writes only what crosses pieces, as a stream; each entry is stubbed, keyed (a fingerprint when it arrives), looked at against the request; a hidden check for each entry that states a behaviour | entry kinds: outline, shape, reserved name, list as a reduction, forwarding form, convention with its check, and a rewrite written once and applied by a program |
| 3. Writing | fine grain: one request a place, a session with tools on a connected piece; coarse grain: a session with tools on each group, in its own copy | sessions: a lean start, checkpoints by a program at place borders, an end line set ahead, a successor from the record, a stuck session found by facts; requests: one sender, a window that finds its width |
| 4. Checks | a fast check of a place at once; each test once when every place it reaches is in; the look beside the path with an undo; about 57 planted faults a job as a meter | the outline test with the effect at acceptance; the queue of check slots |
| 5. Failures | no rounds. A program classes the failure; one remake told the verdict; then a writer with tools on the accepted copy; a session that leaves its group is run again or cut smaller; only then one session finishes | a fault in the plan is an amendment of one entry by key, only its holders are made again |
| 6. Whole check, hand-back | once, on exactly the result, keys agreeing; a mending session if it fails; then the person's files change once | reductions combined, aliases removed, every reference resolved again, the suite run in parts side by side where its own runner does not |

**Under every stage**: the record is written first and one maker writes each text; fixed forms (one place record
between the parts, each kind of worker behind an adapter); enforcement proved by a planted fault at the job's start;
the meter (tokens counted at the answer, reserved at the start); a selector that names the limit that binds.

**Three limits stand**: the person's files change once, behind the whole check; one writer for each text; nothing
unfinished is handed back.

**What is left out, on a measurement**: variants on other models (33 of 92 failed together [m]); batches of places at
the tests (96 to 100 % of tests that reach a large job reach several of its places [c]); the worker that holds nothing
as the only worker; closed rounds; a second start armed for every place. Switched off: packing of tiny places,
opening a ring by pinned promises.

## 4. The gate

The job starts as one plain session and keeps working. Beside it the first reading, the cut and the first plan
entries are made. The session's own seconds a place on this job are then a fact. The routes are computed again with
that fact. A grain is committed only when its finish, with every term at its upper value, beats the plain path; and
the formula's draws must favour it in nine of ten. Places the plain session already finished are accepted work. A
codebase with no check or no parser stays one plain session, and the hand-back says nothing checked the result.

Ground: nothing predicts a plain session's pace for a job before it runs; measured paces run from 0.63 to 10 s a place
by kind [m]. The rule is rent-or-buy: work alone until the work done equals the cost of one split, then split what
remains. The cost is tokens for the overlap. **It is on paper and untested.** The gate's start is not in the formula:
every figure treats the gate as a decision made before the job from ranges.

## 5. The formula

**It has no input of time.** A job's length is never the cause of a speed-up. Hours are a result. A job that is one
chain gains nothing at any length.

Inputs: the places (counted places, see below); the largest connected piece's share of the work (g); the longest chain;
what a place costs the plain session (seconds a counted place, by kind) and what it costs the pipeline; the lanes
really served (requests at once) and the check slots; the whole check's seconds; the planner's time; the plain
session's seconds before its first edit; the start of a session on a group; the share of session workers that end
early; the suite run in parts. Of 40 inputs by the program's own marks: 12 measured, 3 counted, 2 fitted, 23 assumed
(the earlier count of "20 assumed" was the design document's).

Counted places: a place is one part of a definition outside tests (outline and body apart). A plan's count of
definitions times about 2.7 (2.0 to 3.6, from three jobs) gives counted places. Mixing the two is a fault already made
here (about 2.7 times).

The kinds of job: places moved by commands, many like places, linked places, places that need thought. For unseen code
read the last.

**Speed-up against one plain session** [c, estimates; 600 draws of every input; 16 lanes and 4 slots; the cut with
outlines trusted; kinds in the order above; with the three measured inputs of 12 December]:

| plain-session length | speed-up | minutes gained |
|---|---|---|
| one hour | 1.41, 1.83, 2.21, 2.32 | 17 to 34 (10th to 90th 1.06 to 3.09) |
| four hours | 2.41, 2.98, 3.47, 3.66 | |
| eight hours | 2.87, 3.45, 3.91, 4.09 | 309 to 359 |

With 50 lanes and 16 slots: 1.50 to 2.94 at one hour and 2.96 to 4.17 at eight. Where the codebase's own runner already
runs its tests in parts: 1.33 to 2.24 at one hour. Under the cautious reading of the cut (the heaviest chain holds 58 %
of the work), only places that need thought pay (1.21 to 1.29 from one to two hours on); the other kinds stay plain
to eight hours. By structure, a four-hour job: 6 % of the work through one hand gives 2.6 to 4.3; 31 % gives 1.7 to 2.2;
64 % gives 1.18 for places that need thought and none for the rest.

**What moves it most** (swing between an input's two ends, mean over reference jobs, from the first computation):
the lanes set (1.75), the whole check's seconds (1.65), the largest connected piece (1.54), the plain session's pace
within its kind (1.49); across kinds, that pace (0.3 to 14 s a place) moves the fine grain from 0.35 to 3.1 at one hour,
more than any fix. The lanes really served were measured for single requests (at least 50 on Sonnet) and not for
sessions with tools side by side.

**The pass line, as a function.** Given a job's counted places, its share through one hand and its whole check's
seconds, the pass line is the least plain-session pace (seconds a counted place) at which the gate leaves the plain
session with a median speed-up of at least 1.5. It is `passLine` in `tools/formula/passline.mjs`. Excerpt for places
that need thought, 16 lanes and 4 slots, whole check 300 s [c]:

| counted places | 3 to 12 % through one hand | 31 % | 45 % | 58 % and more |
|---|---|---|---|---|
| 100 | 7.9 s a place | 12 | 33 | none |
| 350 | 4.4 | 4.7 | 13 | none |
| 600 | 2.8 | 3.8 | 8.8 | none |
| 1,000 | 1.9 | 2.8 | 6.5 | none |
| 2,000 | 1.2 | 1.8 | 4.6 | none |
| 3,000 | 0.9 | 1.4 | 3.9 | none |

"None" is: nothing pays up to 60 s a place. A faster whole check lowers the line; a slower one raises it. A job
whose places are only a share w of its working time needs a speed-up on that share of at least w / (w - 1/3): at w of
a half, 7.8 to 9.0 s a place on 600 places; at a third or less it never pays. The three measured inputs lowered the
gain only a little (zero to 0.16 at one to eight hours).

**Above eight hours**: no term changes form from about 1.3 plain hours on, and the curve flattens toward its limit.
Outside the formula and unmeasured: a plain session summarising its own window (seen once, after 98 minutes at 374 K
tokens), plans for 2,000 to 34,000 places (the largest plan ever made was for 352 places), the account's allowance.

## 6. What changed since v3, and on what ground

| # | v3 had | the design has | why, with the fact behind it |
|---|---|---|---|
| 1 | the whole plan written before any place | the plan is a stream; a piece starts when its borders are out | the front took 18 and 26 minutes on the two big jobs, longer than a plain session's whole run [m] |
| 2 | crashing stand-in bodies, checked against by neighbours | no stand-in can land; behaviour is checked where its parts are real | all three runs not handed back came from it; 23 of 39 places left were charged through it [m] |
| 3 | one place left sends the whole plan back; the head writes the template again | one entry amended alone, by key; the place is answered at the place by a ladder | each failed round failed on one place left, which was known before the check; 329 of 348 places were redone on one job [m] |
| 4 | the third round a hard stop | no rounds | the third round ended a run whose last whole check passed with one stand-in left [m] |
| 5 | writes, checks and looks in a barrier per wave | one graph of tasks, work handed out greedily | the wave's own time was 84 s; requests in flight 1.1 to 3.9 of 16 [m] |
| 6 | a new CLI process for every request | one sender | the process start was 6.5 s of an 11.3 s write; 4.1 s with up to 4 in flight, 12.9 s above 16 [m] (the sender is untried) |
| 7 | variants: a second and third writer on other models | one writer; an alternate of another kind only where cost over chance pays | 33 of 92 places failed on all three, 6.5 expected; the second passed none the first failed [m] |
| 8 | a check of every try in four slots | a fast check; each test once when its places are in; the suite in parts | 1,377 checks on one job, about 82 minutes; a suite of 25 files took 596 s one at a time and 120.4 s in 4 parts [m, owner's PC] |
| 9 | the second model's look on the path of every place | the look beside the path, with an undo | the look took 5.7 s at the median, 3 of 1,346 real looks found a fault, planted faults caught 409 of 410 [m] |
| 10 | one request a place, a worker with no tools | the worker follows the piece: a session with tools on a connected piece or group; the grain computed per job | a plain session moved Hono's places at 0.63 s each (one job, by commands) and a request costs 7 to 14 lane-seconds whatever the place [m, c] |
| 11 | no path for a small job | the gate: the job starts as one plain session | small jobs: the kit's scan alone took about a plain session's whole run [m]; the plain session finished one real job in 268 s where the units design needed 12 minutes [m, one job] |
| 12 | a baseline assumed at 180 s a place | the plain session is a term of its own, with a measured pace by kind | measured 1.5 to 4.7 s a place on the logs; 1.34 and 2.23 on two long jobs of recalled code [m] |
| 13 | a formula with waves and a failure rate of 0.33 % | no waves, no rounds, failures as visits at the place; the whole check an input of the codebase | the old formula missed a left-out run by about 1.8 times; the logs gave 3.7 % of place-rounds left, not 0.33 % [m] |
| 14 | the check slots set by a number from another machine | slots computed from the slot work; the width from a ramp and the provider's refusals | 50 requests in flight were served with no refusal on Sonnet; the provider's part stayed 1.4 to 1.7 s at every width [m, owner's PC and account] |
| 15 | a judge that could not see quality on three jobs of five | a judge proved by a run (tests that fail on the base and pass at the end), hidden checks, about 57 planted faults a job | "faults 0 against 0" meant nothing where most held-out tests did not build [m, the audit] |
| 16 | accepted places kept between rounds (no change) | kept, and a rewrite written once and applied by a program | not a change in kind: the audit found the build already kept them; the report's figure had counted wrongly |
| 17 | the carried work lost unseen | 35 of the 41 mechanisms lost unseen are put back at their stages; 4 stay out on a measurement; 2 stay off | a count of 140 earlier decisions and mechanisms: 80 already in, 19 replaced on a stated ground, 41 lost [c] |

## 7. What was measured since, in short

Kit v3's logs (four runs, one codebase, her Mac, measured on the owner's PC). The cut of three long stretches by nine
plans: the heaviest chain 0.8 to 0.9 % of the places by the plan's own ties, 28 to 43 % with the authors' links added
(cautious); so a job of that kind is open, not shown to pay. Plain sessions on two of those stretches, Hono and Vue
core: 1.34 and 2.23 s a counted place, written largely from recall of the finished code, so the pass line is not met
and the gate would keep both as one plain session. A plain session on the owner's own long tasks (counted from logs):
21 s a place at the middle, but only 9 % of the active time is writing edits and about half is shell commands: if only
the model's own work splits, the ceiling is about 1.6 times. These are all in `FINDINGS.md` with their marks.

## 8. The full documents, in `design/`

- `design/KIT-FINAL-PIPELINE-AND-FORMULA-HYPOTHESIS-2026-12-11.md`: the issues and their fixes (29), decisions D260 to
  D271, the formula in symbols (section 7), the checks and the curves.
- `design/KIT-FINAL-PIPELINE-CARRIED-HYPOTHESIS-2026-12-11.md`: the earlier work carried in, decisions D272 to D283,
  stage by stage with every mechanism under it (section 6), the gate's start (D275).
- `design/CARRY-OVER.md`: the table behind it, one row per earlier decision or mechanism.
- `design/final-pipeline-full.html`: the picture of the whole pipeline (the SVG inline).

All four copies end with the line `DONE`; no line had to be appended. The copies are the owner's documents as they
stood on 12 December 2026, with one change: the absolute folder of the owner's PC is replaced by "<the owner's
projects folder>". The paths they name are the record of where things lay there; nothing in them is needed to run
anything in this folder.

Where the long document and this page differ, the long document's decision with the later date holds, and the facts
are those of `FINDINGS.md`.

DONE
