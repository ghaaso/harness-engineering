"""The per-question measure and the orders it is read on.

The measure (CP 355-358; INVENTORY C48): the share of right files among as many top files as there are right files.
Right files are the rankable ones of spec M8 point 1 (answer rows whose file exists at `base_commit`, `incidental` none);
a question with none gives no value and is counted on its own (M8 point 1).

A read order (M5 point 5, M10): the files a reader read, in the reader's order (a file's score is its best span's,
PD 144), then the rest of the list in the order the reader was handed. Ties are broken by one pseudo-random key per
question and file, the same key for every baseline and every model (M1, the floor).
"""
from __future__ import annotations

import hashlib
from typing import Collection, Mapping, Sequence

from .design import EvalError


def share_in_top_r(order: Sequence[str], right: Collection[str]) -> float:
    """|top R of `order` among `right`| / R, R = number of right files. Right files absent from `order` are misses."""
    right = frozenset(right)
    if not right:
        raise EvalError("no rankable right file: the question has no value (it is counted on its own, M8)")
    if len(set(order)) != len(order):
        raise EvalError("an order names a file twice")
    r = len(right)
    return sum(1 for f in order[:r] if f in right) / r


def share_of_subset_in_top_r(order: Sequence[str], right: Collection[str], subset: Collection[str]) -> float:
    """For a segment of right files: of the segment's files, the share inside the top R (R = all right files)."""
    right, subset = frozenset(right), frozenset(subset)
    if not subset:
        raise EvalError("an empty segment of right files has no value")
    if not subset <= right:
        raise EvalError("a segment of right files must be right files")
    if len(set(order)) != len(order):
        raise EvalError("an order names a file twice")
    top = set(order[:len(right)])
    return len(subset & top) / len(subset)


def expected_share_with_ties(blocks: Sequence[Collection[str]], right: Collection[str]) -> float:
    """The expected `share_in_top_r` of an order given as tie blocks, best first, each block in a uniformly random
    order. One block of all candidates is a uniform order (its value is R/N)."""
    right = frozenset(right)
    if not right:
        raise EvalError("no rankable right file")
    seen: set = set()
    for b in blocks:
        b = set(b)
        if not b or b & seen:
            raise EvalError("tie blocks must be non-empty and disjoint")
        seen |= b
    if not right <= seen:
        raise EvalError(f"right files {sorted(right - seen)[:5]} are not among the candidates")
    r, pos, hits = len(right), 0, 0.0
    for b in blocks:
        n = len(b)
        slots = min(max(r - pos, 0), n)
        if slots == 0:
            break
        hits += len(right & set(b)) * slots / n
        pos += n
    return hits / r


def tie_key(question_id: str, path: str) -> int:
    """The pseudo-random key per question and file (M1): the first 8 bytes of sha256(question_id NUL path)."""
    return int.from_bytes(hashlib.sha256(f"{question_id}\0{path}".encode("utf-8")).digest()[:8], "big")


def file_scores(span_scores: Mapping[str, Sequence[float]]) -> dict[str, float]:
    """A file's score is its best span's (PD 144)."""
    out = {}
    for f, ss in span_scores.items():
        if len(ss) == 0:
            raise EvalError(f"{f}: a read file needs at least one span score")
        out[f] = max(float(s) for s in ss)
    return out


def reader_first(question_id: str, upstream: Sequence[str], scores: Mapping[str, float]) -> list[str]:
    """The files read, by score (highest first, ties by `tie_key`), then the unread files in `upstream`'s order."""
    if len(set(upstream)) != len(upstream):
        raise EvalError("the upstream order names a file twice")
    extra = set(scores) - set(upstream)
    if extra:
        raise EvalError(f"the reader scored files that are not on the list: {sorted(extra)[:5]}")
    read = sorted(scores, key=lambda f: (-scores[f], tie_key(question_id, f)))
    return read + [f for f in upstream if f not in scores]


def first_files(spans: Sequence[tuple[str, str, int]], k: int) -> list[tuple[str, str, int]]:
    """The spans of the first k distinct files of a list of (file, span_id, tokens)."""
    if k < 1:
        raise EvalError("k must be at least 1")
    files: list[str] = []
    out = []
    for s in spans:
        if s[0] not in files:
            if len(files) == k:
                break
            files.append(s[0])
        out.append(s)
    return out


def prefix_by_tokens(spans: Sequence[tuple[str, str, int]], budget: int) -> list[tuple[str, str, int]]:
    """The longest prefix of the list whose tokens fit the budget (M5 point 1: a smaller budget is a prefix)."""
    if budget < 1:
        raise EvalError("a budget must be at least one token")
    out, used = [], 0
    for s in spans:
        if s[2] < 0:
            raise EvalError(f"span {s[1]}: negative token count")
        if used + s[2] > budget:
            break
        out.append(s)
        used += s[2]
    return out


def list_files(spans: Sequence[tuple[str, str, int]]) -> list[str]:
    return list(dict.fromkeys(s[0] for s in spans))
