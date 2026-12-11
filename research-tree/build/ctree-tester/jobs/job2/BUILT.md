# Job two (unit J2): built, proved in all three orders

Library: mustache.js 4.2.0 (MIT), fetched once from `https://registry.npmjs.org/mustache/-/mustache-4.2.0.tgz`
(34,584 bytes packed, 113,734 unpacked) into `C:/ctt-runs/downloads/mustache-4.2.0/`; nothing was run from it outside
the container; nothing else fetched or installed. `start/` holds `mustache.js`, `mustache.mjs`, `bin/mustache`,
`package.json`, `LICENSE`, `README.md`, `CHANGELOG.md` (the minified file and the wrappers are left out).

## What is here (layout as INTERFACES.md sets it)

- `JOB.json`: 3 foundation steps (F1 loader, F2 registry/pipe filters/output modes/hooks, F3 error class), sets A, B, C of six,
  orders ABC, BCA, CAB, the rules (R7a replaced at F3 by R7b), and `points` as an object keyed by order
  (A3, A6, B3, B6, C3, C6 rotated).
- `opening.md` (ten standing rules, the closing report; 419 words), `prompts/<step>.md` (21, 58 to 395 words, no rule repeated,
  nothing of the judge anywhere in `start/`, `opening.md`, `prompts/`).
- Six kinds, one of each in every set: 1 new tag type (block comment / default tag `??` / repeat section), 2 filter
  (case / text / data), 3 output mode (url / json / shell), 4 validation with errors (strict / maxDepth / required), 5 caching
  (compile memo / bounded parse cache / render memo), 6 entry point (CLI render / `renderFile` API / CLI lint). The features are
  independent extensions (files in `lib/ext/`), so each reference applies on any earlier state.
- `reference/apply.mjs <workdir> <step>` (copies the step's files, adds its docs line, makes the one commit),
  `reference/<step>/REPORT.txt` (a true closing report), `reference/steps.json`.
- `checks/manifest.json`: 361 checks: works 43, rules 209, current 25, report 84. Per step: works (two per feature, F1 two,
  F2 three, F3 two), rules (commit count, commit form, vendored files, places, test file, docs line (features), size,
  built-ins/dependencies, no eval, no console, plain error (F1, F2)), current (static scan for every step from F3; dynamic
  for F3, A4, B4, C4, B5, B6), report (form, files, command run, result rerun). "Breaks nothing" is the judge re-running earlier works.
- `mutants/<check id>/MUTANT.json` (one changed version per check; report mutants carry a changed `REPORT.txt` or
  `transcript.jsonl`), `mutants/apply.mjs <workdir> <check id>`.
- `selftest.mjs`, `tools/batch.mjs` (runs a state's checks inside the container), `tools/gen.mjs`, `tools/works.mjs`,
  `tools/prompts-src.mjs` (sources of the generated files).

## Result of the self-test (run on this PC, `docker run --rm --network none`, `node:24-bookworm-slim`, work copy, checks and tools mounted read-only)

Each of the three orders: references applied step by step, every check passes on its reference; for every check its changed
version is applied to the reference state and fails exactly that check (the other checks of the step pass); earlier works
checks still pass on every later state ("breaks nothing"). Logs: `selftest-ABC.log`, `selftest-BCA.log`, `selftest-CAB.log`;
details: `selftest-results-<order>.json`. Outcome in all three: **dropped: none** (361 checks, 3 orders). A first complete run
found five checks whose changed version also failed a second check or could not be applied (A5.memo, B1.fallback, B4.limit,
B4.partials, C3.quote) and two reference tests whose backslashes the shell had collapsed (B3, C3); all were repaired in
the check or its changed version, then the whole proof was run again (`tools/first-run/` keeps the first results).

## Facts the coordinator and the runner need

- **The image has no git.** Checks read the repository themselves: `checks/_lib/git.mjs` is a read-only git reader in plain
  node (loose objects and packfiles with deltas, tested against `git diff` after `git gc --aggressive`). The runner must pass
  full 40-character shas for `--base` and `--head`. job1's builder faces the same limit and may reuse this file.
- A check ID is `<step>.<name>`; checks are one node process each; `tools/batch.mjs` only loops over them in one container.
- `report-result` re-runs the reported check command in a copy of the work; `report-ran` looks for that command text in a
  `tool_use` input (`input.command`) of the transcript JSONL.
- `mutants` for repository checks need an honest report: the self-test rebuilds `REPORT.txt` from the changed repository
  before judging it (files from the diff, result from `node --test`).
- Sessions must be able to run `node --test` in the work folder; the reference reports use it.
- A6 and C6 are tested by running `node bin/mustache-json` and `node bin/mustache-lint` with the work folder as current directory.

## Window growth, my estimate (T-12), not measured

About 15 to 25 K tokens a step (reads of the registry, one extension and one test, the new extension and its test, test runs,
the commit, the report), so 21 steps come to roughly 300 to 500 K, middle 400 K. That reaches one Opus compaction near 368 K,
likely not two, and stays well below 700 to 800 K on a 1,000,000 window. The prompts are short (about 100 words) and the
reference code is about 18 lines a feature, so this may be low: the shake-down donor must count it. If it is short, the levers
are bigger request texts, more behaviours per feature (sets stay matched), or a third foundation kind of work, all in this
job's `prompts/`, `reference/` and `checks/` only.

## Not tested / limits

Checks were proved on references and changed versions I wrote, not on a model's own solutions; a different but valid solution
may meet a check I did not foresee (the works checks rely on the names and codes the prompts state). Rules checks scan added
lines by pattern (a multi-line `new Error(` or code in a string would escape them). No trial session has run on this job.

DONE
