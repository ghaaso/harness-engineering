"""Times hook.core.handle on rebuilt trial events after warming the map's index (in one process, no bridge); profiles
the events in argv[2]. argv[3]: a log folder name under /maps. Prints names and times only."""
import cProfile, datetime as dt, io, json, pstats, sqlite3, sys, time
from hook.core import Config, handle
from lookup.steps import warm

H = "/Users/eash/ctree-build/hook-1.2b"
M = "/Users/eash/ctree-build/trial-runs/map/754be139db3b090d490a18f7136eb29bac5b78e6.sqlite"
evs = [json.loads(l) for l in open(f"{H}/events.jsonl")]
t = time.perf_counter()
con = sqlite3.connect(f"file:{M}?mode=ro", uri=True); warm(con); con.close()
print(f"warm {time.perf_counter()-t:.1f}s")
sel = [int(x) for x in sys.argv[1].split(",")] if sys.argv[1] != "all" else range(len(evs))
prof = {int(x) for x in sys.argv[2].split(",") if x} if len(sys.argv) > 2 else set()
tag = sys.argv[3] if len(sys.argv) > 3 else "p2"
for i in sel:
    e = evs[i]
    cfg = Config(root=f"/Users/eash/ctree-build/trial-runs/{e['run']}/kit", map=M,
                 store="/Users/eash/ctree-build/trial/store.jsonl", checks="/Users/eash/ctree-build/trial-runs/checks.jsonl",
                 log_dir=f"/maps/{tag}-{e['run']}")
    pr = cProfile.Profile() if i in prof else None
    t0 = time.perf_counter()
    if pr: pr.enable()
    out = handle(e["ev"], cfg, now=dt.datetime.fromisoformat(e["t"]))
    if pr: pr.disable()
    ctx = ((out or {}).get("hookSpecificOutput") or {})
    print(f"{i:2d} {e['run']}#{e['k']:02d} {e['kind']:8s} {1000*(time.perf_counter()-t0):8.0f} ms  trial {e['ms_trial']:8.0f}"
          f"  chars {len(ctx.get('additionalContext') or '')}")
    if pr:
        s = io.StringIO(); pstats.Stats(pr, stream=s).sort_stats("cumulative").print_stats(30)
        print("\n".join(l for l in s.getvalue().splitlines() if "/" in l or "ncalls" in l))
