"""Stores 3 and 6, the span vectors and the commit-message vectors (plan rows C05, C08; PD 93, 175-176).

One float16 matrix on disk (`<name>.npy`) and the ids of its rows (`<name>.ids.json`, in row order), exact dot product.
The encoder is a later unit: this module only holds what it hands over. Nothing here is chosen: the dimension is the
matrix's own (checked against the ids), and no normalisation is applied (a vector is stored as given; whether the encoder
output is unit length is the encoder unit's to say, handed back in NOTES.md).

The product is exact in the sense that every stored float16 value is widened to float32 and the sum is in float32;
`topk` ranks by it, ties by id.
"""
from __future__ import annotations

import json
from pathlib import Path

import numpy as np


class VectorStore:
    def __init__(self, ids: list, matrix: np.ndarray):
        if matrix.dtype != np.float16 or matrix.ndim != 2:
            raise ValueError("matrix must be a 2-D float16 array")
        if len(ids) != matrix.shape[0] or len(set(ids)) != len(ids):
            raise ValueError("ids must be one distinct id per matrix row")
        self.ids, self.matrix = list(ids), matrix

    @property
    def dim(self) -> int:
        return self.matrix.shape[1]

    @classmethod
    def from_vectors(cls, ids, vectors) -> "VectorStore":
        """From any float array: stored as float16 (round to nearest even, numpy's own). Rows are sorted by id."""
        order = sorted(range(len(ids)), key=lambda i: ids[i])
        m = np.asarray(vectors, dtype=np.float32)
        if m.ndim != 2:
            raise ValueError("vectors must be 2-D")
        if not np.isfinite(m).all():
            raise ValueError("vectors hold a value that is not finite")
        h = m.astype(np.float16)
        if not np.isfinite(h).all():
            raise ValueError("a value does not fit float16")
        return cls([ids[i] for i in order], h[order])

    def save(self, directory, name: str) -> None:
        d = Path(directory)
        np.save(d / f"{name}.npy", self.matrix, allow_pickle=False)
        (d / f"{name}.ids.json").write_text(json.dumps(self.ids), encoding="utf-8")

    @classmethod
    def load(cls, directory, name: str) -> "VectorStore":
        d = Path(directory)
        m = np.load(d / f"{name}.npy", allow_pickle=False)
        ids = json.loads((d / f"{name}.ids.json").read_text(encoding="utf-8"))
        return cls(ids, m)

    def scores(self, query) -> np.ndarray:
        q = np.asarray(query, dtype=np.float16).astype(np.float32)
        if q.shape != (self.dim,):
            raise ValueError(f"query has shape {q.shape}, the store's vectors have {self.dim} values")
        return self.matrix.astype(np.float32) @ q

    def topk(self, query, k: int) -> list[tuple]:
        """[(id, dot product)] best first, ties by id."""
        if k < 1:
            raise ValueError("k must be >= 1")
        s = self.scores(query)
        order = sorted(range(len(self.ids)), key=lambda i: (-float(s[i]), self.ids[i]))[:k]
        return [(self.ids[i], float(s[i])) for i in order]
