"""Promotion (piece 3a.2, unit ct-promote): only settled entries, one a step, under the tier's budget, the least
earning leaving; demoted when due or contested; nothing promoted while frozen. Hand-made journals and logs only.
Each test names the wrong versions it catches."""
import json

from store import promote
from store.journal_iface import FakeJournal


def logs(d, by_session):
    """by_session: {session: [ids delivered]}; session names hold a '-' as the hook's do."""
    d.mkdir(parents=True, exist_ok=True)
    for s, ids in by_session.items():
        (d / f"{s}.jsonl").write_text(json.dumps({"t": "2026-12-01T10:00:00+00:00", "delivered": ids}) + "\n")
    (d / "outcome.jsonl").write_text(json.dumps({"delivered": ids}) + "\n")      # not a session: never counted
    return str(d)


def f(j, claim, kind="convention", body="", **kw):
    return j.file(kind=kind, claim=claim, places=["a.py"], job="j", session="s", body=body, **kw)


def test_only_settled_entries_one_a_step_and_never_while_frozen(tmp_path):
    """Wrong versions caught: an unconfirmed, contested, due or superseded entry promoted (an owner's ruling that is due
    or marked against included: its state stays settled); several in one step; promotion by frequency without the
    settled rule; a promotion while frozen; an entry delivered in one session only promoted."""
    j = FakeJournal()
    good, good2, hint, cont, due, rul, once = (f(j, c) for c in ("good", "good two", "hint", "contested", "due",
                                                                 "ruling marked", "once"))
    for i in (good, good2, cont, due, once):
        j.record("witnessed", i, by="check", ref=f"c-{i}")
    j.record("against", cont, by="check", ref="x", because="failed")
    j.record("invalidated", due, cause="trace", ref="changed")
    j.record("witnessed", rul, by="owner", ref="o")
    j.record("against", rul, by="lens", ref="l", because="disagrees")
    lg = logs(tmp_path / "log", {"s-1": [good, good2, hint, cont, due, rul, once], "s-2": [good, good2, hint, cont,
                                                                                         due, rul, good]})
    out = str(tmp_path / "up")
    assert promote.step(j, out, lg, freeze=True)["promoted"] == []
    r1 = promote.step(j, out, lg)
    r2 = promote.step(j, out, lg)
    assert r1["promoted"] == [good] and r2["promoted"] == [good2] and r2["general"] == [good, good2]
    assert promote.step(j, out, lg)["promoted"] == []


def test_demoted_when_due_or_contested_even_while_frozen(tmp_path):
    """Wrong versions caught: a promoted entry kept after it went due or contested; demotion skipped while frozen."""
    j = FakeJournal()
    a, b = f(j, "a"), f(j, "b")
    for i in (a, b):
        j.record("witnessed", i, by="use", ref=f"u-{i}")
    lg = logs(tmp_path / "log", {"s-1": [a, b], "s-2": [a, b]})
    out = str(tmp_path / "up")
    promote.step(j, out, lg), promote.step(j, out, lg)
    j.record("invalidated", a, cause="escape", ref="sig changed")
    j.record("against", b, by="correction", ref="r", because="wrong")
    r = promote.step(j, out, lg, freeze=True)
    assert sorted(r["demoted"]) == sorted([a, b]) and r["general"] == []


def test_under_the_budget_the_least_earning_leaves_and_contradictions_stay_out(tmp_path):
    """Wrong versions caught: the budget ignored; the newest or the largest leaving instead of the least earning; an
    entry leaving for one that earns no more; an entry that differs from a promoted one promoted beside it."""
    j = FakeJournal()
    small = f(j, "small", body="x" * 950)
    big = f(j, "big", body="y" * 900)
    more = f(j, "earns more", body="z" * 900)
    clash = f(j, "clashes with small", differs=[small])
    for i in (small, big, more, clash):
        j.record("witnessed", i, by="check", ref=f"c-{i}")
    out = tmp_path / "up"
    out.mkdir()
    (out / "setpoints.json").write_text(json.dumps({"values": {"general_budget": 2000}, "steps": []}))
    lg = logs(tmp_path / "log", {"s-1": [small, big, more, clash], "s-2": [small, big, clash], "s-3": [small, more],
                                 "s-4": [more]})
    # earn: more 3, small 3, clash 2, big 2
    assert promote.step(j, str(out), lg)["promoted"] == [more]
    r = promote.step(j, str(out), lg)
    assert r["promoted"] == [small] and r["left"] == []
    r = promote.step(j, str(out), lg)
    assert r["promoted"] == [] and r["contradicts"] == [[clash, [small]]]     # big earns less than either: stays out
    assert r["general"] == [more, small] and r["chars"] <= 2000
    lg = logs(tmp_path / "log", {"s-5": [big, small], "s-6": [big], "s-7": [big]})     # big earns 5, small 4, more 3
    r = promote.step(j, str(out), lg)
    assert r["promoted"] == [big] and r["left"] == [more] and r["general"] == [small, big]   # the oldest earns least
