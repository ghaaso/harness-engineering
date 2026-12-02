"""The LightGBM weight check (spec M2 point 6; RK 4.2, 7 mb-MERGE point 3; "What stays to be measured": how LightGBM
spreads row weights, the fixture, at the merge unit's landing).

M2 point 6: question weights (M9) reach LightGBM as row weights; a fixture check decides whether the library then gives
each question its intended share: "a question whose rows are duplicated must gain exactly the share its weight says".
`row_weight_check` measures that share where it is made, in the one tree's leaf sums of gradient and hessian.

The breaks these catch: weights not handed to LightGBM, or handed per row in a way that is not the question's weight
over its kind's total; weights handed while the group sizes or row order no longer match (RK 4.1); a library whose
weighted share departs from duplication (then the fit must not go on with row weights: it raises).
Also measured and printed, not asserted (a fact for the notes): with ltr.py's settings, the whole model fitted with a
question at weight 2 against the same question written twice.

The last test is the repair of B1 (review `mb-ROWS-REVIEW.md`; M13 point 1, M8 point 1): the files mb-ROWS's guard names
are never wrong rows of the merge's fit. It sits in this file, the one about the rows the fit hands the library, so that
every landing runs it (the landing runs the row's six files only).
"""
import types

import numpy as np
import pytest

from mergefx import merge_question
from filefind.labels.carry import MASKED, RIGHT, FileLabel
from filefind.merge import fit as F
from filefind.merge.features import CHANNELS, MergeError, merge_table
from filefind.rows.guard import guard


def test_a_weighted_question_gains_the_share_of_its_duplicate():
    c = F.row_weight_check()
    print({k: c[k] for k in ("relative_difference_duplicated", "relative_difference_once")})
    print("leaves (value, sum of hessians): weighted", c["weighted"], "duplicated", c["duplicated"], "once", c["once"])
    assert c["relative_difference_duplicated"] < 1e-6       # weight 2 = written twice, leaf by leaf
    assert c["relative_difference_once"] > 1e-3             # and weight 2 is not weight 1: the fixture can see it
    assert c["passes"]
    # A's rows weigh twice in the sum of hessians of each leaf: the weighted leaves hold more than the once leaves
    for side in ("left_child", "right_child"):
        assert c["weighted"][side][1] > c["once"][side][1]


def _tables(seed, n, n_files=30, prefix="m"):
    rng = np.random.default_rng(seed)
    out, lists = {}, {}
    for i in range(n):
        t, li = merge_question(rng, f"{prefix}{i // 4}r0/q{i}", n_files, 2)
        out[t.question_id], lists[t.question_id] = t, li
    return out, lists


def _fit(train, weights, valid, vlists, **kw):
    cluster_of = {q: q.split("r")[0] for q in train}
    return F.fit_merge("merge v0", train, weights, cluster_of, valid, vlists, {q: 1.0 for q in valid},
                       channels=CHANNELS, truncation_level=kw.pop("T", 12), num_leaves=7, learning_rate=0.1,
                       budget=4000, **kw)


def test_the_merge_hands_each_row_its_question_weight():
    train, _ = _tables(1, 40)
    valid, vlists = _tables(2, 10, prefix="v")
    weights = {q: (i % 3 + 1) / 7.0 for i, q in enumerate(sorted(train))}    # three different question weights
    fit = _fit(train, weights, valid, vlists)
    ds = fit.booster.train_set
    sizes = [len(train[q].candidates) for q in sorted(train)]
    assert list(ds.get_group()) == sizes                                       # group sizes in sorted question order
    want = np.concatenate([np.full(len(train[q].candidates), weights[q]) for q in sorted(train)])
    assert np.array_equal(ds.get_weight(), want.astype(np.float32))           # every row: its question's weight
    # (the library keeps row weights in 32 bits: a relative rounding of at most 6e-8)
    labels = np.concatenate([[c in train[q].right for c in train[q].candidates] for q in sorted(train)])
    assert np.array_equal(ds.get_label(), labels.astype(float))
    assert fit.report["weight_check"]["passes"]
    # the order the questions are handed in changes nothing: rows are sorted by question before grouping (RK 4.1)
    shuffled = dict(reversed(list(train.items())))
    fit2 = _fit(shuffled, weights, valid, vlists)
    t = next(iter(valid.values()))
    assert np.array_equal(F.merge_scores(fit, t), F.merge_scores(fit2, t))


def test_a_failed_check_stops_the_fit(monkeypatch):
    train, _ = _tables(1, 8)
    valid, vlists = _tables(2, 4, prefix="v")
    monkeypatch.setattr(F, "row_weight_check", lambda: {"passes": False})
    with pytest.raises(MergeError):
        _fit(train, {q: 1.0 for q in train}, valid, vlists)


def test_measured_whole_model_with_ltr_settings():
    """A fact for the notes: with ltr.py's settings (at least 20 rows a leaf, row bagging), one question at weight 2
    against the same question written twice, 100 trees each."""
    import lightgbm as lgb
    train, _ = _tables(3, 40)
    qs = sorted(train)
    params = F.merge_params(12, 7, 0.1)

    def model(tabs, w):
        X = np.vstack([t.X for t in tabs])
        y = np.concatenate([[c in t.right for c in t.candidates] for t in tabs]).astype(float)
        d = lgb.Dataset(X, y, group=[len(t.candidates) for t in tabs], weight=np.concatenate(w),
                        categorical_feature=[24], free_raw_data=False)
        return lgb.train(params, d, num_boost_round=100)

    tabs = [train[q] for q in qs]
    w2 = [np.full(len(t.candidates), 2.0 if i == 0 else 1.0) for i, t in enumerate(tabs)]
    dup = [tabs[0]] + tabs
    w1 = [np.ones(len(t.candidates)) for t in dup]
    a, b = model(tabs, w2), model(dup, w1)
    X = np.vstack([t.X for t in tabs])
    d = float(np.max(np.abs(a.predict(X, raw_score=True) - b.predict(X, raw_score=True))))
    print(f"ltr.py settings, 100 trees: weight 2 against written twice, largest score difference {d:.4f}")
    assert np.isfinite(d)


def _label(qid, path, status, incidental):
    """One file label of mb-LABEL's carry; the guard reads the status and the path at the base commit."""
    return FileLabel(qid, path, None, "M", incidental, status, "lb0", "b0", path, path, (), ())


def test_the_fit_keeps_the_guard_s_files_out_of_the_wrong_rows():
    """B1's four-file case (spec M13 point 1, M8 point 1; merge v0 is a trained stage, M2 point 1). Worked by hand:

    Question g0r0/q0 of the merge-fit group, a change question; every channel returns all four of its files, so its
    candidates in path order are poetry.lock, src/other.py, src/own.py, src/right.py.
      src/right.py  a right file (mb-LABEL status right)              -> a positive row, label 1
      src/own.py    the question's own file (its patch's diff header) -> never a negative (M13 point 1): no row
      poetry.lock   an incidental row's file (status masked)          -> neither positive nor negative (M8 point 1): no row
      src/other.py  none of these                                      -> a wrong row, label 0
    mb-ROWS's guard on the merge-fit group (later history is read on the training group only) holds right, own and
    incidental files: {src/right.py, src/own.py, poetry.lock}. So the fit trains on 2 of the question's 4 rows,
    src/other.py then src/right.py with labels 0 and 1, each at the question's weight 0.5, and keeps 2 rows out. As
    landed, all four were stacked with labels 0, 0, 0, 1 (the review's run). At use nothing is guarded (M13 point 6):
    the merge still ranks all four files. The table cannot be made without the set: no default, so no empty one."""
    qid = "g0r0/q0"
    question = types.SimpleNamespace(question_id=qid, asked_at="2025-03-05T10:00:00Z",
                                     patch="diff --git a/src/own.py b/src/own.py\n--- a/src/own.py\n+++ b/src/own.py\n"
                                           "@@ -1 +1 @@\n-x = 1\n+x = 2\n")
    g = guard(question, [_label(qid, "src/right.py", RIGHT, "none"), _label(qid, "poetry.lock", MASKED, "lockfile")],
              "merge_fit")
    assert g.files == {"src/right.py", "src/own.py", "poetry.lock"}         # the premise: the guard's three sets
    scores = {c: {"poetry.lock": 0.5, "src/other.py": 1.0, "src/own.py": 3.0, "src/right.py": 2.0} for c in CHANNELS}
    with pytest.raises(TypeError):
        merge_table(qid, "change", scores, CHANNELS, g.right)                # the set is a required argument
    with pytest.raises(MergeError):
        merge_table(qid, "change", scores, CHANNELS, g.right, None)
    t = merge_table(qid, "change", scores, CHANNELS, g.right, g.files)
    assert t.candidates == ("poetry.lock", "src/other.py", "src/own.py", "src/right.py")

    train, _ = _tables(1, 40)
    valid, vlists = _tables(2, 10, prefix="v")
    train[qid] = t
    weights = {q: 1.0 for q in train}
    weights[qid] = 0.5
    fit = _fit(train, weights, valid, vlists)
    ds = fit.booster.train_set
    qs = sorted(train)
    sizes = list(ds.get_group())
    lo = sum(sizes[:qs.index(qid)])
    hi = lo + sizes[qs.index(qid)]
    rows = ds.get_data()[lo:hi]
    files = [t.candidates[next(i for i in range(len(t.candidates)) if np.array_equal(t.X[i], x))] for x in rows]
    assert list(zip(files, ds.get_label()[lo:hi].tolist())) == [("src/other.py", 0.0), ("src/right.py", 1.0)]
    assert ds.get_weight()[lo:hi].tolist() == [0.5, 0.5]
    assert sizes == [2 if q == qid else len(train[q].candidates) for q in qs]     # no other question loses a row
    assert fit.report["train_rows"] == sum(sizes) and fit.report["train_rows_never_negative"] == 2
    assert sorted(F.merge_order(fit, t)) == list(t.candidates)                    # at use all four are ranked
