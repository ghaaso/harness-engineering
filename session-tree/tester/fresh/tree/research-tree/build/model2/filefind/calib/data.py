"""The calibration step's input (spec M12 point 1; M4 for the pass-1 logits): per question of calib, the spans read with
their logits, token counts and labels, and the half of calib the question's cluster is in.

`QuestionRead` is one question as the scorer left it. `CalibSet` holds one half column by column: per question
(ids, cluster, kind, tier, n_in_unit, never_held) and per span (its question's index `q`, the final logit `z`, the
pass-1 logit `z1` with NaN for a span pass 1 did not read, tokens `t`, pointer tokens `s`, needed `y`). The graph
family has no pass 1 (M4): its `z1` is None. A half is built from the stored split only (`split.read_split`): every
question's cluster must be a calib cluster of that split and in this half, so the two halves never share a cluster.

No silent fallback: a missing or malformed field raises CalibError.
"""
from __future__ import annotations

import dataclasses
import math
from collections.abc import Mapping, Sequence

import numpy as np

from ..contract.schema import TIERS
from .costs import CalibError, tokens

KINDS = ("change", "issue", "error")
FAMILIES = ("pipeline", "graph")
HALVES = ("A", "B")


def _name(v, what):
    if not isinstance(v, str) or not v:
        raise CalibError(f"{what} must be a non-empty string, got {v!r}")
    return v


def _count(v, what, minimum):
    if isinstance(v, bool) or not isinstance(v, (int, np.integer)) or v < minimum:
        raise CalibError(f"{what} must be an integer >= {minimum}, got {v!r}")
    return int(v)


def check_half(half):
    if half not in HALVES:
        raise CalibError(f"half must be one of {HALVES}, got {half!r}")
    return half


def check_family(family):
    if family not in FAMILIES:
        raise CalibError(f"family must be one of {FAMILIES}, got {family!r}")
    return family


@dataclasses.dataclass(frozen=True, kw_only=True)
class QuestionRead:
    """One question of calib as scored. `logits_pass1` has one entry per span (None for a span pass 1 did not read)
    for the pipeline family, and is None as a whole for the graph family (M4). `never_held`: needed spans the
    shortlist never held (reported apart from the miss share, M12 point 4)."""
    question_id: str
    repo_id: str
    cluster_id: str
    kind: str
    tier: str
    n_in_unit: int
    never_held: int
    span_ids: Sequence[str]
    logits: Sequence[float]
    logits_pass1: Sequence[float | None] | None
    t: Sequence[int]
    s: Sequence[int]
    needed: Sequence[bool]

    def __post_init__(self):
        for f in ("question_id", "repo_id", "cluster_id"):
            _name(getattr(self, f), f)
        if self.kind not in KINDS:
            raise CalibError(f"{self.question_id}: kind {self.kind!r} is not one of {KINDS}")
        if self.tier not in TIERS:
            raise CalibError(f"{self.question_id}: tier {self.tier!r} is not a contract tier")
        _count(self.n_in_unit, "n_in_unit", 1)
        _count(self.never_held, "never_held", 0)
        for f in ("span_ids", "logits", "t", "s", "needed"):
            object.__setattr__(self, f, tuple(getattr(self, f)))
        n = len(self.span_ids)
        for f in ("logits", "t", "s", "needed"):
            if len(getattr(self, f)) != n:
                raise CalibError(f"{self.question_id}: {f} has {len(getattr(self, f))} entries for {n} spans")
        if len(set(self.span_ids)) != n:
            raise CalibError(f"{self.question_id}: a span is listed twice")
        for v in self.span_ids:
            _name(v, "span_id")
        for v in self.logits:
            if isinstance(v, bool) or not isinstance(v, (int, float)) or not math.isfinite(v):
                raise CalibError(f"{self.question_id}: a final logit must be a finite number, got {v!r}")
        if self.logits_pass1 is not None:
            object.__setattr__(self, "logits_pass1", tuple(self.logits_pass1))
            if len(self.logits_pass1) != n:
                raise CalibError(f"{self.question_id}: logits_pass1 has {len(self.logits_pass1)} entries for {n}")
            for v in self.logits_pass1:
                if v is not None and (isinstance(v, bool) or not isinstance(v, (int, float)) or not math.isfinite(v)):
                    raise CalibError(f"{self.question_id}: a pass-1 logit must be finite or None, got {v!r}")
        for v in self.needed:
            if not isinstance(v, (bool, np.bool_)):
                raise CalibError(f"{self.question_id}: needed must be True or False, got {v!r}")
        tokens(np.asarray(self.t, float) if n else np.zeros(0), "t")
        tokens(np.asarray(self.s, float) if n else np.zeros(0), "s")


@dataclasses.dataclass(frozen=True, eq=False)
class CalibSet:
    """One half of calib, column by column. Build it with `from_questions` (from the stored split) or `build`."""
    half: str
    family: str
    question_ids: tuple
    repo_ids: tuple
    cluster_ids: tuple
    kind: np.ndarray           # per question, code into KINDS
    tiers: tuple | None
    n_in_unit: np.ndarray | None
    never_held: np.ndarray     # per question
    q: np.ndarray              # per span: its question's index
    z: np.ndarray              # per span: final logit
    z1: np.ndarray | None      # per span: pass-1 logit, NaN where pass 1 did not read it; None for the graph family
    t: np.ndarray
    s: np.ndarray
    y: np.ndarray              # per span: needed
    span_ids: tuple | None

    @property
    def n_questions(self) -> int:
        return len(self.question_ids)

    @property
    def n_spans(self) -> int:
        return len(self.z)

    def span_kind(self) -> np.ndarray:
        return self.kind[self.q]

    @classmethod
    def build(cls, *, half, family, question_ids, cluster_ids, kind, never_held, q, z, z1, t, s, y,
              repo_ids=None, tiers=None, n_in_unit=None, span_ids=None) -> "CalibSet":
        check_half(half)
        check_family(family)
        qids = tuple(_name(v, "question_id") for v in question_ids)
        nq = len(qids)
        if nq == 0:
            raise CalibError("a half with no question")
        if len(set(qids)) != nq:
            raise CalibError("a question is listed twice")
        cids = tuple(_name(v, "cluster_id") for v in cluster_ids)
        rids = cids if repo_ids is None else tuple(_name(v, "repo_id") for v in repo_ids)
        k = np.asarray(kind)
        if k.dtype.kind in "US":
            bad = set(k.tolist()) - set(KINDS)
            if bad:
                raise CalibError(f"kinds {sorted(bad)} are not among {KINDS}")
            k = np.array([KINDS.index(v) for v in k.tolist()], np.int8)
        elif k.dtype.kind in "iu" and (k.size == 0 or (k.min() >= 0 and k.max() < len(KINDS))):
            k = k.astype(np.int8)
        else:
            raise CalibError("kind must hold kind names or codes 0..2")
        nh = np.asarray(never_held)
        if nh.dtype.kind not in "iu" or np.any(nh < 0):
            raise CalibError("never_held must be integers >= 0")
        for name, v in (("cluster_ids", cids), ("repo_ids", rids), ("kind", k), ("never_held", nh)):
            if len(v) != nq:
                raise CalibError(f"{name} has {len(v)} entries for {nq} questions")
        if tiers is not None:
            tiers = tuple(tiers)
            if len(tiers) != nq or not set(tiers) <= set(TIERS):
                raise CalibError("tiers must give one contract tier per question")
        if n_in_unit is not None:
            n_in_unit = np.asarray(n_in_unit)
            if len(n_in_unit) != nq or n_in_unit.dtype.kind not in "iu" or np.any(n_in_unit < 1):
                raise CalibError("n_in_unit must give one integer >= 1 per question")
        qa = np.asarray(q)
        if qa.ndim != 1 or qa.dtype.kind not in "iu" or (qa.size and (qa.min() < 0 or qa.max() >= nq)):
            raise CalibError("q must give each span its question's index")
        n = len(qa)
        za = np.asarray(z, float)
        if za.shape != (n,) or not np.all(np.isfinite(za)):
            raise CalibError("z must give one finite final logit per span")
        if family == "graph":
            if z1 is not None:
                raise CalibError("the graph family has no pass-1 logits (M4): pass z1=None")
            z1a = None
        else:
            if z1 is None:
                raise CalibError("the pipeline family needs the pass-1 logits (NaN for a span pass 1 did not read)")
            z1a = np.asarray(z1, float)
            if z1a.shape != (n,) or np.any(np.isinf(z1a)):
                raise CalibError("z1 must give one pass-1 logit or NaN per span")
        ta, sa = tokens(t, "t"), tokens(s, "s")
        ya = np.asarray(y)
        if ya.dtype != bool:
            raise CalibError("y must be booleans")
        for name, v in (("t", ta), ("s", sa), ("y", ya)):
            if v.shape != (n,):
                raise CalibError(f"{name} has shape {v.shape} for {n} spans")
        if span_ids is not None:
            span_ids = tuple(span_ids)
            if len(span_ids) != n:
                raise CalibError("span_ids must name every span")
        return cls(half, family, qids, rids, cids, k, tiers, n_in_unit, nh.astype(np.int64), qa.astype(np.int64),
                   za, z1a, ta, sa, ya, span_ids)

    @classmethod
    def from_questions(cls, half, family, questions, assignment: Mapping[str, str]) -> "CalibSet":
        """`assignment`: the stored split, {cluster_id: "A" | "B"} for the calib clusters (split.read_split)."""
        check_half(half)
        check_family(family)
        qs = list(questions)
        for x in qs:
            if not isinstance(x, QuestionRead):
                raise CalibError(f"expected QuestionRead, got {type(x).__name__}")
            h = assignment.get(x.cluster_id)
            if h is None:
                raise CalibError(f"{x.question_id}: cluster {x.cluster_id} is not a calib cluster of the stored split")
            if h != half:
                raise CalibError(f"{x.question_id}: cluster {x.cluster_id} is in half {h}, not in half {half}")
            if family == "graph" and x.logits_pass1 is not None:
                raise CalibError(f"{x.question_id}: the graph family has no pass-1 logits (M4)")
            if family == "pipeline" and x.logits_pass1 is None:
                raise CalibError(f"{x.question_id}: the pipeline family needs its pass-1 logits")
        counts = [len(x.span_ids) for x in qs]
        z1 = None if family == "graph" else [np.nan if v is None else v for x in qs for v in x.logits_pass1]
        return cls.build(
            half=half, family=family, question_ids=[x.question_id for x in qs],
            cluster_ids=[x.cluster_id for x in qs], repo_ids=[x.repo_id for x in qs],
            kind=np.array([KINDS.index(x.kind) for x in qs], np.int8), tiers=[x.tier for x in qs],
            n_in_unit=np.array([x.n_in_unit for x in qs], np.int64),
            never_held=np.array([x.never_held for x in qs], np.int64),
            q=np.repeat(np.arange(len(qs), dtype=np.int64), counts),
            z=np.array([v for x in qs for v in x.logits], float), z1=z1,
            t=np.array([v for x in qs for v in x.t], float), s=np.array([v for x in qs for v in x.s], float),
            y=np.array([bool(v) for x in qs for v in x.needed], bool),
            span_ids=[f"{x.question_id}#{v}" for x in qs for v in x.span_ids])
