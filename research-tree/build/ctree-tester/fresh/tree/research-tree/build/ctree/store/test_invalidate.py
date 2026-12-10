"""Invalidation by events (piece 2.2b, unit ct-invalidate; J7) on hand-made repositories and their maps. Run in
ctree-counts:1 with in-image.sh. Each test names the wrong version it is there to catch."""
import pathlib
import sqlite3

import pytest

import maps.core as core  # first: it makes filefind.stores importable without numpy
from lookup import Trace
from maps import map_at, span_ids
from maps.test_maps import T0, git
from store.journal_iface import FakeJournal

from store.invalidate import on_landing

B_PY = ("import os\n\nLIMIT = 3\n\ndef beta(x):\n    return x + 1\n\nclass K:\n    a = 1\n    def m(self):\n"
        "        return 2\n")
A_PY = "from pkg.b import beta\nfrom pkg.u import helper\n\ndef alpha():\n    return beta(1) + helper()\n"
C_PY = "from pkg.b import K\n\ndef gamma():\n    return K().m()\n"
U_PY = "def helper():\n    return 0\n"


def commit(r, n, msg):
    git(r, "add", "-A")
    git(r, "commit", "-q", "-m", msg, t=T0 + 100 * n)
    return git(r, "rev-parse", "HEAD")


@pytest.fixture()
def repo(tmp_path, monkeypatch):
    monkeypatch.setenv("CTREE_MAPS_DIR", str(tmp_path / "maps"))
    for f in (core._common_dir, core._root_of, core._reflog):
        f.cache_clear()
    r = tmp_path / "proj"
    (r / "pkg").mkdir(parents=True)
    git(r, "init", "-q", "-b", "main")
    for name, text in (("pkg/b.py", B_PY), ("pkg/a.py", A_PY), ("pkg/c.py", C_PY), ("pkg/u.py", U_PY),
                       ("README.md", "words\n")):
        (r / name).write_text(text)
    return r, commit(r, 0, "one")


def items(r, c):
    """{stable span id or path: hash} of the map at c: what a writer puts in a trace."""
    con = sqlite3.connect(map_at(str(r), c))
    try:
        return {**dict(span_ids(con).values()), **dict(con.execute("SELECT path, blob FROM files"))}
    finally:
        con.close()


def entry(j, at, claim, places, rests_on=(), body_only=True, kind="finding", t=None, **kw):
    """File one entry resting on `rests_on` (span stable ids or paths) as the map at c1 has them."""
    trace = tuple(Trace(x.split("#")[0], at[x], x if "#" in x else None) for x in rests_on)
    return j.file(kind=kind, claim=claim, job="job-1", session="s1", places=places, body_only=body_only, trace=trace,
                  t=t, **kw)


def edit(r, path, old, new):
    p = pathlib.Path(r) / path
    text = p.read_text()
    assert old in text
    p.write_text(text.replace(old, new))


def due(j, *ids):
    return {i: j.marks(i).due[0] for i in ids if j.marks(i).due}


@pytest.fixture()
def store(repo):
    r, c1 = repo
    at, j = items(r, c1), FakeJournal()
    e = dict(
        beta=entry(j, at, "beta adds one", ("pkg/b.py",), ["pkg/b.py#function:beta"]),
        m=entry(j, at, "K.m returns two", ("pkg/b.py",), ["pkg/b.py#method:K.m"]),
        alpha=entry(j, at, "alpha sums beta and helper", ("pkg/a.py",), ["pkg/a.py#function:alpha"]),
        gamma=entry(j, at, "gamma calls K.m", ("pkg/c.py",), ["pkg/c.py#function:gamma"]),
        readme=entry(j, at, "the readme says words", ("README.md",), ["README.md"], kind="fact"),
        util=entry(j, at, "callers of helper rely on its zero", ("pkg/u.py",), ["pkg/u.py#function:helper"],
                   body_only=False, kind="convention"),
        util_body=entry(j, at, "helper stays a constant", ("pkg/u.py",), ["pkg/u.py#function:helper"]),
        area=entry(j, at, "code in pkg has no side effects", ("pkg/",), kind="convention", body_only=False),
    )
    return r, j, e


def test_an_edit_inside_a_footprint_marks_due_and_an_edit_outside_does_not(store):
    """Wrong versions caught: a whole file's entries marked when one span in it changes (e.m); the trace compared
    with the map after the landing alone, so an entry witnessed after one change goes due again at every later
    landing that never touched it (e.beta at c3); a superseded entry still marked; a deleted item not seen."""
    r, j, e = store
    old = e["beta"]
    e["beta"] = entry(j, items(r, git(r, "rev-parse", "HEAD")), "beta adds exactly one", ("pkg/b.py",),
                      ["pkg/b.py#function:beta"], supersedes=(old,), because="sharper")
    edit(r, "pkg/b.py", "return x + 1", "return x + 2")          # inside beta's body only
    c2 = commit(r, 1, "beta's body")
    got = on_landing(j, str(r), c2)
    assert [(i, cause) for i, cause, _ in got] == [(e["beta"], "trace")]
    assert c2[:12] in got[0][2] and "pkg/b.py#function:beta" in got[0][2]
    assert due(j, *e.values()) == {e["beta"]: "trace"}
    assert j.marks(old).due == ()                                  # superseded: left as it is
    assert j.get(e["beta"]).state == "stale"

    j.record("witnessed", e["beta"], by="check", ref="pytest at c2")   # what clears due: a witness
    assert j.marks(e["beta"]).due == () and j.get(e["beta"]).state == "settled"

    edit(r, "README.md", "words", "other words")                   # outside every footprint but the readme's
    c3 = commit(r, 2, "readme")
    assert [(i, cause) for i, cause, _ in on_landing(j, str(r), c3)] == [(e["readme"], "trace")]
    assert due(j, *e.values()) == {e["readme"]: "trace"}

    j.record("witnessed", e["readme"], by="check", ref="look at c3")
    git(r, "rm", "-q", "README.md")
    c4 = commit(r, 3, "readme gone")
    assert [(i, cause) for i, cause, _ in on_landing(j, str(r), c4)] == [(e["readme"], "trace")]


def test_a_change_inside_its_body_stays_and_a_signature_change_marks_every_entry_reaching_a_user(store):
    """Wrong versions caught: a body-only change classed as escaping (c2 marks alpha); every file with an edge into
    the changed one taken as a user of the changed name (gamma at c3); reach without the one hop through the user's
    links (util), without areas (area), or ignoring body_only (util_body)."""
    r, j, e = store
    edit(r, "pkg/b.py", "return x + 1", "return x + 2")
    on_landing(j, str(r), commit(r, 1, "beta's body"))
    assert due(j, *e.values()) == {e["beta"]: "trace"}
    j.record("witnessed", e["beta"], by="check", ref="pytest at c2")

    edit(r, "pkg/b.py", "def beta(x):", "def beta(x, y=0):")       # beta's signature: escapes its body
    c3 = commit(r, 2, "beta's signature")
    got = on_landing(j, str(r), c3)
    assert due(j, *e.values()) == {e["beta"]: "trace", e["alpha"]: "escape", e["util"]: "escape",
                                   e["area"]: "escape"}
    why = {i: ref for i, _, ref in got}
    assert "pkg/b.py" in why[e["alpha"]] and "pkg/a.py" in why[e["alpha"]] and "beta" in why[e["alpha"]]


def test_code_outside_every_definition_escapes_even_beside_a_body_change(store):
    """A module-level change cannot be told by name, so it reaches every user of the file. Wrong versions caught:
    code outside every definition never read (the change classed as inside its bodies); read only when no
    definition changed (this commit changes beta's body too)."""
    r, j, e = store
    edit(r, "pkg/b.py", "LIMIT = 3", "LIMIT = 4")
    edit(r, "pkg/b.py", "return x + 1", "return x + 2")
    on_landing(j, str(r), commit(r, 1, "limit and beta's body"))
    assert due(j, *e.values()) == {e["beta"]: "trace", e["alpha"]: "escape", e["gamma"]: "escape",
                                   e["util"]: "escape", e["area"]: "escape"}


def test_no_clock_marks_due(store):
    """J7: the clock never changes a mark. Wrong versions caught: an entry unconfirmed or unwitnessed for long marked
    due at a landing that does not touch it; a landing read twice writing twice; a clock read in the module."""
    r, j, e = store
    at = items(r, git(r, "rev-parse", "HEAD"))
    old = entry(j, at, "alpha calls beta first", ("pkg/a.py",), ["pkg/a.py#function:alpha"],
                t="2001-01-01T00:00:00+00:00")
    older = entry(j, at, "gamma is unused", ("pkg/c.py",), ["pkg/c.py#function:gamma"], t="1999-01-01T00:00:00+00:00")
    j.record("witnessed", old, by="check", ref="pytest in 2001", t="2001-01-02T00:00:00+00:00")
    edit(r, "README.md", "words", "other words")
    c2 = commit(r, 1, "readme")
    n = len(j.records)
    assert [i for i, _, _ in on_landing(j, str(r), c2)] == [e["readme"]]
    assert [i for i, _, _ in on_landing(j, str(r), c2)] == [] and len(j.records) == n + 1
    assert (j.get(old).state, j.marks(old).due, j.get(older).state, j.marks(older).due) == \
        ("settled", (), "unconfirmed", ())
    src = (pathlib.Path(__file__).parent / "invalidate.py").read_text()
    assert not any(w in src for w in ("import time", "datetime", "time.time", "now(")), "no clock path"
