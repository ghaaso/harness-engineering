"""The arms at entry (piece 2.3b, unit ct-place-store): the latest-wins gate and the owner guard that both arms
share. Hand-made claims on a FakeJournal; the tested arm's gate is 2.2a's, on a hand-made map. Run in ctree-counts:1.
Each test names the wrong version it catches."""
import maps.core  # noqa: F401  first: it makes filefind.stores importable without numpy
from lookup.scrub import Scrubber
from lookup.test_steps import repo  # noqa: F401  (a hand-made repository and the map of its HEAD)
from store.entry import make_gate
from store.gate import EntryGate
from store.gate_iface import Claim
from store.journal_iface import FakeJournal
from store.latest import LatestGate

S = Scrubber(())


def claim(text, ident="alpha", place="pkg/b.py", **kw):
    kw.setdefault("kind", "finding")
    kw.setdefault("job", "T1/P1")
    kw.setdefault("session", "s1")
    return Claim(claim=text, places=(place,), handles=(("ident", ident),), **kw)


def owner_entry(j, text="the owner's word"):
    e = j.file(kind="ruling", claim=text, job="owner", session="import", places=("pkg/b.py",),
               handles=(("ident", "alpha"),))
    j.record("witnessed", e, by="owner", ref="PLAN.md:1")
    return e


def test_latest_wins_the_same_place_and_ident_supersedes_and_both_are_settled_at_once():
    """Wrong versions: the new entry left unconfirmed; the old one left standing; a witness required."""
    j = FakeJournal()
    g = make_gate("latest", j, S)
    a = g.file(claim("alpha returns one"))
    b = g.file(claim("alpha returns two"))
    assert (a.outcome, a.state, b.outcome, b.state) == ("filed", "settled", "filed", "settled")
    assert j.marks(a.entry).state == "superseded" and j.marks(a.entry).superseded_by == b.entry
    assert j.marks(b.entry).supersedes == (a.entry,)


def test_latest_wins_needs_the_same_place_and_an_overlapping_ident():
    """Wrong versions: the key is the place alone, or the ident alone."""
    j = FakeJournal()
    g = make_gate("latest", j, S)
    a = g.file(claim("alpha returns one"))
    other_ident = g.file(claim("beta returns one", ident="beta"))
    other_place = g.file(claim("alpha returns three", place="pkg/c.py"))
    assert [j.marks(x.entry).state for x in (a, other_ident, other_place)] == ["settled"] * 3


def test_latest_wins_has_no_witness_no_mark_against_and_no_names_test():
    """Wrong versions: a lens mark takes effect; a place that resolves nowhere is refused (no map is given)."""
    j = FakeJournal()
    g = make_gate("latest", j, S)
    a = g.file(claim("alpha returns one", place="nowhere/x.py"))
    assert a.outcome == "filed"
    assert g.lens(a.entry, False, "lens-1", "wrong").outcome == "ignored"
    assert j.marks(a.entry).against == () and j.marks(a.entry).state == "settled"


def test_latest_wins_refuses_a_bad_form_and_files_nothing():
    j = FakeJournal()
    v = make_gate("latest", j, S).file(claim("two\nlines"))
    assert v.outcome == "refused" and v.reasons[0][0] == "form" and j.records == []


def test_latest_wins_a_ruling_stays_a_hint_and_a_repeat_is_a_repeat():
    """Wrong versions: a session's ruling settled (only the owner's word settles one); a repeat filed twice."""
    j = FakeJournal()
    g = make_gate("latest", j, S)
    r = g.file(claim("alpha must hold", kind="ruling", ident="gamma"))
    assert r.outcome == "filed" and r.state == "unconfirmed"
    f = g.file(claim("alpha returns one"))
    assert g.file(claim("alpha returns one")).outcome == "repeat" and f.state == "settled"


def test_latest_wins_never_replaces_an_owner_settled_entry():
    """Wrong version: the owner's ruling superseded by the key rule (the hand-made store is the owner's, in both arms)."""
    j = FakeJournal()
    o = owner_entry(j)
    v = make_gate("latest", j, S).file(claim("alpha returns one"))
    assert v.outcome == "filed" and j.marks(o).state == "settled" and j.marks(o).superseded_by is None


def test_the_tested_arm_does_not_supersede_by_the_key(repo):
    """Wrong version: one gate for both arms. The tested arm files unconfirmed and leaves the older entry standing."""
    r, con = repo
    j = FakeJournal()
    g = make_gate("tested", j, S)
    assert isinstance(g.inner, EntryGate)
    a = g.file(claim("alpha returns one"), maps=(con,))
    b = g.file(claim("alpha takes two arguments"), maps=(con,))
    assert (a.outcome, a.state, b.outcome, b.state) == ("filed", "unconfirmed", "filed", "unconfirmed")
    assert j.marks(a.entry).superseded_by is None


def test_a_session_cannot_supersede_an_owner_settled_ruling_in_either_arm(repo):
    """Wrong version: only the tested arm guarded (or only a ruling kind); a refusal that writes something."""
    r, con = repo
    for arm in ("tested", "latest"):
        j = FakeJournal()
        o = owner_entry(j)
        n = len(j.records)
        v = make_gate(arm, j, S).file(claim("alpha is different", ident="other", supersedes=(o,), because="no"),
                                      maps=(con,))
        assert v.outcome == "refused" and v.reasons[0][0] == "witness" and o in v.reasons[0][1]
        assert len(j.records) == n and j.marks(o).state == "settled"
        d = make_gate(arm, j, S).file(claim("alpha is different", ident="other", differs=(o,)), maps=(con,))
        assert d.outcome == "filed"           # "differs, both stand" does not move the ruling


def test_the_guard_leaves_the_witness_calls_to_the_gate():
    """Wrong version: a guard that drops the shared witness calls (a lens is a mark against only)."""
    j = FakeJournal()
    g = make_gate("tested", j, S)
    e = j.file(kind="finding", claim="x holds", job="j", session="s", places=("pkg/b.py",))
    assert g.witness(e, "check", "pytest@abc").state == "settled"
    v = g.lens(e, False, "lens-1", "no")
    assert v.outcome == "recorded" and v.state == "contested" and j.marks(e).against[0][0] == "lens"
