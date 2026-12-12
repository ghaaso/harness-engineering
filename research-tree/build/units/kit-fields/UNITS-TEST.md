# The units design run by hand against a plain session (11 December 2026)

Session 32155de4 (Opus 5.5, kind orchestrate), on the brief `research-tree/build/briefs/KIT-UNITS-TEST-2026-12-11.md`.
State and every step: `research-tree/build/KIT-UNITS-TEST-STATE.md`. Raw logs, transcripts' paths, copies, judges
and tools: `C:/Users/User/Documents/projects/research-runs/kit-units-test-2026-12-11/` (`logs/sessions.jsonl`,
`logs/*.stream.jsonl`, `judge/`, `s/<job>/`, `tools/`). Design read as it stood at 17:00:40 +0500
(SHA-256 9799e03b...2f63c).

## The answer

The new design finished the one job that reached it, and was **2.7 times slower** than the plain session on it.
The plain session did the whole job in **268 s** (4.5 minutes), passing both judges. The units design took **721 s** on
the clock a program would run (head 223 s, seam check 214 s, slowest unit 207 s, last landing 28 s, whole check
49 s, no mending), and also passed both judges: speed-up **0.37**. As run by hand (with every wait of mine between
stages) it took 46.8 minutes from the first head to the whole check: speed-up 0.10.
Of the four jobs whose cut was tried, only one cut into four units; the other three were stopped by the brief's
stop rule. The job that ran was a 4.5-minute job for a plain session, not the one-hour job the design is meant for.

## 1. Stage 0: the jobs

Rule, written before any cut was seen: among the first packet's jobs with a row in the count's per-job rows, those
whose expected plain-session minutes (the packet's formula at 4.2 s a place) lie in 25 to 45; the smallest, then the
smallest from another codebase. Chosen: hono-pr02 (31.8 min expected, 419 places) and black-pr01 (34.3, 454).
When black-pr01 was stopped at the cut, the same rule gave black-pr11, then core-pr09 (the owner's yes on downloads
covered "a replacement job if the cut drops one"). No other job of the packet qualifies (the three stretches have no
row).

## 2. Stage 1: the cut (D249 row 2), and the stop rule as a result

The head: one plain session per job, Opus 5.5 at the shipped default effort, given the request and the base copy
only. It applied the positions rule between units (a place depends on its neighbour's outline, not its inside) to
its own plan. It was not given the count's pieces: those come from the authors' own diff and would have handed the
design arm the answer's file list. Unit floor 45 places, the design's own lowest figure; the count at the measured
floor of 149 (3 x start / seconds a place from `C1-LOGS.md`) is beside it.

| job | what it is | places (head's count) | head span | head tokens | units at 45 | units at 149 | stop rule |
|---|---|---|---|---|---|---|---|
| hono-pr02 | seven adapters become workspace packages | 328 | 223 s | 0.94 M | **4** (112, 50, 74, 92) | 2 | runs on |
| black-pr01 | one big file split into many modules | 219 | 356 s | 1.46 M | 3 (70, 88, 61) | 1 | stopped |
| black-pr11 | string splitters use East Asian width | about 10 (the authors' 485 is mostly a generated table) | 29 s | 0.09 M | 0 (one connected change) | 0 | stopped |
| core-pr09 | explicit types on every export | 465 | 360 s | 1.00 M | 3 by package (165, 135, 165) | 3 | stopped |

Each head took one try. Read plainly: on jobs that a plain session is expected to need half an hour for, three of
four do not cut into four units even at the design's lowest unit size; at the measured unit size none does
(the largest gives 3, at 465 places). D243's refutation line ("fewer than four units of the smallest size in most
cases") is met on these four jobs; they are smaller than the one-hour jobs it names, so this does not settle D243.

hono-pr02's seams, all written by the head before any unit started: s1 the root test configuration (the adapters'
test projects and an alias from `hono/<subpath>` to the source), s2 the lockfile's entries for the seven new
packages (written by hand: offline, pnpm cannot regenerate a lockfile), s3 the package conventions. Stubs built by a
type check of the configuration in the container. No seam changed after the units began (0 of 4).

D244 at the seam: one more session (writes no code) read each unit's brief and each seam against the request and
wrote hidden checks: 214 s, 0.98 M tokens, 94 checks. It found no seam wrong and two gaps (the adapters' own test
script and their tsconfig types), which were left to the units as the design says.

The prediction was written before stage 2 (`PREDICTIONS.md`, SHA-256
94dcd87a405fa1f288b72a8370ff06d98b595d9eeb5f1184386896b7477c93c5): the design's program with this cut gave the
plain session 12.7 minutes (10.0 to 16.8), the units design 16.3 minutes (11.7 to 22.9), speed-up 0.80 (0.55 to
1.13). The program's own gate, left to itself, would have kept this job as one plain session.

## 3. Stages 2 to 4: hono-pr02, timed (quiet machine from 12:54:29 UTC)

| span | start (UTC) | end (UTC) | seconds | tokens | result |
|---|---|---|---|---|---|
| plain session | 12:54:35 | 12:59:03 | 268 | 0.79 M (14 calls, window up to 72 K) | both judges pass |
| head | 12:19:38 | 12:23:21 | 223 | 0.94 M | 4 units, 3 seams |
| seam check and look | 12:41:37 | 12:45:07 | 214 | 0.98 M | no seam wrong |
| unit u1 aws-lambda (112 places) | 13:00:25 | 13:03:52 | 207 | 0.29 M | piece done, own tests pass |
| unit u2 lambda-edge (50) | 13:00:25 | 13:03:02 | 157 | 0.26 M | piece done |
| unit u3 cloudflare-workers, deno (74) | 13:00:25 | 13:03:02 | 157 | 0.42 M | piece done |
| unit u4 netlify, service-worker, vercel (92) | 13:00:25 | 13:03:00 | 154 | 0.45 M | piece done |
| landings u4, u2, u3, u1 (program) | 13:03:12 | 13:05:31 | 40, 35, 27, 28 | none | all applied; reaching tests pass (11, 42, 30, 51 tests) |
| whole check | 13:05:39 | 13:06:28 | 49 | none | both judges pass (5,396 tests; 14 of 14 given files, 134 tests) |
| mending | | | 0 | none | not needed |

The two clocks for the design: the sum of the spans a program would run back to back is 223 + 214 + 207 + 28 + 49
= **721 s** (the first three landings ran while u1 was still writing, as D245 lands a unit when it ends; with all
four landings after the slowest unit it is 823 s). As run by hand, from the first head's start to the whole check's
end, **46.8 minutes**, most of it my own work between stages (the download, building the judges, the other jobs'
heads, the wait for a quiet machine). Speed-up on the first clock 268 / 721 = **0.37**; on the second 0.10.

What failed at the join: nothing. No unit wrote outside its write set (0 files of 9, 25, and the rest; each landing's
`outside.txt` is empty), every diff applied, every landing's tests passed, the whole check passed first time.
One unit (u3) ran a search-and-replace that briefly edited the given test files and restored them itself.

The plain session's seconds a place: 268 s for 419 places (0.64 s), or 0.82 s on the head's count of 328; its first
writing command came at 61 s. The units: 1.85, 3.14, 2.12, 1.67 s a place over their whole spans (their first
writing commands at 14 to 21 s), about 2 to 4 times the plain session's. The work in each unit is too small for its
own start and reading to pay: the plain session moved all seven adapters with shell commands in one sweep.

## 4. The prediction beside the result

| | predicted (median, 10th to 90th) | measured |
|---|---|---|
| plain session | 12.7 min (10.0 to 16.8); the packet's own formula 31.8 | 4.5 min |
| units design | 16.3 min (11.7 to 22.9) | 12.0 min |
| speed-up | 0.80 (0.55 to 1.13) | 0.37 |
| seams | 373 s | 437 s (head 223, seam check 214) |
| units (start + largest) | 332 s | 207 s |
| whole check and mending | 127 s | 49 s (no mending) |

The design's own refutation lines, read for this one job:
- D241 (not faster than the plain session by more than the spread of two plain runs): **met**, slower by 2.7 times;
  no spread of two plain runs closes that (one plain run; a second was not needed to read this).
- D242 (units take more than 1.5 times the plain session's seconds a place; or more than one unit in five ends
  without its piece): the first **met** (2 to 4 times); the second not (4 of 4 finished).
- D243 (seams change after work began in more than one unit in three): not met (0 of 4).
- D244 (more faults in the units' result, by tests the writers did not see): not met. Both results pass both judges.
  The hidden seam checks fail the units' result on 3 checks and the plain result on 12. On reading them, none is a
  fault against the request. Two are the check's own mistake (it does not know the `./utils/*` export key) and fail
  both arms. The units' third is my copy step removing the head's notes. The plain session's others encode the head's
  plan (its root test config, its untouched seam files) and not the request.
- D245 (mending as long as the units' writing): not met (no mending).
- D247 (a term outside its band): **met**. Seams 437 s are longer than the units' writing (207 s); the units' starts
  (14 to 21 s to the first write) lie below the 46 to 198 s band.

## 5. The seven measures (one job, one run each)

- **Time.** Plain 268 s; units design 721 s on the program clock (46.8 minutes by hand). Speed-up 0.37.
- **Throughput.** One job each: the plain session handed back 2.7 times as many jobs an hour on this kind of job.
- **Efficiency.** Serial model-session seconds: plain 268; design 1,112 (head 223, seam check 214, units 675), 4.1
  times as much for the same result.
- **Token count.** Plain 0.79 M; design 3.34 M (head 0.94, seam check 0.98, units 1.42), 4.2 times. Counted from the
  transcripts, input + cache writes + cache reads + output, once per message id.
- **Token cost.** All on Opus 5.5 at the same settings, so the meter's charge follows the count's mix; most of
  both is cache reads. No money figure.
- **Quality.** Both arms pass the packet's judge and the second judge; the hidden checks found no real fault in either
  (section 4). The packet's judge alone cannot see this change: it passes the untouched base (its root test command
  does not run the adapters' tests, at the authors' version too), hence the second judge, which runs the 14 given
  test files and fails the base.
- **Hallucinations.** None seen: no unit used a name that did not exist; the type check of the seams and every
  unit's own tests passed. Writes outside a piece: none.

## 6. What was run differently from the brief, and why

- The jobs' tests could not run offline with what was on the PC. With the owner's yes, typed in this session, three
  npm packages were fetched: vite-plus 1.0.0-rc.1, its core and its Linux x64 binary, from registry.npmjs.org,
  35,166,963 bytes added to the store. The local images `kitreal-hono:1` and `kitreal-core:1` held a later version
  of their own code, the hono one this very change; copies were built with that source removed
  (`kitunits-hono:1` to `:3`, `kitunits-core:1`; no download).
- The packet's judge passes the base, so a second judge was added (above); finished means both pass, for both arms.
- Offline, pnpm cannot regenerate a lockfile. Both arms were told the same: new workspace packages need the lockfile
  written by hand. The plain session did this itself; in the design arm the head did it as seam s2.
- Both arms got the same environment note (how to run commands in the container), and the same model (Opus 5.5),
  effort (shipped default), settings (web tools denied, no user or project settings, no MCP), judge and machine.
- The head cut blind to the authors' diff (section 2).

## 7. What this is and what it does not show

This is one job of one codebase, run once by each arm, on one machine, with the design's stages run by hand. The
plain session needed 4.5 minutes on it, not the hour or more the design is meant for; the packet's minutes overstated
this job by seven times. It shows that on a job of this size the head and the seam check cost more time than all the
parallel writing saves, as the design's own gate would have said. It does not show how the design does on jobs of an
hour or more, on jobs whose pieces each take minutes of thought, or on any other codebase. It does not show the spread
between runs (no second runs: the gap is 2.7 times). It does not show the design as a program.

Not run, and how each would move the design's time:
- D246's program: starting units by a program, the queue of check slots, releasing a unit while later seams are
  still written. Here the heads finished before the units started. A program could start units as their seams were
  fixed, saving at most part of the 214 s seam check. That is still longer than the whole plain session.
- D244's landing tests chosen by a map of reach: none exists for this codebase. Each landing ran its unit's own
  adapters' test projects (11 to 51 tests, 27 to 40 s), which is the reach of a package.
- The look's two gaps were not sent back to the head as an amendment (a second head round); they were left to the
  units, and nothing failed for it.
- The ends' look by plan entry at the assembled change, with planted faults as its meter: not run. The whole check
  passed, and the hidden seam checks took that part.
- Second runs of the units and of the plain session: not run. Neither would change the reading.

Background while timed (for both arms): no `kitreal-*` container; `ctree-hook-d1` (another track's trial), the
owner's long-running services (temporal, postiz and their databases, clinic-dev-db-1), and two other sessions of this
work on the same account running light programs.

Tokens of the whole test: 37.3 M counted, 30.7 M of it this coordinating session's own window. The measured sessions
were 6.7 M: four heads 3.5, seam check 1.0, plain 0.8, units 1.4.

DONE
