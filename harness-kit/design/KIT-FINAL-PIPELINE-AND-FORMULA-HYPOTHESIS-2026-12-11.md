# The kit's final pipeline and the formula that describes it: a reasoned hypothesis (11 December 2026)

Written by session 547671f6 (kind analyse, Fable; no helper, no session of its own) on the brief given by the
positions session. The owner's words of 11 December in that brief, and the two relayed later (section 1), outrank
this file. State file: `research-tree/build/KIT-FINAL-PIPELINE-STATE.md`. Decisions D260 to D271 continue the kit's
own numbers.

**Standing. A design on paper and a formula computed by programs. No model was called, no pipeline built or run,
no job tested, nothing installed, and he has not passed it.** Marks: [m] measured (the four logged runs of the old
kit, the one test by hand, counts on recorded changes); [c] computed by a program of this session; [fit] fitted by
earlier sessions; [quoted]; [assumed]; [mine] this session's reasoning. **Every figure of the formula is an
estimate, not a test.** Facts are taken from `research-tree/build/KIT-CURRENT-FACTS.md`; rules from the designs.

Not reached by a graph of thoughts: one session read the facts, the eight designs and their notes itself, sorted every issue by its fix, joined the fixes into one pipeline by the designs' own laws, wrote the formula term by term and tried it by programs; no separate thoughts were generated or scored.

Programs: `C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/final/` (`model.mjs` the formula,
`run.mjs` the checks, sweeps and curves, `page.mjs` the page). Outputs: `kit-sandbox/runs2/formula/final/FINAL.md`
(every table) and `final.json`.

## 1. What was asked

His words, in short: stop testing small jobs; "finalize the formula that actually properly describes the pipeline
with the fixes attached"; "Are the structural, architectural aim, all those fixes fixed?"; then try the formula
over its variables, draw its curve, "where it pays off, how much it pays off", and compare with other papers;
"splitting the code into independent pieces is not a problem anymore ... The surrounding infrastructure of that
work is what is our problem". Relayed later the same day: "calculate that for jobs above 1 hour, reaching to
around 6, 7, 8 hours as well ... if it accurately describes everything up to 8 hours, we can expect it will be
consistent ... above 8 hours as well ... If I'm wrong, let me know"; and "the reason of whether speed up happens
or not cannot depend on time itself. Because if we have a process that will take 1 hour and it is extremely
serial ... we would get no speed up".

## 2. The answer in short

1. **Every one of the 29 issues has a fix on paper at the level of its cause, with three reservations** (section
   3): on the route of single requests the worker still cannot run what it wrote, which is worked round and priced,
   not removed; what a test proves about a result's quality rests on a meter never run; and one new issue has no
   fix: nothing predicts a plain session's pace for a job before it runs, and the gate needs it.
2. **The final pipeline is one design** (section 6). The cut by positions is the given. Around it: only what
   crosses pieces is fixed first, in a plan used while it is written; the worker follows the piece (one request for
   a place that stands alone, a session with tools for a connected piece or a group, chosen by a computed grain);
   checks sit in four places, each once; there are no rounds: a failure is answered at the place; one whole check
   ends the job; a gate keeps a job as one plain session where the pipeline would not be faster in nine of its own
   draws in ten.
3. **The formula has no input of time** (section 7). Its inputs are the job's places and how they hang together
   (the largest connected piece, the longest chain), what a place costs the plain session and what it costs the
   pipeline, the widths really served, the fixed parts. A plain session's hours are a result. A job that is one
   chain, or mostly one piece, gets no speed-up at any length: the gate hands it to one plain session [c].
4. **Where it pays, by the formula** [c; 16 lanes and 4 slots; the cut as counted with outlines trusted; median
   and 10th to 90th of 600 draws of every input]. From jobs of 30 to 60 plain-session minutes up. At one hour 1.4
   to 2.1 times (17 to 31 minutes gained); at four hours 2.4 to 3.3 times; at eight hours 2.8 to 3.7 times (about
   5 to 6 hours gained). With 50 lanes and 16 slots really served: 1.5 to 2.5 at one hour, 3.0 to 4.0 at eight.
   Half the time is reached from 35 minutes (places that need thought) to 1.75 hours (places moved by commands).
5. **What moves the answer most**: the lanes really served, the whole check's seconds, the largest connected
   piece, and the plain session's own pace for the kind of job. If the cautious reading of the cut is the true
   one (64 % of the work in one piece) the pipeline gains nothing below seven hours and 1.2 to 1.3 times above.
6. **Checked as far as anything exists to check against** (section 8): no nonsense at 30,000 points over every
   range; the stages shared with the old kit agree with its four logs; the one timed run of sessions on groups is
   met within a tenth; the emulator within its own error. **The final pipeline itself cannot be checked until it
   is built, and no job measured so far takes a plain session an hour: the whole one-to-eight-hour region is
   computed.**
7. **Beside the published work** (section 10): published pipelines report 2 to 2.6 times on jobs of 9 to 46
   minutes built from nothing with tests off the clock, and slower than one agent where tests and merges are in
   the loop. Nothing published measures hour-long changes to an existing repository against a plain session. The
   formula with its gate and its measured baseline could be claimed today as a model; a speed claim needs the
   pipeline built and timed.

## 3. Every issue with its fix

Kind as the architecture design sorted it (its section 3.2). "Removes": the cause no longer exists in the final
pipeline. "Works round": the cause stays and its cost is bounded.

| | issue | kind | fixed by | level of the fix | removes the cause? |
|---|---|---|---|---|---|
| T1 | the two arms met different machine load | test | D236's rule; one queue of slots (D246) | test rule | removes, for a later test |
| T2 | a kept round counted as thrown away | test | corrected in the facts file | record | removes |
| T3 | the kit's clock holds its set-up | test | map and base verdicts kept between jobs (D192); set-up a term of its own (D267) | structural | removes |
| T4 | the judge cannot see quality on three jobs of five | test | a judge that fails the base; planted faults as a meter (D199); checks hidden from writers (D200) | test rule | works round: the share of accepted changes that carry a fault is unmeasured for every design |
| T5 | the jobs took under 22 minutes | test | his ruling; D236; the gate | aim | removes as a rule; no hour-long job is measured yet |
| B1 | crashing stand-ins charged to the place | build | behaviour checked where its parts are real (D254); no stand-in can land (D211) | structural | removes |
| B2 | one place left sends the whole plan back | build | one entry amended, by key (D220, D256); the place answered at the place (D257) | structural | removes |
| B3 | writes, then checks, then looks, behind a barrier | build | one graph of tasks, greedy hand-out (D214, D215) | structural | removes |
| B4 | no path for a small job | build | the gate (D243, D266) | architectural | removes |
| B5 | a new process for every request | build | one sender (D225) | build | removes |
| S1 | 16 lanes and 4 slots where more was asked | setting | a window that finds its width (D231, D232); slots computed (D190) | setting to computed | removes; the width a plan really serves is unmeasured |
| S2 | the third round a hard stop | setting | no rounds (D265) | structural | removes |
| S3 | planted faults on three changes in ten | setting | about 57 a job (D199) | setting | removes |
| S4 | the strongest model for the head and for third tries | setting | model by seconds for a landed place (D228); alternates by cost over chance (D206) | rule | removes for tries; the head's table is not measured |
| R1 | second writers on other models | rule | one writer; the alternate is a writer of another kind (D206, D207) | rule | removes |
| R2 | a failed change is made again, never mended | rule | mended in place by a writer with tools (D257); a session mends its own group (D242) | architectural | removes on the coarse grain; on the fine grain one remake stays, then the writer with tools |
| R3 | one place left fails the round | rule | redundancy at the place (D205); no whole check on an incomplete result (D255) | structural | removes; nothing unfinished is handed back, on purpose |
| St1 | the whole plan before any place | structural | the plan used while written (D218); parts side by side (D219); only what crosses pieces (D243) | structural | removes |
| St2 | the look on every place's path | structural | the look beside the path, with an undo (D195) | structural | removes |
| St3 | a test run for every place and try | structural | a fast check alone; each test once when its places are in (D185, D186) | structural | removes |
| St4 | what is learned reaches the plan at the round's end | structural | an entry changed at once (D256); joins in order of use (D254) | structural | removes |
| St5 | the scan a phase in front | structural | its requests tasks of the graph (D222, D230); the map kept (D192) | structural | removes as a phase; its seconds are assumed |
| A1 | the worker holds nothing and has no tools | architectural | the worker follows the piece (D262 here, on D238 and D242) | architectural | removes for connected pieces, groups and every place a request fails; on single places it is worked round by D185, D195, D207 and priced in the formula |
| A2 | the grain is one place | architectural | the grain computed for the job (D262) | architectural | removes |
| A3 | all checking outside the maker | architectural | four places (D244, D254) | architectural | removes on the coarse grain; on the fine grain a one-second check outside stays for every written version |
| A4 | every shared decision first, closed in a round | architectural | only what crosses pieces, open to amendment (D243, D256) | architectural | removes |
| A5 | the loop finishes the work, not the worker | architectural | the ladder at the place (D265) | architectural | removes |
| M1 | the baseline assumed, not measured | aim | the plain session a term of its own with measured pace by kind (D267); D236 | aim | removes; pace on hour-long jobs is unmeasured |
| M2 | the design judged against its own floors | aim | every line against the plain session; the gate (D266) | aim | removes |

**Open, with no fix at the level of its cause.** (1) The gate has to know the plain session's seconds a place for
a job before it runs; measured values run from 0.63 to 10 s by kind of job and nothing predicts the kind. Field:
workload characterisation in performance modelling (notes 7.5 of `MECHANISMS-PERFORMANCE-MODELS.md`). No fix is
made up here; the gate takes the kind as given and its error is in the bands. (2) Which reading of the cut a
real plan makes true (D243's own open line). (3) Two of 39 places left in the logs are unexplained.

## 4. The graph of decisions, and the decisions

D260 (the issues and their fixes) and D261 (the given) decide D262 (the worker and the grain). D262 decides D263
(what is fixed first), D264 (checking) and D265 (failures and the hand-back). D262 to D265 decide D266 (control
and the gate). D266 decides D267 (the formula), which with D268 (its inputs) decides D269 (what the curves say).
D269 decides D270 (beside the published work) and D271 (what is on paper and what is measured first).

### D260. Every issue is carried to the fix at the level of its cause, and what is only worked round is said

**Depends on.** His question whether all the fixes are in; the architecture design's table; the eight designs.

**Alternatives.** (a) Join the five field designs (the kit of single requests). (b) Take the units design alone.
(c) For each of the 29 issues take the fix that acts at the level of its cause, whichever design holds it, and
mark each as removing or working round.

**Ruled out.** (a): it leaves A1 to A5 in force (the architecture design, section 3.6). (b): it drops fixes any
architecture needs (the fast check, tests by readiness, keys, the ladder) and its own sentence on unfinished
pieces reproduces the measured failure (D258).

**Choice.** (c); section 3 is the table. Three reservations and three open points are stated there.

**Why.** An issue's kind is the level of the least change that removes it; a fix below that level is a workaround
whose cost stays (the method notes 2.2, 2.8). The owner's ruling of 11 December is that method.

**Rests on.** record: `docs/program/hypotheses/KIT-ARCHITECTURE-FLAWS-HYPOTHESIS-2026-12-11.md` ;
record: `docs/program/learning/MECHANISMS-ARCHITECTURE-FLAWS.md` ;
record: `docs/program/hypotheses/KIT-ROUNDS-FROM-CAUSE-HYPOTHESIS-2026-12-11.md` ;
record: `research-tree/build/KIT-CURRENT-FACTS.md`

**Refuted if.** A built run is decided by an issue outside the table, or by one marked "removes".

### D261. The given: the cut by positions, with its three kinds of piece

**Depends on.** His ruling that the split is solved; the positions design's D157 and D161; the logs.

**Alternatives.** (a) Cut by the head's judgment into units. (b) Cut by file or package. (c) The positions cut as
it stands: a place depends on its neighbour's outline, not its inside, with four listed exceptions; a one-way read
of an inside is an order; reads that close a circle make a connected piece for one hand; the rest is places that
stand alone.

**Ruled out.** (a) and (b): they give up the one part measured to work: 0 of 1,005 accepted places misfitted and
14 of 810 asked for something not given [m].

**Choice.** (c). The job's structure is then three numbers the cut reports before any work: the places, the
largest connected piece's share of the work, the longest chain of orders.

**Why.** His ruling, and the measured fit. The cut's own count: with outlines trusted the largest connected piece
holds a median 12 % of the work on 57 large jobs and 6 % on the nine hour-long ones; read cautiously, 64 % [c].
Which reading a real plan makes true is not measured.

**Rests on.** record: `docs/program/hypotheses/KIT-POSITIONS-HYPOTHESIS-2026-12-10.md` ;
record: `research-tree/build/units/kit-fields/PIECES-COUNT.md` ;
record: `research-tree/build/KIT-CURRENT-FACTS.md` ;
count first: on real plans of large jobs, the largest connected piece and the longest chain.

**Refuted if.** Accepted pieces written apart under this cut misfit more often than 3 in 1,000; or real plans show
the cautious reading.

### D262. The worker follows the piece, and the grain is computed for the job

**Depends on.** D260, D261; the architecture design's D238, D241 (left open) and D242; the lanes design's D221;
the rounds design's D207; `MECHANISMS-PARALLEL-SCHEDULING.md` 5.2 and 5.3.

**Alternatives.** (a) One request a place everywhere. (b) Sessions on groups of 45 places or more everywhere.
(c) Put the choice to the owner. (d) One architecture at two grains, the grain a computed number. Fine: a place
that stands alone goes to one request; a connected piece goes to one session with tools. Coarse: places are
grouped, each group to one session with tools, the connected piece being one group. A program computes both from
measured inputs and takes the shorter.

**Ruled out.** (c): a design question is derived, not asked. (a) alone: a request's work for a place is about 7 to
14 lane-seconds [c from m] whatever the place; a plain session needs 0.6 to 1.5 s for places it moves by commands
or repeats, so on such jobs the fine grain is slower than the plain session at 16 lanes [c]. (b) alone: on places
that need thought the fine grain is the shorter at small and middle sizes [c], and a group's start is paid for
every group.

**Choice.** (d). The smallest group is three starts' worth of work (D242). The number of groups is the one that
gives the shortest time, not the largest possible [c: more groups add starts, landings and reruns].

**Why.** The two demands of D238 (hold nothing between pieces; hold and run the work inside a piece) are separated
at the scale the cut itself gives. The field's law for the size of a piece: it "depends on the machine, on the
size of an element and on the cost of the function applied" and is computed from measured times, never set once
(notes 5.3) [quoted there]; work efficiency is the parallel program's work over the best serial program's (5.2),
which here is the request's seconds over the plain session's seconds a place. So D241 needs no ruling: both
candidates are the same design at two values of one computed parameter.

**Rests on.** record: `docs/program/learning/MECHANISMS-PARALLEL-SCHEDULING.md` ;
record: `docs/program/hypotheses/KIT-FIELD-4-LANES-AND-PLAN-HYPOTHESIS-2026-12-11.md` ;
record: `docs/program/hypotheses/KIT-FIELD-3-ROUNDS-HYPOTHESIS-2026-12-11.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/final/FINAL.md` ;
assumption: a session given a group and its borders works at 1 to 1.5 times the plain session's seconds a place.

**Refuted if.** Built, the grain the program picks is the slower one on more than a third of jobs chosen in
advance.

### D263. Fixed first: only what crosses pieces, in a plan used while it is written, keyed, amended at once

**Depends on.** D262; D218, D219, D220 (lanes); D243 (architecture); D253, D255, D256 (rounds from cause).

**Alternatives.** (a) The whole plan first, closed while places are written. (b) Seams for groups only. (c) One
rule for both grains: the plan holds the declarations and promises that cross a border between pieces; entries
come in the order of leaning, risky ones first; each is built as a stub and given a fingerprint when it arrives;
a piece starts when its borders are out; an entry found wrong is changed at once, alone, and only its holders are
made again.

**Ruled out.** (a): the measured front (18 and 26 minutes) and the late feedback (St1, St4). (b) alone: on the
fine grain every changed outline crosses a border.

**Choice.** (c). Fast output is not bought for the plan (D229): with the plan off the path it buys only where the
stream starves the lanes, and it doubles that request's tokens.

**Why.** A consumer may start on an item as soon as it is final (pipelining; notes 3.1); a key compared before
binding refuses a mixture before anything runs (notes 4.2). Only the bottleneck moves the heavy-load line
(`MECHANISMS-PERFORMANCE-MODELS.md` 2.3), which is why D229 is dropped.

**Rests on.** record: `docs/program/hypotheses/KIT-FIELD-4-LANES-AND-PLAN-HYPOTHESIS-2026-12-11.md` ;
record: `docs/program/hypotheses/KIT-ROUNDS-FROM-CAUSE-HYPOTHESIS-2026-12-11.md` ;
record: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md` ;
assumption: a plan written in a forced order, in parts, is as good as one written freely.

**Refuted if.** Plans so written need amendments on more than about 2 % of places.

### D264. Checking in four places, each once; the look in its measured open form

**Depends on.** D262; D185 to D189 (checks); D195 to D202 (look); D244; D254, D255.

**Alternatives.** (a) Every check for every place (the old kit). (b) Only the maker's own checks. (c) Alone and at
once: the fast check of a place against the plan's declarations; a session's own build and tests inside its
group. In order of use on the accepted copy: each test once, when every place it reaches is in. Beside the path:
the look, with an undo. Once: the whole check, on a result whose keys agree.

**Ruled out.** (a): St3. (b): a writer passes its own tests while wrong (D244).

**Choice.** (c), with one change to the look design: its D201 (the look as the check of a witness) is not taken.
Its own line reads "refuted if ... its time is not under half the open look's"; the open look measures 1.9 s of
model time and 5.7 s with the old process start [m], and a witness check adds output to the look and to every
write. The other look decisions stand (D195, D197, D199, D202; D196's "all until measured").

**Why.** Each check sits where its inputs exist (D254) and where it is cheapest and complete (D244). A design's
own refutation line, met by a measurement, settles its decision.

**Rests on.** record: `docs/program/hypotheses/KIT-FIELD-1-CHECKS-HYPOTHESIS-2026-12-11.md` ;
record: `docs/program/hypotheses/KIT-FIELD-2-LOOK-HYPOTHESIS-2026-12-11.md` ;
record: `research-tree/build/units/formula-paper/C1-LOGS.md` ;
record: `research-tree/build/units/kit-fields/MEASURED-HERE.md` ;
assumption: the fast check takes 0.3 to 3 s.

**Refuted if.** The fast check's median is above 3 s on a target codebase; or late tests blame the wrong place in
more than one failure in five.

### D265. No rounds: a failure is answered at the place, by a ladder; the hand-back is whole

**Depends on.** D263, D264; D204 to D211 (rounds); D250 to D258 (from cause); D245.

**Alternatives.** (a) Rounds behind a whole check. (b) The ladder: a failure is classed by a program; the
carrier's and a neighbour's cost no try; one remake told the verdict; then a writer with tools on the accepted
copy, at once; a place still open when all else is in goes to that writer again; a session that leaves its group
is run again or cut smaller; only then one session finishes the job. A fault in the plan is an amendment (D263).
The whole check runs once; a fault there goes to one mending session.

**Ruled out.** (a): each measured failed round failed on one place left, which the kit knew before the check [m].

**Choice.** (b). Where D208's amendment at the round's end and D256's amendment at once differ, D256 holds: the
same size, earlier. D209 is replaced by D254 and D255, as the rounds redo says.

**Why.** Redundancy belongs at the part (D205); an alternate must differ where the difficulty lies (D206); a part
that cannot be made under its contract is reported to whoever holds the contract (D257).

**Rests on.** record: `docs/program/hypotheses/KIT-FIELD-3-ROUNDS-HYPOTHESIS-2026-12-11.md` ;
record: `docs/program/hypotheses/KIT-ROUNDS-FROM-CAUSE-HYPOTHESIS-2026-12-11.md` ;
assumption: a writer with tools leaves one in four of the places it is given, and the last session needs 60 to
1,200 s for each place still open; count first: a full session on the places one request and one remake leave.

**Refuted if.** The writer with tools finishes fewer than four in ten of such places.

### D266. Control: one program, one sender, a window that finds its width; and a gate that defaults to the plain session

**Depends on.** D262; D214, D215 (lanes); D225, D226, D231, D232 (requests); D246; D236 and D243's gate.

**Alternatives.** (a) A lead session decides turn by turn. (b) A fixed width and a fixed rule "jobs over an hour".
(c) One program hands out every task from one queue, sends every request through one sender, queues every build
and test command on the slots, and finds the width by a ramp and the provider's refusals. Before the job it
computes the three routes (one plain session, the fine grain, the coarse grain) by the formula, drawing every
input it cannot know from its range, and leaves the plain session only for a grain that is faster in nine of its
draws in ten.

**Ruled out.** (a): 83 s a hand-over measured on 2 December. (b): length is a result, not a cause; a long job
that is one chain gains nothing, and the rule would send it into the pipeline.

**Choice.** (c).

**Why.** The baseline rule: what cannot beat the naive course has something wrong (D 7.2). A limit is computed
against the objective, with its risk, not set by a name. The gate is what makes "never slower by design" hold
(D240, requirement 7) and what answers M2.

**Rests on.** D 7.2 ; record: `docs/program/hypotheses/KIT-FIELD-5-REQUESTS-HYPOTHESIS-2026-12-11.md` ;
record: `docs/program/hypotheses/KIT-ARCHITECTURE-FLAWS-HYPOTHESIS-2026-12-11.md` ;
assumption: the platform lets one program start, watch and stop sessions and requests; count first: the width one
account under a plan really serves, held for two minutes.

**Refuted if.** Jobs the gate sends into the pipeline come out slower than their plain session more often than one
in ten.

### D267. The formula: every stage a term; structure and cost as inputs; time only as a result

**Depends on.** D262 to D266; the formula hypothesis (D174 to D183); what the logs showed it got wrong;
`MECHANISMS-PERFORMANCE-MODELS.md` 1.2, 2.2, 2.3, 3.3, 3.4, 6.5, 7.5.

**Alternatives.** (a) The old formula with new numbers. (b) The emulator. (c) A new composition of the same laws
for the final pipeline's stages (section 7).

**Ruled out.** (a): its structure is off where the logs could test it (waves a round; why a round fails) and it
describes stages the final pipeline does not have. (b): a simulator explains nothing alone and misses a left-out
job by 2.4 times; it is kept as a check.

**Choice.** (c). What the logs corrected is built in: no waves (the final pipeline has none); no rounds (failures
are visits at the place, added to the lane work, with a tail for the last of them); the look at its measured
seconds; the whole check as an input of the codebase; the lanes really served as an input; the plain session as a
term of its own whose pace is an input by kind of job.

**Why.** Laws that hold for any distribution fix the structure; only what no law gives is an input (N 1.1; the
performance notes 7.6). The writing lies between the largest of the lane, slot and chain demands and their sum
(3.3). His point is the formula's own: speed-up comes from how the job cuts and what a piece costs each side.

**Rests on.** record: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md` ; N 1.1 ;
record: `docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md` ;
record: `research-tree/build/units/formula-paper/C1-LOGS.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/final/FINAL.md`

**Refuted if.** With the pipeline built, the terms computed from a run's own counts miss its time by more than the
spread between two runs of one job (1.3 times for the old kit).

### D268. The inputs: 40, each measured where it is measured and a band where it is assumed

**Depends on.** D267; the facts file; the test by hand; the counts.

**Alternatives.** (a) Central values only. (b) Every input with its centre, its two ends, its mark and its
source, in the program; drawn from its range for every band; the two readings of the cut kept apart, not mixed.

**Ruled out.** (a): the answer turns on inputs nobody has measured.

**Choice.** (b). Of 40 inputs 15 are measured, 3 counted, 2 fitted and 20 assumed (the table is `INPUTS` in
`model.mjs` and on the page). The plain session's slowing past its measured 22 minutes is left out of every band
and shown apart: nothing measures it, and it would only raise the figures.

**Why.** A number is only as good as the knowledge of how it was obtained (D 1.1); the five test jobs and the
three counted codebases are samples of convenience (D 1.2).

**Rests on.** D 1.1 ; D 1.2 ; record: `research-tree/build/KIT-CURRENT-FACTS.md` ;
record: `research-tree/build/units/kit-fields/UNITS-TEST.md` ;
assumption: the twenty assumed bands hold the true values.

**Refuted if.** A measured input falls outside its band.

### D269. What the curves say: structure decides, cost and width scale, length only sets what a gain is worth

**Depends on.** D267, D268; his two relayed messages.

**Alternatives.** (a) Curves against the job's hours only. (b) Two views: speed-up against structure (the share
of the work that goes through one hand; the longest chain), by cost and width; and jobs of one to eight plain
hours by structure, the fully serial one among them, with the minutes gained.

**Ruled out.** (a): it invites the reading he warned of, that length causes the gain.

**Choice.** (b); section 9.

**Why.** In the formula a longer job of the same structure is faster relative to the plain session only because
the fixed parts (the whole check, the first reading, a start a group, the plan's less-than-proportional growth)
are spread over more work; the level it rises to is set by structure and cost: at most one over the largest
connected piece, and the plain session's seconds a place over the pipeline's seconds a place on its busiest
resource.

**Rests on.** record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/final/FINAL.md` ;
record: `docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md`

**Refuted if.** Built and timed, two jobs of one structure and cost but different length differ in speed-up by
more than the fixed parts explain.

### D270. Beside the published work: a model can be claimed now, a speed-up only after a build

**Depends on.** D269; `research-tree/build/units/formula-paper/POSITION.md` and its collections.

**Alternatives.** (a) Claim the computed speed-up. (b) Claim what is in hand, and name what a paper would still
have to measure.

**Ruled out.** (a): a computed curve is not a tested one.

**Choice.** (b); section 10.

**Why.** A published gain is never a reason (rule 9); the comparison says where the opening is, not that it is
won.

**Rests on.** record: `research-tree/build/units/formula-paper/POSITION.md` ;
record: `research-tree/build/units/formula-paper/COLLECT-PIPELINES.md`

**Refuted if.** A published pipeline is found that measures hour-long changes to existing repositories against a
plain session with the repository's tests on the clock.

### D271. What is on paper, and what is measured first

**Depends on.** D268, D269; D249 and D259; his word that small jobs do not matter.

**Alternatives.** (a) Build the pipeline and run pairs. (b) More tests by hand on small jobs. (c) Measure, where
each arises, the few inputs that move the answer; build only then; then time jobs chosen in advance with the
formula's prediction sealed before each.

**Ruled out.** (b): his ruling. (a) first: a pair gives one total.

**Choice.** (c), none without his word, in the order the sweep gives: the width one account really serves; the
whole check and the fast check on the target codebase (machine time, no tokens); the cut of two real hour-long
jobs by a plan (which reading holds); one plain session on a job of an hour or more; a writer with tools on the
places a request leaves.

**Why.** The input that moves the answer is measured where it arises (D183); section 8's order is the sweep's.

**Rests on.** record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/final/FINAL.md` ;
record: `docs/program/hypotheses/KIT-ARCHITECTURE-FLAWS-HYPOTHESIS-2026-12-11.md` ; record: `CLAUDE.md`

**Refuted if.** The inputs measured apart do not predict a built run within the spread between two runs.

## 5. Consistency across the decisions

- D262 settles what D241 left open without a ruling: one design, the grain computed. D263 to D265 hold at both
  grains; nothing in them needs the one-request worker or forbids it.
- Three decisions of the field designs are not carried, each on a stated ground: D201 (its own line met by the
  measured look), D229 (the plan is off the path after D218), D209 (replaced by D254 and D255, as the redo says).
  D208's timing gives way to D256. Every other decision of the eight designs stands as written.
- The gate of D266 makes D236's aim hold: where no grain is surely faster the job is the baseline.
- D267 has no term the pipeline of section 6 lacks and no stage without a term; D268's marks are those of the
  facts file; D269 reads only what D267 computes.
- The three limits of the earlier designs stand: the person's files change once, behind the whole check; one
  writer for each text; nothing unfinished is handed back.

## 6. The final pipeline, stage by stage

| stage | what runs | on what | parameter, and where it comes from |
|---|---|---|---|
| 0. Between jobs | programs keep the map of positions, the map of which test reaches what, the base's verdicts, warm checkers | the codebase | kept by content hashes (D187, D192) |
| 1. First reading and gate | the head reads the request and names the places; a program cuts them (D261) and computes the routes (D266) | the map | routes by the formula; a grain only if faster in nine draws in ten [computed] |
| 2. Plan | the head writes what crosses pieces, as a stream; each entry stubbed, keyed, looked at against his words; a hidden check for each entry that states a behaviour | the cut | parts side by side: the number that makes the writing shortest [computed, D219] |
| 3. Writing | fine grain: one request a place, a session on the connected piece; coarse grain: a session with tools on each group, in its own copy | released pieces | lanes: a window from a ramp and refusals (D231); groups: the number that gives the shortest time, each at least three starts of work [computed] |
| 4. Checks | fast check at once; tests once when their places are in, joined in order of use; the look beside the path; planted faults as the meter | the accepted copy | slots computed from the slot work (D190); about 57 planted faults a job (D199) |
| 5. Failures | the ladder of D265; amendments by key | the place, the entry | order of alternates by cost over chance (D206) |
| 6. Whole check and hand-back | once, on a result whose keys agree; a mending session if it fails; then his files change once | exactly what is handed back | none |

## 7. The formula

```
plain session   = a + b n                              a, b by kind of job [m]; hours are this result
fine grain      = (1 + w) [ F0 + R1 + tails + tests + whole ]
  l    = v_w t_w + v_r t_r                             lane seconds a place
  A    = [ n_r l + plan parts + e n t_w + psi n_r (r l + plan(r)) + phi n_r S_alt ] / (p served - 1)
  B    = [ n_r v_w s_f + (1 - rho) U + t b x g n ] / c
  L    = max(d, delta n) (1.7 t_w + s_f)               the longest chain of orders
  W    between max(A, B, L) and A + B + L              taken at the balanced point
  R1   = max( t_first + W , plan stream + one place , start + b x g n )   lanes or slots; the plan; the connected piece
  tails  = the last writer with tools to end + places still open (a writer again; then one session)
  tests  = rho U / c + (G - 1)(t_w + s_f + rho_g U / c)
  whole  = C (1 + pi) + pi (a start + 2 b m n)
coarse grain    = (1 + w) [ F0 + R1 + reruns + faults at joins + landings + whole ]
  k    groups, 2 to min(sessions at once, n / (3 start / (b x))), the k of the shortest time
  R1   = max( rel H + max(start + b x n s, t b x n / c) , H + start + b x n / 2k )
  s    = max(i / k, g, delta);   H = H350 (n / 350)^beta_h
final           = the gate's route: plain, fine or coarse
limits for very large jobs:
  fine    b / ( (1 + w) [ max( (1 - g)(l + ...)/p , (1 - g) v_w s_f / c , delta (1.7 t_w + s_f) , g b x ) + g_a^2 phi t_hard + 2 pi b m ] )
  coarse  1 / ( (1 + w) x [ max(i / k, g, delta, t / c) + reruns ] + ... )
```

n places; g the largest connected piece's share of the work; delta the longest chain as a share of the places; p
lanes, c slots; n_r = (1 - g) n. The other symbols are the inputs of `model.mjs`, each with its mark.

## 8. The checks, and the sweep (all [c]; `FINAL.md` has every table)

- **No nonsense.** 30,000 points over every input's whole range, 5 to 200,000 places, 1 to 256 lanes: no time that
  is not a positive number, the writing always inside its two bounds. About 105,000 steps of 5 % in inputs whose
  direction is known: none ran the wrong way. At 30 million places the speed-up is within 5 to 11 % of the stated
  limit on every kind.
- **The four logged runs, stage by stage.** The lane and slot demands from a run's own counts are 0.57 to 0.80 of
  its measured writing; with the old kit's measured waves added, 0.91 to 1.03. The plan law used is 1.1 to 1.6
  times the measured requests on the two large jobs and twice too long on the 5-place job. The plain session's
  term is fitted on those runs and is no test.
- **The one timed run of sessions on groups** (the test by hand): the coarse grain with that job's own counts gives
  656 s against 721 s measured; left to itself the gate keeps that job as one plain session, which was the faster.
- **The emulator**: the fine grain is 1.0 to 1.2 times the emulator's joined kit at 3,000 places and 1.8 times at
  350; with the old build's 12 minutes of program time put back in front, 0.70 to 0.96. The coarse grain is 0.76
  to 1.07 of its units design. The emulator's own left-out error is 2.4 times.
- **One input at a time** (swing between its two ends, mean over eight reference jobs): lanes set 4 to 64, 1.75;
  the whole check 100 to 1,300 s, 1.65; the largest connected piece 6 to 31 %, 1.54; the plain session's pace
  within its kind, 1.49; how the head's seams grow, 1.45; lanes really served, 1.22. Eleven inputs move nothing by
  more than 3 %. Across kinds of job the plain session's pace (0.3 to 14 s a place) moves the fine grain from 0.35
  to 3.1 at one hour: more than any fix.
- **In pairs** (861 pairs at their four corners): the strongest joint effects are the connected piece with the
  lanes, and the lanes set with the lanes served. The worst corner of any pair gives 0.68 to 1.25, the best 2.6 to
  7.4, on the reference jobs.
- **Tokens** (wide estimates): the coarse grain counts 1.1 to 1.2 times the plain session's tokens on three kinds
  and 1.4 to 1.9 on places moved by commands; the fine grain 1.0 to 1.5 times, and 15 times on places moved by
  commands, where the gate never takes it.

## 9. The curves

**By structure** (a job of four plain hours; 16 lanes, 4 slots; gate in) [c]:

| share of the work through one hand | 6 % | 12 % | 20 % | 31 % | 45 % | 64 % and more |
|---|---|---|---|---|---|---|
| places moved by commands | 2.7 | 3.0 | 2.4 | 1.8 | 1.4 | 1 (plain session) |
| many like places | 3.5 | 3.5 | 2.6 | 2.0 | 1 | 1 |
| linked places | 4.1 | 3.9 | 2.9 | 2.3 | 1.7 | 1 |
| places that need thought | 4.3 | 4.1 | 3.3 | 2.3 | 1.7 | 1 |

A longest chain up to a tenth of the places changes nothing; at three tenths the speed-up is about 2; a job that is
one chain is handed to one plain session at every length.

**By length, for the median cut** (median, 10th to 90th; minutes gained):

| kind | 1 h | 2 h | 4 h | 6 h | 8 h |
|---|---|---|---|---|---|
| places moved by commands | 1.40 (1.08 to 1.85); 17 | 1.90; 56 | 2.38; 136 | 2.63; 220 | 2.80 (2.04 to 3.67); 305 |
| many like places | 1.76 (1.41 to 2.18); 26 | 2.32; 69 | 2.84; 157 | 3.09; 245 | 3.23 (2.46 to 4.08); 333 |
| linked places | 2.03 (1.59 to 2.46); 30 | 2.64; 73 | 3.14; 161 | 3.39; 250 | 3.55 (2.65 to 4.39); 338 |
| places that need thought | 2.06 (1.47 to 2.78); 31 | 2.76; 76 | 3.29; 166 | 3.53; 256 | 3.65 (2.78 to 4.52); 345 |

With 50 lanes and 16 slots: 1.48, 1.89, 2.22, 2.50 at one hour and 2.95, 3.47, 3.86, 4.02 at eight. With a tied
piece of 31 %: 17 to 25 minutes gained at one hour (none on places moved by commands) and 217 to 265 at eight.

**His assumption about eight hours.** Inside the formula it holds: from about 1.3 plain hours on no term changes
its form (the lane, slot and group work grow in proportion to the places; the plan and the seams less than in
proportion; the tests and most of the whole check not at all), so the curve keeps rising and flattens toward its
limit: at eight hours it stands at 70 to 77 % of it, at 32 hours at 83 to 89 %. Outside the formula three things
depend on sheer amount, and they are why "accurate to eight hours" cannot simply be carried on. (1) The plain
session summarises its own window: seen once, after 98 minutes at 374 K [m]; its pace after that is not measured,
and that lies inside the one-to-eight-hour region. A session on the connected piece meets the same point at about
13 plain hours for the median cut [c]. (2) The plan: the largest plan ever made was for 352 places [m]; the sizes
here need plans in parts for 2,000 to 34,000 places, never made. (3) The account's allowance: one 98-minute plain
session counted 39.7 M tokens [m]; the plan's window sizes are not published and not measured. And the whole
region rests on computed figures: the old kit's largest job had 352 places and no job timed so far takes a plain
session an hour.

## 10. Beside the published work

| who | jobs | against | reported |
|---|---|---|---|
| SquidAgent | 9 jobs built from nothing; the single agent 9 to 38 minutes | plain Claude Code | 2.6 times on wall time; quality by a rubric, no tests |
| Co-Coder | 28 projects built from nothing; 13 and 46 minutes | its own sequential agent | 1.8 and 2.1 times, "excluding testing" |
| CAID | library and paper tasks; 12 to 42 minutes | one agent | slower on every row; more tasks passed; 2 to 4 times the cost |
| CodeCRDT | 6 tasks under 100 lines | its own sequential mode | 21 % faster to 39 % slower |
| native sub-agents, concurrency on against off | 354 long tasks | the same agent | slower (27.8 against 17.5 minutes on one benchmark); 1.4 to 3.3 times the tokens |

(Figures as `POSITION.md` quotes them from the papers.) Where this curve stands: on jobs of the published length
(under 45 minutes) the gate mostly keeps the plain session; it computes 1.4 to 2.1 times at one hour and 2.8 to
3.7 at eight, with the whole check and the tests on the clock, on changes to an existing repository, against a
plain session. Nothing read measures that region. What a paper could claim today: the model (a composition of
textbook laws with two limited resources, failures answered at the place, a computed grain, a gate, and a serial
baseline measured as another program), with its predictions written before any run. What it would still have to
measure: the pipeline built; 20 or more jobs of an hour or more on several repositories, three runs each, plain
Claude Code and agent teams as baselines, the repositories' tests as judge, tokens reported, each job's prediction
sealed first, and an error per job well under the spread between two runs.

## 11. The seven measures

Time: section 9. Throughput: follows time for one job; across jobs it is bounded by the account's allowance.
Efficiency: the coarse grain does a place's work once, at 1 to 1.5 times the plain session's seconds [assumed];
the fine grain spends 7 to 14 lane-seconds a place whatever the place. Token count and cost: section 8; no money
figure; the head on the strongest model is the dearer part. Quality: the whole check on exactly the result, the
look on every place, hidden checks from the request; which way the fault share moves is not known for any design.
Hallucinations: a name that does not exist fails the fast check within a second or the session's own build.

## 12. What was read, what was not, and the limits

Read in full by this session: the facts file; the positions state file; the rules; the architecture design; the
redo of failed rounds; the five field designs; the formula hypothesis and the log tables; the emulator's report,
specification and results; the test by hand; the counts of pieces and of reach; the position among published
work and its collection; the notes on performance models, parallel scheduling and architecture flaws; both gate
learning files. In part: the positions design (D157 and D161 whole, the other choices). Not read: the notes of
the other four fields beyond what their designs cite; the final design's long file; the stress report; the papers
themselves.

Limits. Nothing here has run. One build on one machine on five Go jobs, four of them logged, stands behind every
measured request, check and plan figure; one job, run once, behind the session on a group. Twenty of forty inputs
are assumed. The kinds of job are four points on a range that is wider than any of them. The formula is one
session's composition and was checked only against what exists. It does not rule the family of methods in or out:
it says what would have to be true, and measured, for the pipeline to pay.

DONE
