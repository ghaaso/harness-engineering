# The kit's flaws by their nature, their causes, and the repair at the level of the cause: a reasoned hypothesis (11 December 2026)

> **Correction, 11 December 2026, 13:00 UTC.** Where this file says the failed rounds failed on errors between places that had each passed their own check, the logs read failing check by failing check say otherwise: each failed round failed on one place left without an accepted change, and no two accepted places misfitted (0 of 1,005). Source: `research-tree/build/KIT-ROUNDS-REDO-STATE.md`. Current facts: `research-tree/build/KIT-CURRENT-FACTS.md`.

Written by session c4442c64 (kind analyse, Fable) on the brief
`research-tree/build/briefs/KIT-ARCHITECTURE-FLAWS-2026-12-11.md`. The owner's words in its section 1, and in
section 1 of `research-tree/build/briefs/KIT-BOTTLENECK-FIELDS-2026-12-11.md`, outrank this file. State file:
`research-tree/build/KIT-ARCHITECTURE-FLAWS-STATE.md`. Decisions D234 to D249 continue the kit's own numbers.

**Standing. A diagnosis and a design on paper, and figures computed with a formula. No model was called, no
pipeline built or run, nothing installed, and he has not passed it.** Marks: [m] measured (the teammate's report,
the audit, the raw-log tables); [c] computed by a program; [fit] fitted by the formula's sessions; [quoted];
[assumed]; [mine] this session's reasoning. A formula's figure is an estimate, not a test.

Section 7 was computed again on 11 December by session 938c14cc with the raw logs' measured inputs (C1-LOGS table (a), the look at 7.6 s) and the pieces count (D249's first row); answers 2, 4, 6 and 7, sections 3.2, 3.3, 5 and 8, D241, D243 and D249 were brought in line. D241 is open since (its Choice).

Not reached by a graph of thoughts: one session read the teaching material itself, wrote the method, sorted the issues and the five field designs by it, set seven architectures side by side and computed their figures with one program on the repaired formula; no separate thoughts were generated or scored.

The method behind every decision: `docs/program/learning/MECHANISMS-ARCHITECTURE-FLAWS.md` ("the notes", with entry
numbers). Program and output: `C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/fields/ARCH/arch.mjs`,
`kit-sandbox/runs2/formula/fields/ARCH/arch.md`.

## 1. What was asked

His words of 11 December, in short: the five field repairs read to him as "rules and regulations to work around this
flaw, not an actual architectural fix"; list the issues by their nature; learn how flaws of architecture and
structure are handled; then move forward with that; and "measure how often the last session also fails". Earlier the
same day: only jobs of an hour or more matter, and the splitting is the part of the pipeline that works.

## 2. The answer in short

1. **Twenty-nine issues, sorted by the smallest change that removes each** (section 3.2): 5 are faults of the test,
   5 faults of the build, 4 settings, 3 rules, 5 structural, 5 architectural, 2 of the aim. The faults of the test
   and of the build cannot carry the loss: with every one granted, the kit is still 5 to 9 times slower than the
   plain session on the longest job [the audit's estimate].
2. **The causes.** Seven of the structural and rule issues follow from the five architectural ones, and those
   follow from two founding choices made on one premise that was never measured. The choices: the worker is one
   request that holds nothing and can run nothing; and everything two places share is decided first, for every
   place, by one head, with the round closed. The premise: that a plain session is slow for each place. It was
   taken as three requests of 60 s a place; measured it is 1.5 to 10 s [m]. The kit's worker needs about 29 to 36 s
   of serial work for a place before any lanes [m: a write 4.4 s of model time, 11.3 s with the build's process
   start; a check 17.3 s; a look 7.6 s. The briefs' 54 s held a fitted look of 33 s that the raw logs correct].
3. **The contradiction.** The worker must hold nothing, so that places can run side by side; and it must hold its
   work and be able to run it, so that it can test and mend what it wrote. The kit took the first and bought the
   second back outside the worker, for every place: a check, a second model's look, remakes, rounds. Four of the
   five field designs make that bought-back part cheaper. None changes the worker.
4. **The five field designs by level.** They remove four structural causes and repair four faults of the build.
   They remove none of the five architectural causes; one of them decides to keep the grain of one place. By the
   formula they still lift the kit to 1.7 to 7.7 at 3,000 places with 50 requests in flight [c, the lanes session's
   joined terms with the raw logs' inputs; 1.5 to 6 as first read with the fitted look]: a compensation can pay. What it costs is in section 3.6.
5. **The repair at the cause.** The unit of work becomes a session with tools on one connected piece of the job,
   tens to hundreds of places: it writes, runs and mends inside itself, at the plain session's own seconds a place.
   Shared decisions are fixed first only where two units meet. One whole check ends the job, as now. A job that
   does not cut stays one plain session. This is the kind of architecture the round of 2 December chose and the
   redesign of 8 December left; what changes against 2 December is the grain, from the measured figures.
6. **Its figure, computed again with the measured inputs** [c; every new term is a band; nothing run; section 7].
   Units, up to 16 at once and 4 check slots: under the trusting reading of the pieces count a job that takes the
   plain session one hour takes about 30 to 35 minutes (23 to 25 saved), one of six hours about 113 to 131 minutes
   (211 to 221 saved); under the cautious reading nothing is saved (-3 to +46 minutes) and the gate keeps two jobs in
   three as one session. The kit with the field designs joined, the look at its measured 7.6 s: 22 to 42 and 218 to
   302 minutes saved (8 to 39 and 120 to 283 with the fitted 30 s it held before). The kit as designed: -74 to +20
   and -205 to +190. So by the formula the joined kit is now ahead of units on three kinds of job at both lengths
   and level on like places, at 50 requests in flight against 16. D241 is open for the owner.
7. **Not known.** Which of the pieces count's two readings a head's seams make true (four units or more are
   possible on 36 of 57 large jobs under the trusting reading, on 8 of 57 under the cautious one);
   how often a unit session fails or leaves its piece; how often the joined result fails the whole check; whether a
   plain session keeps its pace past 22 minutes (nothing longer was measured). Section D249 sizes each measurement;
   the first, a count, is done and leaves the answer to the reading.

## 3. The diagnosis

### 3.1 The aim as scenarios that can be refuted (notes 3.1, 4.4)

- **Time.** A coding job that takes one plain session an hour or more is handed back in half that time or less
  [his words].
- **Hand-back.** Every job the plain session hands back is handed back, and nothing faulty is handed back by a
  judge that can see quality.
- **The other five measures** are reported against the plain session on the same job: tokens counted, tokens on the
  meter, throughput, efficiency, made-up names.

The goal stands outside the system: the plain session on the same job, measured.

### 3.2 Every issue, with its kind, its evidence and what it follows from

The kind is the row of the notes' ladder (2.1) in which the smallest removing change lies (2.2). "Follows from"
names the founding choice, with A1 to A5 the architectural issues of this table and M1, M2 the two of the aim.

| | issue | evidence | kind | follows from |
|---|---|---|---|---|
| T1 | the two arms did not meet the same machine load | the audit's T1 [m] | test | |
| T2 | the lead figure counted a kept round as thrown away | the audit's T2 [m] | test | |
| T3 | the kit's clock holds its set-up, the session's does not | the audit's T3; at most 29 of 455 minutes [m] | test | |
| T4 | the judge cannot see quality on three of five jobs | the audit's T5 [m] | test | |
| T5 | four of five jobs take the plain session under 22 minutes; only jobs of an hour or more matter | the results page [m]; his words | test | M2 |
| B1 | crashing stand-ins, and a neighbour's stand-in charged to the place | all three runs not handed back [m] | build | (the design is silent: A1) |
| B2 | one unaccepted place sends the whole plan back | 329 of 348 places written again [m] | build | |
| B3 | inside a wave: all writes, then all checks, then all looks | no check ran while a request was in flight; 84 s a wave [m] | build | |
| B4 | no path for a small job | the audit's B5 [m] | build | |
| B5 | a new process for every request | start 4.5 s up to 16 at once, 12.8 s above [m] | build | |
| S1 | 16 lanes and 4 slots where the design asks for more | the audit's B7 [m] | setting | |
| S2 | the third round is a hard stop | the audit's B6 [m] | setting | |
| S3 | planted faults on three passing changes in ten | 410 of 1,756 looks [m] | setting | |
| S4 | the strongest model for the head and for third tries | 1.90 of 6.20 points [m] | setting | |
| R1 | second writers on other models, by a law for failures that are independent | 33 of 92 places failed on all three; 6.5 expected [m] | rule | A1 |
| R2 | a failed change is thrown away and made again, never mended where it was made | the redesign's sentence 6; 4 write requests a place [m] | rule | A1, A5 |
| R3 | one place left fails the round, and nothing is handed back while one is left | 3 of 8 runs [m]; a second round 64 % likely at 350 places [c] | rule | A5 |
| St1 | the whole plan exists before any place starts | 18 and 26 minutes before the first place [m]; 17.1 x n^0.55 s a try [fit] | structural | A4 |
| St2 | the look stands on every place's path | the chain's term [fit] | structural | A3 |
| St3 | the tests that reach a place run for every place and every try | 1,377 checks, 82 of 162 minutes [m]; four slots feed 10 to 13 lanes [c] | structural | A3 |
| St4 | what a round learns reaches the plan only when the round ends; errors between places show only at the whole check | 3 of 8 rounds failed the whole check on build and type errors between places that each passed their own check [m] | structural | A1, A4 |
| St5 | the scan is a phase in front of everything | 112 to 249 s on every job; about the plain session's whole run on the smallest job [m] | structural | A4 |
| A1 | the unit of work holds nothing and has no tools: it cannot run or mend what it wrote and is handed its context afresh | the redesign's D111; about 29 to 36 s of serial work a place against 1.5 to 10 s [m] | architectural | M1 |
| A2 | the grain is one place: what is attached to every piece is larger than the piece | a write 4 to 11 s, a check 15 to 17 s, a look 6 to 8 s for work of 1.5 to 10 s [m] | architectural | M1 |
| A3 | all checking sits outside the maker, for every piece | the redesign's D116 | architectural | A1 |
| A4 | every decision two places share is made first, for every place, by one head, and is closed while a round runs | the redesign's D113 | architectural | A1 |
| A5 | the loop finishes the work, not the worker: recovery is by making again and by rounds | the redesign's D119 | architectural | A1 |
| M1 | the baseline was assumed, not measured: three requests of 60 s a place, "one line of requests" | the positions design's section 6; the redesign's D111 and section 5; measured 1.5 to 10 s a place and 4 s a turn, with no slowing to 200 K [m] | aim | |
| M2 | the design's end lines compare the kit with its own floors, never with the plain session's time | "none of those lines compares time or cost with stock" [m, the results page] | aim | |

Kept, and not an issue: the whole check on exactly what is handed back, once. It is the problem's own limit (the
parts must meet once), and it is what "nothing faulty handed back" rests on.

### 3.3 The best case (notes 2.3)

With every fault of the build out, the front and the later rounds set to nothing, 50 requests served as 50 and 16
slots, the kit as designed reaches 1.32, 3.05, 6.48, 4.18 at 3,000 places for the four kinds of job [c, the repair
report]; with the raw logs' measured inputs, 1.16, 2.54, 5.60, 3.87 [c]. At 16 lanes and 4 slots: 0.36, 0.81,
2.16, 1.10 [c]. With the front and rounds as the design has them: 0.54, 1.35, 2.49, 2.00 [c], and 0.45, 1.10, 2.36, 1.71 with the
raw logs' measured inputs [c].

Read by the test: on jobs of many like places the scenario "half the time" is out of reach at the design's widths: the
like-places limit there is set by the slots (a check of 15 to 17 s a try over 16 slots is about what the session
needs for the whole place). With the look at its measured 7.6 s only the quick-check kind moves (2.36 to 2.95 at
3,000 places). On the other kinds the best case meets the scenario only with the front and the rounds
removed and 50 lanes real. So the flaw is not below the structure for any kind, and not below the architecture for
jobs of like places. The model is fitted on one build (notes 2.3, counterexample): the test says where to look, it
does not prove.

### 3.4 The founding choices as parameters, and the matrix (notes 2.4)

Requirements, without naming a solution: (Q1) find what has to change; (Q2) write each change; (Q3) know that it
is right; (Q4) mend what is wrong; (Q5) work side by side; (Q6) hand back one checked whole.

The kit's parameters: (P1) the worker: one request, no tools, nothing held; (P2) the plan: one head writes all
shared decisions first, rounds closed; (P3) the checks: a slot check and a model's look for every change; (P4)
recovery: throw away, make again, variants, rounds; (P5) the join: assembly in any order, one whole check; (P6)
the scan.

| | P1 worker | P2 plan | P3 checks | P4 recovery | P5 join | P6 scan |
|---|---|---|---|---|---|---|
| Q1 find | | X | | | | X |
| Q2 write | X | X | | X | | X |
| Q3 know | X (it cannot) | | X | | X | |
| Q4 mend | X (it cannot) | X | X | X | | |
| Q5 side by side | X | X | X (the slots set the pace) | X | | |
| Q6 one whole | | | | X | X | |

No ordering makes this triangular: P1 stands in four rows, P2 in four, P3 in three. The design is coupled. The
pair that matters: P1 was set for Q5 and thereby took Q3 and Q4 away from the worker; P3 and P4 were added to give
them back, and both then stand in Q5's row, where they take back the width P1 bought. Measured: the slots, not the
lanes, set the pace [m]; three models fail together [m]; rounds fail at the whole check [m].

### 3.5 The chain from what was seen to its causes

Every link with its evidence and mark; "counter" is the counterfactual of notes 3.5.

1. Seen: 454.8 minutes against 102.3; 5 of 8 handed back against 8 of 8 [m].
2. Rivals costed first: faults of the test at most 0 to 65 minutes of the longest job; faults of the build 100 to
   140 of its 199; what is left is 5 to 9 times the session [the audit's estimates]. Counter: with the build's
   faults out the formula's design still gives 0.24 to 1.33 at 16 lanes and 4 slots [c].
3. Where the time is: the front 6 to 32 %, the later rounds 11 to 37 %, the binding resource 40 to 80 % of the
   kit's time at 1,000 places [c].
4. The binding resource is the slots, because a test run is owed for every place and try (St3) [m]. Whose demand
   is that (notes 2.6)? Not the problem's: the plain session runs its tests a few times for many places [m: 113 tool
   steps for 352 places]. It is A3's: checking sits outside the maker. A3 is A1's: a worker with no tools cannot
   check [the redesign's D111: "It runs no check"].
5. The front is long because the whole plan comes first (St1) [m]. Whose demand? Not the problem's for every
   place: the problem asks that what two workers share be fixed before both write. It is A4's, and A4 is A1's: a
   worker that reads only its request needs every shared thing written into the request [D113 depends on D111].
6. The rounds: they failed on errors between places that each passed its own check (St4) [m]. A worker that
   cannot see or build against its neighbours' real text cannot find such an error; A1 again, with A4's closed
   round. The design's own line for this was written and met: D113 is refuted if "the whole check fails on most
   jobs for faults that belong to two places" [quoted].
7. Why A1 was chosen: the redesign rules out a session as the worker on "the sum of a growing window" and "one
   line of requests" (its D111 and section 5), and the positions design computes with a session at three requests
   of 60 s a place [the results page]. Measured: 1.5 to 10 s a place; a turn takes about 4 s whatever the window up
   to 200 K [m]. The premise M1 is off by 18 to 120 times, far past what coefficients absorb (notes 2.7).
8. Why it was not caught: every end line of the design is inside the system (M2); D111's own line compares "a
   one-request worker's charge per landed place" with "a short session's" and names no time [quoted].
9. One cause, several symptoms (notes 3.5): A1 with M1 explains the slots, the looks, the four write requests a
   place, the front, the rounds and the models failing together. No fault of the build explains more than one.

Links 2, 3 and the counterfactuals are computed with a fitted formula; links 4 to 8 rest on measured facts and on
the designs' own texts. The chain is a hypothesis about causes with those marks.

### 3.6 The five field designs: the level each acts at, and whether it removes a cause

| design | what it changes | level | removes | compensates for | marks of notes 2.8 |
|---|---|---|---|---|---|
| the check for every place (D184 to D193) | a fast check of the place alone; a test runs once when the places it reaches are in; the whole check once | structural; build (a worker that stays up, clones) | St3; the whole check of a failed round | A3: a check outside the maker is still owed for every written version | 4 (after it the lanes bind); and it rebuilds outside the worker what the session does inside: "it edits many places and runs the tests a few times" [its own D186] |
| the second model's look (D194 to D203) | the look beside the path with an undo; planted faults as a sample; the look as the check of a witness; skip plans on evidence | structural; setting; rules | St2; S3 | A3 | 2 (skip plans, meters, allowances); 4 |
| rounds and what is handed back (D204 to D213) | failures classed; a session with tools as the last alternate for a place left; amendments sized; blame rules | rules; build (B1); one borrowed part | B1; part of R3 | A1 and A5: a session is called in where the worker cannot mend | 3 (the part that takes over is a session); 7, as its own D207 weighs. And the measured rounds failed at the whole check on errors between places, not on a place left [m]: its main rule does not reach the mechanism seen |
| lanes, the chain and the plan (D214 to D223) | one graph of tasks; greedy hand-out; the plan used while it is produced; plan requests in parts; keyed amendments | structural; build (B3) | most of St1 and St5; B3 | A4: the whole plan is still made, now as lane work | 4 ("after all four the lanes are the largest demand on every kind"); and its D221 keeps one place a request: A2 is decided to stay |
| one request's time (D224 to D233) | one sender that stays up; cache rules; fast output bought for the plan request; the lanes as a window with a ramp | build (B5); settings; rules | B5 | A4 (the serial plan, at twice the tokens); A1 (fifty lanes kept up by guards) | 2 (window, ceiling, time limits); 6 (its gain shows only with the others in place) |

Count: four structural causes and four faults of the build removed; of the five architectural causes, none. After
all five the binding demand is the lanes on every kind and size computed [c, the lanes session]: the worker's own
requests for a place. That is mark 4: the limit has moved and is of the same kind.

This does not make the five designs wrong. Each is sound in its field and by the formula they pay (section 7).
The method says what they are: the best form of the present architecture. Their costs: fifty requests in flight
where the documented default is 16 and 32 was the most tried [m]; each place's work done by several requests where
the session does it once; and about ten terms that each have to come out as assumed, several of which show their
gain only if the others hold.

## 4. The graph of decisions, and the decisions

D234 (the kinds and their test) and D235 (how a cause is established) decide D236 (the aim) and D237 (the root).
D237 decides D238 (the contradiction) and D239 (the field designs as parts). D236 to D239 decide D240 (the
requirements). D240 decides D241 (the kind of architecture), which decides D242 (the unit), D243 (independence),
D244 (checking), D245 (the hand-back) and D246 (control). D242 to D246 decide D247 (the figure) and D248 (the
attack). D247 and D248 decide D249 (what is measured first).

### D234. The kinds of flaw: seven rows of one ladder, sorted by the smallest change that removes the issue

**Depends on.** His words (rule-based, structural, architectural, or other kinds); the coordinating session's
first list; notes 1.5, 2.1, 2.2.

**Alternatives.** (a) The audit's three kinds: fault of the build, fault of the test, cost of the design. (b) The
coordinating session's list (aim, architectural, follows-from, rule, setting, build). (c) One ladder from the
disciplines: test, build, setting, rule, structural, architectural, aim; an issue is placed by the least change
that removes its cause.

**Ruled out.** (a): "cost of the design" holds five levels in one word, which is how a repair of rules came to be
called structural. (b): its kinds were given by judgment; "follows from" is a relation between issues, not a kind.

**Choice.** (c), with "follows from" kept as a second column.

**Why.** The levels at which a system can be changed are ordered, and most attention goes to the lowest (notes
1.5). An issue's kind is the level of the least change that removes it, not of the change that shrinks its effect
(notes 2.2). The ladder joins the levels of the system-dynamics text with the design text's defect "the thing
built is not the plan" and the audit's fault of the test. Its order is a guide, not a law (notes 2.2,
counterexample).

**Rests on.** record: `docs/program/learning/MECHANISMS-ARCHITECTURE-FLAWS.md` ;
record: `research-tree/build/units/kit-v3-audit/AUDIT.md` ;
record: `research-tree/build/briefs/KIT-ARCHITECTURE-FLAWS-2026-12-11.md` ;
assumption: seven rows are enough to keep apart what he asked to keep apart; the ladder is this session's joining
of three texts.

**Refuted if.** Two readers sorting the 29 issues by the test of notes 2.2 disagree on the kind of more than about
one in five.

### D235. A cause is established by five things, and the best case is run before any level above the rules is blamed

**Depends on.** D234; notes 2.3, 2.6, 3.1 to 3.5; the audit; the repaired formula.

**Alternatives.** (a) Take the largest term of the formula as the cause. (b) Ask "why" down a single line. (c) A
chain in which every link has its evidence and mark, with: the rivals costed first; a counterfactual in the model;
the question whose demand each costly function is; the designs' own texts; and one cause preferred where it
explains several symptoms.

**Ruled out.** (a): the largest term is where the symptom shows; the five field designs each took one term and
none reached the worker. (b): a single line stops at the first plausible cause and looks near the symptom, where in
a system with loops the cause is not (notes 3.5).

**Choice.** (c); section 3.5 is the chain.

**Why.** Malfunctions are analysed from the functions, not from the symptom (notes 3.2); a lower requirement exists
only because of a higher choice, so each costly function is asked whose demand it is (notes 2.6). The best case
tells a flaw of settings and rules from one above them (notes 2.3).

**Rests on.** record: `docs/program/learning/MECHANISMS-ARCHITECTURE-FLAWS.md` ;
record: `research-tree/build/units/formula-paper/REPAIR.md` ;
record: `research-tree/build/units/formula-paper/C1-LOGS.md` ; D 4.2 ;
assumption: the formula's counterfactuals are good enough to rank causes; its left-out error is a factor 1.8.

**Refuted if.** A run of the kit with only the faults of the build repaired comes within a factor 1.5 of the plain
session on jobs of 350 places or more: then the rivals carry the gap and the chain above them falls.

### D236. The aim: stated without naming a solution, judged outside the system, on jobs of an hour or more

**Depends on.** His words on what counts as a gain; issues M1, M2, T5; notes 3.1, 4.4.

**Alternatives.** (a) Floors computed for the kit's own structure, the kit judged against them (the redesign's
D110). (b) A weighted sum of the seven measures. (c) The plain session on the same job as the goal: time first, on
jobs it needs an hour or more for; hand-back and faults no worse; the other measures reported beside it; every end
line of a design written against it.

**Ruled out.** (a): a goal inside the system moves with the system (notes 1.7); none of the design's lines was
crossed while it lost by 4.4 times [m]. (b): asks him a design question and hides which measure failed.

**Choice.** (c). And one rule for every later design: its premise about the baseline is a measured number with its
source, or it is marked assumed and measured first.

**Why.** Requirements defined from an existing design re-specify that design (notes 4.4). The baseline rule of this
repository's own notes: a model that cannot beat the naive forecast has something wrong (D 7.2). A non-risk stays
one only while its assumptions hold (notes 1.3): M1 was such an assumption.

**Rests on.** record: `docs/program/learning/MECHANISMS-ARCHITECTURE-FLAWS.md` ; D 7.2 ;
record: `research-tree/build/KIT-RESULTS-2026-12-10.md` ;
record: `docs/program/hypotheses/KIT-REDESIGN-HYPOTHESIS-2026-12-08.md`

**Refuted if.** He names another measure as first for the kit; or the plain session cannot be measured on jobs of
an hour or more with a spread small enough to judge against (two runs of one job differed 44.4 against 10.6
minutes once [m]).

### D237. The root: the worker that holds nothing and runs nothing, chosen on an unmeasured premise about the session

**Depends on.** D234, D235; section 3.2 to 3.5; the redesign's D111, D113, D116, D119.

**Alternatives.** (a) There is no single root: five bottlenecks, each with its field (the round's premise). (b)
The root is the plan made first (A4). (c) The root is the checks (A3). (d) The root is the worker (A1) with the
grain (A2), chosen on M1 and not caught because of M2; A3, A4 and A5 follow from A1.

**Ruled out.** (a): one cause explains six symptoms (chain, link 9). (b) and (c): each depends on D111 in the
redesign's own graph of decisions, and each is the answer to a question the worker's nature poses.

**Choice.** (d).

**Why.** The matrix of section 3.4 is coupled through the worker's column (notes 2.4). Each costly function
(a check for every place, a look for every place, the whole plan first, rounds) is demanded by the choice of
worker and not by the problem (notes 2.6): the plain session needs none of them in that form and hands back 8 of 8
[m]. The assumption test (notes 2.7) finds the premise off by 18 to 120 times.

**Rests on.** record: `docs/program/hypotheses/KIT-REDESIGN-HYPOTHESIS-2026-12-08.md` ;
record: `research-tree/build/KIT-RESULTS-2026-12-10.md` ;
record: `research-tree/build/units/formula-paper/C1-LOGS.md` ;
record: `docs/program/learning/MECHANISMS-ARCHITECTURE-FLAWS.md` ;
assumption: the plain session's seconds a place, measured on four runs of one codebase and at most 22 minutes,
hold on other codebases and on longer jobs.

**Refuted if.** On jobs of an hour or more the plain session's seconds a place are several times those measured
(then M1 was nearer the truth than the logs say, and the worker's choice has to be weighed again).

### D238. The contradiction is named and removed by separation at a scale, not traded

**Depends on.** D237; notes 1.8, 2.5, 4.2.

**Alternatives.** (a) Keep the worker and make what was bought back cheaper (the five field designs). (b) Give the
one-request worker a little state or one tool. (c) Go back to one session. (d) Separate the two demands: a worker
holds its work and can run it inside one connected piece of the job; between pieces nothing is held, and what the
pieces share is fixed first.

**Ruled out.** (a): it moves along the tradeoff point (notes 2.5); section 3.6. (b): a point between the two
demands, a compromise; the unit stage's "short session" was such a point and left 12 of 20 places [m]. (c): takes
the other demand whole and gives up the width.

**Choice.** (d).

**Why.** "The worker must hold nothing" is needed between pieces; "the worker must hold its work" is needed inside
a piece. They are not needed at the same scale, which is the separation the teaching texts name (notes 1.8). The
steam-engine case is the same move: one part heated and cooled each cycle, repaired by a second part for one of
the two jobs (notes 4.2). A part can be integral inside and a module outside (notes 4.5).

**Rests on.** record: `docs/program/learning/MECHANISMS-ARCHITECTURE-FLAWS.md` ;
record: `docs/program/hypotheses/KIT-FIELD-3-ROUNDS-HYPOTHESIS-2026-12-11.md` ;
assumption: real jobs have a scale at which pieces are large enough to carry a session's start and independent
enough to run side by side; D249's first measurement.

**Refuted if.** That scale does not exist: pieces large enough for a session are not independent even with their
seams fixed first.

### D239. The five field designs are parts for the architecture where it needs them; they are not its plan

**Depends on.** Section 3.6; D238.

**Alternatives.** (a) Join the five into one pipeline (the joining session that this one replaces). (b) Discard
them. (c) Keep each mechanism where the chosen architecture has the function it serves.

**Ruled out.** (a): it is the best form of the present architecture, with the costs of section 3.6. (b): each is
taken at full strength from its field and several serve functions any architecture has.

**Choice.** (c). Kept: tests by what reaches the changed places, run on the assembled state, and the kept base
verdicts (the checks design), at the landing; clones for copies. The look at the ends, by plan entry, a check
written from the request by a request that is not a writer, planted faults as a meter (the look design). The
classes of failure, no stand-in can land, all or nothing behind the whole check, one session before nothing (the
rounds design). One graph of tasks, greedy hand-out, interfaces first with a unit released when its borders are
fixed, keyed amendments (the lanes design). No process a request, the shared beginning read from the cache, the
window with a ramp (the requests design). Not carried: the fast check and the look for every place; skip plans;
the last alternate as an exception; plan requests in parts for every place; fast output bought for the plan.

**Why.** Functions are mapped to parts one by one (notes 4.5); a mechanism is kept where its function exists in the
new mapping and dropped where the function was only the old worker's demand (notes 2.6).

**Rests on.** record: `docs/program/hypotheses/KIT-FIELD-1-CHECKS-HYPOTHESIS-2026-12-11.md` ;
record: `docs/program/hypotheses/KIT-FIELD-2-LOOK-HYPOTHESIS-2026-12-11.md` ;
record: `docs/program/hypotheses/KIT-FIELD-3-ROUNDS-HYPOTHESIS-2026-12-11.md` ;
record: `docs/program/hypotheses/KIT-FIELD-4-LANES-AND-PLAN-HYPOTHESIS-2026-12-11.md` ;
record: `docs/program/hypotheses/KIT-FIELD-5-REQUESTS-HYPOTHESIS-2026-12-11.md`

**Refuted if.** A kept mechanism turns out to need the one-request worker to make sense (none was found that does).

### D240. The requirements of the repair

**Depends on.** D236 to D239; the brief's list of founding choices.

**Alternatives.** (a) Requirements written as changes to the kit's stages. (b) Requirements written on the
founding choices themselves.

**Ruled out.** (a): it keeps the stages, and with them the choices (notes 4.4).

**Choice.** (b). Eight requirements.
1. The unit that writes can run the code and mends its own work.
2. A unit's work is large against what is attached to every unit: its start, its hand-out, its checks.
3. Shared decisions are fixed first only where two units meet; inside a unit nothing is fixed first.
4. A unit sees the real text of everything inside its piece, and the accepted work of the others.
5. Each kind of check runs where it is cheapest and complete: in the unit; at the seam; at the landing; once on
   the whole. A judgment no program can make is made at the ends, not at every piece.
6. The hand-back is whole, behind the whole check on exactly that result; nothing unfinished can land.
7. A job that does not cut, or is too small, runs as one plain session: never slower by design.
8. One program, not a model's turn, starts units, keeps their write sets, queues their checks and lands them.

**Why.** Each removes one architectural issue at its level: 1 removes A1, A3 and A5; 2 removes A2; 3 removes A4; 4
removes St4; 5 answers A3 without giving up the independent look; 6 keeps what is sound; 7 answers M2; 8 keeps
what the round of 2 December found about run-time decisions.

**Rests on.** record: `docs/program/learning/MECHANISMS-ARCHITECTURE-FLAWS.md` ;
record: `docs/program/hypotheses/KIT-ARCHITECTURE-HYPOTHESIS-2026-12-02.md` ;
record: `research-tree/build/briefs/KIT-ARCHITECTURE-FLAWS-2026-12-11.md`

**Refuted if.** An architecture meets all eight and still fails the best case of notes 2.3 against the scenario of
D236.

### D241. The kind of architecture: sessions as units on connected pieces, seams fixed first, one whole check

**Depends on.** D240; section 7; notes 4.3, 4.5.

**Alternatives.** Seven, side by side (strong at; weak at for this use).
(a) One plain session. Strong: the baseline itself; 8 of 8 handed back; 1.5 to 10 s a place [m]. Weak: no width;
nothing measured past 22 minutes.
(b) Plain sessions side by side on the job's own pieces, nothing fixed first. Strong: nothing to build but a
cut. Weak: the typical change is one connected piece: the largest piece holds 98 % of the writing, the bound is
about 1.7 [m, the positions count]; computed 1.45 to 1.6, and slower than one session in more than one draw in ten
[c].
(c) The kit as designed. Strong: the split held (14 of 810 places asked for more [m]). Weak: sections 3.3 to 3.5.
(d) The kit with the five field designs joined. Strong: computed 1.5 to 6 at 3,000 places [c]. Weak: section 3.6.
(e) The architecture of 2 December: shared decisions first, warm writers on runs of nearby places, a sorter behind
each, landing in batches. Strong: its worker holds its work; it meets requirements 1, 4, 6 and 8. Weak: its grain
was set from counts of another kind of work (a start of 208 s, 44 to 60 s to the next file); never run.
(f) Writers in one shared workspace under version checks. Strong at four writers in one published trial [quoted
in the library, w1-0353]. Weak: fades at eight; writes through the shell escape the checks.
(g) Units: a session with tools on one connected piece, its size computed from the measured start and seconds a
place; seams fixed first by one head; checks in the unit, at the seam, at the landing; one whole check; a gate
that keeps a job in one session.

**Ruled out.** (b) by the positions count. (c) by the best case and the chain. (d) as the plan, by D238 and
section 3.6; it stays as the comparison every measurement is read against. (f) by the redesign's D113 and the
library's own limits on that trial. (a) stays inside (g) as its gate and as each unit.

**Choice.** Open for the owner since the figures were computed again with the measured logs and the count (11
December, session 938c14cc; the paragraph "Read again" below). Chosen first: (g), which is (e) with its grain and
its checks set from what has since been measured.

**Why.** It is the one candidate that meets all eight requirements. Its matrix is triangular in the order seams,
units, landing (notes 2.4): the head's seams decide what can run side by side; a unit writes, knows and mends
inside itself; the landing joins. Its limit is the smaller of the units at once over their imbalance and the check
slots over the share of a session's time that is tools, both of which the problem or the machine sets. Among
designs that keep the functions apart, the one with the least to get right is taken (notes 4.2): (g) rests on five
unmeasured terms, each measurable with plain sessions and programs before anything is built; (d) on about ten,
most of which need the pipeline. The earlier build is kept as what a first version is for: what it did well (the
split, the clean hand-back) and why it failed (notes 4.3).

Read again with the measured figures (section 7). The sentences above on the requirements, the matrix and the
count of unmeasured terms still hold; the sentence on the limit does not: the imbalance is now counted, and the
units' limit is the job's lines over its largest piece, median 5 under the trusting reading and 1.5 under the
cautious one, not 7.6 to 14. What the figures now say: (d) saves 22 to 42 minutes on a one-hour job and 218 to 302
on a six-hour one and reaches half the time on 7 of the 8 job cells, at 50 requests in flight that the platform has
not been shown to serve; (g) saves 23 to 25 and 211 to 221 under the trusting reading and reaches half the time on
the four six-hour cells only, and saves nothing under the cautious one; (b) saves 18 to 20 and 115 to 125. The
sentence of the method that decides is notes 2.3 with section 5: a best case that meets the scenario says the flaw
may lie lower, and where it does a change of architecture is the waste. Against it stands notes 4.2: among designs
that keep the functions independent, the one with the least to get right, which (d) is not. Which applies turns on
two facts not yet measured: which reading of the count a head's seams make true (D249, row 2), and whether 50
requests are served as 50. The choice is not made again here.

**Rests on.** record: `docs/program/learning/MECHANISMS-ARCHITECTURE-FLAWS.md` ;
record: `docs/program/hypotheses/KIT-ARCHITECTURE-HYPOTHESIS-2026-12-02.md` ;
record: `docs/program/hypotheses/KIT-POSITIONS-HYPOTHESIS-2026-12-10.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/ARCH/arch.md` ;
assumption: the round of 8 December left (e) on the premise M1 and on token counts, not on a measured time; this
is read from its D111 and section 5.

**Refuted if.** Measured on the same jobs of an hour or more, (d) built is clearly faster than (g) built at the
requests in flight the platform really serves; or (g) is not faster than one plain session by more than the spread
between two plain runs.

### D242. The unit of work: one session with tools on one connected piece; at least three starts' worth of work

**Depends on.** D241; requirements 1, 2 and 4; the raw-log tables.

**Alternatives.** (a) One request a place (the kit). (b) One request for a few places. (c) A short session a place.
(d) A session on a piece whose own work is at least three times a session's start, and whose window stays inside
the range in which a turn's time was measured not to grow.

**Ruled out.** (a) by D237. (b): the worker still cannot run its work. (c): a start of 46 to 198 s [m] for work of
1.5 to 10 s.

**Choice.** (d). Smallest piece: 3 x start / seconds a place: 45 to 300 places at the measured figures. Largest:
what one session writes before its window passes about 200 K, the largest at which a turn was measured (4 s a
turn, flat) [m]; beyond that the unit is cut again, and how a session behaves there is the session tree's
question, not this design's. A unit works in its own copy against the accepted work and the seams' stubs.

**Why.** The piece is made larger until what is attached to it is small against its work (the lanes design's own
field, its notes 5.3, read against the measured start). Inside its piece the unit is the plain session: the one
writer measured to finish every job, at the baseline's own seconds a place, so the units design's work for a place
is the baseline's by construction.

**Rests on.** record: `research-tree/build/units/formula-paper/C1-LOGS.md` ;
record: `research-tree/build/KIT-RESULTS-2026-12-10.md` ;
record: `docs/program/hypotheses/KIT-FIELD-4-LANES-AND-PLAN-HYPOTHESIS-2026-12-11.md` ;
assumption: a session given a seam's text and exact places starts no slower, and works no slower, than a plain
session on the whole job; count first: a unit's start and seconds a place with seams handed in.

**Refuted if.** Units take more than 1.5 times the plain session's seconds a place on their own pieces; or more
than one unit in five ends without its piece.

### D243. Independence: seams between units fixed first by one head; the cut by which place truly reads which

**Depends on.** D241; requirement 3; the positions design; the lanes design's D218 and D220.

**Alternatives.** (a) No seams: the job's own pieces. (b) Every shared decision for every place (the kit's
template). (c) The head cuts the job into units along the fewest shared decisions and writes only those: names,
signatures and shapes that cross a unit's border, each checked by building it as a stub; a unit is released when
its borders are fixed; a changed seam is an amendment with a key, and only units that were given the changed key
are told.

**Ruled out.** (a) by the positions count. (b): it buys independence for n places where k units need it, and its
time grows with the job (17.1 x n^0.55 s a try [fit]).

**Choice.** (c). The cut is the positions design's own rule, a place depends on its neighbour's outline and not
its inside, applied between units and not between places. The gate of requirement 7: if the cut gives fewer than
two units of the smallest size, or the computed gain does not clear the seams' time, the job runs as one session.

**Why.** Agreement on interfaces first lets the parts proceed alone (the lanes design, its D218). What the kit
measured carries: with every shared thing written first, 2 % of places asked for more [m]; here fewer things are
written first and each unit can read real text inside its piece. The seams are the triangular matrix's first
column (notes 2.4): they must be set before the units, and a seam found wrong later is the one loop back.

**Rests on.** record: `docs/program/hypotheses/KIT-POSITIONS-HYPOTHESIS-2026-12-10.md` ;
record: `docs/program/hypotheses/KIT-FIELD-4-LANES-AND-PLAN-HYPOTHESIS-2026-12-11.md` ;
record: `research-tree/build/KIT-RESULTS-2026-12-10.md` ;
record: `research-tree/build/units/kit-fields/PIECES-COUNT.md` (counted, no tokens: on the 57 large jobs four units
or more are possible on 36 of 57 under the trusting reading and on 8 of 57 under the cautious one; on the nine
hour-long jobs 7 of 9 and 0 of 9; the first half of the refutation below is met under the cautious reading and not
under the trusting one, and which reading a head's seams make true is not measured) ; assumption: a head writes the seams of k units in the fitted time of a plan for between a
third of the job's plan entries and the whole plan.

**Refuted if.** On real jobs of an hour or more the cut gives fewer than four units of the smallest size in most
cases; or seams change after work began in more than one unit in three.

### D244. Checking lives in four places, each once

**Depends on.** D241; requirement 5; the checks design; the look design.

**Alternatives.** (a) Outside the maker, for every piece (the kit). (b) Inside the maker only (the plain session).
(c) Four places: in the unit (it builds and runs its own tests as a session does); at the seam (a program builds
the seams as stubs; for every plan entry that states a behaviour, a check written from the request by a request
that is not a writer, hidden from the units); at the landing (the tests that reach what a unit changed, on the
assembled state); on the whole, once. A model's look at each plan entry against his words when the seams are
written, and by entry at the assembled change.

**Ruled out.** (a) by D237. (b) alone: a writer that checks its own work passes its own tests while wrong; this
repository's own build saw it (the redesign's section 3 cites seven units that passed their own tests and were
later contradicted).

**Choice.** (c).

**Why.** Detection belongs where the error arises and a judgment only a reader can make belongs at the ends (the
look design's D194 and D202, kept). The unit's own loop is the fast inner loop; the landing and the whole check
are the slower outer ones; each outer loop sees only what the inner cannot. The independent looks cost about two a
plan entry, not one a place.

**Rests on.** record: `docs/program/hypotheses/KIT-FIELD-1-CHECKS-HYPOTHESIS-2026-12-11.md` ;
record: `docs/program/hypotheses/KIT-FIELD-2-LOOK-HYPOTHESIS-2026-12-11.md` ;
record: `docs/program/hypotheses/KIT-REDESIGN-HYPOTHESIS-2026-12-08.md` ;
assumption: the share of accepted changes that carry a fault is unknown for sessions and for the kit alike; the
look design's first measurement stands.

**Refuted if.** Jobs handed back by units carry more faults, by tests the writers did not see, than the plain
session's on the same jobs.

### D245. The hand-back: a landing line on the accepted work, one whole check, one mending session, nothing unfinished

**Depends on.** D241; requirement 6; the rounds design's D209 and D211; the architecture of 2 December, its D88.

**Alternatives.** (a) Rounds of all places behind one whole check (the kit). (b) One join of everything at the
end. (c) A unit that passes its own checks waits at the landing; a program joins what waits onto the accepted work
and runs the reaching tests on exactly that state; later units work against it; the whole check runs once on the
final state; a fault there goes to one session on that state, which mends it; a unit that fails is run again,
cut smaller, or its piece is given to that session.

**Ruled out.** (a): the series law with n places; the measured failures. (b): every seam fault shows at once, at
the end.

**Choice.** (c). All or nothing behind the whole check stays. There are no stand-ins: an unfinished unit's copy is
simply not landed.

**Why.** Seam faults are found when the second of two units lands, not after all have; the number of places where
they can arise falls from pairs of places to pairs of units. The mending session is the plain session on the
assembled work, the writer measured to finish.

**Rests on.** record: `docs/program/hypotheses/KIT-FIELD-3-ROUNDS-HYPOTHESIS-2026-12-11.md` ;
record: `docs/program/hypotheses/KIT-ARCHITECTURE-HYPOTHESIS-2026-12-02.md` ;
record: `research-tree/build/units/formula-paper/C1-LOGS.md` ;
assumption: the joined result fails its first whole check in 2 to 8 jobs of 10 (the kit's closed rounds: 3 of 8
[m]) and one session mends it by touching 1 to 5 % of the places.

**Refuted if.** Mending the joined result takes as long as the units' own writing on most jobs.

### D246. Control: one program; the lanes are the units; checks go through one queue of slots

**Depends on.** D241; requirement 8; the lanes design's D214 and D215; the requests design's D231.

**Alternatives.** (a) A lead session decides turn by turn. (b) One program: it starts a unit when a slot is free
and its borders are fixed, largest first; an idle slot takes unstarted places from the largest unit; a unit's
write set is its piece, and what it writes outside becomes a request to the head; every build and test command of
every unit goes through one queue of check slots sized to the machine; the units at once follow a window that
starts small.

**Ruled out.** (a): the round of 2 December counted 83 s from a helper's return to the lead's next message, 3.9 s
of it model time.

**Choice.** (b).

**Why.** A hand-out that never idles while something is ready is within twice the best (the lanes design's notes).
The machine is a resource like the lanes: the build's own test met a load of 242 with three jobs side by side [m],
so the slots are queued by a program and not left to each session.

**Rests on.** record: `docs/program/hypotheses/KIT-FIELD-4-LANES-AND-PLAN-HYPOTHESIS-2026-12-11.md` ;
record: `docs/program/hypotheses/KIT-FIELD-5-REQUESTS-HYPOTHESIS-2026-12-11.md` ;
record: `research-tree/build/units/kit-v3-audit/AUDIT.md` ;
assumption: the platform lets a program start, watch and stop sessions and wrap their commands; this repository's
own hooks and child sessions do part of it; it was not exercised here.

**Refuted if.** The platform cannot start the next unit after a result without a lead's turn; or units cannot be
held to their write sets.

### D247. The figure: the formula's structure with the units' own terms

**Depends on.** D242 to D246; the repaired formula; the brief's cells and jobs.

**Alternatives.** (a) Quote the round of 2 December's 3.6 to 4.8. (b) Put the units design into the repaired
formula unchanged. (c) Keep the formula's session, kinds and plan law and write the units' own terms, each drawn
over a band.

**Ruled out.** (a): another model of a job, another baseline. (b): the formula's lane and slot terms describe
requests and place checks, which this design does not have.

**Choice.** (c).

```
units time = (1 + w) x [ seams + start + max( i x work / k , t x work / c ) + C + mending ]
work    = b n, the plain session's own seconds a place [m, by construction]
k       = min(units at once, n / smallest unit); smallest unit = 3 x 150 s / b; k = 1 means one plain session
seams   = 120 to 250 s of reading + 1.4 x 17.1 x m^0.55, m between a third of the plan's entries and n [assumed on fit]
start   = 46 to 198 s [m, four plain starts]; i = 1.15 to 2.1, the largest unit over the mean [assumed; 2.1 counted for file pieces]
t       = 0.25 to 0.5, the share of a session's seconds that is tools [assumed on one run]; c check slots
C       = the whole check, 1 to 3.2 times the fitted one [m]; mending: with chance 0.2 to 0.8, a start + 2 b x (1 to 5 % of n) + C
w       = 5 %; work in a unit up to 15 % above b n [assumed]
```

Section 7 has the cells. The limit for large jobs is the smaller of k / i and c / t, less the seams' share: 7.6 to
14 at 16 units, 8 to 16 at 4 slots.

**Why.** Every term is either the baseline's own measured figure or a band with its basis. The seams' term is the
weakest: it is the kit's fitted plan law read at a smaller size.

**Rests on.** record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/ARCH/arch.md` ;
record: `research-tree/build/units/formula-paper/REPAIR.md` ;
record: `research-tree/build/units/formula-paper/C1-LOGS.md` ; D 1.2 ;
assumption: every band above.

**Refuted if.** Measured terms fall outside their bands: a start over 198 s, an imbalance over 2.1, seams longer
than the units' writing.

### D248. The design attacked: how it fails, who runs each rule, what it costs

**Depends on.** D241 to D247.

**Alternatives.** (a) Call it sound on the method. (b) Attack it: each way it fails, with what covers it and what
does not.

**Ruled out.** (a): a repaired design is checked again for new contradictions (notes 4.2).

**Choice.** (b).

| how it fails | covered by | not covered |
|---|---|---|
| the job does not cut: one tangle even with seams | the gate: one plain session; the loss is the head's reading | then the gain is nothing; how often is D249's first count |
| the head's seams are wrong or late: it needed 3 to 5 tries on the kit's templates [m] | stub build of every seam; keyed amendments; units released as borders are fixed | the seams' time is the largest term on a one-hour job: 9 to 11 of about 32 minutes [c] |
| a unit writes outside its piece | its own copy; a write set kept by a program | writes through a shell command are seen only at the landing |
| sixteen sessions build and test at once on one machine | one queue of slots (D246) | the share of a session that is tools rests on one run |
| a unit fails or stalls | run again, cut smaller, or given to the mending session | its share is not measured: his second sentence of 11 December |
| a unit's window passes the measured range | pieces cut to stay inside it | pieces that cannot be cut smaller |
| sessions check their own work | D244's checks at the seam, the landing and the ends | the fault share of accepted work is unknown for every design |
| it is rules again | by notes 2.2 it changes what the part is: the worker | the gate, the write sets and the slot queue are rules; they guard resources, not the flaw |

Who runs each rule: the cut, the seams and amendments: the head session. Starting units, write sets, the slot
queue, the landing: one program. Writing, testing and mending a piece: the unit. The whole check: a program. The
mending: one session. The looks at the ends: requests that wrote nothing.

The seven measures are section 8.

**Why.** A design is passed by its attack, not by its method (the method rules; notes 4.2).

**Rests on.** record: `docs/program/learning/MECHANISMS-ARCHITECTURE-FLAWS.md` ;
record: `research-tree/build/units/kit-v3-audit/AUDIT.md` ; record: `CLAUDE.md`

**Refuted if.** A failure outside this table decides a measured run.

### D249. What is measured first, with sizes

**Depends on.** D247, D248; his words on measuring the last session; the formula's plan of measurements.

**Alternatives.** (a) Build the units design and run pairs. (b) Measure its five terms where each arises, cheapest
first, and build only if they hold.

**Ruled out.** (a): a pair gives one total and cannot say which term failed; the kit's one test showed that.

**Choice.** (b). None runs without his word.

| | measurement | size | needs anything built | decides |
|---|---|---|---|---|
| 1 | on the 900 recorded real changes and the 57 counted large jobs: the pieces that are independent once the outlines crossing them are fixed; their number, sizes and the largest one's share | a program over data already recorded; no tokens | no | whether jobs cut into 4 or more units (D243); the gate's share |
| 2 | the head on two past jobs of 300 places or more: the cut and the seams; time, tries, entries crossing units | about 1 to 2 M tokens [mine, from 146 K a try [m]] | no | the seams' term (D247) |
| 3 | units as plain sessions on those two jobs, each in its own copy with its seams: start, seconds a place, whether the piece is finished, writes outside it, tool share; each unit twice. This is "how often the last session also fails" | 8 to 16 unit runs of about 1 to 3 M each: 15 to 40 M tokens [mine, from 9.2 M for the whole of f1 [m]] | no | D242; the unit's failure share |
| 4 | the units' results joined, the whole check run, one session mending | machine time and one session of 1 to 3 M tokens | no | D245: the failure share at the join and the mending |
| 5 | one plain session on a job of an hour or more, twice: its seconds a place along the run and past a compaction | 40 to 80 M counted tokens a run [mine, from 80 turns and 9.2 M in 11 minutes [m]] | no | the baseline of D236; shared with the session tree's tester |

The rounds design's own measurement 2 (a session on the places one request leaves) is inside 3. The plan's stages
for single requests (C4, C5, C6) decide terms of candidate (d) only and can wait for 1 to 4.

Row 1 is done (`research-tree/build/units/kit-fields/PIECES-COUNT.md`, a count, no tokens). It neither ends the design
nor confirms it: a largest piece over half the job (the gate's share) on 4 of 57 large jobs under the trusting
reading and on 39 of 57 under the cautious one; on 0 and 9 of the nine hour-long jobs. Row 2 now decides, because it
shows which reading a head's seams make true; with D241 open, rows 3 and 4 wait for it and for his word.

**Why.** The input that moves the answer is measured where it arises; 1 costs nothing and can end the design.

**Rests on.** record: `research-tree/build/FORMULA-PAPER-PLAN.md` ;
record: `docs/program/hypotheses/KIT-FIELD-3-ROUNDS-HYPOTHESIS-2026-12-11.md` ; record: `CLAUDE.md` ; D 1.2

**Refuted if.** The five terms measured apart do not predict a built run within the spread between two runs of one
job.

## 5. Consistency across the decisions

- D234 and D235 are the method; D236 to D239 apply it to what exists; D240 to D246 are the repair; D247 to D249
  say what it is worth, how it fails and what is measured. No decision of the repair uses a term the diagnosis did
  not establish.
- D238's separation and D242's unit are the same choice seen twice: the scale at which the worker holds its work
  is the piece. D243 supplies what the separation needs between pieces; D244 and D245 put back, at the seam and
  the landing, the independent checks that D242 takes off every place.
- D239 keeps field mechanisms only where D240's requirements have their function; none of the kept ones needs the
  one-request worker.
- D241 chose (g) over (d) on what each needs to be true and what each costs, not on computed time. With the
  measured inputs and the count (section 7) the joined (d) computes ahead on three kinds of job and level on like
  places, and (g) pays only under the trusting reading of the count; D241 is open for the owner. That is said in
  the answer and on the page.
- The gate of D243 makes D236's "never slower by design" hold: where units do not pay, the job is the baseline.
- The three limits of the earlier designs stand: the person's files change once, behind the whole check; one
  writer for each text (a unit's write set); the plan's window line.
- The session tree is not designed here. D242 bounds a unit to the measured window; what a session does past it is
  that part's question.

## 6. The pipeline, stage by stage

1. **Before the job** (programs): the map of the code, the map of which test reaches what, the base's verdicts,
   kept between jobs.
2. **The gate** (a program, after the head's first reading): pieces, sizes and the computed gain. One plain
   session if units do not pay.
3. **The head** (one session): cuts the job into units along the fewest shared decisions and writes those as seams
   with their checks; each seam is built as a stub as it is written; a unit is released when its borders are fixed.
   A request that is not a writer writes one check for each plan entry that states a behaviour; a look reads each
   entry against his words.
4. **The units** (up to 16 sessions with tools, each in its own copy): each writes, builds, tests and mends its
   own piece against the accepted work and the seams. Their build and test commands pass through one queue of
   check slots.
5. **The landing** (a program): what has passed its unit's checks is joined to the accepted work; the tests that
   reach it run on that state; a failure goes back to the unit whose piece it is, or as an amendment to the head.
6. **The whole check** (a program), once, on exactly what will be handed back; a fault goes to one mending session
   on that state.
7. **The ends**: a look by plan entry at the assembled change; planted faults as the meter of that look. Then the
   person's files change once.

## 7. The figures (programs `arch.mjs` and `arch-logs.mjs`; estimates, not tests)

Computed again on 11 December (session 938c14cc) by `kit-sandbox/scripts/v2/formula/fields/ARCH/arch-logs.mjs`, output
`kit-sandbox/runs2/formula/fields/ARCH/arch-logs.md`. Inputs of the raw logs' table (a) in every column [m]: a write
11.3 s with its CLI start, a check on Fomi 17.3 s, its whole check 139 s, the plain session's start and seconds a
place for like places (166 s, 1.47 s) and for linked places (198 s, 3.98 s). "Joined" is the lanes session's joined
terms of the field designs, copied, at 50 lanes and 16 slots, with the look at its measured 7.6 s and beside it at
the fitted 30 s it held. "Units" (D247) takes its largest unit from the pieces count (the 57 large jobs, all places,
the largest piece's share of lines) under its two readings: trusting (outlines are trusted; median share 0.20) and
cautious (every doubt a tie; median 0.68). Five self-checks reproduce the cells printed before to the digit.

Speed-up against one plain session, set-up included, median. Kinds in the brief's order: many like places; linked
places; places that need thought with quick checks; with slow checks.

| places | kit, 16 lanes, 4 slots | kit, 50 lanes, 16 slots | joined, look 7.6 s | joined, look 30 s | sessions on the job's own pieces | units, 16 at once, 4 slots, trusting | units, same, cautious |
|---|---|---|---|---|---|---|---|
| 350 | 0.19, 0.39, 0.94, 0.56 | 0.28, 0.61, 1.35, 0.97 | 0.70, 1.43, 3.27, 2.16 | 0.62, 1.28, 2.78, 1.94 | 1.25, 1.42, 1.44, 1.47 | 1, 1.02, 1.51, 1.46 | 1, 0.83, 0.93, 0.93 |
| 1,000 | 0.19, 0.43, 1.08, 0.63 | 0.35, 0.82, 1.83, 1.31 | 1.11, 2.39, 5.27, 3.82 | 0.89, 1.97, 4.06, 3.13 | 1.40, 1.52, 1.55, 1.51 | 1.01, 1.87, 2.44, 2.32 | 0.81, 0.99, 1.05, 1.02 |
| 3,000 | 0.21, 0.47, 1.23, 0.70 | 0.45, 1.10, 2.36, 1.71 | 1.73, 3.89, 7.65, 6.28 | 1.22, 2.88, 5.36, 4.65 | 1.45, 1.57, 1.62, 1.56 | 1.83, 2.60, 3.03, 2.87 | 0.97, 1.10, 1.12, 1.10 |

Before, with the fitted inputs, at 3,000 places: kit 16/4 0.24, 0.58, 1.33, 0.81; kit 50/16 0.54, 1.35, 2.49, 2.00;
joined 1.47, 3.75, 5.98, 5.76; units 16/4 2.17, 3.80, 4.62, 4.43. Eight at once in place of sixteen changes the units'
cells by under 5 % (the largest piece binds first).

Jobs that take the plain session one hour and six hours (places from the measured start and seconds a place):
minutes saved, median (10th to 90th).

| kind (places) | kit, 50 lanes, 16 slots | joined, look 7.6 s | joined, look 30 s | sessions on the job's own pieces | units 16/4, trusting | units 16/4, cautious |
|---|---|---|---|---|---|---|
| like places, 1 h (2,336) | -74 (-121 to -40) | 22 (4 to 44) | 8 (-11 to 30) | 19 (-4 to 43) | 23 (2 to 43) | -3 (-22 to 27) |
| like places, 6 h (14,581) | -205 (-356 to -45) | 218 (120 to 347) | 120 (13 to 260) | 125 (-20 to 272) | 211 (94 to 339) | 32 (-56 to 243) |
| linked, 1 h (855) | -16 (-48 to 13) | 33 (17 to 56) | 28 (11 to 50) | 20 (-3 to 43) | 25 (7 to 46) | -3 (-19 to 28) |
| linked, 6 h (5,377) | 76 (-44 to 223) | 283 (182 to 417) | 247 (149 to 385) | 123 (-20 to 276) | 221 (113 to 362) | 46 (-42 to 240) |
| thought, quick checks, 1 h (493) | 20 (-2 to 42) | 42 (27 to 63) | 39 (24 to 60) | 19 (-4 to 42) | 25 (8 to 46) | -1 (-15 to 30) |
| thought, quick checks, 6 h (3,064) | 190 (94 to 324) | 302 (204 to 434) | 283 (184 to 413) | 115 (-19 to 256) | 213 (108 to 346) | 38 (-41 to 238) |
| thought, slow checks, 1 h (493) | 6 (-22 to 30) | 35 (20 to 57) | 32 (17 to 53) | 18 (-4 to 40) | 23 (6 to 44) | -3 (-18 to 26) |
| thought, slow checks, 6 h (3,064) | 138 (41 to 277) | 292 (195 to 424) | 274 (175 to 404) | 125 (-18 to 260) | 214 (108 to 346) | 39 (-42 to 242) |

Before, with the fitted inputs: kit -53, -136, -1, 122, 22, 207, 16, 177; joined (look 30 s) +18, +148, +37, +277,
+40, +291, +38, +289; units 16/4 25, 265, 27, 278, 27, 265, 25, 261 (same row order).

Speed-up on these jobs, medians: joined (look 7.6 s) 1.62, 2.28, 3.91, 2.64 at one hour and 2.54, 4.71, 7.84, 6.51
at six; units trusting 1.66, 1.75, 1.84, 1.72 and 2.67, 2.95, 2.99, 2.99; units cautious 0.93 to 1.16.

Where the units design's time goes (16 at once, 4 slots, trusting reading, medians): one-hour job, seams 519 to 707
s, units 797 to 822 s, the whole check and mending 112 to 128 s, 30 to 35 minutes in all; six-hour job, seams 1,100
to 1,567 s, units 4,142 to 4,544 s, the end 110 to 127 s, 113 to 131 minutes. Under the cautious reading the units
take 2,290 to 2,478 s and 14,085 to 14,799 s: 54 to 61 and 279 to 301 minutes. With the gate of D243 read as "a
largest piece over half the job stays one session" [mine], the cautious reading keeps 66 to 70 % of jobs as one
session and its median is then the session's time plus the head's reading.

The nine hour-long jobs of the count, as a check of the pool: the largest piece is over half on 0 of 9 under the
trusting reading (four units or more possible on 7 of 9) and on 9 of 9 under the cautious one (0 of 9). The large
jobs counted have 70 to 572 places at the median and quartiles; jobs of 2,000 to 14,000 places were not counted.

Read plainly. With the measured inputs the joined kit computes ahead of units on three kinds of job at both lengths
(33 to 42 against 23 to 25 minutes saved at one hour, 283 to 302 against 213 to 221 at six) and level on like places
(22 against 23; 218 against 211). The look's measured 7.6 s is what moves it most on like places (8 to 22 minutes
at one hour). The units design pays only if the count's trusting reading holds for real seams; under the cautious
reading it does no better than one session. The kit as designed falls by 5 to 20 % on the measured inputs. Every
band is wide, the joined figure assumes 50 requests served as 50 (the logs show one CLI start triple above 16 in
flight), and every new term of the units is assumed except its cut.

## 8. The seven measures

- **Time.** Section 7.
- **Throughput.** Follows time for one job. Across jobs it is bounded by the plan's meter, so by the charge.
- **Efficiency.** A place's work is done once, by the writer that can test it: the ratio of the design's serial
  work to the plain session's is near 1 by construction, against 3 to 24 for the kit as built [m: 29 to 36 s a place]
  and about 2 to 14 after the field designs [c: 14 to 21 lane seconds a place].
- **Token count** [mine, not computed by a program]. A session's counted tokens are about its turns times its
  window. Units are sessions with shorter histories, so the writing costs about what the plain session's does or
  less; added are one start a unit and the head. The kit as built counted 3.3 times the plain session's tokens [m].
- **Token cost** [mine]. On the meter the added part is fresh reading at each unit's start and the head on the
  strongest model. No figure is given; the kit as built was charged 12.5 times the session [m], 6 to 8 times with
  its faults out [the audit's estimate]. It is to be read off measurement 3.
- **Quality.** Nothing faulty handed back was measured for both sides on a judge that cannot see quality on three
  of five jobs. The whole check on exactly the result stays. The per-place look by a second model goes; looks at
  the ends and checks from the request stay. Which way this moves the fault share is not known.
- **Hallucinations.** A unit builds what it writes, so a name that does not exist fails inside the unit; the seams
  are built as stubs.

## 9. What was read, what was not, and the limits

Read in full by this session: both briefs; the results page; the audit; the raw-log tables; the repaired formula;
the method rules; the five field hypotheses and their hand-over notes; the hypothesis of 2 December and sections 1
to 3 of its notes (the bank); the redesign's sections 3 to 6 as far as D113; both gate learning files; the
teaching texts of the notes' table, to the extents it states.

Not read: the final design's long file; the positions design and its recheck beyond what the briefs, the results
page and the field files say of them; the redesign's D114 to D124 in full; the stress report; the five field
notes files (their hypotheses were read); the teammate's raw logs themselves and her branch.

Limits. One build on one machine on five Go jobs stands behind every measured input, and the plain session's
seconds a place come from four runs of at most 22 minutes. The sorting of 29 issues is one reader's. The units
design has never run; its figure is a formula's with five assumed bands, of which the seams' time is the weakest.
The comparison with the joined field designs uses another session's joint reading of five programs. Nothing here
rules out the kit's family of methods: it says which choices its measured costs follow from, and what would have
to be measured for either course to be believed.

DONE
