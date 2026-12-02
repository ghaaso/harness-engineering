"""Store 4, the change facts, and the counts computed from them for a question's moment (plan row C06; PD 19, 169-178;
spec M1 "Terms"; D 4.4, D 9.1, D 9.4).

Stored (build.py): `commits` (sha, author time, committer time, message, number of parents), `parents`, `touches` (commit,
parent, path, old path, git's status, similarity, lines added and removed): against every parent of a merge, the
lossless fact. Never stored: a pair, a count, an age.

M1's terms, read as written:
- an *event* is a commit that is not a merge commit (at most one parent);
- its size n is the number of paths it touches, a rename counting once (one touch row, at its new path);
- its age in days is `asked_at` minus its committer time, never below zero (fractions of a day kept);
- the *canonical kernel* of an event is (1 / n) * 0.5 ** (age in days / 365).

`joint_pairs` gives, for every start file and every file touched together with it in an event: how many events, the sum of
1/n, and the canonical kernel summed over those events. A candidate's columns (mb-GCOL) are built from these and from
`file_events`; that unit decides which sums enter which column.
"""
from __future__ import annotations

import datetime as dt
from collections import defaultdict
from dataclasses import dataclass

HALF_LIFE_DAYS = 365.0   # the canonical kernel's (M1: the arm INV365 of d4lib)


def parse_time(s: str) -> dt.datetime:
    return dt.datetime.strptime(s, "%Y-%m-%dT%H:%M:%S.%fZ").replace(tzinfo=dt.timezone.utc)


def age_days(asked_at: str, committer_time: str) -> float:
    """Days from the commit to the question, never below zero."""
    d = (parse_time(asked_at) - parse_time(committer_time)).total_seconds() / 86400.0
    return d if d > 0 else 0.0


def kernel(n: int, age: float) -> float:
    return (1.0 / n) * 0.5 ** (age / HALF_LIFE_DAYS)


@dataclass(frozen=True)
class JointStats:
    events: int       # events that touch both the start file and the partner
    sum_inv_n: float  # sum of 1 / n over those events
    kernel: float     # the canonical kernel summed over those events


def _need(asked_at):
    if asked_at is None:
        raise ValueError("asked_at is required: every count is a view at the question's moment")


def events(con) -> list[tuple]:
    """Every event: [(sha, committer_time, n)], sorted by committer time then sha. n counts touch rows; an event
    that touches no path (an empty commit) has n = 0 and no pair."""
    rows = con.execute(
        "SELECT c.sha, c.committer_time, (SELECT count(*) FROM touches t WHERE t.sha = c.sha) "
        "FROM commits c WHERE c.n_parents <= 1 ORDER BY c.committer_time, c.sha").fetchall()
    return rows


def file_events(con, path: str) -> list[tuple]:
    """The events that touch `path`: [(sha, committer_time, n, change)], sorted by time then sha."""
    return con.execute(
        "SELECT c.sha, c.committer_time, "
        "(SELECT count(*) FROM touches u WHERE u.sha = c.sha), t.change "
        "FROM touches t JOIN commits c ON c.sha = t.sha WHERE c.n_parents <= 1 AND t.path = ? "
        "ORDER BY c.committer_time, c.sha", (path,)).fetchall()


def joint_pairs(con, start_paths, asked_at) -> dict:
    """{(start, partner): JointStats} over the events that touch a start file and another path (the partner, any path
    the event touched, whether or not it is in the tree now)."""
    _need(asked_at)
    out = defaultdict(lambda: [0, 0.0, 0.0])
    for s in sorted(set(start_paths)):
        for sha, ctime, n, _ in file_events(con, s):
            age = age_days(asked_at, ctime)
            for (other,) in con.execute("SELECT path FROM touches WHERE sha = ? AND path != ? ORDER BY path", (sha, s)):
                v = out[(s, other)]
                v[0] += 1
                v[1] += 1.0 / n
                v[2] += kernel(n, age)
    return {k: JointStats(v[0], v[1], v[2]) for k, v in sorted(out.items())}


def change_counts(con, asked_at) -> dict:
    """{path: (events touching it, canonical kernel summed over them)}: the file's own total (M1 block B, H)."""
    _need(asked_at)
    out = defaultdict(lambda: [0, 0.0])
    for sha, ctime, n in events(con):
        age = age_days(asked_at, ctime)
        for (p,) in con.execute("SELECT path FROM touches WHERE sha = ?", (sha,)):
            out[p][0] += 1
            out[p][1] += kernel(n, age)
    return {p: (v[0], v[1]) for p, v in sorted(out.items())}
