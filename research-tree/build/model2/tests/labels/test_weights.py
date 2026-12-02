"""Both sets of weights of spec M9 point 3; every repository's training total as stated.

Every expected number is worked by hand in the comments. Breaks caught: the stratum share counted by repository instead
of by cluster, or over the wrong group; p_depth applied to tiers that need no host records, or not applied; the draw
probability or n_in_unit left out; the training scale not making repositories equal; the cap missing, taken at the
wrong repository, or applied as a total instead of per question; kinds pooled.
"""
import math

import pytest
from hypothesis import given, settings
from hypothesis import strategies as st

from filefind.labels.carry import LabelError
from filefind.labels.weights import (NotStated, measure_weights, repo_measure_weight, stratum_group_shares,
                                     training_weights, weighted_mean)

from .minirepo import question, repo

# Which tiers need host records is not stated (NOTES.md, handed back); a test-only set. DC section 13 says that with
# no host only C1 (sometimes), C2 and I3 exist.
HOST = {"I1", "I2", "E1", "E2"}


def approx(d):
    return {k: pytest.approx(v) for k, v in d.items()}


# --- measures --------------------------------------------------------------------------------------------------------

def test_fixture_measure_weights(standin):
    """gh-0: p_incl 0.125, one cluster in its stratum and it is in `train` -> share 1; depth host, p_depth 0.5.
    Repository weight 1/0.125 = 8, and 1/(0.125 x 0.5) = 16 for a tier that needs host records. A question weighs
    1/n_in_unit: C2/1 and C2/2 come from one unit (n 2) -> 8/2 = 4; the rest n 1."""
    fx = standin.fixture.tables
    pi = {q.question_id: 1.0 for q in fx["questions"]}
    w = measure_weights(fx["repos"], fx["questions"], pi, HOST)
    assert w == approx({"gh-0/C2/1": 4, "gh-0/C2/2": 4, "gh-0/C1/1": 8, "gh-0/I1/1": 16, "gh-0/I2/1": 16,
                        "gh-0/I3/1": 8, "gh-0/E1/1": 16, "gh-0/E2/1": 16})
    pi["gh-0/I1/1"] = 0.5  # drawn into the sample with probability 1/2 -> twice the weight
    assert measure_weights(fx["repos"], fx["questions"], pi, HOST)["gh-0/I1/1"] == pytest.approx(32)


REPOS = [
    repo("gh-1", "k1", "s1", "train", 0.5),
    repo("gh-2", "k1", "s1", "train", 0.5),   # a fork: the same cluster, counted once
    repo("gh-3", "k2", "s1", "valid", 0.2),
    repo("gh-4", "k3", "s1", "train", 0.5),
    repo("gh-5", "k4", "s2", "valid", 0.25, p_depth=0.4),
]


def test_stratum_shares_count_clusters():
    # s1 holds clusters k1, k2, k3 (three, not four repositories): train k1, k3 -> 2/3; valid k2 -> 1/3. s2: k4 -> 1.
    assert stratum_group_shares(REPOS) == approx({("s1", "train"): 2 / 3, ("s1", "valid"): 1 / 3,
                                                  ("s2", "valid"): 1.0})


def test_repository_weights_by_hand():
    sh = stratum_group_shares(REPOS)
    by = {r.repo_id: r for r in REPOS}
    assert repo_measure_weight(by["gh-1"], "C2", sh, HOST) == pytest.approx(3.0)    # 1/(0.5 x 2/3)
    assert repo_measure_weight(by["gh-3"], "I3", sh, HOST) == pytest.approx(15.0)   # 1/(0.2 x 1/3)
    assert repo_measure_weight(by["gh-5"], "E2", sh, HOST) == pytest.approx(10.0)   # 1/(0.25 x 1 x 0.4)
    assert repo_measure_weight(by["gh-5"], "C2", sh, HOST) == pytest.approx(4.0)    # no host records needed


def test_weighted_mean_is_the_ratio_of_totals():
    # (3 x 1 + 1 x 0) / (3 + 1) = 0.75
    assert weighted_mean({"a": 1.0, "b": 0.0}, {"a": 3.0, "b": 1.0, "c": 99.0}) == pytest.approx(0.75)


def test_measure_inputs_that_break_raise():
    sh = stratum_group_shares(REPOS)
    with pytest.raises(LabelError):  # one cluster in two groups (DC check 8)
        stratum_group_shares(REPOS + [repo("gh-6", "k2", "s1", "train", 0.2)])
    with pytest.raises(LabelError):  # a host tier in a repository with git data only
        repo_measure_weight(repo("gh-7", "k7", "s1", "train", 0.5, depth="git"), "I1",
                            {("s1", "train"): 1.0}, HOST)
    with pytest.raises(NotStated):  # depth rerun: what its p_depth is the probability of is not stated
        repo_measure_weight(repo("gh-8", "k8", "s1", "train", 0.5, depth="rerun"), "E1",
                            {("s1", "train"): 1.0}, HOST)
    with pytest.raises(LabelError):
        measure_weights(REPOS, [question("gh-1/C2/1", "0" * 40, kind="change")], {"gh-1/C2/1": 0.0}, HOST)
    assert sh  # unchanged by the failures above


# --- training --------------------------------------------------------------------------------------------------------

def _q(qid, n=1, kind="change"):
    return question(qid, "0" * 40, kind=kind, n_in_unit=n)


THREE = [
    *[_q(f"gh-1/C2/{i}") for i in range(4)],                       # A: 4 units -> 4
    _q("gh-2/C2/1", 2), _q("gh-2/C2/2", 2), _q("gh-2/C2/3"),        # B: one unit of 2 questions, one of 1 -> 2
    _q("gh-3/C2/1"),                                                # C: 1 unit -> 1
    _q("gh-1/I1/1", kind="issue"),                                  # another kind, in A
]


def test_training_totals_three_repositories():
    """change: units A 4, B 2, C 1; median 2 -> cap 1/2. Scaled so each total is 1: A 1/4 each; B 1/2 x 1/2 = 1/4,
    1/4 and 1/2 x 1 = 1/2 (at the cap, kept); C 1/1 = 1 -> capped to 1/2. Totals A 1, B 1, C 1/2; the kind 5/2.
    issue: only A, one unit -> median 1, cap 1, weight 1, total 1."""
    tw = training_weights(THREE)
    assert tw.repo_total == approx({("change", "gh-1"): 1.0, ("change", "gh-2"): 1.0, ("change", "gh-3"): 0.5,
                                    ("issue", "gh-1"): 1.0})
    assert tw.kind_total == approx({"change": 2.5, "issue": 1.0})
    assert tw.cap == approx({"change": 0.5, "issue": 1.0})
    assert tw.weight["gh-2/C2/1"] == pytest.approx(0.25) and tw.weight["gh-2/C2/3"] == pytest.approx(0.5)
    assert tw.weight["gh-3/C2/1"] == pytest.approx(0.5) and tw.weight["gh-1/I1/1"] == pytest.approx(1.0)


def test_training_totals_four_repositories():
    """Add D with 3 units: units 1, 2, 3, 4 -> median 2.5 -> cap 1/2.5 = 0.4. A 1/4 each, total 1; B 1/4, 1/4 and
    1/2 -> 0.4, total 0.9; C 1 -> 0.4; D 1/3 each, total 1. The kind 3.3."""
    tw = training_weights(THREE[:-1] + [_q(f"gh-4/C2/{i}") for i in range(3)])
    assert tw.repo_total == approx({("change", "gh-1"): 1.0, ("change", "gh-2"): 0.9, ("change", "gh-3"): 0.4,
                                    ("change", "gh-4"): 1.0})
    assert tw.kind_total == approx({"change": 3.3})


def test_fixture_training_totals(standin):
    """Every stand-in question gives a training pair (test_label_mapping). One repository, so it is its own median.
    change: C2/1 and C2/2 one unit (n 2), C1/1 one -> 2 units: 1/4, 1/4, 1/2. issue: I1/1, I2/1, I3/1 -> 1/3 each.
    error: E1/1, E2/1 -> 1/2 each. Every repository total, and every kind total, 1."""
    tw = training_weights(standin.fixture.tables["questions"])
    assert tw.weight == approx({"gh-0/C2/1": 0.25, "gh-0/C2/2": 0.25, "gh-0/C1/1": 0.5, "gh-0/I1/1": 1 / 3,
                                "gh-0/I2/1": 1 / 3, "gh-0/I3/1": 1 / 3, "gh-0/E1/1": 0.5, "gh-0/E2/1": 0.5})
    assert tw.repo_total == approx({("change", "gh-0"): 1, ("issue", "gh-0"): 1, ("error", "gh-0"): 1})


@settings(max_examples=80, deadline=None, database=None)
@given(st.lists(st.lists(st.integers(min_value=1, max_value=4), min_size=1, max_size=8), min_size=1, max_size=7))
def test_totals_equal_at_or_above_the_median_and_bounded_below(repos):
    """Each inner list is one repository's units, by their number of questions. Every question of a unit of n has
    n_in_unit n. A repository with at least the median number of units totals exactly 1; every total is at most 1;
    no question weighs more than the cap."""
    qs = []
    for r, unit_sizes in enumerate(repos):
        k = 0
        for n in unit_sizes:
            for _ in range(n):
                qs.append(_q(f"gh-{r}/C2/{k}", n))
                k += 1
    tw = training_weights(qs)
    units = sorted(len(u) for u in repos)
    m = len(units)
    med = units[m // 2] if m % 2 else (units[m // 2 - 1] + units[m // 2]) / 2
    for r, unit_sizes in enumerate(repos):
        tot = tw.repo_total[("change", f"gh-{r}")]
        assert tot <= 1 + 1e-9
        if len(unit_sizes) >= med:
            assert math.isclose(tot, 1.0)
    assert all(w <= 1 / med + 1e-12 for w in tw.weight.values())
