"""The test at entry (piece 2.2a, unit ct-gate) on a hand-made repository, the map of its commit and the map of its work
tree, and hand-made claims. Run in ctree-counts:1 with in-image.sh. Each test names the wrong version it catches."""
import dataclasses
import itertools
import sqlite3

import pytest

import maps.core  # noqa: F401  first: it makes filefind.stores importable without numpy
from lookup import Act, Trace, lookup
from lookup.scrub import Scrubber
from lookup.test_steps import NOW, repo  # noqa: F401  (a hand-made repository and the map of its HEAD)
from maps import worktree_map
from store.gate import EntryGate, opposed, words
from store.gate_iface import Claim
from store.journal import JournalStore
from store.journal_iface import FakeJournal

LIVE = "live-secret-0042"
JWT = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0In0.c2lnbmF0dXJlXzEyMw"
SCRUB = Scrubber([LIVE])


@pytest.fixture()
def maps2(repo):
    """The commit's map, and the work tree's: pkg/new.py only in the work tree, tests/test_b.py only in the commit."""
    r, con = repo
    (r / "pkg" / "new.py").write_text("def fresh():\n    return 5\n")
    (r / "tests" / "test_b.py").unlink()
    (r / "tool.go").write_text("package main\n")         # no offline grammar: in the map as unparsed
    wt = sqlite3.connect(worktree_map(str(r)))
    yield r, con, wt
    wt.close()


def claim(text="beta returns one", **kw):
    kw.setdefault("kind", "finding")
    kw.setdefault("places", ("pkg/b.py",))
    kw.setdefault("job", "job-1")
    kw.setdefault("session", "s1")
    return Claim(claim=text, **kw)


def file(g, maps2, c):
    _, con, wt = maps2
    return g.file(c, maps=(con, wt))


# ---- the scrubber: nothing unscrubbed reaches the journal (KS 5.4; one scrubber, the lookup's)

def test_nothing_unscrubbed_reaches_the_journal_file(tmp_path, maps2):
    """Wrong versions: the claim and body scrubbed but not the handles, not_when, because or ids; the text stored raw
    and scrubbed only at return."""
    j = JournalStore(tmp_path / "home", create=True)
    g = EntryGate(j, SCRUB)
    v = file(g, maps2, claim(f"beta returns one when the key is {LIVE}", body=f"seen with {JWT}",
                             handles=(("ident", LIVE), ("prose", f"key {LIVE}")), not_when=(f"run with {LIVE}",),
                             because=f"was {LIVE}", job=f"job-{LIVE}"))
    assert v.outcome == "filed" and v.scrubbed == ("<jwt>", "<secret>")
    g.witness(v.entry, "check", f"pytest --key={LIVE}")
    data = j.path.read_bytes().decode()
    assert LIVE not in data and JWT not in data and "<secret>" in data


def test_one_scrubber_a_not_when_with_a_live_secret_matches_at_the_act(maps2):
    """The same text is scrubbed the same way on both paths: a not_when holding a live secret is filed scrubbed, so the
    lookup (which compares it with the act's scrubbed text) finds it. Wrong version: not_when filed raw (1.1b's open
    point: it then never matches)."""
    r, con, wt = maps2
    j = FakeJournal()
    g = EntryGate(j, SCRUB)
    e = file(g, maps2, claim(not_when=(f"run with {LIVE}",))).entry
    g.witness(e, "check", "pytest@c1")
    got = lookup(Act("place", str(r), NOW, path="pkg/b.py", text=f"we run with {LIVE} now"), j, con, tree=wt,
                 scrubber=SCRUB, code_channels=False)
    c = [x for x in got.binding + got.others if x.id == e]
    assert c and "not_when:run with <secret>" in c[0].labels


def test_a_scrubber_that_fails_files_nothing(maps2):
    """Fail closed on write (KS 5.4): a wrong version that files the raw claim when the scrubber errs."""
    def broken(_):
        raise RuntimeError(LIVE)
    j = FakeJournal()
    v = file(EntryGate(j, broken), maps2, claim())
    assert v.outcome == "refused" and v.reasons == (("scrub", "RuntimeError"),) and j.records == []


# ---- form (D7 point 2 i: one claim, a kind, what it rests on)

@pytest.mark.parametrize("bad", [
    dict(kind="musing"), dict(text="two\nlines"), dict(text="  "), dict(job=""), dict(session=""),
    dict(places=(), trace=()), dict(places="pkg/b.py"), dict(handles=(("colour", "red"),)),
])
def test_a_bad_form_is_refused_without_writing(maps2, bad):
    text = bad.pop("text", "beta returns one")
    j = FakeJournal()
    v = file(EntryGate(j, SCRUB), maps2, claim(text, **bad))
    assert v.outcome == "refused" and v.reasons[0][0] == "form" and j.records == []


def test_a_supersession_without_its_reason_is_refused(maps2):
    j = FakeJournal()
    g = EntryGate(j, SCRUB)
    a = file(g, maps2, claim()).entry
    v = file(g, maps2, claim("beta returns two", supersedes=(a,)))
    assert v.outcome == "refused" and v.reasons[0][0] == "form" and j.count() == 1


def test_with_no_places_the_entry_is_filed_at_its_place(maps2):
    j = FakeJournal()
    v = file(EntryGate(j, SCRUB), maps2, claim(places=(), place="pkg/c.py"))
    assert v.outcome == "filed" and j.get(v.entry).places == ("pkg/c.py",)


# ---- names resolve on the map (D7 point 2 ii; D5 point 4): an unresolved name never files

@pytest.mark.parametrize("bad, name, near", [
    (dict(places=("pkg/bb.py",)), "pkg/bb.py", "pkg/b.py"),
    (dict(place="pkg/bx.py"), "pkg/bx.py", "pkg/b.py"),
    (dict(places=("pkk/",)), "pkk/", "pkg/"),
    (dict(trace=(Trace("pkg/x.py", "0" * 40),)), "pkg/x.py", "pkg/a.py"),
    (dict(trace=(Trace("pkg/b.py", "0" * 64, "pkg/b.py#function:betta"),)), "pkg/b.py#function:betta",
     "pkg/b.py#function:beta"),
])
def test_an_unresolved_name_never_files(maps2, bad, name, near):
    """Wrong versions: places checked but not the filing place, the areas, the trace's paths or its spans; an
    unresolved name filed with a mark (the journal changes)."""
    j = FakeJournal()
    v = file(EntryGate(j, SCRUB), maps2, claim(**bad))
    assert v.outcome == "refused" and v.reasons[0][0] == "names" and j.records == []
    assert near in dict(v.nearest)[name]


def test_an_entry_it_names_must_be_held(maps2):
    """supersedes and differs name entries (D5 point 4: an entry it cites): a wrong version that leaves them to the
    journal's form error gives no nearest ids."""
    j = FakeJournal()
    g = EntryGate(j, SCRUB)
    a = file(g, maps2, claim()).entry
    for kw in (dict(supersedes=(a[:-1] + "x",), because="newer"), dict(differs=(a[:-1] + "x",))):
        v = file(g, maps2, claim("beta returns two", **kw))
        assert v.outcome == "refused" and v.reasons[0][0] == "names" and dict(v.nearest)[a[:-1] + "x"] == (a,)
    assert j.count() == 1


def test_a_name_resolves_in_the_commit_map_or_the_work_tree_map(maps2):
    """Wrong versions: only the work tree's map read; only the first map read; a file the map could not parse (listed
    unparsed) taken for a missing name."""
    r, con, wt = maps2
    g = EntryGate(FakeJournal(), SCRUB)
    new, gone = claim("fresh returns five", places=("pkg/new.py",)), claim("test_beta tests beta", places=("tests/test_b.py",))
    assert g.file(new, maps=(con, wt)).outcome == "filed"
    assert g.file(gone, maps=(con, wt)).outcome == "filed"
    assert g.file(dataclasses.replace(new, claim="fresh is new"), maps=(con,)).outcome == "refused"
    assert g.file(dataclasses.replace(gone, claim="test_beta is gone"), maps=(wt,)).outcome == "refused"
    span = Trace("pkg/new.py", "0" * 64, "pkg/new.py#function:fresh")
    assert g.file(claim("fresh is pure", places=("pkg/",), trace=(span,)), maps=(con, wt)).outcome == "filed"
    assert g.file(claim("the repository is small", places=(".",)), maps=(con, wt)).outcome == "filed"
    assert [p for p, _ in wt.execute("SELECT path, reason FROM ctree_unparsed")] == ["tool.go"]
    assert g.file(claim("tool is go", places=("tool.go",)), maps=(con, wt)).outcome == "filed"


def test_with_no_map_nothing_files(maps2):
    """The names cannot be tested without a map: a wrong version that files untested."""
    j = FakeJournal()
    v = EntryGate(j, SCRUB).file(claim(), maps=())
    assert v.outcome == "refused" and v.reasons[0][0] == "names" and j.records == []


def test_a_trace_whose_content_changed_still_files(maps2):
    """A trace's hash is content, not a name: its drift is the lookup's stale label and 2.2b's due, not a refusal."""
    j = FakeJournal()
    v = file(EntryGate(j, SCRUB), maps2, claim(trace=(Trace("pkg/b.py", "0" * 40),)))
    assert v.outcome == "filed"


# ---- a repeat (D7 point 2 iii): not filed as new, one more repeat of the held entry, never a witness

def test_a_repeat_is_recorded_on_the_held_entry_and_never_settles_it(maps2):
    """Wrong versions: a near repeat filed as a new entry; a repeat written as a witness (the entry settles)."""
    j = FakeJournal()
    g = EntryGate(j, SCRUB)
    a = file(g, maps2, claim()).entry
    for c in (claim(session="s2"), claim("Beta  returns ONE.", places=("pkg/a.py", "pkg/b.py"), session="s3")):
        v = file(g, maps2, c)
        assert (v.outcome, v.entry, v.state) == ("repeat", a, "unconfirmed")
    assert j.count() == 1 and j.marks(a).repeats == 2 and j.marks(a).witnesses == ()


def test_what_is_not_a_repeat(maps2):
    j = FakeJournal()
    g = EntryGate(j, SCRUB)
    a = file(g, maps2, claim()).entry
    assert file(g, maps2, claim(kind="fact")).outcome == "filed"                    # another kind
    assert file(g, maps2, claim(places=("pkg/c.py",))).outcome == "filed"           # no key in common
    assert file(g, maps2, claim("beta returns one quickly")).outcome == "filed"     # another claim
    g.witness(a, "check", "pytest@c1")
    v = file(g, maps2, claim(session="s9"))
    assert (v.outcome, v.state) == ("repeat", "settled") and j.marks(a).witnesses == (("check", "pytest@c1"),)


# ---- a contradiction (D7 point 2 iv): same keys, opposed claim; put in front of the writer, who answers

def test_the_contradiction_rule():
    assert words("Beta doesn't return ONE.") == words("beta does NOT return one") == (("beta", "return", "one"), 1)
    yes = [("beta returns one", "beta does not return one"), ("the hook is on", "the hook isn't on"),
           ("beta returns one", "beta returns two"), ("we can run it", "we cannot run it"),
           ("docker has 2 cpus", "docker has 4 cpus")]
    no = [("beta returns one", "beta returns one"), ("beta returns one", "alpha calls beta"),
          ("beta returns one", "gamma returns two"), ("beta returns one", "beta does not return two"),
          ("beta returns one", "beta returns one now")]
    assert all(opposed(a, b) and opposed(b, a) for a, b in yes)
    assert not any(opposed(a, b) for a, b in no)


def test_a_contradiction_is_put_in_front_of_the_writer_and_nothing_is_filed(maps2):
    """Wrong versions: the contradicting claim filed at once (latest wins); only negations seen, not a changed value."""
    j = FakeJournal()
    g = EntryGate(j, SCRUB)
    a = file(g, maps2, claim()).entry
    for text in ("beta does not return one", "beta returns two", "Beta doesn't return one"):
        v = file(g, maps2, claim(text, session="s2"))
        assert v.outcome == "contradicts" and [e.id for e in v.conflicts] == [a]
    assert j.count() == 1
    assert file(g, maps2, claim("beta does not return one", places=("pkg/c.py",))).outcome == "filed"
    assert file(g, maps2, claim("beta is pure")).outcome == "filed"


def test_keys_are_places_and_handles_but_not_prose(maps2):
    j = FakeJournal()
    g = EntryGate(j, SCRUB)
    a = file(g, maps2, claim(places=("pkg/a.py",), handles=(("ident", "beta"), ("prose", "what beta gives")))).entry
    v = file(g, maps2, claim("beta returns two", places=("pkg/c.py",), handles=(("ident", "beta"),)))
    assert v.outcome == "contradicts" and [e.id for e in v.conflicts] == [a]
    v = file(g, maps2, claim("beta returns two", places=("pkg/c.py",), handles=(("prose", "what beta gives"),)))
    assert v.outcome == "filed"


def test_the_writers_answer_marks_both_entries(maps2):
    """Wrong versions: the answer filed but the held entry left unmarked; a partial answer accepted."""
    j = FakeJournal()
    g = EntryGate(j, SCRUB)
    a = file(g, maps2, claim()).entry
    b = file(g, maps2, claim("beta returns one", places=("pkg/a.py",), handles=(("ident", "beta"),))).entry
    new = claim("beta returns two", places=("pkg/b.py", "pkg/a.py"))
    v = file(g, maps2, new)
    assert v.outcome == "contradicts" and {e.id for e in v.conflicts} == {a, b}
    v = file(g, maps2, dataclasses.replace(new, differs=(a,)))
    assert v.outcome == "contradicts" and [e.id for e in v.conflicts] == [b]
    v = file(g, maps2, dataclasses.replace(new, differs=(a,), supersedes=(b,), because="beta was changed in c2"))
    assert v.outcome == "filed"
    n = v.entry
    assert j.marks(n).differs == (a,) and n in j.marks(a).differs
    assert j.marks(b).superseded_by == n and j.get(b).state == "superseded" and j.marks(n).supersedes == (b,)


def test_a_superseded_entry_is_no_conflict_and_conflicts_are_scrubbed_at_return(maps2):
    j = FakeJournal()
    g = EntryGate(j, SCRUB)
    a = j.file(kind="finding", claim=f"beta returns one for {LIVE}", places=("pkg/b.py",), job="j0", session="s0")
    b = file(g, maps2, claim(f"beta returns two for {LIVE}", supersedes=(a,), because="c2")).entry
    v = file(g, maps2, claim(f"beta returns three for {LIVE}"))
    assert [e.id for e in v.conflicts] == [b] and LIVE not in repr(v)
    v = file(g, maps2, claim(f"beta returns one for {LIVE}", session="s5"))
    assert (v.outcome, v.entry, v.state) == ("repeat", a, "superseded")   # held, overruled: shown, never refiled


def test_a_contradiction_never_leaves_both_entries_unmarked(maps2):
    """Over a run of filings whose every contradiction is answered (alternately differs and supersedes): every pair of
    entries on a common key with opposed claims is marked (differs both ways, or one superseding the other)."""
    j = FakeJournal()
    g = EntryGate(j, SCRUB)
    texts = ["beta returns one", "beta returns two", "beta does not return two", "beta returns three",
             "alpha calls beta", "alpha does not call beta", "beta is pure", "beta is not pure"]
    for k, (text, place) in enumerate(zip(texts * 2, itertools.cycle(["pkg/b.py", "pkg/a.py", "pkg/b.py"]))):
        c = claim(text, places=(place,), session=f"s{k}")
        v = file(g, maps2, c)
        if v.outcome == "contradicts":
            ids = tuple(e.id for e in v.conflicts)
            c = dataclasses.replace(c, differs=ids) if k % 2 else dataclasses.replace(c, supersedes=ids, because="newer")
            v = file(g, maps2, c)
        assert v.outcome in ("filed", "repeat")
    ids = [i for job in ("job-1",) for i in j.filed_by(job)]
    assert len(ids) > 4
    for x, y in itertools.combinations(ids, 2):
        ex, ey = j.get(x), j.get(y)
        if set(ex.places) & set(ey.places) and opposed(ex.claim, ey.claim):
            mx, my = j.marks(x), j.marks(y)
            if mx.superseded_by or my.superseded_by:
                continue          # overruled: answered by its successor (the pair itself, or a later entry)
            assert y in mx.differs and x in my.differs, (ex.claim, ey.claim)
