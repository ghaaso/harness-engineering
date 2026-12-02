"""Store 5, the link edges (plan row C07; spec M1 "Link kinds"; PD 58, 173).

M1: "import resolved, name matched but unresolved, use, test by import, test by name, each stored with its direction (so
ten directed kinds); folder sibling and joint change, both symmetric." Twelve kinds, in `KINDS`.

What is stored (table `edges`: src, dst, kind, n; file to file; n is how many times the pair was found):
- `import`          a file's import statement resolves to exactly one file (imports.py);
- `use`             a call by name inside a file whose name is defined (function, method or class) in exactly one other
                    file; the name is the last part of a qualified symbol; a name the file itself defines makes no edge;
- `name_unresolved` the same name found in two or more other files, or an import that matches two or more files: one edge
                    to each (the names matched, the target could not be told);
- `test_import`     a test file (text.is_test) with an `import` edge to a file that is not a test;
- `test_name`       a test file and every non-test file whose `core` name equals the test's (text.core).
Each is stored once, with its direction (src to dst). The ten directed kinds are these five read as `_out` (from src) and
`_in` (from dst). Not stored, derived when asked: `folder_sibling` (two files in one folder, either way) and
`joint_change` (two files touched by one event: weighted by the moment, so changes.py makes it, never a stored pair).

Import units with no match, and files of a language with no resolution rule, are kept as rows of `import_units`
(status `none`, `unsupported`): a missing edge is visible.
"""
from __future__ import annotations

from collections import defaultdict

from . import text as T
from .imports import AMBIGUOUS, RESOLVED, PathIndex, resolve_import

STORED = ("import", "name_unresolved", "use", "test_import", "test_name")
DIRECTED = tuple(f"{k}_{d}" for k in STORED for d in ("out", "in"))
SYMMETRIC = ("folder_sibling", "joint_change")
KINDS = DIRECTED + SYMMETRIC
_USE_KINDS = ("function", "method", "class")


def write_links(con, parsed: dict, all_paths: list) -> None:
    """Fill `import_units` and `edges` from the parsed files (path -> ParsedFile) of one tree."""
    ix = PathIndex(all_paths)
    edges = defaultdict(int)

    def add(src, dst, kind):
        if src != dst:
            edges[(src, dst, kind)] += 1

    for path in sorted(parsed):
        pf = parsed[path]
        for line, text in sorted(pf.imports):
            for u in resolve_import(path, pf.language, text, ix):
                if not u.targets:
                    con.execute("INSERT INTO import_units VALUES(?,?,?,?,NULL)", (path, line, u.module, u.status))
                for t in u.targets:
                    con.execute("INSERT INTO import_units VALUES(?,?,?,?,?)", (path, line, u.module, u.status, t))
                    if u.status == RESOLVED:
                        add(path, t, "import")
                        if T.is_test(path) and not T.is_test(t):
                            add(path, t, "test_import")
                    elif u.status == AMBIGUOUS:
                        add(path, t, "name_unresolved")
    defined = defaultdict(set)   # name -> files that define it
    for name, file in con.execute("SELECT name, file FROM symbols WHERE kind IN (?,?,?)", _USE_KINDS):
        defined[name].add(file)
    for file, name, in con.execute("SELECT file, name FROM refs ORDER BY file, name, line"):
        where = defined.get(name)
        if not where or file in where:
            continue
        if len(where) == 1:
            add(file, next(iter(where)), "use")
        else:
            for d in sorted(where):
                add(file, d, "name_unresolved")
    by_core = defaultdict(list)
    for p in all_paths:
        if not T.is_test(p):
            by_core[T.core(p)].append(p)
    for p in all_paths:
        if T.is_test(p):
            for q in by_core.get(T.core(p), ()):
                add(p, q, "test_name")
    for (src, dst, kind), n in sorted(edges.items()):
        con.execute("INSERT INTO edges VALUES(?,?,?,?)", (src, dst, kind, n))


def neighbors(con, path: str, kind: str, asked_at=None) -> dict:
    """The files linked to `path` by one kind: {other path: n} (the number of references found), for the stored kinds
    in either direction; `folder_sibling`: {other: 1}; `joint_change`: needs `asked_at` and gives the canonical kernel
    summed over the events of the pair (changes.py), for paths that are files of the tree."""
    if kind not in KINDS:
        raise ValueError(f"unknown kind {kind!r}; the kinds are {KINDS}")
    if kind == "folder_sibling":
        d = T.folder(path)
        rows = con.execute("SELECT path FROM files WHERE path != ? ORDER BY path", (path,))
        return {p: 1 for (p,) in rows if T.folder(p) == d}
    if kind == "joint_change":
        from . import changes
        if asked_at is None:
            raise ValueError("joint_change is a view at the question's moment: asked_at is required")
        tree = {p for (p,) in con.execute("SELECT path FROM files")}
        pairs = changes.joint_pairs(con, [path], asked_at)
        return {b: s.kernel for (a, b), s in pairs.items() if b in tree}
    base, direction = kind.rsplit("_", 1)
    if direction == "out":
        q = "SELECT dst, n FROM edges WHERE src = ? AND kind = ? ORDER BY dst"
    else:
        q = "SELECT src, n FROM edges WHERE dst = ? AND kind = ? ORDER BY src"
    return dict(con.execute(q, (path, base)).fetchall())
