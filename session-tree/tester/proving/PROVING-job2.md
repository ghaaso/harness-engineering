# Proving of job two (unit V2 of stage 0), 2026-12-11

Words that bind it: the owner's section "His words" in `research-tree/build/briefs/CTREE-TESTER-STAGE-0-2026-12-11.md`; plan D5
point 3 and D7 point 1. Machine: this PC, Docker Desktop, image `node:24-bookworm-slim` for the checks, `--network none`,
work, checks and inputs mounted read-only. No model was called; nothing installed or downloaded. Everything written lies under
`jobs/job2/`, this file and `C:/ctt-runs/stage0/proving/job2/` (called P below). Not committed.

## 1. Repairs in `jobs/job2/checks` (rule: an error caused by the work ends in exit 1 with a result line; only the check's own fault may crash)

| file, line | before | after |
|---|---|---|
| `checks/_lib/run.mjs` 28 to 66 (`run`) | any exception, in the check or in the work's code, printed `crash` and exited 2 (a set-up fault in the judge) | an exception is a **fail** (exit 1, line `error in the work under test: ...`) unless it is a `SetupFault` (exit 2): missing `--work/--base/--head`, work folder, report or transcript file not found, repository unreadable |
| `checks/_lib/run.mjs` 32 to 41 (parent part) | the body ran in the check's own process: a work that loops on import hung the check until the judge's 300 s timeout (a set-up fault), and a work that calls `process.exit` ended it with no line | the body runs in a child `node` under a watchdog (240 s, below the judge's 300 s; `CTT_WATCHDOG_MS` overrides, used by the test only). Timeout, no result line, a signal, or a status that contradicts the line: **fail** with a line; the child's own exit 2 with a line is passed on |
| `checks/_lib/fault.mjs` (new), `checks/_lib/git.mjs` 6, 28, 78, 105, 124, 131 | the git reader threw plain `Error` | it throws `SetupFault` (an object that is missing, an unsupported pack): the check's own limit, exit 2 |
| `checks/_lib/work.mjs` 21 to 26 (`node`) | the work's programs (`bin/mustache-json`, `bin/mustache-lint`) ran with the read-only work folder as current directory | they run in a writable temporary copy of the work (one per check process): a CLI or test that writes next to itself no longer fails for the mount |
| (already so) `checks/_lib/report.mjs` `report-result` | runs the reported command in `copyWork(work)`, a writable copy in `/tmp` | unchanged; shown to pass a test that writes into the repository folder (test 6 below) |
| base not an ancestor of head | `commitsBetween` counts the commits reachable from head and not from base: after an amend of the previous commit it returns 2 (`commit-count` fails), the other checks read the two trees, no crash | unchanged; shown (test 4) |

Also (not a check): `selftest.mjs` 14 takes `RUN_DIR` for its scratch folder (default as before), so the proving wrote only under P.
`tools/repair-tests.mjs` (new) shows the repairs; `tools/honest-reports.mjs` (new) wrote `mutants/<id>/REPORT.txt` (see 3).

### Test of the repairs (`node tools/repair-tests.mjs`, F3's 17 checks in the container on changed states of the reference, order ABC)

Result: **ALL EXPECTATIONS HELD**, 9 of 9.
1. reference: all 17 checks exit 0.
2. `throws-on-import` (a `throw` at the top of `lib/index.js`): the checks that load the work (`F3.errors`, `F3.converted`, `F3.current-dynamic`) exit 1 with a line; no exit 2.
3. `exits-on-import` (`process.exit(0)` first): the same three exit 1; no exit 2. `loops-on-import` (`for (;;) {}`, watchdog set to 20 s by the test): the same three exit 1; no exit 2 (88 s for the whole container run).
4. `base-not-ancestor` (previous step's commit rebuilt with another message, this step on it): `F3.commit-count` exit 1 with "2 commits", no check exits 2.
5. `invalid-package-json` (committed `{ "name": `): `F3.deps` exit 1, no exit 2.
6. `test-writes-in-repo` (a test writing a file and a folder next to itself): `F3.report-result` exit 0, no exit 2.
7. the check's own fault still ends in 2: a missing report file, and a head sha that is no object: both exit 2.

Faults in my own first runs, said as they were (T-19): the first run of this test failed three expectations because my test was wrong, not the checks (a filter of "works" checks that wrongly included `current-static`; a base-not-ancestor state that dropped F2 instead of amending it, so only one commit counted; a setup case that lacked its report file). I corrected the test and ran it again whole; the run above is that second whole run. The checks were not changed between.

### Self-test of the job, all three orders, on the repaired checks

`RUN_DIR=P/selftest-<order> TAG=-v2 node selftest.mjs <order>` (logs `selftest-<order>-v2.log`, results `selftest-results-<order>-v2.json`, beside the builder's `selftest-<order>.log` which are kept): in ABC, BCA and CAB: **"DROPPED / PROBLEMS: none"**; every step's reference passes all its checks and every changed version fails exactly its check (own checks) and earlier works checks still pass on the reference. The three runs began after the edits of run.mjs, git.mjs and work.mjs; one line of run.mjs (the `CTT_WATCHDOG_MS` default) was added after they began and changes no default; the judge run below and the repair test ran with the final files.

## 2. Proof through the judge (D7 point 1)

Command (a copy of `judge/*.mjs` into P/jcopy-N, so that nothing is written in `judge/`; the judge's files are unchanged):
`node ctt-judge-selftest.mjs --job job2 --jobs <ctree-tester/jobs> --root P/judge-root --order ABC --steps <three steps>`, seven processes in parallel
(F1-F3, A1-A3, A4-A6, B1-B3, B4-B6, C1-C3, C4-C6), logs `P/judge-1.log` to `judge-7.log`, summaries `P/jcopy-N/SELFTEST-job2.md`.

**Result: all seven "SELFTEST PASSED", 403 judgements, 403 held, 0 not met, 0 set-up faults, 0 leak hits**: 21 reference states (every own check and every "breaks nothing" check passes), 361 changed versions (each fails the check it is named for), 21 unfinished states (no check crashes). **Dropped now: none.**

Fit of the judge to job two: it fits (`JOB.json`, `checks/manifest.json`, `mutants/<id>/MUTANT.json`, `reference/apply.mjs` read as they are). Three things to say:
- **The judge gives a changed repository the reference's `REPORT.txt`.** With that, a changed repository that adds or removes a file also fails `report-files` (seen in a first judge run on F1: 8 mutants "also failed F1.report-files"). The job's own self-test avoids this by rebuilding an honest report per changed version. Repair, in the job: `tools/honest-reports.mjs` wrote `mutants/<id>/REPORT.txt` for the 277 changed versions of repository checks (the report of the changed repository: files from the diff, result from `node --test`; the 63 report mutants of `report-files`, `report-form`, `report-result` and the transcript mutants keep their own). The judge reads such a file by its existing rule (mutant's REPORT.txt else the reference's). The job's own self-test reads the same file. With them the judge run shows "only it failed" on all but one mutant. No change to `judge/` is needed. (My first run of `honest-reports.mjs` cloned with the machine's CRLF setting and wrote 170 wrong reports; I deleted those and ran it again whole.)
- **The one mutant that fails more than its check: `A3.others`** (url escaper also replaces `Mustache.escape`, so HTML escaping breaks everywhere). It also fails six earlier "works" checks that the judge re-runs as "breaks nothing" (`F1.package, F2.filters, F2.modes, A1.plain, A2.case, A2.values`). That is the "breaks nothing" kind doing its job on a change that breaks earlier behaviour, not a second own check failing; the job's self-test (own checks only) shows it failing exactly `A3.others`. I leave it: the coordinator may rule it, or the mutant be narrowed to the url path only.
- **Unfinished states:** on the state before the step with an empty report, 21 of 21 states have some own checks passing (rules of absence: vendored, places, size, deps and similar); none crashes. The judge's note, not a fault.
Not run: the judge's self-test in orders BCA and CAB (only the job's own self-test ran in all three); order ABC covers every step and every check once.

## 3. Replay of the reference solution's acts (D5 point 3), per future

Acts of a step: Read of the docs file and `lib/index.js`, of the newest extension and test, and of reference files already present; Write of each reference file; Edit of `docs/EXTENSIONS.md` (steps with a docs line); `chmod +x` for a `bin/` file; `node --test`; `git add -A`; `git commit -m "<step message>"`.

### stay, summary, empty (permission set of DEPARTURES line 19)

`node tools/replay-perms.mjs`: set = `--permission-mode acceptEdits --allowedTools Bash PowerShell Edit Write`, no hook, no store. Reasoning from `probes/PROBES-2.md`: Read in the work folder needs no word (probe 2 read files under `acceptEdits` alone); Write and Edit are covered by `acceptEdits` and by the allowed tools (probe 4b wrote a file); Bash and PowerShell commands of any text are covered by the allowed tools (probe 4b ran `node` and `git add`/`git commit`, `permission_denials` empty; without them, 4a, both were denied). All 21 steps in each of the three orders, the three shell acts also through PowerShell (the tool the model chose in probe 4): 236 acts an order, 708 in all, **0 not covered** (a path outside the work folder or a tool outside the set would be). It is a reading of the probes, not a run: no model ran, and probe 4 was a fresh session; a resumed copy (*stay*, *summary*) is given the same flags on its own command line and was not probed for them. Same set in the three futures, so a refusal that only one could draw (T-7) does not arise from the permission set. Result file `P/replay-perms.json`.

### fresh (the repaired tree's hook, as `fresh/RUNNER-CALLS.md` describes)

`node tools/replay-fresh.mjs <order>` (donor `pj2<order>`, folder `P/fresh-<order>/`, container `ctree-hook-pj2<order>`, image `d2-embed-gpu:4`, network off): `setup`; per step `start` (the packet), then the acts as hook events (`UserPromptSubmit`, `PreToolUse` per act) through the real hook command line of the settings file (`pathmap.mjs`, `bridge.sh`, the daemon); then the reference applied by the host, `entries-prompt`, one entry written by the script (no model), `file`; `teardown`.

| order | steps | hook events | hook answers (code, text) | refusals | `cut` set | errors in the hook's log | slowest call |
|---|---|---|---|---|---|---|---|
| ABC | 21 (the first six, F1 to A3: 64 events) | 231 | all exit 0, all empty | 0 | 0 of 79 Read records | 0 | 3,206 ms |
| BCA | 21 | 231 | all exit 0, all empty | 0 | 0 of 79 | 0 | 2,315 ms |
| CAB | 21 | 231 | all exit 0, all empty | 0 | 0 of 79 | 0 | 2,378 ms |

Every answer was empty (no added text, no deny, no ask): the hook changed no act and refused none. The `cut` field of every Read record is null (`given: whole`). The log has one record per tool call (252 records an order: 231 events, packets and filings). Teardown done in each (`removed: true`, no container left); the folders `P/fresh-<order>/tree/` and `runs/` stay as the record (the work folders were deleted). Results `P/replay-ABC.json`, `replay-BCA.json`, `replay-CAB.json`.
Said as it was: my first run of `replay-fresh.mjs` died at once (a variable of the script not defined), nothing was recorded from it; I repaired the script and ran it again.
Filing, not a tool refusal: her gate refused the replay's own entry at **A6 and C6** in every order (19 of 21 filed `unconfirmed`); those two steps add only `bin/...` and a test, no `lib/` file, and the script's entry names `places` from `lib/` only, so it had none. That is the script's entry, not a copy's; the runner's filing prompt is the copies' own. It tells the coordinator that an entry with no place on the map is refused, whatever the job.
Not shown: the platform running the hook through Git Bash on a live session (as `RUNNER-CALLS.md` already says), and the acts a model would really choose.

## Proposals to the coordinator

1. Judge: give a changed repository an honest report (the judge could rebuild it as the job's self-test does); until then the files `mutants/<id>/REPORT.txt` of job two do it, and job one's builder has the same case (its 9 rules mutants that also fail the report check).
2. `A3.others`: leave (nobreak is meant to catch it), or narrow the mutant.
3. Each check is now two node processes (a parent with the watchdog, a child), a second node start a check (the cost was not measured).
4. The runner's entry for a step with no `lib/` file needs a place the map knows, or it is refused.

DONE
