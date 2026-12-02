"""The test group, scored once, on the PC, afterwards (spec M9 point 1; CP 62-64, 363; INVENTORY C63; D 6.1).

`score_test_once` is the only way into the test group: `Design.for_group` refuses it everywhere else. It checks the
package's lock first, refuses if a ledger of an earlier scoring exists, computes, and returns the result only after it
has created the ledger exclusively (a second caller, even at the same time, gets TestAlreadyScored and no figures).
The ledger records the package hash and the hash of the weights brought back, so the one scoring is tied to both.

Private repositories (`local-<name>`, DC 302-308) are not in the draw and carry no inclusion probability: their
questions are read per repository with the question weights alone, beside the test group's figure, never pooled into
it (a reading listed under "Handed back" in NOTES.md).
"""
from __future__ import annotations

import dataclasses
import datetime as dt
import json
import os
import re
from collections import defaultdict
from typing import Mapping, Sequence

from . import lock
from .design import Design, EvalError, Obs, Repo, question_weight
from .interval import Reading, reading


class TestAlreadyScored(EvalError):
    """The test group has been scored; it is not scored again."""
    __test__ = False


@dataclasses.dataclass(frozen=True)
class TestScore:
    __test__ = False
    package_hash: str
    weights_sha256: str
    test: Reading
    private: Mapping[str, tuple[int, float]]    # repo -> (questions, weighted mean)
    ledger: str


def score_test_once(ledger: str, *, repos: Mapping[str, Repo], obs: Sequence[Obs], stratum_order: Sequence[str],
                    weights_sha256: str, private_obs: Sequence[Obs] = ()) -> TestScore:
    pkg = lock.check()
    if not re.fullmatch(r"[0-9a-f]{64}", weights_sha256 or ""):
        raise EvalError("weights_sha256 must be the sha256 of the weights brought back (64 hex digits)")
    if os.path.exists(ledger):
        with open(ledger, encoding="utf-8") as f:
            raise TestAlreadyScored(f"the test group was scored already: {f.read().strip()[:400]}")
    design = Design._make(repos, "test")
    res = reading(obs, design, stratum_order=stratum_order)
    priv: dict[str, list] = defaultdict(list)
    for o in private_obs:
        if not o.repo_id.startswith("local-"):
            raise EvalError(f"{o.question_id}: a private repository's id is local-<name>")
        if o.repo_id in repos:
            raise EvalError(f"{o.repo_id}: a private repository is not in the draw")
        priv[o.repo_id].append(o)
    private = {}
    for r, os_ in sorted(priv.items()):
        w = [question_weight(o) for o in os_]
        private[r] = (len(os_), sum(wi * o.value for wi, o in zip(w, os_)) / sum(w))
    record = {"scored_at": dt.datetime.now(dt.timezone.utc).isoformat(), "package": pkg,
              "weights_sha256": weights_sha256, "questions": res.questions, "clusters": res.clusters,
              "estimate": res.combined.estimate, "low": res.combined.low, "high": res.combined.high,
              "note": res.combined.note, "private": {k: list(v) for k, v in private.items()}}
    try:
        fd = os.open(ledger, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o444)
    except FileExistsError:
        raise TestAlreadyScored("the test group was scored by another caller meanwhile") from None
    with os.fdopen(fd, "w", encoding="utf-8") as f:
        f.write(json.dumps(record, sort_keys=True) + "\n")
    return TestScore(pkg, weights_sha256, res, private, ledger)
