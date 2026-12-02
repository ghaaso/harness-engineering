"""A hand-made tree and history for the floor's tests (written by hand; the expected orders are worked in the tests).

Parser settings are fixtures for tests only (mb-PARSE handed their real values back)."""
import pytest

from filefind.parse.spans import ParseConfig
from filefind.replay.driver import Commit, FileEntry, QuestionInput, Replay, Touch, _blob_id
from filefind.stores import build_store, open_store

BASE = "0" * 39 + "1"
ASKED = "2025-06-01T00:00:00.000000Z"

FILES = {
    "src/a.py": "from src.c import gamma\nfrom lib.d import delta\n\n\ndef alpha():\n    return gamma() + delta()\n",
    "src/b.py": "from lib.sub.e import eps\n\n\ndef beta():\n    return eps()\n",
    "src/c.py": 'def gamma():\n    return "zebra"\n',
    "lib/d.py": "from src.a import alpha\nfrom lib.sub.e import eps\n\n\ndef delta():\n    return 4\n",
    "lib/sub/e.py": ('def eps():\n    """one two three four five six seven eight nine ten eleven twelve"""\n'
                     '    return "zebra"\n'),
    "top.py": "VALUE = 7\n",
}


def _c(sha, when):
    return Commit(sha=sha, parents=(), author_time=when, committer_time=when, message="m " + sha)


def _t(sha, path):
    return Touch(commit=sha, parent=None, path=path, old_path=None, change="M", score=None, added=1, removed=1)


# Events (ages counted back from ASKED = 2025-06-01; 2024-06-01 is 365 days before it, 2023-06-02 is 730 days):
COMMITS = (
    _c("c1", "2024-06-01T00:00:00.000000Z"),   # age 365 d, n = 3
    _c("c2", "2023-06-02T00:00:00.000000Z"),   # age 730 d, n = 2
    _c("c3", "2025-05-22T00:00:00.000000Z"),   # age 10 d,  n = 2
    _c("c4", "2025-05-30T00:00:00.000000Z"),   # age 2 d,   n = 1
    _c("c5", "2025-05-27T00:00:00.000000Z"),   # age 5 d,   n = 1
)
TOUCHES = (
    _t("c1", "src/a.py"), _t("c1", "src/c.py"), _t("c1", "lib/d.py"),
    _t("c2", "src/a.py"), _t("c2", "lib/d.py"),
    _t("c3", "src/b.py"), _t("c3", "lib/sub/e.py"),
    _t("c4", "src/c.py"),
    _t("c5", "lib/sub/e.py"),
)


def make_replay(files=FILES, commits=COMMITS, touches=TOUCHES) -> Replay:
    q = QuestionInput(question_id="hand/1", kind="change", text="", asked_at=ASKED, base_commit=BASE, patch="")
    fs = tuple(sorted((FileEntry(p, "100644", _blob_id(t.encode()), False, t.encode()) for p, t in files.items()),
                      key=lambda f: f.path))
    return Replay(question=q, files=fs, commits=tuple(sorted(commits, key=lambda c: c.sha)),
                  touches=tuple(sorted(touches, key=lambda t: (t.commit, t.parent or "", t.path))))


@pytest.fixture(scope="session")
def cfg():
    return ParseConfig(window_lines=20, window_overlap=5, token_counter=lambda s: len(s.split()))


@pytest.fixture(scope="session")
def con(tmp_path_factory, cfg):
    p = tmp_path_factory.mktemp("floor") / "s.sqlite"
    build_store(p, make_replay(), cfg)
    return open_store(p)
