"""The shuffle test's scorer and the chance level (spec M15 point 5; DC 279-280; INVENTORY C59; I point 15).

- Answers are shuffled between questions inside each repository (`shuffle_answers`).
- Chance is the level of a ranker that ignores the question: per repository, a uniform order's expected measure, and
  the order by how often a file is an answer in training; each averaged with M9's weights (`chance_levels`). The
  expected measure of an order with ties takes every tie as broken uniformly at random (measure.expected_share_with_ties),
  so no key decides it.
- The test passes when the shuffled model's interval holds that level or lies below it: its lower end is at or below
  the level (`shuffle_verdict`). Which of the two levels is "that level" is not said; both verdicts are given, and the
  point is listed under "Handed back" in NOTES.md.
"""
from __future__ import annotations

import dataclasses
from collections import defaultdict
from typing import Collection, Mapping, Sequence

import numpy as np

from .design import Design, EvalError, Obs
from .interval import Interval, Reading, reading
from .measure import expected_share_with_ties


def shuffle_answers(answers: Mapping[str, Collection[str]], repo_of: Mapping[str, str], *, seed: int) -> dict:
    """question -> the answer set of another question of the same repository (a uniform permutation per
    repository). Every repository keeps its multiset of answer sets; no answer crosses repositories."""
    if isinstance(seed, bool) or not isinstance(seed, int):
        raise EvalError("the shuffle needs an explicit integer seed")
    missing = set(answers) - set(repo_of)
    if missing:
        raise EvalError(f"no repository for {sorted(missing)[:5]}")
    rng = np.random.default_rng(seed)
    by_repo: dict[str, list[str]] = defaultdict(list)
    for q in sorted(answers):
        by_repo[repo_of[q]].append(q)
    out = {}
    for r in sorted(by_repo):
        qs = by_repo[r]
        perm = rng.permutation(len(qs))
        for q, i in zip(qs, perm):
            out[q] = frozenset(answers[qs[int(i)]])
    return out


@dataclasses.dataclass(frozen=True)
class QuestionCase:
    question_id: str
    repo_id: str
    kind: str
    tier: str
    n_in_unit: int
    p_draw: float
    right: frozenset            # rankable right files (M8 point 1)
    candidates: tuple           # every file in the tree at base_commit after the patch (M1)


def popularity_blocks(candidates: Sequence[str], counts: Mapping[str, int]) -> list[set]:
    """Tie blocks of the order by how often a file is an answer in training, most often first."""
    by: dict[int, set] = defaultdict(set)
    for f in candidates:
        c = counts.get(f, 0)
        if isinstance(c, bool) or not isinstance(c, int) or c < 0:
            raise EvalError(f"{f}: an answer count must be a whole number >= 0")
        by[c].add(f)
    return [by[c] for c in sorted(by, reverse=True)]


def answer_counts(training_answers: Mapping[str, Collection[str]], repo_of: Mapping[str, str]) -> dict:
    """repo -> file -> how many training questions have it as an answer."""
    out: dict[str, dict[str, int]] = defaultdict(lambda: defaultdict(int))
    for q, files in training_answers.items():
        for f in set(files):
            out[repo_of[q]][f] += 1
    return {r: dict(v) for r, v in out.items()}


@dataclasses.dataclass(frozen=True)
class ChanceLevels:
    uniform: Reading
    popularity: Reading


def chance_levels(cases: Sequence[QuestionCase], popularity: Mapping[str, Mapping[str, int]], design: Design, *,
                  stratum_order: Sequence[str]) -> ChanceLevels:
    """Both question-ignoring rankers' expected measure, per question, averaged with M9's weights. `popularity`
    gives, per repository, how often each file is an answer in training; a repository absent from it raises (which
    training answers count for a held-out repository is the caller's input, not a default)."""
    uni, pop = [], []
    for c in cases:
        if c.repo_id not in popularity:
            raise EvalError(f"{c.repo_id}: no answer counts given for the popularity order")
        if len(set(c.candidates)) != len(c.candidates):
            raise EvalError(f"{c.question_id}: candidates repeat")
        u = expected_share_with_ties([set(c.candidates)], c.right)
        p = expected_share_with_ties(popularity_blocks(c.candidates, popularity[c.repo_id]), c.right)
        uni.append(Obs(c.question_id, c.repo_id, c.kind, c.tier, c.n_in_unit, c.p_draw, u))
        pop.append(Obs(c.question_id, c.repo_id, c.kind, c.tier, c.n_in_unit, c.p_draw, p))
    return ChanceLevels(reading(uni, design, stratum_order=stratum_order),
                        reading(pop, design, stratum_order=stratum_order))


@dataclasses.dataclass(frozen=True)
class ShuffleVerdict:
    shuffled: Interval
    uniform_level: float
    popularity_level: float
    passes_uniform: bool        # lower end at or below the uniform order's level
    passes_popularity: bool     # lower end at or below the popularity order's level

    def text(self) -> str:
        s = self.shuffled
        return (f"shuffled model {s.estimate:.4f} [{s.low:.4f}, {s.high:.4f}] (G {s.clusters}); chance: uniform "
                f"{self.uniform_level:.4f} -> {'pass' if self.passes_uniform else 'FAIL'}; by training answers "
                f"{self.popularity_level:.4f} -> {'pass' if self.passes_popularity else 'FAIL'}; {s.note}")


def shuffle_verdict(shuffled: Reading, levels: ChanceLevels) -> ShuffleVerdict:
    if (shuffled.questions, shuffled.clusters, shuffled.question_ids) != (
            levels.uniform.questions, levels.uniform.clusters, levels.uniform.question_ids):
        raise EvalError("the shuffled model and the chance level must be read on the same questions")
    s = shuffled.combined
    u = levels.uniform.combined.estimate
    p = levels.popularity.combined.estimate
    return ShuffleVerdict(s, u, p, s.low <= u, s.low <= p)
