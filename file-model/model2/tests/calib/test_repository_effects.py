"""A simulation with repository effects in which question units under-cover and repository units hold (spec M12
point 4; CAL section 9 point 6: questions of one repository are not exchangeable with a new repository's questions);
and a two-stratum draw in which weights 1/pi with w' hold for the population and equal weights do not (CAL 4.3,
weighted risk control: the weight of a unit is its likelihood ratio, w' the new unit's, here the largest).

Breaks caught: units taken as questions where the guarantee needs repositories (both kinds give the same answer); the
unit weights or w' ignored; the bound without its w' term.

World A: m = 12 repositories, 25 questions each with 3 needed spans, a strong repository effect N(0, 3^2) on every
logit, true miss share 0.35 at lambda 0, alpha 0.1, 1,000 random splits. Theory: repository units, n = 12, keep the
mean at or below alpha; question units treat 300 questions of 12 repositories as exchangeable and do not.
World B: 30 repositories drawn from two strata, hard (true miss share 0.6 at lambda 0) with probability 0.2 and easy
(0.2) with 0.8, while the population is half and half: a hard repository's weight is (0.5/0.2)/(0.5/0.8) = 4 times an
easy one's. The population's miss share is 0.5 R_hard + 0.5 R_easy."""
import numpy as np
from scipy.optimize import brentq

from filefind.calib import simulate as sim
from filefind.calib.costs import CostRule
from filefind.calib.shift import shift

RULE = CostRule(C=1900, actions=2, turn_cost=None)
TV = (300, 1000, 3000)
ALPHA = 0.1


def mu_for(r0, sd):
    return brentq(lambda m: sim.true_risk(0.0, RULE, mu=m, sd_repo=sd, t_values=TV, s=30, sent="body") - r0, -20, 20)


def risk(lam, mu, sd):
    return sim.true_risk(lam, RULE, mu=mu, sd_repo=sd, t_values=TV, s=30, sent="body")


def summary(x):
    x = np.asarray(x)
    return x.mean(), x.std(ddof=1) / np.sqrt(len(x))


def test_question_units_under_cover_and_repository_units_hold(capsys):
    m, q, sd, reps = 12, 25, 3.0, 1000
    mu = mu_for(0.35, sd)
    rng = np.random.default_rng(12)
    by_q, by_r = sim.question_units(m, q), sim.repository_units(m, q)
    out = {"question": [], "repository": []}
    sent = {"question": [], "repository": []}
    for _ in range(reps):
        cs = sim.world(rng, mu_unit=np.full(m, mu), q_per_unit=q, needed_per_q=3, sd_repo=sd, t_values=TV, s=30,
                       half="B")
        for name, units in (("question", by_q), ("repository", by_r)):
            sh = shift(cs, sim.identity_map(), RULE, "body", units, alpha=ALPHA, grid="breakpoints", w_test=1.0)
            out[name].append(risk(sh.lam, mu, sd))
            sent[name].append(sh.at_lam["spans_sent"] / cs.n_questions)
    (mq, sq), (mr, sr) = summary(out["question"]), summary(out["repository"])
    with capsys.disabled():
        print(f"\n[repository effects sd {sd}, m {m}] mean miss share: question units {mq:.4f} (se {sq:.4f}), "
              f"repository units {mr:.4f} (se {sr:.4f}), alpha {ALPHA}; spans sent per question of 3: "
              f"{np.mean(sent['question']):.2f} and {np.mean(sent['repository']):.2f}")
    assert mq > ALPHA + 3 * sq
    assert mr <= ALPHA


def test_weights_with_w_prime_hold_for_the_population_and_equal_weights_do_not(capsys):
    n, q, sd, reps = 30, 10, 1.0, 1000
    mu_hard, mu_easy = mu_for(0.6, sd), mu_for(0.2, sd)
    rng = np.random.default_rng(13)
    out = {"weighted": [], "equal": []}
    for _ in range(reps):
        hard = rng.random(n) < 0.2
        cs = sim.world(rng, mu_unit=np.where(hard, mu_hard, mu_easy), q_per_unit=q, needed_per_q=3, sd_repo=sd,
                       t_values=TV, s=30, half="B")
        for name, w, w_test in (("weighted", np.where(hard, 4.0, 1.0), 4.0), ("equal", np.ones(n), 1.0)):
            sh = shift(cs, sim.identity_map(), RULE, "body", sim.repository_units(n, q, w), alpha=ALPHA,
                       grid="breakpoints", w_test=w_test)
            out[name].append(0.5 * risk(sh.lam, mu_hard, sd) + 0.5 * risk(sh.lam, mu_easy, sd))
    (mw, sw), (me, se) = summary(out["weighted"]), summary(out["equal"])
    with capsys.disabled():
        print(f"\n[two strata, n {n}] population miss share: weights 1/pi with w' 4 {mw:.4f} (se {sw:.4f}), "
              f"equal weights {me:.4f} (se {se:.4f}), alpha {ALPHA}")
    assert mw <= ALPHA
    assert me > ALPHA + 3 * se
