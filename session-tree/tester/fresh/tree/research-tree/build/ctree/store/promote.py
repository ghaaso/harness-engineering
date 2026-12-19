"""Promotion to the general tier (piece 3a.2, unit ct-promote; D9 point 4; NOTES-3a.2.md).

    rep = step(journal, out_dir, log_dir, freeze=False)

Slow and item by item: at most PER_STEP entries a step, only settled ones (state settled, not due, no mark against,
not superseded), only those delivered in at least MIN_SESSIONS sessions (what nearly every session needs, D2 point 2),
under the tier's budget (the set point general_budget, in characters). When full, the entry that earns least leaves,
back to the store, never deleted (nothing is written to the journal). An entry that differs from one already promoted
is not promoted (it stays where it is; a ruling's goes on the owner's page, listed). A promoted entry that is no longer
settled, or has gone due or contested, is demoted at every step, frozen or not: no entry is carried as general that
D7 would not deliver as binding. Frozen (S9), nothing is promoted.

Where it goes in this build: <home>/upkeep/general.json, the general tier's list for the site record (T1, kit v2's
loaded prefix; pipeline line 637). T1 is not built and the catalog (T0) was cut (VERDICT-0.6), so no built path
loads it; the entry is still delivered at the act (T3) as before.
"""
from __future__ import annotations

import glob
import json
import os

PER_STEP = 1
MIN_SESSIONS = 2
FILE = "general.json"


def _sessions(log_dir) -> dict:
    """entry id -> the sessions it was delivered in (the hook's per-session logs)."""
    from .upkeep import _lines
    out = {}
    if not log_dir:
        return out
    for p in sorted(glob.glob(os.path.join(log_dir, "*.jsonl"))):
        sid = os.path.basename(p)[:-6]
        if "-" not in sid:                 # the logs named by what they hold (outcome, places, ...), not by a session
            continue
        for r in _lines(p):
            for i in r.get("delivered") or ():
                out.setdefault(i, set()).add(sid)
    return out


def settled(fold, i) -> bool:
    m = fold.m[i]
    return fold.state(i) == "settled" and not m["due"] and not m["against"] and not m["superseded_by"]


def _chars(fold, i) -> int:
    r = fold.recs[i]
    return len(f"## {r['kind']} {i}\n{r['claim']}\n{r['body']}")


def step(journal, out_dir, log_dir, *, freeze=False) -> dict:
    from .setpoints import fold_args, values
    from .upkeep import _fold, records
    path = os.path.join(out_dir, FILE)
    held = json.load(open(path, encoding="utf-8"))["entries"] if os.path.exists(path) else []
    fold = _fold(records(journal), fold_args(out_dir))
    seen = _sessions(log_dir)
    earn = {i: len(seen.get(i, ())) for i in fold.recs}
    keep = [h for h in held if h["id"] in fold.recs and settled(fold, h["id"])]
    demoted = [h["id"] for h in held if h not in keep]
    rep = {"frozen": bool(freeze), "promoted": [], "left": [], "demoted": demoted, "contradicts": [], "owner_page": []}
    if not freeze:
        budget = values(out_dir)["general_budget"]
        ids = {h["id"] for h in keep}
        cands = sorted((i for i in fold.recs if i not in ids and settled(fold, i) and earn[i] >= MIN_SESSIONS),
                       key=lambda i: (-earn[i], _chars(fold, i), i))
        for i in cands:
            if len(rep["promoted"]) >= PER_STEP:
                break
            clash = sorted(ids & (set(fold.m[i]["differs"]) | {x for x in ids if i in fold.m[x]["differs"]}))
            if clash:
                rep["contradicts"].append([i, clash])
                if "ruling" in {fold.recs[x]["kind"] for x in clash + [i]}:
                    rep["owner_page"].append([i, clash])
                continue
            c = _chars(fold, i)
            if c > budget:
                continue
            out = []
            while sum(h["chars"] for h in keep) + c > budget:
                low = min(keep, key=lambda h: (earn[h["id"]], -h["chars"], h["id"]))
                if earn[low["id"]] >= earn[i]:
                    break
                keep.remove(low)
                out.append(low["id"])
            if sum(h["chars"] for h in keep) + c > budget:
                keep += [h for h in held if h["id"] in out]       # nothing leaves for an entry that does not get in
                continue
            keep.append({"id": i, "chars": c})
            ids.add(i)
            rep["promoted"].append(i)
            rep["left"] += out
    keep = [{"id": h["id"], "chars": h["chars"], "earn": earn[h["id"]]} for h in keep]
    if keep != held or not os.path.exists(path):
        os.makedirs(out_dir, exist_ok=True)
        with open(path + ".tmp", "w", encoding="utf-8") as f:
            f.write(json.dumps({"entries": keep}, sort_keys=True, indent=1) + "\n")
        os.replace(path + ".tmp", path)
    rep["general"] = [h["id"] for h in keep]
    rep["chars"] = sum(h["chars"] for h in keep)
    return rep
