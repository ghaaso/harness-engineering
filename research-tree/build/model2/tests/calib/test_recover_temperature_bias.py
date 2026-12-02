"""A known T and b per kind recovered from made-up logits (spec M12 point 1; inventory C27; the row's check).

Breaks caught: one pair for all kinds; T and b swapped or b's sign turned; the pooled pair given to a kind with enough
questions, or a kind's own pair fitted from too few; the fit run on half B; a pair returned where none is
identifiable; the weights ignored. The standard errors come from the Fisher information computed here at the true
pair, not from the fit.

The weight property uses Hypothesis (from the build's list), after the property-based-testing skill of Trail of Bits
(trailofbits/skills, CC-BY-SA-4.0)."""
import numpy as np
import pytest
from hypothesis import given, settings, strategies as st
from scipy.special import expit

from filefind.calib.costs import CalibError
from filefind.calib.data import KINDS, CalibSet
from filefind.calib.tempmap import TempMap, fit_map, fit_pair

TRUE = {"change": (2.0, 1.0), "issue": (0.5, -0.5), "error": (1.25, 2.0)}


def made_up(rng, spec, half="A", pass1=None):
    """spec {kind: (T, b, questions, spans per question)}; z ~ N(0, 2^2); y ~ Bernoulli(sigmoid((z - b)/T)).
    pass1 {kind: (T, b)}: pass-1 logits with their own pair, read for the even spans only (NaN for the odd)."""
    qids, cids, kinds, q, z, y, z1 = [], [], [], [], [], [], []
    for kind, (T, b, nq, per) in spec.items():
        for _ in range(nq):
            i = len(qids)
            qids.append(f"c{i}/q{i}")
            cids.append(f"c{i}")
            kinds.append(kind)
            zz = rng.normal(0.0, 2.0, per)
            yy = rng.random(per) < expit((zz - b) / T)
            q += [i] * per
            z.append(zz)
            y.append(yy)
            if pass1 is not None:
                T1, b1 = pass1[kind]
                # the pass-1 logit of a span with label yy: drawn so that sigmoid((z1 - b1)/T1) is calibrated for it
                zz1 = rng.normal(0.0, 2.0, per)
                yy1 = rng.random(per) < expit((zz1 - b1) / T1)
                zz1 = np.where(np.arange(per) % 2 == 0, zz1, np.nan)
                y[-1] = np.where(np.arange(per) % 2 == 0, yy1, yy)
                z1.append(zz1)
    return CalibSet.build(half=half, family="graph" if pass1 is None else "pipeline", question_ids=qids,
                          cluster_ids=cids, kind=kinds, never_held=np.zeros(len(qids), np.int64),
                          q=np.array(q), z=np.concatenate(z), z1=None if pass1 is None else np.concatenate(z1),
                          t=np.full(len(q), 100.0), s=np.full(len(q), 10.0), y=np.concatenate(y))


def fisher_se(z, T, b):
    """Standard errors of (T, b) at the true pair: I = sum p(1-p) [z^2 z; z 1] in (a, c) = (1/T, -b/T), then the
    delta method with dT/da = -T^2, dT/dc = 0, db/da = -b T, db/dc = -T."""
    a, c = 1.0 / T, -b / T
    p = expit(a * z + c)
    v = p * (1 - p)
    info = np.array([[(v * z * z).sum(), (v * z).sum()], [(v * z).sum(), v.sum()]])
    J = np.array([[-T * T, 0.0], [-b * T, -T]])
    cov = J @ np.linalg.inv(info) @ J.T
    return np.sqrt(np.diag(cov))


def test_each_kind_recovers_its_own_pair():
    rng = np.random.default_rng(27)
    cs = made_up(rng, {k: (T, b, 100, 200) for k, (T, b) in TRUE.items()})      # 20,000 spans per kind
    tmap = fit_map(cs, stage="final", span_weight=np.ones(cs.n_spans), min_questions=50)
    ks = cs.span_kind()
    for code, kind in enumerate(KINDS):
        T, b = TRUE[kind]
        se_T, se_b = fisher_se(cs.z[ks == code], T, b)
        Th, bh = tmap.pairs[kind]
        assert tmap.source[kind] == "own"
        assert abs(Th - T) <= 4 * se_T, (kind, Th, T, se_T)
        assert abs(bh - b) <= 4 * se_b, (kind, bh, b, se_b)
    # p by hand: z 3 with change's true pair (T 2, b 1): sigmoid((3 - 1)/2) = sigmoid(1) = 0.7310585786
    given_map = TempMap(stage="final", pairs=TRUE, source={k: "given" for k in KINDS})
    assert given_map.p(np.array([3.0]), "change")[0] == pytest.approx(0.7310585786, abs=1e-10)
    assert TempMap.from_json(tmap.to_json()).pairs == tmap.pairs


def test_a_kind_with_too_few_questions_takes_the_pooled_pair():
    # change and issue: 60 questions each at (T 1, b 0); error: 3 questions at (T 0.3, b 3).
    rng = np.random.default_rng(28)
    cs = made_up(rng, {"change": (1.0, 0.0, 60, 300), "issue": (1.0, 0.0, 60, 300), "error": (0.3, 3.0, 3, 400)})
    w = np.ones(cs.n_spans)
    pooled = fit_map(cs, stage="final", span_weight=w, min_questions=10)
    assert pooled.source == {"change": "own", "issue": "own", "error": "pooled"}
    T, b = pooled.pairs["error"]
    assert abs(T - 1.0) < 0.1 and abs(b) < 0.15            # 36,000 spans at (1, 0) against 1,200 of error's
    own = fit_map(cs, stage="final", span_weight=w, min_questions=3)
    assert own.source["error"] == "own"
    T, b = own.pairs["error"]
    assert abs(T - 0.3) < 0.1 and abs(b - 3.0) < 0.3


def test_pass_one_map_for_the_pipeline_only():
    rng = np.random.default_rng(29)
    cs = made_up(rng, {k: (T, b, 60, 300) for k, (T, b) in TRUE.items()},
                 pass1={k: (1.0, 0.0) for k in KINDS})
    m1 = fit_map(cs, stage="pass1", span_weight=np.ones(cs.n_spans), min_questions=10)
    for kind in KINDS:          # 9,000 pass-1 spans per kind at (1, 0)
        T, b = m1.pairs[kind]
        assert abs(T - 1.0) < 0.15 and abs(b) < 0.15, (kind, T, b)
    graph = made_up(rng, {k: (T, b, 5, 50) for k, (T, b) in TRUE.items()})
    with pytest.raises(CalibError):
        fit_map(graph, stage="pass1", span_weight=np.ones(graph.n_spans), min_questions=1)


def test_half_b_is_refused():
    rng = np.random.default_rng(30)
    cs = made_up(rng, {k: (T, b, 5, 50) for k, (T, b) in TRUE.items()}, half="B")
    with pytest.raises(CalibError):
        fit_map(cs, stage="final", span_weight=np.ones(cs.n_spans), min_questions=1)


@pytest.mark.parametrize("z,y", [
    ([-1.0, 0.0, 1.0], [True, True, True]),                 # one label only
    ([-2.0, -1.0, 1.0, 2.0], [False, False, True, True]),   # separated: T -> 0
    ([-2.0, -1.0, 1.0, 2.0], [True, True, False, False]),   # separated in reverse
    ([-2.0, -1.0, 0.0, 1.0, 2.0, 3.0], [True, True, False, True, False, False]),   # overlapping, slope < 0
])
def test_not_identifiable_raises(z, y):
    with pytest.raises(CalibError):
        fit_pair(np.array(z), np.array(y), np.ones(len(z)))


# anchors keep every drawn case overlapping with a positive slope: needed at -1, 1, 2, 3; not needed at -3, -2, 0, 1.5
AZ = [-1.0, 1.0, 2.0, 3.0, -3.0, -2.0, 0.0, 1.5]
AY = [True, True, True, True, False, False, False, False]


@settings(max_examples=60, deadline=None)
@given(extra=st.lists(st.tuples(st.floats(-4, 4), st.booleans()), max_size=20), pick=st.integers(0, 27))
def test_weight_two_equals_a_duplicated_row(extra, pick):
    z = np.array(AZ + [e[0] for e in extra])
    y = np.array(AY + [e[1] for e in extra])
    i = pick % len(z)
    w = np.ones(len(z))
    w[i] = 2.0
    try:
        weighted = fit_pair(z, y, w)
    except CalibError:
        with pytest.raises(CalibError):
            fit_pair(np.append(z, z[i]), np.append(y, y[i]), np.ones(len(z) + 1))
        return
    duplicated = fit_pair(np.append(z, z[i]), np.append(y, y[i]), np.ones(len(z) + 1))
    assert weighted == pytest.approx(duplicated, rel=1e-5, abs=1e-6)
