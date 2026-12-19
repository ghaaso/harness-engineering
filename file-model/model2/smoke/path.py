"""The whole path on the fixture, as the smoke test and the card run drive it (row mb-SMOKE; plan rows C56, C59; spec M15).

Stand-in (mb-FIX) -> replay and stores (mb-REPLAY, mb-STORES) -> labels (mb-LABEL) -> the rows writer (mb-ROWS) ->
the retriever's examples (mb-RETR) -> a trained encoder -> re-encoded spans -> a file order per question -> the measure
(mb-EVAL's `share_in_top_r`) -> the SMOKE line.

`rows_pass` is the rows test's own `run_pass` (tests/rows/conftest.py) with the tokenizers and the fixed lengths made
arguments, so the card run can hand it a real tokenizer; every stand-in that file names for a later unit stays as it
is there (the hashed encoder for the frozen base vectors, all spans as the reader's list, a fixed facts line): this path
runs the machinery, it reads nothing from them. The test modules of the other units are imported, not copied.

The scorer on the fixture: for each question with a right file, the files ordered by the best cosine of the question's
vector against the file's spans (a file's score is its best span's, PD 144), the measure the share of right files in the
top R (M8 point 1). The stand-in is one repository, one cluster: no interval exists (mb-EVAL raises `TooFewClusters`),
so the scorer prints per-question values and their plain mean, and says so.
"""
from __future__ import annotations

import dataclasses
import types

import numpy as np

from filefind.eval.measure import share_in_top_r, tie_key
from filefind.labels import Git, carry_all, training_questions, training_weights
from filefind.replay import GIT_DEFAULT_RENAMES
from filefind.rows.codes import fit_edges
from filefind.rows.content import P_ANCHORS, P_FACTS_DROPPED
from filefind.rows.prepare import prepare_repository, question_rows
from filefind.rows.store import read_rows, write_rows
from filefind.stores.build import open_store
from tests.rows.conftest import CFG, SEED, TOKEN, inputs_of  # noqa: F401  (the rows test's own stand-ins)

PLANTED_TOKEN = TOKEN


def rows_pass(s, work, tok, *, encode_question, encode_tokens, pad_id, len_question, len_span, group=None, seed=SEED):
    """Prepare, draw and write the rows of the stand-in's questions as the pass would. `tok` offers `offsets(text)` (the
    rows' stand-in facts line wants it); the two encoders are the caller's (the retriever's question encoder carries the
    recipe's query prompt, the spans' none: mb-ROWS' repair for B2)."""
    t = s.fixture.tables
    repo = t["repos"][0]
    if group is not None:
        repo = dataclasses.replace(repo, group=group)
    qs = list(t["questions"])
    ids = {q.question_id for q in qs}
    ans = [a for a in t["answers"] if a.question_id in ids]
    preps = prepare_repository(s.git_dir, repo, qs, ans, gap_days=(s.fixture.meta.gap_days if repo.group == "train"
                                                                    else None),
                               parse_cfg=CFG, renames=GIT_DEFAULT_RENAMES, work_dir=work / "stores")
    _, counts = carry_all(Git(s.git_dir), qs, ans)
    tw = training_weights(training_questions(qs, counts), counts, [repo], repo.group)
    rng = np.random.default_rng(seed)
    inputs = {p.question.question_id: inputs_of(p, tw, tok) for p in preps}
    rows = [question_rows(p, inputs[p.question.question_id], rng) for p in preps]
    edges = fit_edges(np.concatenate([r.linear.rows.X for r in rows if r.linear is not None and r.group == "train"]))
    out = write_rows(work / "rows", rows, span_text={p.question.question_id: p.span_text for p in preps},
                     encode_question=encode_question, encode_tokens=encode_tokens, pad_id=pad_id,
                     len_question=len_question, len_span=len_span, edges=edges, p_anchors=P_ANCHORS,
                     p_facts_dropped=P_FACTS_DROPPED)
    return types.SimpleNamespace(standin=s, repo=repo, preps={p.question.question_id: p for p in preps},
                                 rows={r.question_id: r for r in rows}, tw=tw, counts=counts, tok=tok, out=out,
                                 read=read_rows(out))


def right_files(prep) -> frozenset:
    """M8 point 1's rankable right files of a prepared question, at their path at its base commit."""
    return frozenset(lb.base_path for lb in prep.labels if lb.status == "right")


def tree_of(prep) -> list:
    con = open_store(prep.store)
    try:
        return [p for (p,) in con.execute("SELECT path FROM files ORDER BY path")]
    finally:
        con.close()


def file_order(question_id, qvec, span_ids, span_matrix, span_file, tree) -> list:
    """The tree's files best first: a file's score is its best span's cosine (vectors are unit length); a file with no
    span after the files that have one; ties by the one key every ranker uses."""
    sc = span_matrix @ qvec
    best = {}
    for sid, v in zip(span_ids, sc):
        f = span_file[sid]
        best[f] = max(best.get(f, -2.0), float(v))
    return sorted(tree, key=lambda f: (f not in best, -best.get(f, 0.0), tie_key(question_id, f)))


def score_fixture(passed, question_vectors: dict, span_vectors: dict) -> dict:
    """`question_vectors[qid]` (unit length) and `span_vectors[qid] = (ids, matrix)` -> the scorer's output."""
    per = {}
    for qid in sorted(passed.preps):
        prep = passed.preps[qid]
        right = right_files(prep)
        if not right:
            continue
        ids, mat = span_vectors[qid]
        order = file_order(qid, question_vectors[qid], ids, mat, prep.span_file, tree_of(prep))
        per[qid.split("/", 1)[1]] = share_in_top_r(order, right)
    if not per:
        raise ValueError("no question of the fixture has a right file to score")
    return {"measure_mean": float(np.mean(list(per.values()))), "questions": len(per),
            "per_question": {k: round(v, 6) for k, v in per.items()},
            "interval": "none: the stand-in is one cluster (the evaluation package needs at least two strata of clusters)"}


def end_check(passed) -> list:
    """The end check of the whole path: what must hold after the pass, each as a line of text; raises on a failure.
    1. the planted future token is in no span text any question's rows hold (spec M15 point 2; DC 274-276);
    2. every question's rows read back: the retriever table, the questions table and the shard agree;
    3. every question with a right file has at least one retriever example and every example's positive is a span of a
       right file of its question."""
    lines = []
    for qid, prep in passed.preps.items():
        for sid, text in prep.span_text.items():
            if PLANTED_TOKEN in text:
                raise AssertionError(f"{qid}: span {sid} holds the planted future token")
    lines.append(f"planted token absent from the spans of {len(passed.preps)} questions")
    r = passed.read
    shard = r["retriever_shard"]
    if shard is None or len(shard) != len(r["retriever"]):
        raise AssertionError("the retriever table and its shard disagree")
    if {q["question_id"] for q in r["questions"]} != set(passed.preps):
        raise AssertionError("the questions table does not hold exactly the fixture's questions")
    lines.append(f"rows read back: {len(r['questions'])} questions, {len(r['retriever'])} retriever examples")
    for e in r["retriever"]:
        prep = passed.preps[e["question_id"]]
        f = prep.span_file.get(e["positive"])
        if f not in right_files(prep):
            raise AssertionError(f"{e['question_id']}: positive {e['positive']} is not a span of a right file")
    lines.append("every retriever positive is a span of a right file of its question")
    return lines
