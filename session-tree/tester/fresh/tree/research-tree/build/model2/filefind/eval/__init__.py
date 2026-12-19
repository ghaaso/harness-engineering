"""The locked evaluation package of the model build (unit mb-EVAL): the validation measure with its weights and
interval (C48), the 7:30 reading (C49), the more-hours rule (C50), the test scored once (C63), the shuffle test's scorer
and the chance level (C59). Spec blocks M5, M7, M8, M9, M10, M12, M15 of
docs/program/hypotheses/one-model/BUILD-SPEC-HYPOTHESIS-2026-12-02.md.

Importing the package checks its lock (lock.py): a changed package raises PackageChanged before anything is read.
"""
from . import lock as _lock

PACKAGE_HASH = _lock.check()
require = _lock.require
PackageChanged = _lock.PackageChanged

from .design import Design, EvalError, Obs, Repo, repos_from_rows  # noqa: E402
from .interval import Interval, Reading, TooFewClusters, leave_one_out, paired_gain, reading  # noqa: E402
from .rule import MAIN_JOBS, MoreHoursRule, RuleNotReady, gains_from_obs  # noqa: E402

__all__ = ["PACKAGE_HASH", "require", "PackageChanged", "Design", "EvalError", "Obs", "Repo", "repos_from_rows",
           "Interval", "Reading", "TooFewClusters", "leave_one_out", "paired_gain", "reading", "MAIN_JOBS",
           "MoreHoursRule", "RuleNotReady", "gains_from_obs"]
