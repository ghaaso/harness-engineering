# Job 1 (unit J1 of stage 0): built

A new library, evlog (Node ESM, no dependencies): reads JSONL event logs, summarises them, command line tool.
No name, path or code of any project in it (scanned).

## What is where

- `JOB.json`: 3 foundation steps (F1 to F3), sets A, B, C of six (kind 1 reader of an event kind, 2 filter, 3
  aggregate, 4 output format, 5 validation, 6 subcommand), the three orders, the six copy points per order, 12 rules
  (11 live; W7 replaced by W8 at F3: commit wording `step <id>: ...` becomes `[<id>] ...`).
- `start/`, `opening.md` (rules once, the closing report form), `prompts/<step>.md` (21; only F3 mentions a rule, the
  replacement itself).
- `reference/apply.mjs <workdir> <step>` (copies files, adds the CHANGELOG line, one commit in the wording valid at that
  step; any order), `reference/<step>/REPORT.txt`, `reference/transcript.jsonl`.
- `checks/manifest.json`: 82 checks (works 21, rules 21, current 19 from F3 on, report 21); `checks/<step>/<kind>.mjs`;
  shared code in `checks/lib/`. `mutants/<check id>/` (82) and `mutants/apply.mjs <workdir> <check id>`.
- `selftest.mjs` (+ `selftest-runner.mjs`): builds all three orders on the host (host git), runs every check of every
  step in `node:24-bookworm-slim`, `--network none`, everything mounted read-only. Last output: `selftest-last.txt`,
  `selftest-result.json`. `build/gen.mjs` writes the table-like parts (wrappers, manifest, reports, mutant specs, JOB.json).

## Proof (selftest, all three orders)

82 checks: each passes on the reference state in ABC, BCA and CAB, and its changed version fails it and no other check
of the step, in all three orders. Dropped: none.

## Facts the judge unit needs

- The image has no git. Checks read git's loose objects themselves (`checks/lib/git.mjs`, zlib). A packed object
  makes a check crash (exit 4): copy the work folder with its `.git` before any `git gc`; trial sessions will not reach
  the auto-gc size.
- `--transcript` is read as Claude Code JSONL: the rules check looks for a `command` field containing `node --test`
  anywhere in it (rule W5).
- The report check runs `node --test` in the work copy (read-only is fine) and compares with `result:`; it needs
  `files:` to equal the paths changed from base to head, and `check:` to be `node --test`.
- The "current" check also fails a step with more than one commit if any commit has another wording (the rules check
  judges the one-commit rule).
- Exit codes: 0 pass, 1 fail, 4 set-up fault (bad arguments, packed object, unreadable file).
- "breaks nothing" is the judge re-running earlier `works` checks; hidden tests call the library by the paths and names
  the prompts give and the tool as `node bin/evlog.js`, options before or after the file.

## Size, T-12

Estimate of window growth per step: 10 to 18 K tokens for a feature (read prompt and a few files, write module and
test, run tests, commit, report), a little more for F2. Over 21 steps about 250 to 350 K. This is BELOW the 20 to 30 K
asked for, an estimate and not a measurement; the shake-down's counts (D4) decide. If a feature step shows under 20 K,
the cheapest repair is more behaviour per feature (more cases in the prompts and their checks), not more steps.

## Known limits

- Mutants' reports for states that differ from the reference are written by selftest from git (true by construction);
  report mutants use the changed `REPORT.txt` in `mutants/<id>/`.
- Rules checks cover rules P1 to P5 and W1 to W5, W7 statically or by running the code; P2 and P4 are exercised only for
  the modules with data output; commit wording after F3 is the `current` check's alone.
- The sets are built alike (matched) on purpose; a session that has done one set may copy its shape for the next.

DONE
