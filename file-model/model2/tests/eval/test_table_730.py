"""The 7:30 table of M12 (row mb-EVAL; spec M12 "Units": "mb-EVAL prints the 7:30 table: both values of C, both units,
two and three actions, tokens sent at lambda = 0 and at the chosen lambda"; M12 point 4: misses per kind, and needed
spans the shortlist never held as a separate miss share).

Sixteen rows: C in {1,900, 10,200} x unit {repository, question} x actions {2, 3} x lambda {0, chosen}. Each column is
a weighted reading. The breaks these catch: a configuration missing or doubled; a pointer counted in a two-action row;
a miss share over the wrong denominator; never-held spans folded into the miss share; tokens of needed spans counted
as unneeded; misses not given per kind; a table read on another group.

Design: four repositories with weight 1, S1 = {gh-1, gh-2}, S2 = {gh-3, gh-4}; one question each. gh-1 and gh-3 ask
change questions (tier C1), gh-2 and gh-4 error questions (tier E1), so each (kind, tier) cell holds a cluster of each
stratum. The one number is the mean over the two kinds of each kind's mean.
"""
import pytest

from evalkit import even_design
from filefind.eval.design import Design, EvalError
from filefind.eval.table730 import ACTIONS, C_VALUES, LAMBDAS, UNITS, Case, Config, SpanOutcome, table, text

DESIGN = Design.for_group(even_design(("S1", "S2"), per=2), "valid")
ORDER = ["S1", "S2"]
CASES = [Case("gh-1/q", "gh-1", "change", "C1", 1, 1.0, 1), Case("gh-2/q", "gh-2", "error", "E1", 1, 1.0, 0),
         Case("gh-3/q", "gh-3", "change", "C1", 1, 1.0, 2), Case("gh-4/q", "gh-4", "error", "E1", 1, 1.0, 0)]


def sp(sid, t, s, needed, action):
    return SpanOutcome(sid, t, s, needed, action)


# Three actions (span: tokens t, pointer tokens s, needed, action):
#   gh-1: s1 100/10 needed body; s2 50/10 needed pointer; s3 200/10 unneeded body; s4 80/10 needed none; 1 never held
#         miss 1/3, pointer_only 1/3, never_held 1/(3 + 1) = 1/4, exact 0, body 300, pointer 10, unneeded 200
#   gh-2: s1 60/5 needed body; s2 40/5 unneeded none
#         miss 0, pointer_only 0, never_held 0, exact 1, body 60, pointer 0, unneeded 0
#   gh-3: s1 30/5 needed none; s2 70/5 needed none; 2 never held
#         miss 1, pointer_only 0, never_held 2/(2 + 2) = 1/2, exact 0, body 0, pointer 0, unneeded 0
#   gh-4: s1 90/8 needed pointer; s2 20/8 unneeded body
#         miss 0, pointer_only 1, never_held 0, exact 0, body 20, pointer 8, unneeded 20
THREE = {"gh-1/q": [sp("s1", 100, 10, True, "body"), sp("s2", 50, 10, True, "pointer"),
                    sp("s3", 200, 10, False, "body"), sp("s4", 80, 10, True, "none")],
         "gh-2/q": [sp("s1", 60, 5, True, "body"), sp("s2", 40, 5, False, "none")],
         "gh-3/q": [sp("s1", 30, 5, True, "none"), sp("s2", 70, 5, True, "none")],
         "gh-4/q": [sp("s1", 90, 8, True, "pointer"), sp("s2", 20, 8, False, "body")]}
# Two actions: the same, a pointer becoming no action (gh-1 s2, gh-4 s1).
TWO = {q: [sp(x.span_id, x.tokens, x.pointer_tokens, x.needed, "none" if x.action == "pointer" else x.action)
           for x in v] for q, v in THREE.items()}


def configs(override=None):
    out = {}
    for C in C_VALUES:
        for u in UNITS:
            for a in ACTIONS:
                for lam in LAMBDAS:
                    out[Config(C, u, a, lam, 0.0 if lam == "zero" else 0.3)] = THREE if a == 3 else TWO
    out.update(override or {})
    return out


def row(rows, C, unit, actions, lam):
    (r,) = [x for x in rows if (x.config.C, x.config.unit, x.config.actions, x.config.lam) == (C, unit, actions, lam)]
    return r


def est(r, col):
    return r.columns[col].combined.estimate


def test_sixteen_rows_once_each():
    rows = table(CASES, configs(), DESIGN, stratum_order=ORDER)
    got = sorted((r.config.C, r.config.unit, r.config.actions, r.config.lam) for r in rows)
    assert got == sorted((C, u, a, l) for C in (1900, 10200) for u in ("repository", "question") for a in (2, 3)
                         for l in ("zero", "chosen"))
    assert len(rows) == 16


def test_three_action_row_by_hand():
    # Per kind (change: gh-1, gh-3; error: gh-2, gh-4), then the mean of the two kinds:
    #   miss          change (1/3 + 1)/2 = 2/3     error (0 + 0)/2 = 0       -> 1/3
    #   pointer_only  change (1/3 + 0)/2 = 1/6     error (0 + 1)/2 = 1/2     -> 1/3
    #   never_held    change (1/4 + 1/2)/2 = 3/8   error 0                   -> 3/16
    #   exact_set     change 0                     error (1 + 0)/2 = 1/2     -> 1/4
    #   body_tokens   change (300 + 0)/2 = 150     error (60 + 20)/2 = 40    -> 95
    #   pointer_tokens change (10 + 0)/2 = 5       error (0 + 8)/2 = 4       -> 4.5
    #   unneeded      change (200 + 0)/2 = 100     error (0 + 20)/2 = 10     -> 55
    r = row(table(CASES, configs(), DESIGN, stratum_order=ORDER), 1900, "repository", 3, "zero")
    want = {"miss": 1 / 3, "pointer_only": 1 / 3, "never_held": 3 / 16, "exact_set": 1 / 4, "body_tokens": 95,
            "pointer_tokens": 4.5, "unneeded_tokens": 55}
    assert {k: est(r, k) for k in want} == pytest.approx(want)
    assert r.columns["miss"].kind_estimates == pytest.approx({"change": 2 / 3, "error": 0.0})


def test_two_action_row_by_hand():
    # gh-1: needed s1 body, s2 none, s4 none -> miss 2/3; gh-4: needed s1 none -> miss 1; pointers send nothing.
    #   miss change (2/3 + 1)/2 = 5/6, error (0 + 1)/2 = 1/2 -> (5/6 + 1/2)/2 = 2/3;  pointer_tokens 0
    r = row(table(CASES, configs(), DESIGN, stratum_order=ORDER), 10200, "question", 2, "chosen")
    assert est(r, "miss") == pytest.approx(2 / 3)
    assert est(r, "pointer_only") == pytest.approx(0.0)
    assert est(r, "pointer_tokens") == pytest.approx(0.0)
    assert est(r, "never_held") == pytest.approx(3 / 16)       # never-held spans do not move with the actions


def test_the_printed_table_has_sixteen_rows_and_misses_per_kind():
    out = text(table(CASES, configs(), DESIGN, stratum_order=ORDER))
    lines = out.splitlines()
    assert sum(1 for ln in lines if ln.startswith(("1900 ", "10200 "))) == 16
    assert "misses per kind: change 0.6667, error 0.0000" in out      # a three-action row (miss 2/3 and 0)
    assert "between-stratum" in lines[-1]


def test_refusals():
    full = configs()
    some = dict(list(full.items())[:15])
    with pytest.raises(EvalError):                         # a configuration missing
        table(CASES, some, DESIGN, stratum_order=ORDER)
    with pytest.raises(EvalError):                         # a pointer in a two-action row
        table(CASES, configs({Config(1900, "repository", 2, "zero", 0.0): THREE}), DESIGN, stratum_order=ORDER)
    with pytest.raises(EvalError):                         # the zero row with a lambda that is not zero
        bad = {(Config(k.C, k.unit, k.actions, k.lam, 0.1) if k.lam == "zero" else k): v for k, v in full.items()}
        table(CASES, bad, DESIGN, stratum_order=ORDER)
    with pytest.raises(EvalError):                         # a negative lambda
        bad = {(Config(k.C, k.unit, k.actions, k.lam, -0.1) if k.lam == "chosen" else k): v for k, v in full.items()}
        table(CASES, bad, DESIGN, stratum_order=ORDER)
    with pytest.raises(EvalError):                         # outcomes for fewer questions than are read
        table(CASES, {k: {q: v for q, v in o.items() if q != "gh-4/q"} for k, o in full.items()}, DESIGN,
              stratum_order=ORDER)
    calib = {r.repo_id: r for r in even_design(("S1", "S2"), per=2, group="calib").values()}
    with pytest.raises(EvalError):                         # read on another group than validation
        table(CASES, full, Design.for_group(calib, "calib"), stratum_order=ORDER)
