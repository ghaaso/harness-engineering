"""Times the gate per entry on a synthetic repository and store (run in ctree-counts:1, never on real data):
    CTREE_CMD='python -m store.bench_gate 300 1000 200' sh in-image.sh      # files, entries held, filings timed
Each timed filing is one of four: a new entry (filed), a repeat, a contradiction (put in front, then answered and
filed: both calls timed), an unresolved place (refused). Times are of gate.file alone, the journal on the container's
own disk; the first call, which reads the map's names, is reported apart."""
import os
import sqlite3
import statistics
import sys
import tempfile
import time

import maps.core  # noqa: F401  first: it makes filefind.stores importable without numpy
from lookup.scrub import Scrubber
from maps import map_at, worktree_map
from maps.test_maps import git
from store.gate import EntryGate
from store.gate_iface import Claim
from store.journal import JournalStore


def tok(k):
    return f"w{k:x}"


def main(n_files=300, n_held=1000, n_timed=200):
    tmp = tempfile.mkdtemp()
    os.environ["CTREE_MAPS_DIR"] = tmp + "/maps"
    r = tmp + "/repo"
    os.mkdir(r)
    git(r, "init", "-q", "-b", "main")
    body = "".join(f"def f{j}(x):\n    return g{j}(x) + {j}\n\n" for j in range(12))
    for i in range(n_files):
        with open(f"{r}/m{i}.py", "w") as f:
            f.write(body)
    git(r, "add", "-A")
    git(r, "commit", "-q", "-m", "0", t=1_700_000_000)
    con = sqlite3.connect(map_at(r, git(r, "rev-parse", "HEAD")))
    wt = sqlite3.connect(worktree_map(r))
    j = JournalStore(tmp + "/home", create=True)
    for k in range(n_held):      # held entries, two words apart from each other: no contradiction among them
        j.file(kind="finding", claim=f"{tok(k)} holds for {tok(k + 7 * n_held)}", places=(f"m{k % n_files}.py",),
               handles=(("ident", f"f{k % 12}"),), job="held", session=f"s{k}")
    g = EntryGate(j, Scrubber.from_env(root=r))
    t = time.perf_counter()
    first = g.file(Claim(kind="finding", claim="the first call reads the names", job="b", session="s",
                         places=("m0.py",)), maps=(con, wt))
    t_first = time.perf_counter() - t
    times = {"filed": [], "repeat": [], "contradicts": [], "answered": [], "refused": []}
    for k in range(n_timed):
        i, h = k % n_files, k % max(n_held, 1)
        place = (f"m{h % n_files}.py",)
        kind = k % 4
        if kind == 0 or not n_held:
            c = Claim(kind="finding", claim=f"{tok(10 * n_held + k)} notes {tok(11 * n_held + k)}", job="b",
                      session=f"t{k}", places=(f"m{i}.py",), handles=(("ident", f"f{k % 12}"),))
        elif kind == 1:
            c = Claim(kind="finding", claim=f"{tok(h)} holds for {tok(h + 7 * n_held)}", job="b", session=f"t{k}",
                      places=place)
        elif kind == 2:
            c = Claim(kind="finding", claim=f"{tok(h)} does not hold for {tok(h + 7 * n_held)}", job="b",
                      session=f"t{k}", places=place)
        else:
            c = Claim(kind="finding", claim=f"{tok(k)} refused", job="b", session=f"t{k}", places=(f"m{i}x.py",))
        t = time.perf_counter()
        v = g.file(c, maps=(con, wt))
        times[v.outcome].append(time.perf_counter() - t)
        if v.outcome == "contradicts":
            c = Claim(**{**c.__dict__, "differs": tuple(e.id for e in v.conflicts)})
            t = time.perf_counter()
            v = g.file(c, maps=(con, wt))
            assert v.outcome == "filed", v
            times["answered"].append(time.perf_counter() - t)
    print(f"files={n_files} held={n_held} timed={n_timed} first_call={t_first * 1000:.0f}ms ({first.outcome}) "
          f"journal_entries={j.count()}")
    for k, xs in times.items():
        if xs:
            xs = sorted(x * 1000 for x in xs)
            print(f"  {k:<11} n={len(xs):<4} median={statistics.median(xs):.1f}ms "
                  f"p90={xs[int(0.9 * (len(xs) - 1))]:.1f}ms max={xs[-1]:.1f}ms")


if __name__ == "__main__":
    main(*map(int, sys.argv[1:]))
