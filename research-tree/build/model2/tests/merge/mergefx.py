"""Shared fixture pieces of the unit's tests: repository rows with clusters and strata, and first-stage tables."""
import collections

import numpy as np

from filefind.graph.first_stage.stage import QuestionTable, Rows

Repo = collections.namedtuple("Repo", "repo_id cluster_id stratum group")


def structure(strata: dict, group: str = "train", prefix: str = "", forks: int = 1):
    """`strata`: {stratum: [questions per cluster, ...]}. Each cluster has `forks` repositories; a cluster's questions
    are spread over its repositories in turn. Returns (repos, question ids)."""
    repos, qids = [], []
    for s, sizes in sorted(strata.items()):
        for i, n in enumerate(sizes):
            c = f"{prefix}{s}c{i}"
            names = [f"{c}r{j}" for j in range(forks)]
            repos += [Repo(r, c, s, group) for r in names]
            qids += [f"{names[j % forks]}/q{j}" for j in range(n)]
    return repos, qids


def table(qid, candidates, X, right, b=None, kind="change"):
    X = np.asarray(X, dtype=np.float64)
    n = len(candidates)
    return QuestionTable(qid, kind, tuple(candidates), X.reshape(n, -1),
                         np.zeros(n) if b is None else np.asarray(b, dtype=np.float64),
                         np.ones(n, dtype=bool), frozenset(right))


def all_rows(t: QuestionTable, weight: float) -> Rows:
    """Every candidate as a row (positives first), each kept with probability 1."""
    pos = [i for i, c in enumerate(t.candidates) if c in t.right]
    neg = [i for i, c in enumerate(t.candidates) if c not in t.right]
    idx = pos + neg
    n = len(idx)
    return Rows(t.question_id, t.X[idx], t.b[idx], np.array([1.0] * len(pos) + [0.0] * len(neg)), np.ones(n),
                np.zeros(n, dtype=bool), float(weight))


def merge_question(rng, qid, n_files, n_right, channels=None, kind=None):
    """A merge-fit or validation question: each channel returns about 60 % of the files, a right file a bit more
    often and with higher scores; each file has one to three spans of 100 to 900 tokens. It has no patch file and no
    incidental row, so its never-negative set (mb-ROWS's guard) is its right files."""
    from filefind.merge.features import CHANNELS, KINDS, merge_table
    from filefind.merge.fit import ListInputs
    channels = CHANNELS if channels is None else channels
    files = [f"src/m{i:03d}.py" for i in range(n_files)]
    right = set(rng.choice(files, n_right, replace=False).tolist())
    scores = {}
    for c in channels:
        sc = {}
        for f in files:
            if rng.random() < (0.8 if f in right else 0.6):
                sc[f] = float(rng.normal(1.5 if f in right else 0.0, 1.0))
        scores[c] = sc
    t = merge_table(qid, kind or KINDS[int(rng.integers(3))], scores, channels, right, right)
    spans = {f: [f"{f}#s{j}" for j in range(int(rng.integers(1, 4)))] for f in t.candidates}
    tokens = {s: int(rng.integers(100, 900)) for ss in spans.values() for s in ss}
    return t, ListInputs(spans, tokens)
