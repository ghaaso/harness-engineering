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
