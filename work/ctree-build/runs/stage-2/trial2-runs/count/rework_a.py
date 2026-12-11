"""Count 2 (WRONG.md section 4): rework lines per run, successor session and file. In ctree-counts:1, network off."""
import json, re, sys
from collections import Counter, defaultdict
from common import *


def main():
    out = {}
    for run in sys.argv[1:] or RUNS:
        cl = commits(run)
        idx = {c: i for i, c in enumerate([BASE] + cl)}
        sess = sessions(run)
        origin = {}                       # commit -> session n that made it
        for s in sess:
            for c in cl:
                if idx[s["start"]] < idx[c] <= idx[s["tip"]]:
                    origin[c] = s["n"]
        res = {"run": run, "arm": ARM[run], "sessions": {}}
        for s in sess:
            if s["n"] == 1:
                continue
            S, T = s["start"], s["tip"]
            files = [f for f in git(run, "ls-tree", "-r", "--name-only", S, "--", MB + "memory/", MB + "STATE.md").splitlines()]
            rows = {}
            for f in files:
                d = git(run, "diff", "--no-renames", "-w", "-U0", S, T, "--", f)
                removed = set()
                for m in re.finditer(r"^@@ -(\d+)(?:,(\d+))? \+", d, re.M):
                    a, b = int(m[1]), int(m[2]) if m[2] is not None else 1
                    removed |= set(range(a, a + b))
                bl = git(run, "blame", "-l", "-s", "-w", S, "--", f).splitlines()
                by_line = {}
                for ln in bl:
                    m = re.match(r"\^?([0-9a-f]+)\s+(?:\S+\s+)?(\d+)\)", ln)
                    if m:
                        by_line[int(m[2])] = m[1]
                def earlier(h):
                    return any(c.startswith(h[:39]) and idx[c] <= idx[S] for c in origin) if False else (h in origin or any(c.startswith(h) for c in origin))
                stand = {n: h for n, h in by_line.items() if h.lstrip("^") in origin}
                rw = Counter(origin[stand[n]] for n in removed if n in stand)
                rows[f] = {"test": bool(re.search(r"(^|/)(test_[^/]*\.py|[^/]*_test\.py|conftest\.py)$", f)),
                           "standing_added_lines": len(stand), "rework_lines": sum(rw.values()),
                           "rework_by_origin_session": {str(k): v for k, v in sorted(rw.items())}, "lines_at_S": len(by_line)}
            res["sessions"][str(s["n"])] = {"start": S, "tip": T, "files": rows}
            tot = sum(r["rework_lines"] for r in rows.values()); base = sum(r["standing_added_lines"] for r in rows.values())
            print(run, s["n"], "rework", tot, "of standing", base, flush=True)
        out[run] = res
        json.dump(res, open(f"{OUT}/out/rework-{run}.json", "w"), indent=1, sort_keys=True)


if __name__ == "__main__":
    main()
