"""The split of calib into halves, stored once, and one whole calibration over both halves (spec M12 points 1 and 4;
M9's weights for the units, in the case M9 settles).

Breaks caught: a cluster in both halves; a stratum's clusters unbalanced; a cluster of another group put in calib's
halves; the stored split rewritten or edited; a question of half B read into half A; the level fixed on half B or at
a lambda other than 0; w' "largest" read from half A; a cluster weight chosen where M9 gives two."""
import numpy as np
import pytest
from scipy.special import expit

from calibkit import brute_miss_share
from filefind.calib.costs import CalibError, CostRule, NotStated, decide
from filefind.calib.data import KINDS, CalibSet, QuestionRead
from filefind.calib.run import calibrate
from filefind.calib.shift import Units, level
from filefind.calib.split import read_split, split_halves, write_split
from filefind.calib.units import m9_cluster_weights, m9_question_weights
from filefind.eval.design import Repo


def repos():
    # S1: k1..k5 calib, k6 train, p_incl 0.5; S2: k7..k10 calib, p_incl 0.25.
    out = [Repo(f"gh-{i}", f"k{i}", "S1", 0.5, "calib", "git", 1.0) for i in range(1, 6)]
    out.append(Repo("gh-6", "k6", "S1", 0.5, "train", "git", 1.0))
    return out + [Repo(f"gh-{i}", f"k{i}", "S2", 0.25, "calib", "git", 1.0) for i in range(7, 11)]


def test_split_by_stratum_stored_once(tmp_path):
    h = split_halves(repos(), seed="seed-1", odd_to="A")
    assert set(h) == {f"k{i}" for i in (1, 2, 3, 4, 5, 7, 8, 9, 10)}          # k6 is train: not in calib's halves
    s1, s2 = [h[f"k{i}"] for i in range(1, 6)], [h[f"k{i}"] for i in range(7, 11)]
    assert (s1.count("A"), s2.count("A")) == (3, 2)                            # 5 -> 3 + 2 (odd one to A); 4 -> 2 + 2
    hb = split_halves(repos(), seed="seed-1", odd_to="B")
    assert [hb[f"k{i}"] for i in range(1, 6)].count("A") == 2
    path = tmp_path / "split.json"
    write_split(path, h, seed="seed-1", odd_to="A")
    assert read_split(path) == h
    with pytest.raises(CalibError):
        write_split(path, hb, seed="seed-1", odd_to="B")                       # made once
    path.write_bytes(path.read_bytes().replace(b'"A"', b'"B"', 1))
    with pytest.raises(CalibError):
        read_split(path)                                                       # edited after it was stored


def question(qid, cluster, kind, rng, n_spans=8, pipeline=True, n_in_unit=1, tier="C1"):
    z = rng.normal(0.0, 2.0, n_spans)
    y = rng.random(n_spans) < expit(z - 1.0)                                   # T 1, b 1
    z1 = [float(v) if j % 2 == 0 else None for j, v in enumerate(z + rng.normal(0.0, 1.0, n_spans))]
    return QuestionRead(question_id=qid, repo_id=f"gh-{cluster[1:]}", cluster_id=cluster, kind=kind, tier=tier,
                        n_in_unit=n_in_unit, never_held=0, span_ids=[f"s{j}" for j in range(n_spans)],
                        logits=[float(v) for v in z], logits_pass1=z1 if pipeline else None,
                        t=[int(v) for v in rng.choice([300, 1000, 3000], n_spans)], s=[30] * n_spans,
                        needed=[bool(v) for v in y])


def calib_questions(rng):
    clusters = [f"k{i}" for i in (1, 2, 3, 4, 5, 7, 8, 9, 10)]
    return [question(f"gh-{c[1:]}/q{j}", c, KINDS[j % 3], rng) for c in clusters for j in range(6)]


def test_a_half_takes_only_its_own_clusters():
    rng = np.random.default_rng(40)
    h = split_halves(repos(), seed="seed-1", odd_to="A")
    qs = calib_questions(rng)
    in_b = next(x for x in qs if h[x.cluster_id] == "B")
    with pytest.raises(CalibError):
        CalibSet.from_questions("A", "pipeline", [in_b], h)
    with pytest.raises(CalibError):                                            # k6 is not a calib cluster
        CalibSet.from_questions("A", "pipeline", [question("gh-6/q0", "k6", "change", rng)], h)
    with pytest.raises(CalibError):                                            # the graph family has no pass 1
        CalibSet.from_questions(h[qs[0].cluster_id], "graph", [qs[0]], h)


def test_one_calibration_over_both_halves():
    rng = np.random.default_rng(41)
    h = split_halves(repos(), seed="seed-1", odd_to="A")
    qs = calib_questions(rng)
    A = CalibSet.from_questions("A", "pipeline", [x for x in qs if h[x.cluster_id] == "A"], h)
    B = CalibSet.from_questions("B", "pipeline", [x for x in qs if h[x.cluster_id] == "B"], h)
    # M9 cluster weights by hand: S1 has 5 of its 6 drawn clusters in calib: 1/(0.5 x 5/6) = 2.4; S2: 1/(0.25 x 1) = 4.
    cw = m9_cluster_weights(repos(), qs, host_tiers=())
    assert cw == pytest.approx({**{f"k{i}": 2.4 for i in range(1, 6)}, **{f"k{i}": 4.0 for i in range(7, 11)}})
    by_r = Units(kind="repository", weight=cw, within={x.question_id: 1.0 for x in qs})
    by_q = Units(kind="question", weight={x.question_id: 1.0 for x in qs}, within=None)
    rules = [CostRule(C=1900, actions=2, turn_cost=None), CostRule(C=1900, actions=3, turn_cost=0)]
    cal = calibrate(A, B, map_weight=np.ones(A.n_spans), min_questions=5, rules=rules, sent="body_or_pointer",
                    units=[by_r, by_q], grid="breakpoints", w_test={"repository": "largest", "question": 1.0})
    assert cal.pass1_map is not None and set(cal.final_map.source.values()) == {"own"}
    assert len(cal.shifts) == 4 and "map pass 1" in cal.text()
    for rule in rules:
        codes = decide(cal.final_map.u(A.z, A.span_kind()), A.t, A.s, 0.0, rule)
        for units in (by_r, by_q):
            sh = cal.shifts[(rule.name(), units.kind)]
            # alpha is the miss share of the cost rule alone (lambda 0) on half A, counted here loop by loop
            assert sh.alpha == pytest.approx(brute_miss_share(A, codes, "body_or_pointer", units.kind, units.weight,
                                                              units.within), rel=1e-12)
        # half B holds two of S2's four clusters (2 + 2 split), so the largest cluster weight there is 4
        assert cal.shifts[(rule.name(), "repository")].w_test == 4.0
    with pytest.raises(CalibError):
        level(B, cal.final_map, rules[0], "body_or_pointer", by_q)            # the level is fixed on half A
    B_overlap = CalibSet.build(half="B", family="pipeline", question_ids=[f"x{i}" for i in range(A.n_questions)],
                               cluster_ids=A.cluster_ids, kind=A.kind, never_held=A.never_held, q=A.q, z=A.z, z1=A.z1,
                               t=A.t, s=A.s, y=A.y)
    with pytest.raises(CalibError):
        calibrate(A, B_overlap, map_weight=np.ones(A.n_spans), min_questions=5, rules=rules[:1],
                  sent="body_or_pointer", units=[by_q], grid="breakpoints", w_test={"question": 1.0})


def test_m9_weights_where_settled_and_not_stated_where_not():
    rng = np.random.default_rng(42)
    # a question with n_in_unit 2 in k7 (S2): 4 x 1/2 = 2
    assert m9_question_weights(repos(), [question("gh-7/q0", "k7", "change", rng, n_in_unit=2)], ()) == \
        pytest.approx({"gh-7/q0": 2.0})
    # gh-11 shares cluster k1 with gh-1 but has p_incl 0.25: weights 2.4 and 1/(0.25 x 5/6) = 4.8 for one cluster
    rs = repos() + [Repo("gh-11", "k1", "S1", 0.25, "calib", "git", 1.0)]
    q1 = question("gh-1/q0", "k1", "change", rng)
    q11 = QuestionRead(**{**q1.__dict__, "question_id": "gh-11/q1", "repo_id": "gh-11"})
    with pytest.raises(NotStated):
        m9_cluster_weights(rs, [q1, q11], ())
