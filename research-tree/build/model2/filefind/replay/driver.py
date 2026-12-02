"""The replay driver (plan row C01; DC 29, 77-78; spec M15 points 3 and 4).

    from filefind.replay import replay, QuestionInput, GIT_DEFAULT_RENAMES
    r = replay(git_dir, QuestionInput.from_row(question_row), GIT_DEFAULT_RENAMES)
    r.files      # the tree the question sees: base_commit with the question's patch applied
    r.commits    # every commit reachable from base_commit (parents, times, message)
    r.touches    # per commit and per parent: the files the commit changed against that parent, with line counts
    r.question   # what the pipeline is handed at use: kind, text, moment, base commit, patch

The rule it holds (DC section 4): the repository is read only through git at `base_commit`, plus the question's patch.
How it holds it, by construction:
- every object read is reached from `base_commit` by following the ids inside objects (a commit's tree and parents, a
  tree's entries): no ref, tag, branch, reflog, `--all`, pack listing or object enumeration is ever read;
- replace refs are switched off (GIT_NO_REPLACE_OBJECTS), and commits are parsed from their raw bytes, so a graft,
  a replace ref or a commit-graph file of the clone cannot change which commits are parents;
- no system or user git configuration is read, and every diff option that changes a result is given on the command
  line, so the clone's own configuration cannot make two clones of one history give different rows;
- the patch is applied by `git apply` in an empty folder outside any repository, to copies of the files it names.
Answers, the question's unit, its tier and its weight are not read: they are not handed over at use.

Nothing here chooses a number. The rename detection is passed in (`RenameConfig`); `GIT_DEFAULT_RENAMES` is git's own
default, the value M15 point 3 says is used until Player 1's `meta.json` states another.
"""
from __future__ import annotations

import dataclasses
import datetime as dt
import hashlib
import os
import re
import stat
import subprocess
import tempfile
from pathlib import Path

EMPTY_TREE = "4b825dc642cb6eb9a060e54bf8d69288fbee4904"
_HEX40 = re.compile(r"[0-9a-f]{40}")
_FILE_MODES = {"100644", "100755"}
_BINARY_PROBE = 8000  # git's own rule (xdiff-interface.c, buffer_is_binary): a NUL in the first 8000 bytes


class ReplayError(RuntimeError):
    pass


@dataclasses.dataclass(frozen=True)
class RenameConfig:
    """git's rename detection, passed to every diff on the command line: `-M<threshold>` and `-l<limit>`."""
    threshold: str  # e.g. "50%"
    limit: int

    def __post_init__(self):
        if not re.fullmatch(r"[0-9]{1,3}%", self.threshold) or int(self.threshold[:-1]) > 100:
            raise ValueError(f"threshold must be a percentage like '50%', got {self.threshold!r}")
        if not isinstance(self.limit, int) or self.limit < 0:
            raise ValueError("limit must be an int >= 0")

    def args(self) -> list[str]:
        return [f"-M{self.threshold}", f"-l{self.limit}"]


# git's defaults (git 2.39, the image's): rename detection on with similarity 50 % (diff.renames=true since 2.9;
# DEFAULT_RENAME_SCORE), rename limit 1000 (diff_rename_limit_default). M15 point 3: used until meta.json states one.
GIT_DEFAULT_RENAMES = RenameConfig(threshold="50%", limit=1000)


@dataclasses.dataclass(frozen=True)
class QuestionInput:
    """What the pipeline is handed for one question at use (DC section 1: the question, the moment, the repository)."""
    question_id: str
    kind: str
    text: str
    asked_at: str | None  # the contract's JSON time form, UTC with microseconds; None only for E4
    base_commit: str
    patch: str

    def __post_init__(self):
        if not _HEX40.fullmatch(self.base_commit):
            raise ValueError(f"{self.question_id}: base_commit is not a 40-hex id: {self.base_commit!r}")

    @classmethod
    def from_row(cls, row) -> "QuestionInput":
        """From a typed `questions` row (filefind.contract.readers). Only the columns available at use are taken."""
        asked = row.asked_at
        if isinstance(asked, dt.datetime):
            asked = asked.astimezone(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.%fZ")
        return cls(question_id=row.question_id, kind=row.kind, text=row.text, asked_at=asked,
                   base_commit=row.base_commit, patch=row.patch)


@dataclasses.dataclass(frozen=True)
class FileEntry:
    path: str
    mode: str          # git's mode: 100644, 100755, 120000 (symlink), 160000 (submodule)
    blob: str | None   # git's blob id of `data` (computed, never looked up); None for a submodule
    binary: bool       # git's rule: a NUL byte in the first 8000 bytes
    data: bytes        # the bytes (a symlink: its target; a submodule: empty)

    @property
    def text(self) -> str:
        """The file as text (UTF-8, DC section 3). Raises for a binary file or bytes that are not UTF-8."""
        if self.binary or self.mode not in _FILE_MODES:
            raise ReplayError(f"{self.path}: not a text file (mode {self.mode}, binary {self.binary})")
        try:
            return self.data.decode("utf-8")
        except UnicodeDecodeError as e:
            raise ReplayError(f"{self.path}: not UTF-8 ({e})") from None


@dataclasses.dataclass(frozen=True)
class Commit:
    sha: str
    parents: tuple
    author_time: str     # UTC, the contract's form
    committer_time: str
    message: str


@dataclasses.dataclass(frozen=True)
class Touch:
    commit: str
    parent: str | None   # None: a root commit, compared with the empty tree
    path: str            # the path in `commit`
    old_path: str | None # set for a rename or a copy
    change: str          # git's status letter: A, C, D, M, R, T
    score: int | None    # git's similarity for R and C
    added: int | None    # None for a binary file (git prints '-')
    removed: int | None


@dataclasses.dataclass(frozen=True)
class Replay:
    question: QuestionInput
    files: tuple    # FileEntry, sorted by path
    commits: tuple  # Commit, sorted by sha
    touches: tuple  # Touch, sorted


# ------------------------------------------------------------------------------------------------------------- git


def git_env(home: Path) -> dict:
    """The only environment git sees: no inherited GIT_* variable, no system or user configuration, no replace refs,
    UTC, no search for a repository above the working folder."""
    env = {"PATH": os.environ.get("PATH", "/usr/bin:/bin"), "HOME": str(home), "LC_ALL": "C", "TZ": "UTC",
           "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull, "GIT_TERMINAL_PROMPT": "0",
           "GIT_NO_REPLACE_OBJECTS": "1", "GIT_CEILING_DIRECTORIES": str(Path(home).parent)}
    if os.name == "nt":  # git for Windows needs these to start
        for k in ("SYSTEMROOT", "COMSPEC", "PATHEXT"):
            if k in os.environ:
                env[k] = os.environ[k]
    return env


class _Git:
    def __init__(self, git_dir: Path, home: Path):
        self.git_dir = Path(git_dir)
        self.env = git_env(home)

    def run(self, *args: str, stdin: bytes | None = None, cwd: Path | None = None, repo: bool = True) -> bytes:
        cmd = ["git", f"--git-dir={self.git_dir}", *args] if repo else ["git", *args]
        p = subprocess.run(cmd, input=stdin, env=self.env, capture_output=True, cwd=cwd)
        if p.returncode != 0:
            raise ReplayError(f"git {' '.join(args[:3])} ... failed ({p.returncode}): "
                              f"{p.stderr.decode(errors='replace').strip()}")
        return p.stdout

    def objects(self, ids: list[str]) -> dict[str, tuple[str, bytes]]:
        """id -> (type, bytes), by `cat-file --batch` on exactly these ids."""
        if not ids:
            return {}
        out = self.run("cat-file", "--batch", stdin=("\n".join(ids) + "\n").encode())
        res, i = {}, 0
        for oid in ids:
            nl = out.index(b"\n", i)
            head = out[i:nl].decode().split()
            if len(head) != 3 or head[0] != oid:
                raise ReplayError(f"object {oid} cannot be read: {' '.join(head)}")
            size = int(head[2])
            res[oid] = (head[1], out[nl + 1:nl + 1 + size])
            i = nl + 1 + size + 1
        return res


def _utc(line: bytes) -> str:
    """'Name <mail> 1741000000 +0100' -> the UTC moment in the contract's form."""
    parts = line.rsplit(b" ", 2)
    if len(parts) != 3 or not re.fullmatch(rb"[+-][0-9]{4}", parts[2]):
        raise ReplayError(f"bad identity line {line!r}")
    return dt.datetime.fromtimestamp(int(parts[1]), dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.%fZ")


def _parse_commit(sha: str, body: bytes) -> tuple[str, Commit]:
    head, sep, msg = body.partition(b"\n\n")
    if not sep:
        head, msg = body.rstrip(b"\n"), b""
    tree, parents, author, committer = None, [], None, None
    for line in head.split(b"\n"):
        if line.startswith(b" "):  # continuation of a multi-line header (gpgsig, mergetag)
            continue
        key, _, val = line.partition(b" ")
        if key == b"tree":
            tree = val.decode()
        elif key == b"parent":
            parents.append(val.decode())
        elif key == b"author":
            author = _utc(val)
        elif key == b"committer":
            committer = _utc(val)
        elif key == b"encoding" and val.strip().lower() not in (b"utf-8", b"utf8"):
            raise ReplayError(f"commit {sha}: message encoding {val.decode(errors='replace')} is not UTF-8")
    if tree is None or author is None or committer is None:
        raise ReplayError(f"commit {sha}: missing tree, author or committer")
    try:
        message = msg.decode("utf-8")
    except UnicodeDecodeError as e:
        raise ReplayError(f"commit {sha}: message is not UTF-8 ({e})") from None
    return tree, Commit(sha=sha, parents=tuple(parents), author_time=author, committer_time=committer, message=message)


def _history(g: _Git, base: str) -> tuple[str, dict[str, Commit]]:
    """Every commit reachable from `base` by its parent ids, read from raw objects. Returns base's tree id too."""
    seen: dict[str, Commit] = {}
    base_tree = None
    frontier = [base]
    while frontier:
        objs = g.objects(frontier)
        nxt, queued = [], set(frontier)
        for oid in frontier:
            typ, body = objs[oid]
            if typ != "commit":
                raise ReplayError(f"{oid} is a {typ}, not a commit")
            tree, c = _parse_commit(oid, body)
            if oid == base:
                base_tree = tree
            seen[oid] = c
            for p in c.parents:
                if p not in seen and p not in queued:
                    queued.add(p)
                    nxt.append(p)
        frontier = [p for p in nxt if p not in seen]
    return base_tree, seen


def _tree_files(g: _Git, tree: str) -> dict[str, FileEntry]:
    """Every entry of `tree`, recursively, by reading tree objects from that id down."""
    entries: list[tuple[str, str, str]] = []  # (path, mode, id)
    frontier = [("", tree)]
    while frontier:
        objs = g.objects(sorted({t for _, t in frontier}))
        nxt = []
        for prefix, tid in frontier:
            typ, body = objs[tid]
            if typ != "tree":
                raise ReplayError(f"{tid} is a {typ}, not a tree")
            i = 0
            while i < len(body):
                sp = body.index(b" ", i)
                nul = body.index(b"\0", sp)
                mode = body[i:sp].decode()
                name = body[sp + 1:nul].decode("utf-8")
                oid = body[nul + 1:nul + 21].hex()
                i = nul + 21
                path = prefix + name
                if mode == "40000":
                    nxt.append((path + "/", oid))
                else:
                    entries.append((path, mode.rjust(6, "0"), oid))
        frontier = nxt
    blobs = g.objects(sorted({oid for _, mode, oid in entries if mode != "160000"}))
    files = {}
    for path, mode, oid in entries:
        if mode == "160000":
            files[path] = FileEntry(path, mode, None, False, b"")
        else:
            typ, data = blobs[oid]
            if typ != "blob":
                raise ReplayError(f"{path}: {oid} is a {typ}, not a blob")
            files[path] = _entry(path, mode, data)
    return files


def _blob_id(data: bytes) -> str:
    return hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest()


def _entry(path: str, mode: str, data: bytes) -> FileEntry:
    return FileEntry(path, mode, _blob_id(data), b"\0" in data[:_BINARY_PROBE], data)


# ---------------------------------------------------------------------------------------------------- the diffs


def _split_z(out: bytes) -> list[str]:
    toks = out.decode("utf-8").split("\0")
    if toks and toks[-1] == "":
        toks.pop()
    return toks


def _pairs(commits: dict[str, Commit]) -> list[tuple[str, str | None]]:
    return sorted((c.sha, p) for c in commits.values() for p in (c.parents or (None,)))


def _diff_rows(g: _Git, pairs, renames: RenameConfig, what: str) -> list[list]:
    """For each (commit, parent) pair, in order: git's rows of `--name-status` or `--numstat`, NUL-separated."""
    lines = "".join(f"{c} {p}\n" if p else f"{c}\n" for c, p in pairs).encode()
    out = g.run("diff-tree", "--stdin", "--always", "--root", "-r", "-z", "--no-ext-diff", "--no-textconv",
                "--diff-algorithm=myers", f"--{what}", *renames.args(), stdin=lines)
    toks = _split_z(out)
    res, i, k = [], 0, -1
    while i < len(toks):
        t = toks[i]
        if what == "name-status" and _HEX40.fullmatch(t) or what == "numstat" and "\t" not in t \
                and _HEX40.fullmatch(t):
            k += 1
            if k >= len(pairs) or t != pairs[k][0]:
                raise ReplayError(f"diff-tree output out of step at {t}")
            res.append([])
            i += 1
            continue
        if what == "name-status":
            status = t
            if status[0] in "RC":
                res[-1].append((status[0], int(status[1:]), toks[i + 1], toks[i + 2]))
                i += 3
            else:
                res[-1].append((status, None, None, toks[i + 1]))
                i += 2
        else:
            a, r, path = t.split("\t", 2)
            n = (None if a == "-" else int(a), None if r == "-" else int(r))
            if path == "":  # a rename or copy: old and new path follow
                res[-1].append((*n, toks[i + 1], toks[i + 2]))
                i += 3
            else:
                res[-1].append((*n, None, path))
                i += 1
    if len(res) != len(pairs):
        raise ReplayError(f"diff-tree gave {len(res)} results for {len(pairs)} pairs")
    return res


def _touches(g: _Git, commits: dict[str, Commit], renames: RenameConfig) -> list[Touch]:
    pairs = _pairs(commits)
    names = _diff_rows(g, pairs, renames, "name-status")
    nums = _diff_rows(g, pairs, renames, "numstat")
    out = []
    for (c, p), ns, nm in zip(pairs, names, nums):
        if len(ns) != len(nm):
            raise ReplayError(f"{c} against {p}: name-status and numstat disagree in length")
        for (status, score, old, path), (added, removed, old2, path2) in zip(ns, nm):
            if (old, path) != (old2, path2):
                raise ReplayError(f"{c} against {p}: name-status and numstat disagree on {path}")
            out.append(Touch(commit=c, parent=p, path=path, old_path=old, change=status, score=score,
                             added=added, removed=removed))
    return out


# ---------------------------------------------------------------------------------------------------- the patch


def _apply_patch(g: _Git, files: dict[str, FileEntry], patch: str, work: Path) -> dict[str, FileEntry]:
    """Apply the question's patch to copies of the files it names, in an empty folder outside any repository."""
    if patch == "":
        return files
    data = patch.encode("utf-8")
    tree = work / "tree"
    tree.mkdir()
    named = set()
    toks = _split_z(g.run("apply", "--numstat", "-z", "-", stdin=data, cwd=tree, repo=False))
    i = 0
    while i < len(toks):
        _a, _r, path = toks[i].split("\t", 2)
        if path == "":
            named.update(toks[i + 1:i + 3])
            i += 3
        else:
            named.add(path)
            i += 1
    for path in sorted(named):
        if path in files:
            f = files[path]
            dest = tree / path
            dest.parent.mkdir(parents=True, exist_ok=True)
            if f.mode == "120000":
                os.symlink(f.data.decode("utf-8"), dest)
            elif f.mode in _FILE_MODES:
                dest.write_bytes(f.data)
                os.chmod(dest, 0o755 if f.mode == "100755" else 0o644)
            else:
                raise ReplayError(f"the patch names {path}, a {f.mode} entry")
    g.run("apply", "--whitespace=nowarn", "-", stdin=data, cwd=tree, repo=False)
    out = dict(files)
    for path in sorted(named):
        dest = tree / path
        if dest.is_symlink():
            out[path] = _entry(path, "120000", os.readlink(dest).encode("utf-8"))
        elif dest.exists():
            mode = "100755" if os.stat(dest).st_mode & stat.S_IXUSR else "100644"
            out[path] = _entry(path, mode, dest.read_bytes())
        else:
            out.pop(path, None)
    return out


# ---------------------------------------------------------------------------------------------------- the driver


def replay(git_dir, question: QuestionInput, renames: RenameConfig) -> Replay:
    if not isinstance(renames, RenameConfig):
        raise TypeError("renames must be a RenameConfig (GIT_DEFAULT_RENAMES until meta.json states one)")
    with tempfile.TemporaryDirectory(prefix="replay-") as tmp:
        work = Path(tmp)
        home = work / "home"
        home.mkdir()
        g = _Git(Path(git_dir), home)
        base_tree, commits = _history(g, question.base_commit)
        files = _apply_patch(g, _tree_files(g, base_tree), question.patch, work)
        touches = _touches(g, commits, renames)
    return Replay(question=question, files=tuple(files[p] for p in sorted(files)),
                  commits=tuple(commits[s] for s in sorted(commits)),
                  touches=tuple(sorted(touches, key=lambda t: (t.commit, t.parent or "", t.path, t.old_path or ""))))


def cut_clone(src_git_dir, commit: str, dest) -> Path:
    """A bare repository holding exactly the objects reachable from `commit`, with `refs/heads/main` at it: the
    clone cut at a question's base commit (DC 278). The source is only read."""
    if not _HEX40.fullmatch(commit):
        raise ValueError(f"not a 40-hex id: {commit!r}")
    dest = Path(dest)
    if dest.exists() and any(dest.iterdir()):
        raise FileExistsError(f"{dest} is not empty")
    with tempfile.TemporaryDirectory(prefix="cut-") as tmp:
        home = Path(tmp) / "home"
        home.mkdir()
        src = _Git(Path(src_git_dir), home)
        pack = src.run("pack-objects", "--revs", "--stdout", "-q", stdin=f"{commit}\n".encode())
        env = git_env(home)
        for args in (["init", "--bare", "-q", str(dest)],):
            p = subprocess.run(["git", *args], env=env, capture_output=True)
            if p.returncode != 0:
                raise ReplayError(f"git init failed: {p.stderr.decode(errors='replace')}")
        cut = _Git(dest, home)
        cut.run("index-pack", "--stdin", stdin=pack)
        cut.run("update-ref", "refs/heads/main", commit)
        cut.run("symbolic-ref", "HEAD", "refs/heads/main")
    return dest
