"""Toy questions for the hybrid's tests. Hand-written layouts; vectors from a seeded generator.

Layout of a question: token 0 the question, 1..nf its files, nf+1..nf+nc its commits; edges (sender, receiver,
relation index into RELATIONS).
"""
import copy

import numpy as np
import torch

from filefind.graph.model.batch import QuestionInput, collate
from filefind.graph.model.config import RELATIONS, ROLES, Dims, HybridConfig, Switches
from filefind.graph.model.hybrid import Hybrid

DIMS = Dims(enc_dim=6, n_columns=5, commit_dim=3, pair_dim=4, sum_hidden=16, bias_hidden=8, activation="gelu")
R = {r: i for i, r in enumerate(RELATIONS)}


def question(edges, nf, nc, *, seed=0, qid="repo/q1", kind="change", start_w=None, offset=None, right=None,
             never=None, rel_const=None, loss_weight=0.3, dims=DIMS, same_files=False, same_commits=False):
    g = np.random.default_rng(seed)
    n = 1 + nf + nc

    def rows(k, d, same):
        if same:
            return np.tile(g.normal(size=d), (k, 1))
        return g.normal(size=(k, d))
    return QuestionInput(
        question_id=qid, kind=kind, question_vec=g.normal(size=dims.enc_dim),
        files=tuple(f"f{i}" for i in range(nf)),
        columns=rows(nf, dims.n_columns, same_files), span_vec=rows(nf, dims.enc_dim, same_files),
        skeleton_vec=rows(nf, dims.enc_dim, same_files),
        start_w=np.zeros((nf, 3)) if start_w is None else np.asarray(start_w, float),
        offset=np.zeros(nf) if offset is None else np.asarray(offset, float),
        commit_vec=rows(nc, dims.enc_dim, same_commits), commit_feat=rows(nc, dims.commit_dim, same_commits),
        edges=np.asarray([(s, d, R[r]) for s, d, r in edges], dtype=np.int64).reshape(-1, 3),
        rel_const=np.ones(len(RELATIONS)) if rel_const is None else np.asarray(rel_const, float),
        pair=g.normal(size=(n, n, dims.pair_dim)),
        right=np.zeros(nf, bool) if right is None else np.asarray(right, bool),
        never_negative=np.zeros(nf, bool) if never is None else np.asarray(never, bool),
        loss_weight=loss_weight)


# The main toy: q (0); files A (1), B (2), C (3); commits c1 (4), c2 (5).
# A is a change start file, C a named one; A imports B; B and C are folder siblings; c1 touched A and B, c2 B and C.
TOY_EDGES = [
    (0, 1, "question_to_file.change"), (1, 0, "file_to_question.change"),
    (0, 3, "question_to_file.named"), (3, 0, "file_to_question.named"),
    (2, 1, "import_out"), (1, 2, "import_in"),
    (2, 3, "folder_sibling"), (3, 2, "folder_sibling"),
    (4, 1, "commit_to_file"), (4, 2, "commit_to_file"), (1, 4, "file_to_commit"), (2, 4, "file_to_commit"),
    (5, 2, "commit_to_file"), (5, 3, "commit_to_file"), (2, 5, "file_to_commit"), (3, 5, "file_to_commit"),
]


def toy(**kw):
    consts = np.ones(len(RELATIONS))
    consts[R["import_out"]], consts[R["folder_sibling"]], consts[R["commit_to_file"]] = 2.0, 0.5, 1.5
    base = dict(start_w=[[1.0, 0, 0], [0, 0, 0], [0, 0.7, 0]], offset=[0.5, -0.25, 1.75], right=[True, False, True],
                rel_const=consts)
    base.update(kw)
    return question(TOY_EDGES, 3, 2, **base)


def random_question(seed, nf, nc, *, qid=None, density=0.3):
    """A question with random edges of every relation, each joining the tokens its relation joins."""
    g = np.random.default_rng(seed)
    toks = {"q": [0], "f": list(range(1, 1 + nf)), "c": list(range(1 + nf, 1 + nf + nc))}
    edges = []
    for r in RELATIONS:
        a, b = ROLES[r]
        for s in toks[a]:
            for d in toks[b]:
                if s != d and g.random() < density:
                    edges.append((s, d, r))
    right = g.random(nf) < 0.3
    right[0] = True
    return question(edges, nf, nc, seed=seed + 1000, qid=qid or f"repo/r{seed}", start_w=g.random((nf, 3)),
                    offset=g.normal(size=nf), right=right, never=(~right) & (g.random(nf) < 0.2),
                    rel_const=0.5 + g.random(len(RELATIONS)))


def permuted(q, file_perm, commit_perm):
    """The same question with its files listed in `file_perm` order and its commits in `commit_perm` order
    (new slot i holds old file file_perm[i])."""
    nf, nc = len(file_perm), len(commit_perm)
    old_of_new = np.concatenate([[0], 1 + np.asarray(file_perm, int), 1 + nf + np.asarray(commit_perm, int)])
    new_of_old = np.empty_like(old_of_new)
    new_of_old[old_of_new] = np.arange(len(old_of_new))
    fp, cp = np.asarray(file_perm, int), np.asarray(commit_perm, int)
    e = np.asarray(q.edges).copy()
    e[:, 0], e[:, 1] = new_of_old[e[:, 0]], new_of_old[e[:, 1]]
    p = np.asarray(q.pair)[np.ix_(old_of_new, old_of_new)]
    out = copy.copy(q)
    object.__setattr__(out, "files", tuple(q.files[i] for i in fp))
    for k in ("columns", "span_vec", "skeleton_vec", "start_w", "offset", "right", "never_negative"):
        object.__setattr__(out, k, np.asarray(getattr(q, k))[fp])
    for k in ("commit_vec", "commit_feat"):
        object.__setattr__(out, k, np.asarray(getattr(q, k))[cp])
    object.__setattr__(out, "edges", e[np.random.default_rng(7).permutation(len(e))])   # edge order shuffled too
    object.__setattr__(out, "pair", p)
    return out


def model(switches=Switches(), layers=2, width=128, seed=0, dims=DIMS, dtype=torch.float64, live=True):
    """A model with every parameter random (seeded). `live`: also the read-out and the gate moved off their zero
    starting values, so that every part of the network reaches the score."""
    torch.manual_seed(seed)
    m = Hybrid(HybridConfig(dims=dims, layers=layers, width=width, switches=switches)).to(dtype)
    if live:
        with torch.no_grad():
            g = torch.Generator().manual_seed(seed + 1)
            m.readout.weight.copy_(torch.randn(m.readout.weight.shape, generator=g, dtype=dtype))
            for layer in m.layers:
                if layer.gate is not None:
                    layer.gate.v.weight.copy_(torch.randn(layer.gate.v.weight.shape, generator=g, dtype=dtype))
                    layer.gate.b.fill_(0.3)
    m.eval()
    return m


def batch(qs, max_files=None, max_commits=None, dims=DIMS, dtype=torch.float64):
    qs = list(qs) if isinstance(qs, (list, tuple)) else [qs]
    nf = max(len(q.files) for q in qs)
    nc = max(np.asarray(q.commit_vec).shape[0] for q in qs)
    return collate(qs, dims, max_files=max_files or nf, max_commits=max_commits or nc, dtype=dtype)


def copy_shared(src, dst):
    """Copy every parameter `dst` shares by name and shape with `src`; returns the names not copied."""
    sd, dd = src.state_dict(), dst.state_dict()
    with torch.no_grad():
        for k, v in dd.items():
            if k in sd and sd[k].shape == v.shape:
                v.copy_(sd[k])
    return sorted(k for k in dd if k not in sd or sd[k].shape != dd[k].shape)
