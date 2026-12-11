"""For the events where the equivalence digests differ: dumps the full candidate lists (binding, others, dropped) and
the Pack outcome of one side, the act and manifest as in equiv-new.jsonl. new = the unit copy's lookup on a kept
connection, old = the landing copy's. Writes JSON only; prints event indices and times."""
import datetime as dt, json, os, sqlite3, sys, time
sys.path.insert(0, "/Users/eash/ctree-build/hook-1.2b")
from equiv import H, M, STORE, cand, root_of, channel_h_per_start
from hook.act import act_of
from lookup import Manifest, lookup
from lookup.deliver import deliver
from lookup.scrub import Scrubber
from store.jsonl import JsonlStore

mode, out, idx = sys.argv[1], sys.argv[2], [int(x) for x in sys.argv[3:]]
evs = [json.loads(l) for l in open(f"{H}/events.jsonl")]
recs = {r["i"]: r for r in map(json.loads, open(f"{H}/out/equiv-new.jsonl"))}
if mode == "new":
    from hook.core import _connect
    con = _connect(M)
store = JsonlStore.load(STORE)
with open(out, "a") as f:
    for i in idx:
        if mode == "old":
            if os.environ.get("EQUIV_H_PER_START"):
                sys.modules["lookup.steps"].channel_h = channel_h_per_start
            con = sqlite3.connect(f"file:{M}?mode=ro", uri=True)
        e, r = evs[i], recs[i]
        root = root_of(e)
        act = act_of(e["ev"], root, dt.datetime.fromisoformat(e["t"]))
        m = r["manifest"]
        man = Manifest(entries=frozenset(m["entries"]), spans=frozenset(m["spans"]), places=frozenset(m["places"]))
        scrub = Scrubber.from_env(root=root)
        t = time.perf_counter()
        lk = lookup(act, store, con, manifest=man, scrubber=scrub)
        pk = deliver(lk, budget_chars=r["budget"], log=f"/maps/diffc-{mode}-outcome.jsonl", session=r["session"],
                     scrubber=scrub, calls_left=None)
        f.write(json.dumps({"i": i, "binding": [cand(c) for c in lk.binding], "others": [cand(c) for c in lk.others],
                            "dropped": [list(x) for x in lk.dropped], "outcome": pk.outcome}, default=repr) + "\n")
        f.flush()
        print(mode, i, round(time.perf_counter() - t, 1), flush=True)
