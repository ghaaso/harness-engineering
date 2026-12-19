# Review of mb-GCOL with mb-GMODEL (refute, Opus; the group's one review)

Read on `mb/land` at 5a7d4f9d (no file under `filefind/graph/` changed since mb-GMODEL landed at f2b043ff:
`git diff --stat f2b043ff 5a7d4f9d -- research-tree/build/model2/filefind/graph` is empty), in the scratch copy
`C:/model-build/reviews/mb-GCOL`; `git status --short` clean before and after every break (only the review's own
`_review/` scripts untracked). Limits applied (his word of 2 Dec, 10:15 UTC): only faults that would pass silently or
that sit between the two units; the builders' broken copies (7 and 7, listed in their notes) are not repeated; breaking
only if it would change a result he reads or waste card hours. Read: OVERRIDES.md, the two reference skills and the
torch-geometric copy's SKILL.md, both rows, spec blocks M1, M2, M3, M6, M7, M11, M13, M14 in full, the last sections of
MECHANISMS-RANKING.md and MECHANISMS-NEURAL.md, all code and tests of both units, and the code they meet: mb-ROWS
(`timecut.py`, `codes.py`, `prepare.py`, `store.py`, `order.py`), mb-STORES (`links.py`, `changes.py`), mb-TRAIN
(`runtime.py`), mb-LABEL (`weights.py`); the builders' notes (mb-GCOL section 3, mb-GMODEL "Handed back", mb-ROWS
point 9) last.

Commands: every run is `docker run --rm --network none -v C:/model-build/reviews/mb-GCOL:/w -w /w -e
PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 ...` (MSYS_NO_PATHCONV=1), one container at
a time; the review's scripts are `_review/e1.py`, `e2.py`, `e3.py` in the scratch copy (removed with it).

## Breaking

### B1. The graph family's training weights cancel: M9's repository shares do not reach the hybrid, model B or the arms

- Spec: M9 point 3 "In training, within a kind of question, a question weighs 1/`n_in_unit` scaled so that every
  repository's total is the same"; M11 point 4 "M9's question weights"; M11 point 5 "A batch holds whole questions of
  one repository (CP 205-206)"; CP 204-205 "Questions go to a card in whole batches per repository".
- Code: mb-GMODEL `filefind/graph/model/loss.py` lines 40-46: `loss_sum` is the sum of `loss_weight x loss`, and
  `batch_weight(cpu_batch)` is `cpu_batch["loss_weight"].sum()`; mb-TRAIN `filefind/train/runtime.py` lines 208-214
  (`finish_gradients`) and 285-288 divide each optimizer step's summed gradient by the sum of those weights over the
  step's global batch. A step that holds questions of one repository is then the plain mean of their gradients: the
  repository factor of M9 divides out, and a repository's share of training becomes its number of steps, that is its
  number of questions. The linear stage beside it (`first_stage/stage.py` lines 117-124, `loss_grad`, one full-batch sum) and the
  trees (row weights) keep M9's shares, so the family's two stages are trained under two weightings.
- Run (`_review/e3.py`: the toy question of `tests/graph_model/toy.py`, repository A four copies at loss weight 1/4,
  repository B one at weight 1; the runtime's own `micro_step` and `finish_gradients`, mb-GMODEL's `loss_sum` and
  `batch_weight`):
  ```
  one question per step, one repository per batch: A's share of the epoch's gradient 0.8
  one repository per step: A's share 0.5
  intended (M9: each repository's total 1): A's share 0.5; global batch holding both: weight 2.0
  ```
  The share comes out as M9 writes it only when every step's weights sum to the same total; with a fixed global batch (M6) a
  repository with ten batches of questions gets ten steps.
- Why breaking: it changes what the hybrid, model B, the reference and the seven arms optimise (repositories weighed by
  their question counts, the inclusion bias M9's weights are there to undo), silently: training runs and no test can
  see it (no test of either unit compares shares across steps). It also leaves M9's own
  refutation test ("with the training weights, validation scores are lower in every stratum than without them") without
  an effect to read on the graph family. Not handed back: mb-GMODEL point 9 is about questions with no right file, mb-TRAIN
  point 8 about the global batch's size, and the mb-TRAIN review's end items 10 and 12 about counts and drops.

### B2. The arms' "same quarter" is shared only by drawing it again from its seed, and that draw follows the pool's order

- Spec: M7 "Card arms, each on the same quarter of the training clusters (one draw with known probability, shared by
  all)"; M6 point 1 "every training job is one process on one card". MH 775-776: an arm read against a reference that
  saw other data mixes the removed decision with the data.
- Code: mb-GMODEL `filefind/graph/model/jobs.py` line 85, `pool = tuple(training_clusters)` with no canonical order,
  then `draw_uniform` (mb-ROWS `rows/draw.py` lines 40-52) picks by index; lines 95-102 (`clusters_of`) check only that
  the quarter has `n` clusters and lies inside the pool. Nothing writes the drawn clusters to a file (M2 has its one fold
  file; the quarter has none), and `test_every_quarter_job_reads_the_one_draw` passes one `Quarter` object to every job
  in one process and asserts only that the same pool tuple and seed give the same draw.
- Run (`_review/e1.py`, part E4: 40 clusters, k 10, seed 17; then a pool built as a Python set, drawn in three processes
  with hash seeds 1, 2, 3):
  ```
  same seed, pool reversed: same clusters False | shared 0 of 10
  clusters_of accepts the other order's quarter: True
  a pool handed over as a set, drawn in three processes with seed 17: 3 different quarters
  ```
- Why breaking: the reference and seven arms run as separate processes on rented cards; each needs the quarter, and
  the only route the code gives is to draw it again. Any caller whose pool order differs between processes (a set, a
  dict built in another order, another file) trains each arm on another quarter, and nothing raises. Every arm's
  reading against the reference is then void, after the card hours are spent. Not handed back (mb-GMODEL point 11 hands
  back k and the quarter's weights only).

### B3. M13's sampling never runs for a question with a start file, so the first-stage arm "linear without the sampling correction" is the linear stage itself

- Spec: M13 point 4 "Every candidate with a non-zero column in blocks A to E or a name match is taken whole. Of the
  rest each file is kept independently with probability min(1, 200 / their number)"; M7 first-stage arm "the linear
  stage without M13's sampling correction (it scores lower per validation repository, MH 664)"; M13 "Refuted if. The
  linear stage without the correction scores the same per validation repository".
- Code: `first_stage/stage.py` lines 42-48 (`taken_whole`, blocks A to E) as the spec says; block E's folder-tree walk
  (`columns/view.py` lines 173-191, every file joined to the root folder; `columns/blocks.py` lines 256-276) gives every
  file a finite hop count and a positive mass whenever a start set is not empty.
- Run (`_review/e2.py`: a synthetic tree of 300 files in 30 folders, no code links, 30 two-file commits, a change
  question with one start file; `_review/e1.py` on the unit's fixture, the rows as `select_rows` draws them, no
  `with_sampled`, the test's own linear settings):
  ```
  whole blocks ABCDE | candidates 300 taken whole 300 | rows 300 sampled 0 pi [np.float64(1.0)]
  whole blocks ABCD | candidates 300 taken whole 68 | rows 276 sampled 207 pi [np.float64(0.8658), np.float64(1.0)]
  E.change.folder.hops finite: 300 of 300 | E.change.all.mass > 0: 300
  q1 rows 5 sampled 0 pi<1 0
  q3 rows 6 sampled 0 pi<1 0
  linear vs linear-without-correction on the fixture's own rows: w equal True | recall@200 1.0 1.0 | train loss 3.067005357115831 3.067005357115831
  ```
- Why breaking: on every change and error question, and every task-words question that names a file, the two arms are
  the same fit, so the arm's prediction fails and M13's "Refuted if" fires by construction: he would read that the
  correction does nothing when the sampler never sampled. The same rule makes a question's linear rows every file of
  its tree (5,102 codes each on the fixture's manifest), not about 200 plus the related ones, which M13's disk count
  will show but not explain. The fact is handed back (mb-GCOL point 12); what it does to the arm, to M13's refutation and
  to the rows' size is not said there. Which rule replaces "blocks A to E" is the coordinator's, not decided here.

## For the end (one line each)

- E1 `first_stage/trees.py` line 46: the trees trained without the offset as their starting score (`init_score`
  removed from the training set, kept at scoring; M13 point 4, RK mb-GCOL point 3) is caught by no test: the four
  first-stage test files (`test_zero_learned_part_offset_order`, `test_first_stage_arms`, `test_weights_used`,
  `test_recall_report`) give `13 passed in 10.81s` (baseline `13 passed in 12.04s`).
- E2 `first_stage/trees.py` line 71: the validation set's `init_score` removed, so the trees stop on recall of their
  own part without the offset, is caught by no test: `13 passed in 11.05s` (`test_the_stop_reads_the_offset_plus_the_trees`
  characterises the library on a Dataset of its own, not `fit_trees`' one).
- E3 `graph/model/loss.py` line 26: never-negatives put back into the hybrid's denominator (`wrong = fm & ~right`)
  passes the row's only test that calls the loss, `test_permutation_padding_invariance` (`10 passed, 1 warning in
  8.41s`); the unit's own `test_loss_right_files_and_weights.py` catches it (`2 failed, 3 passed`) but is not one of the
  row's seven commands, so a landing would not run it.
- E4 The seam of point 9, field by field: what matches as built is the offset (mb-GCOL `offset`, finite on all three
  fixture questions), the start weights (mb-ROWS `prepare.py` lines 158-159 in `START_KINDS` order, as
  `config.START_KINDS`), the sizes (200 files, 99 commits on both sides), the question kinds and the code-link names
  (`links.DIRECTED`); no code outside mb-GMODEL's own folder and tests imports `filefind.graph.model` (a grep for
  its imports finds none), so nothing builds its `QuestionInput`; `tokens.parquet` holds no columns, offset, vectors, edges, constants
  or pairs, and the linear shard holds codes only for the drawn rows of training questions; mb-GCOL's forms hold NaN
  (348, 546 and 624 entries on q1, q2, q3) and `check_question` raises on NaN, so that half of the seam fails loudly.
- E5 `graph/model/batch.py` lines 37 and 74 (`rel_const` [19]) and the edges' relation column are positions in
  `RELATIONS` (code links at 6-15), while mb-GCOL's kinds and its `H.deg.*` columns come in `LINK_KINDS` order (code
  links at 0-9, folder sibling 10, joint change 11); `check_question` checks only length and sign, so a vector written
  in the other order passes silently (a name-keyed input would raise). Whoever builds point 9 meets this.
- E6 The question-to-file constants by M11's words (mean in-degree over files alive) are start files in the tree over
  files alive: on q1 0.1667 (change) and 0.5000 (named), edge weights 6.0 and 2.0 (`_review/e1.py`, part E6); at 20,000
  files and 2 start files the weight would be 10,000 [arithmetic], a sum that grows with the repository, which is what
  the division is there to prevent (N 7.1). mb-GMODEL point 2 hands back that this constant depends on the start set;
  the scale is not said.
- E7 The row check "as of the question's moment" is held by mb-ROWS' cut (`timecut.cut_replay`) before the store is
  built, not by mb-GCOL: `view.history` reads every event of the store and counts one dated after the moment at age 0,
  full weight (handed back, mb-GCOL point 18); the fixture's stores hold no such commit, so the as-of test cannot see it.

## Counts

Statements broken: 3 (E1, E2, E3); caught by the row's tests: 0; not caught: 3 (E3 caught only by a test outside the
row). Runs that are not breaks: 3 (`e1.py`, `e2.py`, `e3.py`), behind B1, B2, B3, E4 and E6. The scratch copy was
restored after each break (`git checkout --` of the one file; `git status --short` showed only `_review/`).

## Not checked

The pair features, the per-repository constants, the edges and the vectors themselves (not built: mb-ROWS point 9);
whether the global batch the caller will build mixes repositories (B1 is shown for batches of one repository and
stated for the general case); LightGBM's per-row weights inside lambdarank beyond the builder's characterisation (mb-GCOL
point 13); the fold file and the cross-fit's disjointness (mb-MERGE's); block-by-block definitions of M1 beyond the
brute-force test (whose recount encodes the same readings: start weights in every sum, point 1); the big form's memory
and the dense [B, 300, 300, pair_dim] pair tensor on a card; any real repository; nothing ran on the card. The
remaining six mb-GMODEL row files were not re-run (no file under `filefind/graph/` changed since their landing run).


Scratch copy removed after the last run (`git -C C:/model-build/repo worktree remove --force C:/model-build/reviews/mb-GCOL`: removed; `worktree list` shows it no more).

DONE
