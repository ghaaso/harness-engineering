"""Hand-made fixtures for the 0.3b tests: a tiny repository as an mb-STORES file, and calls written by hand.
No real transcript or repository text anywhere."""
from . import names_map  # noqa: F401  (first: it makes filefind.stores importable without numpy)
from filefind.parse.spans import ParseConfig
from filefind.replay.driver import Commit, FileEntry, QuestionInput, Replay, Touch, _blob_id
from filefind.stores.build import build_store

from .names_map import Act, Call, Wiring

BASE = "0" * 39 + "1"

FILES = {
    "pkg/a.py": "from pkg.b import f\n\n\ndef run():\n    f()\n    g()\n",
    "pkg/b.py": "def f():\n    return 1\n",
    "pkg/c.py": "def g():\n    return 2\n",
    "pkg/d.py": "from pkg.b import f\n\n\ndef d():\n    f()\n",
    "tests/test_b.py": "from pkg.b import f\n\n\ndef test_f():\n    assert f() == 1\n",
    "tests/test_c.py": "def test_g():\n    pass\n",
    "far/z.py": "def zz():\n    return 0\n",
    "docs/readme.md": "# readme\n",
}
T = "2025-06-01T00:00:00.000000Z"
C1, C2, C3 = "c" * 40, "d" * 40, "e" * 40
# C1 root; C2 touches b and z (an event); C3 is a merge touching a and test_b (not an event, M1)
COMMITS = (Commit(C1, (), T, T, "m"), Commit(C2, (C1,), T, T, "m"), Commit(C3, (C1, C2), T, T, "m"))
TOUCHES = (Touch(C2, C1, "pkg/b.py", None, "M", None, 1, 1), Touch(C2, C1, "far/z.py", None, "M", None, 1, 1),
           Touch(C3, C1, "pkg/a.py", None, "M", None, 1, 1), Touch(C3, C1, "tests/test_b.py", None, "M", None, 1, 1))


def make_store(path, files=FILES, commits=COMMITS, touches=TOUCHES):
    q = QuestionInput(question_id="hand/1", kind="change", text="", asked_at=T, base_commit=BASE, patch="")
    fs = tuple(sorted((FileEntry(p, "100644", _blob_id(t.encode()), False, t.encode()) for p, t in files.items()),
                      key=lambda f: f.path))
    rp = Replay(question=q, files=fs, commits=tuple(sorted(commits, key=lambda c: c.sha)),
                touches=tuple(sorted(touches, key=lambda t: (t.commit, t.parent or "", t.path))))
    build_store(path, rp, ParseConfig(window_lines=20, window_overlap=5, token_counter=lambda s: len(s.split())))
    return path


def wiring(store, bad=None):
    """/repo/... lies in repository /repo at commit c1 (the store); /bad/... in one whose map cannot be had."""
    def locate(path, cwd, ts):
        if path.startswith("/repo/"):
            return "/repo", "c1"
        if path.startswith("/bad/"):
            return "/bad", "c2"
        return None

    def map_at(repo, commit):
        if repo == "/bad":
            raise RuntimeError("GrammarUnavailable")
        return str(store)

    return Wiring(locate, map_at)


def act(tool, path, ok=True, mut=False, notfound=False, keys=()):
    return Act(tool, path, mut, ok, notfound, tuple(keys))


def call(n, acts, file="f1", t=None):
    return Call(file, n, float(n if t is None else t), "2025-06-02T00:00:00.000000Z", "/repo", tuple(acts))
