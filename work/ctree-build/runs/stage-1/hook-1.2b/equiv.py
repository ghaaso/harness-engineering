"""The equivalence check of brief 1.2b on the real map.

  new <out>                 (unit copy) every rebuilt trial event through the fixed hook.core.handle, in order, in one
                            warm process (the resident server's path without its socket); for each event with a lookup:
                            the act's time, the manifest and budget the hook gave, and digests of the Lookup and Pack.
  old <new-out> <out> a b   (landing copy, the landed code) for events a..b-1 of new-out: the landed lookup() and
                            deliver() on the same act, manifest and budget; the same digests.
Digests are sha256 of JSON with exact floats (repr). Prints counts only."""
import datetime as dt, hashlib, json, os, sqlite3, sys, time

H = "/Users/eash/ctree-build/hook-1.2b"
M = "/Users/eash/ctree-build/trial-runs/map/754be139db3b090d490a18f7136eb29bac5b78e6.sqlite"
STORE = "/Users/eash/ctree-build/trial/store.jsonl"
CHECKS = "/Users/eash/ctree-build/trial-runs/checks.jsonl"


def sha(x):
    return hashlib.sha256(json.dumps(x, sort_keys=True, default=repr).encode()).hexdigest()


def cand(c):
    return [c.what, c.id, c.file, sorted(c.routes), c.distance, sorted((k, repr(float(v))) for k, v in c.features.items()),
            list(c.labels), c.hash, repr(c.entry)]


def digest(lk, pk):
    q = lk.question
    qd = [q.kind, q.text, q.path, q.range, list(q.places), sorted(q.symbols), sorted(q.idents), list(q.handles),
          repr(q.named), q.command, sorted(q.manifest.entries), sorted(q.manifest.spans), sorted(q.manifest.places)]
    out = {"question": sha(qd), "binding": sha([cand(c) for c in lk.binding]),
           "others": sha([cand(c) for c in lk.others]), "dropped": sha([list(x) for x in lk.dropped]),
           "text": sha(pk.text), "items": [[i.id, i.what, i.form, i.chars] for i in pk.items],
           "overflow": sha([list(x) for x in pk.overflow]), "left": sha(list(pk.left)), "outcome": sha(pk.outcome),
           "n": [len(lk.binding), len(lk.others), len(lk.dropped), len(pk.items)]}
    return out


def channel_h_per_start(con, starts, asked_at):
    """filefind's channel_h with model2's joint_pairs called once per start file: the pairs of one start are the same
    as in the call over all starts, and channel_h adds them in (start, partner) order, so the sums are the same; it
    does not hold every pair at once (the landed run of event 15 was killed for memory in the VM)."""
    import math
    from filefind.stores import changes
    tree = {p for (p,) in con.execute("SELECT path FROM files")}
    for s, w in starts.items():
        if s not in tree:
            raise KeyError(f"start file {s} is not a file of this store")
        if not (isinstance(w, (int, float)) and math.isfinite(w) and w > 0):
            raise ValueError(f"weight of {s} must be a positive finite number, got {w!r}")
    out = {}
    for s in sorted(set(starts)):
        for (_s, p), st in changes.joint_pairs(con, [s], asked_at).items():
            if p in tree:
                out[p] = out.get(p, 0.0) + starts[s] * st.kernel
    return dict(sorted(out.items()))


def root_of(e):
    return f"/Users/eash/ctree-build/trial-runs/{e['run']}/kit"


def new(out):
    from hook.core import Config, handle
    from lookup.deliver import deliver
    evs = [json.loads(l) for l in open(f"{H}/events.jsonl")]
    with open(out, "w") as f:
        for i, e in enumerate(evs):
            seen = []

            def spy(lk, **kw):
                pk = deliver(lk, **kw)
                seen.append((lk, kw, pk))
                return pk

            cfg = Config(root=root_of(e), map=M, store=STORE, checks=CHECKS, log_dir=f"/maps/eq-new-{e['run']}")
            t = time.perf_counter()
            handle(e["ev"], cfg, deliver=spy, now=dt.datetime.fromisoformat(e["t"]))
            ms = 1000 * (time.perf_counter() - t)
            rec = {"i": i, "lookup": bool(seen), "ms": round(ms)}
            if seen:
                lk, kw, pk = seen[0]
                m = lk.question.manifest
                rec.update(budget=kw["budget_chars"], session=kw["session"],
                           manifest={"entries": sorted(m.entries), "spans": sorted(m.spans), "places": sorted(m.places)},
                           digest=digest(lk, pk))
            f.write(json.dumps(rec) + "\n")
    print("new done", sum(1 for _ in open(out)))


def old(new_out, out, a, b):
    from hook.act import act_of
    from lookup import Manifest, lookup
    from lookup.deliver import deliver
    from lookup.scrub import Scrubber
    from store.jsonl import JsonlStore
    evs = [json.loads(l) for l in open(f"{H}/events.jsonl")]
    recs = [json.loads(l) for l in open(new_out)]
    if os.environ.get("EQUIV_H_PER_START"):   # memory only: see channel_h_per_start
        sys.modules["lookup.steps"].channel_h = channel_h_per_start
    with open(out, "a") as f:
        for r in recs[a:b]:
            if not r["lookup"]:
                continue
            e = evs[r["i"]]
            root = root_of(e)
            act = act_of(e["ev"], root, dt.datetime.fromisoformat(e["t"]))
            m = r["manifest"]
            man = Manifest(entries=frozenset(m["entries"]), spans=frozenset(m["spans"]), places=frozenset(m["places"]))
            scrub = Scrubber.from_env(root=root)
            con = sqlite3.connect(f"file:{M}?mode=ro", uri=True)
            t = time.perf_counter()
            lk = lookup(act, JsonlStore.load(STORE), con, manifest=man, scrubber=scrub)
            pk = deliver(lk, budget_chars=r["budget"], log=f"/maps/eq-old-outcome.jsonl", session=r["session"],
                         scrubber=scrub, calls_left=None)
            con.close()
            f.write(json.dumps({"i": r["i"], "ms": round(1000 * (time.perf_counter() - t)), "digest": digest(lk, pk)}) + "\n")
            f.flush()
            print("old", r["i"], flush=True)


if __name__ == "__main__":
    if sys.argv[1] == "new":
        new(sys.argv[2])
    else:
        old(sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5]))
