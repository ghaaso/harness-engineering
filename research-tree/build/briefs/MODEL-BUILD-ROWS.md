# Brief: the model build's unit rows (kind build, model Sonnet)

Deliverable: `research-tree/build/model-plan/<unit>.json`, one file per unit of the plan, and
`research-tree/build/model-plan/ROWS-NOTES.md` (what each field was taken from, anything a source left open; its
last line, written last, is `DONE`).

The owner's words outrank this brief; they are verbatim in `research-tree/build/MODEL-BUILD-STATE.md`.

## Read first, in this order

1. `research-tree/build/worker-skills/OVERRIDES.md` (first; it wins over every skill text). Then, as reference text
   only, in `research-tree/build/worker-skills/copies/`: `verification-before-completion/SKILL.md`,
   `writing-good-tests/writing-good-tests.md`, `diagnosing-bugs/SKILL.md`.
2. `research-tree/build/MODEL-BUILD-ORCH.md` sections 3, 6, 7 and 9 (the unit table, skills or learning per unit,
   widths, landing).
3. `docs/program/hypotheses/one-model/BUILD-SPEC-HYPOTHESIS-2026-12-02.md`: the section "Changes to the unit list"
   and, in each decision block, the lines that say which units it binds and how each tests it.
4. `research-tree/build/model-build/G0-NOTES.md` (the description a start must carry; what the gates read in a row)
   and `research-tree/build/model-build/LANDING-NOTES.md` (the form of a unit's test commands and of its copy).
5. `research-tree/build/model-build/facts/EXISTING.md` part 4 (the row format, with a real row) and
   `research-tree/build/worker-skills/worker-skills.json`.

## What to write

One JSON file per unit of ORCH section 3 (mb-ENV to mb-SMOKE; mb-G0 is done and gets no row unless the gates' notes
say it needs one), in the Rust plan's row format with these fields filled from the sources, nothing invented:

- `unit`, `kind`, `model`, `needs` (ORCH section 3, with the specification's change: mb-MERGE also needs mb-GCOL);
- `expected_M`, `limit_M` = 1.5 x expected, `basis` (ORCH section 3's head: Opus unit 32.3 M, r57-0173; Sonnet unit
  5.5 M, `research-tree/ORCHESTRATION.md` section 3);
- `plan_rows`: the inventory rows (C-numbers) the unit builds;
- `spec_blocks`: every block of the specification (M1 to M15) that binds the unit;
- `learning`: the learning files of `docs/program/learning/` the unit reads (ORCH section 6);
- `skills`: the skill directories `worker-skills.json` gives for the unit's kind and unit;
- `files`: the paths the unit owns (ORCH section 3, column "Owns"), one owner per path across all rows;
- `checks`: the landing tests in words: ORCH section 3's "Lands through" with every item the specification's
  "Changes to the unit list" adds or replaces;
- `tests`: the commands of those landing tests in the form the landing notes give (each a `docker run --network none`
  on the build's image); where a command cannot be written before the unit exists, the test file's path the unit
  must create, said in `checks`;
- the review each invariant unit shares (ORCH section 3, "Blind reviews"), as a field `review_with`.

Then check, and put the commands with their output in the notes: every file parses as JSON; every `needs` names a
row that exists; no path has two owners; every unit of ORCH section 3 has a row; every block M1 to M15 is named by
at least one row.

Write only under `research-tree/build/model-plan/`. Do not put the path of the gated model root in a shell command
(inside a row file it is data). Keep each shell call under 240 s.

token limit 1.6 M (expected about 0.9 M, basis r57-0173)

Return under 300 words: the count of rows, the checks' output, and anything a source left open.
