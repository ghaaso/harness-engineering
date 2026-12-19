"""Cross-fitting of the graph family's first stages and their frozen top lists (plan row C20; spec M2 point 3, M10;
RK 6.1-6.4, 7 mb-MERGE points 1-2).

For each fold k of the fold file the stage is fitted on the training questions of the other folds and scores the
questions of fold k: out-of-fold scores. Before every fit `folds.check_disjoint` asserts that no cluster of the scored
part is in the fitting part. The fit on all five folds scores the other groups. A training question's frozen top 200
and top 16 come from its out-of-fold scores, any other question's from the full fit (spec M2 point 3, M10): the
order is mb-GCOL's `ranked` (score, highest first, ties by mb-EVAL's tie key).

The full fit's scores on the training questions themselves are kept as a diagnostic only (RK 7 mb-MERGE point 1: an
out-of-fold measure equal to the in-sample one means the folds leak); they are never frozen.
Reports: recall at 200 and at 16 of every fit (mb-GCOL `report`), over the questions with a right file, with the
count of those without one (RK 7 mb-MERGE point 4).
"""
from __future__ import annotations

import dataclasses

from filefind.graph.first_stage.stage import ranked, report

from .folds import FoldError, check_disjoint

TOP_LIST = 200   # M10, M11: the hybrid, model B and the arms read the top 200
TOP_READ = 16    # M10 (CP 109, 193): the graph family's reader reads the top 16


@dataclasses.dataclass(frozen=True)
class CrossFit:
    name: str
    oof: dict          # training question -> its out-of-fold scores
    oof_fold: dict     # training question -> the fold it was scored in
    folds: dict        # fold -> {"fit_clusters", "scored_clusters", "fit_questions", "scored_questions", "report"}
    full: object       # the fit on all training questions (None for a split that freezes nothing)
    other: dict        # question of another group -> scores of the full fit
    in_sample: dict    # training question -> scores of the full fit (diagnostic only)
    reports: dict


def split_fold(fold: int, question_fold: dict) -> tuple:
    """(fitting questions, scored questions) of one fold, each sorted."""
    return (sorted(q for q, f in question_fold.items() if f != fold),
            sorted(q for q, f in question_fold.items() if f == fold))


def recall_report(name: str, tables, scores: dict) -> dict:
    with_right = [t for t in tables if t.right]
    out = report(name, with_right, lambda t: scores[t.question_id]) if with_right else {"fit": name, "questions": 0}
    out["questions_without_right"] = len(tables) - len(with_right)
    return out


def cross_fit(name: str, fit, score, rows: dict, tables: dict, question_fold: dict, cluster_of: dict,
              other_tables: dict | None = None, full: bool = True) -> CrossFit:
    """`fit(list of Rows) -> model`; `score(model, QuestionTable) -> scores`. `rows`: {question: Rows} of the training
    questions that give a training pair; `tables`: {question: QuestionTable} of every training question (each scored
    out of fold); `question_fold`, `cluster_of`: from `folds.question_folds`. `full=False` for the second split: no
    full fit, nothing for other groups."""
    if set(question_fold) != set(tables):
        raise FoldError("every training question needs a fold and a table, and only those")
    if set(rows) - set(tables):
        raise FoldError(f"rows of questions with no table: {sorted(set(rows) - set(tables))[:5]}")
    oof, oof_fold, folds = {}, {}, {}
    for k in sorted(set(question_fold.values())):
        fitting, scored = split_fold(k, question_fold)
        fit_c, scored_c = check_disjoint(fitting, scored, cluster_of)
        train = [rows[q] for q in fitting if q in rows]
        if not train:
            raise FoldError(f"fold {k}: no training pair outside it")
        model = fit(train)
        for q in scored:
            oof[q], oof_fold[q] = score(model, tables[q]), k
        folds[k] = {"fit_clusters": fit_c, "scored_clusters": scored_c, "fit_questions": len(train),
                    "scored_questions": len(scored),
                    "report": recall_report(f"{name} fold {k} out of fold", [tables[q] for q in scored], oof)}
    reports = {"out_of_fold": recall_report(f"{name} out of fold", [tables[q] for q in sorted(tables)], oof)}
    model_all, other, in_sample = None, {}, {}
    if full:
        model_all = fit([rows[q] for q in sorted(rows)])
        in_sample = {q: score(model_all, t) for q, t in sorted(tables.items())}
        reports["in_sample"] = recall_report(f"{name} full fit in sample (diagnostic)",
                                             [tables[q] for q in sorted(tables)], in_sample)
        for q, t in sorted((other_tables or {}).items()):
            if q in tables:
                raise FoldError(f"{q} is a training question; the full fit scores only the other groups")
            other[q] = score(model_all, t)
        if other:
            reports["full_fit_other_groups"] = recall_report(f"{name} full fit", [other_tables[q] for q in other],
                                                             other)
    return CrossFit(name, oof, oof_fold, folds, model_all, other, in_sample, reports)


def first_stage(arm, valid_tables, entries, *, linear, trees):
    """(fit, score) of one of mb-GCOL's first-stage arms: the linear stage or the trees arm, stopping on recall at 200
    on the validation questions (spec M2 point 5)."""
    from filefind.graph.first_stage.arms import fit_arm, scorer

    def fit(rows):
        return fit_arm(arm, rows, valid_tables, entries, linear=linear, trees=trees)

    def score(model, t):
        return scorer(model, entries, arm)(t)
    return fit, score


def top_lists(cf: CrossFit, tables: dict) -> dict:
    """{question: {"top_200", "top_16", "source"}}: out of fold for a training question, the full fit otherwise."""
    out = {}
    for q, t in sorted(tables.items()):
        if q in cf.oof:
            s, src = cf.oof[q], f"out of fold {cf.oof_fold[q]}"
        elif q in cf.other:
            s, src = cf.other[q], "full fit"
        else:
            raise FoldError(f"{q}: no score from this cross-fit")
        order = ranked(t, s)
        out[q] = {"top_200": order[:TOP_LIST], "top_16": order[:TOP_READ], "source": src}
    return out
