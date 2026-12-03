"""map_at and resolve on hand-made repositories (no real data). Run in ctree-counts:1 with in-image.sh."""
import os
import sqlite3
import subprocess

import pytest

import maps.core as core
from maps import UNKNOWN, MapUnavailable, map_at, resolve, resolve_detail, unparsed

T0 = 1_700_000_000  # commit times of the fixture: T0, T0 + 100, ... (reflog times follow the committer date)


def git(cwd, *args, t=None):
    env = {**os.environ, "GIT_AUTHOR_NAME": "a", "GIT_AUTHOR_EMAIL": "a@x", "GIT_COMMITTER_NAME": "a",
           "GIT_COMMITTER_EMAIL": "a@x", "GIT_CONFIG_GLOBAL": os.devnull}
    if t is not None:
        env["GIT_AUTHOR_DATE"] = env["GIT_COMMITTER_DATE"] = f"@{t} +0000"
    return subprocess.run(["git", *args], cwd=cwd, env=env, check=True, capture_output=True).stdout.decode().strip()


@pytest.fixture()
def repo(tmp_path, monkeypatch):
    monkeypatch.setenv("CTREE_MAPS_DIR", str(tmp_path / "maps"))
    for f in (core._common_dir, core._root_of, core._reflog):
        f.cache_clear()
    r = tmp_path / "proj"
    r.mkdir()
    git(r, "init", "-q", "-b", "main")
    (r / "pkg").mkdir()
    (r / "pkg" / "a.py").write_text("from pkg.b import beta\n\ndef alpha():\n    return beta()\n")
    (r / "pkg" / "b.py").write_text("def beta():\n    return 1\n")
    git(r, "add", "-A")
    git(r, "commit", "-q", "-m", "one", t=T0)
    c1 = git(r, "rev-parse", "HEAD")
    (r / "tool.go").write_text("package main\n")
    (r / "latin.py").write_bytes(b"x = '\xe9'\n")
    (r / "README.md").write_text("words\n")
    git(r, "add", "-A")
    git(r, "commit", "-q", "-m", "two", t=T0 + 100)
    c2 = git(r, "rev-parse", "HEAD")
    return r, c1, c2


def test_map_at_builds_once_and_lists_what_it_could_not_parse(repo):
    r, c1, c2 = repo
    p = map_at(str(r), c2)
    assert p == os.path.join(os.environ["CTREE_MAPS_DIR"], "proj", f"{c2}.sqlite")
    con = sqlite3.connect(p)
    assert unparsed(con) == [("latin.py", "not-utf8"), ("tool.go", "grammar")]
    files = {x for (x,) in con.execute("SELECT path FROM files")}
    assert files == {"pkg/a.py", "pkg/b.py", "README.md"}  # unparsed files are not in the map: unknown, not empty
    assert {x for (x,) in con.execute("SELECT name FROM symbols")} == {"alpha", "beta"}
    assert con.execute("SELECT count(*) FROM commits").fetchone()[0] == 2
    assert ("pkg/a.py", "pkg/b.py", "import") in set(con.execute("SELECT src, dst, kind FROM edges"))
    con.close()
    mtime = os.stat(p).st_mtime_ns
    assert map_at(str(r) + "/", c2) == p and os.stat(p).st_mtime_ns == mtime  # cached, never rebuilt
    p1 = map_at(str(r), c1)
    con = sqlite3.connect(p1)
    assert con.execute("SELECT count(*) FROM commits").fetchone()[0] == 1 and unparsed(con) == []
    assert not [f for f in os.listdir(os.path.dirname(p)) if f.endswith(".tmp")]


def test_map_at_refuses_unknowns_and_missing_commits(repo):
    r, c1, _ = repo
    for args in ((UNKNOWN, c1), (str(r), UNKNOWN), (str(r), "f" * 40)):
        with pytest.raises(MapUnavailable):
            map_at(*args)
    assert not (core.maps_dir() / "proj" / f"{'f' * 40}.sqlite").exists()


def test_resolve_follows_head_through_time_and_worktrees(repo, tmp_path):
    r, c1, c2 = repo
    a = str(r / "pkg" / "a.py")
    assert resolve(a, "/", T0 + 50) == (str(r), c1)
    assert resolve(a, "/", T0 + 100) == (str(r), c2)
    assert resolve(None, str(r / "pkg"), T0 + 5000) == (str(r), c2)
    assert resolve(str(r / "gone" / "x.py"), None, T0 + 50) == (str(r), c1)  # deleted path: nearest folder
    git(r, "checkout", "-q", c1, t=T0 + 200)  # detached HEAD back at c1
    core._reflog.cache_clear()
    assert resolve(a, None, T0 + 250) == (str(r), c1)
    assert resolve(a, None, "2023-11-14T22:15:50Z") == (str(r), c2)  # ISO time, T0 + 150
    wt = tmp_path / "wt"
    git(r, "worktree", "add", "-q", "-b", "side", str(wt), c2, t=T0 + 300)
    (wt / "pkg" / "c.py").write_text("def gamma():\n    return 3\n")
    git(wt, "add", "-A")
    git(wt, "commit", "-q", "-m", "three", t=T0 + 400)
    c3 = git(wt, "rev-parse", "HEAD")
    assert resolve(str(wt / "pkg" / "c.py"), str(r), T0 + 450) == (str(wt), c3)
    assert resolve(str(wt / "pkg" / "c.py"), None, T0 + 350) == (str(wt), c2)
    p = map_at(str(wt), c3)  # a worktree is mapped from the main repository's objects, under its name
    assert p.endswith(f"/proj/{c3}.sqlite")
    assert ("pkg/c.py",) in set(sqlite3.connect(p).execute("SELECT path FROM files"))


def test_resolve_unknowns_and_the_fallback_before_the_reflog(repo, tmp_path):
    r, c1, _ = repo
    assert resolve("/", None, T0) == (UNKNOWN, UNKNOWN)
    outside = tmp_path / "plain"
    outside.mkdir()
    assert resolve(str(outside / "f.py"), str(r), T0 + 50) == (UNKNOWN, UNKNOWN)  # the path wins over the cwd
    assert resolve("relative/x.py", None, T0) == (UNKNOWN, UNKNOWN)
    assert resolve_detail(str(r), None, T0 - 10) == (str(r), UNKNOWN, UNKNOWN)  # before any commit
    os.remove(r / ".git" / "logs" / "HEAD")
    core._reflog.cache_clear()
    assert resolve_detail(str(r), None, T0 + 50) == (str(r), c1, "before-reflog")


def test_a_partial_clone_is_mapped_from_its_full_clone(repo, tmp_path, monkeypatch):
    r, c1, _ = repo
    full = tmp_path / "full-clone"
    git(tmp_path, "clone", "-q", str(r), str(full))
    monkeypatch.setitem(core.BUILD_FROM, str(r), str(full))
    p = map_at(str(r), c1)
    assert p.endswith(f"/full-clone/{c1}.sqlite")
