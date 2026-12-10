"""Upkeep off the path (piece 3a.2, unit ct-upkeep; D9; NOTES-3a.2.md has it on one page).

    rep = run(journal, out_dir, log_dir, freeze=False, con=None)

Programs only, never a model, never inside a hook event: the resident server runs it on its one background line when
that line is idle (hook/filing.py), and `python -m store.upkeep --config <hook config>` runs it between jobs.

  views   a view per key (a place an entry is filed at): its live entries in order (binding first), their states,
          the due ones and, given a map, the trace items that differ from it (found by hash). Only keys in demand
          are brought up to date, in order of worth (the records that touched the key since its last view x its
          demand), at most VIEW_BUDGET per run; a view that changed queues the keys its entries point at
          (supersedes, differs) when their own change passes DEP_AT. A key nobody asks for is not rewritten.
  cold    an unconfirmed entry with no mark of worth (filed, witnessed, repeated, a later entry that differs from it)
          in the last COLD_AFTER places goes cold: one `cold` record in the journal, the only record upkeep writes.
          It leaves the lists searched by default and stays reachable by its id; the next mark of worth warms it.

Inputs: the journal's records, and the hook's logs in log_dir (outcome.jsonl: the act's places at each lookup; the
per-session logs: what was delivered; places.jsonl: the places landed, upkeep's clock). The same inputs give the
same views and the same cold set. With freeze on (S9) views are still made (they are derived) and nothing goes cold.
"""
from __future__ import annotations

import argparse
import datetime as dt
import glob
import hashlib
import json
import os
import sys
import time

from .journal_iface import Fold, FakeJournal, canonical

VIEW_BUDGET = 16    # views made per run (D9 point 2: a fixed budget; start value, no error pair measured)
DEP_AT = 1          # records since its last view that a pointed-at key needs to be queued by a changed view
COLD_AFTER = 6      # places without a mark of worth before an unconfirmed entry goes cold (one stage-2 job: P1-P6)
VIEWS = "views.json"
LOG = "upkeep.jsonl"
STATE_RANK = {"settled": 0, "stale": 1, "contested": 2, "open": 3, "unconfirmed": 4, "cold": 5}


# ---------------------------------------------------------------- inputs

def records(journal) -> list:
    """The journal's records in order, as filed (rid and prev dropped)."""
    if isinstance(journal, FakeJournal):
        return list(journal.records)
    journal._fold()                         # checks every line (rid, chain) before we read them
    out = []
    with open(journal.path, "rb") as f:
        data = f.read(journal._off)
    for raw in data.split(b"\n")[:-1]:
        r = json.loads(raw)
        r.pop("rid"), r.pop("prev")
        out.append(r)
    return out


def _lines(path) -> list:
    if not path or not os.path.exists(path):
        return []
    out = []
    with open(path, encoding="utf-8") as f:
        for ln in f:
            try:
                out.append(json.loads(ln))
            except ValueError:
                pass                       # a torn last line of a log being written
    return out


def logs(log_dir) -> dict:
    """{'lookups': [act places per lookup], 'delivered': [(t, [ids])], 'places': [t of each place landed]}."""
    if not log_dir:
        return {"lookups": [], "delivered": [], "places": []}
    special = {"outcome.jsonl", "places.jsonl", "filings.jsonl", "landing.jsonl", "pending.jsonl", "line.jsonl", LOG}
    delivered = []
    for p in sorted(glob.glob(os.path.join(log_dir, "*.jsonl"))):
        if os.path.basename(p) not in special:
            delivered += [(r.get("t") or "", list(r.get("delivered") or ())) for r in _lines(p) if r.get("delivered")]
    return {"lookups": [list(r.get("places") or ()) for r in _lines(os.path.join(log_dir, "outcome.jsonl"))],
            "delivered": sorted(delivered),
            "places": sorted(r["t"] for r in _lines(os.path.join(log_dir, "places.jsonl")) if r.get("t"))}


def _ts(t) -> dt.datetime:
    d = dt.datetime.fromisoformat(str(t).replace("Z", "+00:00"))
    return d if d.tzinfo else d.replace(tzinfo=dt.timezone.utc)


def _under(key, place) -> bool:
    return key == "." or key == place or (key.endswith("/") and place.startswith(key))


# ---------------------------------------------------------------- the pure part

def _fold(recs, sp=None) -> Fold:
    f = Fold(**(sp or {}))
    for r in recs:
        f.apply(r)
    return f


def demand(fold, lg) -> dict:
    """key -> lookups at a place under it + deliveries of its entries (D9 point 2's need: the rate of deliveries)."""
    keys = {p for r in fold.recs.values() for p in r["places"]}
    at = {}
    for i, r in fold.recs.items():
        for p in r["places"]:
            at.setdefault(p, set()).add(i)
    d = dict.fromkeys(keys, 0)
    for places in lg["lookups"]:
        for k in keys:
            if any(_under(k, p) for p in places):
                d[k] += 1
    for _, ids in lg["delivered"]:
        for k in keys:
            if at[k].intersection(ids):
                d[k] += 1
    return d


def view(fold, key, con=None) -> dict:
    """The view of one key now (D3: derived; made when first asked for). Live entries: not superseded, not cold."""
    from lookup.steps import cached
    blobs = cached(con, "blobs") if con is not None else None
    spans = cached(con, "stable_hash") if con is not None else None
    rows, due, stale = [], [], {}
    for i, r in fold.recs.items():
        if key not in r["places"]:
            continue
        m = fold.marks(i)
        if m.state in ("superseded", "cold"):
            continue
        rows.append((STATE_RANK.get(m.state, 9), m.seq, i, m.state, r["kind"], r["claim"]))
        if m.due:
            due.append(i)
        if blobs is not None:
            off = [t["span"] or t["path"] for t in r["trace"]
                   if (blobs.get(t["path"]) if t["span"] is None else spans.get(t["span"])) != t["hash"]]
            if off:
                stale[i] = off
    rows.sort()
    v = {"entries": [list(x[2:]) for x in rows], "due": sorted(due), "stale": stale}
    v["hash"] = hashlib.sha256(canonical(v).encode()).hexdigest()[:16]
    return v


def _touches(fold, recs, start) -> dict:
    """key -> records since index `start` that touched an entry at the key (or pointed at one)."""
    out = {}
    for r in recs[start:]:
        ids = [r["entry"]] + (list(r.get("supersedes") or ()) + list(r.get("differs") or ()) if r["rec"] == "filed" else [])
        for i in ids:
            for p in fold.recs[i]["places"]:
                out[p] = out.get(p, 0) + 1
    return out


def plan(fold, recs, old, dem) -> tuple:
    """({key: worth} for the keys worth a view now, {key: records since its last view}). old: views.json's 'views'.
    Worth = change x demand (D9 point 2): a key with no demand or no change is not rewritten (point 3)."""
    by_start, change = {}, {}
    for k in dem:
        start = old[k]["n"] if k in old else 0
        if start not in by_start:
            by_start[start] = _touches(fold, recs, start)
        change[k] = by_start[start].get(k, 0)
    worth = {k: change[k] * dem[k] for k in dem if change[k] and dem[k]}
    return worth, change


def cold_set(fold, recs, lg, after=COLD_AFTER) -> list:
    """Unconfirmed entries whose last mark of worth lies `after` or more places back (D9 point 5)."""
    places = [_ts(t) for t in lg["places"]]
    if not places:
        return []                          # no clock but the places: nothing goes cold
    last = {}
    for r in recs:
        if r["rec"] in ("filed", "witnessed", "repeated"):
            last[r["entry"]] = r["t"]
        if r["rec"] == "filed":
            for x in r["differs"]:
                last[x] = r["t"]
    out = []
    for i in fold.recs:
        if fold.marks(i).state != "unconfirmed":
            continue
        t = _ts(last[i])
        if sum(1 for p in places if p > t) >= after:
            out.append(i)
    return out


# ---------------------------------------------------------------- one run

def _write(path, obj):
    tmp = f"{path}.tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        f.write(json.dumps(obj, sort_keys=True, indent=1) + "\n")
    os.replace(tmp, path)


def run(journal, out_dir, log_dir, *, freeze=False, con=None, budget=VIEW_BUDGET, after=COLD_AFTER) -> dict:
    """One upkeep run: cold marks (not while frozen), then views in order of worth within the budget. Returns the
    report (also appended to out_dir/upkeep.jsonl)."""
    t0 = time.perf_counter()
    os.makedirs(out_dir, exist_ok=True)
    lg = logs(log_dir)
    recs = records(journal)
    fold = _fold(recs, getattr(journal, "_sp", None))
    cold = [] if freeze else cold_set(fold, recs, lg, after)
    for i in cold:
        journal.record("cold", i, ref=f"no mark of worth in the last {after} places")
    if cold:
        recs = records(journal)
        fold = _fold(recs, getattr(journal, "_sp", None))
    path = os.path.join(out_dir, VIEWS)
    old = (json.load(open(path, encoding="utf-8")) if os.path.exists(path) else {}).get("views", {})
    dem = demand(fold, lg)
    worth, change = plan(fold, recs, old, dem)
    queue = sorted(worth, key=lambda k: (-worth[k], k))
    new, made, changed, done = dict(old), [], [], set()
    while queue and len(made) < budget:
        k = queue.pop(0)
        if k in done:
            continue
        done.add(k)
        v = dict(view(fold, k, con), n=len(recs), demand=dem[k], worth=worth.get(k, 0))
        made.append(k)
        if k not in old or old[k]["hash"] != v["hash"]:
            changed.append(k)
            pts = {x for e in v["entries"] for x in fold.m[e[0]]["supersedes"] + tuple(fold.m[e[0]]["differs"])}
            for k2 in sorted({p for x in pts for p in fold.recs[x]["places"]} - done):
                if change.get(k2, 0) >= DEP_AT and k2 not in queue:
                    worth[k2] = change[k2] * max(dem.get(k2, 0), dem[k])      # it inherits the need of the view it rests under
                    queue.append(k2)
                    queue.sort(key=lambda x: (-worth[x], x))
        new[k] = v
    _write(path, {"n": len(recs), "views": new})
    rep = {"journal_n": len(recs), "keys": len(dem), "in_demand": sum(1 for k in dem if dem[k]),
           "made": made, "changed": changed, "left": [k for k in queue if k not in done],
           "cold": cold, "frozen": bool(freeze), "ms": round((time.perf_counter() - t0) * 1000, 1)}
    with open(os.path.join(out_dir, LOG), "a", encoding="utf-8") as f:
        f.write(json.dumps(dict(rep, t=dt.datetime.now(dt.timezone.utc).isoformat(timespec="seconds"))) + "\n")
    return rep


def out_dir_of(store_path) -> str:
    """Where upkeep writes for a journal file: <home>/upkeep (beside the journal, outside every work tree)."""
    return os.path.join(os.path.dirname(os.path.abspath(store_path)), "upkeep")


def idle(cfg) -> dict:
    """Upkeep at idle in the resident server (hook/filing.py's line), on a journal of its own as the landing's; the
    report is one line of <log_dir>/upkeep.jsonl beside it. Never raises."""
    from hook.place import _resolve
    try:
        from .setpoints import values
        out = out_dir_of(cfg.store)
        v = values(out)
        return run(_resolve(cfg.store_loader)(cfg.store), out, cfg.log_dir, freeze=cfg.freeze, budget=v["view_budget"],
                   after=v["cold_after"])
    except Exception as x:
        rep = {"error": f"{type(x).__name__}: {str(x)[:300]}"}
        with open(os.path.join(cfg.log_dir, LOG), "a", encoding="utf-8") as f:
            f.write(json.dumps(rep) + "\n")
        return rep


def between(cfg_path, apply=False) -> dict:
    """Between jobs (the runner, before the next job's sessions): upkeep, one set-point step, one promotion step,
    each honouring the config's freeze. apply: the moved budget written into the config."""
    from .journal import JournalStore
    from . import promote, setpoints
    with open(cfg_path, encoding="utf-8") as f:
        cfg = json.load(f)
    out, logd, frz = out_dir_of(cfg["store"]), cfg.get("log_dir"), bool(cfg.get("freeze"))
    con = None
    m = cfg.get("tree") or cfg.get("map")
    if m and os.path.exists(m):
        import sqlite3
        con = sqlite3.connect(f"file:{m}?mode=ro", uri=True)
    j = JournalStore.load(cfg["store"])
    rep = {"upkeep": run(j, out, logd, freeze=frz, con=con, budget=setpoints.values(out)["view_budget"],
                         after=setpoints.values(out)["cold_after"]),
           "setpoints": setpoints.step(j, out, logd, freeze=frz),
           "promotion": promote.step(j, out, logd, freeze=frz)}
    if apply and not frz:
        cfg.update(setpoints.config_keys(out))
        with open(cfg_path + ".tmp", "w", encoding="utf-8") as f:
            json.dump(cfg, f, indent=1)
        os.replace(cfg_path + ".tmp", cfg_path)
    return rep


def main(argv=None):
    ap = argparse.ArgumentParser(prog="python -m store.upkeep")
    ap.add_argument("--config", required=True, help="the hook's config (store, log_dir, map, freeze)")
    ap.add_argument("--between", action="store_true", help="also one set-point step and one promotion step")
    ap.add_argument("--apply", action="store_true", help="with --between: write the moved budget into the config")
    a = ap.parse_args(argv)
    if a.between:
        print(json.dumps(between(a.config, a.apply), default=str))
        return
    from .journal import JournalStore
    cfg = json.load(open(a.config, encoding="utf-8"))
    j = JournalStore.load(cfg["store"])
    con = None
    m = cfg.get("tree") or cfg.get("map")
    if m and os.path.exists(m):
        import sqlite3
        con = sqlite3.connect(f"file:{m}?mode=ro", uri=True)
    rep = run(j, out_dir_of(cfg["store"]), cfg.get("log_dir"), freeze=bool(cfg.get("freeze")), con=con)
    print(json.dumps(rep))


if __name__ == "__main__":
    sys.exit(main())
