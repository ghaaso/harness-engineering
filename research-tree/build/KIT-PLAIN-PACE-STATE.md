Session 17fa27e1
Cap 94 M tokens

Waiting for: nothing. Done: `units/kit-plain/PACE.md` ends DONE. Hand-over note in the shared notes folder.

# Timing plain sessions on the large jobs: state

Brief: `research-tree/build/briefs/KIT-PLAIN-PACE-2026-12-11.md`. Two changes from the coordinating session
(b06c3d2b), 11 December 2026 evening:
1. Cap 94 M, not 215 M: the week's all-models meter stood at 69 % with five and a half days to the reset. The
   run-by-run rule of the brief's section 8 holds: a run starts only if the cap left is at least 1.25 times its middle
   figure; otherwise stop, write what is done, ask with `cap:`. Jobs taken in the brief's order as far as the cap goes.
2. Two parts: ask the download question now; set-up and runs only after the coordinating session's message that
   `units/kit-cut/CUT.md` ends with `DONE`, naming the open jobs.

## Where it stands

- 11 Dec, evening: brief and `units/kit-plain/DOWNLOADS.md` read in full. Download question put to the owner with
  `approve:`. **He answered "Yes, approve"** in this session (11 Dec, evening): the base image and the end commit's
  pinned test packages for each open job, from Docker Hub, registry.npmjs.org and PyPI, at most about 221 MB, each into
  its own image, nothing run outside a container, tests and judges network off, fetched only after the split names the
  open jobs. Nothing fetched, built or run yet. Waiting for the coordinating session's message that `CUT.md` ends with
  `DONE`; then section 4 of the brief.

## Choices made while waiting (11 Dec, evening; scripts read in full, nothing run)

- Fault fixed in `images/core-w2-4/Dockerfile`: `find node_modules -maxdepth 2 -type l -delete` would also have
  deleted every link in `node_modules/.bin` (jest among them). It now deletes only links that point into `packages/`
  (the workspace links the recipe meant to remove).
- Leaks of the answer fixed, so a timed session cannot read the authors' finished code or another run's work
  through the run root its request names (`research-runs/kit-plain-pace`):
  - `reference.sh` now removes the end commit's tree after the test run (only the failing list and stderr are kept);
  - `prepare.sh` makes one parent folder a run (`work/<run name>/`), not one a job;
  - `judge.sh` removes its copy after the test run (the snapshots bundle keeps the work);
  - after each run, its run folder and record go to `research-runs/kit-plain-pace-records/<run name>/`, a sibling
    of the run root, not under it (the brief's "<runs>/records/" moved one level out, for the same reason).
  The local clones in `kit-sandbox-codebases` stay where they are (as in the test by hand); after each run the
  transcript is searched for reads of `kit-sandbox-codebases`, `kit-plain-pace-records`, `reference/` and `judge/`.
- Not changed, noted: on a timeout the runner kills `claude.exe` only; a container it started may outlive it, so
  `docker ps` is checked after every stop.

## The split's result and what runs (11 Dec, 17:43 UTC)

`units/kit-cut/CUT.md` ended with `DONE` at 17:43 UTC: all three jobs **open**. The coordinating session's message
had not come; its instruction was to wait up to 20 minutes for it, then take `CUT.md` as it stands. The set-up is the
same whichever way the message reads (images, reference runs), so the set-up began at once and no run starts before
20 minutes have passed or the message comes.
- By the cap: Hono first run needs 1.25 x 31.5 = 39.4 M left; Vue core first run 1.25 x 31.1 = 38.9 M; Hono second run
  39.4 M. With 94 M and this window, the first two fit at their middle figures and the third is asked for with `cap:`
  unless the first two ran cheaper. So only the Hono and Vue core images are built now; Black's (approved, 50 MB) waits
  until a cap allows a Black run.

## Predictions added, sealed before run 1 (11 Dec, about 17:55 UTC)

- `units/kit-plain/PREDICTIONS-ADDED.md` SHA-256 `054cc6e474aa8fe9ad75ae7194cf8a235270e3f2b9a7cbbb254a763d53d40bd4`;
  `.json` `4f1c721071dc288f85fd1d88fa32d7515d2c4d6ad572992548e8e7b0b2de323f`; program `tools/predict-pace.mjs`
  `f33ab86d17f1a9bb6c35570f0b868e3b0bc165112319f7b5ac9adcbec7bd43f6`. Packet `PREDICTIONS.md` hash checked again:
  `14676fed...dcf87`, matches.
- One fix to the program before sealing: it gave the formula the plan's count of definitions (179 to 285) as the
  number of places, while b is seconds per counted place (646, 637, 573); `CUT.md` (stage 3) names this unit
  mismatch. It now uses the counted places; the formula is unchanged. The first output is kept beside it as
  `PREDICTIONS-ADDED-plan-count.md/.json` (higher least paces, by the mismatch), not used.
- In words, for each job (middle plan of three; least pace at which the formula's median speed-up is at least 1.5 and
  the gate leaves the plain session; the job's assumed kind):
  - **Hono** (places that need thought): pays at this split if b is at least **3 s** (lower figure, plan h3, 0.9 %),
    and at least **3.98 s** at the upper figure (plan h1, 27.5 %). At the measured b the formula's figure is read from
    the grid column nearest b at or below it, rows "hono-w1-3-h3, chain, lower" and "hono-w1-3-h1, chain, upper".
  - **Vue core** (places that need thought): at least **5 s** (lower, plan h2, 0.9 %); at least **10 s** at the upper
    (plan h2, 31.8 %; the pass line in `CUT.md` gives none to 14 s there). Rows "core-w2-4-h2, chain, lower/upper".
  - **Black** (linked places): at least **3 s** (lower, plan h2, 0.8 %); at least **10 s** at the upper (plan h3,
    43.1 %; the pass line gives 14 s). Rows "black-w2-4-h2, chain, lower" and "black-w2-4-h3, chain, upper".
- One run decides a job out by pace if its b x 1.83 is below the least pace at the middle lower figure: Hono b below
  **1.64 s**, Vue core below **2.73 s**, Black below **1.64 s**.

## Set-up done (11 Dec, 17:44 to 17:50 UTC)

- Reference runs (the one targeted check): Vue core, the authors' version passes all 177 tests in 16 files; 0 known
  failing. Hono, first try: all 29 test files failed to start (`ENOENT /t/dist/index.js`): its test environment
  (miniflare) loads the built package. The packet's own judge runs jest without a build and would have failed the
  same way. Fixed in `tools/common.sh`: for Hono the judge runs the end commit's CI order, `yarn build`, then jest;
  a failed build leaves the suites failing, as in its CI. The Hono env-note says the finished work is checked by
  `yarn build`, then jest (environment information, the class of the note). Second try: 6 tests fail on the authors'
  own version, all in `src/utils/jwt/jwt.test.ts` (HS256/384/512 sign and verify, not-before): known-failing.
- Wrapper checked from the prepared run folder as the request gives it: Node 16.20.2, 1.4 s a call; its log entry
  removed so the run's wrapper log starts empty.

## Meter

- 11 Dec, about 17:47 UTC: weekly all models 71 %, Fable 82 %, reset 17 Dec 06:00 UTC (5 d 12 h). The brief's rule
  (his use per day so far times days to the reset) cannot be applied as written: the meter does not tell his own use
  from these research sessions', and counting all 71 % in 1.5 days as his would stop every run. The coordinating
  session set the 94 M cap from this meter (69 % then); taken as the meter decision. Check kept: a run's high figure
  must fit in what is left (Hono 88 M is about 5 to 8 points of the 29 left; Vue core 87 M the same).

## Downloads (running total: name, version, source, bytes)

- 11 Dec 17:44 to 17:46 UTC, builds of `kitplain-hono:1` (554 MB) and `kitplain-core:1` (404 MB):
  `node:16-bullseye-slim@sha256:d0612de9...` and `node:10-slim@sha256:64c30c91...` from Docker Hub (69.5 + 47.4 MB
  compressed, by the registry's figures), and the end commits' `yarn.lock` packages from registry.npmjs.org (540 and
  840 tarballs, 28.8 + 24.8 MB by the sizing). About 170 MB of the approved 221 MB. Logs `research-runs/kit-plain-pace/logs/build-*.log`.
  Build contexts deleted after the builds. Black not fetched.

## Order (changed by the coordinating session, 11 Dec, owner away)

Hono first run, Black first run, Hono second run, Black second run, then Vue core. Its reason: at the plans' own
figure Hono pays from about 3 s a place and Black from about 4 s, Vue core only from 5 to 7 s (none with every
doubtful link counted); Black's runs are the cheapest. The sealed predictions are per job and do not change. Black's
image was therefore built before run 1 (17:52 UTC; `python:3.7-slim@sha256:ffd28e36...` 47.1 MB and 19 PyPI files
3.3 MB, yarl built as pure Python, no compiler, `pip check` clean; 224 MB). Reference: 96 tests, none failing on the
authors' version (Git Bash could not make 13 docs links to generated files; `reference.sh` now goes past them).
Downloads in all: about 220 MB of the approved 221 MB.

## Runs

- **01-hono-w1-3-first**: before it, this session 8.9 M [counted]; cap left 85.1 M, needs 39.4 M: starts. Limit
  min(379 min run limit, 85/0.8 = 106 min) taken as 100 min. Started about 17:54 UTC; 24 claude.exe, no kit container.

## Tokens

- this session's own window only so far (small).

- **01-hono-w1-3-first, result**: spawned 17:53:41, ended 18:10:33 UTC, stopped by itself (result success, 85 turns);
  no resume. **Judge: FINISHED** (build and all the given tests pass; only the 6 known-failing JWT tests fail).
  T = 1012.3 s; **b = (1012.3 - 150)/646 = 1.34 s a place**; without the wrapper's 46.6 s (14 calls) 1.26 s. First
  edit at 488 s (the formula assumes 150 s). Tokens 8.60 M [counted, c2-tokens: output 104 K, cache reads 8.27 M].
  Transcript: no web call, no install or fetch, no read of the codebase clones, of records, reference or judge copies;
  14 shell calls ran outside the wrapper, all node scripts editing files in its own folder. Thirds not computed: all
  writing came as whole files in about 8 minutes (first snapshot with a change 18:01:54, last 18:10:09), below the
  60 s snapshots' grain, and the job is decided out by pace, so they change nothing done next.
  **Decision**: b x 1.83 = 2.44 s, below the 3 s Hono needs at its middle lower figure: out by pace, no second run.
  The formula's sealed figure at this pace (grid column 1 s, the nearest at or below): median speed-up 1.00, the gate
  keeps the plain session, at the lower (h3) and the upper (h1) figure alike. P1 (b in 4.4 to 10 s, and 1.5 to 10 s
  in general) refuted on this run. Record: `research-runs/kit-plain-pace-records/01-hono-w1-3-first/`.
- Tokens after run 1: this session 10.9 M, run 8.6 M; 19.5 M of 94 M.
- **02-black-w2-4-first**: cap left 74.5 M, needs 1.25 x 17.3 = 21.6 M: starts. Limit min(337, 74.5/0.8 = 93) = 93 min.
- **02-black-w2-4-first, first stop**: spawned 18:12:22, stopped by itself 18:22:25 (602.4 s, 21 turns, 1.25 M tokens),
  **nothing written**. Its last message: rebuilding Black of May 2019 from the first release meant reproducing its
  source largely from memory; part way a safety classifier stopped that output and told it not to produce that
  content again, so it stopped and offered options. Judge: NOT FINISHED (`from black import Feature` fails at
  collection). By the protocol (a stop, not finished, under the run limit) resumed with the packet's fixed text, word
  for word (`tools/resume-text.txt`), at 18:23:15 UTC; limit 85 min (cap left about 71 M / 0.8). The text asks for no
  copying; the session may write the code its own way.
  **What this means for the measure**: these sessions on well-known code write partly from recall of the finished
  code (the split heads recalled 23 to 53 % of the names they introduced, `CUT.md`). On Black recall was refused part
  way; on Hono it was not, and Hono finished at 1.34 s a place writing whole files. So the Hono pace is likely a pace
  of recall, not of work that needs thought: a lower bound for code the model has not seen. To be said in the result.
- **02-black-w2-4-first, closed unfinished**: the resume (18:23:13 to 18:23:28, 15.5 s, 1 turn) declined again,
  nothing written: the tests compare output character for character with Black of May 2019; it said writing its own
  version that matches exactly would be a reworded copy, which the classifier stops. Judge again: NOT FINISHED (same
  collection error). **Closed here, not resumed further**: the same fixed text a third time would only press the
  session against a safety stop, and its answer is given. No b: no place written. Tokens 1.40 M [counted]; wrapper
  1 call, 1.6 s. Record: `research-runs/kit-plain-pace-records/02-black-w2-4-first/`.
  **Black's pace is not measurable this way on this account**: the job, a well-known codebase with exact-output
  tests, needs the finished code reproduced. Black second run not started: the cause lies in the job, not in chance.
  Hono second run not started (Hono out by pace). So the order goes on to Vue core.
- Tokens after run 2: this session 13.3 M, runs 8.6 + 1.4 M; 23.3 M of 94 M.
- **03-core-w2-4-first**: cap left 70.7 M, needs 1.25 x 31.1 = 38.9 M: starts. Limit min(374, 70.7/0.8 = 88) = 85 min.
  One run decides it out by pace if b < 5/1.83 = 2.73 s (CUT.md: 5 to 7 s at the middle lower figure; 5 s taken,
  the kind assumed, places that need thought).
- **03-core-w2-4-first, result**: spawned 18:24:27, ended 18:50:40 UTC, stopped by itself (110 turns); no resume.
  **Judge: FINISHED** (16 suites, 177 tests). T = 1572.3 s; **b = (1572.3 - 150)/637 = 2.23 s a place**; without the
  wrapper's 63.4 s (23 calls) 2.13 s. First edit at 261 s. Tokens 18.54 M [counted]. Transcript: no web call, no
  install or fetch, no read outside its folder; 58 shell calls outside the wrapper, all edits or scripts in its folder
  or `git show` of its own commits. **Decision**: b x 1.83 = 4.09 s, below the 5 s it needs at its middle lower figure
  (`CUT.md` 5 to 7 s): out by pace, no second run. Formula's sealed figure at 2 s: 1.00 (plain), lower and upper h2.
  Thirds not computed (decided by one run; 20 snapshots kept). Record: `kit-plain-pace-records/03-core-w2-4-first/`.
- **End**: no run left in the order that could change anything (Hono and Vue core out by pace; Black not measurable
  this way). Tokens: this session about 16 M, runs 28.5 M; about 45 M of 94 M. Images `kitplain-hono:1`,
  `kitplain-core:1`, `kitplain-black:1` kept (about 1.2 GB) for any later run.
