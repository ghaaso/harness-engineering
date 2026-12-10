"""The eight plain baselines of the floor (plan rows C45, C46; spec M1 "The floor", INVENTORY C45, C46).

Each baseline gives every file of the question's tree (the `files` table of its store) one value, higher is better, or
None where the value does not exist (M1: "a value that does not exist ... is never a zero"). `rank` turns values into an
order: files with a value first, best value first; then files with none; ties broken by `eval.measure.tie_key`, the one
pseudo-random key per question and file that every baseline and every model uses (M1, last sentence of "The floor").

The eight, as M1 writes them:
 1. counting            the canonical kernel summed from the start files (block A's canonical column): sum over start
                        files s (weight w_s) and events touching s and the file of w_s * (1/n) * 0.5 ** (age/365)
 2. recently changed    age since the file's last change, newest first (never changed: no value)
 3. same folder         tree distance between folders, to the nearest start file, nearest first (u4lib `folder_dist_rows`:
                        depth(a) + depth(b) - 2 * common prefix, folders cut at '/')
 4. import neighbours   resolved import links with a start file, either direction: the summed weight of the start files
                        the file has an `import` edge with (a start file counts once even if linked both ways)
 5. text search         best span BM25 (stores.words) over the file's spans (a file with no matching span: no value)
 6. named files         the named weight (0 for a file not named)
 7. trace files         smallest frame depth, innermost first (not in the trace: no value)
 8. frozen similarity   maximum cosine of the question's vector against the file's span vectors

What is an input and not chosen here: the start files with their weights (`Question.start`), the named files with their
weights, the trace frames with their depths, the question's vector, and the files to leave out (`exclude`). See NOTES.md.
"""
from __future__ import annotations

import math
from dataclasses import dataclass, field
from typing import Mapping, Optional

import numpy as np

from filefind.eval.measure import tie_key
from filefind.stores import changes
from filefind.stores import words as W
from filefind.stores.vectors import VectorStore


@dataclass(frozen=True)
class Question:
    question_id: str
    asked_at: str                                  # the contract's UTC form
    text: str = ""
    start: Mapping[str, float] = field(default_factory=dict)   # start files of the question's own kind -> weight
    named: Mapping[str, float] = field(default_factory=dict)   # files named in the text -> weight
    trace: Mapping[str, int] = field(default_factory=dict)     # files of resolved frames -> frame depth
    vector: Optional[np.ndarray] = None            # the question's vector, from the same encoder as the span vectors


def tree_files(con) -> list[str]:
    return [p for (p,) in con.execute("SELECT path FROM files ORDER BY path")]


def _need_start(q: Question) -> None:
    if not q.start:
        raise ValueError(f"{q.question_id}: no start files; this baseline needs the question's start set")


def counting(con, q: Question) -> dict:
    _need_start(q)
    pairs = changes.joint_pairs(con, list(q.start), q.asked_at)
    out = {p: 0.0 for p in tree_files(con)}
    for (s, other), st in pairs.items():
        if other in out:
            out[other] += float(q.start[s]) * st.kernel
    return out


def recently_changed(con, q: Question) -> dict:
    out = {}
    for p in tree_files(con):
        ev = changes.file_events(con, p)
        out[p] = -min(changes.age_days(q.asked_at, ct) for _, ct, _, _ in ev) if ev else None
    return out


def _folder_parts(path: str) -> tuple:
    return tuple(x for x in path.split("/")[:-1] if x)


def _tree_distance(a: tuple, b: tuple) -> int:
    common = 0
    for x, y in zip(a, b):
        if x != y:
            break
        common += 1
    return len(a) + len(b) - 2 * common


def same_folder(con, q: Question) -> dict:
    _need_start(q)
    starts = [_folder_parts(s) for s in q.start]
    return {p: -float(min(_tree_distance(_folder_parts(p), s) for s in starts)) for p in tree_files(con)}


def import_neighbours(con, q: Question) -> dict:
    _need_start(q)
    out = {p: 0.0 for p in tree_files(con)}
    linked: dict = {}
    for s in sorted(q.start):
        for a, b in con.execute("SELECT src, dst FROM edges WHERE kind = 'import' AND (src = ? OR dst = ?)", (s, s)):
            linked.setdefault(b if a == s else a, set()).add(s)
    for other, ss in linked.items():
        if other in out:
            out[other] = sum(float(q.start[s]) for s in ss)
    return out


def text_search(con, q: Question) -> dict:
    n = con.execute("SELECT count(*) FROM spans").fetchone()[0]
    out = {p: None for p in tree_files(con)}
    if n == 0:
        return out
    file_of = dict(con.execute("SELECT id, file FROM spans"))
    for span_id, score in W.search(con, q.text, n):
        f = file_of[span_id]
        if f in out and (out[f] is None or score > out[f]):
            out[f] = score
    return out


def named_files(con, q: Question) -> dict:
    return {p: float(q.named.get(p, 0.0)) for p in tree_files(con)}


def trace_files(con, q: Question) -> dict:
    return {p: (-float(q.trace[p]) if p in q.trace else None) for p in tree_files(con)}


def frozen_similarity(con, q: Question, spans: VectorStore) -> dict:
    if q.vector is None:
        raise ValueError(f"{q.question_id}: no question vector")
    qv = np.asarray(q.vector, dtype=np.float32)
    if qv.shape != (spans.dim,) or not np.isfinite(qv).all():
        raise ValueError(f"{q.question_id}: the question vector must be {spans.dim} finite values")
    qn = float(np.linalg.norm(qv))
    if qn == 0.0:
        raise ValueError(f"{q.question_id}: the question vector is zero; its cosine is undefined")
    m = spans.matrix.astype(np.float32)
    norms = np.linalg.norm(m, axis=1)
    if (norms == 0).any():
        raise ValueError("a span vector is zero; its cosine is undefined")
    cos = (m @ qv) / (norms * qn)
    file_of = dict(con.execute("SELECT id, file FROM spans"))
    out = {p: None for p in tree_files(con)}
    for i, sid in enumerate(spans.ids):
        f = file_of[sid]
        if f in out and (out[f] is None or cos[i] > out[f]):
            out[f] = float(cos[i])
    return out


BASELINES = {
    "counting": counting, "recently_changed": recently_changed, "same_folder": same_folder,
    "import_neighbours": import_neighbours, "text_search": text_search, "named_files": named_files,
    "trace_files": trace_files, "frozen_similarity": frozen_similarity,
}


def rank(question_id: str, values: Mapping[str, Optional[float]], exclude) -> list[str]:
    """The files best first. `exclude` is required (an empty collection is a stated choice): files left out of the
    candidates. Files with a value come before files without; ties by `tie_key`."""
    ex = set(exclude)
    for p, v in values.items():
        if v is not None and not math.isfinite(v):
            raise ValueError(f"{p}: the value is not finite")
    keep = [p for p in values if p not in ex]
    return sorted(keep, key=lambda p: (values[p] is None, -(values[p] if values[p] is not None else 0.0),
                                       tie_key(question_id, p)))


def run_all(con, q: Question, spans: VectorStore, exclude) -> dict:
    """All eight orders for one question: {baseline name: [path, ...]}."""
    out = {}
    for name, fn in BASELINES.items():
        v = fn(con, q, spans) if name == "frozen_similarity" else fn(con, q)
        out[name] = rank(q.question_id, v, exclude)
    return out
