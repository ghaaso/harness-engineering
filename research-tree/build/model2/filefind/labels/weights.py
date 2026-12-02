"""Both sets of weights of spec M9 point 3 (DC section 9: "p_incl per repo, n_in_unit per question. The model side
computes the weights from these").

Measures. A question weighs 1/`n_in_unit` over its draw probability (the checkpoint sample's, M9 point 2; 1 for a
question read in full); a repository weighs one over (`p_incl` x the share of its stratum's drawn clusters that went
to its group x `p_depth` for tiers that need host records). The average is the ratio of the two weighted totals.

Training. Within a kind of question, a question weighs 1/`n_in_unit` scaled so that every repository's total is the
same, capped at the weight one question has in the repository with the median number of units; each kind's loss is
divided by its total weight (MH 655-657). The common total is 1: it cancels in that division. Only the questions that
give a training pair (M8 point 1), all of one group, are weighted: `training_weights` refuses any other.

Readings of what the specification leaves open are in NOTES.md, "Handed back"; each is one place in this file.
"""
from __future__ import annotations

import dataclasses
import statistics
from collections import defaultdict

from ..contract.schema import GROUPS, TIERS
from .carry import LabelError


class NotStated(LabelError):
    """A value the designs and the specification do not state; handed back, never chosen here."""


def repo_of(question_id: str) -> str:
    return question_id.split("/", 1)[0]


# --- measures --------------------------------------------------------------------------------------------------------

def stratum_group_shares(repos) -> dict:
    """{(stratum, group): drawn clusters of the stratum in the group / drawn clusters of the stratum}. Every repository
    row is a drawn repository; a cluster is counted once."""
    cl_stratum, cl_group = {}, {}
    for r in repos:
        for d, v, what in ((cl_stratum, r.stratum, "stratum"), (cl_group, r.group, "group")):
            if d.setdefault(r.cluster_id, v) != v:
                raise LabelError(f"cluster {r.cluster_id} has two values of {what}: {d[r.cluster_id]!r}, {v!r}")
    per_stratum = defaultdict(int)
    per_pair = defaultdict(int)
    for c, s in cl_stratum.items():
        per_stratum[s] += 1
        per_pair[(s, cl_group[c])] += 1
    return {k: n / per_stratum[k[0]] for k, n in per_pair.items()}


def repo_measure_weight(repo, tier: str, shares: dict, host_tiers) -> float:
    """1 / (p_incl x share of its stratum's drawn clusters in its group x p_depth if the tier needs host records)."""
    if tier not in TIERS:
        raise LabelError(f"tier {tier!r} is not a contract tier")
    p = repo.p_incl * shares[(repo.stratum, repo.group)]
    if tier in host_tiers:
        if repo.depth == "git":
            raise LabelError(f"{repo.repo_id}: a {tier} question needs host records, the repository's depth is git")
        if repo.depth != "host":
            raise NotStated(f"{repo.repo_id}: depth {repo.depth!r}: whether its p_depth is the probability of the "
                            f"host sub-sample is not stated (DC section 5)")
        p *= repo.p_depth
    return 1.0 / p


def measure_weights(repos, questions, draw_prob: dict, host_tiers) -> dict:
    """{question_id: repository weight x question weight} for the questions handed in. `draw_prob` gives each
    question's probability of being in the sample read (1 for a reading of every question); `host_tiers` the tiers
    that need host records (no default: see NOTES.md)."""
    host_tiers = frozenset(host_tiers)
    bad = host_tiers - set(TIERS)
    if bad:
        raise LabelError(f"host_tiers holds no contract tiers {sorted(bad)}")
    by_id = {r.repo_id: r for r in repos}
    shares = stratum_group_shares(repos)
    out = {}
    for q in questions:
        pi = draw_prob[q.question_id]
        if not 0.0 < pi <= 1.0:
            raise LabelError(f"{q.question_id}: draw probability {pi} is not in (0, 1]")
        w_q = (1.0 / q.n_in_unit) / pi
        out[q.question_id] = repo_measure_weight(by_id[repo_of(q.question_id)], q.tier, shares, host_tiers) * w_q
    return out


def weighted_mean(values: dict, weights: dict) -> float:
    """The ratio of the two weighted totals: sum(w x m) / sum(w), over the questions in `values`."""
    if not values:
        raise LabelError("no values to average")
    num = sum(weights[k] * v for k, v in values.items())
    den = sum(weights[k] for k in values)
    return num / den


# --- training --------------------------------------------------------------------------------------------------------

@dataclasses.dataclass(frozen=True)
class TrainingWeights:
    weight: dict          # question_id -> weight
    repo_total: dict      # (kind, repo_id) -> the repository's total weight in that kind
    kind_total: dict      # kind -> the kind's total weight (each kind's loss is divided by it)
    units: dict           # (kind, repo_id) -> the repository's number of units in that kind: sum of 1/n_in_unit
    cap: dict             # kind -> the cap: the weight of one question (n_in_unit 1) in the median repository


def training_weights(questions, counts, repos, group: str) -> TrainingWeights:
    """Training weights of one group's questions that give a training pair (M8 point 1, M9 point 3).

    `counts`: the questions' QuestionCounts (from `carry_all`, or read back from the stored label counts); every
    question handed in has one, and it says the question gives a training pair. `repos`: the contract's repository
    rows; a question's group is its repository's (DC section 5), and every question handed in is of `group`. Anything
    else raises LabelError: a question with no pair would take a share of its repository's total that no example
    trains on, and two groups would be scaled and capped together (review entry 3.1). Select first, with
    `training_questions` and by the repositories' group."""
    if group not in GROUPS:
        raise LabelError(f"group {group!r} is not one of the contract's groups {GROUPS}")
    pair = {c.question_id: c.has_pair for c in counts}
    group_of = {r.repo_id: r.group for r in repos}
    for q in questions:
        qid, r = q.question_id, repo_of(q.question_id)
        if qid not in pair:
            raise LabelError(f"{qid}: no counts handed in, so whether it gives a training pair is not known")
        if not pair[qid]:
            raise LabelError(f"{qid}: no rankable right file, so it gives no training pair (M8 point 1)")
        if r not in group_of:
            raise LabelError(f"{qid}: no repository row for {r}, so its group is not known")
        if group_of[r] != group:
            raise LabelError(f"{qid}: its repository {r} is in group {group_of[r]!r}; these weights are for {group!r}")
    by_kind = defaultdict(lambda: defaultdict(list))
    for q in questions:
        by_kind[q.kind][repo_of(q.question_id)].append(q)
    weight, repo_total, kind_total, units, cap = {}, {}, {}, {}, {}
    for kind, repos in sorted(by_kind.items()):
        t = {r: sum(1.0 / q.n_in_unit for q in qs) for r, qs in repos.items()}
        med = statistics.median(sorted(t.values()))
        cap[kind] = 1.0 / med
        for r, qs in repos.items():
            units[(kind, r)] = t[r]
            tot = 0.0
            for q in qs:
                w = min((1.0 / q.n_in_unit) / t[r], cap[kind])
                weight[q.question_id] = w
                tot += w
            repo_total[(kind, r)] = tot
        kind_total[kind] = sum(repo_total[(kind, r)] for r in repos)
    return TrainingWeights(weight, repo_total, kind_total, units, cap)


def training_questions(questions, counts) -> tuple:
    """The questions that give a training pair (M8 point 1: a question with no rankable right file gives none)."""
    pair = {c.question_id: c.has_pair for c in counts}
    return tuple(q for q in questions if pair[q.question_id])
