# What we tried, why, how, and what came out (6 to 13 December 2026)

Every piece of work of the week in order, by line of work. Each has why it was done, how, what came out, and where
its records are (paths under `records/`; `records/INDEX.md` gives each one's path in the repository). Marks as in
`README.md`: [m] measured, [c] counted or computed (an estimate), [r] our reading, [q] quoted.

Words used throughout:
- **A place** is one part of a definition the job changes outside tests; **counted places** are the places a counting
  program finds in the finished change (a plan's places are whole definitions; a plan's count times about 2.7 gives
  counted places [c]).
- **A plain session** is one ordinary Claude Code session given the whole job, with nothing of ours around it.
- **The judge** of a job is the end's own tests laid over the start: proved to fail on the start and pass on the end.
- **Through one hand**: the share of the work that cannot be split (the heaviest chain of dependent places).

---

## Part 1. The kit: one job done by many requests or sessions side by side

The aim: finish one coding job faster than a plain session by cutting it into places or groups of places, writing
them side by side, checking each, and joining them. Before this week there were two designs (kit v1, kit v2) and no
measurement of either against a plain session.

### 1.1 Kit v2 diagnosed and kit v3 designed from the fields (7 to 9 December)

**Why.** The owner judged kit v2 "generic and simplistic". His rule: when a design meets a problem another field has
solved (continuous integration, databases, scheduling, review), carry that field's mechanism over whole, with its law
and its sizes, from the field's own teaching material, instead of inventing one.
**How.** A diagnosis of v2; a round of reading in the fields (sources fetched and read in full; the readings are in
`records/kit/4-results-and-tools/kit-redo/`); a new design written for the person who builds it.
**What came out.** The v3 design (`records/kit/3-designs/KIT-V2-DIAGNOSIS-2026-12-07.md`,
`records/kit/3-designs/KIT-REDESIGN-HYPOTHESIS-2026-12-08.md`) and a build plan handed to you
(`records/kit/7-kit-v3-build-plan/`). The state of that round: `records/kit/2-state-files/KIT-REDO-STATE.md`,
`KIT-V3-BUILD-STATE.md`.

### 1.2 Kit v3 built by you and run against a plain session (10 December)

**Why.** The first real test of any kit against stock Claude Code.
**How.** You built v3 and ran 8 pairs (kit, plain session) on 5 real Go jobs on one Mac.
**What came out [m, your report].** All runs together: kit 454.8 minutes, plain 102.3; tokens 98.5 M against 29.9 M;
6.20 against 0.49 points of the weekly meter. The plain session finished 8 of 8, the kit 5 of 8; neither handed back
anything faulty. The plain session was faster on 7 pairs and cheaper on all 8. On the widest job (352 places, 2,472
lines) the plain session took 11.4 minutes with 113 tool steps and 9.2 M tokens; the kit took 198.7 minutes, and its
planning alone took 18. Causes named in the report: a place that could not be written left a crashing stand-in and
the whole round was thrown away; every place waited for its own check, four at a time (1,377 checks of about 14 s on
one job); places were written several times; a second model reviewed every change.
**Records.** `records/kit/2-state-files/KIT-RESULTS-2026-12-10.md` (the report's figures as relayed),
`records/kit/4-results-and-tools/kit-v3-audit/AUDIT.md` (our audit of it).

### 1.3 The positions count: how ordinary changes cut (10 December)

**Why.** The kit's premise is that a job splits into places that can be written apart.
**How.** Programs, no model: 900 ordinary changes of three open-source codebases (Black, Hono, Vue core), counting
which code places each change touches and which depend on which.
**What came out [c].** A change has a median of 3 code places. On the most favourable reading the median bound on
speed-up is 1.29 by lines and 1.67 by places; a quarter of changes cannot be split at all; about one change in twelve
allows 4 times or more. The typical ordinary change is one connected piece.
**Records.** `records/kit/4-results-and-tools/kit-positions/`, `records/kit/2-state-files/KIT-POSITIONS-COUNT-STATE.md`.

### 1.4 The final design and the positions design (10 December)

**Why.** After v3's loss: a design built on how code really cuts.
**How.** Four kits compared; a final design and a design that cuts by positions (where in the code each place is);
a recheck of the positions design against graph theory.
**What came out.** Designs on paper only. Both rested on a slow plain session (the positions design put it at about
180 s a place); that premise was overturned the next day (1.5 to 4.7 s measured).
**Records.** `records/kit/3-designs/KIT-FINAL-HYPOTHESIS-2026-12-10.md`, `KIT-POSITIONS-HYPOTHESIS-2026-12-10.md`,
`KIT-POSITIONS-RECHECK-2026-12-10.md`; `records/kit/4-results-and-tools/kit-final/compare/`,
`records/kit/2-state-files/KIT-FINAL-DESIGN-STATE.md`, `KIT-GRAPH-THEORY-STATE.md`.

### 1.5 Your raw logs measured (11 December)

**Why.** The report's figures were relayed, not measured by us, and a fitted formula had put numbers on things no one
had timed. The raw logs of four of the eight runs (f1, f2, f3 twice) reached us on 11 December.
**How.** Every request, check, look and wave timed from the logs. Then, after a first reading proved wrong, every
failing whole check re-read from its own output, with your code beside it.
**What came out [m].**
- One write request: 11.3 s at the mean; of that the model 4.4 s and the start of its command-line process 6.5 s.
  The model's part: 1.32 s + 0.02 s a thousand input tokens + 0.56 s a hundred output tokens.
- The start of a command-line process: 4.1 s with up to 4 in flight, about 12.9 s above 16.
- The check of one place: 15.2 s median. The whole check: 99 s (f1), 370 and 206 s (f2), about 30 s (f3).
- The second model's look: 5.7 s median, 7.6 s mean (a fitted formula had said 33 s).
- What the looks found: a fault in 3 of 1,346 real looks (f1) and 1 of 637 (f2); planted faults: 409 of 410 caught.
  By kind of check on planted faults: programs caught 2 of 38, tests 5, the model's look 29.
- A wave as built: writes, then checks, then looks, never overlapping; 84 s of its own a wave. Requests in flight
  while writing: 1.1 to 3.9 on average, of 16 allowed.
- **Why rounds failed**: 3 of 8 rounds failed, each on one place the round had left without an accepted change,
  whose old text no longer built against a declaration the plan had changed. No failure came from two accepted places
  not fitting: 0 of 1,005 accepted place-rounds misfitted. 39 of 1,044 place-rounds were left: 23 because the place's
  own check crashed in a neighbour's stand-in and charged it to the place (a build fault), 8 because the round asked
  for a place the plan no longer had, 4 for an outline of code outside the job, 2 for a contradiction in the plan, 2
  unexplained.
- Writers on three different models failed together on 33 of 92 places, where 6.5 were expected if independent.
- A plain session along its run: a turn did not slow as the window filled to about 200 K (median turn 4.1, 3.3, 4.0 s
  by thirds on f1). Its pace: 1.94 s a place on f1, 4.69 on f2.
**Records.** `records/kit/4-results-and-tools/formula-paper/C1-LOGS.md`,
`records/kit/2-state-files/KIT-ROUNDS-REDO-STATE.md`, `KIT-V3-AUDIT-STATE.md`, `FORMULA-C1-STATE.md`.

### 1.6 The flaws classified, and five fields (11 December)

**Why.** The owner's rule: no remedy from one's own head. List each bottleneck, say what kind of flaw it is (a build
fault, a rule, a structural flaw, an architectural flaw, or a flaw in the aim) and repair it at that level; for each
bottleneck name the field that works on it, and let a session learn that field from its teaching material first.
**How.** One session listed and classified the flaws; five sessions, one a field: checks (continuous integration),
the look (code review), rounds (failure and retry), lanes and the plan (scheduling), requests (serving).
**What came out.** A classified list of the issues and the designs below, all on paper. Their figures rest on inputs
later overturned (the look at 33 s most of all); each carries a note saying so.
**Records.** `records/kit/3-designs/KIT-ARCHITECTURE-FLAWS-HYPOTHESIS-2026-12-11.md`, the five
`KIT-FIELD-*-HYPOTHESIS-2026-12-11.md`, `KIT-ROUNDS-FROM-CAUSE-HYPOTHESIS-2026-12-11.md`;
`records/kit/2-state-files/KIT-ARCHITECTURE-FLAWS-STATE.md`, `KIT-FIELD-1-STATE.md` to `KIT-FIELD-5-STATE.md`.

### 1.7 A formula for the speed-up, its repair, and an emulator (11 December)

**Why.** To know before building whether a design can beat a plain session.
**How.** A formula from the places, the longest chain, the widths served and what a place costs; repaired after a
stress test; then an emulator fed with a run's own counts.
**What came out [c].** The formula misses a left-out run by a factor of about 1.8, and its structure is off on how
many waves a round has and on why a round fails. The emulator gives a run's own time when fed that run's counts (0.85
to 0.89 of it) but misses by 2.36 with a job left out. Its figures: the kit as built is 3 to 12 times slower than a
plain session at every size; no single repair brings it level; all repairs joined come out 1.3 to 3.4 times faster at
3,000 places with 16 requests at once, resting on widths and check times no one had measured.
**Records.** `records/kit/3-designs/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md`;
`records/kit/4-results-and-tools/formula-paper/` (`REPAIR.md`, `STRESS.md`, `COUNT-LARGE.md`),
`records/kit/4-results-and-tools/kit-emulator/`; `records/kit/2-state-files/KIT-EMULATOR-STATE.md`,
`FORMULA-PAPER-STATE.md`, `FORMULA-REPAIR-STATE.md`.

### 1.8 Measured on this PC and on the owner's account (11 December)

**Why.** The formula's widths (how many requests the account serves at once) and several costs were assumed.
**How.** 2,866 small requests at 4, 16, 32 and 50 in flight, each width held 120 s; real-size requests (26.9 K
tokens, about 770 out) at 16 and 50; one model (Sonnet), one command-line process a request.
**What came out [m].** Every width up to 50 was served and none refused. The provider's part (first line to first
token) stayed 1.4 to 1.7 s at every width; what rose was the start of the command-line process on this PC (0.49 s to
3.0 s), so finished requests flatten at about 7.5 a second: the machine's limit, not the provider's. Real-size
requests: 11.7 s median at 50 in flight; the provider did not slow. Not tried: above 50, sessions with tools side by
side, Opus. Also: 32.4 M counted tokens moved the weekly all-models meter by 2 to 3 points, so the week is about 1.1
to 1.6 billion counted tokens at equal weight [c]; over 50 past changes, 1 of 7 failing test files was one a
test-to-code map cannot select (a test that runs the code in a child process); copying a working tree of 560 to 700
files takes 0.6 to 1.7 s.
**Records.** `records/kit/4-results-and-tools/kit-fields/MEASURED-HERE.md`,
`records/kit/2-state-files/KIT-MEASURED-HERE-STATE.md`.

### 1.9 The units design tested by hand on one real job (11 December)

**Why.** The first real cut by a planner and the first timing of a split against a plain session.
**How.** A planner cut three open-source jobs into units (groups of at least 45 places): Hono (328 places) into 4
units, Black (219) into 3, Vue core into 3. The Hono job was then run as a plain session and as four units side by
side with a join.
**What came out [m, one job, one run].** The plain session finished in 268 s (15 turns, 0.79 M tokens, both judges
passed); it did much of the port with shell commands. The units: the planner and its seam check 437 s, the four units
side by side 207 s, the landings and the whole check about 165 s; 12.0 minutes against 4.5, 2.7 times slower, with
4.2 times the tokens; its result passed every test. The plain session had been expected to need about half an hour.
**Records.** `records/kit/4-results-and-tools/kit-fields/UNITS-TEST.md`, `records/kit/2-state-files/KIT-UNITS-TEST-STATE.md`.

### 1.10 The final pipeline, its formula, and the earlier work carried into it (11 December)

**Why.** To join the designs into one; then, when the owner saw in its picture that mechanisms of earlier designs had
been dropped without anyone deciding so, to carry them back.
**How.** One design at two grains (a request a place, or a session a group), a gate that keeps a job as one plain
session unless a grain is faster in nine of ten of its own draws, no rounds, one whole check; a formula with no input
of time (the owner's ruling: a job's length is never a cause of a speed-up). Then a count of 140 earlier decisions
and mechanisms and 507 rows from the other lines of work.
**What came out [c, nothing built].** Of the 140: 80 were already in (51 under another name), 19 replaced on a stated
ground, 41 lost unseen, of which 35 were put back. The formula with three measured inputs gives 1.41 to 2.32 times at
one plain hour and 2.87 to 4.09 at eight, by kind of job; a job that is one chain gains nothing at any length. A pass
line exists as a function: for a job of about 600 places to pay, at most about 20 to 31 % of the work through one hand
and a plain session needing more than about 3 to 5 s a place. Neither document was passed by the owner.
**Records.** `records/kit/3-designs/KIT-FINAL-PIPELINE-AND-FORMULA-HYPOTHESIS-2026-12-11.md`,
`KIT-FINAL-PIPELINE-CARRIED-HYPOTHESIS-2026-12-11.md`; `records/kit/4-results-and-tools/kit-final/`
(`CARRY-OVER.md`, `carry-check.mjs`, `final-pipeline-full.svg`), `records/kit/4-results-and-tools/kit-formula-measured/`;
`records/kit/2-state-files/KIT-FINAL-PIPELINE-STATE.md`, `KIT-CARRY-OVER-STATE.md`, `KIT-FORMULA-MEASURED-STATE.md`.

### 1.11 How three long stretches cut under nine real plans (11 December)

**Why.** The count of how large jobs cut had two readings (outlines trusted: the largest piece 12 % of the lines;
cautious: 64 %), and which one a real planner's seams make true was not known.
**How.** Three long stretches of history of Hono, Vue core and Black; nine planning sessions, three a job, blind to the
authors' change; the plans counted by programs; the method sealed before any plan.
**What came out [m, c].** By a plan's own ties the heaviest chain holds 0.8 to 0.9 % of the places; no plan has a
ring; 78 to 100 % of a plan's places stand alone; three plans of one job agree within about a point. Adding the
authors' links between places a plan holds apart (cautious): 28 % (Hono), 32 % (Vue core), 43 % (Black) by places.
Nearly all of that gap is reads of shared state with no declared type. A plan names only 29 to 42 % of the authors'
places, and **23 to 53 % of the names a plan introduced were recalled from the finished code.** A plan took 361 to 551
s and 0.84 to 2.91 M tokens.
**Records.** `records/kit/4-results-and-tools/kit-cut/CUT.md`, `records/kit/2-state-files/KIT-CUT-STATE.md`.

### 1.12 How fast a plain session did two of those stretches (11 December)

**Why.** The pass line needs a plain session's pace; it had never been measured on a long stretch.
**How.** One plain session each (Opus 5.5, default effort, this PC), judged by the job's tests.
**What came out [m].** Hono: 1,012 s, finished, 1.34 s a counted place (646 places). Vue core: 1,572 s, finished,
2.23 s a place (637). Black could not be measured: the session declined twice to reproduce Black of May 2019 for
tests that compare output character for character (a safety stop). The sessions wrote largely from memory of the
finished code (Hono's whole files within about 8 minutes). The prediction made before the runs (4.4 to 10 s a place)
was refuted. 8.6 M and 18.5 M tokens a run.
**Records.** `records/kit/4-results-and-tools/kit-plain/PACE.md`, `records/kit/2-state-files/KIT-PLAIN-PACE-STATE.md`,
`KIT-PLAIN-PREP-STATE.md`; the predictions sealed before the runs: `records/kit/2-state-files/FORMULA-C2-PACKET-STATE.md`.

### 1.13 How the owner's own long tasks ran, from his session logs (12 December)

**Why.** The formula counts every second of a plain session as place work. Whether that holds on real work was not
known.
**How.** A program read the transcripts of his own projects on this PC (nothing run again) and split each long
stretch of work into writing, the model's own work, shell commands, tests and waits.
**What came out [c].** 181 stretches over 30 working minutes, 84 over 60, 36 over 120. At the middle 21 s a place (25
s over 60 minutes, 39 s over 120; an upper bound, since a transcript undercounts places). Writing edits was 9 % of the
active time, the model's own work with its thinking 38 %, shell commands about half (shell loops 19 to 29 %, tests 4
%). If only the model's own work splits, an unlimited split gives at most about 1.6 times on the stretches over 30
minutes and 1.4 over 120. 113 of the 181 used helpers and 79 were started by another session: much of his long work
already runs as trees of sessions.
**Records.** `records/kit/4-results-and-tools/kit-own-pace/OWN-PACE.md`, `records/kit/2-state-files/KIT-OWN-PACE-STATE.md`.

### 1.14 Test jobs in code no model has seen (12 December)

**Why.** Well-known open-source code measures recall (1.11, 1.12). Code written after the models' training data ends
(June 2026) and never published cannot have been seen.
**How.** Sources looked for in his own repositories with tests and history; three qualified; the one co-written with
you was not used. Five jobs taken from two (A and B): the start and end commits of a stretch of merged changes; the
judge (the end's tests over the start) proved in containers with the network off: it fails on the start and passes on
the end.
**What came out.** Counted places, whole check, and the pace a plain session must be slower than for the job to pay
(at 3 to 12 % and at 31 % through one hand) [m for judges and checks, c for counts]: B-W3 2,032 places, 436 s, 1.3
and 2.0 s; B-W2 1,039, 144 s, 1.6 and 2.2 s; A-W8 758, 170 s, 2.1 and 2.8 s; A-T1 146, 208 s, 5.6 to 6.0 and 6.8 s;
B-F1 27, 290 s, 16 to 20 and 37 s. Limits: most of this code was itself written by Claude sessions in 2026, so the
code is unseen but its habits are the models' own; the sessions are given the end's tests. 25.0 M tokens.
**Records.** `records/kit/4-results-and-tools/kit-jobs/PACKET.md`, `SOURCES.md`;
`records/kit/2-state-files/KIT-JOBS-PACKET-STATE.md`, `KIT-JOBS-SOURCES-STATE.md`.

### 1.15 A packet for testing the design on your own code (12 December)

**Why.** The owner wanted the design tested on your projects as well, so that the test is not only on open-source
code or only on his.
**What came out.** `harness-kit/unseen-code-test/` in the repository (pushed on 12 December, commit 9d84edea; two
additions after its seal in commit 96869051; a fault entry and a runner line added on 13 December). It holds the
design, the findings to that day, the faults met, the protocol, the logging, sealed predictions and the tools. It was
never sent. A copy: `records/kit/6-unseen-code-test-packet/`.

### 1.16 The first plain sessions timed on unseen code (12 and 13 December)

**Why.** To measure a plain session's pace where recall cannot help.
**How.** Opus 5.5 plain sessions through a runner (non-interactive mode, the request on standard input, web tools
denied, the parent's environment variables stripped), cut at a set time and token count; predictions sealed before.
**What came out [m].**
- **A-W8** (758 places): finished by itself in 1,290 s; 688 of 688 judge tests passed: **1.50 s a counted place**,
  the pace of the well-known jobs, not slower. 98 s to the first edit; 65 % of the time in the model's own work
  (thinking 388 s, writing edits 324 s), 34 % in commands (tests 431 s). It started **3 helper sessions of its own**:
  30.70 M tokens, 1.43 M a minute. The prediction (not finished, 3 to 12 s a place) was refuted. By the rule written
  before the run the job is undecided (below its lower line of 2.1 s).
- **B-W2** (1,039 places): no pace. The session handed three slices to three helpers in the background and ended its
  turn at 6.6 minutes; Claude Code's non-interactive mode stops background helpers ten minutes after the last turn,
  and did so at 16.6 minutes; nothing worked after that, and the 34-minute cut ended an idle process. Judge 3 of 445;
  31.81 M tokens (29.0 M in the helpers, 1.9 M a minute while they worked). Not counted.
- **The fix**, proved on 13 December on a dummy: setting `CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0` (the variable the
  tool's own message names) let a helper work 14.7 minutes, after which the main session was woken, finished its work
  and the process ended by itself (tool version 2.1.337). A clean B-W2 run was not made before the work stopped.
**Records.** `records/kit/4-results-and-tools/kit-plain/PACE-UNSEEN.md` (both runs; the dummy is in fault 34 of
`records/kit/6-unseen-code-test-packet/FAULTS.md`); the briefs with their seals:
`records/kit/5-briefs/KIT-PLAIN-UNSEEN-2026-12-12.md`, `KIT-PLAIN-UNSEEN-B-W2-2026-12-12.md`; the coordinating
session's state: `records/kit/2-state-files/KIT-POSITIONS-STATE.md`.

---

## Part 2. The session tree: keeping a session's output good as its window fills

Your build (the context tree, on your branches) hands a long session over to a fresh window at a chosen point. Its
trial (stage 3a, 12 runs) found the hand-over cost 48 % more tokens a finished step than compaction at the same point
and finished 9 of 12 steps against 12 of 12 [m, your report].

### 2.1 The audit of the build and of all its testing (11 December)

**Why.** That result was read as "the hand-over does not save tokens" and the tree was about to be shelved. The owner
called it a test on the wrong measure: the tree "was not as much to reduce token cost. It was to maintain output
quality and zero context rot". His measure: "the cost remains the same as the regular sessions, and the hallucination
and the rest of the stuff remain good."
**How.** Read only: every stage against its purpose, the build against its architecture part by part.
**What came out [r, c].** Every stage's deciding rule was tokens or time; context rot was never measured; routing
(stay, split, merge), the catalogue and the check of names were never built; the first two trials were too small or
handicapped by build faults to answer their own questions; of the +48 %, about 12 to 37 points are faults of the
build and the test. These shares are estimates: the verdicts, job files and run logs were on your machine only.
**Records.** `records/session-tree/3-audit/AUDIT.md`, `AUDIT-WHOLE-TESTING.md`;
`records/session-tree/1-state-files/CTREE-AUDIT-STATE.md`, `CTREE-TEST-LEADS-2026-12-11.md` (31 leads).

### 2.2 A tester for the tree designed (11 December)

**Why.** To measure the tree's own target: where a regular session's output falls as it goes on, and whether a fresh
window started by the tree keeps it up.
**How.** A regular session (the donor) does a long job a step at a time; at step boundaries it is copied, and the same
next step is done four ways: by the session itself, by a copy summarised first, by a fresh window started by the tree,
and by a fresh window with nothing. Judged by programs on checks no session sees. Six long sessions a model as the
floor. Designed from teaching material on trials (read in full; `records/method/learning-notes/MECHANISMS-TRIALS.md`).
**What came out.** The plan, passed by the owner as written.
**Records.** `records/session-tree/2-designs/CONTEXT-TREE-TESTER-HYPOTHESIS-2026-12-11.md`,
`records/session-tree/1-state-files/CTREE-TESTER-STATE.md`.

### 2.3 Stage 0: the tester built and shaken down (11 December)

**What came out [m].** It works end to end: copying a session works, a copy reads the donor's cache, all four futures
ran, the judge scored every step, no check was dropped. Job one (a small library written for the test, 18 features in
3 sets, three orders): 82 of 82 checks proved (each passes on the reference and fails on its changed version). Job
two (mustache.js 4.2.0, MIT): 361 checks proved over three orders. Job one was too short: the window grew 6.6 K a
feature against the about 30 K a step the plan needs to reach compaction.
**Records.** `records/session-tree/4-tester/STAGE-0-RESULT.md`, `PROTOCOL.md`, `DEPARTURES.md`, `INTERFACES.md`;
`records/session-tree/1-state-files/CTREE-TESTER-BUILD-STATE.md`.

### 2.4 Jobs resized and one long donor run (11 December)

**What came out [m].** Job one resized (21 steps, 82 checks proved in three orders); job two resized but not proved.
One donor ran job one for 98 minutes and 39.7 M tokens: it summarised its own window at 374 K (364 K down to 38 K),
growing 18.3 K a step; copies were taken at the last point before. Its rules check was void (one slip in an early step
fails every later step). The piece spent 198 M tokens against a cap of 100 M plus 41 M: the helpers' limits were set
in tokens, their windows grew to 450 to 620 K, and every call re-read them. The comparison itself (stage 1) never ran.
**Records.** `records/session-tree/4-tester/RESIZE-RESULT.md`, `records/session-tree/1-state-files/CTREE-TESTER-RESIZE-STATE.md`.

---

## Part 3. The session tool: the program that shows the owner his sessions

### 3.1 An outside review and three investigations (7 December)

**Why.** The owner pasted an outside review of the tool and said the first page was not good in use or usefulness
and the session names were unintelligible. About 750 M tokens of building had produced that page (the review brief's
own count).
**What came out.** The names were four-letter codes made from the initials of the first four words of a title. The
first page showed who started what, not what a session asks, what changed, or what to do next. Three investigations
the same day [m]: a blind operator trial (of fourteen everyday jobs the tool was easier for 2, about even on 2, harder
than Claude Code on the rest; fifteen shortfalls); a study of a built-in assistant (a model changes 2 of 19 jobs; the
tool's data already holds tokens, plan steps, waiting questions and helper detail the screen does not show); a Rust or
C++ decision (everything stays in Rust; the installed program used half a core or more at idle from a 2 ms poll and
full re-reads, repairable in Rust).
**Records.** `records/session-tool/2-review-and-briefs/TOOL-REVIEW-2026-12-07.md` (his words, the review's map, the
investigations, the order of repair).

### 3.2 The repair (8 to 10 December)

**How.** Screens built to fourteen pictures he approved; the code under the screens repaired in units, each landed on
passing code tests; his ruling: no adversarial reviews, he judges the tool by opening it.
**What came out [m].** Everything under the screens and every screen built and joined; the program runs. The closing
check run held 70 of 119 automatic checks: 26 failed on a finding (most compare the screens with controls of the old
tool that the approved screens do not have; some on speed against the old tool: slowest frame 20.8 and 24.1 ms
against 16.8, start 2,317 ms against 1,057), 23 did not run. The fifteen picture checks held 0 of 15, nearly every
statement "not said"; whether the fault is in the hand-made input or in the screens was not settled. The wrap-up
stage spent 77.8 M tokens of its 78 M.
**Records.** `records/session-tool/1-state-files/TOOL-WRAPUP-STATE.md` (its last section), `TOOL-REPAIR-STATE.md`,
`TOOL-SCREENS-STATE.md`; `records/session-tool/3-screens-and-repair/`; the first page's three versions (rejected,
before the design pass, approved) in `records/session-tool/4-first-page-pictures/`.

DONE
