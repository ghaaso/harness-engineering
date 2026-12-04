"""Refresh of the map (piece 1.3): per commit, from the working tree, and the stable span ids. Standard library plus
core's map_at and the model build's filefind, called as they are.

How the refresh works. mb-STORES' build_store parses every file of a replay. The refresh builds the new map with the
same code (core.map_at / core._store) while build_store's parse_file is replaced, for the duration of the build, by a
lookup: a file whose (path, git blob id) is a file of the base map is rebuilt from that map's rows instead of parsed.
Everything else (the links, which look across files, the word index, the history rows) is computed by build_store as
for a fresh build, so the result is the fresh build's rows by construction; the tests compare them row for row.
What the refresh saves is the parsing only: the replay still reads the whole tree and the whole history (NOTES-1.3.md).
"""
from __future__ import annotations

import contextlib
import hashlib
import os
import sqlite3
import stat
import subprocess
from collections import defaultdict
from pathlib import Path

from . import core  # first: it makes filefind.stores importable without numpy
from filefind.parse.spans import ParsedFile, Span
from filefind.replay.driver import FileEntry, QuestionInput, ReplayError, _entry, replay

from filefind.stores import build as _build  # noqa: E402
from .core import BUILD_FROM, MapUnavailable, RENAMES, _HEX40, _common_dir, _out_path, _repo_name, _store, map_at


def _blob_id(text: str) -> str:
    data = text.encode("utf-8")
    return hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest()


def _parsed_files(path) -> dict:
    """{(path, blob): ParsedFile} of the files the map at `path` parsed, rebuilt from its rows."""
    con = sqlite3.connect(f"file:{path}?mode=ro", uri=True)
    try:
        spans, refs, imports = defaultdict(list), defaultdict(list), defaultdict(list)
        for row in con.execute("SELECT id, file, symbol, kind, start_line, end_line, tokens, content_hash, content "
                               "FROM spans"):
            spans[row[1]].append(Span(*row))
        for span_id, file, name, line in con.execute("SELECT span_id, file, name, line FROM refs"):
            refs[file].append((span_id, name, line))
        for file, line, text in con.execute("SELECT file, line, text FROM imports"):
            imports[file].append((line, text))
        return {(p, blob): ParsedFile(p, lang, n_lines, bool(err), spans[p], imports[p], refs[p])
                for p, blob, lang, n_lines, err in con.execute(
                    "SELECT path, blob, language, n_lines, has_errors FROM files WHERE n_lines IS NOT NULL")}
    finally:
        con.close()


@contextlib.contextmanager
def _reusing(base: dict):
    """build_store's parse_file, for the duration, answers from `base` when the file's path and blob are in it."""
    real = _build.parse_file

    def parse(path, text, cfg):
        hit = base.get((path, _blob_id(text)))
        return hit if hit is not None else real(path, text, cfg)
    _build.parse_file = parse
    try:
        yield
    finally:
        _build.parse_file = real


def refresh_at(repo, commit, base_commit) -> str:
    """Path of the map of `repo` at `commit`, made from the map at `base_commit` (built first if it is not cached):
    the same file map_at(repo, commit) gives, and cached where it caches (a map already there is returned as it is).
    Any two commits will do; the nearer they are, the more is reused. Raises MapUnavailable."""
    out = _out_path(repo, commit)
    if out.is_file():
        return str(out)
    base = _parsed_files(map_at(repo, base_commit))
    with _reusing(base):
        return map_at(repo, commit)


def _wt_git(root, *args) -> bytes:
    env = {**os.environ, "GIT_NO_LAZY_FETCH": "1", "GIT_TERMINAL_PROMPT": "0",
           "GIT_OPTIONAL_LOCKS": "0"}  # read-only: git writes nothing into the work tree's .git
    p = subprocess.run(["git", "-C", root, *args], capture_output=True, env=env)
    if p.returncode != 0:
        raise MapUnavailable(f"git {args[0]} failed ({p.returncode})")
    return p.stdout


def _changed_paths(root) -> list[str]:
    """Paths whose bytes may differ from HEAD's: changed or staged (renames as a delete and an add), and untracked and
    not ignored. Reads git's index, never writes it."""
    out = _wt_git(root, "diff", "HEAD", "--no-renames", "--name-only", "-z") + b"\0" + \
        _wt_git(root, "ls-files", "-o", "--exclude-standard", "-z")
    return sorted({p.decode("utf-8") for p in out.split(b"\0") if p})


def worktree_map(repo) -> str:
    """Path of the map of the work tree at `repo` (a root) as it is now: HEAD's tree with the uncommitted changes
    (edited, staged, deleted and untracked files; not ignored ones), HEAD's history. Rebuilt on every call, in
    <maps>/_worktrees/<repository name>/<hash of the root>.sqlite, never in the commit cache; the rows of HEAD's cached
    map (or else of the last work-tree map) are reused for the files that did not change. Raises MapUnavailable."""
    root = str(repo).rstrip("/")
    head = _wt_git(root, "rev-parse", "HEAD").decode().strip()
    if not _HEX40.match(head):
        raise MapUnavailable("no HEAD commit")
    git_dir = _common_dir(BUILD_FROM.get(root, root))
    try:
        r = replay(git_dir, QuestionInput(question_id=f"worktree-{head}", kind="map", text="", asked_at=None,
                                          base_commit=head, patch=""), RENAMES)
    except ReplayError as e:
        raise MapUnavailable(f"replay failed: {str(e)[:80]}") from None
    files = {f.path: f for f in r.files}
    for p in _changed_paths(root):
        full = os.path.join(root, p)
        if os.path.islink(full):
            files[p] = _entry(p, "120000", os.readlink(full).encode("utf-8"))
        elif os.path.isfile(full):
            mode = "100755" if os.lstat(full).st_mode & stat.S_IXUSR else "100644"
            with open(full, "rb") as fh:
                files[p] = _entry(p, mode, fh.read())
        elif not os.path.isdir(full):  # a folder is a submodule or a nested repository: HEAD's entry stays
            files.pop(p, None)
    r = type(r)(question=r.question, files=tuple(files[p] for p in sorted(files)), commits=r.commits, touches=r.touches)
    out = core.maps_dir() / "_worktrees" / _repo_name(git_dir) / f"{hashlib.sha1(root.encode()).hexdigest()[:12]}.sqlite"
    cached = _out_path(root, head)
    base = cached if cached.is_file() else out if out.is_file() else None
    with _reusing(_parsed_files(base) if base else {}):
        _store(out, r)
    return str(out)


def span_ids(con) -> dict:
    """{span id: (stable id, content hash)} for every span of a map. The map's own id holds the span's line numbers, so
    it changes when code above the span is edited; the stable id is `path#kind:symbol`, with `~1`, `~2` for the second
    and later span of one path, kind and symbol (a name defined twice in a file; the windows of a file, which have no
    symbol), counted from the top. The hash is the sha256 of the span's text (mb-PARSE's content_hash). A span whose
    text did not change keeps both between commits; one whose text changed keeps the stable id and loses the hash.
    The ordinal moves when a same-named span is inserted above it: a known limit (NOTES-1.3.md)."""
    seen, out = defaultdict(int), {}
    for sid, file, kind, symbol, h in con.execute(
            "SELECT id, file, kind, symbol, content_hash FROM spans ORDER BY file, kind, symbol, start_line, id"):
        key = f"{file}#{kind}:{symbol}"
        k = seen[key]
        seen[key] += 1
        out[sid] = (key if k == 0 else f"{key}~{k}", h)
    return out
