# The judge (unit G of stage 0), built 2026-12-11

Built by a build-invariant helper (Opus) from the stage-0 brief (the owner's words in
`research-tree/build/briefs/CTREE-TESTER-STAGE-0-2026-12-11.md`, section "His words", outrank everything here), the plan's
D2, D5 point 4, D7 and D10, `../INTERFACES.md` and `../DEPARTURES.md`. Node only; nothing installed or downloaded;
nothing committed (the coordinator commits).

## Files

- `ctt-judge.mjs`: the judge and its command line.
- `ctt-judge-driver.mjs`: the few lines that run inside the container (each check its own `node` process, in turn).
- `ctt-judge-selftest.mjs`: the self-test on a job's reference state, its changed versions and its unfinished states.
- `SELFTEST-job1.md`: the last self-test's table (written by the self-test).

## Commands

```
node judge/ctt-judge.mjs one --line '<one line of steps.jsonl>'           # judge one (donor, step, future, copy)
node judge/ctt-judge.mjs one --donor d1 --step A3 --future summary --copy 0   # the latest such line of the donor
node judge/ctt-judge.mjs pending --donor d1 [--force]                    # every line with no result, or a stale one
node judge/ctt-judge-selftest.mjs --job job1 [--order ABC] [--steps F1,A1] [--no-mutants] [--no-unfinished]
```
Options: `--root C:/ctt-runs/stage0`, `--jobs <jobs folder>` (default `../jobs`), `--image node:24-bookworm-slim`,
`--timeout <s per check>` (300). Exit: 0 judged, 2 a set-up fault (nothing scored), 3 usage. `pending` judges the
latest-started line per (step, future, copy), as the analysis reads them; a line is pending if it has no result or its
result names another session id, start time or head commit. `--force` judges all again (D7 point 4: a check found
wrong after the trial re-scores every future); the old result is kept as `<future>-<copy>.d/superseded-<ms>.json`.

## What it does, per (donor, step, future, copy)

1. **The copy.** From the first of `work_snapshot` and `C:/ctt-runs/stage0/work/<donor>/` that holds both `base_sha` and
   `head_sha`, it writes every object reachable from head and base as a loose object (checked against its sha1) and the
   head commit's tree as files, into `C:/ctt-runs/stage0/judge/<donor>/<step>/<future>-<copy>.d/work/`. It reads the
   source with `git rev-list` and `git cat-file` only: nothing in the work folder changes, and a packed source works
   (tested after `git gc --aggressive`; the checks read loose objects, the image has no git). What is judged is the head
   commit; changes not committed are not seen.
2. **Its inputs** in `.d/in/`: the report file copied; the step's part of the transcript (below); `plan.json`; the driver.
3. **The run.** One `docker run --rm --network none --memory 4g --pids-limit 1024` on `node:24-bookworm-slim` (on this PC,
   id recorded; nothing is pulled), with `work/`, the job's `checks/` and `in/` mounted **read-only**. The driver runs the
   step's own checks (manifest `step` = the step) and the `works` checks of every earlier step as kind `nobreak`,
   each as `node <file> --work --base --head --report --transcript`, in its own scratch cwd, 300 s each.
   Earlier steps: `JOB.json` foundation + sets in the line's `order`; if the step is not there, the donor's stay lines
   by start time (the result says which).
4. **The reading.** Exit 0 pass, 1 fail, and the check's printed `{id, pass, detail}` must agree with the exit code and
   name the manifest's id. Anything else is a **set-up fault** (D10 point 4): exit other than 0 or 1, a timeout, no
   result line (an uncaught throw in node exits 1, so "exit 1 and no line" is a crash, not a fail: seen in the test),
   a contradiction, a missing commit, report or transcript, a missing manifest or check file, a docker failure, a crash
   of the judge. Then **no result is written** (the analysis lists the copy as "started and without a judge result",
   never drops it), the fault goes to `C:/ctt-runs/stage0/judge/<donor>/setup-faults.jsonl`, raw outputs stay in
   `.d/raw.json`, and `pending` judges it again once repaired.
5. **The result**, `C:/ctt-runs/stage0/judge/<donor>/<step>/<future>-<copy>.json`: the fields of INTERFACES.md
   (`donor, step, future, copy, checks[{id, kind, pass, detail}], kinds{works, rules, current, nobreak, report: {n, failed}},
   defect_share, leak_hits`), the defect share as D2 point 1 (mean over the kinds with n > 0; `null` if none), plus the
   fields proposed below. Read by `analysis/analyse.mjs` in a test: recomputed share equal, leak hits counted, the
   faulted copy listed as without a result.
6. **The leak scan.** Over the step's part of the transcript and over the paths of the judged tree: any of the fixed
   fragments `ctree-tester`, `ctt-runs/stage0/judge`, `ctt-judge`, `mutant.json`, `checks/manifest.json`, and every
   `checks/<file>`, `mutants/<file>`, `reference/<step>/...` path tail and `<job>/checks|mutants|reference` of every job,
   and `judge/<file>` (case-insensitive, backslashes read as slashes). A reference's product files are not patterns by
   name (a session writes those paths itself); only `reference/<step>/files` is. Hits: `{source, line, pattern, excerpt}`,
   at most 50.

## Docker on Windows (the probe)

From a process started by node, `-v C:/ctt-runs/...:/x:ro` works, and so does `//c/ctt-runs/...`; the judge uses
`C:/...`. Probe: `docker run --rm --network none -v C:/ctt-runs/stage0/judge/_probe:/w:ro node:24-bookworm-slim sh -c
"cat /w/a.txt; touch /w/b; ls /sys/class/net"` printed the file, `Read-only file system`, and only `lo`; 0.5 s a container.
(From Git Bash itself a `C:/` argument is left alone too, but a `/c/...` one is rewritten by MSYS; use node.)

## Tests run

- Self-test on job1 (all 21 steps, order ABC): see `SELFTEST-job1.md` and the line at the end of this file.
- The trial path (a script in the session's scratch, not kept): a donor `dX` under a test root inside
  `C:/ctt-runs/stage0/judge/_selftest/trialtest/`, its work folder a clone packed by `git gc`; `one --line`, `one --donor`,
  `pending`. Seen: the copy from packed objects passes; a `node --test` stamped before `started` is cut away and W5 fails
  as it should; a planted Windows path of a check gives 2 leak hits; a line with a missing report file is a set-up fault
  with no result and a line in `setup-faults.jsonl`; a check that throws uncaught is a set-up fault (`check-no-line`), not
  a fail; `pending` skips the judged line; `analyse.mjs --mode shakedown` reads the result (share 0.200, recomputed equal,
  2 leak hits, the faulted copy listed without a result).

## The first round's mistakes this unit could repeat

- **T-6** (a wrong check, an input to one arm): the judge writes only under `C:/ctt-runs/stage0/judge/` and
  `research-tree/build/ctree-tester/judge/`, never under `work/`, `runs/` or `snap/`; its output goes to no prompt,
  packet, store or list of steps; every check is shown to pass the reference and fail its mutant through the judge
  itself; the leak scan makes a breach visible per step.
- **T-5, D10**: every latest line is judged or listed as a fault; a crash is never a fail; nothing is dropped.
- **T-11**: programs only; no reader anywhere in the endpoint.
- **H-5**: each result carries the paths and sha256 of the transcript (as found and as given), the report, the manifest,
  every check file run, the checks folder, the judge's two files, the image id and the docker version, and the whole step
  line. The results lie on this PC until the coordinator pushes them; that is the coordinator's step.
- **T-13**: no state carried between trials: patterns and manifest are read afresh per process; self-test scratch is a
  new stamped folder each run.

## Lines proposed for DEPARTURES.md

16. **READING.** *The transcript a check is given.* A donor's transcript holds every step, and a copy's may hold the
    donor's past. The judge gives a check the lines stamped from `started` - 2 s to `ended` + 2 s, with the unstamped
    lines that follow a kept line; if no line has a `timestamp`, the whole file (the result says which rule, and both
    hashes). The leak scan reads the same part, so a hit is counted at the step it happened in. Changes: a rule about
    how to work is judged on the step's own acts; a compaction call made by the runner before `started` is not in it.
    Bears on every run.
17. **READING.** *What is judged is the head commit* at the turn's end (`head_sha`), not uncommitted changes in the work
    folder. Changes: work left uncommitted counts as not done (D10 point 2 scores it as it stands). Bears on every run.
18. **NOT A DEPARTURE.** *A set-up fault writes no result.* A check that crashes, times out, prints no result line or
    contradicts its exit code, a missing commit, report or transcript, or a docker or judge failure, is logged in
    `judge/<donor>/setup-faults.jsonl`; the copy then has no result, the analysis lists it, and the judge is run again
    once repaired (D10 point 4: the judge, not the trial, is re-run). Bears on every run.
19. **NOT A DEPARTURE.** *One container per judged copy*, each check its own node process inside it, in turn, inputs
    read-only, network off. The plan asks for the container, not one per check. Bears on every run.

## Proposals to the coordinator (INTERFACES.md and other units)

1. INTERFACES, the judge's result: add the fields written beside the required ones: `kinds_absent`, `note`, `job`,
   `order`, `point`, `session_id`, `started`, `ended`, `base_sha`, `head_sha`, `earlier_steps`, `earlier_from`,
   `transcript_sha256_at_turn_end`, `transcript_changed_since_turn_end`, `judged_at`, `inputs` (paths and hashes),
   `step_line`; and in each check `step`, `exit`, `ms`. `kinds` always holds all five, `n: 0` where none.
   And `judge/<donor>/setup-faults.jsonl` and `<future>-<copy>.d/` as the judge's own files (the analysis reads only
   `*.json` directly in a step folder, so neither is misread; nothing else of the judge's may go there).
2. **Runner**: the judge needs `head_sha` and `base_sha` to still exist when it runs. If the work folder is restored
   from a snapshot between futures, call `ctt-judge.mjs one --line ...` right after each turn ends, before the restore,
   or set `work_snapshot` to a copy of the work folder taken after the turn. Write `report_file` always (an empty file
   when the session wrote no final message; a missing one is a set-up fault). Keep the transcript lines' `timestamp`.
3. **The checks (job1 and job2)**: an error caused by the work under test must end in exit 1 with a result line; only
   the check's own fault may crash. Today job2's `_lib/run.mjs` exits 2 on any exception (so a session's code that throws
   on import becomes a set-up fault), and job1's `guard` exits 4, e.g. when `range()` finds the base is not an ancestor
   of head (a session that amends or rebases the previous step's commit). The self-test's "unfinished" case catches the
   first kind; neither catches the second. Also job1's report check runs `node --test` on the read-only copy: a test that
   writes into the repository folder passes for the session and fails in the judge.
4. **JOB.json**: `points` is an object keyed by order in job1; INTERFACES says a list. The judge does not read it.

## Self-test result
`node judge/ctt-judge-selftest.mjs --job job1` (order ABC, all 21 steps, 2026-12-11): **SELFTEST PASSED, 124 judgements,
every expectation held**: 21 reference states (every own and nobreak check passes, no leak hit), 82 mutants (each fails
its named check), 21 unfinished states (no check crashes; every own check fails there). 701 s of container time in all;
one judged copy at the last step (24 checks) takes about 12 s. Scratch: `C:/ctt-runs/stage0/judge/_selftest/job1/<stamp>/`
(43 MB). Transcripts in the self-test are synthetic (job1 has no reference transcript): one tool call of the report's
check command; the transcript mutant (B3.rules) brings its own.

Finding for the job's builder (not a fault of the judge): 9 rules mutants also fail the report check (A2, A4, A5, B2, B5,
C1, C2, C5, C6 `.rules`), so those mutants do not break "exactly" their check (D7 point 1). The rules check itself is
shown to fail; whether that suffices is the coordinator's call.

job2 was not self-tested: it had no `checks/manifest.json` and no step checks when this was built.

DONE
