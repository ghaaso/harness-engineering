"""Channel H against a brute-force count (plan row C14; spec M1 block A "canonical", "Channel H").

The recount below uses nothing of filefind: it reads the Commit and Touch rows the replay was made from and applies the
definition of M1 directly: an event is a commit with at most one parent; n is its number of touched paths; age is the
days from its committer time to `asked_at`, never below zero; the weight of a partner p of a start file s is the sum
over the events that touch both of (1 / n) * 0.5 ** (age / 365); H(p) is the sum over start files of w_s times that.
Five seeded random histories, with merges (touches against both parents), renames, a 51-path event, events after
`asked_at` (clock skew, clamped to age 0), files outside the tree, and start files that are partners of each other.
"""
import datetime as dt
import random

import pytest

from filefind.channels import channel_h
from filefind.replay.driver import Commit, Touch
from filefind.stores import build_store, open_store

from .conftest import make_replay, sha

ASKED = "2026-06-01T00:00:00.000000Z"
T0 = dt.datetime(2026, 6, 1, tzinfo=dt.timezone.utc)


def _stamp(t):
    return t.strftime("%Y-%m-%dT%H:%M:%S.%fZ")


def _history(seed):
    rng = random.Random(seed)
    tree = [f"d{i % 4}/f{i}.py" for i in range(60)]
    ghosts = [f"gone/g{i}.py" for i in range(4)]            # touched once, not in the tree
    pool = tree + ghosts
    commits, touches = [], []
    for i in range(40):
        c = sha(f"{seed}{i:02x}")[:40]
        c = f"{seed:02d}{i:02d}" + c[4:]
        when = T0 - dt.timedelta(days=rng.uniform(-20, 1100))   # some after asked_at
        merge = i % 9 == 8
        size = 51 if i == 5 else rng.randint(1, 8)
        paths = rng.sample(pool, size)
        parents = (f"p{i}a", f"p{i}b") if merge else (f"p{i}a",)
        commits.append(Commit(c, parents, _stamp(when), _stamp(when), f"commit {i}"))
        for par in parents:
            for p in paths:
                renamed = (not merge) and rng.random() < 0.1
                touches.append(Touch(c, par, p, "old/" + p if renamed else None, "R" if renamed else "M",
                                     90 if renamed else None, 1, 1))
    return tree, commits, touches


def _brute(commits, touches, tree, starts):
    by_commit = {}
    for t in touches:
        by_commit.setdefault(t.commit, []).append(t)
    out = {}
    for c in commits:
        if len(c.parents) > 1:
            continue
        paths = [t.path for t in by_commit[c.sha]]
        n = len(paths)
        when = dt.datetime.strptime(c.committer_time, "%Y-%m-%dT%H:%M:%S.%fZ").replace(tzinfo=dt.timezone.utc)
        age = max(0.0, (T0 - when).total_seconds() / 86400)
        k = (1.0 / n) * 0.5 ** (age / 365.0)
        for s, w in starts.items():
            if s in paths:
                for p in paths:
                    if p != s and p in tree:
                        out[p] = out.get(p, 0.0) + w * k
    return dict(sorted(out.items()))


@pytest.mark.parametrize("seed", [1, 2, 3, 4, 5])
def test_h_equals_the_brute_force_count(tmp_path, cfg, seed):
    tree, commits, touches = _history(seed)
    files = {p: "def f():\n    return 1\n" for p in tree}
    build_store(tmp_path / "s.sqlite", make_replay(files, commits, touches), cfg)
    con = open_store(tmp_path / "s.sqlite")
    rng = random.Random(100 + seed)
    starts = {s: w for s, w in zip(rng.sample(tree, 3), (1.0, 0.5, 1 / 3))}
    got = channel_h(con, starts, ASKED)
    want = _brute(commits, touches, set(tree), starts)
    assert want, "the history must give at least one partner, or the test counts nothing"
    assert list(got) == list(want)
    for p in want:
        assert got[p] == pytest.approx(want[p], rel=1e-12, abs=0)
    # the sum over all partners equals the sum of the brute-force contributions (the check named in the row)
    assert sum(got.values()) == pytest.approx(sum(want.values()), rel=1e-12)


def test_the_bulk_event_is_counted_at_one_over_its_size(tmp_path, cfg):
    # seed 1's 51-path event (commit index 5): a start file inside it has every other tree file of it as a partner at
    # (1/51) * 0.5 ** (age/365); this pins the 1/n weight with a size of 51 apart from the random recount.
    tree, commits, touches = _history(1)
    files = {p: "def f():\n    return 1\n" for p in tree}
    build_store(tmp_path / "s.sqlite", make_replay(files, commits, touches), cfg)
    con = open_store(tmp_path / "s.sqlite")
    bulk = commits[5]
    assert len([t for t in touches if t.commit == bulk.sha]) == 51
    only_bulk = [t.path for t in touches if t.commit == bulk.sha and t.path in tree]
    assert len(only_bulk) >= 2
    s = only_bulk[0]
    got = channel_h(con, {s: 1.0}, ASKED)
    when = dt.datetime.strptime(bulk.committer_time, "%Y-%m-%dT%H:%M:%S.%fZ").replace(tzinfo=dt.timezone.utc)
    age = max(0.0, (T0 - when).total_seconds() / 86400)
    one = (1 / 51) * 0.5 ** (age / 365)
    for p in only_bulk[1:]:
        assert got[p] >= one - 1e-15      # at least this event's share (others may add more)
