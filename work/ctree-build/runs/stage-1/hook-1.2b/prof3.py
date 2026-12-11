"""Splits one event's lookup time by part, repeated in one process (cold, then warm pages), with a fresh connection
each time and with one kept connection. Prints times only."""
import datetime as dt, json, sqlite3, sys, time
import lookup.steps as S
from hook.act import act_of
from lookup.scrub import Scrubber

M = "/Users/eash/ctree-build/trial-runs/map/754be139db3b090d490a18f7136eb29bac5b78e6.sqlite"
evs = [json.loads(l) for l in open("/Users/eash/ctree-build/hook-1.2b/events.jsonl")]
e = evs[int(sys.argv[1])]
root = f"/Users/eash/ctree-build/trial-runs/{e['run']}/kit"
act = act_of(e["ev"], root, dt.datetime.fromisoformat(e["t"]))
scrub = Scrubber.from_env(root=root)
c0 = sqlite3.connect(f"file:{M}?mode=ro", uri=True); S.warm(c0)
kept = sqlite3.connect(f"file:{M}?mode=ro", uri=True)
kept.execute("PRAGMA cache_size = -400000")
for rnd in range(4):
    con = kept if rnd >= 2 else sqlite3.connect(f"file:{M}?mode=ro", uri=True)
    q, rec = S.question(act, con, scrub)
    starts = {p: 1.0 for p in q.places}
    for n in rec.named:
        for p in n.paths:
            starts[p] = max(starts.get(p, 0.0), 1.0 / len(n.paths) if n.kind == "symbol" else 1.0)
    asked = act.time.strftime(S._TS)
    t = {}
    a = time.perf_counter(); S.channel_l(con, rec); t["L"] = time.perf_counter() - a
    a = time.perf_counter(); S.channel_g_best(con, starts); t["G"] = time.perf_counter() - a
    a = time.perf_counter(); S.channel_h_fast(con, starts, asked); t["H"] = time.perf_counter() - a
    a = time.perf_counter(); S.channel_p(con, S.bm25_scores(con, rec.text), asked); t["P"] = time.perf_counter() - a
    print(f"round {rnd} {'kept' if rnd >= 2 else 'fresh'} starts {len(starts)}",
          " ".join(f"{k} {v*1000:.0f}ms" for k, v in t.items()))
