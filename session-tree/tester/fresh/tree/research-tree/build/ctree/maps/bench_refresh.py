"""Times a fresh build against a refresh on a synthetic repository (run in ctree-counts:1, never on a real one):
    CTREE_CMD='python -m maps.bench_refresh 300 60' sh in-image.sh      # files, commits"""
import os
import sys
import tempfile
import time

import maps.core as core  # first: it makes filefind.stores importable without numpy
from filefind.replay.driver import QuestionInput, replay
from maps import map_at, refresh_at, worktree_map
from maps.test_maps import git


def main(n_files=300, n_commits=60):
    tmp = tempfile.mkdtemp()
    os.environ["CTREE_MAPS_DIR"] = tmp + "/maps"
    r = tmp + "/repo"
    os.mkdir(r)
    git(r, "init", "-q", "-b", "main")
    body = "".join(f"def f{j}(x):\n    return g{j}(x) + {j}\n\n" for j in range(12))
    for i in range(n_files):
        with open(f"{r}/m{i}.py", "w") as f:
            f.write(f"from m{(i + 1) % n_files} import f0\n\n" + body)
    git(r, "add", "-A")
    git(r, "commit", "-q", "-m", "0", t=1_700_000_000)
    for c in range(1, n_commits):
        for i in (c % n_files, (c * 7) % n_files):
            with open(f"{r}/m{i}.py", "a") as f:
                f.write(f"\ndef extra{c}():\n    return {c}\n")
        git(r, "commit", "-q", "-am", str(c), t=1_700_000_000 + c)
    shas = git(r, "rev-list", "--reverse", "HEAD").split()
    a, b = shas[-2], shas[-1]
    t = time.perf_counter()
    replay(r + "/.git", QuestionInput("q", "map", "", None, b, ""), core.RENAMES)
    t_replay = time.perf_counter() - t
    t = time.perf_counter(); map_at(r, a); t_fresh_a = time.perf_counter() - t
    t = time.perf_counter(); refresh_at(r, b, a); t_refresh = time.perf_counter() - t
    os.environ["CTREE_MAPS_DIR"] = tmp + "/maps2"
    t = time.perf_counter(); map_at(r, b); t_fresh_b = time.perf_counter() - t
    os.environ["CTREE_MAPS_DIR"] = tmp + "/maps"
    with open(f"{r}/m1.py", "a") as f:
        f.write("\ndef dirty():\n    return 0\n")
    open(f"{r}/new.py", "w").write("def n():\n    return 1\n")
    t = time.perf_counter(); worktree_map(r); t_wt = time.perf_counter() - t
    print(f"files={n_files} commits={n_commits} replay_only={t_replay:.2f}s fresh_build={t_fresh_b:.2f}s "
          f"refresh_one_commit={t_refresh:.2f}s worktree_refresh={t_wt:.2f}s")


if __name__ == "__main__":
    main(*map(int, sys.argv[1:]))
