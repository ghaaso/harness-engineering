"""SQLite in the image has FTS5 (spec M14: SQLite 3.40.1 with FTS5)."""
import sqlite3


def test_version():
    assert sqlite3.sqlite_version == "3.40.1"


def test_fts5_match():
    c = sqlite3.connect(":memory:")
    c.execute("create virtual table t using fts5(a)")
    c.executemany("insert into t(a) values (?)", [("alpha beta",), ("gamma",)])
    # worked by hand: only the first row holds the token "beta"
    assert c.execute("select a from t where t match 'beta'").fetchall() == [("alpha beta",)]
