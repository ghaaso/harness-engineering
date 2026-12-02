"""The rows of a set of questions written once, and read back (plan row C64; CP 269-272: "each job's examples written and
pre-tokenized into arrays"; spec M13's units line: "a shard read back equals what was written").

One directory per set (one repository's pass, or one group's):
    questions.parquet   one row per question: moment, base commit, group, the commits the time cut removed, draws
    retriever.parquet   one row per example: the positive, the drawn wrong spans and each one's probability
    reader.parquet      one row per item: label, probability, the content cut once, the facts-dropped draw
    linear.parquet      one row per first-stage row: file, label, pi, sampled, taken whole, offset, question weight
    tokens.parquet      the hybrid's question, file and commit tokens (commits with their dates)
    retriever/          shard set (mb-TRAIN's format): question and span token ids, each drawn span's log probability
    linear/             shard set: the 8-bit codes of every row's columns, offset, label, pi, question index
Lists in Parquet keep their order; a file of another form raises on reading.
"""
from __future__ import annotations

import dataclasses
import math
from pathlib import Path

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq

from filefind.train.shards import ShardSet, pad_to, write_shards

from .codes import encode
from .guard import RowsError

SCHEMAS = {
    "questions": pa.schema([
        ("question_id", pa.string()), ("kind", pa.string()), ("group", pa.string()), ("asked_at", pa.string()),
        ("base_commit", pa.string()), ("n_cut", pa.int64()), ("cut", pa.list_(pa.string())),
        ("with_anchors", pa.bool_()), ("p_anchors", pa.float64()), ("guarded", pa.list_(pa.string()))]),
    "retriever": pa.schema([
        ("question_id", pa.string()), ("example", pa.int64()), ("positive", pa.string()),
        ("negatives", pa.list_(pa.string())), ("p", pa.list_(pa.float64())), ("pool_size", pa.int64()),
        ("positive_count", pa.int64())]),
    "reader": pa.schema([
        ("question_id", pa.string()), ("span_id", pa.string()), ("file", pa.string()), ("label", pa.int8()),
        ("p", pa.float64()), ("facts_dropped", pa.bool_()), ("p_facts_dropped", pa.float64()), ("kind", pa.string()),
        ("question", pa.string()), ("path", pa.string()), ("facts", pa.string()), ("code", pa.string())]),
    "linear": pa.schema([
        ("question_id", pa.string()), ("file", pa.string()), ("label", pa.int8()), ("pi", pa.float64()),
        ("sampled", pa.bool_()), ("whole", pa.bool_()), ("b", pa.float64()), ("weight", pa.float64())]),
    "tokens": pa.schema([
        ("question_id", pa.string()), ("position", pa.int64()), ("token", pa.string()), ("file", pa.string()),
        ("sha", pa.string()), ("committer_time", pa.string()), ("score", pa.float64()),
        ("w_change", pa.float64()), ("w_named", pa.float64()), ("w_trace", pa.float64())]),
}


@dataclasses.dataclass(frozen=True)
class QuestionRows:
    """Everything written for one question (built by rows.prepare / the caller's pass)."""
    question_id: str
    kind: str
    group: str
    asked_at: str
    base_commit: str
    text: str                  # the question as handed over (pre-tokenized for the retriever)
    cut: tuple                 # shas the time cut removed
    guarded: tuple             # the guard's files (M13 point 1), sorted
    retriever: tuple           # draw.RetrieverExample
    reader: tuple              # draw.ReaderItem
    contents: tuple            # content.Content, one per reader item
    with_anchors: bool
    facts_dropped: tuple       # one per reader item
    linear: object             # draw.LinearRows or None
    file_tokens: tuple         # ((file, w_change, w_named, w_trace), ...) in the linear stage's order
    commit_tokens: tuple       # timecut.CommitToken


def _check(r: QuestionRows) -> None:
    if len(r.contents) != len(r.reader) or len(r.facts_dropped) != len(r.reader):
        raise RowsError(f"{r.question_id}: one content and one draw per reader item")
    for e in r.retriever:
        if len(e.negatives) != len(e.p) or any(not (0 < p <= 1) for p in e.p):
            raise RowsError(f"{r.question_id}: a drawn span without its probability")
    for it in r.reader:
        if not (0 < it.p <= 1):
            raise RowsError(f"{r.question_id}: reader item {it.span_id} has probability {it.p}")


def _table(name: str, rows: list):
    return pa.Table.from_pylist(rows, schema=SCHEMAS[name])


def write_rows(out_dir, qrows, *, span_text: dict, encode_question, encode_tokens, pad_id: int, len_question: int,
               len_span: int, edges, p_anchors: float, p_facts_dropped: float) -> Path:
    """Write the tables and the two shard sets. `span_text`: {question id: {span id: content}} (a span id names a place in one base commit's tree);
    `encode_question` and `encode_tokens`: the retriever's encoders (text -> ids), the question's and every span's, two
    required arguments (review of mb-RETR, B2). The question's ids are `encode_question(question text)`: a query prompt
    is joined inside that encoder, by the caller (U2 joined its prompt before the question, then tokenized the whole);
    each span's ids are `encode_tokens(span text)`, no prompt. The fixed lengths are the caller's (mb-TRAIN, handed back
    point 1); `edges`: the codes' edges fitted on the training group (rows.codes)."""
    d = Path(out_dir)
    if d.exists() and any(d.iterdir()):
        raise RowsError(f"{d} is not empty: rows are written once")
    d.mkdir(parents=True, exist_ok=True)
    qrows = list(qrows)
    T = {k: [] for k in SCHEMAS}
    pos_count: dict = {}
    for r in qrows:
        for e in r.retriever:
            pos_count[e.positive] = pos_count.get(e.positive, 0) + 1
    rq, rpos, rneg, rlogp, rn = [], [], [], [], []
    codes, lin_b, lin_label, lin_pi, lin_q = [], [], [], [], []
    for qi, r in enumerate(qrows):
        _check(r)
        T["questions"].append({"question_id": r.question_id, "kind": r.kind, "group": r.group,
                               "asked_at": r.asked_at, "base_commit": r.base_commit, "n_cut": len(r.cut),
                               "cut": list(r.cut), "with_anchors": r.with_anchors, "p_anchors": p_anchors,
                               "guarded": list(r.guarded)})
        for i, e in enumerate(r.retriever):
            T["retriever"].append({"question_id": r.question_id, "example": i, "positive": e.positive,
                                   "negatives": list(e.negatives), "p": list(e.p), "pool_size": e.pool_size,
                                   "positive_count": pos_count[e.positive]})
            rq.append(encode_question(r.text))
            rpos.append(encode_tokens(span_text[r.question_id][e.positive]))
            negs = [encode_tokens(span_text[r.question_id][s]) for s in e.negatives]
            rneg.append(negs)
            rlogp.append([math.log(p) for p in e.p])
            rn.append(len(negs))
        for it, c, fd in zip(r.reader, r.contents, r.facts_dropped):
            T["reader"].append({"question_id": r.question_id, "span_id": it.span_id, "file": it.file,
                                "label": it.label, "p": it.p, "facts_dropped": fd, "p_facts_dropped": p_facts_dropped,
                                "kind": c.kind, "question": c.question, "path": c.path,
                                "facts": "" if fd else c.facts, "code": c.code})
        if r.linear is not None:
            lr = r.linear
            for j, f in enumerate(lr.files):
                T["linear"].append({"question_id": r.question_id, "file": f, "label": int(lr.rows.label[j]),
                                    "pi": float(lr.rows.pi[j]), "sampled": bool(lr.rows.sampled[j]),
                                    "whole": bool(lr.whole[j]), "b": float(lr.rows.b[j]),
                                    "weight": float(lr.rows.weight)})
            codes.append(encode(lr.rows.X, edges))
            lin_b.append(lr.rows.b)
            lin_label.append(lr.rows.label)
            lin_pi.append(lr.rows.pi)
            lin_q.append(np.full(len(lr.files), qi, dtype=np.int64))
        pos = 0
        T["tokens"].append({"question_id": r.question_id, "position": pos, "token": "question", "file": None,
                            "sha": None, "committer_time": None, "score": None, "w_change": None, "w_named": None,
                            "w_trace": None})
        for f, wc, wn, wt in r.file_tokens:
            pos += 1
            T["tokens"].append({"question_id": r.question_id, "position": pos, "token": "file", "file": f,
                                "sha": None, "committer_time": None, "score": None, "w_change": wc, "w_named": wn,
                                "w_trace": wt})
        for c in r.commit_tokens:
            pos += 1
            T["tokens"].append({"question_id": r.question_id, "position": pos, "token": "commit", "file": None,
                                "sha": c.sha, "committer_time": c.committer_time, "score": c.score,
                                "w_change": None, "w_named": None, "w_trace": None})
    for name, rows in T.items():
        pq.write_table(_table(name, rows), d / f"{name}.parquet", compression="zstd")
    if rq:
        k = max(rn) if rn else 0
        n = len(rq)
        neg = np.full((n, max(k, 1), len_span), pad_id, dtype=np.int32)
        logp = np.zeros((n, max(k, 1)), dtype=np.float64)
        for i, negs in enumerate(rneg):
            if negs:
                neg[i, :len(negs)], _ = pad_to(negs, len_span, pad_id)
                logp[i, :len(negs)] = rlogp[i]
        q_ids, q_len = pad_to(rq, len_question, pad_id)
        p_ids, p_len = pad_to(rpos, len_span, pad_id)
        write_shards(d / "retriever", {"q_ids": q_ids, "q_len": q_len, "pos_ids": p_ids, "pos_len": p_len,
                                       "neg_ids": neg, "neg_logp": logp, "neg_n": np.asarray(rn, dtype=np.int32)})
    if codes:
        write_shards(d / "linear", {"codes": np.concatenate(codes), "b": np.concatenate(lin_b),
                                    "label": np.concatenate(lin_label), "pi": np.concatenate(lin_pi),
                                    "question": np.concatenate(lin_q)})
    return d


def read_rows(out_dir) -> dict:
    """{table name: list of dicts, 'retriever_shard' / 'linear_shard': ShardSet or None}."""
    d = Path(out_dir)
    out = {}
    for name, schema in SCHEMAS.items():
        t = pq.read_table(d / f"{name}.parquet")
        if not t.schema.remove_metadata().equals(schema):
            raise RowsError(f"{d / name}.parquet: not a rows file of this form")
        out[name] = t.to_pylist()
    for name in ("retriever", "linear"):
        out[f"{name}_shard"] = ShardSet(d / name) if (d / name).is_dir() else None
    return out
