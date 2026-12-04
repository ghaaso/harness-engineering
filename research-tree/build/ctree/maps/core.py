"""map_at and resolve. Standard library plus the model build's filefind (mb-REPLAY's `replay`, mb-STORES' `build_store`),
called as they are, never changed.

Choices the designs leave open, each in one place here (NOTES-0.3a.md, "Choices"):
- PARSE: windows of 50 lines, no overlap, tokens = characters // 4 (0.2's rule); mb-PARSE gives no defaults.
- RENAMES: git's defaults, as mb-REPLAY uses until a meta file states one.
- BUILD_FROM: a partial clone is mapped from a full clone of the same history.
- A file the image cannot parse (no offline grammar, or not UTF-8) is left out of the store and listed in the table
  `ctree_unparsed` of the same file: it is "unknown", never "no symbols".
- The commit of a work tree at a time is what its HEAD reflog says HEAD was then; before the reflog's first entry (or
  with no reflog) the newest commit on any ref committed by then ("before-reflog", an approximation, piece 0.1's).
"""
from __future__ import annotations

import dataclasses
import os
import re
import sqlite3
import subprocess
import uuid
from datetime import datetime
from functools import lru_cache
from pathlib import Path

import importlib.util
import sys
import types

import filefind

# filefind.stores' __init__ imports its vector store, which needs numpy; the image has none and the map needs no vector.
# So the package is entered without its __init__ (its submodules load as they are). Done once, here.
if "filefind.stores" not in sys.modules and importlib.util.find_spec("numpy") is None:
    _stores = types.ModuleType("filefind.stores")
    _stores.__path__ = [os.path.join(os.path.dirname(filefind.__file__), "stores")]
    sys.modules["filefind.stores"] = _stores

from filefind.parse.spans import GrammarUnavailable, ParseConfig, language_for  # noqa: E402
from filefind.replay.driver import GIT_DEFAULT_RENAMES, QuestionInput, ReplayError, replay  # noqa: E402
from filefind.stores.build import build_store  # noqa: E402

UNKNOWN = "unknown"
PARSE = ParseConfig(window_lines=50, window_overlap=0, token_counter=lambda s: len(s) // 4)
RENAMES = GIT_DEFAULT_RENAMES
BUILD_FROM = {"/Users/eash/Repos/harness-engineering": "/Users/eash/Repos/harness-engineering-kit"}
_TEXT_MODES = ("100644", "100755")
_REFLOG = re.compile(r"^([0-9a-f]{40}) ([0-9a-f]{40}) .*> (\d+) [+-]\d{4}\t")
_HEX40 = re.compile(r"^[0-9a-f]{40}$")


class MapUnavailable(RuntimeError):
    """No map for this repository and commit (unknown repository or commit, commit not in the clone, git failed)."""


def maps_dir() -> Path:
    return Path(os.environ.get("CTREE_MAPS_DIR", "/maps"))


def _git(git_dir, *args) -> str:
    env = {**os.environ, "GIT_NO_LAZY_FETCH": "1", "GIT_TERMINAL_PROMPT": "0"}
    p = subprocess.run(["git", f"--git-dir={git_dir}", *args], capture_output=True, env=env)
    if p.returncode != 0:
        raise MapUnavailable(f"git {args[0]} failed ({p.returncode})")
    return p.stdout.decode()


@lru_cache(maxsize=None)
def _common_dir(root: str) -> Path:
    """The git directory holding the objects of the work tree at `root` (the main repository's, for a worktree)."""
    dot = Path(root) / ".git"
    if dot.is_dir():
        return dot
    if dot.is_file():
        gd = Path(dot.read_text().split("gitdir:", 1)[1].strip())
        cd = gd / "commondir"
        return (gd / cd.read_text().strip()).resolve() if cd.is_file() else gd
    raise MapUnavailable("not a git work tree")


def repo_id(root) -> str:
    """One name for a repository's store, the same for all its work trees: its common git directory."""
    return str(_common_dir(str(root).rstrip("/")))


def _repo_name(git_dir: Path) -> str:
    return git_dir.parent.name if git_dir.name == ".git" else git_dir.name.removesuffix(".git")


def unparsed(con) -> list[tuple[str, str]]:
    """(path, reason) of the files of the tree left out of the map: reason 'grammar' or 'not-utf8'."""
    return list(con.execute("SELECT path, reason FROM ctree_unparsed ORDER BY path"))


def _out_path(repo, commit) -> Path:
    """Where the map of `repo` at `commit` is cached (and the checks map_at makes before anything is read). Raises MapUnavailable."""
    if repo == UNKNOWN or commit == UNKNOWN or not _HEX40.match(str(commit)):
        raise MapUnavailable("unknown repository or commit")
    return maps_dir() / _repo_name(_common_dir(BUILD_FROM.get(str(repo).rstrip("/"), str(repo).rstrip("/")))) / f"{commit}.sqlite"


def map_at(repo, commit) -> str:
    """Path of the mb-STORES SQLite file of `repo` (a work-tree root) at `commit`, built the first time and cached under
    <maps>/<repository name>/<commit>.sqlite. Raises MapUnavailable."""
    out = _out_path(repo, commit)
    repo = BUILD_FROM.get(str(repo).rstrip("/"), str(repo).rstrip("/"))
    git_dir = _common_dir(repo)
    if out.is_file():
        return str(out)
    try:
        _git(git_dir, "cat-file", "-e", f"{commit}^{{commit}}")
        r = replay(git_dir, QuestionInput(question_id=f"map-{commit}", kind="map", text="", asked_at=None,
                                          base_commit=commit, patch=""), RENAMES)
    except ReplayError as e:
        raise MapUnavailable(f"replay failed: {str(e)[:80]}") from None
    _store(out, r)
    return str(out)


def _store(out: Path, r) -> None:
    """Write the map of the replay `r` to `out`, atomically (the part of map_at that refresh_at and worktree_map share)."""
    kept, left = [], []
    for f in r.files:
        if f.binary or f.mode not in _TEXT_MODES:
            kept.append(f)
            continue
        try:
            language_for(f.path)
        except GrammarUnavailable:
            left.append((f.path, "grammar"))
            continue
        try:
            f.text
        except ReplayError:
            left.append((f.path, "not-utf8"))
            continue
        kept.append(f)
    out.parent.mkdir(parents=True, exist_ok=True)
    tmp = out.with_name(f".{out.stem}.{uuid.uuid4().hex}.tmp")  # unique across containers (every pid there is 1)
    build_store(tmp, dataclasses.replace(r, files=tuple(kept)), PARSE)
    con = sqlite3.connect(tmp)
    with con:
        con.execute("CREATE TABLE ctree_unparsed(path TEXT PRIMARY KEY, reason TEXT NOT NULL)")
        con.executemany("INSERT INTO ctree_unparsed VALUES(?,?)", sorted(left))
    con.close()
    os.replace(tmp, out)  # atomic: two builders of one map leave one whole file


@lru_cache(maxsize=None)
def _root_of(d: str):
    p = Path(d)
    while True:
        if (p / ".git").exists():
            return str(p)
        if p.parent == p:
            return None
        p = p.parent


def _start_dir(path, cwd):
    for cand in (path, cwd):
        if not cand or not os.path.isabs(cand):
            continue
        p = Path(cand)
        while not p.exists() and p.parent != p:  # a file deleted since: its nearest folder that is still there
            p = p.parent
        return str(p if p.is_dir() else p.parent)
    return None


@lru_cache(maxsize=None)
def _reflog(root: str):
    dot = Path(root) / ".git"
    gd = dot if dot.is_dir() else Path(dot.read_text().split("gitdir:", 1)[1].strip())
    f = gd / "logs" / "HEAD"
    if not f.is_file():
        return ()
    out = []
    for line in f.read_text(errors="replace").splitlines():
        m = _REFLOG.match(line)
        if m:
            out.append((int(m.group(3)), m.group(2)))
    return tuple(out)


def _epoch(ts) -> float:
    if isinstance(ts, str):
        return datetime.fromisoformat(ts.replace("Z", "+00:00")).timestamp()
    return float(ts)


def resolve_detail(path, cwd, ts):
    """(work-tree root, commit, how): how is 'reflog', 'before-reflog' or UNKNOWN. `path` wins over `cwd`; a path in
    no git work tree is UNKNOWN even when the cwd is in one."""
    d = _start_dir(path, cwd)
    root = _root_of(d) if d else None
    if root is None:
        return UNKNOWN, UNKNOWN, UNKNOWN
    t = _epoch(ts)
    log = _reflog(root)
    if log and log[0][0] <= t:
        sha = [new for when, new in log if when <= t][-1]
        if sha != "0" * 40:
            return root, sha, "reflog"
    try:
        sha = _git(_common_dir(root), "rev-list", "-1", "--all", f"--before={int(t)}").strip()
    except MapUnavailable:
        sha = ""
    return (root, sha, "before-reflog") if sha else (root, UNKNOWN, UNKNOWN)


def resolve(path, cwd, ts):
    """(repository, commit) the act at `path` (or, with no path, the session's `cwd`) worked on at time `ts` (epoch
    seconds or ISO text): the root of the git work tree holding it and its HEAD then. Either part may be UNKNOWN."""
    return resolve_detail(path, cwd, ts)[:2]
