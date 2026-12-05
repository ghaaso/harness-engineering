"""J9 step 5 (unit ct-lookup-b): the untrained score, J10's cut, J11's slot and its fall-back, the outcome log.
Each invariant has a test a plausible wrong version fails (NOTES-1.1b.md, "Tests"). Hand-made Lookup values only.
Run in ctree-counts:1 with in-image.sh."""
import datetime as dt
import json
import math

import pytest

from lookup import Candidate, Entry, Lookup, Question
from lookup.deliver import MISS_TOKENS, deliver, headline, untrained, whole
from lookup.scrub import Scrubber

T = dt.datetime(2026, 12, 5, 12, 0, tzinfo=dt.timezone.utc)
Q = Question(kind="place", text="", time=T, path="pkg/a.py", places=("pkg/a.py",))
NO_ENV = Scrubber(())


def ent(i, *, kind="finding", state="settled", claim=None, body="", routes=("place",), distance="place", labels=(),
        not_when=(), **feats):
    e = Entry(i, kind=kind, state=state, claim=claim or f"claim of {i}", body=body, places=("pkg/a.py",),
              not_when=tuple(not_when))
    return Candidate("entry", i, "pkg/a.py", frozenset(routes), distance, dict(feats), tuple(labels), e)


def span(i, distance="neighbour", labels=(), **feats):
    return Candidate("span", i, i.split("#")[0], frozenset(feats), distance, dict(feats), tuple(labels), None, "h")


def hint(i, distance="beyond", **feats):
    feats = feats or {"coverage": 0.4}
    return ent(i, state="unconfirmed", labels=("hint",), routes=("prose",), distance=distance, **feats)


BIND = (ent("r1", kind="ruling", body="never call x() from y()\n" * 5),
        ent("d1", kind="decision", body="we keep the old schema\n" * 5))


# ---------------------------------------------------------------- binding: never scored, never cut

def test_binding_comes_first_whatever_the_others_score():
    strong = span("pkg/b.py#function:f", distance="place", E=1.0, L=9.0, H=1.0, G=3.0, P=1.0)
    pk = deliver(Lookup(Q, binding=BIND, others=(strong,)), scrubber=NO_ENV)
    assert [i.id for i in pk.items] == ["r1", "d1", strong.id]
    assert [i.form for i in pk.items] == ["whole", "whole", "headline"]
    assert pk.outcome["offered"][0]["score"] is None and pk.outcome["offered"][1]["score"] is None


def test_binding_that_does_not_fit_goes_whole_to_overflow_never_cut():
    first = len(whole(BIND[0])) + 80          # room for the header and the first, not the second
    for budget in range(0, first + len(whole(BIND[1])) + 120, 7):
        pk = deliver(Lookup(Q, binding=BIND, others=(hint("o1"),)), budget_chars=budget, scrubber=NO_ENV)
        assert len(pk.text) <= budget
        for c in BIND:
            sent = [i for i in pk.items if i.id == c.id]
            over = [t for i, t in pk.overflow if i == c.id]
            assert len(sent) + len(over) == 1, (budget, c.id)
            if sent:
                assert sent[0].form == "whole" and whole(c) in pk.text
            else:
                assert over == [whole(c)]
        if pk.overflow:
            assert "o1" not in [i.id for i in pk.items]     # no headline while a binding entry waits
            assert "o1" in pk.left


def test_the_slot_never_sees_a_binding_entry():
    seen = []

    def slot(q, cands):
        seen.extend(c.id for c in cands)
        return [0.9] * len(cands)

    deliver(Lookup(Q, binding=BIND, others=(hint("o1"), span("pkg/b.py#function:f", L=1.0))), slot=slot,
            scrubber=NO_ENV)
    assert seen == ["o1", "pkg/b.py#function:f"]


# ---------------------------------------------------------------- the budget

def test_the_budget_is_never_exceeded_even_when_the_scrubber_lengthens_a_line():
    # "key=abcd" becomes "key=<secret>": a line measured before it is scrubbed would overrun the budget
    others = tuple(hint(f"o{i:02}", claim=f"set api_key=ab{i:02} then retry") for i in range(30))
    for budget in range(0, 1500, 13):
        pk = deliver(Lookup(Q, binding=BIND[:1], others=others), budget_chars=budget, scrubber=NO_ENV)
        assert len(pk.text) <= budget, budget
        assert "api_key=<secret>" in pk.text or not any(i.form == "headline" for i in pk.items)


def test_a_long_headline_is_left_and_shorter_ones_after_it_still_go():
    long = hint("o1", claim="word " * 400, coverage=0.9)
    short = hint("o2", coverage=0.1)
    pk = deliver(Lookup(Q, others=(long, short)), budget_chars=300, scrubber=NO_ENV)
    assert [i.id for i in pk.items] == ["o2"] and pk.left == ("o1",)


# ---------------------------------------------------------------- the untrained score (hand-worked)

def test_untrained_score_is_rank_fusion_over_the_candidates_features():
    a = span("a.py#function:a", E=1.0, L=5.0)       # E rank 1, L rank 1: 1/61 + 1/61
    b = span("b.py#function:b", L=3.0)              # L rank 2: 1/62
    c = ent("c", state="unconfirmed", routes=("ctx", "prose"), distance="beyond", coverage=0.5)  # exact 1, cov 1
    d = hint("d", coverage=0.5)                     # coverage tied with c at rank 1.5: 1/61.5
    s = untrained((a, b, c, d))
    assert math.isclose(s[0], 2 / 61) and math.isclose(s[1], 1 / 62)
    assert math.isclose(s[2], 1 / 61 + 1 / 61.5) and math.isclose(s[3], 1 / 61.5)


def test_order_is_distance_then_score():
    near_weak = span("n.py#function:n", distance="place", L=1.0)
    far_strong = span("f.py#function:f", distance="beyond", E=1.0, L=9.0)
    mid = hint("m", distance="neighbour", coverage=0.2)
    pk = deliver(Lookup(Q, others=(far_strong, mid, near_weak)), scrubber=NO_ENV)
    assert [i.id for i in pk.items] == [near_weak.id, "m", far_strong.id]
    assert all(o["score"] > 0 for o in pk.outcome["offered"])


# ---------------------------------------------------------------- the slot and its fall-back

OTHERS = (hint("o1", coverage=0.9), hint("o2", coverage=0.5), span("pkg/b.py#function:f", L=1.0))


@pytest.mark.parametrize("slot, why", [
    (None, None),
    (lambda q, c: None, "not admitted"),
    (lambda q, c: 1 / 0, "failed: ZeroDivisionError"),
    (lambda q, c: [0.5], "bad output"),
    (lambda q, c: [0.5, float("nan"), 0.5], "bad output"),
    (lambda q, c: [0.5, 1.5, 0.5], "bad output"),
    (lambda q, c: [0.5, -0.1, 0.5], "bad output"),
])
def test_the_slot_falls_back_to_the_untrained_path(slot, why):
    base = deliver(Lookup(Q, binding=BIND[:1], others=OTHERS), scrubber=NO_ENV)
    pk = deliver(Lookup(Q, binding=BIND[:1], others=OTHERS), slot=slot, scrubber=NO_ENV)
    assert pk.text == base.text and pk.items == base.items
    assert pk.outcome["scorer"] == "untrained" and pk.outcome["slot"] == why
    assert all(o["chance"] is None for o in pk.outcome["offered"])


def test_an_admitted_slot_orders_by_its_chance_and_both_scores_are_logged():
    pk = deliver(Lookup(Q, others=OTHERS), slot=lambda q, c: [0.2, 0.3, 0.9], scrubber=NO_ENV)
    assert pk.outcome["scorer"] == "slot"
    order = [i.id for i in pk.items]
    assert order.index("o2") < order.index("o1")       # same distance: by chance, not by the untrained score
    rows = {o["id"]: o for o in pk.outcome["offered"]}
    assert rows["o1"]["chance"] == 0.2 and rows["o1"]["score"] > rows["o2"]["score"]


def test_j10_rule_cuts_what_is_not_worth_its_residence():
    # p * M >= t * w: a headline of t tokens is sent for w calls only when p * MISS_TOKENS covers it
    t = max(1, len(headline(OTHERS[0])) // 4)
    p_edge = t * 10 / MISS_TOKENS
    pk = deliver(Lookup(Q, others=OTHERS[:1]), slot=lambda q, c: [p_edge * 0.99], calls_left=10, scrubber=NO_ENV)
    assert pk.items == () and pk.outcome["offered"][0]["form"] == "cut"
    pk = deliver(Lookup(Q, others=OTHERS[:1]), slot=lambda q, c: [min(1.0, p_edge * 1.01)], calls_left=10,
                 scrubber=NO_ENV)
    assert [i.form for i in pk.items] == ["headline"]


# ---------------------------------------------------------------- scrubbed fields only

def test_the_text_and_the_record_hold_only_scrubbed_text():
    secret = "s3cr3t-VALUE-42xyz"
    scrub = Scrubber([secret])
    # 1.1a scrubs claim, body and discriminators at return, but a label's text and a path are its raw ones
    b = ent("r1", kind="ruling", labels=(f"not_when:deploy with {secret}",), body="ok")
    o = hint("o1")
    o = Candidate(o.what, o.id, f"cfg/{secret}.py", o.routes, o.distance, o.features, (f"stale:cfg/{secret}.py",),
                  o.entry)
    s = span(f"cfg/{secret}.py#function:f", L=1.0)
    pk = deliver(Lookup(Q, binding=(b,), others=(o, s)), scrubber=scrub)
    assert len(pk.items) == 3
    assert secret not in pk.text and "<secret>" in pk.text
    assert secret not in json.dumps(pk.outcome)


# ---------------------------------------------------------------- the outcome log

def test_the_log_gets_one_record_per_delivery_with_what_tells_use_later(tmp_path):
    path = tmp_path / "outcome.jsonl"
    lk = Lookup(Q, binding=BIND[:1], others=OTHERS, dropped=(("x", "held"),))
    deliver(lk, log=str(path), session="sess-1", scrubber=NO_ENV)
    deliver(lk, log=str(path), budget_chars=200, session="sess-1", scrubber=NO_ENV)
    recs = [json.loads(x) for x in path.read_text().splitlines()]
    assert len(recs) == 2 and recs[0]["id"] != recs[1]["id"]
    r = recs[1]
    assert r["session"] == "sess-1" and r["time"].startswith("2026-12-05T12:00") and r["path"] == "pkg/a.py"
    assert r["budget_chars"] == 200 and r["set_points"]["score_floor"] is None
    assert {o["form"] for o in r["offered"]} <= {"whole", "headline", "left", "overflow", "cut"}
    assert {o["id"] for o in r["offered"]} == {"r1", "o1", "o2", "pkg/b.py#function:f"}
    for o in r["offered"]:
        assert o["file"] and o["distance"] and "routes" in o and "features" in o
    assert math.isclose(r["margin"], 0.4)              # KS 4.1 step 4c: top coverage minus the second
