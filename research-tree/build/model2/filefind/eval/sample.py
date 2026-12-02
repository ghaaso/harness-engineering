"""The fixed validation sample read at every checkpoint (spec M9 point 2; CP 354-356), and the per-repository draw of
the 7:30 reading when the validation group is larger than card 3's half hour holds (M5 point 5).

In every validation repository up to `size` questions (all, if fewer), drawn once without replacement, the same number
from every tier the repository has, probabilities kept. "The same number from every tier" is read as: every tier gives
min(its questions, k), with k the largest whole number that keeps the repository's total at or under `size` (a tier
with fewer questions than k gives all of them; the others give k). Listed under "Handed back" in NOTES.md.

The draw is among all of the repository's questions in the group; a question with no rankable right file is drawn like
any other and then has no value (a domain of the sample; the ratio estimator reads it correctly, I 2.1).
"""
from __future__ import annotations

import dataclasses
import json
from collections import defaultdict
from typing import Iterable, Sequence

import numpy as np

from .design import Design, EvalError

CHECKPOINT_SIZE = 500  # CP 355: "500 fixed validation questions from every validation repository"


@dataclasses.dataclass(frozen=True)
class Drawn:
    question_id: str
    repo_id: str
    tier: str
    p_draw: float


def per_tier_counts(available: dict[str, int], size: int) -> dict[str, int]:
    """tier -> how many to draw, for one repository."""
    if size < 1:
        raise EvalError("a sample size must be at least 1")
    total = sum(available.values())
    if total <= size:
        return dict(available)
    k = 0
    while sum(min(n, k + 1) for n in available.values()) <= size:
        k += 1
    return {t: min(n, k) for t, n in available.items()}


def draw(questions: Iterable, design: Design, *, size: int = CHECKPOINT_SIZE, seed: int) -> tuple[Drawn, ...]:
    """`questions`: rows with question_id, tier and a repo id (attribute `repo_id`, or the id's first part).
    Only the validation group is sampled here (M9 point 1: the checkpoint sample is the valid group's)."""
    if design.group != "valid":
        raise EvalError(f"the checkpoint sample is drawn from the valid group, not {design.group!r}")
    if isinstance(seed, bool) or not isinstance(seed, int):
        raise EvalError("the draw needs an explicit integer seed (it is drawn once and stored)")
    by_repo: dict[str, dict[str, list[str]]] = defaultdict(lambda: defaultdict(list))
    seen = set()
    for q in questions:
        qid = q.question_id
        if qid in seen:
            raise EvalError(f"{qid}: listed twice")
        seen.add(qid)
        rid = getattr(q, "repo_id", None) or qid.split("/")[0]
        design.repo(rid)  # raises for a repository outside the valid group
        by_repo[rid][q.tier].append(qid)
    if not by_repo:
        raise EvalError("no questions to draw from")
    rng = np.random.default_rng(seed)
    out = []
    for rid in sorted(by_repo):
        tiers = by_repo[rid]
        counts = per_tier_counts({t: len(v) for t, v in tiers.items()}, size)
        for t in sorted(tiers):
            ids = sorted(tiers[t])
            k = counts[t]
            pick = rng.choice(len(ids), size=k, replace=False) if k < len(ids) else np.arange(len(ids))
            p = k / len(ids)
            out.extend(Drawn(ids[i], rid, t, p) for i in sorted(int(x) for x in pick))
    return tuple(out)


def dump(drawn: Sequence[Drawn]) -> str:
    """The sample as stored with the package's frozen inputs (one JSON line per question, sorted)."""
    return "".join(json.dumps(dataclasses.asdict(d), sort_keys=True) + "\n"
                   for d in sorted(drawn, key=lambda d: d.question_id))


def load(text: str) -> tuple[Drawn, ...]:
    out = []
    for i, line in enumerate(text.splitlines(), 1):
        if not line.strip():
            continue
        d = json.loads(line)
        if set(d) != {"question_id", "repo_id", "tier", "p_draw"}:
            raise EvalError(f"sample line {i}: keys must be question_id, repo_id, tier, p_draw")
        out.append(Drawn(d["question_id"], d["repo_id"], d["tier"], float(d["p_draw"])))
    return tuple(out)
