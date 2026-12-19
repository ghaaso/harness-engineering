"""The more-hours rule, as the specification corrects it (spec M9 points 5 and 6; CP M8, CP 373-374 and 385-411).

At a look the six main jobs are read jointly: each job's interval is taken at the level 1 - 0.05/6 (both ends from
that one interval; the one-sided reading is listed under "Handed back"). For each job, the gain is the change of its
one number over its last two hours on the fixed sample, both checkpoints on the same replicate.
- *rising*: the lower end is above zero and the gain is above the noise floor (and, once the bar is raised, the gain is
  above twice the interval's half width);
- *flat*: the upper end is below the noise floor;
- otherwise *undecided*, and the job goes on.
A card passes to the queue when its job is flat at two looks in a row or its passes are done. An extension is put to
the owner when a job is rising, and the statement shows, beside the gains: how often the whole rule proposes hours
when nothing rises (from the simulation run before renting), and that a gain read at the look where the rule fired
is biased upward (I 5.6).

Changes made from results inside a run (point 6): the sample grows only from an interval's width (a half width above
the gain the rule has to see), never from a gain's sign; the raised bar (CP 410-411: an extension bought by the rule
gains less than its interval in its two hours) applies from the next block on and is said when it is applied.

The noise floor is measured in the smoke test; until it exists the rule is not applied (spec, "What stays to be
measured"): a missing floor raises.
"""
from __future__ import annotations

import dataclasses
from typing import Mapping, Sequence

from .design import Design, EvalError, Obs
from .interval import Interval, deciding_clusters, paired_gain

MAIN_JOBS = ("retriever", "reader_150m", "reader_0_6b", "hybrid", "model_b", "graph_reader")  # CP 385-386
ALPHA = 0.05
JOINT_LEVEL = 1 - ALPHA / len(MAIN_JOBS)   # M9 point 5: 1 - 0.05/6

BIAS_WARNING = ("a gain read at the look where the rule fired is biased upward (I 5.6): the gains above, and the "
                "forecast that the next two hours gain no more than the last two, are read at that look")


class RuleNotReady(EvalError):
    """An input the rule needs does not exist yet (the noise floor, the simulation's rate on flat curves)."""


@dataclasses.dataclass(frozen=True)
class JobLook:
    job: str
    gain: Interval
    status: str          # rising, flat, undecided
    flat_streak: int     # looks in a row this job has been flat
    card_passes: bool    # flat at two looks in a row, or its passes are done


@dataclasses.dataclass(frozen=True)
class LookResult:
    look: int
    jobs: Mapping[str, JobLook]
    propose_extension: bool
    grow_sample: bool                 # some interval's half width is above the gain the rule has to see
    bar_raised_now: bool              # the raised bar was triggered at this look; it applies from the next block on
    bar_in_force: bool                # the raised bar applied at this look
    statement: str
    # job -> the clusters whose removal changes its gain's sign at this look (M9 "Refuted if"; named in the statement)
    deciding: Mapping[str, tuple[str, ...]] = dataclasses.field(default_factory=dict)


def classify(gain: Interval, noise_floor: float, bar_raised: bool) -> str:
    if gain.low > 0 and gain.estimate > noise_floor and (not bar_raised or gain.estimate > 2 * gain.half_width):
        return "rising"
    if gain.high < noise_floor:
        return "flat"
    return "undecided"


class MoreHoursRule:
    """The rule's state over the looks of one run: flat streaks, the extensions bought, the raised bar."""

    def __init__(self, *, noise_floor: float | None, flat_curve_rate: float | None):
        if noise_floor is None:
            raise RuleNotReady("no noise floor: it is measured in the smoke test, and the rule is not applied before")
        if not (noise_floor >= 0):
            raise EvalError(f"the noise floor must be a number >= 0, got {noise_floor!r}")
        if flat_curve_rate is not None and not (0.0 <= flat_curve_rate <= 1.0):
            raise EvalError("the flat-curve proposal rate is a share in [0, 1]")
        self.noise_floor = float(noise_floor)
        self.flat_curve_rate = flat_curve_rate
        self.flat_streak: dict[str, int] = {}
        self.passed: set[str] = set()
        self.bar_raised = False
        self.bought_for: tuple[str, ...] = ()   # the jobs that were rising when the last extension was put
        self.looks = 0

    def look(self, gains: Mapping[str, Interval], passes_done: Sequence[str] = ()) -> LookResult:
        unknown = set(gains) - set(MAIN_JOBS)
        if unknown:
            raise EvalError(f"not main jobs: {sorted(unknown)}")
        back = set(gains) & self.passed
        if back:
            raise EvalError(f"jobs whose card has passed are read again: {sorted(back)}")
        for j, g in gains.items():
            if abs(g.level - JOINT_LEVEL) > 1e-12:
                raise EvalError(f"{j}: a gain read by the rule must carry the joint level {JOINT_LEVEL}, not {g.level}")
        self.looks += 1
        bar_in_force = self.bar_raised
        jobs = {}
        for j in sorted(gains, key=MAIN_JOBS.index):
            g = gains[j]
            st = classify(g, self.noise_floor, bar_in_force)
            self.flat_streak[j] = self.flat_streak.get(j, 0) + 1 if st == "flat" else 0
            passes = self.flat_streak[j] >= 2 or j in passes_done
            if passes:
                self.passed.add(j)
            jobs[j] = JobLook(j, g, st, self.flat_streak[j], passes)
        # CP 410-411: an extension bought by the rule that gains less than its interval in its two hours raises the
        # bar from the next block on.
        raised_now = False
        if self.bought_for and not self.bar_raised:
            if any(j in gains and gains[j].estimate < gains[j].half_width for j in self.bought_for):
                self.bar_raised = True
                raised_now = True
        rising = [j for j, jl in jobs.items() if jl.status == "rising"]
        propose = bool(rising)
        grow = any(g.half_width > self.noise_floor for g in gains.values())
        self.bought_for = tuple(rising) if propose else ()
        lines = []
        if propose:
            if self.flat_curve_rate is None:
                raise RuleNotReady("a proposal must show the whole rule's rate of proposals on flat curves, from the "
                                   "simulation run before renting; none was given")
            lines.append(f"look {self.looks}: put a two-hour extension to the owner; rising: " + "; ".join(
                f"{j} gain {jobs[j].gain.estimate:+.4f} [{jobs[j].gain.low:+.4f}, {jobs[j].gain.high:+.4f}]"
                for j in rising))
            lines.append(f"the whole rule proposes hours on flat curves in {self.flat_curve_rate:.1%} of simulated "
                         "runs")
            lines.append(BIAS_WARNING)
        else:
            lines.append(f"look {self.looks}: no main job is rising; copy back and stop")
        deciding = {j: deciding_clusters(jl.gain) for j, jl in jobs.items()}
        for j, d in deciding.items():
            if d:
                lines.append(f"{j}: the gain's sign rests on one cluster; leaving out any of {', '.join(d)} changes it "
                             "(M9, I 4.2)")
        if raised_now:
            lines.append("the last extension gained less than its interval: the bar is raised to a gain of twice the "
                         "interval from the next block on")
        if bar_in_force:
            lines.append("the raised bar applies at this look")
        if grow:
            lines.append("an interval is wider than the gain the rule has to see: the sample grows (from its width "
                         "only)")
        note = next(iter(gains.values())).note if gains else ""
        if note:
            lines.append(note)
        return LookResult(self.looks, jobs, propose, grow, raised_now, bar_in_force, "\n".join(lines),
                          deciding=deciding)


def gains_from_obs(series: Mapping[str, tuple[Sequence[Obs], Sequence[Obs]]], design: Design, *,
                   stratum_order: Sequence[str]) -> dict[str, Interval]:
    """job -> the gain of its one number between the checkpoint two hours back and now, at the joint level."""
    if design.group != "valid":
        raise EvalError("the rule reads the validation group only (CP 425)")
    return {j: paired_gain(then, now, design, stratum_order=stratum_order, level=JOINT_LEVEL).combined
            for j, (then, now) in series.items()}
