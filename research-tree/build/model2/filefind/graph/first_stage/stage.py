"""The graph family's first stage: rows, the linear stage and its loss, the recall report (plan rows C32, C34; spec M13
points 1 and 4, M2 points 3 and 5, A7.c.1).

    t = question_table(raw, spec, right)                   # every candidate: forms X, offset b, the taken-whole mask
    r = select_rows(t, never_negative, rng, weight)        # positives, wrong rows taken whole, the rest sampled with pi
    loss, grad = loss_grad([r, ...], w)                    # A7.c.1's loss; corrected=False is M7's arm without M13
    fit = fit_linear(train_rows, valid_tables, lr=..., max_steps=..., patience=..., eval_every=...)

Score s = b + w . x. Loss of a question: -(1/|P|) sum_p log(e^{s_p} / (e^{s_p} + Z)), Z = sum over wrong rows taken whole
of e^{s_c} + sum over sampled rows of e^{s_c} / pi_c; a question enters with its weight over its kind's total (mb-LABEL's
`training_weights`). Never a negative (M13 point 1): right files and the files the caller names (its own patch files,
incidental rows, on the training group the files changing with a right file within `gap_days`); they stay out of
every denominator and every draw. A missing value enters the product as 0 (its flag column carries it; handed back).
Ranking: score, highest first, ties by mb-EVAL's `tie_key`. Recall at k: right files in the top k over right files.
"""
from __future__ import annotations

import dataclasses

import numpy as np

from filefind.eval.measure import tie_key
from filefind.graph.columns.table import forms, offset
from filefind.graph.columns.view import ColumnError

SAMPLE_TARGET = 200                        # M13 point 4: min(1, 200 / |rest|)
WHOLE_BLOCKS = ("A", "B", "C", "D", "E")   # a non-zero column in these, or a name match: taken whole
REPORT_AT = (200, 16)


@dataclasses.dataclass(frozen=True)
class QuestionTable:
    question_id: str
    kind: str
    candidates: tuple
    X: np.ndarray        # forms, in the manifest's order (NaN where a value does not exist)
    b: np.ndarray        # the offset
    whole: np.ndarray    # bool: taken whole when wrong
    right: frozenset     # the rankable right files


def taken_whole(raw, spec) -> np.ndarray:
    m = np.zeros(len(raw.candidates), dtype=bool)
    for c in spec:
        if c.block in WHOLE_BLOCKS:
            x = np.asarray(raw.cols[c.name], dtype=np.float64)
            m |= np.isfinite(x) & (x != 0)
    return m | (raw.cols["G.paths"] > 0) | (raw.cols["G.idents"] > 0)


def question_table(raw, spec, right) -> QuestionTable:
    return QuestionTable(raw.question_id, raw.kind, tuple(raw.candidates), forms(raw, spec), offset(raw),
                         taken_whole(raw, spec), frozenset(right))


@dataclasses.dataclass(frozen=True)
class Rows:
    question_id: str
    X: np.ndarray
    b: np.ndarray
    label: np.ndarray    # 1 right, 0 wrong
    pi: np.ndarray       # inclusion probability (1 for positives and rows taken whole)
    sampled: np.ndarray  # bool
    weight: float        # the question's weight over its kind's total


def question_weight(tw, question_id: str, kind: str) -> float:
    """mb-LABEL's TrainingWeights: the question's weight divided by its kind's total (M9 point 3)."""
    if question_id not in tw.weight or kind not in tw.kind_total:
        raise ColumnError(f"{question_id}: no training weight for it or its kind {kind!r}")
    return tw.weight[question_id] / tw.kind_total[kind]


def select_rows(t: QuestionTable, never_negative, rng, weight: float) -> Rows:
    if not isinstance(rng, np.random.Generator):
        raise ColumnError("rng must be a numpy Generator (the draw is reproduced from its seed)")
    pos = [i for i, c in enumerate(t.candidates) if c in t.right]
    if not pos:
        raise ColumnError(f"{t.question_id}: no right file among the candidates gives no training pair")
    banned = set(t.right) | set(never_negative)
    wrong = [i for i, c in enumerate(t.candidates) if c not in banned]
    whole = [i for i in wrong if t.whole[i]]
    rest = [i for i in wrong if not t.whole[i]]
    pi = min(1.0, SAMPLE_TARGET / len(rest)) if rest else 1.0
    kept = [i for i, u in zip(rest, rng.random(len(rest))) if u < pi]
    idx = pos + whole + kept
    n_fixed = len(pos) + len(whole)
    return Rows(t.question_id, t.X[idx], t.b[idx],
                np.array([1.0] * len(pos) + [0.0] * (len(idx) - len(pos))),
                np.array([1.0] * n_fixed + [pi] * len(kept)),
                np.array([False] * n_fixed + [True] * len(kept)), float(weight))


def _design(x, cols):
    x = x if cols is None else x[:, cols]
    return np.nan_to_num(x, nan=0.0)


def question_loss_grad(s, label, pi, sampled, corrected=True):
    """L(q) and dL/ds for one question's rows."""
    pos = np.flatnonzero(label == 1)
    neg = np.flatnonzero(label != 1)
    mult = np.where(sampled, 1.0 / pi, 1.0) if corrected else np.ones_like(pi)
    z = s[neg] + np.log(mult[neg])
    loss, g = 0.0, np.zeros_like(s)
    for p in pos:
        terms = np.concatenate(([s[p]], z))
        top = terms.max()
        lse = top + np.log(np.exp(terms - top).sum())
        prob = np.exp(terms - lse)
        loss -= s[p] - lse
        g[p] -= 1.0 - prob[0]
        g[neg] += prob[1:]
    return loss / len(pos), g / len(pos)


def loss_grad(rows, w, corrected=True, cols=None):
    """The weighted sum over questions of A7.c.1's loss, and its gradient in w."""
    w = np.asarray(w, dtype=np.float64)
    total, grad = 0.0, np.zeros_like(w)
    for r in rows:
        x = _design(r.X, cols)
        l, g = question_loss_grad(r.b + x @ w, r.label, r.pi, r.sampled, corrected)
        total += r.weight * l
        grad += r.weight * (x.T @ g)
    return total, grad


def ranked(t: QuestionTable, s) -> list:
    return [t.candidates[i] for i in sorted(range(len(s)), key=lambda i: (-s[i], tie_key(t.question_id, t.candidates[i])))]


def recall_at(order, right, k: int) -> float:
    right = set(right)
    if not right:
        raise ColumnError("recall needs at least one right file")
    return len(right & set(order[:k])) / len(right)


def report(fit: str, tables, score) -> dict:
    """Recall at 200 and at 16 of one fit on the questions it is scored on (every fit reports both)."""
    per = {}
    for t in tables:
        o = ranked(t, score(t))
        per[t.question_id] = {f"recall_at_{k}": recall_at(o, t.right, k) for k in REPORT_AT}
    if not per:
        raise ColumnError(f"{fit}: no question to report on")
    out = {"fit": fit, "questions": len(per), "per_question": per}
    for k in REPORT_AT:
        out[f"recall_at_{k}"] = float(np.mean([v[f"recall_at_{k}"] for v in per.values()]))
    return out


def linear_score(w, cols=None):
    def score(t):
        return t.b + _design(t.X, cols) @ np.asarray(w, dtype=np.float64)
    return score


@dataclasses.dataclass(frozen=True)
class LinearFit:
    name: str
    w: np.ndarray
    step: int
    report: dict


def fit_linear(train_rows, valid_tables, *, lr, max_steps, patience, eval_every, corrected=True, cols=None,
               name="linear") -> LinearFit:
    """Full-batch gradient steps from w = 0; recall at 200 on the validation questions every `eval_every` steps; the
    best w kept (a later one only if strictly better); stops after `patience` evaluations without a rise. The step
    size, steps and patience are the caller's (not fixed by the designs: handed back)."""
    for v, nm in ((lr, "lr"), (max_steps, "max_steps"), (patience, "patience"), (eval_every, "eval_every")):
        if v is None or v <= 0:
            raise ColumnError(f"{nm} must be given and positive")
    d = (train_rows[0].X.shape[1] if cols is None else len(cols))
    w = np.zeros(d)

    def r200(wv):
        return report(name, valid_tables, linear_score(wv, cols))["recall_at_200"]

    best, best_w, best_step, since = r200(w), w.copy(), 0, 0
    for step in range(1, max_steps + 1):
        _, g = loss_grad(train_rows, w, corrected, cols)
        w = w - lr * g
        if step % eval_every == 0:
            r = r200(w)
            if r > best:
                best, best_w, best_step, since = r, w.copy(), step, 0
            else:
                since += 1
                if since >= patience:
                    break
    rep = report(name, valid_tables, linear_score(best_w, cols))
    rep["corrected"] = bool(corrected)
    rep["train_loss"] = float(loss_grad(train_rows, best_w, corrected, cols)[0])
    return LinearFit(name, best_w, best_step, rep)
