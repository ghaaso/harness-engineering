# The kit: current facts

Rewritten 11 December 2026, 12:20 UTC, by the positions session (098f62e2) on the owner's word ("remove stale facts
from state file and docs"). This is the one place a session takes a fact about the kit from. Where a design, a brief
or a state file says something else, this file is the later one. Every fact carries how it is known: [m] measured,
[c] counted or computed by a program, [fit] fitted, [assumed]. A count or a formula's figure is an estimate, not a
test. When a fact changes, change it here and add a line to section 7.

## 1. What has run and what has not

- **One real test** [m]: kit v3 as the owner's teammate built it, eight pairs on five Go jobs, one Mac. It lost to a
  plain Claude Code session: 454.8 minutes against 102.3; 5 of 8 jobs handed back against 8 of 8; nothing faulty
  handed back by either (`research-tree/build/KIT-RESULTS-2026-12-10.md`; the audit
  `research-tree/build/units/kit-v3-audit/AUDIT.md`).
- **Raw logs exist for four of those eight runs** (f1, f2, f3 twice; not the two outside projects), read only at
  `C:/Users/User/Documents/projects/research-runs/teammate-raw-2026-12-11/kit3-final-fomi-raw/`, measured in
  `research-tree/build/units/formula-paper/C1-LOGS.md`. They are logs of kit v3, not of any later design.
- **Nothing else has run but one test by hand.** The final design, the positions design, the graph recheck, the five
  field designs, the redo of failed rounds and the architecture (units) design are on paper. So is the **final
  pipeline** that joins them, with its own formula (11 December; D260 to D271 of
  `docs/program/hypotheses/KIT-FINAL-PIPELINE-AND-FORMULA-HYPOTHESIS-2026-12-11.md`; not passed by the owner;
  section 4b below), and so is the same pipeline with the earlier work carried into it (11 December, later; D272 to
  D283 of `docs/program/hypotheses/KIT-FINAL-PIPELINE-CARRIED-HYPOTHESIS-2026-12-11.md`; not passed by the owner;
  section 4c). The one test by hand of the units design on a real job (11 December) is in section 3.
- **The teammate is to test the design on her own code** (the owner, 12 December 2026, about 11:35 UTC: "i need to
  give this design to my teammate so she can test is on her proijects unseen by the model so we have diversity in
  testing"). This replaces his word of 11 December ("we dont have her machine"), under which nothing was planned
  there. A packet for it is being prepared (brief `research-tree/build/briefs/KIT-HER-TEST-PACKET-2026-12-12.md`,
  state `research-tree/build/KIT-HER-TEST-PACKET-STATE.md`); it was pushed at 12:06 UTC on 12 December (folder
  `harness-kit/unseen-code-test/`, commit 9d84edea on `bilal/build`) and is not yet sent: until he sends it, nothing is with
  her. The two earlier packets (`units/formula-paper/c2-packet/`, `units/kit-fields/packet-2/`) were never sent.
  Nothing has run on her machine since the eight pairs of kit v3. The old kit's own request code exists only in her
  build, so measurements of single requests in that kit need it rebuilt here first.
- **13 December 2026: the work stops and passes to the teammate as a whole** (the owner, with the Fable allowance used
  up: "give all of my results and the detail of all of my work to my teammate so that they can carry onwards in their
  own way. Not give them a plan"). The account and the records: `handover/research-handover-2026-12-13/`; the zip of
  it is the owner's to give her. Nothing further is planned from this repository's sessions.

## 2. Measured on kit v3 (four logged runs, one codebase, one machine) [m]

| what | value | source |
|---|---|---|
| a plain session, seconds a place | 1.94 on f1 (1.47 beyond its start), 4.69 on f2 (3.98); its start 166 and 198 s | C1-LOGS table (a) |
| a plain session along its run | a turn does not slow as the window fills to about 200 K (median turn 4.1, 3.3, 4.0 s by thirds on f1); nothing longer than 22 minutes is measured | C1-LOGS table (a) |
| one write request | 11.3 s at the mean in the build (10.5 median): the model 4.4 s, the start of its CLI process 6.5 s; the model's part is 1.32 s + 0.02 s a K of input + 0.56 s a 100 output tokens | C1-LOGS |
| the start of a CLI process a request | 4.1 s with up to 4 in flight, about 12.9 s above 16: that machine did not give 32 in flight as 32 | C1-LOGS |
| the check of one place | 15.2 s median, 17.3 s mean | C1-LOGS |
| the whole check | 99 s (f1), 370 and 206 s (f2), about 30 s (f3) | C1-LOGS |
| the scan | 112 to 249 s | C1-LOGS |
| the second model's look | 5.7 s median, 7.6 s mean (the model's part 1.9 s) | C1-LOGS table (b) |
| what the looks found | a fault in 3 of 1,346 real looks (f1) and 1 of 637 (f2); planted faults caught 409 of 410 | C1-LOGS |
| planted faults by kind of check | programs caught 2 of 38, tests 5, the model's look 29 | her `LOOKS.md`, by the audit |
| a wave as built | writes, then checks, then looks, never overlapping; its own time 84 s a wave | C1-LOGS table (b) |
| requests in flight while writing | 1.1 to 3.9 on average, of 16 allowed | C1-LOGS |
| why rounds failed | 3 of 8 rounds failed, each on one place the round had left without an accepted change: the place kept its old text, which no longer built against a declaration the plan had changed. No failed check was a misfit between two accepted places: 0 of 1,005 accepted place-rounds misfitted (so at most 0.3 % at 95 %). The whole check failed exactly when such a place was left: 3 of 3, and 5 of 5 passed without one | `research-tree/build/KIT-ROUNDS-REDO-STATE.md`, read from each failing check's own output and her code; C1-LOGS had read it wrongly |
| why places were left | 39 place-rounds of 1,044: 23 because the place's own check crashed in a neighbour's stand-in and charged it to the place (a fault of the build); 8 because the round asked for a place the plan no longer had; 4 for an outline of code outside the job that the plan did not give; 2 for a contradiction inside the plan; 2 unexplained | `research-tree/build/KIT-ROUNDS-REDO-STATE.md` |
| what a failed round wrote again | 0.95 of the places once (f1), 0.05 otherwise | C1-LOGS |
| places with no passing check after their tries | 3.7 % of place-runs | C1-LOGS |
| places that asked for something not given | 14 of 810 | her report |
| writers on other models | failed together on 33 of 92 places; 6.5 expected if independent | her report |
| time lost in rounds on f1 | about 63 to 90 minutes (the audit); her report's "149 of 199" counts a round whose work was kept | the audit |
| the three runs not handed back | a fault of the build: stand-in bodies that crash, and a check that charges a neighbour's stand-in to the place | the audit |

## 3. Counted by programs on recorded changes (estimates, no model wrote anything) [c]

- **900 ordinary changes** of Black, Hono and Vue core, most favourable reading: code places only, the median bound
  is 1.29 by lines and 1.67 by places; a quarter cannot be split; a change has a median of 3 code places
  (`kit-sandbox/runs2/ceiling-tables.md`). The cautious reading of the counting programs is not ready (known faults).
- **57 large jobs** (whole large pull requests and early history): median 145 places, 90th 626; nine take a plain
  session an hour at 7 s a place (`research-tree/build/units/formula-paper/COUNT-LARGE.md`).
- **How the large jobs cut** (`research-tree/build/units/kit-fields/PIECES-COUNT.md`): trusting outlines fixed first,
  the largest independent piece holds a median 12 % of the lines (the nine hour-long jobs: 6 %, hundreds of
  single-place pieces); on the cautious reading 64 % (the nine: 63 %). Four or more units are possible on 36 of the
  57 trusting and 8 of 57 cautious. Which reading a planner's seams make true is not known: it is stage 1 of the
  test by hand.
- **First real cuts by a planner** [m; the test by hand, stage 1, 11 December 12:19 to 12:26 UTC, one try each;
  `research-tree/build/KIT-UNITS-TEST-STATE.md`]: the Hono job (328 places) cut into 4 units of 112, 50, 74 and 92
  places with 3 seams, the planner taking 223 s; the Black job (219 places) into 3 units of 70, 88 and 61 with 7
  seams, 356 s; a second Black job turned out to be one connected change of about 10 places. A unit is at least 45
  places by the design, so jobs of this size cannot give many units. Nothing is timed yet.
  Added 12:51 UTC: the Vue core job cut into 3 units. So one job of four reached four units, and the test goes on
  with the Hono job alone; its timed runs (a plain session, then the four units, then the join) started then.
- **First timed result** [m; one job, one run; 11 December 12:54 to 13:06 UTC; `research-tree/build/KIT-UNITS-TEST-STATE.md`,
  the full result in `research-tree/build/units/kit-fields/UNITS-TEST.md` when written]: on the Hono job the plain
  session finished in 268 s (15 turns, 0.79 M tokens, both judges passed); it had been expected to need about half
  an hour by places times seconds, and did the port largely with shell commands. The units design on the same job:
  the planner and its seam check 437 s, the four units side by side 207 s, the landings and the whole check about
  165 s. By the test's own final count: 12.0 minutes run back to back against 4.5, 2.7 times slower, with 4.2 times the tokens; its result passed every test. (An interim sum here said 13.5 minutes.)
  No job measured so far takes a plain session an hour.
- **How three long stretches cut under real plans** [m: nine plans by nine independent planning sessions, three a
  job, blind to the authors' change, counted by programs; 11 December 2026, 16:32 to 17:43 UTC;
  `research-tree/build/units/kit-cut/CUT.md`, its method sealed before any plan; page
  https://claude.ai/artifact/GGNCBb3urhA5hDApbKvp44; read in full by the coordinating session]. By a plan's own
  ties the heaviest chain holds 0.8 to 0.9 % of the places (0.5 to 1.5 % over the nine plans; an estimated 5 to 20 %
  by lines, since one large function is one place), no plan has a ring, and 78 to 100 % of a plan's places stand
  alone; three plans of one job agree within about a point. Adding the authors' links between places a plan holds
  apart, cautious reading: 28 % (Hono), 32 % (Vue core), 43 % (Black) by places, 59 to 75 % by lines. Nearly all of
  that gap is reads of shared state with no declared type; a sample of 20 a job, judged by the location a link
  passes through and not by reading the code, points to the low figure. Against the pass line (section 4c) every
  job is **open**: the split does not rule the pipeline out on jobs of this kind. **It is not shown that they pay:**
  the two readings' old disagreement is reproduced, not closed, and the plain session's pace is not measured.
  Limits: a plan names 29 to 42 % of the authors' places (a plan's place is one definition, the count's a part of
  one), so both figures hold for the places a plan names; 23 % (Hono, Vue core) and 53 % (Black) of the names a
  plan introduced were recalled from the finished code; the jobs are backlogs of many changes in well-known
  codebases. A plan took 361, 468 and 551 s at the middle for 179 to 285 places, 1.6 to 2.1 times the formula's
  assumed head time, and 0.84 to 2.91 M tokens.
- **How fast a plain session did two of those stretches** [m: one run each, Opus 5.5 at the default effort, this
  PC, 11 December 2026, 17:53 to 18:50 UTC; `research-tree/build/units/kit-plain/PACE.md`, read in full by the
  coordinating session]. Hono: 1,012 s (16.9 minutes), finished and judged by the job's tests, 1.34 s a place (646
  counted places). Vue core: 1,572 s (26.2 minutes), finished, 2.23 s a place (637). Both far below the pace each job
  needs to pay at its split (3 s; 5 to 7 s): by the formula both stay one plain session (speed-up 1.00), and one run
  decided each, since 1.83 times the measured pace is still short. Black was not measurable: the session declined
  twice to reproduce Black of May 2019 for tests that compare output character for character (a safety stop).
  **These are paces of recall**: the sessions wrote largely from memory of the finished code (Hono's whole files
  within about 8 minutes). They are a lower bound for code a model has not seen and say nothing about work that
  needs thought. The first packet's prediction of the pace (4.4 to 10 s a place for these jobs' kind) is refuted.
  8.6 M and 18.5 M tokens a run. **No job timed so far takes a plain session an hour: the longest is 26 minutes.**
- **How his own long tasks ran, from the session logs on this PC** [c: counted by a program from the transcripts of
  his own projects, 12 December 2026; nothing run again; `research-tree/build/units/kit-own-pace/OWN-PACE.md`, read
  in full by the coordinating session; projects by letter only]. Long tasks exist: 181 stretches of work over 30
  working minutes, 84 over 60, 36 over 120. They are slow per place: 21 s a place at the middle (25 s over 60
  minutes, 39 s over 120; an upper bound, since a transcript undercounts places). The time is not in writing:
  writing edits is 9 % of the active time, the model's own work on places with its thinking 38 % (27 % over 120
  minutes), shell commands about half (49 to 64 %; shell loops 19 to 29 %; tests 4 %). **The formula counts every
  second of a plain session as place work; on his real work that does not hold.** If only the model's own work
  splits, an unlimited split gives at most about 1.6 times on the stretches over 30 minutes and 1.4 over 120, before
  any fixed cost [estimate]. A narrower set, 33 stretches (61 working hours; builds of two of his products), has 60 %
  of its time in the model's own work: ceiling about 2.5 times. Whether command time is tied to places a transcript
  cannot show. 113 of the 181 long stretches used helpers and 79 were started by another session: much of his long
  work already runs as trees of sessions. Background waits were 713 of 1,192 working hours. Limits: a stretch
  steered by him is not one request handed over; places and working time are read from the transcript.
- **Where test jobs in unseen code can come from** [c: from histories, nothing run;
  `research-tree/build/units/kit-jobs/SOURCES.md`; 12 December 2026]. Three of his repositories have tests and
  history enough: 13 large stretches of merged changes (4, 5 and 4; sizes by a proxy), each adding 98 to 557 test
  cases, none with a judge proven by a run; 121 single changes, none large. One of the three is co-written with the
  teammate: using it is his word. The training data of the model used ends in June 2026 [quoted from the provider's
  pages]; five public repositories created after that are listed as a second source, each a download to approve.
  Risks named there: the design of a change may already lie in the base as documents; the code is unseen but its
  style is the models' own.
- **The emulator** [c; `research-tree/build/units/kit-emulator/EMULATION.md`; estimates, checked against the four logged
  runs]: fed a run's own counts it gives that run's time (0.85 to 0.89 of it; bar 1.3); with a job left out it misses
  its bar (error 2.36 against 1.8), so its figures at sizes that never ran can be off by about that factor. Its
  figures: the kit as built is 3 to 12 times slower than a plain session at every size; no single repair brings it
  level (the checks repair moves it most, the look repair nothing, because checks hold the path); all repairs
  joined come out 1.3 to 3.4 times faster than a plain session at 3,000 places with 16 requests at once and 2.5 to
  6.6 with 50, and slower at 350 places; the joined kit comes out ahead of the units design from 1,000 places up,
  a lead that rests on 50 requests really served at once and on a fast check of 0.3 to 3 s, neither measured. Its
  sealed prediction for the test by hand: the units arm inside its band (13.5 minutes against 16.5 predicted), the
  plain session refuted (4.5 minutes against 17.6 predicted): a job's kind changes a plain session's pace by more
  than any repair changes the kit.

- **The test jobs in his own code (12 December 2026, the plan's stage 2)** [m for the judges and whole checks, c
  for the counts and lines]: five jobs with proved judges from two of his repositories
  (`research-tree/build/units/kit-jobs/PACKET.md`, read in full by the coordinating session; the two results files
  outside the repository hold the same counts). Counted places, whole check, and the pace a plain session must be
  slower than for the job to pay, at 3 to 12 % and at 31 % through one hand: B-W3 2,032 places, 436 s, 1.3 and
  2.0 s; B-W2 1,039, 144 s, 1.6 and 2.2 s; A-W8 758, 170 s, 2.1 and 2.8 s; A-T1 146, 208 s, 5.6 to 6.0 and 6.8 s;
  B-F1 27, 290 s, 16 to 20 and 37 s. **No model was timed: nothing here is a pace.** Open: the share through one
  hand (the count's optimistic reading 3 to 11 % on the three large jobs, its safe reading 81 to 93 %, at which
  nothing pays; the chains count was not run); the three large jobs were counted by a repaired copy of the rules
  step; the sessions are given the end's tests; most of this code was written by Claude sessions in 2026, so the
  code is unseen and its habits are not. 25.0 M tokens, its cap.

- **The first plain session timed on code the models have not seen (12 December 2026, 17:13 to 17:35 UTC; stage
  3a, first wave)** [m, one run, one job; `research-tree/build/units/kit-plain/PACE-UNSEEN.md`, read in full by the
  coordinating session, not checked against the raw record outside the repository]: A-W8 (758 counted places)
  finished by itself in 1,290 s with 688 of 688 judge tests passing: **1.50 s a counted place**, the pace of the
  well-known jobs of 11 December (1.34 and 2.23 s), not slower. Time to the first edit 98 s. 65 % of the time in the
  model's own work (thinking 388 s, writing edits 324 s), 34 % in commands (tests 431 s). The session started 3
  helper sessions of its own, as Claude Code ships: **30.70 M tokens, 1.43 M a minute**, twice the rate of 11
  December; 0.6 M a minute is no longer the planning figure for such runs. By the rule written before the run the
  job is undecided (below its lower line of 2.1 s; 1.83 times its pace above it). The coordinating session's sealed
  prediction (not finished at the cut, 3 to 12 s a place) is refuted. [the coordinating session's reading] The
  reading of 11 December that the fast paces on well-known code were paces of recall is not supported by this run.
  It cannot show: more than one run; a job without the end's tests given; code whose habits are not the models'
  own; a base without documents of the work; the authors' full gate (lint and type checks were outside the judge).
  B-W2 was not run (the cap's rule).

- **The second timed run (B-W2, 12 December 2026, 18:22 to 18:57 UTC) gives no pace** [m; the second part of
  `research-tree/build/units/kit-plain/PACE-UNSEEN.md`, read in full by the coordinating session]: the session
  handed three slices to three helpers of its own in the background and ended its turn at 6.6 minutes; Claude
  Code's non-interactive mode stops background helpers ten minutes after the last turn, and did so at 16.6 minutes;
  nothing worked after that, and the 34-minute cut ended an idle process. Judge 3 of 445; 31.81 M tokens, 29.0 M of
  them in the helpers (1.9 M a minute while they worked). By the letter of the rule written before the run it
  "passes"; **it is not counted as a job that pays**: the stall came from the runner, which strips every `CLAUDE`
  variable, so the tool's own switch for that wait (`CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS`) stood at its default.
  Since 12 December, 19:18 UTC, both runners set it to 0, proved on a dummy [m, one run, tool version 2.1.337]: a
  helper busy 14.7 minutes, the main session woken after it, the process ended by itself. No clean B-W2 run was made.
  Run 1 (A-W8) is not touched by this: it finished by itself with its judge passing. On both jobs the plain session
  started three helpers of its own: plain Claude Code splits such a job by itself. So far: no job has shown that it
  pays, one has not been measured; stop or go 3 is neither reached nor refuted.

## 3b. Measured on this PC and on the owner's account (11 December 2026) [m]

`research-tree/build/units/kit-fields/MEASURED-HERE.md` (ends DONE; read in full by the coordinating session). One
account (the Ultra plan), one day, Sonnet 5.5, one CLI process a request, widths up to 50.

- **Requests in flight** (small requests, each width held 120 s, 2,866 requests): all served at 4, 16, 32 and 50;
  none refused. A request took 2.0 s at 4 in flight and 4.8 s at 50 (3.9 s from a ramp). The rise is the start of
  the CLI process on this PC (0.49 s to 3.0 s); the provider's part, first line to first token, stayed 1.4 to 1.7 s
  at every width. Finished requests a second flatten at about 7.5 (7.3 at 32 in flight, 7.8 at 50): the machine's
  process starts, not the provider.
- **Real-size requests** (26.9 K counted tokens, about 770 answer tokens): 50 in flight with the shared part read
  from the cache, 11.7 s at the median, 3.8 finished a second; the answer's writing took 8.25 s at 50 in flight and
  8.23 s at 16: the provider did not slow as more were in flight. With the shared part not read (16 in flight) a
  request was neither slower nor refused.
- **So**: the width the account serves is at least 50 for single requests on Sonnet. Not tried: above 50; sessions
  with tools side by side; Opus. The design's one sender was not tested: the CLI holds one request a process, and a
  sender of one's own would have to use the sign-in token; with a process a request the start is the limit.
- **The plan's week**: 32.4 M counted tokens (cache read 25.3 M, cache write 6.6 M, output 0.5 M) moved the weekly
  all-models meter by 2 to 3 points: the week is more than about 1 billion counted tokens at equal weight (1.1 to
  1.6 B). The weights of the kinds of token were not told apart; no five-hour figure was shown.
- **Tests the map does not select**: over 60 past changes (50 usable) with their tests held at the old version, 7
  test files failed at the whole check, 1 of them not selected by the map: a test that runs the code in a child
  process, a class the map cannot see, which belongs to the whole check.
- **Reach of a test on large jobs** [c]: almost every test that reaches a large job reaches several of its places
  (96 to 100 % by file), a median 30 to 49 places by file and 4 to 6.5 by name.
- **A copy of a working tree**: 0.6 to 1.7 s for 560 to 700 files (about 0.5 to 0.9 ms a file); a tree of hard
  links is not cheaper on this file system.
- **A request's output** can be read while it is produced and cancelled on the client [quoted from the provider's
  pages, fetched 11 December]; whether tokens after a cancel are counted is not stated.

## 4. Computed by the formula (estimates) [c]

The formula (`docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md`, repaired in
`units/formula-paper/REPAIR.md`) misses a left-out run by a factor of about 1.8, and the true inputs do not improve
it: its structure is off on how many waves a round has and on why a round fails (C1-LOGS). Its figures for designs,
with the measured inputs that hold for any design (`research-tree/build/KIT-ARCHITECTURE-FLAWS-STATE.md`, the part
"Redone with the measured logs and the count"), speed-up against a plain session at 3,000 places, kinds in the order
like places, linked, need thought with quick checks, need thought with slow checks:

| design | figure |
|---|---|
| the kit as designed, 50 requests and 16 check slots | 0.45, 1.10, 2.36, 1.71 |
| the kit as designed, 16 and 4 | 0.21, 0.47, 1.23, 0.70 |
| the kit with the five field designs joined (look at 7.6 s) | 1.73, 3.89, 7.65, 6.28 |
| the units design, 16 units and 4 slots, trusting reading of the cut | 1.83, 2.60, 3.03, 2.87 |
| the units design, cautious reading | 0.97, 1.10, 1.12, 1.10 |

The units design on whole jobs, by that formula: a one-hour job in 30 to 35 minutes and a six-hour job in 113 to 131
trusting; 54 to 61 and 279 to 301 cautious. The choice between the joined kit and the units design (D241 of
`docs/program/hypotheses/KIT-ARCHITECTURE-FLAWS-HYPOTHESIS-2026-12-11.md`) is no longer put to the owner: the final
pipeline settles it on paper as one design at two grains, the grain computed for each job (D262, section 4b).

### 4b. The final pipeline and its own formula (11 December 2026, 13:16 to 13:42 UTC; estimates; nothing built)

`docs/program/hypotheses/KIT-FINAL-PIPELINE-AND-FORMULA-HYPOTHESIS-2026-12-11.md` (D260 to D271; form check ok; **not
passed by the owner**); every table in `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/final/FINAL.md`;
the owner's page https://claude.ai/artifact/KusYmP2WsS9wLq1T2tg4kL. The figures above this heading are the old
formula's and describe the old kit and the earlier designs.

- **The design** [on paper]: the cut by positions is the given; only what crosses pieces is fixed first, in a plan
  used while it is written; the worker follows the piece (fine grain: one request a place and one session on the
  connected piece; coarse grain: a session with tools on each group of places); each check once; no rounds, a
  failure is answered at the place; one whole check; a gate keeps a job as one plain session unless a grain is
  faster in nine of its own draws in ten. All 29 issues have a fix at the level of their cause; four are partly
  worked round. The one issue it left with no fix (nothing predicts a plain session's pace for a job before it
  runs) has an answer on paper since the carry-over (D275, section 4c). The earlier designs' mechanisms that it
  dropped unseen are put back under its stages by D272 to D283 (section 4c): read the two documents together.
- **The formula has no input of time** (the owner's ruling of 11 December: a job's length is never a cause of a
  speed-up). Its inputs: the places, the largest connected piece's share of the work, the longest chain, what a
  place costs the plain session and the pipeline, the widths served, the fixed parts. Hours are a result. Of 40
  inputs 15 are measured, 3 counted, 2 fitted, 20 assumed. One input is still keyed to minutes, the plain session's
  slowing past 22 minutes; it is off (factor 1) in every figure below.
- **Figures** [c, estimates; computed again on the same draws with the carry-over's three changed terms (section
  4c); 16 lanes and 4 slots; the cut with outlines trusted, largest piece 12 %; medians of 600 draws; kinds in the
  order places moved by commands, many like places, linked places, places that need thought;
  `kit-sandbox/runs2/formula/final/carried/CARRIED.md`, row C]: at one plain hour 1.55, 1.98, 2.31, 2.43 times (21
  to 35 minutes gained; the draws' 10th to 90th run from 1.17 to 2.98); at four hours 2.57, 3.13, 3.57, 3.71; at
  eight 3.01, 3.57, 4.02, 4.12 (319 to 360 minutes gained). With 50 lanes and 16 slots 1.66 to 2.83 at one hour and
  3.11 to 4.33 at eight. Where a codebase's own runner already runs its tests in parts, the suite in parts adds
  nothing and the figures are row B: 1.46, 1.86, 2.15, 2.24 at one hour and 2.99, 3.52, 3.94, 4.03 at eight. Under
  the cautious reading of the cut (the heaviest chain, 58 % of the work, through one hand) the gate leaves the plain
  session from two hours on linked places and on places that need thought (1.17 to 1.28 times, 18 to 103 minutes
  gained between two and eight hours), from six hours on many like places (about 1.2), and not within eight hours
  on places moved by commands. Not computed again: where below one hour the gate first leaves the plain session
  (the first computation gave 30 to 60 plain-session minutes). The first computation's figures are in section 5.
- **By structure** [c; a four-hour job]: 2.7 to 4.3 times with 6 % of the work through one hand, 1.8 to 2.3 at 31 %,
  none from 64 %. A job that is one chain: none at any length; with the gate left out the pipeline is then slower
  than the plain session at 1, 4 and 8 hours on all four kinds (0.07 to 0.79 of its speed at the centre values, at
  most 0.97 in the corner kindest to the pipeline) [c, by the coordinating session with the same program].
- **What moves it most**: the lanes really served, the whole check's seconds, the largest connected piece, the plain
  session's pace for the kind of job. The first is measured since for single requests (section 3b: 50 in flight
  served, the provider not slowing); it is not measured for sessions with tools side by side, the route the gate
  takes on most large jobs, nor are check slots above 4. The figures here were not computed again.
- **Above eight hours** [c and reasoned]: no term changes form from about 1.3 plain hours on; at eight hours the
  curve stands at 70 to 77 % of its limit. Outside the formula and unmeasured: a plain session summarising its own
  window (seen once, after 98 minutes at 374 K), plans for 2,000 to 34,000 places (the largest ever made: 352), the
  account's allowance.
- **Checked against** [c]: the old kit's four logs for the stages shared (demands 0.57 to 0.80 of the measured
  writing, 0.91 to 1.03 with its waves); the one test by hand (656 s computed, 721 s measured; the gate keeps that
  job as one plain session, which was the faster); the emulator (within its own error). **The final pipeline cannot
  be checked until it is built, and no job timed so far takes a plain session an hour: the whole region of one to
  eight hours is computed.**

### 4c. The earlier work carried into the final pipeline (11 December 2026, 14:58 to 15:38 UTC; a comparison of documents, two counts, the formula again; nothing built)

`docs/program/hypotheses/KIT-FINAL-PIPELINE-CARRIED-HYPOTHESIS-2026-12-11.md` (D272 to D283; form check ok; **not
passed by the owner**); the table behind it `research-tree/build/units/kit-final/CARRY-OVER.md`; the check program
`research-tree/build/units/kit-final/carry-check.mjs` (run again by the coordinating session: it ends "ALL DECISIONS
HAVE A ROW AND EVERY READER ROW IS PLACED ONCE"); the formula's copy and its tables in
`C:/Users/User/Documents/projects/kit-sandbox/` (`scripts/v2/formula/final/carried/`,
`runs2/formula/final/carried/CARRIED.md`, `CHAINS.md`; with the changes off the copy gives the old figures exactly);
the picture `research-tree/build/units/kit-final/final-pipeline-full.svg`.

- **Why it was made**: the final pipeline was put together without the design of 10 December, the positions design's
  recheck and the other tracks (its brief did not name them; two sessions never read the long design). The owner
  saw it in the picture.
- **The count of the kit's own earlier designs** [c; 140 rows: every decision of D110 to D173 and every mechanism
  whose fate differs from its decision's]: 80 were already in the final pipeline (29 kept, 51 under another name,
  which is why they were not seen); 19 were replaced on a stated ground; 41 were lost unseen. Of the 41: 35 are put
  back, 4 stay out on a measurement, 2 are switches that stay off.
- **The count of the other tracks** [c; 507 rows listed by six reading helpers; the rows that went in were read at
  their sources by the session, the rest stand as the helpers gave them]: 105 already in, 78 put in, 207 parts of
  the harness of their own (the session tree, locating, the record book, enforcement), 67 out, 50 background.
- **Put back, at their stages** (the document's section 6 has every one): what the graph-theory recheck added (the
  cut reports the work, the heaviest chain, the largest set of places none of which waits, and the width; only a
  ring goes to one hand; doubts that bridge two pieces are looked at first; groups are clusters with an order; a
  sound floor for calls and writes the index leaves open; the body's effect in the outline); the life of a session
  worker (a lean start, checkpoints by a program at place borders, an end line set ahead, a successor started from
  the record, a stuck session found by facts); the record written first, the fixed forms, enforcement proved by
  planted faults, the meter, the selector that names the active limit; lists as reductions, forwarding forms, a
  rewrite written once and applied by a program; the stored rule; the outline test with the effect at acceptance;
  every reference resolved again at the end; the measuring rules and the order of proof.
- **Put in for the first time, from the other tracks**: the first kit's way to run a suite in parts ([m] on this PC:
  25 files 596 s one at a time, 120.4 s in parts; four runs at once gave 3.67 of four); its built landing and queue
  programs ([m, in its tests] 25 landings: 20 landed, 3 undone by a failing test, 2 stopped by a conflict, none
  silent); the gate's start (D275, from the designs of 1 December): the job starts as one plain session and keeps
  working, the cut and the first plan entries are made beside it, and a grain is committed only when, with the
  session's measured seconds a place on this job and every term at its upper value, its finish beats the plain path.
  That is an answer on paper to the final pipeline's open issue; it costs tokens for the overlap; untested.
- **Out on a measurement**: variants on other models (33 of 92 places failed on all three, 6.5 expected); batches of
  places at the tests (96 to 100 % of the tests that reach a large job reach several of its places); the worker
  that holds nothing as the only worker; closed rounds; a second start armed for every place. **Off**: packing of
  tiny places; opening a ring by pinned promises.
- **Two counts on the 57 recorded large jobs** [c; three codebases]: with outlines trusted the largest connected
  piece is one single large function in 46 of 57 jobs and rings exist in 8 of 57, so no order helps and the
  trusting input stands (median 12 % of the lines, 6 % on the nine hour-long jobs). Read cautiously the largest
  piece (64 % of the lines) is mostly one ring (52 %) and the heaviest chain holds 58 %: the cautious input is now
  0.58. A greedy set of pinned promises that opens that ring holds 83 % of its places (the recheck's own limit is a
  third), so that switch stays off.
- **The formula's three changed terms** [c]: a session on a group that ends early costs one more start, where it
  cost half its group (checkpoints; the share that end early is assumed, 0 of 4 measured); the whole check is
  divided by 3.67 at four slots where a suite runs one file after another (measured on one suite on this PC); the
  cautious input 0.64 becomes 0.58. Everything else put back has no term of time. The figures are in section 4b;
  with the suite in parts the cautious reading also pays on places moved by commands at eight hours (1.15).
- **Limits**: one session's reading of documents; the formula's changes are estimates on estimates; nothing here is
  a test of the pipeline. The gate's start as one plain session (D275) is not in the formula [the coordinating
  session, from the program's three switches: checkpoints, the suite in parts, the share written by a program]:
  every figure still computes the gate as a decision made before the job from ranges; the overlap's tokens are not
  priced and what the start does to time is not computed. The view by structure of section 4b (6 %, 31 %, 64 %
  through one hand) was not computed again.
- **What a job of about 570 to 650 places needs in order to pay** [c, estimates; computed on the evening of 11
  December by `kit-sandbox/scripts/v2/formula/final/cut/passline.mjs` from the carried program, output
  `kit-sandbox/runs2/formula/final/cut/PASSLINE.md`; 16 lanes and 4 slots, checkpoints on, the suite in parts off,
  each codebase's whole check at its measured seconds; "pays" is the paper plan's gate: the gate leaves the plain
  session and the median speed-up is at least 1.5]: two things at once. At most about 20 to 31 % of the work through
  one hand (12 to 20 % where the suite is slow: Vue core, 1,256 s), and a plain session that needs at least about 3
  to 5 s a place (5 to 7 s with the slow suite), which on these jobs is 35 to 77 minutes. From 58 % through one hand
  nothing pays at any pace tried up to 14 s a place (from 45 % with the slow suite). The first packet's single pull
  requests (419 to 491 places, mechanical changes) pay at no split unless a plain session needs 4 to 7 s a place or
  more; one of them was timed at 0.63 s a place. Not measured: the plain session's pace on any long stretch (being
  timed since the evening of 11 December). How the three stretches cut under plans is in section 3.
- **Since 12 December the figures of section 4b and the pass line above are computed again with three measured
  inputs** [c; `research-tree/build/units/kit-formula-measured/MEASURED-INPUTS.md`; programs under
  `kit-sandbox/scripts/v2/formula/final/measured/`]: the planner's time (453 s at 620 counted places), the time
  before the first edit (357 s, two runs), the tokens of a plain session (0.60 M a minute). The gain falls a little:
  at one plain hour 1.41, 1.83, 2.21, 2.32 (it was 1.55 to 2.43); at eight hours 2.87, 3.45, 3.91, 4.09 (309 to 359
  minutes gained). The pass line exists for any job as a function (`passLine` in `measured/passline.mjs`): for
  places that need thought, 3 to 12 % through one hand and a 300 s whole check, the plain session must need more
  than about 2.8 s a place at 600 counted places, 1.9 at 1,000, 0.9 at 3,000; from about 45 to 58 % through one hand
  nothing pays. A task whose places are only a share w of its working time needs a speed-up on that share of at
  least w / (w - 1/3): at w of a half, 7.8 to 9.0 s a place on 600 places; at a third or less it never pays. By the
  program's own marks 23 of the 40 inputs are assumed (the design's count said 20). A plan's count of places times
  about 2.7 (2.0 to 3.6) gives counted places.

## 5. Superseded: do not use these

| what was written | what is true now |
|---|---|
| the second model's look takes 33 s (or 30 s) | 5.7 s median, 7.6 s mean [m]; the fit had put the waves' own time into the look |
| one pass of the kit for a place is 54 s (40 to 60 s) | about 29 to 36 s of serial work [m] |
| the failed rounds failed where places that each passed alone did not fit together (written here and in ten notes from 12:20 to 13:00 UTC on 11 December, from C1-LOGS) | wrong: each failed on one place left without an accepted change; accepted places always fitted [m]. That a round fails on a place left is right; the formula's rate for it (0.33 %, so 69 % at 350 places) is not what the logs give |
| the share of places left is 0.33 % | 39 of 1,044 place-rounds were left (3.7 %), 23 of them through the build's stand-in fault [m] |
| a wave waits about 29 s | a wave's own time was 84 s as built [m] |
| the build ran 16 requests at once | 1.1 to 3.9 in flight on average [m] |
| 149 of 199 minutes went into rounds thrown away | about 63 to 90 minutes were lost (the audit) |
| a write takes 7.2 s | that is the unit stage alone; in the build 11.3 s with its CLI start [m] |
| the whole check takes 43.4 s | 99 to 370 s on the large jobs [m] |
| her per-request logs are lost for good | the logs of four of the eight runs arrived on 11 December |
| a plain session spends about 180 s on a place (the positions design, section 6) | 1.5 to 4.7 s measured |
| the formula's cells 0.54, 1.35, 2.49, 2.00 (50 and 16) and 0.24, 0.58, 1.33, 0.81 (16 and 4) | 0.45, 1.10, 2.36, 1.71 and 0.21, 0.47, 1.23, 0.70 with the measured inputs |
| the units design does a one-hour job in 30 to 34 minutes and a six-hour job in 74 to 87, and is chosen | see section 4: it depends on the reading of the cut, and the choice is open |
| a job is one tangle and cannot be split | true of ordinary small changes; large jobs may cut into many small pieces (section 3) |
| the choice between the joined kit and the units design is open for the owner | settled on paper as one design at two grains with a computed gate (D262; section 4b); not passed by him |
| "speed-up above one hour"; a job picked or looked for by the hours it takes a plain session | a job's length is never a cause of a speed-up (the owner, 11 December 2026): how it cuts and what a piece costs decide; length only says what a gain is worth and whether the fixed parts are earned back. Pick a job by its structure first |
| the final pipeline's figures with the carry-over's terms: 1.55 to 2.43 at one plain hour, 3.01 to 4.12 at eight (section 4b) | with three measured inputs: 1.41 to 2.32 and 2.87 to 4.09 [c] (the end of section 4c) |
| a plan took 1.6 to 2.1 times the formula's assumed head time (the split result) | a mismatch of units: a plan's places are definitions, the formula's are parts of one; in counted places the planner is about 1.1 times the old centre [c] |
| every second of a plain session is place work that splits across lanes (the formula's baseline) | on his own long tasks 9 % of the active time is writing, 38 % the model's own work, about half commands [c, from his logs] (section 3) |
| the first packet's predicted length of a plain session on the long stretches: 48 to 110 minutes (Hono), 47 to 109 (Vue core), at 4.2 to 10 s a place | measured 17 and 26 minutes, 1.34 and 2.23 s a place, written largely from recall [m] (section 3) |
| well-known open-source codebases (Hono, Vue core, Black) as jobs for measuring a plain session's pace or a plan | they measure recall: 23 to 53 % of a plan's new names and most of a session's writing came from memory of the finished code, and one session was stopped as reproduction. Use code the models cannot know |
| the final pipeline's figures as first computed: 1.4 to 2.1 times at one plain hour (17 to 31 minutes gained), 2.4 to 3.3 at four, 2.8 to 3.7 at eight (305 to 345 minutes); 1.5 to 2.5 and 3.0 to 4.0 with 50 lanes and 16 slots (the owner's page of the final pipeline shows these) | with the carry-over's three changed terms: 1.55 to 2.43, 2.57 to 3.71, 3.01 to 4.12 (319 to 360 minutes); 1.66 to 2.83 and 3.11 to 4.33 [c] (section 4b) |
| under the cautious reading of the cut the final pipeline gains nothing below seven hours | it pays from two hours on two kinds of job (1.17 to 1.28 times) and from six hours on many like places [c]: the cautious input is the heaviest chain (0.58), not the largest piece (0.64), and a session that ends early costs one more start, not half its group (section 4b) |
| every earlier mechanism was applied to the final pipeline before its computation; the final pipeline is final | true of the 29 issues only: 41 of 140 earlier decisions and mechanisms were lost unseen, 35 are put back by D272 to D283 (section 4c); neither document is passed by the owner |
| the final pipeline has one open issue with no fix: nothing predicts a plain session's pace for a job | answered on paper: the job starts as one plain session and is split on its own measured pace (D275, section 4c); untested |
| the largest connected piece of a job goes to one hand | only a ring needs one hand; the bound is the heaviest chain (D166, D274); with outlines trusted the two are the same on the 57 counted jobs [c] |

## 6. Documents whose figures rest on superseded inputs and were not computed again

Each carries a note at its top that points here. They stay as the record of what was computed when.
- `docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md`; `research-tree/build/units/formula-paper/STRESS.md`,
  `REPAIR.md`, `COUNT-LARGE.md` (the formula applied to the large jobs).
- The five field designs: `docs/program/hypotheses/KIT-FIELD-1-CHECKS-…`, `KIT-FIELD-2-LOOK-…` (its gain most of all:
  it rests on the look at 33 s), `KIT-FIELD-3-ROUNDS-…` (its premise is a round failing on a place left),
  `KIT-FIELD-4-LANES-AND-PLAN-…`, `KIT-FIELD-5-REQUESTS-…`, each `-HYPOTHESIS-2026-12-11.md`.
- `research-tree/build/KIT-RESULTS-2026-12-10.md` (her report's figures as relayed on 10 December).
- Older designs with the premise of a slow session: `KIT-REDESIGN-HYPOTHESIS-2026-12-08.md`,
  `KIT-FINAL-HYPOTHESIS-2026-12-10.md`, `KIT-POSITIONS-HYPOTHESIS-2026-12-10.md` (its section 6 only; its rule for
  which place depends on which is in use, D243). These carry no note: they are dated designs.
- Not corrected: the owner's pages of the formula and of the positions design, which still show the fitted figures.
- Not corrected: the owner's page of the final pipeline (https://claude.ai/artifact/KusYmP2WsS9wLq1T2tg4kL) and the
  small picture `research-tree/build/units/kit-final/final-pipeline.svg`: both show the pipeline and the figures
  before the carry-over. The full picture is `final-pipeline-full.svg` beside it.

## 7. Changes to this file

- 11 December 2026, 12:20 UTC: written.
- 11 December 2026, 13:00 UTC: why rounds failed, corrected a second time (sections 2 and 5): a place left, not a misfit.
- 11 December 2026, 13:10 UTC: the first timed result of the units design against a plain session (section 3).
- 11 December 2026, later: the teammate's machine is not available (section 1).
- 11 December 2026, 12:30 UTC: the first real cuts by a planner (section 3).
- 11 December 2026, 13:50 UTC: the final pipeline and its own formula (sections 1 and 4b); the choice of D241 settled
  on paper by D262 (sections 4 and 5); the owner's ruling that a job's length is never a cause of a speed-up
  (section 5).
- 11 December 2026, later: the measurements on this PC and on the owner's account (section 3b; a line in 4b).
- 11 December 2026, about 15:45 UTC: the carry-over check (new section 4c; the figures of 4b replaced by the carried
  ones, checked against the program's own table; five rows in section 5; a line in sections 1 and 6).
- 11 December 2026, evening: what a job of 570 to 650 places needs in order to pay (a bullet at the end of 4c).
- 11 December 2026, 17:55 UTC: how three long stretches cut under nine real plans (a bullet in section 3).
- 11 December 2026, 19:55 UTC: how fast a plain session did two of those stretches (a bullet in section 3; two
  rows in section 5).
- 12 December 2026: the plan's first stage: his own long tasks from the logs and the sources of unseen test jobs
  (two bullets in section 3); the formula with three measured inputs (the end of 4c; three rows in section 5).
- 12 December 2026, 11:45 UTC: the teammate is to test the design on her own code, on his word; "her machine is not
  available" replaced (section 1).
- 12 December 2026, 12:06 UTC: the packet for her pushed, not sent (section 1).
- 12 December 2026, 14:05 UTC: the five test jobs in his own code with proved judges (a bullet at the end of
  section 3).
- 12 December 2026, after 17:35 UTC: the first plain session timed on code the models have not seen, 1.50 s a
  counted place and 1.43 M tokens a minute with its own helpers (the last bullet but one of section 3).
- 12 December 2026, after 18:57 UTC: the second timed run spoiled by the wait limit of non-interactive mode; no pace
  for B-W2 (the last bullet of section 3).
- 13 December 2026: the wait-limit fix proved on a dummy (the last bullet of section 3); the work handed to the
  teammate as a whole (section 1).
