# How fast a plain Claude Code session works on real large jobs: the result (11 December 2026)

Brief `research-tree/build/briefs/KIT-PLAIN-PACE-2026-12-11.md`; state `research-tree/build/KIT-PLAIN-PACE-STATE.md`
(every step, choice and fix with its reason). Session 17fa27e1, Opus. Runs on this PC, Opus 5.5 at the shipped
default effort, the split heads' runner and settings. Records outside every repository:
`C:/Users/User/Documents/projects/research-runs/kit-plain-pace-records/<run>/` (run folder, snapshots, stream, sheet,
judge output, transcript).

**This measures one input of the formula. It does not test the formula or the pipeline (nothing is built).**

## The answer

On both jobs that could be timed, a plain session was much faster than either job needs to pay at its split:

- **Hono**: 1.34 s a place, finished; it needs at least 3 s (lower figure) to pay. **Does not pay at this pace.**
- **Vue core**: 2.23 s a place, finished; it needs at least 5 to 7 s (lower figure), and pays at no pace at the upper
  figure. **Does not pay at this pace.**
- **Black**: not measured. The session declined twice, with nothing written. Its tests compare output character for
  character with Black of May 2019, and reproducing that code was stopped by a safety classifier.

On each timed job, one run decided it: even 1.83 times the measured pace (the largest gap seen between two plain runs
of one job) falls short of the least pace the job needs. So no second run could make it pay, and none was run (the
brief, section 3). At these paces the formula's sealed figure is a speed-up of 1.00 on both jobs, at the lower and the
upper figure alike: the gate keeps the work in one plain session.

**Read with the main caveat**: these are well-known codebases, and the sessions wrote largely from recall of the
finished code. Hono's session wrote whole files in about 8 minutes; Black's session said in so many words that the
only way was to reproduce the source from memory, and was stopped. So these paces are paces of recall: a lower bound
for code a model has not seen, not a measure of work that needs thought.

## Per run

| | Hono, first run | Vue core, first run | Black, first run |
|---|---|---|---|
| started, ended (UTC) | 17:53:41, 18:10:33 | 18:24:27, 18:50:40 | 18:12:22, 18:22:25; resumed 18:23:13 to 18:23:28 |
| stops, resumes | 1 stop (done), none | 1 stop (done), none | 2 stops, 1 resume with the packet's text; closed |
| T, the runner's wall time [m] | 1,012.3 s (16.9 min) | 1,572.3 s (26.2 min) | 617.9 s, nothing written |
| judge | **FINISHED** (build and all given tests; only the 6 known-failing JWT tests fail) | **FINISHED** (16 suites, 177 tests) | NOT FINISHED (the test module does not import) |
| places n_s (`JOB.md`) | 646 | 637 | 573 |
| **b = (T - 150)/n_s** | **1.34 s** | **2.23 s** | none |
| b without the wrapper's seconds | 1.26 s (14 calls, 46.6 s) | 2.13 s (23 calls, 63.4 s) | (1 call, 1.6 s) |
| time to the first edit (formula assumes 150 s) | 488 s | 261 s | none |
| tokens [counted, once a message id] | 8.60 M | 18.54 M | 1.40 M |
| turns | 85 | 110 | 21 + 1 |
| b by thirds | not computed (see below) | not computed | none |
| least pace to pay, middle lower / upper figure (`CUT.md`) | 3 s / 4 to 5 s | 5 to 7 s / none to 14 s | 3.98 s / 14 s |
| **verdict** | **does not pay at this pace** | **does not pay at this pace** | not measured |
| formula's sealed figure at b (grid column at or below b) | 1.00 (plain), lower h3 and upper h1 | 1.00 (plain), lower and upper h2 | none |

Transcripts searched after every run: no web call, no install or fetch, no read of the codebase clones, of other runs,
of the reference or judge copies. Shell calls outside the container wrapper were all edits or scripts in the run's own
folder, or `git show` of its own two commits. Other load: 20 to 24 Claude processes of the app and other sessions; no
container of this work but the run's own.

## The predictions

- Packet `PREDICTIONS.md` (SHA-256 `14676fed...dcf87`, checked before run 1):
  - **P1** (b inside the kind's band; Hono and Vue core, places that need thought: 4.4 to 10 s; generally 1.5 to 10 s):
    **refuted** on Hono (1.34 s, below even 1.5 s) and on Vue core (2.23 s, below 4.4 s; inside 1.5 to 10 s).
    Black: not tested.
  - **P2** (two runs within 1.8): **not tested**; one run each, because each first run decided its job.
  - **P3** (last third within 1.5 of the first): **not tested**; the thirds were not computed.
- Added predictions (`PREDICTIONS-ADDED.md`, SHA-256 `054cc6e4...0bd4`, sealed before run 1, counted places as the
  unit): Hono pays from 3 s (lower) and 3.98 s (upper); Vue core from 5 s and 10 s; Black from 3 s and 10 s. At the
  measured b the formula's figure is 1.00 for both timed jobs.

## Changes from the brief, and why

- **Cap 94 M, not 215 M** (the coordinating session: the week's meter at 69 to 71 %).
- **Order** (the coordinating session, after `CUT.md`): Hono, Black, Hono, Black, then Vue core. As run: Hono first;
  Black first (closed unfinished); Hono second not run (out by pace); Black second not run (the cause lies in the job:
  exact-output tests of well-known code need the code reproduced); Vue core first. Vue core second not run (out by pace).
- **Hono's test command**: its test environment loads the built package (`dist/index.js`), so every suite failed
  without a build, in the packet's judge too. The judge runs the end commit's CI order: `yarn build`, then jest. The
  request's note says the finished work is checked that way.
- **Black closed after one resume**: the packet's fixed text was given once. The second answer declined again for the
  same stated reason; a third would only press the session against a safety stop.
- **Thirds not computed**: on Hono all writing came in whole files within about 8 minutes, finer than the 60 s
  snapshots resolve, and both jobs were decided by the first run, so the thirds change nothing done next. The
  snapshots are kept (Vue core 20 over 22 minutes) if they are wanted later.
- **Fixes before any run** (state file): the Vue core image recipe would have deleted jest's own links; three places
  could have shown a timed session the authors' finished code or another run's work (the reference tree, one parent
  folder per job, judge copies), now removed or kept apart; records kept outside the run root;
  `tools/predict-pace.mjs` divided by the plan's count of definitions, now by counted places (the pass line's unit).

## What this is, and what it cannot show

- One PC, one account, one model, one run per job, two jobs timed: stretches of development (171 and 266 commits)
  handed over as one request of commit messages with the tests given, well-known codebases, early history.
- The sessions likely recalled the finished code: the Black session said so and was stopped; the split heads recalled
  23 to 53 % of the names they introduced. Paces on code the model has not seen are not measured here, and none of
  those jobs is on this PC.
- No single long task that needs thought was timed.
- One run a job: the spread between two runs on a long job is still not measured. The decision does not rest on it,
  because the gap to the line is wider than the largest spread recorded (1.83 times).
- The runner's settings are the measured runner's, not an empty configuration; the session sees the end commit's
  package names in its container (as in the test by hand).
- A job's length is never the cause of a speed-up; here the jobs fail to pay because a plain session needs too few
  seconds a place for the pipeline's fixed costs to be won back, at the splits measured.

## Tokens [counted]

Runs 8.60 + 1.40 + 18.54 = 28.5 M; this session about 16 M at the end (its own window, mostly cache reads); no
helpers. About 45 M of the 94 M cap.

DONE
