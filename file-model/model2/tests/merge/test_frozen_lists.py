"""The top 200 and top 16 lists are frozen, and so are the pipeline's shortlists (spec M2 points 1 and 3, M5 point 1,
M10; CP 184-189, 269-270: lists frozen before the window, read unchanged by every later stage).

The breaks these catch: a training question's list taken from the full fit's scores (in sample) instead of its
out-of-fold scores; another group's list not from the full fit; a top 16 that is not the first 16 of the top 200; a
list that is written twice, or changed after it was frozen and read back as if unchanged; a shortlist cut by a merge
fitted on the question's own cluster.
"""
import os

import numpy as np
import pytest

from mergefx import all_rows, merge_question, structure, table
from filefind.graph.first_stage.stage import ranked
from filefind.merge import crossfit as CF
from filefind.merge import fit as F
from filefind.merge.cut import full_list
from filefind.merge.features import CHANNELS, MergeError
from filefind.merge.folds import make_folds, question_folds
from filefind.merge.freeze import (FreezeError, freeze_graph, freeze_pipeline, read_shortlists, read_top_lists,
                                   write_shortlists, write_top_lists)


def _tables(rng, qids, n=230):
    out = {}
    for q in qids:
        X = rng.normal(size=(n, 3))
        right = rng.choice(n, 3, replace=False)
        X[right, 0] += 1.0
        cands = [f"src/g{i:03d}.py" for i in range(n)]
        out[q] = table(q, cands, X, {cands[i] for i in right})
    return out


def _fit(rows):
    """A stand-in first stage: the difference of the right and wrong rows' means, fitted on the rows handed in."""
    X = np.vstack([r.X for r in rows])
    y = np.concatenate([r.label for r in rows])
    return X[y == 1].mean(axis=0) - X[y == 0].mean(axis=0)


def _tamper(d):
    p = os.path.join(d, "lists.jsonl")
    with open(p, "rb") as fh:
        body = bytearray(fh.read())
    body[body.index(b"src/") + 5] ^= 1                     # one character of one path
    with open(p, "wb") as fh:
        fh.write(bytes(body))


def test_top_lists_are_out_of_fold_and_frozen(tmp_path):
    rng = np.random.default_rng(16)
    repos, qids = structure({"s0": [2] * 5, "s1": [2] * 5})
    vrepos, vqids = structure({"s0": [2], "s1": [2]}, group="valid", prefix="v")
    tables, valid = _tables(rng, qids), _tables(rng, vqids)
    fold, cluster = question_folds(make_folds(qids, repos, seed=7), qids, repos)
    cf = CF.cross_fit("stand-in", _fit, lambda w, t: t.X @ w, {q: all_rows(t, 1.0) for q, t in tables.items()},
                      tables, fold, cluster, other_tables=valid)
    lists = CF.top_lists(cf, {**tables, **valid})
    differs = 0
    for q, t in tables.items():
        assert lists[q]["top_200"] == ranked(t, cf.oof[q])[:200]
        assert lists[q]["source"] == f"out of fold {fold[q]}"
        differs += lists[q]["top_200"] != ranked(t, cf.in_sample[q])[:200]
    assert differs > 0                                      # the in-sample lists are other lists: they are not used
    for q, t in valid.items():
        assert lists[q]["top_200"] == ranked(t, cf.other[q])[:200] and lists[q]["source"] == "full fit"
    for v in lists.values():
        assert len(v["top_200"]) == 200 and v["top_16"] == v["top_200"][:16]
    d = freeze_graph(str(tmp_path), "linear v0", "linear", cf, {**tables, **valid})
    meta, back = read_top_lists(str(tmp_path), "linear v0")
    assert meta == {"stage": "linear"} and back == lists
    with pytest.raises(FreezeError):
        write_top_lists(str(tmp_path), "linear v0", lists, stage="linear")
    bad = {q: dict(v, top_16=v["top_200"][1:17]) for q, v in lists.items()}
    with pytest.raises(FreezeError):
        write_top_lists(str(tmp_path), "bad", bad, stage="linear")
    _tamper(d)
    with pytest.raises(FreezeError):
        read_top_lists(str(tmp_path), "linear v0")


def test_shortlists_cut_by_the_merge_are_frozen(tmp_path):
    rng = np.random.default_rng(64)
    mk = lambda pre, n: [merge_question(rng, f"{pre}{i // 2}r0/q{i}", 40, 2) for i in range(n)]
    fit_p, valid_p, train_p = mk("m", 12), mk("v", 4), mk("t", 6)
    fit_t = {t.question_id: t for t, _ in fit_p}
    cl = lambda q: q.split("r")[0]
    merge = F.fit_merge("merge v0", fit_t, {q: 1.0 for q in fit_t}, {q: cl(q) for q in fit_t},
                        {t.question_id: t for t, _ in valid_p}, {t.question_id: li for t, li in valid_p},
                        {t.question_id: 1.0 for t, _ in valid_p}, channels=CHANNELS, truncation_level=8,
                        num_leaves=7, learning_rate=0.1, budget=3000)
    shortlists = {}
    for t, li in train_p:
        sl = F.cut_with(merge, t, li, cl(t.question_id), budget=3000)
        assert sl.spans + sl.dropped_spans == full_list(F.merge_order(merge, t), li.spans_best_first,
                                                        li.span_tokens)[0]
        assert sl.tokens <= 3000 and sl.dropped_files                       # the budget binds: files are dropped
        shortlists[t.question_id] = sl
    t, li = fit_p[0]
    with pytest.raises(MergeError):
        F.cut_with(merge, t, li, cl(t.question_id))                           # never a list of its own cluster
    d = freeze_pipeline(str(tmp_path), "merge v0", merge, {t.question_id: t for t, _ in train_p},
                        {t.question_id: li for t, li in train_p}, {t.question_id: cl(t.question_id) for t, _ in train_p},
                        budget=3000)
    meta, back = read_shortlists(str(tmp_path), "merge v0")
    assert meta == {"merge": "merge v0"} and back == shortlists
    with pytest.raises(FreezeError):
        write_shortlists(str(tmp_path), "merge v0", shortlists, merge="merge v0")
    _tamper(d)
    with pytest.raises(FreezeError):
        read_shortlists(str(tmp_path), "merge v0")
