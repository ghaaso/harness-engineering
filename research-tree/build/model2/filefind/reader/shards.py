"""The reader's examples pre-tokenized per reader (plan rows C23, C24; CP 269-272: "each job's examples written and
pre-tokenized into arrays"), in mb-TRAIN's shard format, and batched by question (M5 point 3: an example is a question
with its items, one example order for both readers).

`write_reader_shards` reads one rows directory of mb-ROWS (reader.parquet, questions.parquet; either list source: the
pipeline's frozen list or the graph family's 16 files) and writes, item by item in reader.parquet's order: the ids in
the reader's template (right-padded to the caller's fixed length; nothing is cut, a longer item raises), the true
length, the label, the item's probability and its question's index. The collator gathers every item of a micro-batch's
questions, cuts the ids to the batch's longest true length and pads them on the template's side.
"""
from __future__ import annotations

import json
from pathlib import Path

import numpy as np
import pyarrow.parquet as pq
import torch

from filefind.rows.store import SCHEMAS
from filefind.train.shards import ShardSet, pad_to, write_shards

from .read import features
from .templates import encode, padding_side, reader_text


class ReaderDataError(ValueError):
    pass


def _table(rows_dir: Path, name: str) -> list:
    t = pq.read_table(rows_dir / f"{name}.parquet")
    if not t.schema.remove_metadata().equals(SCHEMAS[name]):
        raise ReaderDataError(f"{rows_dir / name}.parquet: not a rows file of mb-ROWS's form")
    return t.to_pylist()


def write_reader_shards(rows_dir, out_dir, template: str, tok, length: int, pad_id: int) -> Path:
    rows_dir = Path(rows_dir)
    items = _table(rows_dir, "reader")
    known = {q["question_id"] for q in _table(rows_dir, "questions")}
    if not items:
        raise ReaderDataError(f"{rows_dir}: no reader items")
    qids = list(dict.fromkeys(r["question_id"] for r in items))
    stray = [q for q in qids if q not in known]
    if stray:
        raise ReaderDataError(f"items of questions not in questions.parquet: {stray[:3]}")
    qindex = {q: i for i, q in enumerate(qids)}
    seqs = []
    for r in items:
        if not (0 < r["p"] <= 1):
            raise ReaderDataError(f"{r['question_id']} {r['span_id']}: probability {r['p']}")
        q, d = reader_text(r["kind"], r["question"], r["path"], r["facts"], r["code"])
        seqs.append(encode(template, tok, q, d))
    ids, n = pad_to(seqs, length, pad_id)
    fields = {"ids": ids, "n_tok": n.astype(np.int32),
              "label": np.asarray([r["label"] for r in items], dtype=np.int8),
              "p": np.asarray([r["p"] for r in items], dtype=np.float64),
              "question": np.asarray([qindex[r["question_id"]] for r in items], dtype=np.int64)}
    meta = {"template": template, "pad_id": int(pad_id), "length": int(length), "question_ids": qids,
            "span_ids": [r["span_id"] for r in items], "rows": str(rows_dir)}
    return write_shards(out_dir, fields, extra_meta={"reader": meta})


class ReaderShards:
    """One reader's shard set, its items grouped by question."""

    def __init__(self, directory):
        self.dir = Path(directory)
        self.set = ShardSet(self.dir)
        meta = json.loads((self.dir / "meta.json").read_text(encoding="utf-8"))
        meta = meta.get("extra", {})
        if "reader" not in meta:
            raise ReaderDataError(f"{self.dir}: not a reader shard set")
        r = meta["reader"]
        self.template, self.pad_id = r["template"], r["pad_id"]
        self.question_ids, self.span_ids = tuple(r["question_ids"]), tuple(r["span_ids"])
        q = np.asarray(self.set.rows(np.arange(len(self.set)))["question"])
        self.items_of = {qid: np.flatnonzero(q == i) for i, qid in enumerate(self.question_ids)}

    def __len__(self) -> int:
        return len(self.question_ids)


class ReaderCollator:
    """A micro-batch of question ids -> the model's features for all their items, the labels, and each item's weight:
    its question's weight (M9, the caller's) over the item's probability (M13 point 3). Also the micro-batch's
    question weights and item weights, from which the trainer takes the global batch's divisor."""

    def __init__(self, shards: ReaderShards, question_weight: dict):
        missing = [q for q in shards.question_ids if q not in question_weight]
        if missing:
            raise ReaderDataError(f"no question weight for {missing[:3]}")
        bad = [q for q in shards.question_ids if not (question_weight[q] > 0)]
        if bad:
            raise ReaderDataError(f"question weights that are not positive: {bad[:3]}")
        self.shards, self.qw, self.side = shards, question_weight, padding_side(shards.template)

    def items(self, question_ids) -> np.ndarray:
        out = []
        for q in question_ids:
            if q not in self.shards.items_of:
                raise ReaderDataError(f"question {q} has no items in {self.shards.dir}")
            out.append(self.shards.items_of[q])
        return np.concatenate(out)

    def __call__(self, question_ids) -> dict:
        idx = self.items(question_ids)
        rows = self.shards.set.rows(idx)
        n = np.asarray(rows["n_tok"], dtype=np.int64)
        width = int(n.max())
        ids = np.full((len(idx), width), self.shards.pad_id, dtype=np.int64)
        att = np.zeros((len(idx), width), dtype=np.int64)
        src = np.asarray(rows["ids"])
        for j, k in enumerate(n):
            if np.any(src[j, k:] != self.shards.pad_id):
                raise ReaderDataError("a token after an item's true length")
            a = width - k if self.side == "left" else 0
            ids[j, a:a + k] = src[j, :k]
            att[j, a:a + k] = 1
        qi = np.asarray(rows["question"])
        qw = np.asarray([self.qw[self.shards.question_ids[i]] for i in qi], dtype=np.float64)
        w = qw / np.asarray(rows["p"], dtype=np.float64)
        return {**features(self.shards.template, torch.from_numpy(ids), torch.from_numpy(att)),
                "labels": torch.from_numpy(np.asarray(rows["label"], dtype=np.float32)),
                "weights": torch.from_numpy(w),
                "question_weights": torch.tensor([self.qw[q] for q in question_ids], dtype=torch.float64)}
