# Review of mb-ROWS with mb-MERGE (refute, Opus; the group's one review)

Read on `mb/land` at 8a938f8a, in the scratch copy `C:/model-build/reviews/mb-ROWS` (`git status` clean before and
after every break). Limits applied (his word of 2 Dec, 10:15 UTC, as the brief carries it): only faults that would pass
silently or that sit between the two units; the builders' broken copies (8 and 6, listed in their notes) are not
repeated; breaking only if it would change a result he reads or waste card hours. Read: OVERRIDES.md, the two
reference skills, both rows, spec blocks M1, M2, M4, M5, M8, M9, M10, M11, M13 in full, the last sections of
MECHANISMS-DATA.md and MECHANISMS-RANKING.md, all code and tests of both units, the mb-GCOL, mb-LABEL, mb-CHAN and
mb-EVAL functions they call; the builders' notes last.

Baseline, as landed (`MB_COPY=C:/model-build/reviews/mb-ROWS`, the rows' docker command over each unit's test folder):
`28 passed in 6.48s` (rows), `21 passed in 6.65s` (merge).

Counts: 4 statements broken, 0 caught, 4 not caught; 2 spec deviations shown by a run (B1, B2).

## Breaking

### B1. The pipeline's merge trains on the question's own files and incidental files as wrong files; the guard mb-ROWS makes never reaches it

- Spec: M13 point 1 "Never a negative, in any trained stage: ... a span of the question's own files (its patch); a file
  of an incidental row (M8) ... All of these stay out of every denominator and every draw." M8 point 1: "Rows with
  another `incidental` value are neither positives nor negatives in training". Merge v0 is a trained stage (M2 point 1).
- Code: `filefind/merge/fit.py` line 259 (`_stack`): `1.0 if c in t.right else 0.0` for every candidate;
  `features.merge_table` (lines 98-111) and `fit_merge` (lines 295-358) take no never-negative set. Candidates are the
  union of the channels' outputs; L and S rank every span of the store, so a change question's patch files are in it.
- The seam: mb-ROWS builds the guard for every group (`rows/prepare.py` lines 83-86) and applies it to the reader, the
  retriever and the graph family's linear rows (`rows/draw.py` line 139 into mb-GCOL `select_rows`); nothing hands it to
  the merge. The two families' first stages are trained under two rules of what is wrong.
- Run (the merge's own functions, network off, the build's image):
  ```
  B1 merge training labels: [('poetry.lock', 0.0), ('src/other.py', 0.0), ('src/own.py', 0.0), ('src/right.py', 1.0)]
  B1 fit_merge takes: ['name', 'train', 'weights', 'cluster_of', 'valid', 'valid_lists', 'valid_weights', 'channels', 'truncation_level', 'num_leaves', 'learning_rate', 'budget', 'max_trees', 'min_trees', 'patience']
  ```
  (`src/own.py` the patch's file, `poetry.lock` an incidental row's file: both label 0.)
- Why breaking: merge v0 cuts every frozen shortlist (train, valid, calib), so its fit decides what both pipeline
  readers train on and what the 7:30 reading reads, and the family comparison carries a labelling difference. No test
  can see it: the merge fixtures (`tests/merge/mergefx.py` `merge_question`) hold no own or incidental file. Not handed
  back in either builder's notes.

### B2. The graph family's reader items: positives only among the spans read, where M4 says all right spans of the 16 files

- Spec M4: "Its training items are all right spans of the 16 files and 12 wrong spans drawn from the spans read".
- Code: `rows/draw.py` lines 109-123: one list serves both; positives are `[s for s in lst if s in right]`, wrong ones
  are drawn from the same list; the docstring and the notes (point 5) pass "the 16 files' two best spans" for the graph
  family. A right span that is not among its file's two best is then never a positive; passing every span of the 16
  files instead draws wrong spans that are never read. Neither call gives M4's items; no test covers this call.
- Run:
  ```
  B2 items (two best spans per file read; right span a#3 is a.py's third): [('b#1', 0), ('b#2', 0)]
  ```
  (M4 gives `a#3` as a positive; the question trains on wrong spans only.)
- Why breaking: it changes what the graph family's 150 M reader trains on, a result of the family comparison. The
  builder read point 5 as settled, so it is not handed back.

## For the end (one line each)

- E1 `rows/order.py` line 235: `loss_weight = weight / kind_total` is right, but the rows fixtures have one repository,
  so every kind's total is 1 and dropping the division passes: broken copy `28 passed in 6.21s`.
- E2 `merge/fit.py` line 331: the stop measure's weights are untested (every test passes 1.0): `vw` set to ones gives
  `21 passed in 6.78s`.
- E3 `rows/timecut.py` line 166: the cut's `<` made `<=` (a commit dated at the moment kept) gives `4 passed in 2.30s`;
  line 228, `leak_check`'s `>=` made `>`, gives `4 passed in 2.37s`. The check says "at or after"; data that passes the
  contract's check 2 holds no such commit, so no result changes.
- E4 `rows/prepare.py` lines 109-114: `reader_list` and `file_order` are free inputs; nothing reads the frozen lists or
  checks `source` "out of fold" for a training question, so an in-sample top 200 would pass silently into the hybrid's
  tokens. No driver joins the two units yet.
- E5 `rows/prepare.py` line 144 against `merge/crossfit.py` line 66: one rng runs through all of a question's draws, so a
  second call with the frozen list filled in draws another linear sample than the one the cross-fit was handed.
- E6 `rows/store.py` lines 168-170: the linear shard has no question weight (only `linear.parquet` has it).
- E7 `tests/merge/test_rank40_case.py` lines 116-118: "at LightGBM's default truncation 30 ... the move is not seen" is
  true of NDCG@30, not of LightGBM's lambdarank (a pair needs one end in the top T); the real check is T in the booster.
- E8 `merge/crossfit.py` lines 45-49 (mb-GCOL `report`): recall reports are plain means, not M9's weighted measure.
- E9 `merge/freeze.py` lines 154-155: the manifest names no fold file (seed or hash), arm, T or tree count.
- E10 `merge/fit.py` line 313: `set(cluster_of) < set(train)` is a strict-subset test; a partial map raises KeyError at
  line 345, not MergeError (not silent).

## Not checked

The hybrid's M11 inputs (not built; mb-ROWS point 9); the use of `pi` and the question weight inside mb-GCOL's losses
through the cross-fit (mb-GCOL's review group); scikit-learn's shuffled grouped split in the image (its stratum rule is
asserted by `check_folds`); the retriever shard's padding and the span-id scope of `positive_count` (mb-RETR, handed
back); the content cut with the real 150 M tokenizer (not in the image); any real repository.

DONE
