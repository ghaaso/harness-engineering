"""The 7:30 table of spec M12: "both values of C, both units, two and three actions, tokens sent at lambda = 0 and at
the chosen lambda", read on the validation repositories with M9's weights and intervals.

The decisions themselves (the map, the cost table, the shift) are the calibration unit's; this table takes each
configuration's action per span and reads it. Sixteen rows: C in {1,900, 10,200} x unit {repository, question} x
actions {2, 3} x lambda {0, chosen}. A row missing raises.

Columns, each a weighted reading (the one number over kinds and tiers, with its interval):
- miss: of the needed spans the reader read, the share given no action (M12 point 4's loss, per question);
- pointer_only: of those, the share sent as a pointer only (reported apart: whether a pointer counts as sent is not
  stated; see NOTES.md, "Handed back");
- never_held: the needed spans the shortlist never held, a separate miss share (M12 point 4);
- exact_set: the bodies sent are exactly the needed spans read (CP 359, the exact-set rate);
- body_tokens, pointer_tokens: tokens sent per question; unneeded_tokens: body tokens of spans not needed (CP 360).
Misses are also given per kind (M12 point 4: "misses are reported per kind").
"""
from __future__ import annotations

import dataclasses
from typing import Mapping, Sequence

from .design import Design, EvalError, Obs
from .interval import Reading, TooFewClusters, reading

C_VALUES = (1900, 10200)          # CP 360 and the mean (M12 point 3)
UNITS = ("repository", "question")
ACTIONS = (2, 3)
LAMBDAS = ("zero", "chosen")
COLUMNS = ("miss", "pointer_only", "never_held", "exact_set", "body_tokens", "pointer_tokens", "unneeded_tokens")


@dataclasses.dataclass(frozen=True)
class SpanOutcome:
    span_id: str
    tokens: int            # t, the body's tokens
    pointer_tokens: int    # s, the pointer's own tokens
    needed: bool
    action: str            # body, pointer, none


@dataclasses.dataclass(frozen=True)
class Case:
    question_id: str
    repo_id: str
    kind: str
    tier: str
    n_in_unit: int
    p_draw: float
    never_held: int        # needed spans the shortlist never held


@dataclasses.dataclass(frozen=True)
class Config:
    C: int
    unit: str
    actions: int
    lam: str               # zero or chosen
    lam_value: float


def _values(c: Case, spans: Sequence[SpanOutcome], actions: int) -> dict[str, float | None]:
    ids = [s.span_id for s in spans]
    if len(ids) != len(set(ids)):
        raise EvalError(f"{c.question_id}: a span repeats")
    for s in spans:
        if s.action not in ("body", "pointer", "none"):
            raise EvalError(f"{c.question_id} {s.span_id}: action {s.action!r}")
        if actions == 2 and s.action == "pointer":
            raise EvalError(f"{c.question_id} {s.span_id}: a pointer in a two-action configuration")
        if s.tokens < 0 or s.pointer_tokens < 0:
            raise EvalError(f"{c.question_id} {s.span_id}: negative tokens")
    if c.never_held < 0:
        raise EvalError(f"{c.question_id}: never_held < 0")
    need = [s for s in spans if s.needed]
    body = {s.span_id for s in spans if s.action == "body"}
    v: dict[str, float | None] = {
        "miss": sum(s.action == "none" for s in need) / len(need) if need else None,
        "pointer_only": sum(s.action == "pointer" for s in need) / len(need) if need else None,
        "never_held": c.never_held / (len(need) + c.never_held) if need or c.never_held else None,
        "exact_set": float(body == {s.span_id for s in need}),
        "body_tokens": float(sum(s.tokens for s in spans if s.action == "body")),
        "pointer_tokens": float(sum(s.pointer_tokens for s in spans if s.action == "pointer")),
        "unneeded_tokens": float(sum(s.tokens for s in spans if s.action == "body" and not s.needed)),
    }
    return v


@dataclasses.dataclass(frozen=True)
class Row:
    config: Config
    columns: Mapping[str, Reading | None]
    questions: Mapping[str, int]       # per column: questions with a value


def table(cases: Sequence[Case], configs: Mapping[Config, Mapping[str, Sequence[SpanOutcome]]], design: Design, *,
          stratum_order: Sequence[str]) -> tuple[Row, ...]:
    if design.group != "valid":
        raise EvalError("the 7:30 table is read on the validation repositories")
    want = {(C, u, a, l) for C in C_VALUES for u in UNITS for a in ACTIONS for l in LAMBDAS}
    got = [(k.C, k.unit, k.actions, k.lam) for k in configs]
    if len(got) != len(set(got)) or set(got) != want:
        raise EvalError(f"the table needs exactly the 16 configurations; missing {sorted(want - set(got))}, "
                        f"not asked {sorted(set(got) - want)}")
    rows = []
    for cfg in sorted(configs, key=lambda k: (C_VALUES.index(k.C), UNITS.index(k.unit), k.actions, LAMBDAS.index(k.lam))):
        if cfg.lam == "zero" and cfg.lam_value != 0:
            raise EvalError(f"{cfg}: the zero row must carry lambda 0")
        if cfg.lam_value < 0:
            raise EvalError(f"{cfg}: lambda >= 0 (M12 point 4)")
        out = configs[cfg]
        if set(out) != {c.question_id for c in cases}:
            raise EvalError(f"{cfg}: outcomes must cover exactly the questions read")
        obs = {k: [] for k in COLUMNS}
        for c in cases:
            for k, v in _values(c, out[c.question_id], cfg.actions).items():
                if v is not None:
                    obs[k].append(Obs(c.question_id, c.repo_id, c.kind, c.tier, c.n_in_unit, c.p_draw, v))
        cols, nq = {}, {}
        for k in COLUMNS:
            nq[k] = len(obs[k])
            try:
                cols[k] = reading(obs[k], design, stratum_order=stratum_order) if obs[k] else None
            except TooFewClusters:
                cols[k] = None
        rows.append(Row(cfg, cols, nq))
    return tuple(rows)


def text(rows: Sequence[Row]) -> str:
    head = "C      unit        act lambda          " + "  ".join(f"{c:>22}" for c in COLUMNS)
    lines = [head]
    for r in rows:
        k = r.config
        cells = []
        for c in COLUMNS:
            rd = r.columns[c]
            cells.append(f"{'n/a':>22}" if rd is None else
                         f"{rd.combined.estimate:>11.4f} +-{rd.combined.half_width:<8.4f}")
        lines.append(f"{k.C:<6} {k.unit:<11} {k.actions:>3} {k.lam:<6} {k.lam_value:<8.4g} " + "  ".join(cells))
        miss = r.columns["miss"]
        if miss is not None:
            lines.append("       misses per kind: " + ", ".join(f"{kk} {v:.4f}" for kk, v in miss.kind_estimates.items()))
    note = next((rd.combined.note for r in rows for rd in r.columns.values() if rd is not None), "")
    if note:
        lines.append(note)
    return "\n".join(lines)
