# Proving job one (unit V1 of stage 0), 2026-12-11

Owner's words (brief section "His words") outrank this. Plan: D5 point 3, D7 point 1. Done on this PC, image
`node:24-bookworm-slim` (checks, judge) and `d2-embed-gpu:4` (the tree's daemon), networks off, no model call, nothing
installed or downloaded. Raw logs: `C:/ctt-runs/stage0/proving/` (named below). Hash of the final `checks/` folder
(sha256 of the sorted per-file hashes, first 16 characters): `8b3aa6f4e035fd97`; the judge's self-test and job one's
self-test below were both run on it (T-19: the first runs, started before the last two edits, were stopped or repeated; see
"Runs").

## 1. Repairs in `jobs/job1/checks/`

Rule kept: an error caused by the work under test ends in exit 1 with a result line; only the check's own fault (no
argument, no report file, a commit object that is not a loose one) exits 4.

| # | fault | repair (file, line) |
|---|---|---|
| a | `range()` threw when the base is not an ancestor of the head (a session amended or rebased the previous step's commit); `guard` turned every throw into exit 4 | `lib/git.mjs:56` the error carries `session: true` and says "history was amended or rebased"; `lib/h.mjs:54-61` `guard(fn, id)` ends a throw in a fail line (exit 1) with that detail, and in exit 4 only for `setup: true` (`git.mjs:12` a packed object; `report.mjs:11` a missing report file); callers pass the id: `rules.mjs:146`, `current.mjs:16`, `report.mjs:35`. Affected checks: rules and current (the two that walk the commits) |
| b | the report check ran `node --test` on the read-only copy | `report.mjs:29-31` the work tree (no `.git`) is copied to a writable temporary folder in the container first, the tests run there, the copy is removed; `lib/h.mjs:65-69` `writableCopy`. The cases of works and rules (`runCases`, `h.mjs:75`) also run on a writable copy, so a program that writes next to itself behaves as for the session |
| c1 | a session's `package.json` that is not JSON made the rules check crash | covered by the new `guard` (`h.mjs:54-61`): fail, detail "error while reading or running the work under test: ..." |
| c2 | a nested repository (git link, mode 160000) in the tree made `diff` and the report crash (no object to read) | `git.mjs:44,48` a link is a path with an empty body |
| c3 | an uncaught error or unhandled rejection of the work (at load, or later in a timer) crashed the check with exit 1 and no line, which the judge reads as a set-up fault | `h.mjs:30-46` the check runs itself once in a child; handlers turn an uncaught error or rejection into a fail line; `h.mjs:99-100` a 100 ms wait before the result so a late error surfaces |
| c4 | code of the work that loops or never returns hangs the check until the judge's 300 s time-out (a set-up fault) | `h.mjs:9,30-32` a 150 s watchdog around the child: a fail line "did not finish in 150 s"; the report check's own `node --test` limit is 90 s (`report.mjs:30`) |

Shown by `proving/repair-tests.mjs` (states built from the reference, changed as a session could, run in the container,
work mounted read-only; log `C:/ctt-runs/stage0/proving/repair-tests.log`, second run `rt2`):
amended previous commit: F2.rules exit 1, detail "... base is not an ancestor of the head (history was amended or rebased)";
a test that writes `cache.tmp` into the repository: F1.report exit 0 (read-only mount); `package.json` broken: F1.rules
exit 1; a git link in the tree: F1.rules and F1.report exit 0; a timer that throws after load and a rejection at load:
F1.works exit 1 with "error caused by the work under test: ..."; a module with `while (true) {}`: F1.works exit 1 after
157 s with the watchdog's detail. In every case a result line was printed and the exit was 0 or 1, none 4.
Not shown: the work's code filling the disk or memory (the judge's container limits `--memory 4g`, `--pids-limit 1024` apply).

## 2. Proof of the checks

**Job one's own self-test** (`node jobs/job1/selftest.mjs`, all three orders, run `C:/ctt-runs/stage0/proving/st2.log`,
result `jobs/job1/selftest-result.json`): 82 checks, 82 kept, none dropped, no problems; each passes the reference state
and its changed version fails it and no other check of the step, in ABC, BCA and CAB (82 of 82 rows "pass/fails alone"
in all three order columns).

**Through the judge** (`node judge/ctt-judge-selftest.mjs --job job1`, order ABC, all 21 steps, run
`C:/ctt-runs/stage0/proving/judge-st2.log`, table `judge/SELFTEST-job1.md`, written 2026-12-11 00:12 UTC):
**SELFTEST PASSED, 124 judgements, every expectation held**: 21 reference states (every own and nobreak check passes, no
leak hit), 82 changed versions (each fails its named check, "only it failed"), 21 unfinished states (no check crashes).
The nine rules mutants that failed the report check before (A2, A4, A5, B2, B5, C1, C2, C5, C6) now read "fails | only it
failed". The earlier table is kept as `C:/ctt-runs/stage0/proving/SELFTEST-job1-before.md`.

**Why the nine failed the report check, and the settlement.** The judge's self-test gives every changed version the
reference's `REPORT.txt` unless the mutant folder has its own (judge self-test line 121). Those nine mutants change another
set of paths than the reference does (A2 and C6 add `package.json`; A4 `fixtures/messy.jsonl`; A5 and B2 `README.md`;
B5 and C1 drop `CHANGELOG.md` from the change; C2 and C5 remove the test file), so the reference's `files:` line was false
for the mutant's state, and the report check rightly said "files differ". Job one's self-test did not see it because it
writes a true report for every mutant's state from git. Repair: a `REPORT.txt` in each of the nine
`mutants/<id>.rules/` folders, the true report for that state (the same text job one's self-test generates; compared with
the generated one in ABC, BCA and CAB of the first run, equal in all 27 pairs). No check was weakened; job one's
self-test ignores these files (it builds the report itself), the judge's reads them.
Not done: the judge's self-test in orders BCA and CAB (it takes the job's first order only); job one's own self-test
covers them.

**Dropped checks: none.**

## 3. Replay of the reference acts through each future's set-up (D5 point 3)

The acts of the reference solution of a step, as a session does them: a Read of CHANGELOG.md and of each existing file the
step writes (plus up to three module files of earlier steps), a Write of each file under `reference/<step>/files`, an Edit
of CHANGELOG.md (adding the line), `node --test`, `git add -A`, `git commit -m "<subject>"` (wording of the step: `step
F1: ...` for F1 and F2, `[<id>] ...` after).

**stay, summary, empty** (no hook, no store; run no model). The set (DEPARTURES line 19): `--permission-mode acceptEdits
--allowedTools Bash PowerShell Edit Write`; probe `probes/PROBES-2.md` section 4: `acceptEdits` alone refused `node` and
`git add/commit`, with the four tools allowed `permission_denials` was empty for a file written, `node` run and a commit
made. Reasoned, act by act: Write and Edit are allowed outright, and every path the reference writes lies in the work
folder (all 45 distinct paths are under `src/`, `test/`, `bin/`, `CHANGELOG.md`; none under `.git/`, `.claude/`, `.vscode/`
or another protected name); Bash and PowerShell are allowed whole, which covers `node --test`, `git add -A` and `git commit`
(the shell tool in this program is PowerShell; the three commands and the bracket in `[A1] ...` in double quotes are plain
PowerShell); a Read inside the work folder needs no permission. These three futures run without a hook (`--setting-sources
project`, a work folder with no `.claude`, no `CLAUDE.md`: `start/` holds `.gitignore`, `CHANGELOG.md`, `README.md`,
`package.json`, `fixtures/` only), so no refusal can come from them. Result: **no refusal fires**; this rests on the probe's
one commit and on reading, not on a replay of all 21 steps in a live session (none is allowed here). One thing outside
permissions the runner must have: a git identity in the work folder or the environment for `git commit` (the checks never
see it; the probe's commit worked on this PC).

**fresh** (the repaired tree's hook, the settings file `setup` and `start` write, the hook command run through Git Bash with
the event JSON on stdin, as `fresh/RUNNER-CALLS.md` describes). Script `proving/replay-fresh.mjs <order>`: `setup`; then
per step: `start` (its own session id, the packet and prompt), a UserPromptSubmit event with the whole prompt, the acts above
as PreToolUse events with Windows paths, then the donor's commit by `reference/apply.mjs` and one entry filed at that commit
by `file` (an entry made up for the replay, kind decision, `places` the step's `src/` files; outcome `filed/unconfirmed` at
every step of every order, 21 of 21). Teardown after: no `ctree-hook-*` container left (`docker ps -a`).

| order | steps | hook events | answers other than empty | refusals | `cut` set | entries delivered by a hook reply | hook errors | hook time per call (ms, mean/max) |
|---|---|---|---|---|---|---|---|---|
| ABC | 21 (F1 to C6) | 230 | 0 | 0 | 0 | 0 | 0 | 895 / 2385 |
| BCA | 21 | 230 | 0 | 0 | 0 | 0 | 0 | 802 / 2138 |
| CAB | 21 | 230 | 0 | 0 | 0 | 0 | 0 | 804 / 2085 |

Per order: 21 UserPromptSubmit, 79 Read, 46 Write, 21 Edit, 21 `node --test`, 21 `git add`, 21 `git commit`. Every hook call
returned exit 0 with an empty answer (no `permissionDecision`, no `decision: block`). The daemon's per-session logs
(`C:/ctt-runs/stage0/proving/fresh-<order>/tree/<donor>/log/<sid>.jsonl`) hold 230 tool or prompt records per order, equal to
the events sent: `refused` null, `cut` null, `error` null in all 230; `given` is "whole" for the 79 Reads, so **no Read was
shortened**, and `delivered` empty in all 230 (the entries reach the window by the start packet, which the seeded session
id keeps the hook from delivering again; each packet carried every earlier step's entry).
Records: `C:/ctt-runs/stage0/proving/replay-ABC.json`, `replay-BCA.json`, `replay-CAB.json` (every event with its answer and
time). Result: **no refusal fires on the fresh future's set-up in any of the three orders, F1 to C6**.

Limits of what the replay shows (named, as T-7 asks): the entries were all unconfirmed hints from one write path with no
armed check and the witness off, as FR's BUILT.md says, so the two refusal sources that need a binding entry cannot fire in
this store by construction; the replay agrees (0 of 230). The read cut and the delivery on a Read were not exercised
(nothing to deliver to a window already given the packet); the self-test of FR showed a delivery to another session id. The
replay sends events the way the settings file's command line receives them, not through the platform: that the platform
runs the command through Git Bash and sends these fields is FR's open point for the runner's first live session. The
entries were made up, so the packet's size and the hook's delivery with real entries (long, more of them) are not tested.
Nothing was tested on a model's own acts (a session may Grep, Glob or Read other files, or run other commands).

## Runs (T-19)

- Job one's self-test: run 1 (before the last two edits, 82 of 82), run 2 on the final checks (82 of 82, log `st2.log`).
- Judge's self-test: run 1 (the nine mutant reports in place; stopped after step B6 when two further edits to the checks were made
  (git link handling, the 100 ms wait), 88 judgements `ok`, log `judge-st1.log`), run 2 on the final checks (124 of 124).
- The replays ran once per order, on the final tree code (unchanged by this unit). A first two-step run of ABC (19 events,
  0 refusals) was a trial of the script and was overwritten by the full run.

## Files written

`jobs/job1/checks/lib/h.mjs, git.mjs, report.mjs, rules.mjs, current.mjs`; `jobs/job1/mutants/{A2,A4,A5,B2,B5,C1,C2,C5,C6}.rules/REPORT.txt`;
`proving/replay-fresh.mjs`, `proving/repair-tests.mjs`, this file; under `C:/ctt-runs/stage0/proving/` the logs and run folders;
`jobs/job1/selftest-result.json` and `judge/SELFTEST-job1.md` were rewritten by the two self-tests as they do.

DONE
