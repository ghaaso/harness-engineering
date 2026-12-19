"""The unit's fixture: two hand-written replays (one history, cut at two moments) and three questions on them.

Store 1 holds all eleven commits (a merge among them, an empty commit, a bulk commit of 52 paths, a rename, a type
change, two commits at the same second); question q1 (a change whose patch deletes `gone.py`) and q3 (task words, at a
later moment) are asked on it. Store 2 holds what is reachable from commit 6; q2 (an error) is asked on it.
The parser settings are fixtures for the tests only (as in tests/stores).
"""
from __future__ import annotations

import numpy as np

from filefind.graph.columns import Inputs, LagPrior, start_sets
from filefind.parse.spans import ParseConfig
from filefind.question.record import Named
from filefind.replay.driver import Commit, FileEntry, QuestionInput, Replay, Touch, _blob_id
from filefind.stores import VectorStore, build_store, open_store

FILES = {
    "pkg/core.py": "class Engine:\n    def run(self):\n        return parse()\n\n\ndef parse():\n    return 1\n",
    "pkg/util.py": "from pkg.core import parse\n\n\ndef tidy():\n    helper()\n    return parse()\n",
    "pkg/extra.py": "from pkg.core import Engine\n\n\ndef helper():\n    return Engine()\n",
    "pkg/sub/deep.py": "def helper():\n    return 2\n",
    "tests/test_core.py": "from pkg.core import Engine\n\n\ndef test_engine():\n    assert Engine().run() == 1\n",
    "docs/readme.md": "Engine notes: parse the core.\n",
    "gone.py": "def old():\n    return 0\n",
}


def sha(i: int) -> str:
    return f"{i:040x}"


def t(day: str) -> str:
    return f"{day}T12:00:00.000000Z"


BULK = {f"old/x{i:02d}.py": "D" for i in range(50)}
# (number, parents, committer day, message, {path: change}); a merge's rows are against each parent
HISTORY = [
    (1, (), "2024-01-10", "add core and util", {"pkg/core.py": "A", "pkg/util.py": "A"}),
    (2, (1,), "2024-03-05", "fix parse in core engine", {"pkg/core.py": "M", "tests/test_core.py": "A"}),
    (3, (2,), "2024-06-01", "bulk cleanup", {"pkg/core.py": "M", "pkg/util.py": "M", **BULK}),
    (4, (3,), "2024-09-15", "move helper to sub", {"pkg/sub/deep.py": "R", "pkg/extra.py": "A", "gone.py": "A"}),
    (5, (4,), "2024-11-30", "core engine update", {"pkg/core.py": "M", "pkg/extra.py": "M", "gone.py": "M"}),
    (6, (4,), "2024-12-01", "docs for the engine", {"docs/readme.md": "A", "pkg/core.py": "M"}),
    (7, (5, 6), "2024-12-02", "merge docs", None),
    (8, (7,), "2025-01-20", "tidy util and core", {"pkg/util.py": "M", "pkg/core.py": "M", "tests/test_core.py": "M"}),
    (9, (8,), "2025-03-01", "empty", {}),
    (10, (9,), "2025-05-10", "helper parse fix", {"gone.py": "M", "pkg/extra.py": "M", "pkg/core.py": "M"}),
    (11, (10,), "2025-05-10", "type change of deep", {"pkg/sub/deep.py": "T", "pkg/core.py": "M"}),
]
MERGE_ROWS = [(sha(5), "docs/readme.md", "A"), (sha(6), "pkg/core.py", "M"), (sha(6), "pkg/extra.py", "M")]


def _replay(qid, kind, asked_at, files, keep) -> Replay:
    commits, touches = [], []
    for num, parents, day, msg, rows in HISTORY:
        if num not in keep:
            continue
        commits.append(Commit(sha(num), tuple(sha(p) for p in parents), t(day), t(day), msg))
        if rows is None:
            for par, path, ch in MERGE_ROWS:
                touches.append(Touch(sha(num), par, path, None, ch, None, 1, 0))
            continue
        par = sha(parents[0]) if parents else None
        for path, ch in rows.items():
            old = "pkg/helper.py" if ch == "R" else None
            touches.append(Touch(sha(num), par, path, old, ch, 90 if ch == "R" else None, 1, 0))
    q = QuestionInput(question_id=qid, kind=kind, text="", asked_at=asked_at, base_commit=sha(max(keep)), patch="")
    fs = tuple(sorted((FileEntry(p, "100644", _blob_id(x.encode()), False, x.encode()) for p, x in files.items()),
                      key=lambda f: f.path))
    return Replay(question=q, files=fs, commits=tuple(sorted(commits, key=lambda c: c.sha)),
                  touches=tuple(sorted(touches, key=lambda x: (x.commit, x.parent or "", x.path))))


def words(text: str) -> int:
    return len(text.split())


CFG = ParseConfig(window_lines=20, window_overlap=5, token_counter=words)
PRIOR = LagPrior(h0=(0.5, 0.4, 0.3, 0.25, 0.2, 0.15, 0.1, 0.1, 0.05, 0.05, float("nan")), alpha=3.0)
FILES1 = {p: x for p, x in FILES.items() if p != "gone.py"}       # q1's patch deletes gone.py
REPLAY1_KEEP = set(range(1, 12))
REPLAY2_KEEP = {1, 2, 3, 4, 6}

QUESTIONS = {
    "q1": dict(kind="change", store=1, asked_at="2025-05-20T00:00:00.000000Z",
               text="Engine parse fails in core when helper runs",
               patch=["gone.py", "pkg/core.py"],
               named=(Named("path", "pkg/util.py", ("pkg/util.py",), ()),
                      Named("symbol", "helper", ("pkg/extra.py", "pkg/sub/deep.py"), ()))),
    "q2": dict(kind="error", store=2, asked_at="2024-12-15T00:00:00.000000Z",
               text="Traceback: Engine run failed in extra helper",
               patch=[],
               named=(Named("path", "tests/test_core.py", ("tests/test_core.py",), ()),
                      Named("frame", "pkg/core.py", ("pkg/core.py",), (), 3, "run"),
                      Named("frame", "pkg/extra.py", ("pkg/extra.py",), (), 5, "helper"))),
    "q3": dict(kind="issue", store=1, asked_at="2025-08-01T00:00:00.000000Z",
               text="tidy the util helper and the Engine docs",
               patch=[],
               named=(Named("symbol", "Engine", ("pkg/core.py",), ()),)),
}


def build(tmp):
    """{name: (Inputs, replay)} for the three questions; stores are written under `tmp`."""
    r1 = _replay("fx/1", "change", QUESTIONS["q1"]["asked_at"], FILES1, REPLAY1_KEEP)
    r2 = _replay("fx/2", "error", QUESTIONS["q2"]["asked_at"], FILES, REPLAY2_KEEP)
    build_store(tmp / "s1.sqlite", r1, CFG)
    build_store(tmp / "s2.sqlite", r2, CFG)
    cons = {1: open_store(tmp / "s1.sqlite"), 2: open_store(tmp / "s2.sqlite")}
    replays = {1: r1, 2: r2}
    rng = np.random.default_rng(7)
    out = {}
    for name, q in QUESTIONS.items():
        con, rp = cons[q["store"]], replays[q["store"]]
        spans = [s for (s,) in con.execute("SELECT id FROM spans ORDER BY id")]
        shas = [c.sha for c in rp.commits]
        vec = q["store"] == 1
        inp = Inputs(
            question_id=f"fx/{name}", kind=q["kind"], text=q["text"], asked_at=q["asked_at"], con=con,
            files_text={f.path: f.text for f in rp.files}, token_counter=words,
            start=start_sets(q["patch"], q["named"], innermost="last"), named=q["named"], lag_prior=PRIOR,
            q_vector=rng.normal(size=4) if vec else None,
            span_vectors=VectorStore.from_vectors(spans[::2], rng.normal(size=(len(spans[::2]), 4))) if vec else None,
            message_vectors=VectorStore.from_vectors(shas[1:], rng.normal(size=(len(shas) - 1, 4))) if vec else None)
        out[name] = (inp, rp)
    return out


# --- the first stage on the fixture ----------------------------------------------------------------------------------
RIGHT = {"q1": {"pkg/util.py", "tests/test_core.py"}, "q2": {"pkg/core.py"}, "q3": {"pkg/util.py", "docs/readme.md"}}
NEVER = {"q1": {"pkg/core.py", "gone.py"}, "q2": set(), "q3": set()}   # q1's own patch files


def first_stage(fx, spec):
    """({question: QuestionTable}, {q1, q3: Rows drawn with seed 11, weight 1})."""
    from filefind.graph.columns import raw_columns
    from filefind.graph.first_stage import question_table, select_rows
    tables = {q: question_table(raw_columns(fx[q][0]), spec, RIGHT[q]) for q in sorted(fx)}
    rng = np.random.default_rng(11)
    return tables, {q: select_rows(tables[q], NEVER[q], rng, weight=1.0) for q in ("q1", "q3")}


def with_sampled(r, k, pi):
    """The rows with their last k wrong rows marked as drawn with probability pi (the fixture's rows are all taken
    whole: the folder walk of block E reaches every file)."""
    import dataclasses
    p, s = r.pi.copy(), r.sampled.copy()
    p[-k:], s[-k:] = pi, True
    return dataclasses.replace(r, pi=p, sampled=s)


def duplicated(r, k):
    """The rows with their last k rows written twice, each taken whole (probability 1)."""
    import dataclasses
    idx = list(range(len(r.label))) + list(range(len(r.label) - k, len(r.label)))
    return dataclasses.replace(r, X=r.X[idx], b=r.b[idx], label=r.label[idx], pi=np.ones(len(idx)),
                               sampled=np.zeros(len(idx), dtype=bool))
