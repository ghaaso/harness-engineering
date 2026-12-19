"""The delivery's interface (unit ct-deliver-iface): `deliver(lookup, *, budget_chars, slot, log) -> Pack`, the Pack and
its items. Hand-made Lookup values only. Run in ctree-counts:1 with in-image.sh."""
import dataclasses
import datetime as dt
import inspect
import json

from lookup import Candidate, Entry, Lookup, Question
from lookup.deliver import BUDGET_CHARS, Item, Pack, deliver

T = dt.datetime(2026, 12, 5, 12, 0, tzinfo=dt.timezone.utc)
Q = Question(kind="place", text="", time=T, path="pkg/a.py", places=("pkg/a.py",))


def ent(i, *, kind="finding", state="settled", claim=None, body="", routes=("place",), distance="place", labels=(),
        **feats):
    e = Entry(i, kind=kind, state=state, claim=claim or f"claim of {i}", body=body, places=("pkg/a.py",))
    return Candidate("entry", i, "pkg/a.py", frozenset(routes), distance, dict(feats), tuple(labels), e)


def span(i, file="pkg/b.py", distance="neighbour", **feats):
    return Candidate("span", i, file, frozenset(feats or {"L": 1.0}), distance, dict(feats or {"L": 1.0}), (), None,
                     "h" + i)


def test_the_signature_is_the_fixed_one():
    p = inspect.signature(deliver).parameters
    assert list(p)[0] == "lookup"
    for name, default in (("budget_chars", 10000), ("slot", None), ("log", None)):
        assert p[name].kind is inspect.Parameter.KEYWORD_ONLY and p[name].default == default
    assert BUDGET_CHARS == 10000
    assert {"text", "items", "outcome"} <= {f.name for f in dataclasses.fields(Pack)}
    assert {"id", "what", "form", "chars"} <= {f.name for f in dataclasses.fields(Item)}


def test_nothing_to_deliver_is_an_empty_pack():
    pk = deliver(Lookup(Q))
    assert pk.text == "" and pk.items == ()
    assert pk.outcome["offered"] == []


def test_binding_whole_and_first_then_headlines():
    b = ent("r1", kind="ruling", body="never call x() from y")
    o = ent("o1", state="unconfirmed", body="BODY-NOT-SENT", labels=("hint",), routes=("prose",), distance="beyond",
            coverage=0.5)
    pk = deliver(Lookup(Q, binding=(b,), others=(o, span("pkg/b.py#function:f"))))
    assert "never call x() from y" in pk.text and "BODY-NOT-SENT" not in pk.text
    assert [(i.id, i.form) for i in pk.items][0] == ("r1", "whole")
    assert {(i.id, i.form) for i in pk.items[1:]} == {("o1", "headline"), ("pkg/b.py#function:f", "headline")}
    assert pk.text.index("never call x()") < pk.text.index("claim of o1")
    for it in pk.items:
        assert it.chars > 0


def test_the_budget_is_never_exceeded_and_what_is_left_is_counted():
    others = tuple(ent(f"o{i:02}", state="unconfirmed", labels=("hint",), routes=("prose",), distance="beyond",
                       coverage=0.5) for i in range(40))
    pk = deliver(Lookup(Q, others=others), budget_chars=600)
    assert len(pk.text) <= 600
    sent = [i.id for i in pk.items]
    assert 0 < len(sent) < 40
    assert sum(i.chars for i in pk.items) <= 600
    forms = {o["id"]: o["form"] for o in pk.outcome["offered"]}
    assert all(forms[i] == "headline" for i in sent)
    assert sum(1 for f in forms.values() if f == "left") == 40 - len(sent)
    assert str(40 - len(sent)) in pk.text.splitlines()[-1]


def test_the_record_is_json_and_goes_to_the_log(tmp_path):
    path = tmp_path / "outcome.jsonl"
    b = ent("r1", kind="ruling")
    pk = deliver(Lookup(Q, binding=(b,), others=(span("pkg/b.py#function:f"),), dropped=(("x", "held"),)),
                 log=str(path))
    rec = json.loads(path.read_text().splitlines()[-1])
    assert rec == json.loads(json.dumps(pk.outcome))
    assert rec["kind"] == "place" and rec["path"] == "pkg/a.py" and rec["time"].startswith("2026-12-05T12:00")
    assert [(o["id"], o["form"]) for o in rec["offered"]] == [("r1", "whole"), ("pkg/b.py#function:f", "headline")]
    assert rec["dropped"] == [["x", "held"]]
