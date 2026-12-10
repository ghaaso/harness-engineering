"""One question's token inputs, and the batch of whole questions padded to fixed slots (spec M11 points 1 and 5).

A question is laid out as tokens: 0 the question, 1..F the file slots, F+1..F+C the commit slots; a batch pads every
question to the same F and C (300 tokens at F = 200, C = 99). Edges are given in the question's own layout (0 the
question, 1..nf its files in the list's order, nf+1..nf+nc its commits) and moved to the padded layout here. No input
carries an identity (M11 point 1): file names travel beside the tensors only for bookkeeping.

What builds these inputs from the stores (the 19 relations, the pair features, the per-repository constants, the
vectors) is open (mb-ROWS point 9): every field is required, and a malformed one raises.

The batch is a dict of tensors, so the shared runtime moves it to the card as it is (`train.runtime._to_device`).
"""
from __future__ import annotations

import dataclasses

import numpy as np
import torch

from .config import MAX_COMMITS, MAX_FILES, QUESTION_KINDS, RELATIONS, ROLES, START_KINDS, Dims, ModelError


@dataclasses.dataclass(frozen=True)
class QuestionInput:
    question_id: str
    kind: str                # one of QUESTION_KINDS
    question_vec: object     # [enc_dim]: the base encoder's vector of the question's first 512 tokens
    files: tuple             # the candidate files in the list's order (bookkeeping only)
    columns: object          # [nf, n_columns]: each file's row of exact columns
    span_vec: object         # [nf, enc_dim]: the vector of the file's best span for this question
    skeleton_vec: object     # [nf, enc_dim]: the vector of the file's skeleton span
    start_w: object          # [nf, 3]: the file's start weight per start kind (START_KINDS order)
    offset: object           # [nf]: M1's offset b of the file (the baseline the correction is added to)
    commit_vec: object       # [nc, enc_dim]: the vector of the commit's message
    commit_feat: object      # [nc, commit_dim]: its size and ages in M1's forms
    edges: object            # [E, 3] ints: (sender, receiver, relation index into RELATIONS), question layout
    rel_const: object        # [19]: each relation's constant (its mean in-degree in the repository at the moment)
    pair: object             # [n, n, pair_dim], n = 1 + nf + nc: the pair's exact relation, row = query, column = key
    right: object            # [nf] bool: the right files among the list
    never_negative: object   # [nf] bool: files that may not be a wrong answer (M13 point 1), right files aside
    loss_weight: float       # the question's training weight over its kind's total (M9 point 3)


def _arr(x, name, qid, shape, dtype=np.float64):
    a = np.asarray(x, dtype=dtype)
    if a.shape != shape:
        raise ModelError(f"{qid}: {name} has shape {a.shape}, expected {shape}")
    if dtype == np.float64 and not np.all(np.isfinite(a)):
        raise ModelError(f"{qid}: {name} holds a value that is not a finite number (a missing value is not filled in)")
    return a


def check_question(q: QuestionInput, dims: Dims) -> dict:
    """The question's inputs as arrays, after every check; raises ModelError on the first fault."""
    qid = q.question_id
    if q.kind not in QUESTION_KINDS:
        raise ModelError(f"{qid}: kind {q.kind!r} is not one of {QUESTION_KINDS}")
    nf = len(q.files)
    if nf < 1:
        raise ModelError(f"{qid}: no candidate file")
    nc = np.asarray(q.commit_vec).shape[0] if np.asarray(q.commit_vec).ndim == 2 else -1
    if nc < 0:
        raise ModelError(f"{qid}: commit_vec must be [nc, enc_dim]")
    n = 1 + nf + nc
    out = {
        "question_vec": _arr(q.question_vec, "question_vec", qid, (dims.enc_dim,)),
        "columns": _arr(q.columns, "columns", qid, (nf, dims.n_columns)),
        "span_vec": _arr(q.span_vec, "span_vec", qid, (nf, dims.enc_dim)),
        "skeleton_vec": _arr(q.skeleton_vec, "skeleton_vec", qid, (nf, dims.enc_dim)),
        "start_w": _arr(q.start_w, "start_w", qid, (nf, len(START_KINDS))),
        "offset": _arr(q.offset, "offset", qid, (nf,)),
        "commit_vec": _arr(q.commit_vec, "commit_vec", qid, (nc, dims.enc_dim)),
        "commit_feat": _arr(q.commit_feat, "commit_feat", qid, (nc, dims.commit_dim)),
        "rel_const": _arr(q.rel_const, "rel_const", qid, (len(RELATIONS),)),
        "pair": _arr(q.pair, "pair", qid, (n, n, dims.pair_dim)),
        "right": _arr(q.right, "right", qid, (nf,), dtype=bool),
        "never_negative": _arr(q.never_negative, "never_negative", qid, (nf,), dtype=bool),
    }
    if np.any(out["start_w"] < 0) or np.any(out["rel_const"] < 0):
        raise ModelError(f"{qid}: a start weight or a relation constant is negative")
    w = float(q.loss_weight)
    if not np.isfinite(w) or w < 0:
        raise ModelError(f"{qid}: loss_weight {q.loss_weight!r} is not a finite number at or above 0")
    e = np.asarray(q.edges)
    if e.size == 0:
        e = np.zeros((0, 3), dtype=np.int64)
    if e.ndim != 2 or e.shape[1] != 3 or not np.issubdtype(e.dtype, np.integer):
        raise ModelError(f"{qid}: edges must be an integer array [E, 3]")
    e = e.astype(np.int64)
    if np.any(e[:, 2] < 0) or np.any(e[:, 2] >= len(RELATIONS)):
        raise ModelError(f"{qid}: an edge names no relation of the 19")
    if np.any(e[:, :2] < 0) or np.any(e[:, :2] >= n):
        raise ModelError(f"{qid}: an edge's end is not a token of the question")
    role = np.full(n, 2)                      # 0 question, 1 file, 2 commit
    role[0], role[1:1 + nf] = 0, 1
    code = {"q": 0, "f": 1, "c": 2}
    want = np.array([[code[ROLES[r][0]], code[ROLES[r][1]]] for r in RELATIONS])
    bad = (role[e[:, 0]] != want[e[:, 2], 0]) | (role[e[:, 1]] != want[e[:, 2], 1]) | (e[:, 0] == e[:, 1])
    if bad.any():
        s, d, r = e[np.flatnonzero(bad)[0]]
        raise ModelError(f"{qid}: edge {s}->{d} of {RELATIONS[r]} does not join {ROLES[RELATIONS[r]]} tokens (or joins a token to itself)")
    used = np.unique(e[:, 2])
    if np.any(out["rel_const"][used] <= 0):
        bad = [RELATIONS[r] for r in used if out["rel_const"][r] <= 0]
        raise ModelError(f"{qid}: relations {bad} have edges but no positive constant to divide their sum by")
    out["edges"] = e
    out["nf"], out["nc"] = nf, nc
    return out


def collate(questions, dims: Dims, *, max_files: int = MAX_FILES, max_commits: int = MAX_COMMITS,
            dtype=torch.float32) -> dict:
    """Whole questions padded to `max_files` file slots and `max_commits` commit slots (M11 point 5)."""
    if not questions:
        raise ModelError("a batch needs at least one question")
    qs = [check_question(q, dims) for q in questions]
    B, F, C = len(qs), max_files, max_commits
    T = 1 + F + C
    for q, a in zip(questions, qs):
        if a["nf"] > F or a["nc"] > C:
            raise ModelError(f"{q.question_id}: {a['nf']} files and {a['nc']} commits do not fit {F} and {C} slots")
    z = lambda *s: np.zeros(s)  # noqa: E731
    out = {"columns": z(B, F, dims.n_columns), "span_vec": z(B, F, dims.enc_dim),
           "skeleton_vec": z(B, F, dims.enc_dim), "start_w": z(B, F, len(START_KINDS)), "offset": z(B, F),
           "commit_vec": z(B, C, dims.enc_dim), "commit_feat": z(B, C, dims.commit_dim),
           "pair": z(B, T, T, dims.pair_dim)}
    fmask, cmask = np.zeros((B, F), bool), np.zeros((B, C), bool)
    right, never = np.zeros((B, F), bool), np.zeros((B, F), bool)
    src, dst, rel = [], [], []
    for b, a in enumerate(qs):
        nf, nc = a["nf"], a["nc"]
        for k in ("columns", "span_vec", "skeleton_vec", "start_w", "offset"):
            out[k][b, :nf] = a[k]
        out["commit_vec"][b, :nc] = a["commit_vec"]
        out["commit_feat"][b, :nc] = a["commit_feat"]
        fmask[b, :nf], cmask[b, :nc] = True, True
        right[b, :nf], never[b, :nf] = a["right"], a["never_negative"]
        # the question's layout -> the padded layout: files stay at 1..nf, commits move from nf+1.. to F+1..
        where = np.concatenate([[0], 1 + np.arange(nf), 1 + F + np.arange(nc)])
        out["pair"][b][np.ix_(where, where)] = a["pair"]
        e = a["edges"]
        src.append(b * T + where[e[:, 0]])
        dst.append(b * T + where[e[:, 1]])
        rel.append(e[:, 2])
    t = lambda x: torch.as_tensor(x, dtype=dtype)  # noqa: E731
    batch = {k: t(v) for k, v in out.items()}
    batch.update({
        "kind": torch.as_tensor([QUESTION_KINDS.index(q.kind) for q in questions], dtype=torch.long),
        "question_vec": t(np.stack([a["question_vec"] for a in qs])),
        "rel_const": t(np.stack([a["rel_const"] for a in qs])),
        "file_mask": torch.as_tensor(fmask), "commit_mask": torch.as_tensor(cmask),
        "right": torch.as_tensor(right), "never_negative": torch.as_tensor(never),
        "loss_weight": t([float(q.loss_weight) for q in questions]),
        "edge_index": torch.as_tensor(np.stack([np.concatenate(src), np.concatenate(dst)]), dtype=torch.long),
        "edge_type": torch.as_tensor(np.concatenate(rel), dtype=torch.long),
    })
    return batch
