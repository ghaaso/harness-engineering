# What was found, and how each thing is known

Every finding carries how it is known: [m] measured, [c] counted or computed by a program (an estimate, not a test),
[assumed]; on what code; on which machine; and the date. "Here" is the owner's Windows PC; "her Mac" is the machine of
the kit v3 test. Taken from the owner's facts file as it stood on 12 December 2026.

## The main caveat

On well-known open code (Hono, Vue core, Black) the sessions wrote largely from recall of the finished code: Hono's
session wrote whole files within about 8 minutes, the planning sessions recalled 23 to 53 % of the new names they
introduced, and one session declined to reproduce Black of May 2019 at all. So every pace measured on well-known
code is a lower bound for code the models have not seen, and says nothing about work that needs thought. That is why
your test is on your own code.

## 1. Measured

| finding | how known, code, machine, date |
|---|---|
| Kit v3 lost to a plain Claude Code session: 454.8 minutes against 102.3 over eight pairs; 5 of 8 jobs handed back against 8 of 8; nothing faulty handed back by either | [m] five Go jobs, her Mac, the eight pairs before 10 December 2026 |
| Why: the three runs not handed back were faults of the build (stand-in bodies that crash; a check that charged a neighbour's stand-in to the place); each failed round failed on one place left without an accepted change; 0 of 1,005 accepted place-rounds misfitted (at most 0.3 % at 95 %) | [m] the four logged runs of kit v3, her Mac; read from each failing check's output, 11 December 2026 |
| Kit v3's stage costs: one write request 11.3 s mean (the model 4.4 s, the start of a CLI process 6.5 s); the check of one place 15.2 s median; the whole check 99 to 370 s; the second model's look 5.7 s median; a wave's own time 84 s; 1.1 to 3.9 requests in flight of 16 allowed | [m] the four logged runs, her Mac |
| What the looks found: a fault in 3 of 1,346 and 1 of 637 real looks; planted faults caught 409 of 410 (programs 2 of 38, tests 5, the model's look 29) | [m] the logged runs and her LOOKS file, her Mac |
| Writers on other models failed together on 33 of 92 places, where 6.5 were expected if independent | [m] her report, her Mac |
| A plain session's pace on kit v3's jobs: 1.94 s a place on f1, 4.69 s on f2; a turn does not slow as the window fills to about 200 K; nothing longer than 22 minutes measured | [m] the logged runs, her Mac |
| The route by hand (head, units side by side, landings, whole check) on one small job: the plain session 268 s and 0.79 M tokens; the route 721 s by a program's clock, both passing every test: 2.7 times slower; the program's gate would have kept the job as one plain session | [m] Hono (seven adapters to packages), here, 11 December 2026 |
| A head cut that job into 4 units; three other jobs of about half an hour did not cut into four units even at 45 places a unit | [m] Hono, Black, Vue core, here, 11 December 2026 |
| Nine plans by nine independent planning sessions on three long stretches: the heaviest chain holds 0.5 to 1.5 % of the places by a plan's own ties; no plan has a ring; three plans of one job agree within about a point; adding the authors' links the plan holds apart, cautious reading: 28 to 43 % by places | [m] Hono, Vue core, Black, here, 11 December 2026 |
| A plan took 361 to 551 s at the middle for 179 to 285 of its own places, and 0.84 to 2.91 M tokens | [m] same nine plans |
| A plain session on two of those stretches: Hono 1,012 s, 1.34 s a counted place, 8.60 M tokens, first edit at 488 s; Vue core 1,572 s, 2.23 s, 18.54 M, first edit at 261 s; both judged FINISHED. Black: declined twice (a safety stop) | [m] here, Opus 5.5 at the default effort, 11 December 2026; paces of recall |
| A plain session counts about 0.60 M tokens a minute (0.51 to 0.71) | [m] those two runs |
| Requests in flight on one account: all served at 4, 16, 32 and 50 small requests at once, none refused; the provider's part stayed 1.4 to 1.7 s; the limit was the start of a CLI process on the machine (about 7.5 finished a second) | [m] Sonnet 5.5, the owner's account, here, 11 December 2026 |
| A test suite run in parts: 25 files 596 s one at a time, 120.4 s in parts; four runs at once 3.67 of four | [m] one suite, here, November 2026 |
| Seven test files of 60 past changes failed at the whole check; one of them is not selected by a map of test reach (a test that runs code in a child process) | [m] here, 11 December 2026 |

## 2. Counted or computed (estimates)

| finding | how known |
|---|---|
| 900 ordinary changes of Black, Hono and Vue core: a change has a median of 3 code places; a quarter cannot be split | [c] counting programs on recorded history |
| 57 large jobs (whole large pull requests and early history): median 145 places; with outlines trusted the largest independent piece holds a median 12 % of the lines (6 % on the nine longest), on the cautious reading 64 % (heaviest chain 58 %) | [c] three codebases |
| A plan's count of places is about 2.7 times fewer than the counted places (2.0 to 3.6) | [c] three jobs |
| The final pipeline's formula: at one plain hour 1.41, 1.83, 2.21, 2.32 times by kind of job (places moved by commands, many like places, linked places, places that need thought), at eight hours 2.87 to 4.09; under the cautious reading little or nothing | [c] 600 draws of 40 inputs, 23 of them assumed; 12 December 2026 |
| The pass line: for places that need thought, 3 to 12 % through one hand and a 300 s whole check, a plain session must need more than about 2.8 s a counted place at 600 places, 1.9 at 1,000, 0.9 at 3,000; from about 45 to 58 % through one hand nothing pays | [c] same program |
| A task whose places are only a share w of its working time needs a speed-up on that share of at least w / (w - 1/3); at a third or less it never pays | [c] Amdahl's law with the formula |
| The owner's own long tasks, from his session logs: 181 stretches over 30 working minutes; 21 s a place at the middle (an upper bound); writing edits 9 % of the active time, the model's own work 38 %, shell commands about half | [c] his own projects, here, 12 December 2026 |
| An emulator of kit v3 matches a run's own time (0.85 to 0.89) but misses a left-out job by about 2.4 times | [c] the four logged runs |

## 3. Not run at all

- The final pipeline: not built, not run, not passed by the owner. The formula has never been checked against a
  built run (an earlier formula missed a left-out run by about 1.8 times).
- Any plain session's pace on code the models have not seen. Any plain job of an hour or more: the longest timed is
  26 minutes, so the whole region of one to eight plain hours is computed.
- A plan above 646 counted places; plans in parts for thousands of places.
- Sessions with tools side by side at width; check slots above 4; widths above 50 requests; Opus requests at width.
- The fast check of a place (assumed 0.3 to 3 s), the writer with tools on places a request leaves, the share of
  accepted changes that carry a fault, for any design.
- Nothing has run on her machine since the eight pairs of kit v3.

## 4. Figures no longer to be used

| was written | true now |
|---|---|
| the second model's look takes 30 to 33 s | 5.7 s median, 7.6 s mean [m] |
| one pass of the kit for a place is 40 to 60 s | about 29 to 36 s of serial work [m] |
| failed rounds failed where places that passed alone did not fit together | each failed on one place left without an accepted change; accepted places always fitted [m] |
| 0.33 % of places are left | 39 of 1,044 place-rounds (3.7 %), 23 of them through the build's stand-in fault [m] |
| a wave waits about 29 s | a wave's own time was 84 s as built [m] |
| the build ran 16 requests at once | 1.1 to 3.9 in flight on average [m] |
| 149 of 199 minutes went into rounds thrown away | about 63 to 90 minutes were lost |
| a write takes 7.2 s | 11.3 s with its CLI start [m] |
| the whole check takes 43.4 s | 99 to 370 s on the large jobs [m] |
| a plain session spends about 180 s on a place | 1.5 to 4.7 s measured on kit v3's jobs [m] |
| the first packet's predicted plain session on the long stretches: 48 to 110 minutes at 4.2 to 10 s a place | 17 and 26 minutes, 1.34 and 2.23 s a place, from recall [m] |
| well-known open codebases as jobs for a plain session's pace or a plan | they measure recall; use code the models cannot know |
| speed-up "above one hour"; a job picked by the hours it takes | a job's length is never a cause of a speed-up: how it cuts and what a piece costs decide (the owner, 11 December 2026) |
| every second of a plain session is place work that splits | on his own long tasks 9 % is writing, 38 % the model's own work [c] |
| the final pipeline's earlier figures (1.4 to 2.1, then 1.55 to 2.43 at one hour) | 1.41 to 2.32 at one hour, 2.87 to 4.09 at eight, with three measured inputs [c] |
| a plan took 1.6 to 2.1 times the formula's head time | a mismatch of units; in counted places about 1.1 times [c] |
| nothing predicts a plain session's pace before a job, an open issue | answered on paper: the job starts as one plain session and is split on its own measured pace; untested |

## Added after the seal: the first run on code the models have not seen (12 December 2026)

Found on the owner's PC after `PREDICTIONS.md` was sealed; the predictions are left as they were written.

- One plain session was timed on one of the owner's own test jobs (758 counted places, two trees in two languages,
  the end's tests given), 12 December, 17:13 to 17:35 UTC. It finished by itself in 21.5 minutes with every judge
  test passing: **1.50 s a counted place** [m, one run, one job]. On well-known code the paces were 1.34 and 2.23 s.
  So on this job the session was as fast on code it had never seen as on well-known code. The reading that the
  earlier paces were paces of recall is not supported by this run: do not expect your own code to be slower by itself.
- The session started three helper sessions of its own. That is how Claude Code ships and it was left on. Its tokens
  were **30.7 M for 21.5 minutes, 1.43 M a minute**, about twice the 0.51 to 0.71 M a minute measured on 11 December.
- Its time: 65 % in the model's own work (thinking and writing edits), 34 % in commands, almost all of it test runs.
- By the rule of the road's step 2 that job is undecided: its pace is below its line (2.1 s), but within the range
  two plain runs of one job have differed by.
- What this does not show: one run on one job; code written mostly by Claude sessions, so its habits are the
  models' own; documents describing the work lay in the base; lint and type checks were outside the judge.

DONE
