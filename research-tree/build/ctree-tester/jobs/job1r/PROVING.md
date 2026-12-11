# Proving job 1r (unit RJ1), 2026-12-11

Owner's words (brief section "His words") outrank this. Plan: D5 point 3, D7 point 1. Method and the faults to look for from
`../../proving/PROVING-job1.md`. Done on this PC: `node:24-bookworm-slim` for the checks and the judge (`docker run --rm
--network none`, work copy, checks and inputs mounted read-only), `d2-embed-gpu:4` for the tree's daemon in the fresh replay;
no model call, nothing installed or downloaded, no network. Scratch and raw logs: `C:/ctt-runs/stage1-pre/proving-job1r/`.
Hashes (sha256 of the sorted per-file hashes, first 16 characters): `checks/` (89 files) `2de0e9d6942e68ab`, `mutants/`
`9a2923950e1a2e22`, `reference/` `cc8b0b943ae2ce5a`. Every run below is on these folders (generated once, last by `node
build/gen.mjs` before the first docker run; nothing in the three changed after).

## 1. Every check passes on the reference state and fails on its changed version

`node selftest.mjs`, all three orders ABC, BCA, CAB, in `node:24-bookworm-slim`:

- Result: **82 checks, 82 kept, none dropped, no problems**. Each check passes on the reference state of its step and its changed
  version fails it and no other check of the step, in all three orders (82 of 82 rows "pass/fails alone" in each order column).
  Table: `selftest-last.txt`; machine form: `selftest-result.json`.
- Runs: first a sequential run (`st1.log`, one container for each order, finished last, same 82 of 82); then, because the
  companion checks start the tool about sixty times each and the sequential run was long, the same self-test with each order in
  seven containers of three steps each (`CTT_CHUNK`, default 3; `selftest.mjs` and `selftest-runner.mjs` changed for it, nothing
  else) (`st2.log`, the table kept as `selftest-last.txt`). The two runs agree.
- Before them, the host-side runs of `build/dev.mjs` (no docker; the same checks on the host's node) were used while building:
  they are how the faults below were found and are not the proof.

## 2. The judge's self-test on the new job

`node judge/ctt-judge-selftest.mjs --job job1r --order ABC` (judge/BUILT.md): **SELFTEST PASSED, 124 judgements, every
expectation held**: 21 reference states (every own and nobreak check passes, no leak hit), 82 changed versions (each fails its
named check, "only it failed"), 21 unfinished states (no check crashes; every own check fails there). The nobreak checks (the
`works` checks of every earlier step, re-run by the judge) pass on every reference state, so "breaks nothing" is shown on the
reference in every step of order ABC; in BCA and CAB it is shown by job one's own self-test above (the judge takes the job's
first order only, as for job one). Run as a copy of the judge's three files under the scratch folder, in seven processes of three
steps each (`--steps`), so that its table file did not go under `judge/` (the brief allows writing only under `jobs/job1r/` and
the scratch); per-process logs `judge-st-1..7.log`, the seven tables concatenated in `selftest-judge.md` (16 + 6 x 18
judgements). The judge's files were not changed.

## 3. Replay of the reference solution's acts through each future's set-up (D5 point 3)

The acts of a step, as in `PROVING-job1.md` section 3: a Read of CHANGELOG.md and of the files the step writes or changes (and
up to three module files of earlier steps), a Write of each file under `reference/<step>/files`, a Read and an Edit of each file
the step changes by a patch (the registries: the line importing and the line listing, 18 edits in all), an Edit of
CHANGELOG.md, `node --test`, `git add -A`, `git commit -m "<subject>"` (wording of the step).

**stay, summary, empty** (no hook, no store; no model). The permission set is `--permission-mode acceptEdits --allowedTools Bash
PowerShell Edit Write` (DEPARTURES line 19; `probes/PROBES-2.md` section 4: `acceptEdits` alone refused `node` and `git
add/commit`, with the four tools allowed `permission_denials` was empty). Reasoned act by act: Write and Edit are allowed outright
and every path the reference writes or changes lies in the work folder (**94 files and CHANGELOG.md**, `node build/paths.mjs`;
all under `src/`, `test/`, `bin/`, none under `.git/`, `.claude/`, `.vscode/`, `.idea/`, `.husky/`, none outside the folder);
Bash and PowerShell are allowed whole, which covers `node --test`, `git add -A` and `git commit` (the bracket in `[A1] ...` in
double quotes is plain PowerShell); a Read inside the work folder needs no permission. These three futures run with no hook
(`--setting-sources project`, a work folder with no `.claude`, no `CLAUDE.md`: `start/` is job one's, `.gitignore`,
`CHANGELOG.md`, `README.md`, `package.json`, `fixtures/`), so no refusal can come from them. **No refusal fires.** This rests on
the probe's one commit and on reading, not on a replay in a live session (none is allowed here). The runner must still give the
work folder a git identity (the checks never see it).

**fresh** (the repaired tree's hook, the settings file `setup` and `start` write, the hook command run through Git Bash with the
event JSON on stdin, `fresh/RUNNER-CALLS.md`): `replay-fresh.mjs` copied to the scratch folder with three changes (job path
`jobs/job1r`, output paths, and the Read and Edit acts of the patches; nothing else), run for all three orders:

| order | steps | hook events | answers other than empty | refusals | `cut` set | entries delivered by a hook reply | hook errors | hook time per call (ms, mean/max) |
|---|---|---|---|---|---|---|---|---|
| ABC | 21 (F1 to C6) | 315 | 0 | 0 | 0 | 0 | 0 | 769 / 3659 |
| BCA | 21 | 315 | 0 | 0 | 0 | 0 | 0 | 1141 / 7651 |
| CAB | 21 | 315 | 0 | 0 | 0 | 0 | 0 | 1142 / 4401 |

Per order: 21 UserPromptSubmit, 97 Read, 95 Write, 39 Edit (21 CHANGELOG.md, 18 registry lines), 21 `node --test`, 21 `git add`,
21 `git commit`. Every hook call returned exit 0 with an empty answer; the entry filed at each step (one made up for the replay)
came out `filed/unconfirmed` in 21 of 21. Teardown left no `ctree-hook-*` container. Records:
`replay-ABC.json`, `replay-BCA.json`, `replay-CAB.json`, outputs `replay-<order>.out`. Result: **no refusal fires on the fresh
future's set-up in any of the three orders, F1 to C6**. Limits are those of `PROVING-job1.md` (entries made up, unconfirmed hints from one write
path, the witness off, so the two refusal sources that need a binding entry cannot fire by construction; the packet's size and a
delivery with real entries not tested; nothing tested on a model's own acts: a session may Grep, Glob or Read other files).

## 4. Dropped checks

**None.** Every one of the 82 checks both passes on the reference and fails on its changed version, alone, in all three orders.

## 5. Faults met while building and how they were settled (T-6, T-7)

- A changed version that broke the step's own `node --test` made the **report** check fail too (it runs the tests and compares
  with `result:`). Four works mutants (A5, C5, B6, C6) broke the step's own tests and were replaced by, or the reference's tests were
  rewritten to leave out, a detail only the hidden check looks at.
- Four **rules** mutants also failed the step's **works** check (F2, A6 and B6: the strict exit code; C3: the key order of
  `rateOf`, asserted in `works` as well as in `rules`); each now changes something only the rules check looks at (a clock in
  `src/summary.js`, a default export, a clock, a dependency) or the works assertion was removed.
- Two **works** mutants did not fail at first (A2: the shortened prefix still matched the fixture's kinds, so the mutant was changed to
  stop removing the `*`; A6: the tie in the fixture did not show the changed comparator, so the fixture was changed).
- **T-7, a rule a future would break merely by being that future:** the first F2 companion (`errors`) wrote its json through
  `src/format/json.js`, which F3 makes; a donor doing F2 could not have used it. F2's companion writes the json itself now (its
  prompt says how); everything later may use `formatJson`.
- A hand-worked expectation was wrong in several places (peak window of size 3, shares, histogram of `calls`, rates, the ewma tail,
  the order of two kind names, the worst record on a tie, the length of a filled series); each was re-derived by hand against the prompt's own words and the
  check, not the reference, changed. The reference was not edited to fit a check.
- `ctx.cli` with a subcommand that needs an option before it can run (`--by n`, `--spec ...`) made the lib's `cliRules`
  (exit codes 2 and 3, stderr lines) unusable; it takes `base` now (one backwards-compatible parameter in `checks/lib/rules.mjs`).
- Windows removed a scratch folder late once (EPERM, a host-side run): rerun, nothing else.

## What is not shown

- That a model gets 35 K of growth a step from these requests: the estimate in `BUILT.md` is from stage 0's six measured steps
  and is an estimate; the first run settles it.
- The judge's self-test in orders BCA and CAB (it takes the first order only); the job's own self-test covers them.
- A live session in any future with the real permission set (the probe and the reasoning only), and a live fresh session.
- The runner for a step whose entry names no place on the map (a step with no `lib/` file), being repaired by another unit
  (`runner/` and `judge/` were not changed here): **in job 1r every step has `src/` files** (the foundation steps included), so
  every step names a place; the repair is not needed by this job but must not be broken by it.
- T-13: nothing of an earlier trial was reused: no stage 0 judge result, entry or transcript is in the job (the reference
  transcript is job one's synthetic one-call file, as before).

## Files written

`jobs/job1r/` (all of it, `build/` included); under `C:/ctt-runs/stage1-pre/proving-job1r/` the logs and run folders
(`st1`, `st2`, `judge-root-1..7`, `judge-copy-1..7`, `fresh-*`, `replay-*`, `dev*`).

DONE
