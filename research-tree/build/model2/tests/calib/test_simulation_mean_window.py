"""The simulation's mean inside the two-sided window, with set sizes printed (spec M12, "Refuted if": a mean miss share
over many random splits outside [alpha - 2/(n + 1), alpha] refutes the code; CAL 4.2 and section 9 point 7: "the miss
share stays under its bound" is passed by a procedure that sends everything, so set sizes and tokens are reported).

World: n = 30 repositories as units, 10 questions each with 3 needed and 4 unneeded spans, a repository effect
N(0, 1) on every logit, the identity map, t drawn evenly from (300, 1000, 3000), s = 30. The needed spans' mean logit
is set so that the true miss share of the cost rule alone is 0.35. Each replicate draws a fresh half B, sets lambda at
alpha = 0.1 on the breakpoint grid with w' = 1, and scores the true miss share of a new repository at that lambda
exactly (simulate.true_risk). Window: [0.1 - 2/31, 0.1] = [0.035484, 0.1].

Breaks caught: the bound without w' or without its 1/(n + 1) part (the mean rises above alpha); a lambda that sends
everything (the mean falls below the window); a grid search that skips the smallest qualifying lambda."""
import numpy as np
import pytest
from scipy.optimize import brentq

from filefind.calib import simulate as sim
from filefind.calib.costs import CostRule
from filefind.calib.shift import shift

TV = (300, 1000, 3000)
N, Q, ALPHA, REPS = 30, 10, 0.1, 2000


@pytest.mark.parametrize("rule,sent", [
    (CostRule(C=1900, actions=2, turn_cost=None), "body"),
    (CostRule(C=1900, actions=3, turn_cost=0), "body_or_pointer"),
])
def test_mean_miss_share_inside_the_window(rule, sent, capsys):
    mu = brentq(lambda m: sim.true_risk(0.0, rule, mu=m, sd_repo=1.0, t_values=TV, s=30, sent=sent) - 0.35, -20, 20)
    rng = np.random.default_rng(31)
    units = sim.repository_units(N, Q)
    risk, sent0, sentl, tok0, tokl, top = [], [], [], [], [], 0
    for _ in range(REPS):
        cs = sim.world(rng, mu_unit=np.full(N, mu), q_per_unit=Q, needed_per_q=3, sd_repo=1.0, t_values=TV, s=30,
                       half="B", unneeded_per_q=4)
        sh = shift(cs, sim.identity_map(), rule, sent, units, alpha=ALPHA, grid="breakpoints", w_test=1.0)
        risk.append(sim.true_risk(sh.lam, rule, mu=mu, sd_repo=1.0, t_values=TV, s=30, sent=sent))
        sent0.append(sh.at_zero["spans_sent"] / cs.n_questions)
        sentl.append(sh.at_lam["spans_sent"] / cs.n_questions)
        tok0.append((sh.at_zero["body_tokens"] + sh.at_zero["pointer_tokens"]) / cs.n_questions)
        tokl.append((sh.at_lam["body_tokens"] + sh.at_lam["pointer_tokens"]) / cs.n_questions)
        top += sh.none_qualified
    risk = np.array(risk)
    lo, hi = ALPHA - 2 / (N + 1), ALPHA
    with capsys.disabled():
        print(f"\n[{rule.name()}, sent {sent}] {REPS} splits, n = {N}: mean miss share {risk.mean():.4f} "
              f"(se {risk.std(ddof=1) / np.sqrt(REPS):.4f}), window [{lo:.4f}, {hi:.4f}], none qualified {top}; "
              f"per question of 7 spans: sent {np.mean(sent0):.2f} at lambda 0, {np.mean(sentl):.2f} at lambda; "
              f"tokens sent {np.mean(tok0):.0f} at 0, {np.mean(tokl):.0f} at lambda")
    assert lo <= risk.mean() <= hi
    assert np.mean(sentl) < 7.0, "the shift sends every span"
