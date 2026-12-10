"""What the channels share: the shortlist length, span hits and a file's score as its best span, and the rank fusion
that picks the files H and G start from.

TOP = 200: "top 200 spans" for L and S (PD 111, 112). RRF_K = 60 and the rank rule (items with a score of 0 or less are
not in the channel; tied items share the mean of their ranks) are those of
`docs/program/hypotheses/one-model/counts/count4.mjs` (`RRFK`, `channelRanks`, `rrf`), which spec M1 names as the fusion
H uses (PD 226-229: "the top five files of E, L and S fused by rank").
"""
from __future__ import annotations

import math
from dataclasses import dataclass

TOP = 200
RRF_K = 60


@dataclass(frozen=True)
class SpanHit:
    span_id: str
    file: str
    score: float


def span_files(con, span_ids) -> dict:
    """{span id: file}; raises for an id that is not a span of the store (no silent drop)."""
    ids = list(span_ids)
    out = {}
    for i in range(0, len(ids), 500):
        part = ids[i:i + 500]
        q = ",".join("?" * len(part))
        out.update(con.execute(f"SELECT id, file FROM spans WHERE id IN ({q})", part).fetchall())
    missing = [i for i in ids if i not in out]
    if missing:
        raise KeyError(f"not spans of this store: {missing[:5]}")
    return out


def file_scores(hits) -> dict:
    """A file scores as its best span (O2): {file: max score}."""
    out: dict = {}
    for h in hits:
        if h.file not in out or h.score > out[h.file]:
            out[h.file] = h.score
    return out


def channel_ranks(items) -> dict:
    """items: [(id, score)]. Rank 1 is the best; items with score <= 0 are not in the channel; a group of equal scores
    all get the mean of the ranks the group covers (count4.mjs `channelRanks`)."""
    pos = sorted(((i, s) for i, s in items if s > 0), key=lambda x: -x[1])
    m = {}
    i = 0
    while i < len(pos):
        j = i
        while j < len(pos) and pos[j][1] == pos[i][1]:
            j += 1
        avg = (i + 1 + j) / 2
        for t in range(i, j):
            m[pos[t][0]] = avg
        i = j
    return m


def rrf(rank_maps) -> dict:
    """Score of an id = the sum over the rank maps that hold it of 1 / (RRF_K + rank)."""
    s: dict = {}
    for rm in rank_maps:
        for i, r in rm.items():
            s[i] = s.get(i, 0.0) + 1.0 / (RRF_K + r)
    return s


def top_files(per_channel_file_scores, n: int) -> list:
    """The best `n` files of the channels fused by rank: [path], best first, ties by path. `per_channel_file_scores` is
    one {file: score} per channel (E, L, S). n is the caller's (M1/PD: five)."""
    if n < 1:
        raise ValueError("n must be >= 1")
    fused = rrf([channel_ranks(list(d.items())) for d in per_channel_file_scores])
    for v in fused.values():
        if not math.isfinite(v):
            raise ValueError("a fused score is not finite")
    return [f for f, _ in sorted(fused.items(), key=lambda kv: (-kv[1], kv[0]))[:n]]
