"""The stand-in fixture (mb-FIX) built once per test session, parser settings for tests, and a hand-made replay.

The parser's window size, overlap and token counter are not fixed by the designs (mb-PARSE, handed back point 2): the
values here are fixtures for the tests only.
"""
import pytest

from filefind.contract.standin import build
from filefind.parse.spans import ParseConfig
from filefind.replay.driver import Commit, FileEntry, QuestionInput, Replay, Touch, _blob_id

BASE = "0" * 39 + "1"


def words(text: str) -> int:
    return len(text.split())


@pytest.fixture(scope="session")
def standin(tmp_path_factory):
    return build(tmp_path_factory.mktemp("standin") / "corpus")


@pytest.fixture(scope="session")
def cfg():
    return ParseConfig(window_lines=20, window_overlap=5, token_counter=words)


@pytest.fixture(scope="session")
def questions(standin):
    return {q.question_id.split("/", 1)[1]: q for q in standin.fixture.tables["questions"]}


def make_replay(files: dict, commits=(), touches=()) -> Replay:
    """A replay written by hand: `files` maps path to text; `commits` are Commit rows, `touches` are Touch rows."""
    q = QuestionInput(question_id="hand/1", kind="change", text="", asked_at="2025-06-01T00:00:00.000000Z",
                      base_commit=BASE, patch="")
    fs = tuple(sorted((FileEntry(p, "100644", _blob_id(t.encode()), False, t.encode()) for p, t in files.items()),
                      key=lambda f: f.path))
    return Replay(question=q, files=fs, commits=tuple(sorted(commits, key=lambda c: c.sha)),
                  touches=tuple(sorted(touches, key=lambda t: (t.commit, t.parent or "", t.path))))
