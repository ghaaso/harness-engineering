# mb-LABEL notes (labels from lines to units, and the weights; plan rows C47, C33; spec M8, M9 point 3)

Kept in this unit's own folder (not the copy's root, which other units also write). Written as the work went; the last
line is written last.

## Read before code (2026-12-02)

OVERRIDES.md; the four skills named (verification-before-completion, writing-good-tests, diagnosing-bugs,
property-based-testing with references/generating.md); MODEL-BUILD-UNIT.md; row mb-LABEL.json; the specification's
"Names used here", M8 and M9 in full, M15, "Consistency", "Changes to the unit list", "What stays to be measured";
INVENTORY part A rows C33, C47 (and C49) and part B; the data contract v0.3 in full (the design lines C33/C47 point
at: DC 99-102, 139-144, 177-194, 236); MH 642-665 (M7, the weights' source); MECHANISMS-DATA.md in full (its last
section, 9: a task is an entity, a label and a time; only what is known at the label's time is an input);
LANDING-NOTES.md; the owner's words in MODEL-BUILD-STATE.md and DATA-CONTRACT-STATE.md; the landed code this builds on
(mb-FIX: contract readers, stand-in history and builder, its NOTES; mb-PARSE: spans.py and its NOTES).

Copy `C:/model-build/units/mb-LABEL`, branch `mb/u/mb-LABEL`, cut from `mb/land` at 31373e7f.

## What was built

Under `research-tree/build/model2/`:

| file | what |
|---|---|
| `filefind/labels/carry.py` | M8 points 1-2. Per answer row: its status (`right`; `masked` for `incidental` not none; `added` for A; `created_between` when the file at `label_base` was created after `base_commit`), its path at `label_base` (old path for R) and at `base_commit` (git's rename detection, `-M`, git's default per M15 point 3, no user or system config, `--diff-algorithm=default`), and each hunk's old-side range carried from `label_base` to `base_commit` through the line map of git's zero-context diff of that file between the two commits. Pure insertion (old_len 0) -> the line before and after, where the file has them. Same commits -> identity, no diff. Flags: `carried_to_nothing`, `binary_between`, `rename_limit_hit`. Per question: counts of right, masked, added, created between, fall-backs; `has_pair` (a rankable right file exists). Contract breaks raise `LabelError` (file not at label_base or base, hunk outside the file, a change question's own patch file given as an answer) |
| `filefind/labels/units.py` | M8 point 2, last sentences: a span (definition or window) is right when it overlaps a carried run; the skeleton when a carried run overlaps no definition span; a file carried to nothing gets its skeleton, else its first window, flagged `fallback`; `no_unit` when nothing can be marked. `right_ranges` labels any unit given by its line range (chunks, M8 point 5) |
| `filefind/labels/store.py` | the carried ranges stored (Parquet, zstd): `carried_ranges` (one row per answer row, every hunk with its runs, both paths, both commits, status, flags) and `label_counts` (one row per question); read back exactly; a file of another form raises |
| `filefind/labels/weights.py` | M9 point 3. Measures: question 1/`n_in_unit` over its draw probability; repository 1/(`p_incl` x share of its stratum's drawn clusters in its group x `p_depth` for host tiers); `weighted_mean` = ratio of the two weighted totals. Training: within a kind, 1/`n_in_unit` scaled so each repository totals 1, each question capped at the weight of one question (n_in_unit 1) in the median repository; kind totals for dividing each kind's loss. `training_questions` keeps the questions with a pair |
| `tests/labels/` | the three landing tests, `minirepo.py` (small bare repositories by `git fast-import`; contract rows through mb-FIX's typed reader), `conftest.py`, `__init__.py` |

Downstream use: `carry_all(Git(git_dir), questions, answers)` -> (FileLabels, QuestionCounts); `right_spans(file_label,
parse_file(base_path, text_at_base, cfg).spans)`; `write_carried` / `read_carried`; `measure_weights(repos, questions,
draw_prob, host_tiers)`; `training_weights(training_questions(questions, counts))`.

## Tests (the row's three commands, as written, through the lane; MB_COPY=C:/model-build/units/mb-LABEL)

```
== test_label_mapping
10 passed in 1.93s
exit 0
== test_carried_ranges
6 passed in 1.42s
exit 0
== test_weights
9 passed in 1.60s
exit 0
```
(Run on the code exactly as committed with these notes.)

What the row's checks name, and where: every stand-in label worked by hand, statuses, base paths and runs
(`test_every_fixture_label_as_worked_by_hand`) and the right spans parsed at the base commit
(`..._to_its_right_spans_...`); a rename (I2/1 in the fix; a rename between the two commits in
`test_a_question_whose_lines_changed_between_its_two_commits`); an added file (C1/1), a deleted file (I2/1
docs/guide.md); the identity when the two commits are the same (C2/1, C2/2, I3/1, E1/1, E2/1); a pure insertion (I1/1
7,0; C2/1 and C2/2 at a file's end); a module-level hunk (I1/1 PRECISION -> skeleton); a file created after the base
commit (I1/1 calc/fmt.py); carried ranges stored (test_carried_ranges); both sets of weights; every repository's
training total as stated (three and four repositories by hand, the stand-in, and a property over generated
repositories: a repository with at least the median units totals 1, every total at most 1, no weight above the cap).
A Hypothesis property checks the line map against a known edit (unique lines, so git must align exactly the kept
lines).

Each invariant shown failing once on a broken copy (scratch copy, one mutation each, same image, network off), then
passing above:

| invariant | mutation | result |
|---|---|---|
| lines carried through what changed between the commits | `map_line` returns y | 7 failed, 17 passed |
| a pure insertion names the line before and after | only the line before | 5 failed, 19 passed |
| a rename between the commits is followed | base path = label path | 1 failed, 23 passed |
| a file created after the base commit is not ranked | the created check off | 9 failed, 15 passed |
| the identity when the two commits are the same | a phantom line added in between | 3 failed, 21 passed |
| incidental rows are masked, not positives | every row right | 4 failed, 20 passed |
| skeleton only for a run outside every definition | skeleton on any run | 2 failed, 22 passed |
| a file carried to nothing falls back to skeleton or first window | no fall-back | 1 failed, 23 passed |
| every carried run is stored | only the first run of a hunk stored | 24 passed at first (not caught); a test of a hunk carried to two runs added; then 1 failed, 24 passed |
| the cap per question | no cap | 3 failed, 21 passed |
| p_depth only for tiers that need host records | on every tier | 2 failed, 22 passed |
| the stratum share counts clusters | counted by repository | 3 failed, 21 passed |
| the draw probability in the measure weight | left out | 1 failed, 23 passed |

One test fault on the first run, in the test, not the code: `git diff --no-index` was started inside the copy, whose
`.git` file points at a Windows path the container cannot read; it now runs in its own temporary folder.

## Handed back (open in the designs and the specification; each built as the literal text reads, and named here)

1. **Lines added between the two commits by a hunk that replaced nothing.** M8: "lines changed or added in between
   map to the base lines their hunk replaced". Built literally: such lines carry to nothing (an all-added range is
   then the fall-back case, flagged). The other reading would treat them like a pure insertion (the base lines around
   the point). Example: test case a.py, label (2,2) -> nothing. The pilot count of fall-backs (M8 "count first")
   shows how often it happens.
2. **"A carried range lies outside every definition span"** (skeleton rule). Built as: one maximal run of base lines
   from one answer hunk that overlaps no definition span. The other reading: any carried line outside every
   definition. They differ for a run that covers both module-level lines and a definition (then, as built, the
   skeleton is not right and the module-level lines have no unit). Also open: whether "a range" is the hunk or each
   run (a hunk can carry to two runs when lines were deleted between the commits).
3. **A file with carried runs that no unit overlaps** (e.g. a file with no grammar whose only changed lines are blank:
   the parser makes no window of blank lines). M8 gives the fall-back only for ranges that carry to nothing. Built: no
   unit, flag `no_unit`, counted; nothing marked.
4. **Which tiers need host records** (M9: `p_depth` "for tiers that need host records"). Not stated. `measure_weights`
   takes the set as a required argument with no default. DC section 13 says that without a host only C1 (if merge
   commits show the branches), C2 and I3 exist; C1, E3 and E5 are not settled by it. Tests use {I1, I2, E1, E2}.
5. **`depth` = `rerun`**: whether its `p_depth` is the probability of the host sub-sample, of the rerun sub-sample
   given host, or of both. Raises `NotStated` for a host tier in such a repository. A host tier in a `git`-depth
   repository raises `LabelError`.
6. **"The repository with the median number of units"** (training cap). Built: units of a repository within a kind =
   the sum of 1/`n_in_unit` over its questions of that kind handed in (a unit's questions total one, DC 144); the
   median is the ordinary one (the mean of the two middle values for an even count); "the weight one question has"
   there = one question of `n_in_unit` 1. Open: distinct `unit_id` counts or `units.parquet` rows instead; a median
   repository for an even count.
7. **Which questions the training weights are over.** Built over the questions handed in; `training_questions` keeps
   those with a rankable right file (M8 point 1: the others give no training pair), so each repository's total is over
   what trains. Weighting over every question of the kind would make totals of repositories with untrainable
   questions fall below the others'.
8. **The draw probability of a question in a measure** comes from mb-EVAL's sample (M9 point 2); here it is a
   required input (1 for a reading of every question).
9. **The rename option and the rename limit.** `-M` (git's default) until Player 1's `meta.json` states one; its key
   name is not given (mb-FIX point 4), so `Git(git_dir, rename_args=...)` takes it. When git skips rename detection
   (too many files between the two commits) the file is flagged `rename_limit_hit` and counted, not stopped; the
   limit itself is not stated anywhere.
10. **The parser's window size, overlap and token counter** (mb-PARSE point 2) are not needed by this rule; the tests
    use 2 lines, overlap 1 and a word count only as fixtures.
11. **A binary file between the two commits whose answer has hunks**: git gives no line map; built: carries to
    nothing, flagged `binary_between`.

No gate refused a call. No install, no download; every container started with `--rm`, one at a time, network off.

DONE

## Repair of 2 Dec (review entry 3.1: the training weights took questions with no pair, and two groups at once)

The one repair round for entry 3.1 of `research-tree/build/model-build/reviews/mb-FIX-REVIEW.md`. Copy
`C:/model-build/units/mb-LABEL`, branch `mb/u/mb-LABEL`: `mb/land` (7befe033) merged in first as a new merge commit
(141c4b7d; `--no-ff`, as the branch was an ancestor of the line), then the repair (17ae14c5). Changed:
`filefind/labels/weights.py` (`training_weights` and one sentence of the module text) and `tests/labels/test_weights.py`;
nothing else (`git diff --stat 141c4b7d 17ae14c5`: these two files, 143 lines added, 15 removed).

What 3.1 found: M8 point 1's "a question with no rankable right file gives no training pair" was held by no test and
no caller. `training_questions` returning every question (L21) passed all 25 label tests, and `training_weights(questions)`
weighted whatever it was handed: no-pair questions took a share of their repository's total, and two groups were
scaled and capped together (probe P2).

The repair: `training_weights(questions, counts, repos, group)`. `counts` are the questions' `QuestionCounts` (from
`carry_all`, or `read_counts` of the stored label counts) and say whether each gives a training pair; `repos` are the
contract's repository rows, whose `group` is the question's group (DC section 5); `group` is the group the weights are
for, one of the contract's five, with no default. It raises `LabelError` (weights.py 115-128) for a question with no
pair, a question with no counts, a question whose repository has no row, a question of another group, and a group that
is not the contract's. The weighting itself is unchanged: the earlier training tests' hand-worked values hold under the
new call. `training_questions(questions, counts)` is unchanged; it is the selection the caller makes first.

Tests, in `tests/labels/test_weights.py` (the file of the row's third command, so the landing runs them):
- `test_training_totals_over_the_questions_that_train`: the row's check over the examples that train. Three train
  repositories labelled through `carry_all` (fixture `labelled`); gh-1 holds two questions with a pair and one with no
  pair for each way M8 point 1 gives (an added file only, an incidental file only, a file created between the two
  commits only). By hand: the selection keeps 6 of 9; units 2, 1, 3, median 2, cap 1/2; totals gh-1 1, gh-2 1/2
  (capped), gh-3 1; the kind 5/2. Each repository's total is summed from the per-question weights, not read back.
- `test_a_question_with_no_pair_is_refused`: all of gh-1, and each no-pair question alone, raise; so does a question
  with no counts.
- `test_two_groups_in_one_call_are_refused`: the review's P2 (gh-1 train, gh-3 valid) raises for either group; train
  alone gives 1/2 and 1/2 by hand; a missing repository row and a group not in the contract raise.
- Changed to the new call: the three hand-worked training tests and the property test. The stand-in's now takes its
  counts from its own labels (`carry_all`, `training_questions`, then the weights with the stand-in's `repos`, gh-0 in
  train).

Failing, then passing (`d2-embed-gpu:4`, network off, one container at a time, through the lane; the scratch copies in
`C:/model-build/target-mb-label/`, each broken copy shown by diff against 17ae14c5 before its run):
```
(old: the tree at 141c4b7d, the unrepaired code, with the new test file) test_weights.py
E       TypeError: training_weights() takes 1 positional argument but 4 were given   (7 times)
7 failed, 5 passed in 2.58s
(old, a probe in the scratch copy only: the old training_weights(questions) on the same labelled repositories)
PROBE gh-1 weights: {'gh-1/C2/1': 0.2, 'gh-1/C2/2': 0.2, 'gh-1/C2/3': 0.2, 'gh-1/C2/4': 0.2, 'gh-1/C2/5': 0.2}
E       assert 0.4 == 1.0 ± 1.0e-06          (gh-1's total over its two questions that train)
E       Failed: DID NOT RAISE LabelError    (gh-1 of train and gh-3 in one call)
2 failed in 1.02s
(l21: 17ae14c5 with training_questions returning every question, weights.py:152) tests/labels/
FAILED research-tree/build/model2/tests/labels/test_weights.py::test_training_totals_over_the_questions_that_train
E         At index 2 diff: 'gh-1/C2/3' != 'gh-2/C2/1'
1 failed, 27 passed in 2.92s
(nopair: 17ae14c5 with the no-pair refusal off, weights.py:123) tests/labels/
E       Failed: DID NOT RAISE LabelError
FAILED research-tree/build/model2/tests/labels/test_weights.py::test_a_question_with_no_pair_is_refused
1 failed, 27 passed in 2.86s
(group: 17ae14c5 with the group refusal off, weights.py:127) tests/labels/
E       Failed: DID NOT RAISE LabelError
FAILED research-tree/build/model2/tests/labels/test_weights.py::test_two_groups_in_one_call_are_refused
1 failed, 27 passed in 3.08s

(the row's three commands as written, MB_COPY=C:/model-build/units/mb-LABEL, the copy at 17ae14c5, nothing uncommitted)
== test_label_mapping
10 passed in 1.88s
exit 0
== test_carried_ranges
6 passed in 1.54s
exit 0
== test_weights
12 passed in 1.46s
exit 0
(docker ps -a --filter ancestor=d2-embed-gpu:4: 0 left)
```

**What mb-ROWS must pass** (it writes the training weights into the example orders; nothing else calls this):
```
_, counts = carry_all(Git(git_dir), questions, answers)   # per repository; or counts = read_counts(path)
tw = training_weights(training_questions(qs, counts), counts, repos, group)
```
- `qs`: only questions of repositories whose `repos.group` is the group trained, selected by the caller before the
  call; every kind at once is fine (kinds are kept apart inside).
- Only questions that give a pair: `training_questions` selects them from the counts.
- `counts`: the `QuestionCounts` of every question passed; `repos`: the row of every question's repository.
- `group`: stated, no default (`train` for the trained stages; whether the merges' `merge_fit` takes these weights is
  M2's to say, not this unit's).
- Anything else raises `LabelError`. Out: `tw.weight[question_id]`, one weight per question, and `tw.kind_total[kind]`,
  by which each kind's loss is divided (M9 point 3).

Handed back:
- On what a rankable right file is: nothing. Every case of the stand-in (test_label_mapping's table: right M, D and R
  files, an added file, a file created between the two commits, a lockfile row) and of the new test (an added file, a
  `generated` row, a file created between, right files) is settled by M8 point 1's text.
- Point 7 above (which questions the training weights are over) is now held by the code: the questions handed in,
  each with a pair, of one group. One consequence with point 6 (units = the sum of 1/`n_in_unit` over the questions
  handed in): a unit whose questions do not all give a pair counts as a fraction of a unit, and its questions that
  train keep 1/`n_in_unit` as the contract gives it. Whether `n_in_unit` should count only the unit's questions that
  train is not stated; built literally.

The unit gate (U3) refused one Write: a probe file in a scratch directory, `C:/model-build/scratch-mb-LABEL/`, that I
had made with shell commands outside the unit's paths (only the Write was seen). The scratch was moved to the unit's
build folder `C:/model-build/target-mb-label/`, the place the gate's message names, and the first directory removed.
No other gate refused a call. Left on disk: `C:/model-build/target-mb-label/` (old, l21, nopair, group; 4.6 MB), for
the end: remove. Nothing else of the review is repaired here. No install, no download. Window and tokens of this round
were not counted by it.

DONE
