"""refresh_at, worktree_map and span_ids on hand-made repositories (no real data). Run in ctree-counts:1 with in-image.sh."""
import os
import sqlite3
import subprocess

import pytest

import maps.core as core  # first: it makes filefind.stores importable without numpy
import filefind.stores.build as sb
from filefind.stores.build import dump_rows, open_store
from maps import map_at, refresh_at, span_ids, unparsed, worktree_map
from maps.test_maps import T0, git

A_PY = "from pkg.b import beta\n\ndef alpha():\n    return beta()\n\ndef alpha():\n    return 2\n"
B_PY = "def beta():\n    return 1\n"
STORE_TABLES = ("files", "spans", "symbols", "refs", "imports", "import_units", "edges")  # not the history


@pytest.fixture()
def repo(tmp_path, monkeypatch):
    monkeypatch.setenv("CTREE_MAPS_DIR", str(tmp_path / "maps"))
    for f in (core._common_dir, core._root_of, core._reflog):
        f.cache_clear()
    r = tmp_path / "proj"
    r.mkdir()
    git(r, "init", "-q", "-b", "main")
    (r / "pkg").mkdir()
    (r / "pkg" / "a.py").write_text(A_PY)
    (r / "pkg" / "b.py").write_text(B_PY)
    (r / "pkg" / "u.py").write_text("def untouched():\n    return 0\n")
    (r / "README.md").write_text("words\n")
    (r / "tool.go").write_text("package main\n")
    (r / ".gitignore").write_text("*.log\n")
    git(r, "add", "-A")
    git(r, "commit", "-q", "-m", "one", t=T0)
    c1 = git(r, "rev-parse", "HEAD")
    (r / "pkg" / "a.py").write_text("# header\n# header 2\n" + A_PY)  # alpha moves down two lines, text the same
    (r / "pkg" / "b.py").write_text("def gamma():\n    return 3\n\n" + B_PY.replace("1", "10"))  # beta's text changes
    (r / "pkg" / "c.py").write_text("from pkg.b import gamma\n")
    (r / "latin.py").write_bytes(b"x = '\xe9'\n")
    git(r, "rm", "-q", "README.md")
    git(r, "add", "-A")
    git(r, "commit", "-q", "-m", "two", t=T0 + 100)
    c2 = git(r, "rev-parse", "HEAD")
    git(r, "mv", "pkg/u.py", "pkg/v.py")
    git(r, "commit", "-q", "-am", "three", t=T0 + 200)
    c3 = git(r, "rev-parse", "HEAD")
    return r, c1, c2, c3


def rows(p):
    con = open_store(p)
    try:
        return dump_rows(con), unparsed(con)
    finally:
        con.close()


class Spy:
    """Counts the files that are really parsed (the hook the refresh leaves in place for what it cannot reuse)."""
    def __init__(self, monkeypatch):
        self.paths, real = [], sb.parse_file
        self.undo = lambda: setattr(sb, "parse_file", real)

        def parse(path, text, cfg):
            self.paths.append(path)
            return real(path, text, cfg)
        monkeypatch.setattr(sb, "parse_file", parse)


def fresh(repo_path, commit, tmp_path, monkeypatch, tag):
    """The map a fresh build gives, in a maps folder of its own."""
    monkeypatch.setenv("CTREE_MAPS_DIR", str(tmp_path / f"fresh-{tag}"))
    p = map_at(str(repo_path), commit)
    monkeypatch.setenv("CTREE_MAPS_DIR", str(tmp_path / "maps"))
    return p


def test_refresh_equals_a_fresh_build_and_parses_only_what_changed(repo, tmp_path, monkeypatch):
    r, c1, c2, c3 = repo
    map_at(str(r), c1)
    spy = Spy(monkeypatch)
    p2 = refresh_at(str(r), c2, c1)
    assert p2 == os.path.join(os.environ["CTREE_MAPS_DIR"], "proj", f"{c2}.sqlite")
    assert sorted(spy.paths) == ["pkg/a.py", "pkg/b.py", "pkg/c.py"]  # u.py and README.md reused (latin.py: not UTF-8)
    spy.undo()
    assert rows(p2) == rows(fresh(r, c2, tmp_path, monkeypatch, "2"))
    spy = Spy(monkeypatch)
    p3 = refresh_at(str(r), c3, c2)  # a rename: the new path is parsed (its ids hold the path), the rest is reused
    assert sorted(spy.paths) == ["pkg/v.py"]
    spy.undo()
    assert rows(p3) == rows(fresh(r, c3, tmp_path, monkeypatch, "3"))
    assert not [f for f in os.listdir(os.path.dirname(p3)) if f.endswith(".tmp")]


def test_refresh_backwards_and_across_two_commits_and_from_a_cold_cache(repo, tmp_path, monkeypatch):
    r, c1, c2, c3 = repo
    p1 = refresh_at(str(r), c1, c3)  # base not cached yet: built first, then refreshed from
    assert os.path.isfile(os.path.join(os.path.dirname(p1), f"{c3}.sqlite"))
    assert rows(p1) == rows(fresh(r, c1, tmp_path, monkeypatch, "1"))
    mtime = os.stat(p1).st_mtime_ns
    assert refresh_at(str(r), c1, c3) == p1 and os.stat(p1).st_mtime_ns == mtime  # cached, never rebuilt
    p2 = refresh_at(str(r), c2, c1)
    assert rows(p2) == rows(fresh(r, c2, tmp_path, monkeypatch, "2"))


def test_refresh_refuses_what_map_at_refuses(repo):
    r, c1, _, _ = repo
    for args in (("unknown", c1, c1), (str(r), "unknown", c1), (str(r), c1, "f" * 40)):
        with pytest.raises(core.MapUnavailable):
            refresh_at(*args)


def test_a_span_that_did_not_change_keeps_its_id_and_hash(repo):
    r, c1, c2, c3 = repo
    s1, s2 = (span_ids(sqlite3.connect(map_at(str(r), c))) for c in (c1, c2))
    assert all(len(s) == len({v[0] for v in s.values()}) for s in (s1, s2))  # stable ids are unique in a map
    # alpha moved two lines down with the same text: the map's own id changed, the stable id and the hash did not
    old_alpha = [k for k in s1 if k.startswith("pkg/a.py#function:alpha:")]
    new_alpha = [k for k in s2 if k.startswith("pkg/a.py#function:alpha:")]
    assert len(old_alpha) == len(new_alpha) == 2 and not set(old_alpha) & set(new_alpha)
    assert {s1[k] for k in old_alpha} == {s2[k] for k in new_alpha}
    assert len({s1[k][0] for k in old_alpha}) == 2  # a name defined twice in a file: two distinct stable ids
    # beta's text changed: same stable id, other hash
    (ob,) = [v for k, v in s1.items() if k.startswith("pkg/b.py#function:beta:")]
    (nb,) = [v for k, v in s2.items() if k.startswith("pkg/b.py#function:beta:")]
    assert ob[0] == nb[0] and ob[1] != nb[1]
    # a new symbol has a new stable id; a deleted file's spans are gone
    assert not any(v[0].startswith("pkg/b.py#function:gamma") for v in s1.values())
    assert any(v[0].startswith("pkg/b.py#function:gamma") for v in s2.values())
    assert not any(v[0].startswith("README.md") for v in s2.values()) and any(v[0].startswith("README.md") for v in s1.values())
    # an untouched file: every span the same, ids and hashes
    assert {v for v in s1.values() if v[0].startswith("pkg/u.py")} == {v for v in span_ids(sqlite3.connect(map_at(str(r), c2))).values() if v[0].startswith("pkg/u.py")}


def test_the_work_tree_map_has_the_uncommitted_changes_and_stays_apart(repo, tmp_path, monkeypatch):
    r, c1, c2, c3 = repo
    commit_cache = os.path.join(os.environ["CTREE_MAPS_DIR"], "proj")
    clean = worktree_map(str(r))  # nothing changed: the map of HEAD, in the work-tree place
    assert rows(clean) == rows(map_at(str(r), c3))
    assert not os.path.dirname(clean) == commit_cache
    (r / "pkg" / "c.py").write_text("from pkg.b import gamma\n\ndef delta():\n    return gamma()\n")  # tracked, modified
    (r / "pkg" / "new.py").write_text("def fresh_one():\n    return 1\n")                              # untracked
    (r / "pkg" / "staged.py").write_text("def staged_one():\n    return 1\n")                          # staged, not committed
    git(r, "add", "pkg/staged.py")
    os.remove(r / "pkg" / "b.py")                                                                       # deleted
    (r / "debug.log").write_text("def ignored():\n    pass\n")                                         # ignored
    git(r, "status", "--porcelain")  # (git status itself refreshes the index; do it before the measure)
    before = (r / ".git" / "index").read_bytes(), os.stat(r / ".git" / "index").st_mtime_ns
    wt = worktree_map(str(r))
    assert ((r / ".git" / "index").read_bytes(), os.stat(r / ".git" / "index").st_mtime_ns) == before  # index untouched
    assert sorted(os.listdir(commit_cache)) == sorted(f"{c}.sqlite" for c in (c3,)), "only commit maps in the commit cache"
    assert os.path.dirname(wt) != commit_cache
    # the same tree committed on a clone of the history gives the same store (history rows differ by one commit)
    full = tmp_path / "clone"
    git(tmp_path, "clone", "-q", str(r), str(full))
    for rel in ("pkg/c.py", "pkg/new.py", "pkg/staged.py"):
        (full / rel).write_text((r / rel).read_text())
    os.remove(full / "pkg" / "b.py")
    git(full, "add", "-A")
    git(full, "commit", "-q", "-m", "wip", t=T0 + 300)
    monkeypatch.setenv("CTREE_MAPS_DIR", str(tmp_path / "other"))
    ref = open_store(map_at(str(full), git(full, "rev-parse", "HEAD")))
    monkeypatch.setenv("CTREE_MAPS_DIR", str(tmp_path / "maps"))
    got = open_store(wt)
    for t in STORE_TABLES + ("words",):
        assert sorted(got.execute(f"SELECT * FROM {t}")) == sorted(ref.execute(f"SELECT * FROM {t}")), t
    assert got.execute("SELECT count(*) FROM commits").fetchone()[0] == 3  # HEAD's history, no invented commit
    paths = {p for (p,) in got.execute("SELECT path FROM files")}
    assert {"pkg/new.py", "pkg/staged.py"} <= paths and "pkg/b.py" not in paths and "debug.log" not in paths
    # edited again: the next call shows it, and the commit map of HEAD is not touched
    (r / "pkg" / "new.py").write_text("def fresh_two():\n    return 2\n")
    wt2 = worktree_map(str(r))
    assert wt2 == wt
    assert {n for (n,) in open_store(wt2).execute("SELECT name FROM symbols")} >= {"fresh_two"}
    assert not {n for (n,) in open_store(wt2).execute("SELECT name FROM symbols")} & {"fresh_one"}


def test_the_work_tree_map_of_a_linked_worktree_and_a_symlink(repo, tmp_path):
    r, c1, c2, c3 = repo
    wt = tmp_path / "wt"
    git(r, "worktree", "add", "-q", "-b", "side", str(wt), c2, t=T0 + 400)
    (wt / "pkg" / "w.py").write_text("def w():\n    return 1\n")
    os.symlink("a.py", wt / "pkg" / "link.py")
    con = open_store(worktree_map(str(wt)))
    assert "pkg/w.py" in {p for (p,) in con.execute("SELECT path FROM files")}
    assert con.execute("SELECT mode FROM files WHERE path='pkg/link.py'").fetchone() == ("120000",)
    assert con.execute("SELECT count(*) FROM commits").fetchone()[0] == 2  # side's HEAD is c2: two commits
