"""The merge, the cut, the folds and the frozen lists (unit mb-MERGE; plan rows C17, C18, C20; spec M2, M5, M10).

    t = merge_table(qid, kind, {channel: {file: score}}, CHANNELS, right, g.files)  # the merge's rows (C17); g is
                                                                    # mb-ROWS's guard of the question (M13 point 1)
    merge = fit_merge("merge v0", train, weights, cluster_of, valid, valid_lists, valid_weights, channels=...,
                      truncation_level=..., num_leaves=..., learning_rate=...)       # on the merge-fit group
    freeze_pipeline(root, "merge v0", merge, tables, lists, cluster_of)              # the frozen shortlists (C18)
    ff = make_folds(train_qids, repos, seed); write_folds(path, ff)                  # the one fold file (C20)
    fold, cluster = question_folds(ff, qids, repos)
    cf = cross_fit("linear", *first_stage(arm, valid, entries, linear=..., trees=...), rows, tables, fold, cluster,
                   other_tables)
    freeze_graph(root, "linear", "linear", cf, all_tables)                           # the top 200 and top 16
"""
from .crossfit import TOP_LIST, TOP_READ, CrossFit, cross_fit, first_stage, recall_report, top_lists
from .cut import FROZEN_BUDGET, SPANS_PER_FILE, CutError, Shortlist, cut_list, full_list, share_inside
from .features import CHANNELS, KINDS, MergeError, MergeTable, column_names, merge_table
from .fit import (ListInputs, MergeFit, cut_with, fit_merge, merge_order, merge_params, merge_scores, ndcg_at,
                  row_weight_check, stop_measure, target_loss, training_rows, truncation_from_shortlists)
from .folds import (N_FOLDS, FoldError, FoldFile, FoldLeak, check_disjoint, make_folds, question_folds, read_folds,
                    write_folds)
from .freeze import (FreezeError, freeze_graph, freeze_pipeline, read_shortlists, read_top_lists, write_shortlists,
                     write_top_lists)
