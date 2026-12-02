"""Stores 1, 2, 4 and 5 in one SQLite file per repository (plan rows C03, C04, C06, C07; PD 172-175).

    build_store(path, replay, parse_cfg)      # path must not exist; one transaction; rows written in sorted order
    con = open_store(path)                    # read-only
    dump_rows(con)                            # every row of every table as sorted JSON texts (the comparison form)

Tables: `files`, `spans`, `symbols`, `refs`, `imports`, `import_units`, `edges` (links.py), `commits`, `parents`,
`touches` (the change facts, changes.py), and the FTS5 table `words` (words.py), keyed by `spans.n`.

The stored fact is the irreducible one (D 4.4): a commit touched a file at a time. Nothing is a count or a pair; every
count is a view computed for the question's moment (D 9.1, D 9.4) by changes.py. The store is built from what a replay
holds (the tree at the base commit with the question's patch, the history reachable from the base), so a store built
from a cut clone and from the full clone is the same rows.
"""
from __future__ import annotations

import json
import sqlite3
from pathlib import Path

from filefind.parse.spans import ParseConfig, parse_file
from filefind.replay.driver import Replay

from . import links, words as words_mod

SCHEMA = """
CREATE TABLE files(path TEXT PRIMARY KEY, mode TEXT NOT NULL, blob TEXT, binary INTEGER NOT NULL,
  size INTEGER NOT NULL, language TEXT, n_lines INTEGER, has_errors INTEGER);
CREATE TABLE spans(n INTEGER PRIMARY KEY, id TEXT NOT NULL UNIQUE, file TEXT NOT NULL, symbol TEXT NOT NULL,
  kind TEXT NOT NULL, start_line INTEGER NOT NULL, end_line INTEGER NOT NULL, tokens INTEGER NOT NULL,
  content_hash TEXT NOT NULL, content TEXT NOT NULL);
CREATE TABLE symbols(span_id TEXT NOT NULL, file TEXT NOT NULL, qualified TEXT NOT NULL, name TEXT NOT NULL,
  kind TEXT NOT NULL);
CREATE TABLE refs(span_id TEXT NOT NULL, file TEXT NOT NULL, name TEXT NOT NULL, line INTEGER NOT NULL);
CREATE TABLE imports(file TEXT NOT NULL, line INTEGER NOT NULL, text TEXT NOT NULL);
CREATE TABLE import_units(file TEXT NOT NULL, line INTEGER NOT NULL, module TEXT NOT NULL, status TEXT NOT NULL,
  target TEXT);
CREATE TABLE edges(src TEXT NOT NULL, dst TEXT NOT NULL, kind TEXT NOT NULL, n INTEGER NOT NULL,
  PRIMARY KEY(src, dst, kind));
CREATE TABLE commits(sha TEXT PRIMARY KEY, author_time TEXT NOT NULL, committer_time TEXT NOT NULL,
  message TEXT NOT NULL, n_parents INTEGER NOT NULL);
CREATE TABLE parents(sha TEXT NOT NULL, ord INTEGER NOT NULL, parent TEXT NOT NULL, PRIMARY KEY(sha, ord));
CREATE TABLE touches(sha TEXT NOT NULL, parent TEXT, path TEXT NOT NULL, old_path TEXT, change TEXT NOT NULL,
  score INTEGER, added INTEGER, removed INTEGER);
CREATE INDEX touches_by_path ON touches(path);
CREATE INDEX touches_by_sha ON touches(sha);
CREATE INDEX edges_by_dst ON edges(dst, kind);
CREATE INDEX symbols_by_name ON symbols(name);
"""

TABLES = ("files", "spans", "symbols", "refs", "imports", "import_units", "edges", "commits", "parents", "touches")
DEFINITION_KINDS = ("function", "method", "class", "interface", "enum", "type")


def build_store(path, replay: Replay, cfg: ParseConfig) -> None:
    """Write the store of one question's view. Raises when `path` exists (a store is never half-updated)."""
    if not isinstance(cfg, ParseConfig):
        raise TypeError("cfg must be a filefind.parse.ParseConfig (it has no defaults)")
    path = Path(path)
    if path.exists():
        raise FileExistsError(f"{path} exists; a store is built once")
    con = sqlite3.connect(path)
    try:
        con.executescript(SCHEMA)
        con.execute(words_mod.CREATE)
        with con:
            _write(con, replay, cfg)
    except BaseException:
        con.close()
        path.unlink(missing_ok=True)
        raise
    con.close()


def _write(con, replay: Replay, cfg: ParseConfig) -> None:
    parsed = {}
    for f in sorted(replay.files, key=lambda x: x.path):
        text_file = (not f.binary) and f.mode in ("100644", "100755")
        pf = parse_file(f.path, f.text, cfg) if text_file else None
        parsed[f.path] = pf
        con.execute("INSERT INTO files VALUES(?,?,?,?,?,?,?,?)",
                    (f.path, f.mode, f.blob, int(f.binary), len(f.data), pf.language if pf else None,
                     pf.n_lines if pf else None, int(pf.has_errors) if pf else None))
    n = 0
    for p in sorted(parsed):
        pf = parsed[p]
        if pf is None:
            continue
        for s in sorted(pf.spans, key=lambda s: s.id):
            n += 1
            con.execute("INSERT INTO spans VALUES(?,?,?,?,?,?,?,?,?,?)",
                        (n, s.id, s.file, s.symbol, s.kind, s.start_line, s.end_line, s.tokens, s.content_hash,
                         s.content))
            con.execute("INSERT INTO words(rowid, path, symbol, body) VALUES(?,?,?,?)",
                        (n, *words_mod.indexed_columns(s.file, s.symbol, s.content)))
            if s.kind in DEFINITION_KINDS:
                con.execute("INSERT INTO symbols VALUES(?,?,?,?,?)",
                            (s.id, s.file, s.symbol, s.symbol.rsplit(".", 1)[-1], s.kind))
        for span_id, name, line in sorted(pf.refs):
            con.execute("INSERT INTO refs VALUES(?,?,?,?)", (span_id, p, name, line))
        for line, text in sorted(pf.imports):
            con.execute("INSERT INTO imports VALUES(?,?,?)", (p, line, text))
    links.write_links(con, {p: pf for p, pf in parsed.items() if pf is not None}, sorted(parsed))
    for c in sorted(replay.commits, key=lambda c: c.sha):
        con.execute("INSERT INTO commits VALUES(?,?,?,?,?)",
                    (c.sha, c.author_time, c.committer_time, c.message, len(c.parents)))
        for i, par in enumerate(c.parents):
            con.execute("INSERT INTO parents VALUES(?,?,?)", (c.sha, i, par))
    for t in sorted(replay.touches, key=lambda t: (t.commit, t.parent or "", t.path, t.old_path or "")):
        con.execute("INSERT INTO touches VALUES(?,?,?,?,?,?,?,?)",
                    (t.commit, t.parent, t.path, t.old_path, t.change, t.score, t.added, t.removed))


def open_store(path) -> sqlite3.Connection:
    """The store, read-only. Raises when the file does not exist (sqlite would otherwise make an empty one)."""
    p = Path(path)
    if not p.is_file():
        raise FileNotFoundError(p)
    con = sqlite3.connect(f"file:{p.as_posix()}?mode=ro", uri=True)
    con.row_factory = None
    return con


def dump_rows(con) -> list[str]:
    """Every row of every table, and the word index's rows, as JSON texts, sorted: the form two stores are compared in
    (spec M15 point 4)."""
    out = []
    for t in TABLES:
        cols = [r[1] for r in con.execute(f"PRAGMA table_info({t})")]
        for row in con.execute(f"SELECT * FROM {t}"):
            out.append(json.dumps({"t": t, **dict(zip(cols, row))}, sort_keys=True, ensure_ascii=False,
                                  separators=(",", ":")))
    for row in con.execute("SELECT rowid, path, symbol, body FROM words"):
        out.append(json.dumps({"t": "words", "rowid": row[0], "path": row[1], "symbol": row[2], "body": row[3]},
                              sort_keys=True, ensure_ascii=False, separators=(",", ":")))
    return sorted(out)
