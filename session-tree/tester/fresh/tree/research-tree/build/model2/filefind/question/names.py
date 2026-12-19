"""The name table of one repository state: its files and the spans (definitions) in them.

The question parser looks names up here and nowhere else (PD P3: "a lookup is exact and free"; no model finds names).
The table is of the state the agent sees when it asks: the repository at the question's commit with the question's patch
applied (DC section 6, `patch`). `names_from_git` builds that state from git; how the replay driver (inventory C01)
will hand a state over is not defined, so this is a stand-in with the same content.
"""
from __future__ import annotations

import dataclasses
import os
import subprocess
import tempfile
from pathlib import Path

# path segments of code that is not the repository's own (installed packages); a frame in one is outside.
OUTSIDE_SEGMENTS = ("site-packages", "dist-packages", "node_modules")


@dataclasses.dataclass(frozen=True)
class NSpan:
    id: str
    file: str
    symbol: str      # qualified, "Class.method"; '' for a line window
    kind: str
    start: int       # 1-based, inclusive
    end: int


class NameTable:
    """files: every path at the state. spans: definition spans and line windows (never the skeleton span, whose range is
    the whole file and which therefore holds every line)."""

    def __init__(self, files, spans):
        self.files = frozenset(files)
        for f in self.files:
            if not f or f.startswith("/") or "\\" in f:
                raise ValueError(f"not a relative POSIX path: {f!r}")
        self.spans = tuple(sorted(spans, key=lambda s: (s.file, s.start, s.end, s.id)))
        for s in self.spans:
            if s.file not in self.files:
                raise ValueError(f"span {s.id} is in {s.file}, which is not in the files")
        self._last: dict[str, list] = {}
        self._qual: dict[str, list] = {}
        self._file: dict[str, list] = {}
        for s in self.spans:
            self._file.setdefault(s.file, []).append(s)
            if s.symbol:
                self._last.setdefault(s.symbol.rsplit(".", 1)[-1], []).append(s)
                self._qual.setdefault(s.symbol, []).append(s)

    @classmethod
    def from_parsed(cls, files, parsed_files):
        """files: iterable of paths; parsed_files: filefind.parse.ParsedFile objects of (some of) them."""
        spans = [NSpan(s.id, s.file, s.symbol, s.kind, s.start_line, s.end_line)
                 for pf in parsed_files for s in pf.spans if s.kind != "skeleton"]
        return cls(files, spans)

    def with_symbol(self, name):
        """Spans whose last name component is `name`, in file and line order."""
        return tuple(self._last.get(name, ()))

    def with_qualified(self, name):
        return tuple(self._qual.get(name, ()))

    def span_at(self, path, line):
        """The smallest span of the file holding `line` (1-based); None if no span holds it (module-level code between
        definitions: see the unit's notes)."""
        best = None
        for s in self._file.get(path, ()):
            if s.start <= line <= s.end and (best is None or s.end - s.start < best.end - best.start):
                best = s
        return best

    def resolve_path(self, raw):
        """The repository path a written path stands for, or None.

        A relative path (a leading "./" allowed) must be a file exactly. An absolute path (a leading "/", a drive, or
        "file://") is cut at "/" boundaries and the longest suffix that is a file wins; one through an installed-package
        folder is outside the repository."""
        p = raw.replace("\\", "/")
        if p.startswith("file://"):
            p = p[len("file://"):]
        if not p or p.startswith("<") or p.startswith("node:"):
            return None
        absolute = p.startswith("/") or (len(p) > 2 and p[1] == ":" and p[2] == "/")
        if not absolute:
            while p.startswith("./"):
                p = p[2:]
            return p if p in self.files else None
        parts = [x for x in p.split("/") if x not in ("", ".")]
        if any(x in OUTSIDE_SEGMENTS for x in parts):
            return None
        for i in range(len(parts)):
            cand = "/".join(parts[i:])
            if cand in self.files:
                return cand
        return None


def _git(git_dir, env, *args, stdin=None, binary=False):
    p = subprocess.run(["git", f"--git-dir={git_dir}", *args], input=stdin, env=env, capture_output=True)
    if p.returncode != 0:
        raise RuntimeError(f"git {' '.join(args)} failed: {p.stderr.decode(errors='replace')}")
    return p.stdout if binary else p.stdout.decode("utf-8")


def names_from_git(git_dir, commit, cfg, patch=""):
    """NameTable of `commit` with `patch` (a unified diff, may be empty) applied, read through git only (a temporary
    index; the repository is not changed). `cfg` is a filefind.parse.ParseConfig: the parser's window size and token
    counter are not fixed by the designs, so they are the caller's. A file in a code language with no grammar raises."""
    from filefind.parse import parse_file
    with tempfile.TemporaryDirectory() as tmp:
        env = {"PATH": os.environ.get("PATH", "/usr/bin:/bin"), "HOME": tmp, "LC_ALL": "C", "TZ": "UTC",
               "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull, "GIT_TERMINAL_PROMPT": "0",
               "GIT_INDEX_FILE": str(Path(tmp) / "index")}
        _git(git_dir, env, "read-tree", commit)
        if patch:
            _git(git_dir, env, "apply", "--cached", "--whitespace=nowarn", "-", stdin=patch.encode("utf-8"))
        entries = _git(git_dir, env, "ls-files", "-s", "-z").split("\0")
        files, parsed = [], []
        for e in entries:
            if not e:
                continue
            meta, path = e.split("\t", 1)
            mode, blob, _stage = meta.split()
            if mode == "160000":      # a submodule: no content here
                continue
            files.append(path)
            data = _git(git_dir, env, "cat-file", "blob", blob, binary=True)
            try:
                text = data.decode("utf-8")
            except UnicodeDecodeError:
                continue              # binary: a file with no spans
            parsed.append(parse_file(path, text, cfg))
        return NameTable.from_parsed(files, parsed)
