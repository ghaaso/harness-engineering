"""The plan and the drop order against the spec's changes for mb-POD (spec "Changes to the unit list"): the 3:40
encoding and the 4:20 refit cover the merge-fit group (M2); the hybrid scores the validation lists before the reader's
last reading (M10); the reference drops last (M7); model B starts beside the hybrid and never in the drop order (M3);
CP 324-327's order and its condition; the queue (CP M8) taken once per item."""
import os
import threading
import time

import pytest
from hypothesis import given, settings, strategies as st

from conftest import toy, toy_plan, plain_mps
from pod import constants as K
from pod import first20 as F
from pod import plan as P
from pod.scheduler import CardRunner
from pod.watchdog import read_journal

MODEL = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PLAN = P.load(os.path.join(MODEL, "pod", "plan-card-run.json"))
J = PLAN["jobs"]


def test_encoding_at_3_40_and_refit_at_4_20_cover_the_merge_fit_group():
    enc = J["c1_reencode"]
    assert (enc["start_min"], enc["end_min"]) == (220, 260)          # 3:40-4:20
    assert {"validation", "merge_fit", "calibration"} <= set(enc["groups"])
    ref = J["cpu_merge_refit"]
    assert (ref["start_min"], ref["end_min"], ref["card"]) == (260, 300, "cpu")   # 4:20-5:00 on the processors
    assert "merge_fit" in ref["groups"] and "c1_reencode" in ref["after"]
    # the tuned shortlists the final readings of cards 1 and 3 read come from the refit (CP 194, M3)
    assert "cpu_merge_refit" in J["c1_final_read"]["after"] and "cpu_merge_refit" in J["c3_final_read"]["after"]


def test_hybrid_and_model_b_score_the_validation_lists_before_the_readers_last_reading():
    last = J["c2_final_read"]
    assert {"hybrid_score_val", "model_b_score_val"} <= set(last["after"])
    assert P.lane_predecessor(PLAN, "hybrid_score_val") == "hybrid"
    assert P.lane_predecessor(PLAN, "model_b_score_val") == "model_b"
    assert J["hybrid_score_val"]["end_min"] <= last["start_min"] == 450


def test_model_b_starts_beside_the_hybrid_and_is_never_in_the_drop_order():
    hb, mb = J["hybrid"], J["model_b"]
    assert hb["card"] == mb["card"] == "2"
    assert hb["lane"] != mb["lane"]                                 # two lanes: at the same moment, not after
    assert P.lane_predecessor(PLAN, "hybrid") is None and P.lane_predecessor(PLAN, "model_b") is None
    assert hb["start_min"] == mb["start_min"] == K.JOBS_FROM_MIN
    assert "model_b" not in K.DROP_ORDER
    for n in K.NEVER_DROPPED_NAMED:
        assert n not in K.DROP_ORDER


def test_the_drop_order_is_cps_with_the_reference_last():
    assert K.DROP_ORDER == ("arm_kinds_merged", "arm_no_gate", "arm_no_exact_columns", "arm_no_marks", "arm_bridge",
                            "arm_bias_removed", "big_hybrid", "reference")
    # every arm of the plan (a small job other than the hybrid, model B and their scoring) is in the order
    arms = {n for n, j in J.items() if j["lane_kind"] == "small"} - {"hybrid", "model_b", "hybrid_score_val",
                                                                    "model_b_score_val"}
    assert arms == set(K.DROP_ORDER)


def test_nothing_drops_at_or_above_half_the_planning_speed():
    assert F.plan_drops(0.5, lambda d: False) == []
    assert F.plan_drops(2.0, lambda d: False) == []


def test_drops_in_order_until_the_rest_fits():
    # fits once three arms are gone: the first three of CP's order go, nothing else
    assert F.plan_drops(0.4, lambda d: len(d) >= 3) == ["arm_kinds_merged", "arm_no_gate", "arm_no_exact_columns"]
    # only fits with everything gone: the reference is the last to go
    assert F.plan_drops(0.1, lambda d: len(d) == len(K.DROP_ORDER))[-1] == "reference"
    with pytest.raises(RuntimeError):
        F.plan_drops(0.1, lambda d: False)
    # an arm whose segment has too few validation questions drops first (spec M7)
    assert F.plan_drops(0.4, lambda d: len(d) >= 2, too_few=["arm_no_marks"]) == ["arm_no_marks", "arm_kinds_merged"]
    with pytest.raises(ValueError):
        F.plan_drops(0.4, lambda d: True, too_few=["model_b"])


@settings(max_examples=200, deadline=None)
@given(ratio=st.floats(min_value=0, max_value=3), need=st.integers(min_value=0, max_value=len(K.DROP_ORDER)),
       too_few=st.lists(st.sampled_from(K.DROP_ORDER), unique=True, max_size=3))
def test_property_drops_are_a_prefix_of_the_order_and_never_touch_model_b(ratio, need, too_few):
    d = F.plan_drops(ratio, lambda s: len(s) >= need, too_few)
    order = list(too_few) + [a for a in K.DROP_ORDER if a not in too_few]
    assert d == order[:len(d)]
    assert not set(d) & ({"model_b"} | set(K.NEVER_DROPPED_NAMED))
    if ratio >= 0.5:
        assert d == []
    else:
        assert len(d) == need


def test_small_lanes_fit_worked_by_hand():
    plan = toy_plan([{"card": "1", "kind": "small", "jobs": [{"name": "a", "start_min": 20, "end_min": 100},
                                                            {"name": "b", "start_min": 20, "end_min": 150}]}],
                    pod_end_min=200, jobs_from_min=20)
    # from 0:20: a takes 50 (ends 70 <= 100), b takes 70 (ends 140 <= 150): fits
    assert F.small_lanes_fit(plan, {"a": 50, "b": 70}, set())
    # b takes 90: ends 160 > 150: does not fit; dropping a lets b end at 110
    assert not F.small_lanes_fit(plan, {"a": 50, "b": 90}, set())
    assert F.small_lanes_fit(plan, {"a": 50, "b": 90}, {"a"})
    with pytest.raises(ValueError):
        F.small_lanes_fit(plan, {"a": 50}, set())


def test_a_job_waits_for_its_after_jobs_on_another_card(tmp_path):
    """The reader's last reading (card 1 here) starts only after the scoring job on card 2 has ended."""
    state = str(tmp_path / "run")
    plain_mps(state)
    plan = toy_plan([
        {"card": "1", "kind": "main", "jobs": [{"name": "final_read", "start_min": 0, "end_min": 100,
                                                "after": ["score_val"]}]},
        {"card": "2", "kind": "small", "jobs": [{"name": "score_val", "start_min": 0, "end_min": 100}]}])
    cmds = {"final_read": {"argv": toy("--steps", 2, "--step-s", 0.01)},
            "score_val": {"argv": toy("--steps", 10, "--step-s", 0.05)}}
    out = {}
    t1 = threading.Thread(target=lambda: out.update(c1=CardRunner(plan, cmds, "1", state, minute_s=1, poll_s=0.05,
                                                                  heartbeat_timeout_s=5).run()))
    t1.start()
    time.sleep(0.2)
    out["c2"] = CardRunner(plan, cmds, "2", state, minute_s=1, poll_s=0.05, heartbeat_timeout_s=5).run()
    t1.join(30)
    assert out["c1"]["final_read"]["state"] == "done" and out["c2"]["score_val"]["state"] == "done"
    j1 = read_journal(os.path.join(state, "journal", "card-1.jsonl"))
    j2 = read_journal(os.path.join(state, "journal", "card-2.jsonl"))
    score_end = [r["t"] for r in j2 if r["ev"] == "end" and r["job"] == "score_val"][0]
    read_start = [r["t"] for r in j1 if r["ev"] == "start" and r["job"] == "final_read"][0]
    assert read_start >= score_end


def test_a_dropped_job_never_runs(tmp_path):
    state = str(tmp_path / "run")
    plain_mps(state)
    open(os.path.join(state, "dropped.json"), "w").write('["arm"]')
    plan = toy_plan([{"card": "1", "kind": "small", "jobs": [{"name": "arm", "start_min": 0, "end_min": 100}]}])
    res = CardRunner(plan, {"arm": {"argv": toy("--steps", 2)}}, "1", state, minute_s=1, poll_s=0.05,
                     heartbeat_timeout_s=5).run()
    assert res["arm"]["state"] == "dropped"
    assert not [r for r in read_journal(os.path.join(state, "journal", "card-1.jsonl")) if r["ev"] == "start"]


def test_two_free_cards_take_each_queue_item_once(tmp_path):
    state = str(tmp_path / "run")
    plain_mps(state)
    plan = toy_plan([{"card": "1", "kind": "main", "jobs": []}, {"card": "2", "kind": "main", "jobs": []}],
                    queue=[{"name": f"q{i}"} for i in range(4)] + [{"name": "q_unwanted"}])
    py = toy("--steps", 1)[0]
    cmds = {f"q{i}": {"argv": toy("--steps", 3, "--step-s", 0.05)} for i in range(4)}
    cmds["q_unwanted"] = {"argv": toy("--steps", 1), "when": [py, "-c", "import sys; sys.exit(1)"]}
    ts = [threading.Thread(target=CardRunner(plan, cmds, c, state, minute_s=1, poll_s=0.05, heartbeat_timeout_s=5).run)
          for c in ("1", "2")]
    for t in ts:
        t.start()
    for t in ts:
        t.join(60)
    starts = [r["job"] for c in ("1", "2") for r in read_journal(os.path.join(state, "journal", f"card-{c}.jsonl"))
              if r["ev"] == "start"]
    assert sorted(starts) == ["q0", "q1", "q2", "q3"]               # each once, none twice, the unwanted one never
    from pod.scheduler import ended
    assert ended(state, "q_unwanted")["state"] == "not_wanted"


def test_plan_errors_are_raised():
    with pytest.raises(P.PlanError):
        toy_plan([{"card": "1", "kind": "main", "jobs": [{"name": "a", "start_min": 0, "end_min": 9, "after": ["b"]},
                                                        {"name": "b", "start_min": 0, "end_min": 9}]}])  # a cycle
    with pytest.raises(P.PlanError):
        toy_plan([{"card": "1", "kind": "main", "jobs": [{"name": "a", "start_min": 0, "end_min": 9, "after": ["x"]}]}])
    with pytest.raises(P.PlanError):
        P.load_commands(PLAN, {}, names=["c1_retriever"])         # a job without a command is refused
