"""Upkeep off the path (piece 3a.2, unit ct-upkeep): views of keys in demand in order of worth within a budget, cold
marks, nothing else written. Hand-made journals and logs only. Each test names the wrong versions it catches."""
import json

import pytest

from store import upkeep
from store.journal import JournalStore
from store.journal_iface import FakeJournal, StoreError

T0 = "2026-12-01T10:00:00+00:00"


def t(h):
    return f"2026-12-01T{10 + h:02d}:00:00+00:00"


def write_logs(d, places=(), lookups=(), delivered=()):
    """places: hours of the places landed; lookups: [[act places]]; delivered: [(hour, [ids])]."""
    d.mkdir(parents=True, exist_ok=True)
    (d / "places.jsonl").write_text("".join(json.dumps({"place": f"P{n}", "t": t(h)}) + "\n"
                                            for n, h in enumerate(places, 1)))
    (d / "outcome.jsonl").write_text("".join(json.dumps({"places": p}) + "\n" for p in lookups))
    (d / "s1.jsonl").write_text("".join(json.dumps({"t": t(h), "delivered": ids}) + "\n" for h, ids in delivered))
    return str(d)


def f(j, claim, places, kind="finding", h=0, **kw):
    return j.file(kind=kind, claim=claim, places=places, job="job", session="s1", t=t(h), **kw)


def test_an_unconfirmed_entry_without_worth_for_cold_after_places_goes_cold_and_stays_reachable(tmp_path):
    """Wrong versions caught: a settled entry made cold; an entry with a recent repeat, witness or a later entry
    differing from it made cold; age counted in records, not places; the cold entry still in the default lists, or
    unreachable by its id, or out of the count; a repeat not warming it; cold written while frozen."""
    j = FakeJournal()
    old = f(j, "old hint", ["a.py"], handles=[("ident", "alpha")])
    rep = f(j, "repeated hint", ["a.py"])
    wit = f(j, "plain hint", ["a.py"])
    dif = f(j, "differed from", ["b.py"])
    setl = f(j, "settled one", ["b.py"])
    j.record("witnessed", setl, by="check", ref="c1", t=t(0))
    j.record("repeated", rep, job="job", session="s2", t=t(5))
    f(j, "a later one that differs", ["c.py"], h=5, differs=[dif])
    logs = write_logs(tmp_path / "log", places=range(1, 7))     # 6 places, hours 1..6
    fr = upkeep.run(j, str(tmp_path / "up-frozen"), logs, freeze=True)
    assert fr["cold"] == [] and all(j.marks(i).state != "cold" for i in j.filed_by("job"))
    r = upkeep.run(j, str(tmp_path / "up"), logs)
    assert sorted(r["cold"]) == sorted([old, wit])
    assert j.marks(old).cold and j.get(old).state == "cold"
    assert old not in j.at_place("a.py") and old not in j.with_handle("ident", "alpha")
    assert old not in [i for i, _ in j.by_words("old hint", 10)]
    assert j.get(old).claim == "old hint" and j.count() == 6               # reachable by its key; counted
    assert j.get(setl).state == "settled" and j.get(rep).state == "unconfirmed" and j.get(dif).state == "unconfirmed"
    assert {r["rec"] for r in j.records[-2:]} == {"cold"}                   # the only record upkeep writes
    j.record("repeated", old, job="job", session="s3")
    assert j.get(old).state == "unconfirmed" and old in j.at_place("a.py")
    assert upkeep.run(j, str(tmp_path / "up"), write_logs(tmp_path / "log5", places=range(1, 6)))["cold"] == []


def test_the_fold_refuses_cold_on_anything_but_an_unconfirmed_entry(tmp_path):
    """Wrong version caught: the fold takes a cold mark on a settled, contested or already cold entry."""
    j = FakeJournal()
    a, b = f(j, "settled", ["a.py"]), f(j, "hint", ["a.py"])
    j.record("witnessed", a, by="use", ref="u1")
    with pytest.raises(StoreError):
        j.record("cold", a, ref="x")
    j.record("cold", b, ref="x")
    with pytest.raises(StoreError):
        j.record("cold", b, ref="x")
    js = JournalStore(tmp_path / "home", create=True)
    e = f(js, "on disk", ["a.py"])
    js.record("cold", e, ref="x")
    assert JournalStore(tmp_path / "home").get(e).state == "cold"           # the mark is read back from the file


def test_views_only_for_keys_in_demand_in_order_of_worth_within_the_budget(tmp_path):
    """Wrong versions caught: a key nobody asks for rewritten; views in key or filing order, not worth; the budget
    ignored; a second run with nothing new rewriting views; a cold or superseded entry in a view; binding not first."""
    j = FakeJournal()
    a1, a2 = f(j, "a one", ["a.py"]), f(j, "a two", ["a.py"])
    j.record("witnessed", a2, by="check", ref="c")
    b1 = f(j, "b one", ["b.py"])
    c1 = f(j, "c one", ["c.py"])
    f(j, "nobody asks", ["z.py"])
    f(j, "a one again", ["a.py"], supersedes=[a1], because="better")
    logs = write_logs(tmp_path / "log", lookups=[["b.py"]] * 6 + [["c.py"], ["pkg/x.py"]],
                      delivered=[(1, [a2])])
    out = tmp_path / "up"
    r = upkeep.run(j, str(out), logs, budget=2)
    # worth = records touching the key x demand: b.py 1 x 6 = 6, a.py 5 x 1 = 5, c.py 1 x 1 = 1
    assert r["made"] == ["b.py", "a.py"] and r["left"] == ["c.py"] and "z.py" not in r["made"] + r["left"]
    v = json.loads((out / "views.json").read_text())["views"]
    assert [e[0] for e in v["a.py"]["entries"]][0] == a2 and a1 not in [e[0] for e in v["a.py"]["entries"]]
    assert upkeep.run(j, str(out), logs, budget=2)["made"] == ["c.py"]
    assert upkeep.run(j, str(out), logs, budget=2)["made"] == []            # nothing changed since the views
    j.record("witnessed", b1, by="use", ref="u")
    assert upkeep.run(j, str(out), logs, budget=2)["made"] == ["b.py"]
    assert c1


def test_a_changed_view_queues_the_keys_its_entries_point_at(tmp_path):
    """Wrong version caught: dependants found through the entries' pointers are never queued (a key with no demand of
    its own stays unviewed although the view resting on it changed)."""
    j = FakeJournal()
    old = f(j, "the old rule", ["lib/"])
    f(j, "a rule that differs", ["app.py"], differs=[old])
    logs = write_logs(tmp_path / "log", lookups=[["app.py"]])
    r = upkeep.run(j, str(tmp_path / "up"), logs)
    assert r["made"] == ["app.py", "lib/"]


def test_the_same_inputs_give_the_same_views(tmp_path, monkeypatch):
    """Wrong versions caught: views depending on set or dict order, on the clock, or on the run's folder; the hash of a
    trace item that differs from the map not found."""
    import lookup.steps

    def build(root):
        j = FakeJournal()
        for n in range(12):
            f(j, f"entry {n}", [f"m{n % 4}.py", "pkg/"],
              trace=[__import__("lookup").Trace(path=f"m{n % 4}.py", hash="h-old", span=None)])
        return j, write_logs(root / "log", lookups=[[f"m{n}.py"] for n in range(4)] * 2)
    maps = {"blobs": {"m0.py": "h-old", "m1.py": "h-new"}, "stable_hash": {}}
    monkeypatch.setattr(lookup.steps, "cached", lambda con, name: maps[name])
    outs = []
    for k in ("x", "y"):
        j, logs = build(tmp_path / k)
        upkeep.run(j, str(tmp_path / k / "up"), logs, con=object())
        outs.append((tmp_path / k / "up" / "views.json").read_text())
    assert outs[0] == outs[1]
    v = json.loads(outs[0])["views"]
    assert v["m0.py"]["stale"] == {} and set(v["m1.py"]["stale"]) and all(x == ["m1.py"] for x in v["m1.py"]["stale"].values())
