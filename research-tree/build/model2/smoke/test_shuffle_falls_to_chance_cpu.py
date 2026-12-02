"""With shuffled answers a trained ranker falls to chance (row mb-SMOKE; plan row C59; spec M15 point 5; DC 279-280),
on processors, in a world where the answers can be learned (smoke/shuffle.py).

The hand-worked level (the test's own arithmetic, not the code's output): every question has N = 12 files and R = 2
right files, so a ranker that ignores the question puts, in expectation, R/N = 2/12 = 1/6 of the right files in its top
R, whatever the weights (every question has the same value, and a weighted mean of equal values is that value). The
uniform chance level is therefore 1/6 = 0.16667 for the whole held-out set.

What the test shows, and the breaks it catches:
- the model trained on the true answers of other repositories ranks held-out questions far above chance: its interval's
  lower end is above both chance levels. A test that could not tell a learning model from a chance one would pass
  anything; this is the proof that it can.
- the model trained on answers shuffled between questions of each repository falls to chance: its interval's lower end is
  at or below both levels (the verdict is "pass") and its estimate is near 1/6. Break: a shuffle that moves nothing
  (identity), or that mixes answers across repositories only, leaves a learnable signal and the verdict fails.
- the shuffle keeps each repository's multiset of answer sets and moves answers between questions: every question of
  the shuffled set holds the answer set of another question of its own repository, and some question's answer changed.
"""
from collections import Counter

import pytest

from filefind.eval.chance import shuffle_answers
from smoke import shuffle as S

SEED = 11
CHANCE_UNIFORM = 2 / 12     # R / N by hand, see above


@pytest.fixture(scope="module")
def outcome():
    world = S.make_world(seed=SEED, train_repos=10, train_q=60)
    true_r, shuf_r, levels, verdict_shuf, verdict_true, shuffled = S.shuffle_test(world, seed=SEED)
    return world, true_r, shuf_r, levels, verdict_shuf, verdict_true, shuffled


def test_the_uniform_chance_level_is_r_over_n(outcome):
    levels = outcome[3]
    assert levels.uniform.combined.estimate == pytest.approx(CHANCE_UNIFORM, abs=1e-12)
    assert levels.uniform.questions == 16 * 6 and levels.uniform.clusters == 16


def test_a_model_trained_on_true_answers_is_far_above_chance(outcome):
    _, true_r, _, levels, _, verdict_true, _ = outcome
    est = true_r.combined
    print("true answers:", verdict_true.text())
    assert est.low > levels.uniform.combined.estimate
    assert est.low > levels.popularity.combined.estimate
    assert est.estimate > 0.6
    assert not verdict_true.passes_uniform and not verdict_true.passes_popularity


def test_a_model_trained_on_shuffled_answers_falls_to_chance(outcome):
    _, _, shuf_r, levels, verdict_shuf, _, _ = outcome
    print("shuffled answers:", verdict_shuf.text())
    assert verdict_shuf.passes_uniform and verdict_shuf.passes_popularity
    assert shuf_r.combined.low <= levels.uniform.combined.estimate
    assert abs(shuf_r.combined.estimate - CHANCE_UNIFORM) < 0.1       # near 1/6, not near the learned level


def test_the_shuffle_moves_answers_only_inside_each_repository(outcome):
    world, *_, shuffled = outcome
    repo = {q: world.train[q][0] for q in world.train}
    assert set(shuffled) == set(world.train_answers)
    by_repo = {}
    for q in sorted(world.train):
        by_repo.setdefault(repo[q], []).append(q)
    moved = 0
    for r, qs in by_repo.items():
        before = Counter(frozenset(world.train_answers[q]) for q in qs)
        after = Counter(frozenset(shuffled[q]) for q in qs)
        assert before == after, r                      # the repository's own answer sets, nothing from elsewhere
        moved += sum(shuffled[q] != world.train_answers[q] for q in qs)
    assert moved > len(world.train) // 2               # the shuffle moves most answers


def test_the_shuffle_needs_an_explicit_integer_seed():
    with pytest.raises(Exception):
        shuffle_answers({"a/1": {"f0"}}, {"a/1": "a"}, seed=None)
    with pytest.raises(Exception):
        shuffle_answers({"a/1": {"f0"}}, {"a/1": "a"}, seed=True)
