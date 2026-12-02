"""The shuffle test's scorer and the chance level (row mb-EVAL; spec M15 point 5; INVENTORY C59; point 15 of the
intervals file for mb-EVAL).

M15 point 5: answers are shuffled between questions inside each repository; chance is the level of a ranker that
ignores the question, per repository, for a uniform order and for the order by how often a file is an answer in
training, each averaged with M9's weights; the test passes when the shuffled model's interval holds that level or lies
below it. Which of the two levels is "that level" is handed back (NOTES.md, point 3): both verdicts are checked here.

The breaks these catch: answers that cross repositories in the shuffle, or a shuffle that moves nothing; a chance level
taken as one number or averaged without the weights; a tie in the popularity order broken by a key instead of
uniformly; a verdict read from the estimate instead of the interval's lower end.
"""
from collections import Counter

import pytest
from hypothesis import given, settings, strategies as st

from evalkit import four_cluster_design, o
from filefind.eval.chance import (QuestionCase, answer_counts, chance_levels, popularity_blocks, shuffle_answers,
                                  shuffle_verdict)
from filefind.eval.design import EvalError
from filefind.eval.interval import reading


def case(qid, rid, right, candidates):
    return QuestionCase(qid, rid, "change", "C1", 1, 1.0, frozenset(right), tuple(candidates))


# The four-cluster draw: gh-1 and gh-2 in S1 weigh 3, gh-4 and gh-5 in S2 weigh 4 (evalkit.four_cluster_design).
CASES = [case("gh-1/C1/1", "gh-1", "a", "abcd"),     # R 1 of N 4
         case("gh-2/C1/1", "gh-2", "ab", "ab"),      # R 2 of N 2
         case("gh-4/C1/1", "gh-4", "ab", "abcdef"),  # R 2 of N 6
         case("gh-5/C1/1", "gh-5", "c", "abc")]      # R 1 of N 3
# How often each file is an answer in training, per repository (a file not listed: 0).
POPULARITY = {"gh-1": {"a": 0, "b": 3, "c": 1}, "gh-2": {"a": 1}, "gh-4": {"a": 2, "b": 1, "c": 1, "d": 1},
              "gh-5": {"a": 5, "c": 5}}
ORDER = ["S1", "S2"]


def test_chance_levels_by_hand():
    # Uniform order: the expected share of right files in the top R is R/N.
    #   gh-1 1/4, gh-2 2/2 = 1, gh-4 2/6 = 1/3, gh-5 1/3.
    # Weighted (3, 3, 4, 4; total 14): (3/4 + 3 + 4/3 + 4/3)/14 = (77/12)/14 = 11/24 = 0.4583333.
    # Unweighted it would be (1/4 + 1 + 1/3 + 1/3)/4 = 23/48 = 0.4791667.
    # Order by training answers, ties broken uniformly:
    #   gh-1: blocks {b} (3), {c} (1), {a, d} (0); R = 1: the top 1 is b -> 0.
    #   gh-2: both files are right and R = 2 -> 1.
    #   gh-4: blocks {a} (2), {b, c, d} (1), {e, f}; R = 2: a is in; one slot left among 3 files holding b -> 1/3
    #         expected hits; (1 + 1/3)/2 = 2/3.
    #   gh-5: blocks {a, c} (5), {b}; R = 1: one slot among 2 files holding c -> 1/2.
    # Weighted: (3 x 0 + 3 x 1 + 4 x 2/3 + 4 x 1/2)/14 = (23/3)/14 = 23/42 = 0.5476190.
    lv = chance_levels(CASES, POPULARITY, four_cluster_design(), stratum_order=ORDER)
    assert lv.uniform.combined.estimate == pytest.approx(11 / 24)
    assert lv.uniform.combined.estimate != pytest.approx(23 / 48)
    assert lv.popularity.combined.estimate == pytest.approx(23 / 42)
    assert lv.uniform.questions == 4 and lv.uniform.clusters == 4


def test_popularity_blocks_tie_files_with_equal_counts():
    # c and d are never answers (0), a and b twice: two blocks, most often first; the order inside a block is not
    # decided by any key.
    assert popularity_blocks(["a", "b", "c", "d"], {"a": 2, "b": 2}) == [{"a", "b"}, {"c", "d"}]
    with pytest.raises(EvalError):
        popularity_blocks(["a"], {"a": -1})


def test_answer_counts_count_questions_per_repository():
    # gh-1: q1 answers {x, y}, q2 {x}; gh-2: q3 {x}. x is an answer of two gh-1 questions and of one gh-2 question.
    got = answer_counts({"q1": ["x", "y", "x"], "q2": ["x"], "q3": ["x"]}, {"q1": "gh-1", "q2": "gh-1", "q3": "gh-2"})
    assert got == {"gh-1": {"x": 2, "y": 1}, "gh-2": {"x": 1}}


def _flat(c):
    return reading([o(x.question_id, x.repo_id, c) for x in CASES], four_cluster_design(), stratum_order=ORDER)


def test_verdict_reads_the_lower_end_against_each_level():
    # A shuffled model that scores the same value c on every question: every replicate is c, so the interval is
    # [c, c]. Levels: uniform 11/24 = 0.458, by training answers 23/42 = 0.548.
    lv = chance_levels(CASES, POPULARITY, four_cluster_design(), stratum_order=ORDER)
    low = shuffle_verdict(_flat(0.40), lv)       # below both: passes both
    mid = shuffle_verdict(_flat(0.50), lv)       # above the uniform level, below the other
    high = shuffle_verdict(_flat(0.90), lv)      # above both: the model reads the question's answers somehow
    assert (low.passes_uniform, low.passes_popularity) == (True, True)
    assert (mid.passes_uniform, mid.passes_popularity) == (False, True)
    assert (high.passes_uniform, high.passes_popularity) == (False, False)
    assert mid.shuffled.low == pytest.approx(0.5)
    assert "FAIL" in mid.text() and "pass" in mid.text()


def test_verdict_passes_when_the_interval_holds_the_level_though_the_estimate_is_above_it():
    # Values: gh-1 1.0, gh-2 0.0, gh-4 0.0, gh-5 1.0 (weights 3, 3, 4, 4): estimate (3 + 4)/14 = 0.5, above the
    # uniform level 0.458. Replicates (the other cluster of the stratum x 2):
    #   gh-1 out: (0 + 0 + 4)/(6 + 8) = 2/7;  gh-2 out: (6 + 4)/14 = 5/7;
    #   gh-4 out: (3 + 8)/14 = 11/14;         gh-5 out: 3/14.
    # The interval is wide (t at 2 degrees of freedom is 4.30), its lower end far below 0.458: the test passes.
    vals = {"gh-1": 1.0, "gh-2": 0.0, "gh-4": 0.0, "gh-5": 1.0}
    shuffled = reading([o(x.question_id, x.repo_id, vals[x.repo_id]) for x in CASES], four_cluster_design(),
                       stratum_order=ORDER)
    assert shuffled.combined.estimate == pytest.approx(0.5)
    assert shuffled.combined.replicates == pytest.approx((2 / 7, 5 / 7, 11 / 14, 3 / 14))
    lv = chance_levels(CASES, POPULARITY, four_cluster_design(), stratum_order=ORDER)
    v = shuffle_verdict(shuffled, lv)
    assert v.passes_uniform and v.passes_popularity


def test_refusals():
    lv = chance_levels(CASES, POPULARITY, four_cluster_design(), stratum_order=ORDER)
    # The shuffled model read on other questions, with the same counts (4 questions in 4 clusters): refused.
    other = reading([o(x.question_id, x.repo_id, 0.1) for x in CASES[:3]] + [o("gh-5/C1/9", "gh-5", 0.1)],
                    four_cluster_design(), stratum_order=ORDER)
    assert (other.questions, other.clusters) == (4, 4)
    with pytest.raises(EvalError):
        shuffle_verdict(other, lv)
    with pytest.raises(EvalError):   # no answer counts for gh-5: which answers count is an input, not a default
        chance_levels(CASES, {k: v for k, v in POPULARITY.items() if k != "gh-5"}, four_cluster_design(),
                      stratum_order=ORDER)
    with pytest.raises(EvalError):   # a candidate listed twice
        chance_levels([case("gh-1/C1/1", "gh-1", "a", "aab")] + CASES[1:], POPULARITY, four_cluster_design(),
                      stratum_order=ORDER)
    with pytest.raises(EvalError):   # no explicit seed
        shuffle_answers({"q": {"a"}}, {"q": "gh-1"}, seed=None)
    with pytest.raises(EvalError):   # a question with no repository
        shuffle_answers({"q": {"a"}}, {}, seed=1)


def test_the_shuffle_moves_answers():
    # One repository of 50 questions, each with its own answer: a uniform permutation leaves about one question with
    # its own answer (the number of fixed points is about Poisson(1)); ten or more would mean nothing was shuffled.
    answers = {f"q{i:02d}": {f"f{i:02d}"} for i in range(50)}
    out = shuffle_answers(answers, {q: "gh-1" for q in answers}, seed=7)
    kept = sum(out[q] == frozenset(answers[q]) for q in answers)
    assert kept < 10
    assert out == shuffle_answers(answers, {q: "gh-1" for q in answers}, seed=7)   # the seed fixes it


@st.composite
def answers_by_repo(draw):
    """1 to 3 repositories, 1 to 8 questions each; answer sets drawn from the repository's own files."""
    answers, repo_of = {}, {}
    for r in range(draw(st.integers(1, 3))):
        files = [f"r{r}/f{i}" for i in range(4)]
        for q in range(draw(st.integers(1, 8))):
            qid = f"gh-{r}/q{q}"
            answers[qid] = set(draw(st.lists(st.sampled_from(files), min_size=1, max_size=3)))
            repo_of[qid] = f"gh-{r}"
    return answers, repo_of


@settings(max_examples=200, deadline=None, database=None)
@given(answers_by_repo(), st.integers(0, 2 ** 31))
def test_the_shuffle_permutes_answer_sets_within_each_repository(data, seed):
    # Every repository keeps exactly its multiset of answer sets, so no answer crosses repositories and none is lost
    # or repeated.
    answers, repo_of = data
    out = shuffle_answers(answers, repo_of, seed=seed)
    assert set(out) == set(answers)
    for r in set(repo_of.values()):
        qs = [q for q in answers if repo_of[q] == r]
        assert Counter(out[q] for q in qs) == Counter(frozenset(answers[q]) for q in qs)
