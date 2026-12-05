"""The journal over the home's file (piece 2.1, unit ct-journal): append-only, the index rebuilt from it alone, several
writers, the home rule, and 1.4's read side, the lookup and the hook run on it unchanged. Hand-made records and
temporary folders only. Run in ctree-counts:1 with in-image.sh. Each test names the wrong version it catches."""
import dataclasses
import json
import multiprocessing
import os
import shutil
import time

import pytest

import maps.core  # noqa: F401  first: it makes filefind.stores importable without numpy
from lookup import Entry
from lookup.test_steps import repo, run, ids  # noqa: F401  (a hand-made repository and its map)
from maps.test_maps import T0, git
from store import JsonlStore, StoreError, load
from store.home import HomeError
from store.journal import NAME, JournalStore
from store.journal_iface import CHECK_TESTS, FakeJournal, Repeat, canonical

ALL4 = {t: True for t in CHECK_TESTS}
CHECK = {"kind": "write_path", "paths": ["pkg/frozen.py"]}
FIX = os.path.join(os.path.dirname(__file__), "fixtures", "small.jsonl")


def js(tmp_path, name="home"):
    return JournalStore(tmp_path / name, create=True)


def put(j, claim="beta returns one", **kw):
    kw.setdefault("kind", "finding")
    kw.setdefault("places", ("pkg/b.py",))
    kw.setdefault("job", "job-1")
    kw.setdefault("session", "s1")
    return j.file(claim=claim, **kw)


def lines(j):
    return [json.loads(x) for x in j.path.read_bytes().splitlines()]


def busy(j):
    """A journal with every record kind in it; returns the ids it filed."""
    a = put(j)
    r = put(j, "pkg is frozen", kind="ruling", places=("pkg/",), job="job-2")
    j.record("witnessed", a, by="check", ref="r1")
    j.record("witnessed", r, by="owner", ref="STATE.md:9")
    j.record("repeated", a, job="job-3", session="s3")
    j.record("against", r, by="lens", ref="l1", because="seems old")
    j.record("invalidated", a, cause="escape", ref="beta changed")
    j.record("check_proposed", r, check=CHECK)
    j.record("check_passed", r, check=CHECK, tests=ALL4)
    b = put(j, "beta is pure", supersedes=(a,), because="refined", job="job-2")
    q = put(j, "which gamma do we keep", kind="open_question", places=("pkg/c.py",), differs=(b,))
    return a, r, b, q


# ---- the journal is append-only; a state change is a new record

def test_the_journal_is_append_only(tmp_path):
    """Wrong version caught: a mark written by rewriting the entry's line (or the file): earlier bytes change."""
    j = js(tmp_path)
    a = put(j)
    steps = [lambda: j.record("witnessed", a, by="check", ref="r1"),
             lambda: j.record("invalidated", a, cause="trace", ref="pkg/b.py"),
             lambda: j.record("against", a, by="lens", ref="l1", because="b"),
             lambda: j.record("check_proposed", a, check=CHECK),
             lambda: put(j, "beta is pure", supersedes=(a,), because="refined")]
    for step in steps:
        before = j.path.read_bytes()
        step()
        after = j.path.read_bytes()
        assert after.startswith(before) and after.count(b"\n") == before.count(b"\n") + 1
    assert j.get(a).state == "superseded" and j.get(a).claim == "beta returns one"
    assert [x["rec"] for x in lines(j)] == ["filed", "witnessed", "invalidated", "against", "check_proposed", "filed"]


def test_a_refused_record_writes_nothing(tmp_path):
    j = js(tmp_path)
    a = put(j)
    before = j.path.read_bytes()
    for bad in (lambda: j.record("witnessed", a, by="lens", ref="x"), lambda: put(j),
                lambda: j.record("check_passed", a, check=CHECK, tests=ALL4), lambda: put(j, "two\nclaims")):
        with pytest.raises(StoreError):
            bad()
        assert j.path.read_bytes() == before


# ---- the index is rebuilt from the journal alone

def test_the_index_is_rebuilt_from_the_journal_alone(tmp_path):
    """Wrong version caught: marks or entries kept beside the journal (in memory or a side file): a copy of the journal
    alone, or the fold of its records, answers differently."""
    j = js(tmp_path)
    got = busy(j)
    assert sorted(os.listdir(j.home)) == [NAME]                  # nothing else is kept in the home
    (tmp_path / "copy").mkdir()
    shutil.copy(j.path, tmp_path / "copy" / NAME)
    k = JournalStore(tmp_path / "copy")
    f = FakeJournal([{x: v for x, v in r.items() if x not in ("prev", "rid")} for r in lines(j)])
    for other in (k, f):
        for i in got:
            assert other.get(i) == j.get(i) and other.marks(i) == j.marks(i)
        assert other.checks() == j.checks() and other.filed_by("job-2") == j.filed_by("job-2") == (got[1], got[2])
        assert other.by_words("beta gamma", 5) == j.by_words("beta gamma", 5) and other.count() == j.count() == 4
    m = j.marks(got[0])
    assert (j.get(got[0]).state, m.superseded_by, m.repeats, m.due) == ("superseded", got[2], 1, ("escape", "beta changed"))
    assert j.get(got[1]).state == "settled" and j.checks() == {got[1]: CHECK} and j.marks(got[3]).differs == (got[2],)


def test_a_reader_sees_what_another_writer_appended(tmp_path):
    """Wrong version caught: an index read once at open and never brought up to date (KS 3.1's freshness check)."""
    j = js(tmp_path)
    k = JournalStore(j.home)
    a = put(j)
    assert k.get(a).state == "unconfirmed"
    j.record("witnessed", a, by="check", ref="r1")
    assert k.get(a).state == "settled" and k.marks(a).witnesses == (("check", "r1"),)
    b = put(k, "beta is pure")
    assert j.at_place("pkg/b.py") == {a, b} and j.filed_by("job-1") == (a, b)
    with pytest.raises(Repeat):
        put(j, "beta is pure")                                     # k's filing is seen before j appends


def test_an_edited_removed_or_moved_line_refuses_the_journal(tmp_path):
    """Wrong version caught: a reader that trusts or skips a bad line (a silent hole, or an entry changed in place)."""
    j = js(tmp_path)
    busy(j)
    raw = j.path.read_bytes().splitlines(keepends=True)
    rec0 = json.loads(raw[0])
    rec0["claim"] = "beta returns two"
    w1 = json.loads(raw[2])
    w1["ref"] = "r9"
    for n, bad in enumerate(([(canonical(rec0) + "\n").encode()] + raw[1:],      # content edited, rid kept
                             raw[:2] + [(canonical(w1) + "\n").encode()] + raw[3:],
                             raw[:1] + raw[2:],                                # a line removed
                             raw[:1] + [raw[2], raw[1]] + raw[3:],             # two lines swapped
                             raw + raw[-1:],                                   # a line twice
                             raw[:3] + [b"not json\n"] + raw[3:])):
        h = tmp_path / f"bad{n}"
        h.mkdir()
        (h / NAME).write_bytes(b"".join(bad))
        with pytest.raises(StoreError):
            JournalStore(h).count()


def test_a_journal_that_shrank_under_an_open_store_is_refused(tmp_path):
    """Wrong version caught: records removed from the end go unnoticed by a store that has read them."""
    j = js(tmp_path)
    busy(j)
    raw = j.path.read_bytes().splitlines(keepends=True)
    j.path.write_bytes(b"".join(raw[:-1]))
    with pytest.raises(StoreError, match="shrank"):
        j.count()


def test_a_torn_last_line_is_left_unread_and_cut_at_the_next_append(tmp_path):
    """Wrong version caught: the next record glued onto a dead writer's half line (the journal is then refused for
    good), or a half line read as a record."""
    j = js(tmp_path)
    a = put(j)
    good = j.path.read_bytes()
    with open(j.path, "ab") as f:
        f.write(b'{"rec":"witnessed","entry":"' + a.encode())
    k = JournalStore(j.home)
    assert k.count() == 1 and k.get(a).state == "unconfirmed"
    k.record("witnessed", a, by="check", ref="r1")
    after = j.path.read_bytes()
    assert after.startswith(good) and after.count(b"\n") == 2 and after.endswith(b"\n")
    assert JournalStore(j.home).get(a).state == "settled"


# ---- several writers at once

def _writer(home, a, w, n):
    j = JournalStore(home)
    for i in range(n):
        j.record("witnessed", a, by="use", ref=f"w{w}-{i}")
    try:
        put(j, "every writer files this", session=f"s{w}")
        return "filed"
    except Repeat:
        j.record("repeated", a, job="job-1", session=f"s{w}")
        return "repeat"


def test_several_processes_append_at_once_and_readers_never_fail(tmp_path):
    """Wrong version caught: appends without the lock, or with a fold not brought up to date under it: lost or
    interleaved lines, a broken chain, the same content filed twice."""
    j = js(tmp_path)
    a = put(j)
    ctx = multiprocessing.get_context("fork")
    with ctx.Pool(4) as pool:
        res = pool.starmap_async(_writer, [(str(j.home), a, w, 40) for w in range(4)])
        reads = 0
        while not res.ready():
            assert JournalStore(j.home).count() >= 1           # a reader never sees a half record or a broken chain
            reads += 1
            time.sleep(0.005)
        got = res.get(timeout=120)
    k = JournalStore(j.home)
    assert sorted(got) == ["filed", "repeat", "repeat", "repeat"] and reads > 0
    assert len(k.marks(a).witnesses) == 160 and k.marks(a).repeats == 3 and k.count() == 2
    assert len(lines(k)) == 1 + 160 + 1 + 3


# ---- the home

def test_the_store_lives_in_a_checked_home_and_never_starts_empty_by_mistake(tmp_path):
    """Wrong versions caught: a journal made inside a work tree; a wrong path that silently opens an empty store."""
    r = tmp_path / "proj"
    r.mkdir()
    git(r, "init", "-q", "-b", "main")
    with pytest.raises(HomeError):
        JournalStore(r / ".ctree", create=True)
    assert not (r / ".ctree").exists()
    with pytest.raises(FileNotFoundError):
        JournalStore(tmp_path / "nothing-here")
    j = js(tmp_path)
    a = put(j)
    assert JournalStore.load(str(j.path)).get(a).claim == "beta returns one"
    with pytest.raises(StoreError):
        JournalStore.load(str(j.home / "other.jsonl"))


# ---- 1.4's read side, the lookup and the hook, unchanged, on the journal

def journal_of(j, entries):
    """File 1.4-style entries and record what makes each one's state; -> {their id: the journal's id}."""
    m = {}
    order = sorted(entries, key=lambda e: e.superseded_by is None)    # an entry before the one superseding it
    for e in order:
        sup = tuple(m[x.id] for x in entries if x.superseded_by == e.id)
        m[e.id] = j.file(kind=e.kind, claim=e.claim, body=e.body, places=e.places, body_only=e.body_only,
                         handles=e.handles, trace=e.trace, not_when=e.not_when, job="fix", session="s",
                         supersedes=sup, because="fixture" if sup else "")
        if e.state == "settled":
            j.record("witnessed", m[e.id], by="owner" if e.kind == "ruling" else "check", ref="fixture")
    for e in entries:
        assert j.get(m[e.id]).state == e.state, e.id
    return m


def test_the_journal_answers_as_1_4s_store_on_its_fixture(tmp_path):
    """1.4's tests use ids that are not content hashes, so they run here as one comparison: the journal built from 1.4's
    fixture gives JsonlStore's answers on every key, every query of 1.4's tests, and every entry.
    Wrong version caught: a read side that differs from 1.4's (keys, word index, coverage, states)."""
    es = load(FIX)
    j = js(tmp_path)
    m = journal_of(j, es)
    ref = JsonlStore([dataclasses.replace(e, id=m[e.id], superseded_by=m.get(e.superseded_by)) for e in es])
    assert j.count() == ref.count() == 5
    for e in es:
        assert j.get(m[e.id]) == ref.get(m[e.id])
        for p in e.places + ("kit", "nope/"):
            assert j.at_place(p) == ref.at_place(p)
        for k, v in e.handles + (("ident", "nope"),):
            assert j.with_handle(k, v) == ref.with_handle(k, v)
    for q in ("alembic zzzunknownword", "migration head", "", "zzzunknownword", "an of", "the", "build fails",
              "kit folder", "the pilot database sqlite", "gradle android build broke unknownword", "edit"):
        for lim in (1, 10):
            a, b = j.by_words(q, lim), ref.by_words(q, lim)
            assert [i for i, _ in a] == [i for i, _ in b] and [c for _, c in a] == pytest.approx([c for _, c in b])
    with pytest.raises(KeyError):
        j.get("zz")


def test_the_lookup_over_the_journal_binds_a_ruling_at_its_area(repo, tmp_path):
    """1.4's lookup test on the journal. Wrong version caught: places stored in another form than the lookup's keys."""
    j = js(tmp_path, "store-home")
    r = put(j, "pkg is frozen", kind="ruling", body="whole body", places=("pkg/",))
    f = put(j, "beta returns one", kind="fact", places=("pkg/b.py",))
    o = put(j, "which gamma", kind="open_question", places=("pkg/c.py",))
    j.record("witnessed", r, by="owner", ref="o")
    j.record("witnessed", f, by="check", ref="c")
    res = run(repo, None, store=j, path="pkg/a.py")
    assert ids(res.binding) == [r, f] and res.binding[0].entry.body == "whole body"
    assert o not in ids(res.binding)
    res = run(repo, None, store=j, kind="prompt", text="which gamma")
    assert "open" in next(c for c in res.others if c.id == o).labels


def test_the_hook_runs_unchanged_on_the_journal(tmp_path, monkeypatch):
    """The hook (1.2) with only its config pointing at the journal. Wrong versions caught: a journal whose lines the
    hook's checks reader takes for act checks (an unarmed check that refuses, or a crash that fails the hook open);
    a store the hook's loader cannot open."""
    from hook import Config, handle
    from hook.fixture import NOW, Spy, event, log_records, make_repo, write_jsonl
    root, mp = make_repo(tmp_path, monkeypatch)
    j = js(tmp_path, "store-home")
    e = put(j, "small is kept tiny", places=("pkg/small.py",), body="the body of small")
    rz = put(j, "frozen.py is frozen", kind="ruling", places=("pkg/frozen.py",), body="ask the owner first")
    for i, by in ((e, "check"), (rz, "owner")):
        j.record("witnessed", i, by=by, ref="t")
    j.record("check_proposed", rz, check=CHECK)

    def call(name, tool, ti, checks):
        ck = write_jsonl(tmp_path / "checks.jsonl", [{"id": i, "act_check": c} for i, c in checks.items()])
        cfg = Config(root=root, map=mp, store=str(j.path), log_dir=str(tmp_path / "log"), checks=ck,
                     store_loader="store.journal:JournalStore.load")
        out = handle(event(name, tool, ti, transcript=write_jsonl(tmp_path / "t.jsonl", []), root=root), cfg,
                     deliver=Spy(), now=NOW)
        assert log_records(cfg)[-1]["error"] is None
        return (out or {}).get("hookSpecificOutput", {})

    h = call("PreToolUse", "Read", {"file_path": f"{root}/pkg/small.py"}, j.checks())
    assert e in h["additionalContext"] and "the body of small" in h["additionalContext"]
    edit = {"file_path": f"{root}/pkg/frozen.py", "old_string": "2", "new_string": "3"}
    assert call("PreToolUse", "Edit", edit, j.checks()).get("permissionDecision") != "deny"   # proposed only
    j.record("check_passed", rz, check=CHECK, tests=ALL4)
    h = call("PreToolUse", "Edit", edit, j.checks())
    assert h["permissionDecision"] == "deny" and rz in h["permissionDecisionReason"]
