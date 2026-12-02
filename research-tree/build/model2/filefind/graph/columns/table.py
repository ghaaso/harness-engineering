"""The table: its columns by block, the three forms, the manifest with its asserted count, and the offset b (plan rows
C30, C32; spec M1 "Forms", "The offset b").

    spec = column_spec(kept_d)          # kept_d: the path types left after kept_path_types() on the training rows
    n = write_manifest(path, spec)      # writes {count, columns: [{name, block, form, column}]}; asserts the count
    x = forms(raw, spec)                # (candidates x count), in the manifest's order
    b = offset(raw)

Every amount enters three ways: log(1 + x); its percentile among the question's candidates (the mid-rank: below plus
half of equal, over the candidates whose value exists); x over the largest value among them. Flags enter as they are.
A value that does not exist is NaN in its forms and sets a flag of its own (`<column>.missing`); it is never a zero.
The 8-bit codes are mb-ROWS'.
"""
from __future__ import annotations

import dataclasses
import json
from pathlib import Path

import numpy as np

from .blocks import B_NAMES, DECAYS, GROUPS, PATH_TYPES, WEIGHTS, canonical
from .view import LINK_KINDS, START_KINDS, ColumnError

AMOUNT, FLAG = "amount", "flag"
FORMS = ("log", "pct", "rel")
SPEC_COUNTS = {"A": 132, "B": 39, "C": 6, "E": 36, "F": 2, "G": 9, "H": 27, "R": 5}   # M1's table, before forms
D_MAX = 468 * 3
BLOCKS = ("A", "B", "C", "D", "E", "F", "G", "H", "R")


@dataclasses.dataclass(frozen=True)
class Col:
    name: str
    block: str
    kind: str        # amount | flag
    can_miss: bool   # the value may not exist (then its forms are NaN and its flag is 1)


def column_spec(kept_d=None) -> tuple:
    """Every column of the table, in order. `kept_d`: the (start kind, path type) pairs kept, None for all."""
    c = []
    for k in START_KINDS:
        c += [Col(f"A.{k}.{w}.{d}", "A", AMOUNT, d.startswith("e")) for w in WEIGHTS for d in DECAYS]
    for k in START_KINDS:
        c += [Col(f"B.{k}.{n}", "B", AMOUNT, n in ("max", "over_cand", "age_days", "age_events")) for n in B_NAMES]
    for k in START_KINDS:
        c += [Col(f"C.{k}.sum", "C", AMOUNT, True), Col(f"C.{k}.last", "C", AMOUNT, True)]
    for k in START_KINDS:
        for t in PATH_TYPES:
            if kept_d is None or (k, t) in kept_d:
                c += [Col(f"D.{k}.{t}.{x}", "D", AMOUNT, False) for x in ("count", "mid", "starts")]
    for k in START_KINDS:
        c += [Col(f"E.{k}.{g}.{x}", "E", AMOUNT, True) for g in GROUPS for x in ("mass", "rel", "hops")]
    c += [Col("F.bm25", "F", AMOUNT, False), Col("F.cos", "F", AMOUNT, True)]
    c += [Col(f"G.{n}", "G", AMOUNT, False) for n in ("span_bm25", "path_bm25", "idents", "paths", "named_w")]
    c += [Col("G.trace", "G", FLAG, False)]
    c += [Col(f"G.{n}", "G", AMOUNT, True) for n in ("depth", "cos_max", "cos_top3")]
    c += [Col(f"H.deg.{k}", "H", AMOUNT, False) for k in LINK_KINDS]
    c += [Col("H.own_sum", "H", AMOUNT, False), Col("H.own_count", "H", AMOUNT, False)]
    c += [Col(f"H.{n}", "H", AMOUNT, True) for n in ("created_days", "created_events", "last_days", "last_events",
                                                       "tokens")]
    c += [Col("H.test", "H", FLAG, False), Col("H.folder_depth", "H", AMOUNT, False),
          Col("H.main_lang", "H", FLAG, False), Col("H.has_defs", "H", FLAG, False)]
    c += [Col(f"H.ret{k}", "H", AMOUNT, True) for k in (2, 3, 4, 5)]
    c += [Col("R.files", "R", AMOUNT, False), Col("R.events", "R", AMOUNT, False)]
    c += [Col(f"R.{n}", "R", AMOUNT, True) for n in ("pace", "median_n", "days")]
    per = {b: sum(1 for x in c if x.block == b) for b in BLOCKS}
    for b, n in SPEC_COUNTS.items():
        if per[b] != n:
            raise ColumnError(f"block {b} has {per[b]} columns; M1's table gives {n}")
    if per["D"] % 9 or per["D"] > D_MAX:
        raise ColumnError(f"block D has {per['D']} columns; M1 gives 3 per path type and start kind, at most {D_MAX}")
    return tuple(c)


def manifest(spec) -> list:
    out = []
    for c in spec:
        if c.kind == FLAG:
            out.append({"name": c.name, "block": c.block, "form": "flag", "column": c.name})
            continue
        out += [{"name": f"{c.name}.{f}", "block": c.block, "form": f, "column": c.name} for f in FORMS]
        if c.can_miss:
            out.append({"name": f"{c.name}.missing", "block": c.block, "form": "missing", "column": c.name})
    return out


def expected_count(spec) -> int:
    return sum(1 if c.kind == FLAG else len(FORMS) + int(c.can_miss) for c in spec)


def write_manifest(path, spec) -> int:
    """Write the manifest and assert its count: read back, it holds exactly the columns the spec gives, each once."""
    m = manifest(spec)
    n = expected_count(spec)
    Path(path).write_text(json.dumps({"count": n, "columns": m}, indent=1), encoding="utf-8")
    back = json.loads(Path(path).read_text(encoding="utf-8"))
    names = [e["name"] for e in back["columns"]]
    if back["count"] != n or len(names) != n or len(set(names)) != n:
        raise ColumnError(f"manifest count {back['count']}, {len(names)} entries, {len(set(names))} distinct; "
                          f"the spec gives {n}")
    return n


def percentile(x) -> np.ndarray:
    x = np.asarray(x, dtype=np.float64)
    ok = np.isfinite(x)
    out = np.full(x.shape, np.nan)
    v = np.sort(x[ok])
    if v.size:
        lo = np.searchsorted(v, x[ok], side="left")
        hi = np.searchsorted(v, x[ok], side="right")
        out[ok] = (lo + 0.5 * (hi - lo)) / v.size
    return out


def forms(raw, spec) -> np.ndarray:
    """The question's rows: one per candidate, one value per manifest entry, in the manifest's order."""
    out = []
    for c in spec:
        if c.name not in raw.cols:
            raise ColumnError(f"{raw.question_id}: column {c.name} was not computed")
        x = np.asarray(raw.cols[c.name], dtype=np.float64)
        miss = ~np.isfinite(x)
        if miss.any() and not c.can_miss:
            raise ColumnError(f"{raw.question_id}: {c.name} has a missing value but is declared never missing")
        if c.kind == FLAG:
            out.append(x)
            continue
        if np.any(x[~miss] <= -1):
            raise ColumnError(f"{raw.question_id}: {c.name} holds a value <= -1, where log(1 + x) does not exist")
        top = x[~miss].max() if (~miss).any() else np.nan
        rel = np.where(miss, np.nan, (x / top) if top != 0 else 0.0)
        out += [np.log1p(x), percentile(x), rel]
        if c.can_miss:
            out.append(miss.astype(np.float64))
    return np.column_stack(out) if out else np.zeros((len(raw.candidates), 0))


def offset(raw) -> np.ndarray:
    """b, in a form that keeps the baseline's order (M1): change log(1 + baseline 1); task words log(1 + baseline 5),
    a named file the question's largest such value plus its named weight; error 1 + 1/depth for a trace file, else 0."""
    if raw.kind == "change":
        return np.log1p(raw.cols[canonical("change")])
    if raw.kind == "issue":
        words = np.log1p(raw.cols["G.span_bm25"])
        named = raw.cols["G.named_w"]
        top = words.max() if words.size else 0.0
        return np.where(named > 0, top + named, words)
    if raw.kind == "error":
        d = raw.cols["G.depth"]
        return np.where(np.isfinite(d), 1.0 + 1.0 / np.where(np.isfinite(d), d, 1.0), 0.0)
    raise ColumnError(f"question kind {raw.kind!r} has no offset")


def kept_path_types(train_raws) -> frozenset:
    """The (start kind, path type) pairs whose three columns are not zero on every training row."""
    keep = set()
    for r in train_raws:
        for k in START_KINDS:
            for t in PATH_TYPES:
                if (k, t) not in keep and any(np.any(r.cols[f"D.{k}.{t}.{x}"] != 0) for x in ("count", "mid", "starts")):
                    keep.add((k, t))
    return frozenset(keep)
