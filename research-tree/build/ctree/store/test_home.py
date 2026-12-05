"""The store's home (piece 2.1; A S11 as tuned, KS 3.1): one per repository and machine, outside every work tree.
Temporary folders only. Run in ctree-counts:1 with in-image.sh. Each test names the wrong version it catches."""
import os

import pytest

import maps.core  # noqa: F401  first: it makes filefind.stores importable without numpy
from maps.test_maps import T0, git
from store.home import BASE_ENV, HomeError, check_home, home_for


def make(path):
    path.mkdir(parents=True)
    (path / "a.txt").write_text("a\n")
    git(path, "init", "-q", "-b", "main")
    git(path, "add", "-A")
    git(path, "commit", "-q", "-m", "first", t=T0)
    return path


@pytest.fixture()
def repos(tmp_path):
    main = make(tmp_path / "one" / "proj")
    git(main, "worktree", "add", "-q", str(tmp_path / "wt"), "-b", "side")
    other = make(tmp_path / "two" / "proj")        # another repository of the same name
    return main, tmp_path / "wt", other


def test_one_home_per_repository_for_all_its_work_trees(repos, tmp_path):
    """Wrong versions caught: a home per work tree (a successor in another worktree finds nothing); a home by the
    folder's name only (two repositories called proj share one)."""
    main, wt, other = repos
    base = tmp_path / "homes"
    h = home_for(main, base)
    assert h == home_for(wt, base) == home_for(str(main) + "/", base)
    assert h != home_for(other, base)
    assert h.parent == base.resolve() and h.name.startswith("proj-") and len(h.name) == len("proj-") + 12
    assert not h.exists()                     # the rule names the folder; nothing is made here
    os.symlink(main, tmp_path / "main-link")  # the same repository reached by another path (macOS's /tmp is one)
    assert home_for(tmp_path / "main-link", base) == h


def test_the_base_comes_from_the_environment_or_the_users_home(repos, tmp_path, monkeypatch):
    main, _, _ = repos
    monkeypatch.setenv(BASE_ENV, str(tmp_path / "env-homes"))
    assert home_for(main).parent == (tmp_path / "env-homes").resolve()
    monkeypatch.delenv(BASE_ENV)
    monkeypatch.setenv("HOME", str(tmp_path / "user"))
    assert home_for(main).parent == (tmp_path / "user" / ".ctree" / "stores").resolve()


def test_a_home_inside_any_work_tree_is_refused(repos, tmp_path):
    """Wrong versions caught: only the caller's own work tree checked (a home in a second worktree, or in another
    repository, is accepted); a symlink that leads into a work tree accepted."""
    main, wt, other = repos
    for bad in (main / ".ctree", wt / "deep" / "store", other / "x", main / ".git" / "ctree", main):
        with pytest.raises(HomeError):
            check_home(bad)
        with pytest.raises(HomeError):
            home_for(main, bad)
    (wt / "deep").mkdir()
    os.symlink(wt / "deep", tmp_path / "link")   # a link into a work tree's subfolder: its own parents hold no .git
    with pytest.raises(HomeError):
        check_home(tmp_path / "link" / "store")
    assert check_home(tmp_path / "homes" / "proj-0") == (tmp_path / "homes" / "proj-0").resolve()
