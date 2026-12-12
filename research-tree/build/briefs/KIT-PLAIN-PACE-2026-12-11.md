# Timing plain sessions on real large jobs on this PC: the brief (11 December 2026)

Written by session 78b75a38 (Opus), started by the kit's coordinating session, while the split measurement ran. One
session runs from this file, only after the owner's word on the downloads (section 4). His words in section 1
outrank the rest. Nothing in it has been run: the scripts and image recipes it names are written, not tried.

## 1. His words (verbatim)

On this preparation, 11 December 2026, said while the split measurement ran:

> I don't care about seeing it, but I just wanted to keep progressing and work properly, right? Like not just become idle and waste time. That would be a waste.

His ruling of the same day on time, which governs how jobs are chosen and how results are said (quoted from
`research-tree/build/briefs/KIT-CUT-MEASURE-2026-12-11.md`, section 1):

> Hey, also, I just noticed that we are mentioning again and again that 5 hour tasks that we are not no speed up in 5 hour, speed up above 1 hour, etc. etc. Then I'm assuming that the formula we're making has the variable of time in it as well, because we're using time to measure whether how much speed up is going to come. If that is not, if the formula does not have the variable of time in it, by my current understanding of how you're understanding it, you're probably doing it wrong. And I also like to mention that the variable of time being in the formula would be incorrect, because it does not, because the nature, because the reason of whether speed up happens or not cannot depend on time itself. Because if we have a process that will take 1 hour and it is extremely serial, no possible way to speed it up, hypothetically speaking, the time does not matter here, we would get no speed up. So that's what I'm getting at with, I think you're relating two concepts. You're building a relation between two things that in actuality do not have any relation. So that might be one of the reasons why we're not able to achieve our goals and keep getting misdirected.

After the first test by hand (in full in `research-tree/build/KIT-POSITIONS-STATE.md`, the section of about 13:20
UTC), from it: "this was disappointing that you tested it again on a 5 minute job, even though I told you that the
like very small jobs don't matter"; "splitting the code into independent pieces is not a problem anymore ... The
surrounding infrastructure of that work is what is our problem". And, when a step was put to him by its name alone:

> This what you're asking me to start, I'm confused. What is the next step that you're asking me to start? Like you're being vague again.

Read as [mine]: no run on a job a plain session does in minutes; a job's length is never given as the cause of a
speed-up, only as what a gain is worth; anything said to him names what was done in plain words, never a label.

## 2. What is measured, and why now

- **The input**: what a place costs a plain Claude Code session on a long job, b = (T - 150 s) / n_s seconds a place
  (the packet's `PREDICTIONS.md`, "The measures"), and whether b stays level along the run (first third against last
  third). By the formula a large job pays only if two things hold at once: it splits well, and a plain session needs
  enough seconds a place. The split is measured by `research-tree/build/units/kit-cut/CUT.md`. The pace is measured
  on no long job: paces so far run from 0.63 to 10 s a place by kind of job, all on jobs of minutes
  (`research-tree/build/KIT-CURRENT-FACTS.md`, sections 2 and 3).
- **The bar** (`C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/final/cut/PASSLINE.md`; facts file, end of
  4c): a job of 570 to 650 places pays only if at most about 20 to 31 % of its work goes through one hand (12 to 20 %
  for Vue core's slow suite) and a plain session needs at least about 3 to 7 s a place.
- **What it is not**: no test of the formula and no test of the pipeline, which is not built. It seals the formula's
  figure for each timed job (the split brief, section 7, step 2), so that the later run by hand is held to it.
- The way of timing is the first packet's (`research-tree/build/units/formula-paper/c2-packet/`: `PROTOCOL.md`,
  `LOGGING.md`, `PREDICTIONS.md`, `JOBS.md`, the job folders) and the paper plan's stage C2
  (`research-tree/build/FORMULA-PAPER-PLAN.md`, sections 2c, 3, 5, 6), adapted to this PC in section 5. Each change
  from the packet is listed there with its reason.

## 3. Which jobs, how many runs, in what order

- **Jobs**: of `hono-w1-3` (646 places), `core-w2-4` (637), `black-w2-4` (573), those `CUT.md` gives as **open**. A job
  it gives as **out** is not timed: no pace up to the highest measured would let it pay, so its pace changes nothing
  done next. If all three are out, nothing runs: write that and stop (no tokens spent). Start only after `CUT.md`
  ends with `DONE` and its run has finished (one run at a time on a quiet machine; its heads are timed too).
- **Two runs a job, and why** [from the record]: two plain runs of one job have differed 1.83 times in b
  (`FORMULA-PAPER-PLAN.md`, section 1), and the pace a job needs sits within that factor of the paces measured (3
  against 5 s for Hono at 20 against 31 % through one hand; 5 to 7 s for Vue core): one run can land on either side
  of the line by chance. Two runs give a middle and a spread; the spread on a long job is itself the input the paper
  plan stops on (its section 6) and is measured on no long job, so it decides how many runs every later comparison
  needs.
- **One run only, when the first decides the job by pace** (his ruling: no test where minutes settle it): if the
  first run's b times 1.83 is still below the least pace the job needs at its middle lower figure (`CUT.md`, point 7),
  no second run can make it pay: the job is out by pace; stop that job.
- **A third run** only when the two runs lie on both sides of the least pace the job needs at its middle lower figure
  (then the middle of three decides), and the two are within a factor 1.8.
- **Stop** (the packet's `PROTOCOL.md` section 8, kept): when two runs of one job differ in b by more than 1.8, stop
  the timing, keep everything, run nothing more, and report: the plain session's pace on a long job is not a stable
  input. Also at the token cap (section 8).
- **Order** (the packet's, open jobs only): first run of `hono-w1-3`, first of `core-w2-4`, second of `hono-w1-3`,
  first of `black-w2-4`, second of `core-w2-4`, second of `black-w2-4`; third runs, if any, last.
- **Run limit** (each job's `JOB.md`: 150 + 35 s a place): `hono-w1-3` 22,760 s (6.3 h), `core-w2-4` 22,445 s,
  `black-w2-4` 20,205 s. At the limit the run is stopped and recorded unfinished.

## 4. Set-up, once (after his word on the downloads)

The ask is in `research-tree/build/units/kit-plain/DOWNLOADS.md` (its last section): about 221 MB for the three jobs,
50 to 98 MB a job, only for the open ones. Ask it with `approve:` and fetch nothing before a yes in this session (a
yes relayed through another session was refused by the permission check once: `KIT-UNITS-TEST-STATE.md`). Keep a
running total (name, version, source, bytes) in the state file.

1. Copy `research-tree/build/units/kit-plain/tools/*` and the split run's `session-settings.json`
   (`research-runs/kit-cut-2026-12-11/tools/`) to `C:/Users/User/Documents/projects/research-runs/kit-plain-pace/tools/`.
2. For each open job: `sh tools/make-context.sh <job> <runs>/images/<job>`, then
   `docker build -t kitplain-<short>:1 <runs>/images/<job>` (the one step with the network on; the recipes pin each
   base image by digest), then delete the context (it holds the end commit's manifests). The Black image runs
   `pip check`; if `yarl`'s source build stops for want of a compiler, name `gcc` with its size and ask before adding it.
3. `sh tools/reference.sh <job>`: the end commit's own tests in its image, network off; writes
   `units/kit-plain/jobs/<job>/known-failing.txt`. **The one targeted check**: it must give a result file. If it does
   not, the image is wrong; fix the image, not the job.
4. `node tools/predict-pace.mjs <open jobs>` (section 6), then hash.
5. Read the meter (section 8).

## 5. One run, step by step (the packet's protocol adapted to this PC)

| the packet says | here | why |
|---|---|---|
| a machine of hers, isolated by container, VM or user | this PC; the session runs on Windows; every install, build and test of the job runs in the job's own container with the network off, through `tools/linux.sh` | the same way as the only plain session timed on this PC (the test by hand, 268 s on Hono), so the paces compare; the network stays off for the job |
| `claude --model ... "$(cat request)"`, interactive | `node tools/run-session-resume.mjs <label> <run folder> <request file> <minutes>`: the split heads' runner with the request on standard input | a 42 KB request did not start on the command line today (`ENAMETOOLONG`, `KIT-CUT-STATE.md`); same binary, model, effort and settings as the heads and the test by hand |
| one fixed message when it stops unfinished | the same text, given by resuming the session: `node tools/run-session-resume.mjs <label>-r<k> <run folder> <file holding the text> <minutes> <session id>` | print mode ends at each stop; resuming keeps its window |
| `CLAUDE_CONFIG_DIR` empty, web tools denied | the runner's settings (web tools denied, no user settings, no MCP); afterwards each transcript is searched for web calls and for installs or fetches run outside the wrapper | the runner as measured; a run that fetched is reported as such |
| `prepare.sh` installs with the network on | `tools/prepare.sh <job> <run name>`: the packet's `prepare.sh` from the local clone, no install, the clone beside the run folder removed; the request is `REQUEST.md` word for word, the known-failing tests, then the job's `env-note.md` | the packages are in the image; the session must not find the authors' history next to its folder |
| `judge.sh` installs the session's lockfile | `tools/judge.sh <job> <run folder>`: the given tests at their end versions, the job's tests in its image with the end commit's packages, network off; judge copies outside the work folder | no network to install; the tests that judge are the authors' |

The run:

1. Machine quiet: no other run of this work, no container but this run's (`docker ps`), the split measurement done.
   Write in the run sheet what else runs (count of `claude.exe` processes, containers) at start and end.
2. `sh tools/prepare.sh <job> <NN>-<job>-<first|second|third>`.
3. Snapshots: `sh <packet>/tools/c2-snap.sh <run folder> <runs>/snap/<run name>` in the background.
4. Ask for the keep-awake hold (the app's keep-awake request), then start the runner as a tracked background task of
   this session, timeout = the smaller of the time left to the run limit and the cap's time (section 8). Note the UTC
   time. Do not poll; wait for the task's notice.
5. At each stop: `sh tools/judge.sh <job> <run folder>`. FINISHED: the run ends. NOT FINISHED and under the run limit:
   resume with exactly the packet's text:
   "Not finished yet: the test command still fails apart from the known-failing tests. Carry on until it passes; do not ask, decide for yourself."
   The time from a stop to the resume is a wait and is taken out of T.
6. After the run: `touch <snap log>/STOP`; `node <packet>/tools/c2-tokens.mjs <the run's transcript folder>`; the run
   sheet (packet `LOGGING.md` template, plus: the runner's `sessions.jsonl` lines, the wrapper log's call count and
   summed seconds, each stop and resume); copy the record into `<runs>/records/<run name>/`. Before the next run.

T = the sum of the runner's wall times over the run's calls (the waits fall out by themselves). b = (T - 150)/n_s with
n_s from `JOB.md`. The time to the first edit is reported beside the assumed 150 s. The wrapper's own seconds (a copy
of the folder and a container start a call; a copy measured at 0.6 to 1.7 s, `KIT-CURRENT-FACTS.md` 3b) are reported
beside b and b without them, not subtracted from T. Thirds as the packet defines them, from the snapshots, with the
places counted by the count's programs.

## 6. The predictions, sealed before run 1

- **The packet's**, already sealed: `c2-packet/PREDICTIONS.md`, SHA-256
  `14676fed2adb907275682e53de3b68c6a24916764b3ca5637c4c10b7635dcf87` (checked 11 December; commit 30425c33). For these
  jobs: P1 b inside its kind's band (Hono and Vue core, places that need thought: 4.4 to 10 s, 50 to 110 and 49 to 109
  minutes; Black, linked places: 2.3 to 7.6 s, 24 to 75 minutes); P2 two runs within 1.8; P3 last third within 1.5 of
  the first. Check the hash again before run 1.
- **Added for each open job**, computed by `tools/predict-pace.mjs` before run 1 and hashed into the state file:
  (a) the least pace at which the job pays, from each of its three plans at the lower and the upper figure (the
  heaviest chain), by kind, from `CUT.md`'s plans and the carried formula unchanged; (b) the formula's speed-up at
  each pace of the grid 0.63 to 14 s at those figures. Read against the measured b: the plan whose lower figure is the
  middle of three, and the one whose upper figure is. Nothing is refitted after b is seen.
- Written into the added file in words before run 1, for each job: "pays at this split if b is at least X s; at the
  measured b the formula's figure is read from row Y".

## 7. The result

`research-tree/build/units/kit-plain/PACE.md`, last line `DONE`. For each job: each run's T, b, finished or not, the
judge's result, tokens, b by thirds, the wrapper's seconds; the middle and spread of b; against the least pace it
needs at the middle lower and middle upper figure: **pays on both / pays on the lower only / does not pay at this
pace**; the formula's sealed figure at the measured b; P1 to P3 held or refuted. Then plainly:

- **What this is**: one PC, one account, one model, two runs a job at most three, three stretches of development
  (171 to 516 commits each, handed over as one request of commit messages, tests given), well-known codebases in two
  languages, so the model has likely seen the finished code.
- **What it cannot show**: it does not test the formula or the pipeline (nothing built); a pace on stretches of
  development is not a pace on a single long task that needs thought, of which none is on this PC; the session sees
  the names of the end commit's packages in its container (as in the test by hand); the runner's settings are the
  measured runner's, not an empty configuration; the time of a run is never the cause of a speed-up, only what a gain
  is worth.
- A hand-over note in the shared notes folder; the facts file belongs to the coordinating session: send it the
  figures, do not edit it.

## 8. The token cap, computed

**Basis.** A plain hour counted 18 to 48 M tokens (`FORMULA-PAPER-PLAN.md`, stage C2: the kit v3 test's plain
sessions, 29.9 M over 102.3 minutes and 9.2 M in 11.4 minutes); the one plain session measured past an hour on this
account counted 39.7 M in 98 minutes, 24.3 M an hour (`KIT-CURRENT-FACTS.md` 4b; `CTREE-TESTER-RESIZE-STATE.md`). The
middle rate is that one, 0.405 M a minute; the band 0.3 to 0.8. Minutes from P1's kind bands (T = 150 + b n_s).

| job | minutes, band (middle) | tokens a run: low / middle / high (M) | two runs, middle (M) | if fast: first run decides the job out (M) |
|---|---|---|---|---|
| `hono-w1-3` | 50 to 110 (78 at 7 s) | 15.0 / 31.5 / 88.1 | 63.0 | b below 1.64 s (3 s needed / 1.83): at most 20 min, 6 to 16, about 8 |
| `core-w2-4` | 49 to 109 (77 at 7 s) | 14.8 / 31.1 / 86.9 | 62.2 | b below 2.73 s (5 s / 1.83): at most 31 min, 9 to 25, about 13 |
| `black-w2-4` | 24 to 75 (43 at 4.2 s) | 7.3 / 17.3 / 60.1 | 34.6 | b below 2.17 s (3.98 s / 1.83): at most 23 min, 7 to 19, about 9 |

The "needed" paces in the last column are the pass line's lowest (the most favourable split); with `CUT.md`'s figures
they are higher, and so is the fast threshold: compute it again once `CUT.md` is in.

- **Expected**: six runs at the middle, 159.8 M; this session's own window about 12 M [estimate: the split's
  coordinator was given 22 M for nine heads and new programs; here six runs and the scripts written]; **172 M**.
- **Cap: 215 M** (the expected sum times 1.25, the split brief's rule), for this session, its runs and any helper. If
  fewer jobs are open, the cap is that job's two runs at the middle plus 12 M, times 1.25: Hono alone 94 M, Vue core
  93 M, Black 58 M; two of them the sum less 15 M.
- **Run by run**: a run starts only if the cap left is at least 1.25 times its middle figure in the table (else ask
  with `cap:` before it starts, so that no run is cut by the cap); the runner's timeout is the smaller of the run
  limit left and (cap left) / 0.8 M a minute, which guards the cap if a run runs at the high rate. At the cap: stop,
  write what is done, ask with `cap:`.
- **The meter**: 215 M is about 13 to 20 points of the weekly all-models meter (32.4 M moved it 2 to 3 points:
  `KIT-CURRENT-FACTS.md` 3b; the weights of the kinds of token not told apart). On the evening of 11 December it stood
  at 67 to 68 %, the reset 17 December 06:00 UTC, and the split measurement's own cap is 78 M. Read it before every
  run: a run starts only if its high figure fits in what is left of the week after the owner's own use, taken as his
  use per day so far this week times the days to the reset; otherwise it waits for the reset. Say so; never wait
  silently.
- **Machine time**: six runs of about 43 to 78 minutes at the middle, plus judges and resumes: about 6 to 9 hours,
  at most about 36 hours if every run reached its run limit.

## 9. Limits

- Kind orchestrate, model Opus, effort high; the runs are plain sessions on Opus 5.5 (`claude-opus-5-5`) at the
  shipped default effort, as the heads and the test by hand. Helpers by the tier routes, each with its limit line;
  read `harness-kit/ORCHESTRATION.md` before the first. Count tokens from the transcripts after every run.
- No download before his yes in this session; nothing from a download run outside a container; tests and judges
  with the network off. No project name, path, identifier or code in any outside request.
- Shared checkout: touch only `units/kit-plain/`, this brief's state file `research-tree/build/KIT-PLAIN-PACE-STATE.md`
  (first lines `Session <8 characters>` and `Cap 215 M tokens`, kept current after each run) and the run folder;
  commit nothing; never stash, reset or switch branches. Shell calls under 240 s; long ones in the background.
- Design questions are not put to the owner. Where this brief does not say how a step is done, take the plainest way
  that keeps to the packet and write down what you chose and why.
- Your last message is for the owner: at most six short lines, at most three numbers, plain words, each thing named
  by what it is: for each job how many seconds a place a plain session took and whether that is enough for the job
  to pay at its split; how far two runs of one job differed; what it cost; what is still not known.
