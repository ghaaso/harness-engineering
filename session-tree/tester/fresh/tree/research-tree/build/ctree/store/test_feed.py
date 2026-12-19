"""The witness feed, the checks file's upkeep and the import of the job's hand-made store (piece 2.3b, unit
ct-witness-feed) on hand-made repositories, claims and files. Run in ctree-counts:1 with in-image.sh. Each test names
the wrong version it catches."""
import json
import pathlib

import pytest

import maps.core as core  # first: it makes filefind.stores importable without numpy
from hook.storefile import checks as checks_file
from lookup import Trace
from lookup.scrub import Scrubber
from maps.test_maps import T0, git
from store.entry import make_gate
from store.feed import Run, check_record, on_place_commit, run_tests, sync_checks
from store.importer import import_store
from store.journal_iface import CHECK_TESTS, FakeJournal, digest
from store.jsonl import StoreError

TEST_A = "def test_alpha():\n    assert 1 + 1 == 2\n\n\ndef test_beta():\n    assert True\n"
SPEC = {"dir": "mem", "cmd": ["python", "-m", "pytest", "-q", "-p", "no:cacheprovider", "-rA", "."], "links": [],
        "timeout": 120}


@pytest.fixture()
def repo(tmp_path, monkeypatch):
    monkeypatch.setenv("CTREE_MAPS_DIR", str(tmp_path / "maps"))
    for f in (core._common_dir, core._root_of, core._reflog):
        f.cache_clear()
    r = tmp_path / "proj"
    (r / "mem").mkdir(parents=True)
    (r / "mem" / "test_a.py").write_text(TEST_A)
    (r / "mem" / "util.py").write_text("def one():\n    return 1\n")
    (r / "notes").mkdir()
    (r / "notes" / "keep.txt").write_text("x\n")
    git(r, "init", "-q", "-b", "main")
    git(r, "add", "-A")
    git(r, "commit", "-q", "-m", "first", t=T0)
    return r, git(r, "rev-parse", "HEAD")


def commit(r, n, msg="memory-bench P1: a place"):
    git(r, "add", "-A")
    git(r, "commit", "-q", "-m", msg, t=T0 + 100 * n)
    return git(r, "rev-parse", "HEAD")


def fin(j, claim, places=("mem/util.py",), **kw):
    return j.file(kind=kw.pop("kind", "finding"), claim=claim, job="T1/P1", session="s1", places=places, **kw)


# ---- the test run: on git archive of the commit, in a copy

def test_the_run_is_on_the_commit_not_the_work_tree(repo):
    """Wrong versions: pytest run in the work tree (an uncommitted fix passes, an uncommitted break fails); the passed
    ids not read."""
    r, c0 = repo
    (r / "mem" / "test_a.py").write_text(TEST_A + "\n\ndef test_gamma():\n    assert False\n")   # not committed
    run = run_tests(str(r), c0, SPEC)
    assert run.ok and sorted(run.passed) == ["test_a.py::test_alpha", "test_a.py::test_beta"]
    c1 = commit(r, 1)
    bad = run_tests(str(r), c1, SPEC)
    assert not bad.ok and "test_a.py::test_alpha" in bad.passed


def test_a_run_that_collects_nothing_is_not_a_pass_and_links_are_made(repo, tmp_path):
    """Wrong versions: exit 0 with no test taken as a pass; a linked folder (clinic-lite) missing in the copy."""
    r, c0 = repo
    empty = dict(SPEC, cmd=["python", "-m", "pytest", "-q", "-p", "no:cacheprovider", "-rA", ".", "-k", "nomatch"])
    assert not run_tests(str(r), c0, empty).ok
    (tmp_path / "ext").mkdir()
    (tmp_path / "ext" / "data.txt").write_text("d")
    (r / "mem" / "test_l.py").write_text("import os\n\n\ndef test_l():\n    assert os.path.exists('linked/data.txt')\n")
    c1 = commit(r, 1)
    spec = dict(SPEC, links=[["linked", str(tmp_path / "ext")]])
    assert run_tests(str(r), c1, spec).ok and not run_tests(str(r), c1, SPEC).ok


# ---- the feed at a place commit

def ok_run(*ids):
    return lambda repo, commit, spec: Run(True, tuple(ids), "")


def test_a_passing_check_that_cites_an_entry_witnesses_it_and_a_use_followed_by_a_pass_witnesses_a_used_one(repo):
    """Wrong versions: every entry witnessed by any pass; the delivered ids not read; a witness of the wrong kind."""
    r, c0 = repo
    j = FakeJournal()
    cites = fin(j, "one returns one", body="Shown by test_alpha in test_a.py.")
    used = fin(j, "util has one function")
    other = fin(j, "an unrelated claim", places=("notes/keep.txt",))
    g = make_gate("tested", j, Scrubber(()))
    rep = on_place_commit(j, g, str(r), c0, arm="tested", delivered=(used, "ks-gone-000000"),
                          run=ok_run("test_a.py::test_alpha"), spec=SPEC, invalidate=False)
    assert j.marks(cites).witnesses[0][0] == "check" and j.marks(cites).state == "settled"
    assert j.marks(used).witnesses[0][0] == "use" and j.marks(used).state == "settled"
    assert j.marks(other).state == "unconfirmed" and rep["ok"] is True
    assert sorted(w[0] for w in rep["witnessed"]) == sorted([cites, used])


def test_a_failed_run_witnesses_nothing_and_marks_nothing_against(repo):
    """Wrong versions: a use witnessed without the pass; a failed check as a mark against (marks against come from a
    lens only, J5)."""
    r, c0 = repo
    j = FakeJournal()
    used = fin(j, "util has one function")
    g = make_gate("tested", j, Scrubber(()))
    rep = on_place_commit(j, g, str(r), c0, arm="tested", delivered=(used,),
                          run=lambda *a: Run(False, ("test_a.py::test_beta",), "boom"), spec=SPEC, invalidate=False)
    assert rep["ok"] is False and j.marks(used).state == "unconfirmed" and j.marks(used).against == ()


def test_the_landing_marks_due_before_the_witness_and_the_witness_clears_it(repo):
    """Wrong versions: the witness before the invalidation (a stale entry stays settled and unmarked); no invalidation
    at the place commit."""
    r, c0 = repo
    j = FakeJournal()
    from store.test_invalidate import items
    at = items(r, c0)
    sid = [k for k in at if k.startswith("mem/util.py#")][0]
    e = j.file(kind="finding", claim="util's one returns one", job="T1/P1", session="s1", places=("mem/util.py",),
               trace=(Trace("mem/util.py", at[sid], sid),), body_only=True)
    j.record("witnessed", e, by="check", ref="earlier")
    (r / "mem" / "util.py").write_text("def one():\n    return 2\n")
    c1 = commit(r, 1)
    g = make_gate("tested", j, Scrubber(()))
    rep = on_place_commit(j, g, str(r), c1, arm="tested", delivered=(), run=ok_run("test_a.py::test_beta"), spec=SPEC)
    assert [x[0] for x in rep["invalidated"]] == [e] and j.marks(e).state == "stale"    # nothing cited or used it
    rep = on_place_commit(j, g, str(r), c1, arm="tested", delivered=(e,), run=ok_run("test_a.py::test_beta"),
                          spec=SPEC, invalidate=False)
    assert j.marks(e).due == () and j.marks(e).state == "settled" and rep["witnessed"] == [(e, "use")]


def test_the_latest_arm_has_no_witness_and_no_invalidation(repo):
    """Wrong version: the feed run in both arms."""
    r, c0 = repo
    j = FakeJournal()
    used = fin(j, "util has one function")
    called = []
    rep = on_place_commit(j, make_gate("latest", j, Scrubber(())), str(r), c0, arm="latest", delivered=(used,),
                          run=lambda *a: called.append(1) or Run(True, ("x",), ""), spec=SPEC)
    assert rep == {} and called == [] and j.marks(used).witnesses == ()


# ---- the checks file, in step with the journal

def armed(j, eid, check):
    j.record("check_proposed", eid, check=check)
    j.record("check_passed", eid, check=check, tests={k: True for k in CHECK_TESTS})


def test_the_checks_file_follows_every_check_record_and_never_lags(tmp_path):
    """Wrong versions: written once; a disarmed check left in the file; a rewrite that loses the other checks."""
    j, path = FakeJournal(), str(tmp_path / "checks.jsonl")
    a, b = fin(j, "rule a", kind="ruling"), fin(j, "rule b", kind="ruling")
    ca, cb = {"kind": "write_path", "paths": ["a/**"]}, {"kind": "command", "words": ["rm"]}
    j.record("check_proposed", a, check=ca)
    assert sync_checks(j, path) is True and checks_file(path) == {}     # a proposed check is not armed: no line
    check_record(j, path, "check_passed", a, check=ca, tests={k: True for k in CHECK_TESTS})
    check_record(j, path, "check_proposed", b, check=cb)
    check_record(j, path, "check_passed", b, check=cb, tests={k: True for k in CHECK_TESTS})
    assert checks_file(path) == {a: ca, b: cb}
    check_record(j, path, "check_failed", a, because="refused correct work")
    assert checks_file(path) == {b: cb}
    assert sync_checks(j, path) is False                # in step: nothing to write


# ---- the import of the hand-made store

def row(claim, kind="finding", ending="Settled by a check that passed: pytest.", slug="slug", **kw):
    d = {"kind": kind, "claim": claim, "body": f"Body. {ending}", "places": ["mem/util.py"],
         "trace": [{"path": "mem/util.py", "hash": "ab" * 32, "span": None}]}
    d.update(kw)
    d["id"] = f"ks-{slug}-{digest(d)[:6]}"
    return dict(d, state="settled", body_only=True, handles=[["ident", "one"]], not_when=[], superseded_by=None)


def write(path, rows):
    pathlib.Path(path).write_text("".join(json.dumps(x) + "\n" for x in rows))
    return str(path)


def test_the_import_keeps_ids_and_states_and_the_checks(tmp_path):
    """Wrong versions: new ids from the claim's slug; a ruling settled by a check (it must be the owner's word); a
    finding left unconfirmed; the checks lost."""
    j = FakeJournal()
    rows = [row("rule one", "ruling", "Settled by the owner's word: PLAN.md:5.", "events-append-only-and-the-triggers-kept"),
            row("a decision", "decision", "Settled by the owner's word: PLAN.md:6.", "sqlite"),
            row("a fact", "fact", slug="the-fact"), row("a finding", "finding", slug="odd-slug-here")]
    chk = [{"id": rows[0]["id"], "act_check": {"kind": "write_path", "paths": ["mem/**"]}, "control": {"fires": []}}]
    rep = import_store(j, write(tmp_path / "s.jsonl", rows), write(tmp_path / "c.jsonl", chk))
    assert rep["ids"] == [r["id"] for r in rows]
    st = [j.marks(r["id"]) for r in rows]
    assert [m.state for m in st] == ["settled"] * 4
    assert [m.witnesses[0][0] for m in st] == ["owner", "owner", "check", "check"]
    assert j.marks(rows[0]["id"]).check == "proposed" and j.marks(rows[0]["id"]).act_check == chk[0]["act_check"]
    assert j.marks(rows[0]["id"]).job == "owner"
    n = len(j.records)
    again = import_store(j, str(tmp_path / "s.jsonl"), str(tmp_path / "c.jsonl"))      # twice: nothing doubled
    assert again["ids"] == rep["ids"] and len(j.records) == n
    assert len([r for r in j.records if r["rec"] == "check_proposed"]) == 1


def test_an_import_with_an_id_that_does_not_match_its_content_writes_nothing(tmp_path):
    """Wrong version: the first rows written before the bad one is found."""
    j = FakeJournal()
    good, bad = row("rule one", "ruling", "Settled by the owner's word: PLAN.md:5."), row("a fact", "fact")
    bad["id"] = "ks-a-fact-000000"
    with pytest.raises(StoreError):
        import_store(j, write(tmp_path / "s.jsonl", [good, bad]))
    assert j.records == []
    nobody = row("no ending", "fact", ending="No ending here.")
    with pytest.raises(StoreError):
        import_store(j, write(tmp_path / "s2.jsonl", [nobody]))
    assert j.records == []
