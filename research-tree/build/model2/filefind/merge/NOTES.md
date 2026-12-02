# mb-MERGE notes (plan rows C17, C20, C18; spec M2, M5, M10)

Kept in this unit's own folder (not the copy's root). Written as the work went; the last line is written last.
Copy `C:/model-build/units/mb-MERGE`, branch `mb/u/mb-MERGE`, cut from `mb/land` at a2459301. Scratch:
`C:/model-build/target-mb-MERGE/`. Tests through the lane, network off, `d2-embed-gpu:4` (lightgbm 4.7.0,
scikit-learn 1.9.1, numpy 2.4.6, hypothesis 6.170.27), one container at a time.

## Progress (as the work went)
- test_cut_budget_exact.py: 3 passed in 2.79s (`cut.py`). Left: folds, cross-fitting, merge fit, weight check,
  rank-40 case, frozen lists, broken copies, notes.
- test_folds_disjoint_by_cluster.py: 7 passed in 5.13s (`folds.py`, `crossfit.py`). Left: planted feature, merge
  fit, weight check, rank-40 case, frozen lists, broken copies, notes.
- test_planted_feature_oof.py: 2 passed in 4.12s (in sample 0.959, out of fold 0.293; the control with folds over
  questions 0.959). Left: merge fit, weight check, rank-40 case, frozen lists, broken copies, notes.
- test_lightgbm_weight_check.py: 4 passed in 4.01s (`features.py`, `fit.py`). One tree, nothing that counts rows:
  weight 2 against written twice, relative leaf difference 0.0; against weight 1, 0.275 (the check passes). With
  ltr.py's settings, 100 trees: largest score difference 1.82 (printed, handed back). Left: rank-40, frozen lists.
- test_rank40_case.py: 3 passed in 5.50s (the training target at T = the cut's median files, the stop measure, the
  library given T). Left: frozen lists (`freeze.py`), the package exports, broken copies, notes, final run.
- test_frozen_lists.py: 2 passed in 3.65s (`freeze.py`; the folder: 21 passed in 17.11s). All six landing tests
  exist and pass. Left: one broken copy per check, the notes, the row's six commands as written, the ready marker.

## Read before code (2 Dec 2026)

OVERRIDES.md; the four skills (reference text only; property-based-testing with references/generating.md);
MODEL-BUILD-UNIT.md; the row; the owner's words (MODEL-BUILD-STATE.md head, his word of 10:15 UTC, the seventh top
session's entry for this unit; DATA-CONTRACT-STATE.md); LANDING-NOTES.md; MECHANISMS-RANKING.md in full (its section 7,
mb-MERGE points 1 to 6); spec "Names used here", "The answer in short", "Shortfalls", M2, M5, M10 in full, M9 choice
points 1 to 3, "Changes to the unit list", "What stays to be measured"; INVENTORY A rows C17, C18, C20 and the lines they
cite (PD 246-260, 430-445, 560-568; CP 180-237, 263-290, 350-363, 424-428; MH 674-684, 724-737; DC 214-226); the
handed-back sections of mb-GCOL, mb-ROWS, mb-CHAN; the landed code this builds on (channels, first_stage stage/trees/
arms, labels/weights.py, eval/measure.py and readings.py, rows/draw.py `best_spans`, the contract's repos table) and
`research-tree/build/improve/code/U1/ltr.py`.

## What was built (`research-tree/build/model2/filefind/merge/`)

| file | what |
|---|---|
| `features.py` | C17's rows: `merge_table(qid, kind, {channel: {file: score}}, channels, right)`: candidates = the union of the channels' outputs; per channel rank (ltr.py's 'min' rule), score over the question's best, z-score over the files the channel returned, not-returned flag (NaN values where none); the kind as a categorical code |
| `fit.py` | C17's fit: `merge_params` (mb-GCOL's `LTR_FIXED` = ltr.py's settings; lambdarank, truncation T and `eval_at` [T], normalisation on, metric none); `fit_merge` (rows sorted by question, group sizes from that order, question weights as row weights, `kind` categorical, at most 1000 trees, at least 100, patience 100, stopping on the validation group's weighted share of right files inside the cut at the budget); `row_weight_check` (M2 point 6's fixture; the fit raises if it fails); `target_loss` (1 - NDCG@T, the target the lambdas aim at); `merge_order`; `cut_with` (refuses a question of a cluster the merge was fitted on); `truncation_from_shortlists` |
| `cut.py` | C18: `cut_list`: the files in the merge's order, each with its two best spans, the longest prefix within the budget (215,000 by default); the dropped files, the dropped spans and the files with no span are recorded; `share_inside` |
| `folds.py` | C20's fold file: `make_folds` (StratifiedGroupKFold over the training questions, grouped by cluster, stratified by stratum, 5 folds; every fold holding every stratum asserted); `write_folds` (once) / `read_folds`; `question_folds`; `check_disjoint` (the assertion) |
| `crossfit.py` | C20: `cross_fit` (per fold: the check, then the fit on the other folds, out-of-fold scores; the full fit for the other groups; in-sample scores as a diagnostic only; recall at 200 and 16 reports with the count of questions without a right file); `first_stage` (binds mb-GCOL's linear stage or trees arm); `top_lists` (top 200 and top 16: out of fold for training questions, the full fit elsewhere); `full=False` is the second split (nothing frozen) |
| `freeze.py` | `write_shortlists` / `read_shortlists`, `write_top_lists` / `read_top_lists` (a directory written once, a manifest with the SHA-256 checked on reading); `freeze_pipeline`, `freeze_graph` |

Tests in `research-tree/build/model2/tests/merge/` (`mergefx.py`: repository rows with clusters and strata, tables,
merge questions).

## Broken copies (scratch `C:/model-build/target-mb-MERGE/broken`, one mutation at a time, shown by diff, then restored)

```
planted feature      fold fits trained on every question (crossfit.py)        1 failed, 1 passed
folds disjoint       check_disjoint's cluster test removed (folds.py)         2 failed, 5 passed
weight check         the merge's Dataset without row weights (fit.py)         1 failed, 3 passed
rank-40 case         truncation level and eval_at left at the defaults        3 failed
cut budget exact     a span that does not fit skipped, the cut goes on        2 failed, 1 passed
frozen lists         training lists from the in-sample scores (crossfit.py)   1 failed, 1 passed
```

## Handed back (open in the designs and the specification; each built as the text literally reads, or as a required
argument, and named here)

1. **The truncation level is circular.** M2 point 5: T = the median number of files in the frozen shortlist on the
   merge-fit group; those lists would be cut by merge v0, which needs T before it is fitted, and M2 point 1 cuts the
   lists of the training, validation and calibration groups only. Built: T a required argument;
   `truncation_from_shortlists` gives the median (the higher middle value) of lists handed in. Which lists, cut by
   which order, is open.
2. **The weight check against ltr.py's settings** (M2 point 6; mb-GCOL point 13). As the text reads (the share of
   the gradient) it passes exactly: one tree, nothing that counts rows, weight 2 against written twice: relative leaf
   difference 0.0; against weight 1: 0.275. The whole model under ltr.py's settings (at least 20 rows a leaf, rows
   bagged at 0.8, feature fraction 0.8), 100 trees: a question at weight 2 and the same question written twice differ
   by up to 1.82 in score. Built: row weights; the fit raises if the check fails. Open: whether the model-level
   difference fails the check; the other way (whole questions drawn by weight) is not built, its number of draws and
   replacement not being stated. LightGBM holds row weights in 32 bits.
3. **num_leaves and learning_rate**: ltr.py swept a grid of nine (a sweep, rule 9): required arguments (as mb-GCOL 14).
4. **The stop measure's weights**: the validation group's share of right files inside the budget is a weighted mean
   with a required weight per validation question (M9's measure weights or a plain mean: not stated for a stopping
   point). A validation question whose right files no channel returned counts 0.
5. **Channel G's file score**: mb-CHAN gives G hits and no score (mb-CHAN point 5); the merge takes {file: score} for
   every channel from the caller, G's included. The other channels' file scores are the caller's from mb-CHAN.
6. **The relative columns' edges**: rank ties by ltr.py's 'min' rule; score over the best = 0 when the best is not
   above zero (ltr.py), which S's dot products and P's negative votes can reach; z-score in the population form over
   the files the channel returned, 0 when they are equal. PD 254 says "share of the repository's best"; M2 says the
   question's best (built).
7. **The splitter's samples**: questions grouped by cluster balance question counts, so a fold can miss a stratum
   (asserted, raises); one sample per cluster would guarantee it and balance cluster counts instead. A stratum with
   fewer than five training clusters raises.
8. **The second split**: its seed is the caller's; its recall at 200 is the plain mean over questions with a right
   file (`cross_fit(..., full=False)`, as mb-GCOL point 28).
9. **Which lists are frozen**: the linear stage's (M10, M11) by `freeze_graph`; the trees arm is cross-fitted the same
   way and can be frozen by name; every training question with a table gets lists, with or without a pair.
10. **Files with no span** (a binary file reached by H or P, a path named whole): recorded, never in a list of spans.
11. **"Refuted if" figures**: the reports hold out-of-fold, in-sample and full-fit recall at 200 and 16 per question;
    "the spread between repositories" is not defined.
12. **Not measured**: the cost on a large repository (the stop measure cuts every validation question at every tree;
    H and P can return many files). Nothing ran on the card; no install, no download.

Merge v1 is `fit_merge` on the tuned S and P (mb-POD at 4:20); the merge without channel P is the same call over five
channels; the test group's lists are cut on the PC afterwards with `freeze_pipeline`.

No gate refused a call. Every container `--rm`, network off, one at a time.

## Final run: the row's six commands as written, on commit 0c341840 (nothing uncommitted), through the lane

```
== test_planted_feature_oof         2 passed in 8.23s   exit 0
== test_folds_disjoint_by_cluster   7 passed in 4.06s   exit 0
== test_lightgbm_weight_check       4 passed in 3.91s   exit 0
== test_rank40_case                 3 passed in 4.48s   exit 0
== test_cut_budget_exact            3 passed in 4.66s   exit 0
== test_frozen_lists                2 passed in 3.55s   exit 0
```
The one container of the image left at the end was mb-EVAL's (its copy mounted, auto-remove on), not this unit's.
Left on disk for the end: `C:/model-build/target-mb-MERGE/` (the lane scripts, the broken copy, about 2 MB): remove.
Marked ready after this commit: `C:/model-build/units/_ready/mb-MERGE` (empty).

DONE
