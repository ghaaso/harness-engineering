"""Simulations the specification asks of the evaluation unit (spec M9 "Units" and "Refuted if"; I 1.4, 5.2; the
learning file's points for mb-EVAL 1 to 4, 8 to 12).

1. `coverage`: a finite population of repositories (clusters) in strata, with a known cluster effect, drawn by a
   stratified draw or by a two-phase draw (phase 1 by activity, phase-2 strata by size measured on the phase-1 sample,
   small repositories over-drawn), part of each stratum's drawn clusters put in the valid group, the checkpoint sample
   drawn inside each repository. Every replicate goes through the package's own design, weights, table and interval.
   It counts how often the interval holds the population's value, and how often its lower end lies at or below it.
2. `whole_rule`: six jobs, checkpoints every 30 minutes, looks at 7:30 and after every two-hour block, the rule of
   rule.py applied as written, with the sample growing from an interval's width and the raised bar; on flat curves
   and on curves rising by a given amount per two hours. It counts how often the rule proposes hours, how many jobs it
   stops while they rise, and the gain it reports where it fires against the true gain.

Neither simulation is a measurement of our data: the cluster counts, effect sizes and run noise are inputs. The
specification runs them "by the real design" with the group's real counts once the group draw exists.
"""
from __future__ import annotations

import dataclasses
from typing import Mapping, Sequence

import numpy as np
from scipy.stats import norm

from .design import ClusterTable, Design, EvalError, Obs, Repo
from .interval import LEVEL, combined_stat, paired_gain, reading, table_interval
from .rule import JOINT_LEVEL, MAIN_JOBS, MoreHoursRule
from .sample import per_tier_counts

CELLS = (("change", "C1"), ("change", "C2"), ("issue", "I3"))   # tiers with no host records: weights need no p_depth


# ---------------------------------------------------------------------------------------------------------------------
# 1. Coverage of the interval.


@dataclasses.dataclass
class Population:
    stratum: np.ndarray          # per cluster, a label
    cell: list                   # per cluster: array of cell index per question
    n_in_unit: list              # per cluster: array of n_in_unit per question
    value: list                  # per cluster: array of values per question
    truth: float                 # the population's one number (unit weights 1/n_in_unit)
    size: np.ndarray             # per cluster, its number of questions
    value_now: list | None = None   # per cluster: the values at a later checkpoint (same latent draws)
    truth_gain: float | None = None


def _truth(cells, nin, vals) -> float:
    Y = np.zeros(len(CELLS))
    X = np.zeros(len(CELLS))
    for c in range(len(cells)):
        np.add.at(Y, cells[c], vals[c] / nin[c])
        np.add.at(X, cells[c], 1.0 / nin[c])
    return float(combined_stat(CELLS, Y, X)[0])


def make_population(rng: np.random.Generator, *, n_clusters: int, strata_mean: Mapping[str, float],
                    sd_cluster: float, questions: tuple[int, int], size_effect: float = 0.0,
                    gain_logit: float | None = None, sd_gain_cluster: float = 0.0) -> Population:
    """Clusters with a stratum (equal shares), a size (questions), a cluster effect on the logit scale, binary values.
    `size_effect` ties a cluster's level to its size, so that strata built on size differ in level (I 2.9).
    With `gain_logit`, a second checkpoint's values from the same uniform draws at a level raised by `gain_logit`
    plus a cluster's own change (sd `sd_gain_cluster`): the two checkpoints are paired as real ones are."""
    labels = np.array(sorted(strata_mean))
    st = labels[rng.integers(0, len(labels), n_clusters)]
    nq = rng.integers(questions[0], questions[1] + 1, n_clusters)
    lsize = (np.log(nq) - np.log(nq).mean()) / max(np.log(nq).std(), 1e-9)
    u = rng.normal(0.0, sd_cluster, n_clusters)
    cells, nin, vals, now = [], [], [], []
    dg = rng.normal(0.0, sd_gain_cluster, n_clusters)
    for c in range(n_clusters):
        k = rng.integers(0, len(CELLS), nq[c])
        n = rng.integers(1, 4, nq[c])
        mu = strata_mean[st[c]] + u[c] + size_effect * lsize[c] + np.array([0.0, -0.3, 0.4])[k]
        p = 1.0 / (1.0 + np.exp(-mu))
        cells.append(k)
        nin.append(n)
        U = rng.random(nq[c])
        vals.append((U < p).astype(float))
        if gain_logit is not None:
            now.append((U < 1.0 / (1.0 + np.exp(-(mu + gain_logit + dg[c])))).astype(float))
    truth = _truth(cells, nin, vals)
    if gain_logit is None:
        return Population(st, cells, nin, vals, truth, nq.astype(float))
    return Population(st, cells, nin, vals, truth, nq.astype(float), now, _truth(cells, nin, now) - truth)


def _sample_obs(rng, pop: Population, chosen: Sequence[int], probs: Sequence[float], strata: Sequence[str],
                valid_share: float, per_repo: int):
    """Repos and observations for one draw: `chosen` clusters with their inclusion probabilities and strata; in each
    stratum a share of the drawn clusters goes to valid, the rest to train."""
    repos = {}
    by_s: dict[str, list[int]] = {}
    for c, s in zip(chosen, strata):
        by_s.setdefault(s, []).append(c)
    valid = set()
    for s, cs in by_s.items():
        k = max(2, int(round(valid_share * len(cs))))
        k = min(k, len(cs))
        valid |= set(np.asarray(cs)[rng.permutation(len(cs))[:k]].tolist())
    for c, p, s in zip(chosen, probs, strata):
        rid = f"gh-{c}"
        repos[rid] = Repo(rid, f"k{c}", s, float(p), "valid" if c in valid else "train", "git", 1.0)
    obs, obs_now = [], []
    for c in sorted(valid):
        k = pop.cell[c]
        avail = {CELLS[i][1]: int(np.sum(k == i)) for i in range(len(CELLS)) if np.any(k == i)}
        counts = per_tier_counts(avail, per_repo)
        for i, (kind, tier) in enumerate(CELLS):
            idx = np.flatnonzero(k == i)
            if len(idx) == 0:
                continue
            take = counts[tier]
            pick = idx if take == len(idx) else rng.choice(idx, size=take, replace=False)
            for q in pick:
                obs.append(Obs(f"gh-{c}/{tier}/{q}", f"gh-{c}", kind, tier, int(pop.n_in_unit[c][q]),
                               take / len(idx), float(pop.value[c][q])))
                if pop.value_now is not None:
                    obs_now.append(dataclasses.replace(obs[-1], value=float(pop.value_now[c][q])))
    return repos, obs, obs_now


def stratified_draw(rng, pop: Population, per_stratum: Mapping[str, int]):
    """A one-phase stratified draw of clusters without replacement; returns (chosen, p_incl, stratum)."""
    chosen, probs, strata = [], [], []
    for s, n in per_stratum.items():
        idx = np.flatnonzero(pop.stratum == s)
        if n > len(idx):
            raise EvalError(f"stratum {s}: {n} to draw, {len(idx)} in the population")
        pick = rng.choice(idx, size=n, replace=False)
        chosen += pick.tolist()
        probs += [n / len(idx)] * n
        strata += [s] * n
    return chosen, probs, strata


def two_phase_draw(rng, pop: Population, *, phase1_per_stratum: Mapping[str, int], size_cuts: int,
                   phase2_per_cell: Mapping[int, int]):
    """Phase 1: within each first-phase stratum (the population's labels), a simple random sample. Phase 2: the
    phase-1 sample is cut into `size_cuts` size classes at its own quantiles (measured on phase 1), and from every
    (phase-1 stratum, size class) `phase2_per_cell[class]` clusters are drawn (small classes over-drawn).
    p_incl = phase-1 probability x phase-2 probability given the phase-1 sample (DC 101, 245-247)."""
    chosen, probs, strata = [], [], []
    for s, n1 in phase1_per_stratum.items():
        idx = np.flatnonzero(pop.stratum == s)
        p1 = rng.choice(idx, size=n1, replace=False)
        cuts = np.quantile(pop.size[p1], np.linspace(0, 1, size_cuts + 1)[1:-1])
        cls = np.searchsorted(cuts, pop.size[p1], side="right")
        for h in range(size_cuts):
            members = p1[cls == h]
            r = min(phase2_per_cell[h], len(members))
            if r == 0:
                continue
            pick = rng.choice(members, size=r, replace=False)
            chosen += pick.tolist()
            probs += [(n1 / len(idx)) * (r / len(members))] * r
            strata += [f"{s}/size{h}"] * r
    return chosen, probs, strata


@dataclasses.dataclass(frozen=True)
class Coverage:
    runs: int
    covered: float        # share of runs whose interval holds the population's value (or gain)
    low_ok: float         # share of runs whose lower end is at or below it
    high_ok: float
    mean_half_width: float
    mean_clusters: float
    failed: int           # runs with no interval (too few clusters), not counted above
    mean_unpaired_half_width: float | None = None   # paired runs: the half width had the two ends been read apart

    def text(self) -> str:
        t = (f"runs {self.runs}: covered {self.covered:.3f}; lower end at or below the truth {self.low_ok:.3f}; "
             f"upper end at or above {self.high_ok:.3f}; mean half width {self.mean_half_width:.4f}; mean valid "
             f"clusters {self.mean_clusters:.1f}; runs with no interval {self.failed}")
        if self.mean_unpaired_half_width is not None:
            t += f"; unpaired half width {self.mean_unpaired_half_width:.4f}"
        return t


def coverage(pop: Population, *, runs: int, seed: int, draw, per_repo: int, valid_share: float,
             level: float = LEVEL, paired: bool = False, transform=None) -> Coverage:
    """`draw(rng, pop)` -> (chosen, p_incl, stratum). Each run goes through Design, build_table and the interval.
    `paired`: the gain between the population's two checkpoints (pop.truth_gain), read by paired_gain.
    `transform(repos, obs, obs_now)` -> the same three, for a test that reads the draw in a deliberately wrong way."""
    if paired and pop.value_now is None:
        raise EvalError("a paired coverage needs a population with a second checkpoint")
    truth = pop.truth_gain if paired else pop.truth
    rng = np.random.default_rng(seed)
    cov = lo = hi = 0
    widths, ncl, unp = [], [], []
    failed = 0
    for _ in range(runs):
        chosen, probs, strata = draw(rng, pop)
        repos, obs, obs_now = _sample_obs(rng, pop, chosen, probs, strata, valid_share, per_repo)
        if transform is not None:
            repos, obs, obs_now = transform(repos, obs, obs_now)
        design = Design.for_group(repos, "valid")
        order = sorted({r.stratum for r in repos.values()})
        try:
            if paired:
                iv = paired_gain(obs, obs_now, design, stratum_order=order, level=level).combined
                a = reading(obs, design, stratum_order=order, level=level).combined
                b = reading(obs_now, design, stratum_order=order, level=level).combined
                unp.append((iv.half_width / iv.se if iv.se > 0 else 0.0) * (a.se ** 2 + b.se ** 2) ** 0.5)
            else:
                iv = reading(obs, design, stratum_order=order, level=level).combined
        except EvalError:
            failed += 1
            continue
        cov += iv.low <= truth <= iv.high
        lo += iv.low <= truth
        hi += iv.high >= truth
        widths.append(iv.half_width)
        ncl.append(iv.clusters)
    n = runs - failed
    if n == 0:
        raise EvalError("no run gave an interval")
    return Coverage(runs, cov / n, lo / n, hi / n, float(np.mean(widths)), float(np.mean(ncl)), failed,
                    float(np.mean(unp)) if paired else None)


# ---------------------------------------------------------------------------------------------------------------------
# 2. The whole rule.


@dataclasses.dataclass(frozen=True)
class RuleSim:
    runs: int
    gain_per_two_hours: float      # the true gain of every job over two hours (0: flat curves)
    proposal_rate: float           # share of runs in which the rule proposed hours at least once
    first_look_rate: float         # share of runs proposing at 7:30
    cp_rule_first_look: float      # the same draws at 7:30 read by CP's rule as written (a 95 % lower end > 0)
    mean_extensions: float
    stopped_while_rising: float    # share of (run, job) whose card passed as flat although the curve rose
    reported_gain_at_firing: float  # mean gain shown for rising jobs at the looks where the rule fired (nan if none)
    true_gain_at_firing: float      # the curve's own gain in the measure's units at those looks (nan if none)
    grows: float                   # mean number of sample growths per run
    bars_raised: float             # share of runs in which the bar was raised

    def text(self) -> str:
        return (f"runs {self.runs}, true gain per two hours {self.gain_per_two_hours:g}: the rule proposed hours in "
                f"{self.proposal_rate:.3f} of runs ({self.first_look_rate:.3f} at 7:30, where CP's rule as written "
                f"proposes in {self.cp_rule_first_look:.3f}); mean extensions {self.mean_extensions:.2f}; jobs stopped while rising "
                f"{self.stopped_while_rising:.3f}; mean gain shown where it fired {self.reported_gain_at_firing:.4f} "
                f"against a true gain there of {self.true_gain_at_firing:.4f}; sample growths per run {self.grows:.2f}; bar raised in "
                f"{self.bars_raised:.3f} of runs")


def _expected_clipped(mu: float, sd: float) -> float:
    """E[min(max(X, 0), 1)] for X ~ N(mu, sd): the measure's population value at one checkpoint, run noise aside."""
    if sd == 0:
        return float(min(max(mu, 0.0), 1.0))
    a, b = (0.0 - mu) / sd, (1.0 - mu) / sd
    return float(mu * (norm.cdf(b) - norm.cdf(a)) - sd * (norm.pdf(b) - norm.pdf(a)) + norm.sf(b))


def whole_rule(*, runs: int, seed: int, clusters_per_stratum: Mapping[str, int], p_incl: Mapping[str, float],
               questions: int, questions_max: int, grow_factor: float, gain_per_two_hours: float,
               noise_floor: float, sd_cluster: float, sd_run: float, sd_run_cluster: float, base: float,
               max_looks: int, flat_curve_rate: float | None = None) -> RuleSim:
    """Every input is required: the counts, the noise and the growth factor are the real run's or a stated case.
    A checkpoint every 30 minutes, the first look at 7:30 (checkpoint 15), then one after each two-hour block; the gain
    is the change over the last four checkpoints. The owner is taken to accept every proposal (the rate of proposals
    is what is counted); `max_looks` bounds the extensions."""
    if grow_factor < 1 or questions > questions_max or max_looks < 1:
        raise EvalError("grow_factor >= 1, questions <= questions_max, max_looks >= 1")
    rng = np.random.default_rng(seed)
    strata = [s for s, n in clusters_per_stratum.items() for _ in range(n)]
    G = len(strata)
    order = sorted(clusters_per_stratum)
    W = np.array([1.0 / p_incl[s] for s in strata])
    slope = gain_per_two_hours / 4.0
    T = 15 + 4 * (max_looks - 1)
    J = len(MAIN_JOBS)
    proposed = first = cp_any = 0
    ext_total = 0
    stopped = 0
    reported, truth_fired = [], []
    grows_total = 0
    raised_runs = 0
    for _ in range(runs):
        cell = rng.integers(0, len(CELLS), (G, questions_max))
        z = rng.random((J, G, questions_max))
        u = rng.normal(0.0, sd_cluster, (J, G))
        eta = rng.normal(0.0, sd_run, (J, T + 1))
        e = rng.normal(0.0, sd_run_cluster, (J, G, T + 1))
        t_idx = np.arange(T + 1)
        level = base + u[:, :, None] + slope * t_idx[None, None, :] + eta[:, None, :] + e   # J x G x T+1
        rule = MoreHoursRule(noise_floor=noise_floor, flat_curve_rate=1.0 if flat_curve_rate is None
                             else flat_curve_rate)
        m = questions
        active = list(MAIN_JOBS)
        any_prop = False
        any_cp = False
        for look in range(max_looks):
            t = 15 + 4 * look
            X = np.zeros((G, len(CELLS)))
            onehot = np.eye(len(CELLS))[cell[:, :m]]                      # G x m x cells
            wq = W[:, None] / (m / questions_max)                          # equal draw probability m/questions_max
            X = (onehot * wq[:, :, None]).sum(axis=1)
            gains = {}
            for jn in active:
                j = MAIN_JOBS.index(jn)
                Ys = []
                for tt in (t - 4, t):
                    v = (z[j, :, :m] < level[j, :, tt][:, None]).astype(float)
                    Ys.append((onehot * (wq * v)[:, :, None]).sum(axis=1))
                tab = ClusterTable(tuple(f"k{g}" for g in range(G)), tuple(strata), CELLS, X, tuple(Ys),
                                   np.full(G, m), ())
                gains[jn] = table_interval(tab, stratum_order=order, level=JOINT_LEVEL, gain=True)
                if look == 0 and table_interval(tab, stratum_order=order, level=LEVEL, gain=True).low > 0:
                    any_cp = True
            res = rule.look(gains)
            if res.bar_raised_now:
                raised_runs += 1
            for jn, jl in res.jobs.items():
                if jl.card_passes:
                    if gain_per_two_hours > 0:
                        stopped += 1
                    active.remove(jn)
            if res.propose_extension:
                any_prop = True
                if look == 0:
                    first += 1
                ext_total += 1
                fired = [jl.gain.estimate for jl in res.jobs.values() if jl.status == "rising"]
                reported += fired
                tg = _expected_clipped(base + slope * t, sd_cluster) - _expected_clipped(base + slope * (t - 4),
                                                                                       sd_cluster)
                truth_fired += [tg] * len(fired)
            if res.grow_sample:
                grows_total += 1
                m = int(min(questions_max, round(m * grow_factor)))
            if not res.propose_extension or not active:
                break
        proposed += any_prop
        cp_any += any_cp
    return RuleSim(runs, gain_per_two_hours, proposed / runs, first / runs, cp_any / runs, ext_total / runs,
                   stopped / (runs * J), float(np.mean(reported)) if reported else float("nan"),
                   float(np.mean(truth_fired)) if truth_fired else float("nan"), grows_total / runs, raised_runs / runs)
