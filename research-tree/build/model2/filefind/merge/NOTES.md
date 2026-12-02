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
