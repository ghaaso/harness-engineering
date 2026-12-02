"""The time cut where rows are written, the hybrid's commit tokens, and the leak test on stored rows (plan rows C60, C64;
CP 286-287; MH M5 and M10: "time is enforced in one place ... the leak tests run on stored rows"; D 9.4; spec M11
point 1).

- `cut_replay`: before any store or row of a question is made, only commits dated before `asked_at` are kept (their
  touches with them); the number cut is returned and stored with the question's row, so nothing goes silently. A
  commit's date is its committer time, the one date git holds (the contract's own visibility time, `landed_at`, is
  not read by the pipeline: handed back). Under the contract's check 2 the cut removes nothing; it bites on clock skew.
- `commit_tokens`: M11 point 1: up to 99 events, those with the largest sum, over the start files and listed files
  they touch, of the canonical weight; an event that touches fewer than two of them is not taken. Ties by sha.
- `leak_check`: reads stored commit facts and asks git, not the writer: each must be reachable from the question's
  base commit and dated before its moment, and the stored date must be git's.
"""
from __future__ import annotations

import dataclasses
import datetime as dt
import subprocess
import tempfile
from pathlib import Path

from filefind.replay.driver import git_env
from filefind.stores.changes import age_days, kernel, parse_time

from .guard import RowsError

MAX_COMMIT_TOKENS = 99   # M11 point 1 (GTH 36-39: at most 300 tokens; 1 question, 200 files, 99 commits)


def cut_replay(replay):
    """(the replay with only commits dated before asked_at, the shas cut, sorted)."""
    q = replay.question
    if q.asked_at is None:
        raise RowsError(f"{q.question_id}: no asked_at, so no row can be written for it (rows are views at a moment)")
    t0 = parse_time(q.asked_at)
    keep = tuple(c for c in replay.commits if parse_time(c.committer_time) < t0)
    kept = {c.sha for c in keep}
    cut = tuple(sorted(c.sha for c in replay.commits if c.sha not in kept))
    touches = tuple(t for t in replay.touches if t.commit in kept)
    return dataclasses.replace(replay, commits=keep, touches=touches), cut


@dataclasses.dataclass(frozen=True)
class CommitToken:
    sha: str
    committer_time: str
    score: float       # the sum of the canonical weight over the start and listed files it touches
    files: tuple       # those files


def commit_tokens(con, starts, listed, asked_at: str, limit: int = MAX_COMMIT_TOKENS) -> tuple:
    """From a question's store (stores.build): `starts` the start files (any start kind), `listed` the file tokens'
    files (the linear stage's top 200)."""
    if asked_at is None:
        raise RowsError("asked_at is required")
    files = set(starts) | set(listed)
    ev = con.execute("SELECT c.sha, c.committer_time, (SELECT count(*) FROM touches t WHERE t.sha = c.sha) "
                     "FROM commits c WHERE c.n_parents <= 1").fetchall()
    touched: dict = {}
    for sha, path, old in con.execute("SELECT sha, path, old_path FROM touches"):
        touched.setdefault(sha, set()).update({path} | ({old} if old else set()))
    out = []
    for sha, ct, n in ev:
        hit = files & touched.get(sha, set())
        if len(hit) < 2:
            continue
        out.append(CommitToken(sha, ct, len(hit) * kernel(n, age_days(asked_at, ct)), tuple(sorted(hit))))
    out.sort(key=lambda c: (-c.score, c.sha))
    return tuple(out[:limit])


def _git(git_dir, *args) -> subprocess.CompletedProcess:
    with tempfile.TemporaryDirectory(prefix="leak-") as tmp:
        home = Path(tmp)
        return subprocess.run(["git", f"--git-dir={git_dir}", *args], env=git_env(home), capture_output=True)


def _git_time(git_dir, sha: str) -> str:
    p = _git(git_dir, "show", "-s", "--format=%ct", sha)
    if p.returncode != 0:
        raise RowsError(f"git does not know {sha}: {p.stderr.decode(errors='replace')}")
    t = dt.datetime.fromtimestamp(int(p.stdout.decode().strip()), dt.timezone.utc)
    return t.strftime("%Y-%m-%dT%H:%M:%S.%fZ")


def leak_check(facts, git_dir) -> list:
    """`facts`: stored rows with question_id, asked_at, base_commit, sha, committer_time. Returns the findings (empty
    when nothing leaks): a commit not reachable from the base commit, one dated at or after the moment by git, or a
    stored date that is not git's."""
    found = []
    for f in facts:
        p = _git(git_dir, "merge-base", "--is-ancestor", f["sha"], f["base_commit"])
        if p.returncode not in (0, 1):
            raise RowsError(f"git merge-base failed: {p.stderr.decode(errors='replace')}")
        if p.returncode == 1:
            found.append((f["question_id"], f["sha"], "not reachable from the base commit"))
        t = _git_time(git_dir, f["sha"])
        if parse_time(t) >= parse_time(f["asked_at"]):
            found.append((f["question_id"], f["sha"], f"dated {t}, at or after {f['asked_at']}"))
        if t != f["committer_time"]:
            found.append((f["question_id"], f["sha"], f"stored date {f['committer_time']} is not git's {t}"))
    return found
