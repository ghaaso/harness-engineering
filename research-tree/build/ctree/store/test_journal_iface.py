"""The journal's interface (piece 2.1, unit ct-journal-iface): kinds, records, marks, the fold and the fake. Hand-made
data only. Run in ctree-counts:1 with in-image.sh. Each test names the wrong version it catches."""
import copy

import pytest

import maps.core  # noqa: F401  first: it makes filefind.stores importable without numpy
from lookup import ENTRY_KINDS, Entry, Store, Trace
from lookup.fake_store import FakeStore
import store.journal_iface as ji
from store import JsonlStore, StoreError
from store.journal_iface import CHECK_TESTS, FakeJournal, Repeat

D3 = ("decision", "finding", "dead_end", "open_question", "convention", "fact", "ruling")
KS = ("defect", "trap", "do_not_apply", "open_defect", "rule_without_case")
ALL4 = {t: True for t in CHECK_TESTS}
CHECK = {"kind": "write_path", "paths": ["pkg/frozen.py"]}


def fj():
    return FakeJournal()


def put(j, claim="beta returns one", **kw):
    kw.setdefault("kind", "finding")
    kw.setdefault("places", ("pkg/b.py",))
    kw.setdefault("job", "job-1")
    kw.setdefault("session", "s1")
    return j.file(claim=claim, **kw)


# ---- kinds (A S1 as tuned: D3's kinds, the store's kinds kept)

def test_kinds_widen_to_d3s_and_keep_the_stores():
    """Wrong version caught: the store's own kinds dropped (a trap or do-not-apply entry cannot be held)."""
    assert set(ENTRY_KINDS) == set(D3) | set(KS) and ENTRY_KINDS[:7] == D3
    for k in KS:
        e = Entry("a", k, "settled", "c")
        assert FakeStore([e]).get("a").kind == k and JsonlStore([e]).get("a").kind == k
    with pytest.raises(ValueError):
        Entry("a", "note", "settled", "c")
    j = fj()
    assert j.get(put(j, kind="do_not_apply")).kind == "do_not_apply"


# ---- filing

def test_filing_gives_an_unconfirmed_entry_with_its_episode():
    """Wrong versions caught: an entry filed as settled (D7 point 3: unconfirmed until a witness); the episode lost."""
    j = fj()
    a = put(j, body="the body", handles=(("ident", "beta"),), trace=(Trace("pkg/b.py", "f" * 40),), place="pkg/b.py")
    q = put(j, "which gamma do we keep", kind="open_question", places=("pkg/c.py",), job="job-2")
    b = put(j, "beta is pure", session="s2")
    assert isinstance(j, Store) and j.count() == 3
    assert a.startswith("ks-beta-returns-one-") and len(a.rsplit("-", 1)[1]) == 6
    e = j.get(a)
    assert (e.kind, e.state, e.claim, e.body, e.places) == ("finding", "unconfirmed", "beta returns one", "the body",
                                                            ("pkg/b.py",))
    assert e.handles == (("ident", "beta"),) and e.trace == (Trace("pkg/b.py", "f" * 40),)
    assert j.get(q).state == "open"
    m = j.marks(a)
    assert (m.state, m.job, m.session, m.place, m.seq) == ("unconfirmed", "job-1", "s1", "pkg/b.py", 0)
    assert j.filed_by("job-1") == (a, b) and j.filed_by("job-2") == (q,) and j.filed_by("nope") == ()
    assert j.at_place("pkg/b.py") == {a, b} and j.with_handle("ident", "beta") == {a}
    assert j.by_words("gamma", 5)[0][0] == q
    with pytest.raises(KeyError):
        j.marks("ks-zz-000000")


def test_the_id_is_the_writers_slug_and_the_contents_hash():
    j = fj()
    a = put(j, slug="Beta One!")
    assert a.startswith("ks-beta-one-")
    assert a[-6:] == ji.digest(j.records[0])[:6]


def test_one_claim_per_entry():
    """Wrong versions caught: several claims bundled in one entry (a multi-line claim, a list); a state record that
    carries content and so edits the claim after filing."""
    j = fj()
    for bad in ("first claim\nsecond claim", "", "   ", ["a", "b"]):
        with pytest.raises((StoreError, ValueError, TypeError)):
            put(j, bad)
    a = put(j)
    for extra in ({"claim": "another"}, {"body": "x"}, {"places": ["pkg/c.py"]}, {"kind": "ruling"}):
        with pytest.raises(StoreError):
            j.record("witnessed", a, by="check", ref="t1", **extra)
    assert j.get(a).claim == "beta returns one" and len(j.records) == 1


def test_a_second_entry_at_the_same_place_does_not_replace_the_first():
    """Wrong version caught: 'the latest value winning' per place (D3 ruled it out): the new entry overwrites the old."""
    j = fj()
    a = put(j, "beta returns one")
    b = put(j, "beta returns two")
    assert j.at_place("pkg/b.py") == {a, b}
    assert j.get(a).claim == "beta returns one" and j.get(a).state == "unconfirmed" and j.get(a).superseded_by is None


def test_the_same_content_filed_twice_is_a_repeat_and_never_a_witness():
    """Wrong versions caught: a second entry with the same id; a repeat counted as a witness (D7: it is the same model
    reading again)."""
    j = fj()
    a = put(j)
    with pytest.raises(Repeat) as x:
        put(j, session="s9")
    assert x.value.entry == a and j.count() == 1
    j.record("repeated", a, job="job-1", session="s9")
    m = j.marks(a)
    assert m.repeats == 1 and m.state == "unconfirmed" and m.witnesses == ()


# ---- witnesses and marks against (D7 points 3 and 4; J5)

def test_a_witness_settles_and_a_ruling_only_by_the_owners_word():
    """Wrong version caught: a check that cites a ruling settles it (J4, D7: the owner's word settles a ruling)."""
    j = fj()
    f = put(j)
    u = put(j, "gamma is unused", places=("pkg/c.py",))
    r = put(j, "pkg is frozen", kind="ruling", places=("pkg/",))
    j.record("witnessed", f, by="check", ref="pytest pkg/test_b.py@abc")
    j.record("witnessed", u, by="use", ref="act 12 then pytest@def")
    j.record("witnessed", r, by="check", ref="pytest@abc")
    assert j.get(f).state == "settled" and j.get(u).state == "settled" and j.get(r).state == "unconfirmed"
    j.record("witnessed", r, by="owner", ref="STATE.md:9")
    assert j.get(r).state == "settled"
    assert j.marks(f).witnesses == (("check", "pytest pkg/test_b.py@abc"),)


def test_witnesses_count_distinct_and_the_set_point_is_per_kind(monkeypatch):
    """Wrong version caught: counting records instead of distinct witnesses (one check run twice settles)."""
    monkeypatch.setitem(ji.WITNESSES, "finding", 2)
    j = fj()
    f = put(j)
    j.record("witnessed", f, by="check", ref="run-1")
    j.record("witnessed", f, by="check", ref="run-1")
    assert j.get(f).state == "unconfirmed" and len(j.marks(f).witnesses) == 1 and len(j.records) == 3
    j.record("witnessed", f, by="use", ref="act-3")
    assert j.get(f).state == "settled"
    assert ji.WITNESSES["ruling"] is None and all(ji.WITNESSES[k] == 1 for k in ENTRY_KINDS if k not in ("ruling", "finding"))


def test_a_lens_is_never_a_witness_and_marks_against_contest():
    """Wrong versions caught: a lens's agreement settles (J5 (d): it can only mark against); a mark against ignored."""
    j = fj()
    f = put(j)
    with pytest.raises(StoreError):
        j.record("witnessed", f, by="lens", ref="lens-1")
    j.record("witnessed", f, by="check", ref="run-1")
    j.record("against", f, by="lens", ref="lens-1", because="beta returns two since c0ffee")
    assert j.get(f).state == "contested" and j.marks(f).against == (("lens", "lens-1", "beta returns two since c0ffee"),)
    j.record("witnessed", f, by="check", ref="run-2")
    assert j.get(f).state == "contested"          # contested stays until a superseding entry
    with pytest.raises(StoreError):
        j.record("against", f, by="nobody", ref="x", because="y")


def test_the_owners_word_is_not_undone_by_programs_or_lenses():
    """Wrong version caught: a lens or an escaping change unbinds the owner's ruling (a missed ruling lets a forbidden
    act through); only a superseding entry undoes it."""
    j = fj()
    r = put(j, "pkg is frozen", kind="ruling", places=("pkg/",))
    j.record("witnessed", r, by="owner", ref="STATE.md:9")
    j.record("against", r, by="lens", ref="lens-1", because="seems stale")
    j.record("invalidated", r, cause="trace", ref="STATE.md#window:")
    m = j.marks(r)
    assert m.state == "settled" and m.against and m.due == ("trace", "STATE.md#window:")


# ---- invalidation (J7): due until a witness

def test_an_invalidated_entry_is_due_until_a_witness_follows():
    """Wrong versions caught: invalidation ignored (a changed entry keeps binding); due kept after a passing check."""
    j = fj()
    f = put(j)
    j.record("witnessed", f, by="check", ref="run-1")
    j.record("invalidated", f, cause="escape", ref="beta changed at c0ffee")
    assert j.get(f).state == "stale" and j.marks(f).due == ("escape", "beta changed at c0ffee")
    j.record("witnessed", f, by="check", ref="run-2")
    assert j.get(f).state == "settled" and j.marks(f).due == ()
    with pytest.raises(StoreError):
        j.record("invalidated", f, cause="clock", ref="30 days")     # J7: a clock never changes a mark


# ---- superseding and differing (D7 points 2 iv and 6)

def test_a_superseding_entry_marks_the_old_one_and_both_stay():
    """Wrong versions caught: the old entry deleted or rewritten (originals stay); a supersession without its reason."""
    j = fj()
    a = put(j, "use sqlite for the pilot", kind="decision", places=("db/",))
    with pytest.raises(StoreError):
        put(j, "use postgres for the pilot", kind="decision", places=("db/",), supersedes=(a,))
    b = put(j, "use postgres for the pilot", kind="decision", places=("db/",), supersedes=(a,), because="sqlite locks")
    assert j.get(a).state == "superseded" and j.get(a).superseded_by == b and j.get(a).claim == "use sqlite for the pilot"
    assert j.marks(b).supersedes == (a,) and j.get(b).state == "unconfirmed" and j.count() == 2
    for bad in ((a,), ("ks-nope-000000",)):      # an already superseded entry; an unknown one
        with pytest.raises(StoreError):
            put(j, "use mysql for the pilot", kind="decision", places=("db/",), supersedes=bad, because="x")
    c = put(j, "the pilot may use either", kind="finding", places=("db/",), differs=(b,))
    assert j.marks(c).differs == (b,) and j.marks(b).differs == (c,) and j.get(b).state == "unconfirmed"


# ---- the refusal class's marks (J4)

def test_a_check_refuses_only_when_it_passed_all_four_tests():
    """Wrong versions caught: a proposed check that refuses; passing on three tests; arming a check other than the one
    tested; a failed check that still refuses."""
    j = fj()
    r = put(j, "frozen.py is frozen", kind="ruling", places=("pkg/frozen.py",))
    j.record("check_proposed", r, check=CHECK)
    assert j.marks(r).check == "proposed" and j.checks() == {}
    with pytest.raises(StoreError):
        j.record("check_passed", r, check=CHECK, tests={**ALL4, "selectivity": False})
    with pytest.raises(StoreError):
        j.record("check_passed", r, check=CHECK, tests={k: v for k, v in ALL4.items() if k != "mutants"})
    with pytest.raises(StoreError):
        j.record("check_passed", r, check={"kind": "write_path", "paths": ["pkg/"]}, tests=ALL4)
    j.record("check_passed", r, check=CHECK, tests=ALL4)
    assert j.marks(r).check == "armed" and j.checks() == {r: CHECK}
    j.record("check_failed", r, because="refused a correct edit in run 3")
    assert j.marks(r).check == "disarmed" and j.checks() == {}
    j.record("check_proposed", r, check={"kind": "write_path", "paths": ["pkg/frozen.py", "pkg/x.py"]})
    assert j.marks(r).check == "proposed" and j.checks() == {}
    assert set(CHECK_TESTS) == {"control_pair", "mutants", "self_match", "selectivity"}


# ---- the journal: every change a new record, the index from the records alone

def test_a_state_change_is_a_new_record_and_never_an_edit():
    """Wrong version caught: a mark written by changing an earlier record (an edit of the journal)."""
    j = fj()
    a = put(j)
    snaps = [copy.deepcopy(j.records)]
    for rec, kw in (("witnessed", dict(by="check", ref="r1")), ("invalidated", dict(cause="trace", ref="pkg/b.py")),
                    ("against", dict(by="correction", ref="s3", because="wrong")), ("check_proposed", dict(check=CHECK))):
        j.record(rec, a, **kw)
        assert j.records[:-1] == snaps[-1] and j.records[-1]["rec"] == rec
        snaps.append(copy.deepcopy(j.records))
    put(j, "beta is pure", supersedes=(a,), because="refined")
    assert j.records[:-1] == snaps[-1]


def test_the_index_is_the_fold_of_the_records_alone():
    """Wrong version caught: marks kept beside the records (a rebuild from the records loses them)."""
    j = fj()
    a = put(j)
    r = put(j, "pkg is frozen", kind="ruling", places=("pkg/",))
    j.record("witnessed", a, by="check", ref="r1")
    j.record("witnessed", r, by="owner", ref="o")
    j.record("check_proposed", r, check=CHECK)
    j.record("check_passed", r, check=CHECK, tests=ALL4)
    b = put(j, "beta is pure", supersedes=(a,), because="refined", job="job-2")
    k = FakeJournal(copy.deepcopy(j.records))
    for i in (a, r, b):
        assert k.get(i) == j.get(i) and k.marks(i) == j.marks(i)
    assert k.checks() == j.checks() and k.filed_by("job-2") == (b,) and k.by_words("beta", 5) == j.by_words("beta", 5)


def test_a_refused_record_leaves_nothing_behind():
    """Wrong version caught: a record half applied before its check fails (a mark set, the record refused)."""
    j = fj()
    a = put(j)
    before = (copy.deepcopy(j.records), j.marks(a))
    for rec, e, kw in (("witnessed", "ks-nope-000000", dict(by="check", ref="r")), ("nonsense", a, {}),
                       ("witnessed", a, dict(by="check")), ("witnessed", a, dict(by="check", ref="")),
                       ("check_failed", a, dict(because="no check yet"))):
        with pytest.raises(StoreError):
            j.record(rec, e, **kw)
        assert (j.records, j.marks(a)) == before
    with pytest.raises(StoreError):
        j.record("filed", a)
    with pytest.raises(StoreError):
        put(j, "a new claim", supersedes=(a, "ks-nope-000000"), because="x")
    assert (j.records, j.marks(a)) == before and j.count() == 1


def test_a_record_whose_id_does_not_match_its_content_is_refused():
    """Wrong version caught: an edited filing (claim changed, id kept) read as if it were the original."""
    j = fj()
    put(j)
    rec = copy.deepcopy(j.records[0])
    rec["claim"] = "beta returns two"
    with pytest.raises(StoreError, match="id"):
        FakeJournal([rec])
