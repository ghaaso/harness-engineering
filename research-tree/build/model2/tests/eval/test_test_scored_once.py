"""The test group, scored once (row mb-EVAL; spec M9 point 1: "test: once, on the PC, afterwards"; INVENTORY C63; D 6.1;
point 16 of the intervals file for mb-EVAL: no interval on the test group steers a choice, every later job checks the
package's hash).

The breaks these catch: a second scoring that returns figures; two callers at once both getting figures; a ledger that
does not tie the one scoring to the package and the weights; a malformed call that burns the one scoring; private
repositories pooled into the test figure or weighted with inclusion probabilities they do not have.
"""
import json
import os
import threading

import pytest

from evalkit import even_design, o
from filefind.eval.design import Design, EvalError
from filefind.eval.testonce import TestAlreadyScored, score_test_once

REPOS = even_design(("S1", "S2"), per=2, group="test")     # gh-1, gh-2 in S1; gh-3, gh-4 in S2; weight 1 each
ORDER = ["S1", "S2"]
OBS = [o("gh-1/q", "gh-1", 1.0), o("gh-2/q", "gh-2", 0.0), o("gh-3/q", "gh-3", 1.0), o("gh-4/q", "gh-4", 1.0)]
WEIGHTS = "ab" * 32                                       # a sha256 of the weights brought back (64 hex digits)
LOCK = os.path.join(os.path.dirname(__file__), "..", "..", "filefind", "eval", "PACKAGE.sha256")


def locked_hash():
    """The package hash as the lock file states it on its last line, read here without the package's code."""
    with open(LOCK, encoding="utf-8") as f:
        last = [x for x in f.read().splitlines() if x.strip()][-1]
    assert last.startswith("# package ")
    return last.split()[2]


def test_scored_once_and_the_ledger_ties_it_to_package_and_weights(tmp_path):
    ledger = str(tmp_path / "test-scored.json")
    # Equal weights: (1 + 0 + 1 + 1)/4 = 0.75.
    res = score_test_once(ledger, repos=REPOS, obs=OBS, stratum_order=ORDER, weights_sha256=WEIGHTS)
    assert res.test.combined.estimate == pytest.approx(0.75)
    rec = json.loads(open(ledger, encoding="utf-8").read())
    assert rec["package"] == locked_hash() == res.package_hash
    assert rec["weights_sha256"] == WEIGHTS
    assert (rec["questions"], rec["clusters"]) == (4, 4) and rec["estimate"] == pytest.approx(0.75)
    with pytest.raises(TestAlreadyScored):
        score_test_once(ledger, repos=REPOS, obs=OBS, stratum_order=ORDER, weights_sha256=WEIGHTS)
    with pytest.raises(TestAlreadyScored):     # other weights do not open a second scoring either
        score_test_once(ledger, repos=REPOS, obs=OBS, stratum_order=ORDER, weights_sha256="cd" * 32)


def test_no_other_way_into_the_test_group():
    with pytest.raises(EvalError):
        Design.for_group(REPOS, "test")


def test_two_callers_at_once_one_gets_figures(tmp_path):
    ledger = str(tmp_path / "race.json")
    start = threading.Barrier(8)
    got, refused, other = [], [], []

    def call():
        start.wait()
        try:
            got.append(score_test_once(ledger, repos=REPOS, obs=OBS, stratum_order=ORDER, weights_sha256=WEIGHTS))
        except TestAlreadyScored:
            refused.append(1)
        except Exception as e:  # noqa: BLE001 - any other failure is a fault of the test's subject
            other.append(e)

    ts = [threading.Thread(target=call) for _ in range(8)]
    for t in ts:
        t.start()
    for t in ts:
        t.join()
    assert (len(got), len(refused), other) == (1, 7, [])


def test_a_malformed_call_does_not_burn_the_scoring(tmp_path):
    ledger = str(tmp_path / "test-scored.json")
    with pytest.raises(EvalError):                 # not a sha256
        score_test_once(ledger, repos=REPOS, obs=OBS, stratum_order=ORDER, weights_sha256="weights.pt")
    with pytest.raises(EvalError):                 # a private repository must be named local-<name>
        score_test_once(ledger, repos=REPOS, obs=OBS, stratum_order=ORDER, weights_sha256=WEIGHTS,
                        private_obs=[o("own/q", "own", 1.0)])
    with pytest.raises(EvalError):                 # a repository of the draw passed as private
        score_test_once(ledger, repos=REPOS, obs=OBS, stratum_order=ORDER, weights_sha256=WEIGHTS,
                        private_obs=[o("gh-1/q2", "gh-1", 1.0)])
    assert not os.path.exists(ledger)
    assert score_test_once(ledger, repos=REPOS, obs=OBS, stratum_order=ORDER, weights_sha256=WEIGHTS).ledger == ledger


def test_private_repositories_are_read_apart_with_question_weights_only(tmp_path):
    # local-a: values 1 (n_in_unit 1, weight 1) and 0 (n_in_unit 2, weight 1/2): (1 x 1 + 0.5 x 0)/1.5 = 2/3.
    # local-b: one question 0.25. The test figure stays 0.75: nothing private is pooled into it.
    priv = [o("local-a/q1", "local-a", 1.0), o("local-a/q2", "local-a", 0.0, n_in_unit=2),
            o("local-b/q1", "local-b", 0.25)]
    res = score_test_once(str(tmp_path / "l.json"), repos=REPOS, obs=OBS, stratum_order=ORDER, weights_sha256=WEIGHTS,
                          private_obs=priv)
    assert res.private == {"local-a": (2, pytest.approx(2 / 3)), "local-b": (1, pytest.approx(0.25))}
    assert res.test.combined.estimate == pytest.approx(0.75)
