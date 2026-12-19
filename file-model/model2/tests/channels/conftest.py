"""Shared pieces of the channel tests: parser settings for tests (the designs fix none), a hand-made replay, and a name
table read from a store's own span table."""
import pytest

from filefind.parse.spans import ParseConfig
from filefind.question.names import NameTable, NSpan
from filefind.replay.driver import FileEntry, QuestionInput, Replay, _blob_id

BASE = "0" * 39 + "1"


def sha(tag: str) -> str:
    return (tag * 40)[:40]


@pytest.fixture(scope="session")
def cfg():
    return ParseConfig(window_lines=20, window_overlap=5, token_counter=lambda t: len(t.split()))


def make_replay(files: dict, commits=(), touches=(), asked_at="2026-06-01T00:00:00.000000Z") -> Replay:
    q = QuestionInput(question_id="hand/1", kind="change", text="", asked_at=asked_at, base_commit=BASE, patch="")
    fs = tuple(sorted((FileEntry(p, "100644", _blob_id(t.encode()), False, t.encode()) for p, t in files.items()),
                      key=lambda f: f.path))
    return Replay(question=q, files=fs, commits=tuple(sorted(commits, key=lambda c: c.sha)),
                  touches=tuple(sorted(touches, key=lambda t: (t.commit, t.parent or "", t.path))))


def names_from_store(con) -> NameTable:
    files = [p for (p,) in con.execute("SELECT path FROM files")]
    spans = [NSpan(i, f, s, k, a, b) for i, f, s, k, a, b in con.execute(
        "SELECT id, file, symbol, kind, start_line, end_line FROM spans WHERE kind != 'skeleton'")]
    return NameTable(files, spans)
