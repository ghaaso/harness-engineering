# mb-G0 notes: the gates hold the model build

Brief: `research-tree/build/briefs/MODEL-BUILD-G0.md`. Approve: r58-0071 (looked up 2 Dec, ruling, status owner,
"Yes, change them"). Pass of the two documents: r58-0069.

## Progress log (written as I go)

- Read: brief, MODEL-BUILD-STATE.md, OVERRIDES.md, the four skill copies, worker-skills.json, EXISTING.md part 4.
- Work happens on copies in the scratch directory
  `C:\Users\User\AppData\Local\Temp\claude\29140a92c6ee6732\47075aa1-5ec4-40bd-ac65-73fa8bcce24f\scratchpad\g0\`.
- Old files kept (sha256 before any change): `g0-old/` beside these notes once a live file is replaced. Baseline on
  the scratch copies: hypothesis-gate 20 of 20 pass, unit-gate 20 of 20, floor-gate 27 of 27.
- Decision: the builds list is one file, `.claude/hooks/builds.json`, read by both hooks at each call (the test
  fixtures copy only the hook file, so the two fixture helpers gain one line that copies builds.json beside it; no
  test case is edited). Entries: first-page (fp-, rust-plan, word Rust, this repository's .harness) and model (mb-,
  model-plan, word Model, project TO BE SET from LANDING-NOTES.md, hand-backs model-handback, skills table).
- unit-gate.mjs on the copy: list, per-entry rows/prefix/word/project/hand-back, skills check written; old 20 tests
  pass on it.
- Gate refusal seen (correct, not worked round): a heredoc that appended the new hypothesis tests named the rented-machine command and the model root, so the live hypothesis gate refused the shell call. The tests are added with the Edit tool instead. (A second refusal of the same kind: appending these notes by a
  shell heredoc that quoted the test line; notes are now written with the Edit tool only.)
- hypothesis-gate.mjs on the copy: table OPENS (data2: DATA; model2 and rented: the card design and the
  specification, each by its path), fileFault/requirementState; 4 new tests. The old case "steps under data2 need
  the data pass; model2 and rented machines need both" FAILS on the new gate at its line 168 (the write under the
  model root expected to pass, exit 0, once the DATA and MODEL passes exist): that line is the old rule which the
  brief's part A and his approve r58-0071 ("opens only on your pass of the card plan and the specification")
  replace. The two invariants of the brief cannot both hold; his words win, so that one case's last lines are
  changed (it now asserts the model root stays closed on DATA and MODEL and opens on the two new passes). It is the
  only existing case changed. Hypothesis tests on the copy: 24, pass 23, skipped 1 (the check of the real pass files
  runs only inside the repository), fail 0.
- floor-gate.mjs on the copy: list, per-entry rows/prefix/word/landings/hand-back/holds; old 27 tests pass on it.

## What changed, per file (all live since 2 Dec; old files in `research-tree/build/model-build/g0-old/`)

- `.claude/hooks/builds.json` (new): the list of builds, one entry each (state, prefix, rows, word, project,
  handback, and for the model build skills, overrides, skills_dir). Entries: first-page (`fp-`, `rust-plan`, word
  `Rust`, project = this repository, as before) and model (`mb-`, `research-tree/build/model-plan`, word `Model`,
  project `C:/model-build/repo`, hand-backs `research-tree/build/model-handback`, skills table
  `research-tree/build/worker-skills/worker-skills.json`). A further build is one more entry.
- `.claude/hooks/hypothesis-gate.mjs`: the table `OPENS` (data2: any `DATA-HYPOTHESIS-*.md` pass, unchanged; model2
  and a rented machine: a valid pass of each of `one-model/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md` and
  `one-model/BUILD-SPEC-HYPOTHESIS-2026-12-02.md`). What a pass is (hash, form, owner ruling) is the same code, moved
  into `fileFault`. `stepNeeds` also returns `roots` and `rented`; `requirementsOf` and `requirementState` are new.
- `.claude/hooks/unit-gate.mjs`: the hardcoded first-page constants are gone; the held session's entry gives the rows
  folder, prefix, description word, `.harness/kit.json` and `landings.jsonl` of its project, and the hand-back
  folder. An entry acts only while its rows folder exists; the Rust top needs `rust-plan/` as before. New: the
  skills check, and "project has no .harness/kit.json" refuses that build's builders.
- `.claude/hooks/floor-gate.mjs`: the same list; the session on the last Session line of an entry's state file is
  held against that entry's rows; the Rust top never sees the rows of an entry whose rows live in `rust-plan/`.
- The test files: new cases (hypothesis 5, unit 7, floor 3); the two fixture helpers of the unit and floor tests copy
  `builds.json` beside the hook (one line each); the one hypothesis case changed as said above.

## The description a start of the model build must carry

- A builder of a unit: description `<kind>: Model <unit>`, e.g. `build-invariant: Model mb-GMODEL`; kind and model
  as its row `research-tree/build/model-plan/<unit>.json`. Its prompt (or the brief it names) must hold: a line
  `Deliverable: C:/model-build/units/<unit>/`; the row's skill letters (give mb rows `"skills": []`, then no Rust
  skill file may be named); a line with the word limit and the row's `limit_M` in M (e.g. `token limit 7.8 M`);
  `research-tree/build/worker-skills/OVERRIDES.md`; and the folder of every skill of its kind and unit, either as
  `research-tree/build/worker-skills/copies/<skill>` or as `<skill>/` in a text that names
  `research-tree/build/worker-skills/copies/`. A brief file is read when the prompt names
  `research-tree/build/briefs/<name>.md` (up to four such files are read).
- A reviewer: NOT `refute: Model <unit>` (that parses as a builder whose kind differs from its row and is refused);
  use `refute: review of <unit>`, naming the overrides file, its kind's skills and the builder's unit skills.
- Width line for `WIDTHS.md`: match the descriptions, e.g. `width "build*: Model *" <n>: <reason with a number>`, and
  give the rows a `lane` that a width pattern names as a whole word if lanes are wanted.
- Every start of a table kind (build, build-invariant, run, refute, orchestrate-deep) by a session on a Session line
  of `MODEL-BUILD-STATE.md`, or by its helpers, is checked for the skills, also starts that name no unit (e.g. the
  Sonnet that writes the row files is a `build:` start: it must name the overrides file and the build skills). A
  writing start that is not a unit and whose prompt names `C:/model-build/units` is refused (U2).

## The landing unit's four facts (message of the top session), how each was handled

1. Clone `C:/model-build/repo`, line `mb/land`, copies `C:/model-build/units`: the entry's `project` is
   `C:/model-build/repo`; the gates read copies and landing line from its `.harness/kit.json` (read: copies_dir
   `C:/model-build/units`, landing_branch `mb/land`), so U1's Deliverable check, U3's copy and U4's landing line are
   the model build's.
2. Landings `C:/model-build/repo/.harness/landings.jsonl`: read through the same `project` (unit gate's needs, floor
   gate's landed and ready); tests show a landing on this repository's own line does not count for an mb- unit.
3. The model root inside a unit copy or the clone: the root's pattern matches any path holding the model root's
   relative path, so no code change was needed; a test (write and edit under a unit copy and the clone, a command
   run in a copy) shows closed with the data pass only and with one of the two passes, open with both.
4. Rows stay in `research-tree/build/model-plan/`; `dry-pass.json` and `dry-fail.json` lack the `mb-` prefix, so
   both gates treat them as no row (a test shows a row without the prefix is never demanded). Because the folder now
   exists, the gates already act for the sessions on `MODEL-BUILD-STATE.md`; with no mb- rows the floor lets them
   stop.

## Commands run, with output (read in the same step)

- Baseline, scratch copies of the old hooks: hypothesis 20 pass of 20; unit 20 of 20; floor 27 of 27.
- New tests against the OLD hooks (red): hypothesis `tests 24, pass 20, fail 3` (the 2 model-root cases and the
  changed case); unit `tests 27, pass 20, fail 7` (all 7 model-build cases); floor `tests 30, pass 28, fail 2`.
  Failing lines, e.g. unit: `model build: a builder with its row, needs, copy, limit, the overrides file and its
  skills passes; the same start without the overrides file or one skill is refused`; floor: `model build: the last
  named session cannot stop while an mb- unit is ready and a slot free; its needs land in its own project`;
  hypothesis: `mb-G0: the model root and a rented machine stay closed without both passes or with one, and open with
  both`. (The floor case on "only its mb- rows" passes on the old hook too: the old hook holds nobody of the model
  build, which is the same outcome for those asserts.)
- Live, after each replacement, `node --test .claude/hooks/<hook>.test.mjs`:
  hypothesis `tests 25, pass 25, fail 0, skipped 0` (inside the checkout the real pass files of the card design and
  the specification check valid); unit `tests 27, pass 27, fail 0`; floor `tests 30, pass 30, fail 0`.
- The live logs after the change: the first-page build's session f25daee4 still allowed and judged (no error lines).

## Left open, for the top session

- The Rust ports of these hooks (`KIT_HOOK_BIN_DIR`, harness-kit/rust) are not changed; run with that switch, the new
  cases would fail. Not touched by the brief's limits.
- `research-tree/build/model-handback/` does not exist; create it when a piece hands back instead of landing.
- Nothing committed: `builds.json`, the three hooks, their tests and these notes are the top session's to commit.
- One blind review is the top's next step by its plan (`refute: review of mb-G0`, naming the overrides file,
  code-review-and-quality and writing-good-tests).

DONE
