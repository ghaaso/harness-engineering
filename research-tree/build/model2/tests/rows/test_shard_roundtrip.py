"""A shard read back equals what was written (plan row C64; spec M13's units line; CP 269-272: examples written and
pre-tokenized into arrays; M1: rows stored as 8-bit codes, edges fitted on the training group only; D 6.4).

The breaks these catch: a table or shard row that differs from the question's rows (a field dropped, rows reordered,
a list's order lost, a negative's tokens put under another example); token ids cut or padded wrongly; codes that do
not follow the edges (a value one bin off, a missing value coded as a bin); edges fitted with rows of another group;
two writes of the same pass that differ (rows are reproduced from the seed); a second write over the first.
"""
import math

import numpy as np
import pytest

from filefind.rows.codes import encode, fit_edges
from filefind.rows.guard import RowsError
from filefind.rows.store import write_rows

from .conftest import run_pass


def test_tables_read_back_equal_the_rows_written(passed):
    rd = passed.read
    want_r = [(q.question_id, i, e.positive, list(e.negatives), list(e.p), e.pool_size)
              for q in passed.rows.values() for i, e in enumerate(q.retriever)]
    assert [(r["question_id"], r["example"], r["positive"], r["negatives"], r["p"], r["pool_size"])
            for r in rd["retriever"]] == want_r
    counts = {}
    for q in passed.rows.values():
        for e in q.retriever:
            counts[e.positive] = counts.get(e.positive, 0) + 1
    assert [r["positive_count"] for r in rd["retriever"]] == [counts[r["positive"]] for r in rd["retriever"]]
    want_i = [(q.question_id, it.span_id, it.file, it.label, it.p, fd, c.question, c.path,
               "" if fd else c.facts, c.code)
              for q in passed.rows.values() for it, c, fd in zip(q.reader, q.contents, q.facts_dropped)]
    assert [(r["question_id"], r["span_id"], r["file"], r["label"], r["p"], r["facts_dropped"], r["question"],
             r["path"], r["facts"], r["code"]) for r in rd["reader"]] == want_i
    want_l = [(q.question_id, f, int(q.linear.rows.label[j]), float(q.linear.rows.pi[j]))
              for q in passed.rows.values() for j, f in enumerate(q.linear.files)]
    assert [(r["question_id"], r["file"], r["label"], r["pi"]) for r in rd["linear"]] == want_l
    commits = [(q.question_id, c.sha, c.committer_time) for q in passed.rows.values() for c in q.commit_tokens]
    assert [(t["question_id"], t["sha"], t["committer_time"]) for t in rd["tokens"] if t["token"] == "commit"] == \
        commits
    assert len(want_r) > 10 and len(want_i) > 50 and len(want_l) > 50 and len(commits) > 5     # not vacuous


def test_the_retriever_shard_reads_back_the_tokens_written(passed):
    sh = passed.read["retriever_shard"]
    rows = passed.read["retriever"]
    assert len(sh) == len(rows)
    text = {q: p.question.text for q, p in passed.preps.items()}
    for i, e in enumerate(rows):
        r = sh.rows([i])
        span_text = passed.preps[e["question_id"]].span_text
        want_q = passed.tok.encode(text[e["question_id"]])
        assert int(r["q_len"][0]) == len(want_q)
        assert r["q_ids"][0].tolist() == want_q + [0] * (2048 - len(want_q))
        want_p = passed.tok.encode(span_text[e["positive"]])
        assert r["pos_ids"][0].tolist()[: len(want_p)] == want_p and not r["pos_ids"][0][len(want_p):].any()
        for j, s in enumerate(e["negatives"]):
            want_n = passed.tok.encode(span_text[s])
            assert r["neg_ids"][0][j].tolist()[: len(want_n)] == want_n and not r["neg_ids"][0][j][len(want_n):].any()
        assert not r["neg_ids"][0][len(e["negatives"]):].any()


def test_the_linear_shard_reads_back_the_codes_of_the_rows(passed):
    sh = passed.read["linear_shard"]
    rows = passed.read["linear"]
    assert len(sh) == len(rows)
    X = np.concatenate([q.linear.rows.X for q in passed.rows.values()])
    allrows = sh.rows(range(len(sh)))
    order = list(passed.rows)
    for i, r in enumerate(rows):
        assert allrows["b"][i] == r["b"] and allrows["label"][i] == r["label"] and allrows["pi"][i] == r["pi"]
        assert order[allrows["question"][i]] == r["question_id"]
        for j, x in enumerate(X[i]):
            e = passed.edges[j]
            want = 0 if math.isnan(x) else 1 + sum(1 for v in e if v <= x)     # by the definition, a plain count
            assert allrows["codes"][i, j] == want
    assert allrows["codes"].dtype == np.uint8


def test_codes_by_hand_and_edges_from_the_training_rows_only():
    # 8 training values 1..8, 4 bins: the empirical quantile at 1/4, 2/4, 3/4 is the smallest value whose share of
    # values at or below it reaches q: 2 (2/8), 4 (4/8), 6 (6/8)
    train = np.arange(1, 9, dtype=np.float64).reshape(-1, 1)
    e = fit_edges(train, n_bins=4)
    assert e[0].tolist() == [2.0, 4.0, 6.0]
    assert encode(np.array([[1.0], [3.0], [4.5], [5.0], [7.0], [100.0], [-5.0], [np.nan]]), e)[:, 0].tolist() == \
        [1, 2, 3, 3, 4, 4, 1, 0]
    # a flag column: edges 0 and 1, two codes in order (1 + one edge at or below 0; 1 + two at or below 1)
    f = fit_edges(np.array([[0.0], [1.0], [0.0], [1.0]]))
    assert encode(np.array([[0.0], [1.0]]), f)[:, 0].tolist() == [2, 3]
    with pytest.raises(RowsError):
        encode(np.array([[np.inf]]), e)


def test_the_pass_takes_edges_from_its_training_group(standin, passed, tmp_path):
    train_X = np.concatenate([q.linear.rows.X for q in passed.rows.values()])
    assert all(q.group == "train" for q in passed.rows.values())
    assert [x.tolist() for x in passed.edges] == [x.tolist() for x in fit_edges(train_X)]
    # a validation pass is coded with the training edges, not with edges of its own
    i1 = [q for q in standin.fixture.tables["questions"] if q.question_id == "gh-0/I1/1"]
    v = run_pass(standin, tmp_path / "v", questions=i1, group="valid", edges=passed.edges)
    own = fit_edges(v.rows["gh-0/I1/1"].linear.rows.X)
    assert [x.tolist() for x in own] != [x.tolist() for x in passed.edges]
    got = v.read["linear_shard"].rows(range(len(v.read["linear_shard"])))["codes"]
    assert got.tolist() == encode(v.rows["gh-0/I1/1"].linear.rows.X, passed.edges).tolist()


def test_two_writes_of_one_pass_are_equal_and_a_second_write_is_refused(standin, passed, tmp_path):
    again = run_pass(standin, tmp_path / "again")
    for name in ("questions", "retriever", "reader", "linear", "tokens"):
        assert again.read[name] == passed.read[name]
    for name in ("retriever_shard", "linear_shard"):
        a, b = again.read[name], passed.read[name]
        for f in a.arrays:
            assert np.array_equal(a.arrays[f], b.arrays[f])
    with pytest.raises(RowsError):
        write_rows(passed.out, list(passed.rows.values()), span_text={}, encode_tokens=passed.tok.encode, pad_id=0,
                   len_question=2048, len_span=1024, edges=passed.edges, p_anchors=0.5, p_facts_dropped=0.15)
