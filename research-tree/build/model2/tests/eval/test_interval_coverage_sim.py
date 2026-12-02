"""The interval covers the truth at its stated rate in simulation (row mb-EVAL; spec M9 "Refuted if"; the learning
file's points 1, 3, 6 for mb-EVAL).

Every run draws repositories from a fixed finite population, puts part of each stratum's drawn clusters in the valid
group, draws the checkpoint sample inside each repository, and reads it through the package's own Design, weights,
table and jackknife. The population's value is computed from every question of every cluster with the unit weights
1/n_in_unit. Seeds are fixed, so each figure below is one fixed outcome, printed with -s.

Bands: with 1,000 runs at 95 %, three standard errors of a share are 3 x sqrt(0.95 x 0.05 / 1000) = 0.0207, so a
coverage inside [0.929, 0.971] is the stated rate within that noise (the learning file's two-error band is 0.936 to
0.964). Sizes: about 60 valid clusters is the contract's planning figure (DC 225); the real counts per stratum come
from the group draw, and the simulation is run again with them then (spec, "count first").
"""
import dataclasses

import numpy as np
import pytest

from filefind.eval import simulate as S
from filefind.eval.design import Repo, group_shares

BAND = (0.929, 0.971)
STRATA = {"a": -0.5, "b": 0.0, "c": 0.4, "d": 0.8, "e": 1.0, "f": -1.0}
# Unequal draws per stratum, so p_incl differs between strata and the weights matter.
PER_STRATUM = {"a": 10, "b": 30, "c": 20, "d": 20, "e": 40, "f": 20}


@pytest.fixture(scope="module")
def pop():
    return S.make_population(np.random.default_rng(1), n_clusters=2400, strata_mean=STRATA, sd_cluster=0.6,
                             questions=(20, 120), gain_logit=0.15, sd_gain_cluster=0.2)


def _draw(rng, p):
    return S.stratified_draw(rng, p, PER_STRATUM)


def test_stratified_draw_covers_at_the_stated_rate(pop):
    c = S.coverage(pop, runs=1000, seed=2, draw=_draw, per_repo=30, valid_share=0.5)
    print("\nstratified, 70 valid clusters:", c.text())
    assert c.failed == 0 and c.mean_clusters == 70
    assert BAND[0] <= c.covered <= BAND[1]
    # The rule reads the lower end. Nominal 0.975; listed in NOTES.md ("Handed back") with the figure printed above.
    assert c.low_ok >= 0.95


def test_questions_read_as_clusters_under_cover(pop):
    # The break this guards: resampling questions instead of whole repositories (I 2.5). The same draws, each
    # question made its own cluster with its own repository's weight, under-cover far below the stated rate.
    def as_questions(repos, obs, now):
        sh = group_shares(repos)
        nr, o2, n2 = {}, [], []
        for x, y in zip(obs, now):
            r = repos[x.repo_id]
            rid = "gh-" + x.question_id.replace("/", "-")
            nr[rid] = Repo(rid, "k" + rid, r.stratum, r.p_incl * sh[(r.stratum, "valid")], "valid", "git", 1.0)
            o2.append(dataclasses.replace(x, repo_id=rid))
            n2.append(dataclasses.replace(y, repo_id=rid))
        return nr, o2, n2

    # 30 questions per repository: the Moulton factor 1 + (M - 1) r grows with M (at 10 per repository the wrong
    # reading still covered 0.895 in a first run of this test; at 30, 0.757 in a scratch run of 300 draws).
    right = S.coverage(pop, runs=100, seed=2, draw=_draw, per_repo=30, valid_share=0.5)
    wrong = S.coverage(pop, runs=100, seed=2, draw=_draw, per_repo=30, valid_share=0.5, transform=as_questions)
    print("\nclusters:", right.text(), "\nquestions as clusters:", wrong.text())
    assert wrong.covered < 0.85 < right.covered


def test_paired_gain_covers_and_is_narrower_than_unpaired(pop):
    # Two checkpoints from the same latent draws (a real model's checkpoints share most answers). The gain's interval,
    # both ends on the same replicate, covers the population's gain and is far narrower than the two ends read apart
    # (I 3.1; the learning file's point 6).
    c = S.coverage(pop, runs=1000, seed=3, draw=_draw, per_repo=30, valid_share=0.5, paired=True)
    print("\npaired gain", round(pop.truth_gain, 5), ":", c.text())
    assert BAND[0] <= c.covered <= BAND[1]
    assert c.mean_half_width < 0.5 * c.mean_unpaired_half_width


def test_two_phase_draw_at_the_planning_size():
    # The real draw's form (DC 245-247): phase 1 by activity; phase-2 strata by size measured on the phase-1 sample,
    # small repositories over-drawn; a repository's level tied to its size so the strata differ. p_incl is phase 1 x
    # phase 2 given the phase-1 sample. 80 valid clusters in 6 strata.
    pop2 = S.make_population(np.random.default_rng(5), n_clusters=6000, strata_mean={"lo": -0.3, "hi": 0.6},
                             sd_cluster=0.6, questions=(10, 200), size_effect=0.5)

    def draw(rng, p):
        return S.two_phase_draw(rng, p, phase1_per_stratum={"lo": 300, "hi": 300}, size_cuts=3,
                                phase2_per_cell={0: 40, 1: 24, 2: 16})

    c = S.coverage(pop2, runs=1000, seed=6, draw=draw, per_repo=20, valid_share=0.5)
    print("\ntwo-phase, 80 valid clusters:", c.text())
    assert c.mean_clusters == 80
    assert BAND[0] <= c.covered <= BAND[1]
    assert c.low_ok >= 0.95
