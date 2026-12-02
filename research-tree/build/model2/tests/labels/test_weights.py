"""Both sets of weights of spec M9 point 3; every repository's training total as stated.

Every expected number is worked by hand in the comments. Breaks caught: the stratum share counted by repository instead
of by cluster, or over the wrong group; p_depth applied to tiers that need no host records, or not applied; the draw
probability or n_in_unit left out; the training scale not making repositories equal; the cap missing, taken at the
wrong repository, or applied as a total instead of per question; kinds pooled. Since the repair of review entry 3.1:
a question with no training pair kept by `training_questions` or weighted by `training_weights` (its repository's
total over the questions that train then falls below what M9 states), and two groups weighted in one call.
"""
import math

import pytest
from hypothesis import given, settings
from hypothesis import strategies as st

from filefind.labels.carry import Git, LabelError, QuestionCounts, carry_all
from filefind.labels.weights import (NotStated, measure_weights, repo_measure_weight, stratum_group_shares,
                                     training_questions, training_weights, weighted_mean)

from .minirepo import answer, lines, make_repo, question, repo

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

def _q(qid, n=1, kind="change", base="0" * 40):
    return question(qid, base, kind=kind, n_in_unit=n)


def _pairs(qs):
    """Counts as carry_all gives them for questions that each have one right file: each gives a training pair."""
    return tuple(QuestionCounts(q.question_id, n_right=1, n_masked=0, n_added=0, n_created_between=0, n_fallback=0,
                                has_pair=True, rename_limit_hit=False) for q in qs)


# Repositories of the train group, one cluster each (the training weights read a repository's group only).
TRAIN_REPOS = [repo(f"gh-{i}", f"k{i}", "s1", "train", 0.5) for i in range(8)]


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
    tw = training_weights(THREE, _pairs(THREE), TRAIN_REPOS, "train")
    assert tw.repo_total == approx({("change", "gh-1"): 1.0, ("change", "gh-2"): 1.0, ("change", "gh-3"): 0.5,
                                    ("issue", "gh-1"): 1.0})
    assert tw.kind_total == approx({"change": 2.5, "issue": 1.0})
    assert tw.cap == approx({"change": 0.5, "issue": 1.0})
    assert tw.weight["gh-2/C2/1"] == pytest.approx(0.25) and tw.weight["gh-2/C2/3"] == pytest.approx(0.5)
    assert tw.weight["gh-3/C2/1"] == pytest.approx(0.5) and tw.weight["gh-1/I1/1"] == pytest.approx(1.0)


def test_training_totals_four_repositories():
    """Add D with 3 units: units 1, 2, 3, 4 -> median 2.5 -> cap 1/2.5 = 0.4. A 1/4 each, total 1; B 1/4, 1/4 and
    1/2 -> 0.4, total 0.9; C 1 -> 0.4; D 1/3 each, total 1. The kind 3.3."""
    qs = THREE[:-1] + [_q(f"gh-4/C2/{i}") for i in range(3)]
    tw = training_weights(qs, _pairs(qs), TRAIN_REPOS, "train")
    assert tw.repo_total == approx({("change", "gh-1"): 1.0, ("change", "gh-2"): 0.9, ("change", "gh-3"): 0.4,
                                    ("change", "gh-4"): 1.0})
    assert tw.kind_total == approx({"change": 3.3})


def test_fixture_training_totals(standin):
    """Every stand-in question gives a training pair (test_label_mapping), read here from its own labels; gh-0 is in
    train. One repository, so it is its own median.
    change: C2/1 and C2/2 one unit (n 2), C1/1 one -> 2 units: 1/4, 1/4, 1/2. issue: I1/1, I2/1, I3/1 -> 1/3 each.
    error: E1/1, E2/1 -> 1/2 each. Every repository total, and every kind total, 1."""
    t = standin.fixture.tables
    _, counts = carry_all(Git(standin.git_dir), t["questions"], t["answers"])
    tw = training_weights(training_questions(t["questions"], counts), counts, t["repos"], "train")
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
    tw = training_weights(qs, _pairs(qs), TRAIN_REPOS, "train")
    units = sorted(len(u) for u in repos)
    m = len(units)
    med = units[m // 2] if m % 2 else (units[m // 2 - 1] + units[m // 2]) / 2
    for r, unit_sizes in enumerate(repos):
        tot = tw.repo_total[("change", f"gh-{r}")]
        assert tot <= 1 + 1e-9
        if len(unit_sizes) >= med:
            assert math.isclose(tot, 1.0)
    assert all(w <= 1 / med + 1e-12 for w in tw.weight.values())


# --- only the questions that train, of one group (M8 point 1; review entry 3.1) ---------------------------------------

@pytest.fixture(scope="module")
def labelled(tmp_path_factory):
    """Three small repositories of the train group, labelled through carry_all (the counts are the labels' own).
    gh-1: c0 a.py "x = 1", "y = 1"; c1 changes its line 1 and creates b.py. Five change questions, one unit each:
      C2/1 base c1, a.py (1,1) at c1                    -> right: a pair
      C2/2 base c0, a.py (2,1) at c1 (line 2 unchanged) -> right: a pair
      C2/3 base c1, c.py added                          -> added, cannot be ranked: no pair
      C2/4 base c1, a.py (1,1), incidental generated    -> masked, neither positive nor negative: no pair
      C2/5 base c0, b.py (1,1) at c1                    -> b.py created between c0 and c1: no pair
    gh-2: one question, m.py right: a pair. gh-3: three questions, n.py right: three pairs."""
    d = tmp_path_factory.mktemp("train3")
    r1 = make_repo(d / "r1", [("c0", None, {"a.py": lines("x = 1", "y = 1")}),
                              ("c1", "c0", {"a.py": lines("x = 2", "y = 1"), "b.py": lines("z = 1")})])
    r2 = make_repo(d / "r2", [("c0", None, {"m.py": lines("a = 1")})])
    r3 = make_repo(d / "r3", [("c0", None, {"n.py": lines("a = 1", "b = 2", "c = 3")})])
    c0, c1 = r1["c0"], r1["c1"]
    q1 = [_q("gh-1/C2/1", base=c1), _q("gh-1/C2/2", base=c0), _q("gh-1/C2/3", base=c1), _q("gh-1/C2/4", base=c1),
          _q("gh-1/C2/5", base=c0)]
    a1 = [answer("gh-1/C2/1", "a.py", "M", c1, [(1, 1, 1, 1)]),
          answer("gh-1/C2/2", "a.py", "M", c1, [(2, 1, 2, 1)]),
          answer("gh-1/C2/3", "c.py", "A", c1, [(0, 0, 1, 1)]),
          answer("gh-1/C2/4", "a.py", "M", c1, [(1, 1, 1, 1)], incidental="generated"),
          answer("gh-1/C2/5", "b.py", "M", c1, [(1, 1, 1, 1)])]
    q2 = [_q("gh-2/C2/1", base=r2["c0"])]
    a2 = [answer("gh-2/C2/1", "m.py", "M", r2["c0"], [(1, 1, 1, 1)])]
    q3 = [_q(f"gh-3/C2/{i}", base=r3["c0"]) for i in (1, 2, 3)]
    a3 = [answer(f"gh-3/C2/{i}", "n.py", "M", r3["c0"], [(i, 1, i, 1)]) for i in (1, 2, 3)]
    qs, counts = [], []
    for r, q, a in ((r1, q1, a1), (r2, q2, a2), (r3, q3, a3)):
        _, c = carry_all(Git(r["git_dir"]), q, a)
        qs += q
        counts += c
    return qs, counts


def test_training_totals_over_the_questions_that_train(labelled):
    """The row's check, over the examples that train. By hand: gh-1 keeps C2/1 and C2/2 (2 units), gh-2 has 1, gh-3
    3; median 2 -> cap 1/2. gh-1: 1/2 each, total 1; gh-2: 1 capped to 1/2, total 1/2; gh-3: 1/3 each, total 1; the
    kind 5/2. (Weighting all five of gh-1, the review's L21, gives each 1/5 there and the two that train 2/5.)"""
    qs, counts = labelled
    assert {c.question_id: c.has_pair for c in counts} == {
        "gh-1/C2/1": True, "gh-1/C2/2": True, "gh-1/C2/3": False, "gh-1/C2/4": False, "gh-1/C2/5": False,
        "gh-2/C2/1": True, "gh-3/C2/1": True, "gh-3/C2/2": True, "gh-3/C2/3": True}
    train = training_questions(qs, counts)
    assert [q.question_id for q in train] == ["gh-1/C2/1", "gh-1/C2/2", "gh-2/C2/1", "gh-3/C2/1", "gh-3/C2/2",
                                              "gh-3/C2/3"]
    tw = training_weights(train, counts, TRAIN_REPOS, "train")
    assert tw.weight == approx({"gh-1/C2/1": 0.5, "gh-1/C2/2": 0.5, "gh-2/C2/1": 0.5,
                                "gh-3/C2/1": 1 / 3, "gh-3/C2/2": 1 / 3, "gh-3/C2/3": 1 / 3})
    totals = {r: sum(w for qid, w in tw.weight.items() if qid.startswith(r + "/")) for r in ("gh-1", "gh-2", "gh-3")}
    assert totals == approx({"gh-1": 1.0, "gh-2": 0.5, "gh-3": 1.0})
    assert tw.repo_total == approx({("change", "gh-1"): 1.0, ("change", "gh-2"): 0.5, ("change", "gh-3"): 1.0})
    assert tw.kind_total == approx({"change": 2.5}) and tw.cap == approx({"change": 0.5})


def test_a_question_with_no_pair_is_refused(labelled):
    """M8 point 1: a question with no rankable right file gives no training pair. Handed one (counts present, every
    repository in train, so no other refusal applies), the weights raise instead of giving it a share of its
    repository's total; so does a question whose counts were not handed in."""
    qs, counts = labelled
    with pytest.raises(LabelError):
        training_weights(qs, counts, TRAIN_REPOS, "train")
    for qid in ("gh-1/C2/3", "gh-1/C2/4", "gh-1/C2/5"):  # added, masked, created between: each one alone
        (q,) = [x for x in qs if x.question_id == qid]
        with pytest.raises(LabelError):
            training_weights([q], counts, TRAIN_REPOS, "train")
    with pytest.raises(LabelError):
        training_weights(qs[:1], [], TRAIN_REPOS, "train")


def test_two_groups_in_one_call_are_refused():
    """The review's probe P2: gh-1 of train and gh-3 of valid weighted in one call (every question gives a pair, so no
    other refusal applies). Each group is scaled and capped on its own: train alone holds gh-1, 2 units, its own
    median -> cap 1/2, 1/2 each (by hand)."""
    repos = [repo("gh-1", "k1", "s1", "train", 0.5), repo("gh-3", "k2", "s1", "valid", 0.2)]
    qs = [_q("gh-1/C2/1"), _q("gh-1/C2/2"), _q("gh-3/C2/1")]
    counts = _pairs(qs)
    with pytest.raises(LabelError):
        training_weights(qs, counts, repos, "train")
    with pytest.raises(LabelError):
        training_weights(qs, counts, repos, "valid")
    assert training_weights(qs[:2], counts, repos, "train").weight == approx({"gh-1/C2/1": 0.5, "gh-1/C2/2": 0.5})
    with pytest.raises(LabelError):  # a question whose repository has no row: its group is not known
        training_weights(qs[:2], counts, repos[1:], "train")
    with pytest.raises(LabelError):  # not one of the contract's groups
        training_weights([], [], repos, "training")
