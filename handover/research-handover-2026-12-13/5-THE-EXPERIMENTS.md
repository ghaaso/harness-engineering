# The experiments, one by one (7 to 13 December 2026)

Every experiment and measurement of the week written up the same way: the question, the prediction made before it
(and whether it was sealed, i.e. its file hashed before the run and checked after), the set-up, what was measured, the
result against the prediction, its limits, and its records. Marks as in `README.md`. Programs that only computed (the
formula, the pass line) are in `4-THE-FORMULAS.md`; here are the things that were run or counted from real records.

| # | date | experiment | kind | result in a phrase |
|---|---|---|---|---|
| E1 | 10 Dec | kit v3 against a plain session, 8 pairs (your runs) | run | the kit lost: 4.4 times slower, 3.3 times the tokens |
| E2 | 10 Dec | how 900 ordinary changes cut | count | typical change one connected piece |
| E3 | 11 Dec | your kit v3 logs timed | measurement | barely parallel; rounds fail on a place left |
| E4 | 11 Dec | the first formula tested on left-out runs | computation | misses by about 1.8 times |
| E5 | 11 Dec | the emulator validated, and its sealed prediction | computation | own runs pass, left out misses; plain arm refuted |
| E6 | 11 Dec | requests side by side on this PC and account | measurement | 50 at once served; the local process start limits |
| E7 | 11 Dec | the units design against a plain session, by hand | run | the split 2.7 times slower |
| E8 | 11 Dec | how three long stretches cut under nine blind plans | run and count | 0.8 to 0.9 % or 28 to 43 % through one hand |
| E9 | 11 Dec | a plain session's pace on two open-source stretches | run | 1.34 and 2.23 s a place, partly from memory |
| E10 | 12 Dec | the owner's own long tasks, from his transcripts | count | writing 9 % of the time |
| E11 | 12 Dec | five test jobs in unseen code, judges proved | build and run | five jobs ready |
| E12 | 12 Dec | a plain session timed on unseen job A-W8 | run | 1.50 s a place; prediction refuted |
| E13 | 12 Dec | a plain session timed on unseen job B-W2 | run | spoiled by a ten-minute limit |
| E14 | 12 Dec | the fix for that limit, on a dummy | run | the fix holds |
| E15 | before 10 Dec | session tree, stage 3a (your trial) | run | +48 % tokens against compaction |
| E16 | 11 Dec | session tree tester, stage 0 shake-down | build and run | the tester works; job one too short |
| E17 | 11 Dec | session tree tester, resized jobs and one long donor | run | a summary at 374 K; stage 1 never ran |
| E18 | 7 Dec | session tool: blind operator trial and assistant study | trial | easier for 2 of 14 jobs |
| E19 | 9 to 10 Dec | session tool: check runs after the repair | run | 70 of 119 checks held |

---

## Part 1. The kit

### E1. Kit v3 against a plain Claude Code session (your runs, 10 December)

- **Question.** Does the kit as designed and built finish real jobs faster than a plain session?
- **Prediction.** The designs expected a gain; nothing was sealed.
- **Set-up.** Kit v3 as you built it from the design and build plan; 8 pairs (kit, plain session) on 5 real Go jobs
  (f1, f2, f3, e1, t1), one Mac; both judged by the jobs' own checks.
- **Measured [m, your report].** All runs together: kit 454.8 minutes, plain 102.3; 98.5 M tokens against 29.9 M;
  6.20 against 0.49 points of the weekly meter. Finished: kit 5 of 8, plain 8 of 8; nothing faulty handed back by
  either. Plain faster on 7 pairs, cheaper on all 8. On f1 (352 places, 2,472 lines) the plain session took 11.4
  minutes, 113 tool steps and 9.2 M tokens; the kit 198.7 minutes, its planning alone 18; 1,440 write requests,
  1,756 looks and 1,377 checks of about 14 s for 352 places.
- **Result.** The kit lost on time, tokens and finished jobs.
- **Limits.** One codebase family (Go), one machine, one or two runs a job; the kit's runs carried build faults
  (stand-ins that crash, a check that charged a neighbour's stand-in to a place), which E3 measured.
- **Records.** `records/kit/2-state-files/KIT-RESULTS-2026-12-10.md`, `records/kit/4-results-and-tools/kit-v3-audit/AUDIT.md`.

### E2. How 900 ordinary changes cut (10 December)

- **Question.** Can an ordinary change be split into places written apart, and by how much at most?
- **Prediction.** None sealed; the designs assumed most changes split.
- **Set-up.** Programs only (no model): 900 ordinary changes of Black, Hono and Vue core; each change's places found
  with the standard indexers, linked by calls, declarations, and shared names; pieces = connected places; bound = 1/h,
  h the largest piece's share of the writing.
- **Measured [c on m].** Median 3 code places a change. Most favourable reading, code only: median bound 1.29 by lines,
  1.67 by places; a quarter of changes are one piece; about one in twelve allows 4 times or more. 34 % of all places
  are in test files and 30 % are settings keys, each a piece of its own, which flatters splitting. Joint change in the
  history moves little (92 % of changes unchanged).
- **Result.** The typical ordinary change is one connected piece.
- **Limits.** Three well-known codebases; the cautious reading of the counting programs had known faults.
- **Records.** `records/kit/4-results-and-tools/kit-positions/COUNT.md`, `records/kit/2-state-files/KIT-POSITIONS-COUNT-STATE.md`.

### E3. Your kit v3 logs timed (11 December)

- **Question.** Where did the kit's time go, request by request?
- **Prediction.** None; a fitted formula had put numbers on things never timed (the look at 33 s).
- **Set-up.** The raw logs of four of the eight runs (f1, f2, f3 twice) read by programs; every request, check, look
  and wave timed; then every failing whole check re-read from its own output, with your code beside it.
- **Measured [m].** A write request 11.3 s at the mean (the model 4.4 s, the start of its process 6.5 s; the model's
  part 1.32 s + 0.02 s a thousand input tokens + 0.56 s a hundred output tokens). Process start 4.1 s with up to 4 in
  flight, about 12.9 s above 16. The check of a place 15.2 s median; whole check 99 s (f1), 370 and 206 s (f2), about
  30 s (f3); scan 112 to 249 s. The look 5.7 s median, 7.6 s mean. Looks found a fault in 3 of 1,346 real looks (f1)
  and 1 of 637 (f2); planted faults 409 of 410 caught; by kind: programs 2 of 38, tests 5, the look 29. A wave: writes,
  then checks, then looks, never overlapping, 84 s of its own. In flight while writing: 1.1 to 3.9 of 16. Rounds: 3 of
  8 failed, each on one place left without an accepted change; 0 of 1,005 accepted place-rounds misfitted; 39 of
  1,044 place-rounds left (23 through the build's stand-in fault). Writers on three models failed together on 33 of 92
  places (6.5 expected if independent). The plain session's turns did not slow as its window filled to about 200 K
  (median turn 4.1, 3.3, 4.0 s by thirds); its pace 1.94 s a place on f1, 4.69 on f2.
- **Result.** The kit was barely parallel and mostly waited; rounds failed on a place left, not on misfits. A first
  reading of the same logs said misfits and was held for forty minutes before the failing checks' own output
  overturned it.
- **Limits.** Four runs of eight; the two outside projects' logs never arrived.
- **Records.** `records/kit/4-results-and-tools/formula-paper/C1-LOGS.md`, `records/kit/2-state-files/KIT-ROUNDS-REDO-STATE.md`.

### E4. The first speed-up formula tested on runs left out (11 December)

- **Question.** Does the formula of `4-THE-FORMULAS.md` section 2 predict a run it was not fitted on?
- **Prediction.** Its own test (D182): a left-out run within the spread between two runs of one job.
- **Set-up.** Each input from where it is measured; whole jobs left out of the fit in turn; a stress test over the
  inputs; a repair; then the large jobs computed.
- **Measured [c].** A left-out run is missed by a factor of about 1.8; the true inputs from E3 do not improve it.
- **Result.** Refuted as a predictor: its structure is off on how many waves a round has and on why a round fails.
  Its figures for designs are kept as the record of what was computed, each marked superseded.
- **Records.** `records/kit/4-results-and-tools/formula-paper/` (`REPAIR.md`, `STRESS.md`, `COUNT-LARGE.md`).

### E5. The emulator validated, and its sealed prediction (11 December)

- **Question.** Can an event simulation of the stages reproduce the runs, and predict the test by hand (E7)?
- **Prediction (sealed: written before any timed result of E7 was read).** Hono: units 16.5 minutes (14.7 to 23.1),
  plain 17.6 (10.7 to 24.4). Black: units 17.6, plain 12.6.
- **Set-up.** The emulator of `4-THE-FORMULAS.md` section 8; 400 draws at the middle of every band and 200 at each
  band end.
- **Measured [c, then m].** Own counts: 0.85 to 0.89 of each run's time (bar 1.3: pass). Left out: error 2.36 (bar
  1.8: miss). Against E7: units 13.5 minutes by the interim count (inside the band); plain 4.5 minutes (refuted).
- **Result.** It reproduces what it was fed, not what it was not; a job's kind moves a plain session's pace more than
  any repair moves the kit.
- **Records.** `records/kit/4-results-and-tools/kit-emulator/` (`PREDICTION.md`, `EMULATION.md`, `SPEC.md`).

### E6. Requests side by side on this PC and the owner's account (11 December)

- **Question.** How many requests does the account serve at once, and what slows as more run?
- **Prediction.** The formula assumed widths; nothing sealed.
- **Set-up.** One account (Ultra plan), one day, Sonnet 5.5, one command-line process a request. Small requests at 4,
  16, 32 and 50 in flight, each width held 120 s (2,866 requests); real-size requests (26.9 K tokens in, about 770 out)
  at 16 and 50, with and without the shared part read from the cache. Also: 50 past changes with their tests held at
  the old version; copies of working trees.
- **Measured [m].** All served at every width, none refused. A request 2.0 s at 4 in flight, 4.8 s at 50; the
  provider's part (first line to first token) 1.4 to 1.7 s at every width; the rise is the process start on this PC
  (0.49 to 3.0 s); finished requests flatten at about 7.5 a second. Real-size: 11.7 s median at 50 in flight; the
  answer's writing 8.25 s at 50 and 8.23 s at 16. 32.4 M counted tokens moved the weekly meter 2 to 3 points (the week
  about 1.1 to 1.6 billion counted tokens) [c]. 1 of 7 failing test files was one a test-to-code map cannot select (a
  test that runs the code in a child process). A tree copy of 560 to 700 files 0.6 to 1.7 s.
- **Result.** The account serves at least 50 at once and the provider does not slow; this machine's process starts
  are the limit.
- **Limits.** Not tried: above 50; sessions with tools side by side; Opus.
- **Records.** `records/kit/4-results-and-tools/kit-fields/MEASURED-HERE.md`.

### E7. The units design against a plain session, by hand (11 December)

- **Question.** On a real job, does a planner's cut into units run side by side beat a plain session?
- **Prediction.** E5's sealed figures; by places times seconds the plain session was expected to need about half an
  hour.
- **Set-up.** A planner cut three open-source jobs: Hono (328 places) into 4 units of 112, 50, 74 and 92 with 3 seams
  in 223 s; Black (219) into 3 with 7 seams in 356 s; a second Black job turned out one connected change; Vue core into
  3. Hono was then run as a plain session and as four units side by side, landed and joined, both judged by the job's
  tests. One try each.
- **Measured [m].** Plain: 268 s, 15 turns, 0.79 M tokens, both judges passed; it did much of the port with shell
  commands. Units: planner and seam check 437 s, the four units 207 s, landings and whole check about 165 s; by the
  final count 12.0 minutes run back to back against 4.5: **2.7 times slower, 4.2 times the tokens**; its result passed
  every test.
- **Result.** On a job a plain session does in minutes, the fixed parts outweigh the parallel part.
- **Limits.** One job, one run; a well-known codebase.
- **Records.** `records/kit/4-results-and-tools/kit-fields/UNITS-TEST.md`, `records/kit/2-state-files/KIT-UNITS-TEST-STATE.md`.

### E8. How three long stretches cut under nine blind plans (11 December)

- **Question.** Which reading of how large jobs cut (trusting: 12 % of lines in the largest piece; cautious: 64 %) do
  real planners' seams make true?
- **Prediction.** The method was sealed before any plan; no figure predicted.
- **Set-up.** Three long stretches of history (Hono, Vue core, Black); nine planning sessions, three a job, blind to the
  authors' change; each plan counted by programs against the authors' change.
- **Measured [m, c].** By a plan's own ties the heaviest chain holds 0.8 to 0.9 % of the places (0.5 to 1.5 % over the
  nine); no plan has a ring; 78 to 100 % of a plan's places stand alone; three plans of a job agree within about a
  point. With the authors' links added (cautious): 28 % (Hono), 32 % (Vue core), 43 % (Black) by places, 59 to 75 % by
  lines; nearly all of the gap is reads of shared state with no declared type. A plan names 29 to 42 % of the authors'
  places; 23 % (Hono, Vue core) and 53 % (Black) of the names a plan introduced were recalled from the finished code.
  A plan took 361 to 551 s and 0.84 to 2.91 M tokens.
- **Result.** Against the pass line every job is open: the split is not ruled out, and not shown to pay. The old
  disagreement between the readings is reproduced, not closed.
- **Limits.** Well-known codebases, so plans partly recall the answer.
- **Records.** `records/kit/4-results-and-tools/kit-cut/CUT.md`.

### E9. A plain session's pace on two open-source stretches (11 December)

- **Question.** How many seconds a counted place does a plain session need on a long stretch?
- **Prediction (sealed beforehand in the first packet).** 4.4 to 10 s a place: 48 to 110 minutes on Hono, 47 to 109 on
  Vue core.
- **Set-up.** One plain session a job, Opus 5.5 at its default effort, this PC, judged by the jobs' tests.
- **Measured [m].** Hono: 1,012 s, finished, **1.34 s a counted place** (646 places), 8.6 M tokens. Vue core: 1,572 s,
  finished, **2.23 s** (637), 18.5 M tokens. Black: not measurable; the session twice declined to reproduce Black of
  May 2019 for tests that compare output character for character (a safety stop). The sessions wrote largely from
  memory of the finished code (Hono's whole files within about 8 minutes).
- **Result.** Prediction refuted; both jobs stay one plain session by the formula (speed-up 1.00) even at 1.83 times
  the measured pace. These are paces of recall, a lower bound for unseen code (E12 then tested that).
- **Records.** `records/kit/4-results-and-tools/kit-plain/PACE.md`; the predictions in
  `records/kit/2-state-files/FORMULA-C2-PACKET-STATE.md`.

### E10. The owner's own long tasks, counted from his transcripts (12 December)

- **Question.** On real work, how much of a session's time is writing places?
- **Set-up.** A program over the transcripts of his own projects on this PC (nothing run again): stretches of work
  split into writing edits, the model's own work, shell commands, tests and background waits; places counted from
  the edits.
- **Measured [c].** 181 stretches over 30 working minutes, 84 over 60, 36 over 120. 21 s a place at the middle (25 s
  over 60 minutes, 39 s over 120; an upper bound). Writing edits 9 % of the active time; the model's own work with its
  thinking 38 % (27 % over 120 minutes); shell commands about half (49 to 64 %; loops 19 to 29 %; tests 4 %). 113 of the
  181 used helpers; 79 were started by another session. Background waits 713 of 1,192 working hours. A narrower set
  of 33 stretches (builds of two of his products) has 60 % in the model's own work.
- **Result.** The formula's premise that every second of a plain session is place work does not hold on his real work:
  ceiling about 1.6 times (over 30 minutes), 1.4 (over 120), about 2.5 on the narrower set [estimate].
- **Limits.** A stretch he steered is not one request handed over; places and time are read from transcripts.
- **Records.** `records/kit/4-results-and-tools/kit-own-pace/OWN-PACE.md`.

### E11. Five test jobs in unseen code, with judges proved (12 December)

- **Question.** Can test jobs be made from code no model has seen, with judges that work?
- **Set-up.** Sources searched in the owner's repositories with tests and history (13 large stretches, 121 single
  changes found in three; the one co-written with you not used). Five jobs from two (A and B): start and end commits;
  the end's tests laid over the start; run in containers with the network off; each judge must fail on the start and
  pass on the end. The places counted by program (the three large jobs by a repaired copy of the counting step, the
  first ran out of memory). Two downloads approved by the owner (test tools and a web app's packages).
- **Measured [m for judges and checks, c for counts].** B-W3 2,032 counted places, whole check 436 s; B-W2 1,039, 144
  s; A-W8 758, 170 s; A-T1 146, 208 s; B-F1 27, 290 s. Every judge proved. 25.0 M tokens.
- **Limits.** Most of this code was written by Claude sessions in 2026: unseen, but in the models' own habits; the
  sessions are given the end's tests; the base may hold documents describing the work.
- **Records.** `records/kit/4-results-and-tools/kit-jobs/PACKET.md`, `SOURCES.md`.

### E12. A plain session timed on unseen job A-W8 (12 December)

- **Question.** Is a plain session slower on code it cannot have seen?
- **Prediction (sealed, SHA-256 f0139e7a...b5f4, unchanged after the run).** Not finished at the cut; 3 to 12 s a
  place. Verdict rule written in advance: finished and judged, b = (T - 150)/n; if 1.83 times b is below the job's
  lower line (2.1 s) the job is out; b at or above the line: passes at the favourable share only; between: undecided.
- **Set-up.** Opus 5.5 plain session through the runner (non-interactive, web tools denied, the parent's variables
  stripped), the request with the end's tests; cut at 41 minutes; the job's start a one-commit history.
- **Measured [m].** Finished by itself in 1,290 s; 688 of 688 judge tests passed: **b = 1.50 s a counted place**. First
  edit at 98 s. 65 % of the time in the model's own work (thinking 388 s, writing edits 324 s), 34 % in commands
  (tests 431 s). It started **3 helper sessions** of its own: 30.70 M tokens, 1.43 M a minute.
- **Result.** Prediction refuted. Verdict by the rule: **undecided** (1.50 is below 2.1; 1.83 x 1.50 = 2.75 is above
  it). As fast as the well-known jobs: recall did not explain the speed here.
- **Limits.** One run; the end's tests given; code in the models' habits; lint and type checks outside the judge.
- **Records.** `records/kit/4-results-and-tools/kit-plain/PACE-UNSEEN.md` (part 1), `records/kit/5-briefs/KIT-PLAIN-UNSEEN-2026-12-12.md`.

### E13. A plain session timed on unseen job B-W2 (12 December)

- **Question.** As E12, on a second job.
- **Prediction (sealed, SHA-256 af6cc132...42f3).** Finishes; 1.0 to 1.8 s a place.
- **Set-up.** As E12 (Sonnet runner session, Opus timed session); cut at 34 minutes or 49 M tokens; a token watcher
  summing the run's transcripts each minute.
- **Measured [m].** The session handed three slices to three helpers in the background and ended its turn at 6.6
  minutes; non-interactive mode stopped the helpers ten minutes after that turn, at 16.6 minutes, without waking the
  main session; the 34-minute cut ended an idle process. Judge 3 of 445; 31.81 M tokens (29.0 M in the helpers, 1.9 M
  a minute while they worked).
- **Result.** No pace. By the letter of the rule a run not finished at the cut "passes"; it is not counted, because
  the stall came from the runner, which stripped the variable that sets that wait.
- **Records.** `records/kit/4-results-and-tools/kit-plain/PACE-UNSEEN.md` (part 2), `records/kit/5-briefs/KIT-PLAIN-UNSEEN-B-W2-2026-12-12.md`.

### E14. The fix for the ten-minute limit, on a dummy (12 December, 19:02 to 19:18 UTC)

- **Question.** Does `CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0` let helpers outlive ten minutes and wake the main session?
- **Set-up.** A cheap dummy (Haiku 5.5) through the runner with the variable set. Try 1 proved nothing (its helper
  finished in 6 s). Try 2: a helper busy in three foreground commands of 290 s each; the main session ended its turn at
  5 s.
- **Measured [m].** The helper ended at 880 s, past the ten minutes; the main session was woken, wrote its file,
  answered, and the process ended by itself (exit 0, no ceiling message). Tool version 2.1.337.
- **Result.** The fix holds. Not tested: a control run without the variable (E13 stands in for it) and other tool
  versions. Both runners now set it; fault 34 in the packet prepared for your test describes it.
- **Records.** `records/kit/6-unseen-code-test-packet/FAULTS.md` (entry 34).

## Part 2. The session tree

### E15. Session tree, stage 3a (your trial, reported 10 December)

- **Question.** Hand-over to a fresh window against compaction at the same point.
- **Set-up [your report].** 12 runs, two runs an arm.
- **Measured [m, your report].** The hand-over cost 48 % more tokens a finished step and finished 9 of 12 steps
  against 12 of 12; two harness faults hit the hand-over arm only; compaction at the set point did best on the long
  job, also against a plain session.
- **What the audit found (11 December) [c, estimates].** Judged on tokens, not on the tree's purpose (quality); rot
  never measured; about 12 to 37 of the 48 points are faults of the build and the test; two runs an arm cannot carry
  such a figure.
- **Records.** `records/session-tree/3-audit/AUDIT.md`, `AUDIT-WHOLE-TESTING.md`.

### E16. The session tree tester, stage 0 shake-down (11 December)

- **Question.** Does the tester work end to end before any comparison is made?
- **Prediction.** The plan's refutation clauses (D4, D6): a job must grow the window about 30 K a step to reach
  compaction; if not, it is resized before stage 1.
- **Set-up.** The plan passed by the owner: a donor session does a long job a step at a time; copies at step
  boundaries; the same next step four ways (the session itself, a copy summarised first, a fresh window started by
  the tree, a fresh window with nothing); judged by programs on hidden checks. Job one a small library written for the
  test (3 foundation steps, 18 features in 3 sets, three orders); job two mustache.js 4.2.0 (MIT). Your tree at a fixed
  commit with three repairs, run in a container.
- **Measured [m].** Copying works; a copy reads the donor's cache; all four futures ran; the judge scored every step;
  no check dropped; no set-up fault or leak. Job one: 82 of 82 checks proved; job two: 361 checks over three orders,
  403 judgements. Job one grew the window 6.6 K a feature: the donor would end near 171 K and never compact.
- **Result.** The tester works; job one is too short (the refutation clause met). Stage 1 priced again at 0.38 to 0.65
  billion counted tokens (central 0.52) against the plan's 0.6.
- **Records.** `records/session-tree/4-tester/STAGE-0-RESULT.md`, `PROTOCOL.md`, `DEPARTURES.md`.

### E17. Resized jobs and one long donor run (11 December)

- **Set-up.** Job one resized to 21 steps and proved again; job two resized (built, not proved); the runner repaired
  (entries with no place on the map; a stop after the first compaction; a window guard); one donor (Opus) on job one
  to its first compaction, copies at the last point before.
- **Measured [m].** The donor ran 98 minutes and 39.7 M tokens; it summarised its window at 374 K (364 K down to 38 K),
  growing 18.3 K a step; copies at the step before (fill 317 K). Its rules check was void (one slip early fails every
  later step). The whole piece: 198 M tokens against a cap of 100 M plus 41 M, because helpers' limits were set in
  tokens and their windows grew to 450 to 620 K (97 % of tokens cache reads).
- **Result.** The resized job reaches compaction; the comparison of the four futures (stage 1) never ran.
- **Records.** `records/session-tree/4-tester/RESIZE-RESULT.md`, `records/session-tree/1-state-files/CTREE-TESTER-RESIZE-STATE.md`.

## Part 3. The session tool

### E18. A blind operator trial and an assistant study (7 December)

- **Question.** Is the tool useful for everyday work, and would a built-in model change that?
- **Set-up.** A blind operator did fourteen everyday jobs with the tool and with Claude Code alone; a study of nineteen
  jobs with a built-in assistant; the installed program's processor use measured at idle.
- **Measured [m].** The tool was easier for 2 of 14 jobs, about even on 2, harder on the rest; fifteen shortfalls. A
  model changes 2 of 19 jobs; the tool's data already holds tokens, plan steps, waiting questions and helper detail
  that the screen does not show. Half a core or more at idle, from a 2 ms poll and full re-reads.
- **Result.** Not useful as built; the repair followed (E19).
- **Records.** `records/session-tool/2-review-and-briefs/TOOL-REVIEW-2026-12-07.md`.

### E19. Check runs after the repair (9 and 10 December)

- **Set-up.** The automatic checks of the tool (level 2): screens against the approved pictures and the old tool,
  speed, statements a screen must make, refusals; run on the repaired program.
- **Measured [m].** An earlier run held 53 of 102 (an older set). The closing run (2,477 s): 70 of 119 held; 26 failed
  on a finding (most compare with controls of the old tool the approved screens do not have; speed: slowest frame 20.8
  and 24.1 ms against 16.8; start 2,317 ms against 1,057), 23 did not run. The fifteen picture checks, run after: 0 of
  15, nearly every statement "not said".
- **Result.** Built and running; whether the picture checks fail on their hand-made input or on the screens was not
  settled.
- **Records.** `records/session-tool/1-state-files/TOOL-WRAPUP-STATE.md` (last sections).

DONE
