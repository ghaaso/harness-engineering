"""Set points held by their own errors (piece 3a.2, unit ct-setpoints; D10, S9; NOTES-3a.2.md).

    rep = step(journal, out_dir, log_dir, freeze=False)     # between jobs, never inside one
    fold_args(out_dir)                                       # what the journal's fold takes (witnesses, contest_at)
    config_keys(out_dir)                                     # what the hook's config takes (budget_chars, handover_chars)

Each set point is tied to a priced pair of opposite errors (D10 point 1): what it costs set too low, what it costs set
too high, counted by programs from the journal and the hook's logs (point 3), in one unit per pair. A step moves it by
at most its bound toward the side whose errors cost more, and not at all inside the dead band (point 4). A set point
whose pair is not counted here keeps its start value. With freeze on (S9: a comparison freezes them for its own
duration) a step reads nothing and writes nothing. The same journal, logs and file give the same step.
`python -m store.setpoints --config <hook config> [--apply]` steps between jobs; --apply writes config_keys into it.
"""
from __future__ import annotations

import argparse
import json
import os
import sys

from lookup import ENTRY_KINDS, RARITY, SCORE_FLOOR

FILE = "setpoints.json"
DEAD_BAND = 0.25     # no move while the two costs are within a quarter of the larger (D10 point 4's dead band)

# name -> start (VERDICT-2.7 section 4, VERDICT-0.6/1.8 for the lookup's), bound per step, limits, the pair's unit
TABLE = {
    "budget_chars": dict(start=9_000, bound=900, lo=2_000, hi=9_000, unit="items at the margin",
                         low="items left out or overflowed by the budget (misses)",
                         high="items packed in the last bound's characters (size never used if a step down removed it)"),
    "witnesses": dict(start=1, bound=1, lo=1, hi=3, unit="deliveries",
                      low="deliveries as binding of entries later marked against by a check or a correction",
                      high="deliveries as a hint of entries a check or use witnessed and nothing marked against"),
    "contest_at": dict(start=1, bound=1, lo=1, hi=3, unit="deliveries",
                       low="deliveries labelled contested of entries a check or use later witnessed",
                       high="deliveries as binding of entries with marks against below the set point"),
    "rarity": dict(start=RARITY, why="its pair (entries answering acts they do not bear on; entries not found) needs the "
                                     "used rule over transcripts: not in the journal or the hook's logs"),
    "score_floor": dict(start=SCORE_FLOOR, why="unset (VERDICT-0.6); its pair needs the used rule over transcripts"),
    "read_cut_min_lines": dict(start=200, why="the gate (D6): its pair (tokens never referred to; a second read) needs "
                                              "transcripts"),
    "read_cut_max_share": dict(start=0.5, why="the gate (D6), as above"),
    "general_budget": dict(start=2_000, why="the general tier's budget (D9 point 4): T1 is not built, nothing loads it, "
                                            "so neither mistakes in first calls nor its size per call is counted"),
    "cold_after": dict(start=6, why="not in D10's table; its pair (entries not found; longer lists) is not counted"),
    "view_budget": dict(start=16, why="upkeep's budget per run (D9 point 2); no error pair, a bound on idle work"),
}


def _path(out_dir):
    return os.path.join(out_dir, FILE)


def values(out_dir) -> dict:
    """The current values: the file's, else the start values."""
    v = {k: d["start"] for k, d in TABLE.items()}
    p = _path(out_dir) if out_dir else None
    if p and os.path.exists(p):
        with open(p, encoding="utf-8") as f:
            v.update(json.load(f)["values"])
    return v


def fold_args(out_dir) -> dict:
    """Fold(**fold_args(dir)): the store's set points (a ruling stays owner-only)."""
    v = values(out_dir)
    w = {k: v["witnesses"] for k in ENTRY_KINDS}
    w["ruling"] = None
    return {"witnesses": w, "contest_at": v["contest_at"]}


def config_keys(out_dir) -> dict:
    v = values(out_dir)
    return {"budget_chars": v["budget_chars"], "handover_chars": v["budget_chars"]}


# ---------------------------------------------------------------- the counted errors

def measure(fold, outcomes, v) -> dict:
    """name -> (cost set too low, cost set too high), for the pairs counted here."""
    progs = {i for i, m in fold.m.items() if any(by in ("check", "use") for by, _ in m["witnesses"])}
    wrong = {i for i, m in fold.m.items() if any(by in ("check", "correction") for by, _, _ in m["against"])}
    right = progs - wrong          # witnessed by a check or use and never marked against by one
    left = margin = bind_wrong = hint_right = cont_right = bind_marked = 0
    for o in outcomes:
        pos = 0
        for it in o.get("offered") or ():
            form, i, labels = it.get("form"), it.get("id"), it.get("labels") or []
            if form in ("left", "overflow"):
                left += 1
            if form in ("whole", "headline"):
                pos += it.get("chars") or 0
                margin += pos > v["budget_chars"] - TABLE["budget_chars"]["bound"]
            if form == "whole" and i in wrong:
                bind_wrong += 1
            if "hint" in labels and i in right:
                hint_right += 1
            if "contested" in labels and i in wrong and i in progs:
                cont_right += 1
            if form == "whole" and i in fold.m and 0 < len(fold.m[i]["against"]) < v["contest_at"]:
                bind_marked += 1
    return {"budget_chars": (left, margin), "witnesses": (bind_wrong, hint_right), "contest_at": (cont_right, bind_marked)}


def move(name, value, low, high) -> tuple:
    """(new value, why). Toward the side whose errors cost more, by at most the bound, inside the limits."""
    d = TABLE[name]
    if low == high == 0:
        return value, "no error counted on either side"
    if abs(low - high) <= DEAD_BAND * max(low, high):
        return value, "inside the dead band"
    new = value + d["bound"] if low > high else value - d["bound"]
    new = min(d["hi"], max(d["lo"], new))
    return new, ("at its limit" if new == value else ("up: set too low costs more" if low > high else
                                                       "down: set too high costs more"))


def step(journal, out_dir, log_dir, *, freeze=False) -> dict:
    """One step between jobs. Frozen: nothing read, nothing written, nothing moved."""
    v = values(out_dir)
    if freeze:
        return {"frozen": True, "values": v, "moves": {}}
    from .upkeep import _fold, _lines, records
    recs = records(journal)
    fold = _fold(recs, fold_args(out_dir))
    outcomes = _lines(os.path.join(log_dir, "outcome.jsonl")) if log_dir else []
    errs = measure(fold, outcomes, v)
    rows, new = {}, dict(v)
    for name, d in TABLE.items():
        if name in errs:
            low, high = errs[name]
            new[name], why = move(name, v[name], low, high)
            rows[name] = {"from": v[name], "to": new[name], "low": low, "high": high, "unit": d["unit"], "why": why}
        else:
            rows[name] = {"from": v[name], "to": v[name], "why": "start value only: " + d["why"]}
    os.makedirs(out_dir, exist_ok=True)
    old = {}
    if os.path.exists(_path(out_dir)):
        with open(_path(out_dir), encoding="utf-8") as f:
            old = json.load(f)
    hist = old.get("steps", []) + [{"journal_n": len(recs), "outcomes": len(outcomes),
                                    "moves": {k: [r["from"], r["to"]] for k, r in rows.items() if r["from"] != r["to"]}}]
    tmp = _path(out_dir) + ".tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        f.write(json.dumps({"values": new, "steps": hist}, sort_keys=True, indent=1) + "\n")
    os.replace(tmp, _path(out_dir))
    return {"frozen": False, "values": new, "moves": {k: r for k, r in rows.items() if r["from"] != r["to"]},
            "rows": rows}


def main(argv=None):
    ap = argparse.ArgumentParser(prog="python -m store.setpoints")
    ap.add_argument("--config", required=True, help="the hook's config (store, log_dir, freeze)")
    ap.add_argument("--apply", action="store_true", help="write budget_chars and handover_chars into the config")
    a = ap.parse_args(argv)
    from .journal import JournalStore
    from .upkeep import out_dir_of
    with open(a.config, encoding="utf-8") as f:
        cfg = json.load(f)
    out = out_dir_of(cfg["store"])
    rep = step(JournalStore.load(cfg["store"]), out, cfg.get("log_dir"), freeze=bool(cfg.get("freeze")))
    if a.apply and not rep["frozen"]:
        cfg.update(config_keys(out))
        with open(a.config + ".tmp", "w", encoding="utf-8") as f:
            json.dump(cfg, f, indent=1)
        os.replace(a.config + ".tmp", a.config)
    print(json.dumps(rep, default=str))


if __name__ == "__main__":
    sys.exit(main())
