"""The store's home (piece 2.1; A S11 as tuned, KS 3.1): one per repository and per machine, outside every work tree.

    home_for("/path/to/any/worktree")  ->  ~/.ctree/stores/<repository name>-<12 hex>   (CTREE_STORE_HOME moves the base)
"""
from __future__ import annotations

import hashlib
import os
from pathlib import Path

BASE_ENV = "CTREE_STORE_HOME"   # the folder that holds the homes; default ~/.ctree/stores (this machine's user folder)


class HomeError(ValueError):
    """The home would lie inside a git work tree (KS 3.1: never inside any work tree)."""


def check_home(home) -> Path:
    """The home, absolute with symlinks resolved; HomeError when it or any folder above it holds a `.git` (a work tree
    of any repository, a worktree's own `.git` file, or a git directory's own work tree)."""
    h = Path(home).expanduser().resolve()
    for p in (h, *h.parents):
        if (p / ".git").exists():
            raise HomeError(f"store home {h} lies inside the work tree {p}")
    return h


def home_for(root, base=None) -> Path:
    """The home of the repository whose work tree (main or any worktree) is at `root`: <base>/<name>-<hex>, the hex the
    first 12 of sha256 over the real path of the repository's common git directory (maps.core.repo_id), so all its
    work trees share one home and two repositories of one name do not. Names the folder; creates nothing."""
    from maps.core import repo_id
    cd = Path(os.path.realpath(repo_id(root)))
    name = cd.parent.name if cd.name == ".git" else cd.name.removesuffix(".git")
    base = Path(base or os.environ.get(BASE_ENV) or Path.home() / ".ctree" / "stores")
    return check_home(base / f"{name}-{hashlib.sha256(str(cd).encode()).hexdigest()[:12]}")
