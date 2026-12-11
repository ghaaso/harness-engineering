"""Profiles hook.core.handle on rebuilt trial events (argv: event indices), on the real map. Prints function names and
times only."""
import cProfile, datetime as dt, io, json, pstats, sys, time
from hook.core import Config, handle

H = "/Users/eash/ctree-build/hook-1.2b"
evs = [json.loads(l) for l in open(f"{H}/events.jsonl")]
SORT = sys.argv[2] if len(sys.argv) > 2 else "cumulative"
sel = [int(x) for x in sys.argv[1].split(",")]
for i in sel:
    e = evs[i]
    cfg = Config(root=f"/Users/eash/ctree-build/trial-runs/{e['run']}/kit",
                 map="/Users/eash/ctree-build/trial-runs/map/754be139db3b090d490a18f7136eb29bac5b78e6.sqlite",
                 store="/Users/eash/ctree-build/trial/store.jsonl", checks="/Users/eash/ctree-build/trial-runs/checks.jsonl",
                 log_dir=f"/maps/prof-{e['run']}")
    now = dt.datetime.fromisoformat(e["t"])
    pr = cProfile.Profile()
    t0 = time.perf_counter()
    pr.enable()
    handle(e["ev"], cfg, now=now)
    pr.disable()
    print(f"== event {i} {e['run']}#{e['k']} {e['kind']} wall {time.perf_counter()-t0:.2f}s trial {e['ms_trial']/1000:.1f}s")
    s = io.StringIO()
    pstats.Stats(pr, stream=s).sort_stats(SORT).print_stats(45)
    print("\n".join(l for l in s.getvalue().splitlines() if l.strip() and ("/" in l or "ncalls" in l))[:6000])
