"""Count (6): tokens under D8's routing test against tokens under a fixed line (second design, section 6 step 0 (6); D8
points 1, 3 and 6). A replay of recorded sessions: nothing is run, no model is called.

Per transcript file (one window):
  Unit of work. A unit is a run of calls at one place; a call's place is the folder of its first act's path; a call
  with no path stays in the unit. A boundary is a call whose place differs from the unit's (`place_of`). A boundary is
  where D8's test is asked and where the line's replacement may happen (the first design hands over at a quiet point).
  Items. A result is an item (tokens = result_tok), in the window from the call after the one that made it; a call
  refers to an item when one of its acts shares a key with it (the reader's rule, 0.2 point 2).
  At boundary i, with the effective window W (the recorded window of call i less what earlier replacements removed):
    S  tokens of held items made before i that a call of the unit (i up to its end) refers to (the part of the unit's
       working set the window holds; read from the recording: an oracle, the same for every policy)
    D  W - catalog - packet - S   (dead weight for this unit; never below 0)
    m  calls of the unit (oracle), and `_est` variants: the mean length of the session's earlier units
    r  tokens of the session's first call (the packet and the first call: D8 point 1)
  Replacing: the window falls to catalog + packet + S; every held item not in S is dropped; an item dropped and later
  referred to again is read again (its tokens come back into the window). A replacement is charged r + S more (D8's own
  price of going fresh), so a replacement is not free. An epoch (a recorded fall of the window under half) resets it.

Policies, all asked only at boundaries (so the same moments):
  stay          never replace (the recording; the baseline)
  line          replace when W >= W*, the first design's line per kind: W* = F + sqrt(2 R g), F the median window of a
                first call, R the median price of a start (tokens to and including the first state-changing call), g the
                median growth per call, per kind (main / helper), from the same records
  test          counted: stay if D*m < r + S
  test_est      the same with m estimated
  test_meter    on the meter: stay if 0.01*D*m + p*W*m < r + S, p the kind's chance of a lapse per call (D8 point 1, as written)
  test_meter10  the same with 0.1 in place of 0.01 (the cache-read share of the price below; see NOTES-0.3b)

Two costs per call (effective window w, output o): counted = w + o; meter = 0.1*cached + 1.25*(w - cached) + 5*o with
cached = min(w, previous window + previous output) unless the call follows a lapse (gap above the cache lifetime), a
replacement or an epoch start (then 0). The prices are public ratios (cache read 0.1, cache write 1.25, output 5, per
input token); the real usage's meter on the recording is reported beside the model's, as a check.

Not covered: the real cost of a successor that must re-learn what a window held (the oracle S stands for it, equally for
every policy); parked windows (D8 point 4); the router choosing among several existing windows; sessions' other window
parts ("other" is not split by 0.2) are treated as dead weight at a replacement.
"""
from __future__ import annotations

import json
import math
import os
import statistics
from collections import Counter, defaultdict

READ_W, WRITE_W, OUT_W = 0.1, 1.25, 5.0   # price ratios per input token; one place
DESIGN_READ_W = 0.01                       # D8 point 1 as written
LIFETIME = {"main": 3600, "helper": 300}   # seconds a cache lives (0.2 point 8)
POLICIES = ("stay", "line", "test", "test_est", "test_meter", "test_meter10")


def place_of(call):
    for a in call["acts"]:
        if a.get("path"):
            return os.path.dirname(a["path"])
    return None


def iter_files(calls_path, keep=None):
    """Records grouped by transcript file; a file is contiguous in calls.jsonl (it raises when one is not). `keep`: a
    test on a record (the smoke run reads a few jobs only)."""
    seen, cur, rows = set(), None, []
    with open(calls_path) as f:
        for line in f:
            r = json.loads(line)
            if keep and not keep(r):
                continue
            if r["file"] != cur:
                if rows:
                    yield cur, rows
                if r["file"] in seen:
                    raise ValueError("a transcript file is not contiguous in calls.jsonl")
                seen.add(r["file"])
                cur, rows = r["file"], []
            rows.append(r)
    if rows:
        yield cur, rows


def kind_of(rows):
    return "main" if rows[0].get("agent") is None else "helper"


def start_facts(rows):
    """(F, R, g) of one session by 0.2's definitions; R and g are None when they cannot be had."""
    F = rows[0]["window"]
    R = None
    cum = 0
    for r in rows:
        cum += r["tokens"]
        if r["mut"]:
            R = cum
            break
    g = (rows[-1]["window"] - F) / (len(rows) - 1) if len(rows) >= 5 else None
    return F, R, g


def constants(calls_path):
    """Per kind: W*, the chance of a lapse per call, and the sample sizes."""
    F, R, g = defaultdict(list), defaultdict(list), defaultdict(list)
    lapses, calls = Counter(), Counter()
    for _, rows in iter_files(calls_path):
        k = kind_of(rows)
        f, r, gr = start_facts(rows)
        F[k].append(f)
        if r is not None:
            R[k].append(r)
        if gr is not None:
            g[k].append(gr)
        for x in rows:
            if x["gap"] is not None:
                calls[k] += 1
                lapses[k] += x["gap"] > LIFETIME[k]
    out = {}
    for k in F:
        f, r, gr = (statistics.median(v[k]) if v[k] else None for v in (F, R, g))
        wstar = f + math.sqrt(2 * r * max(gr, 0)) if r is not None and gr is not None else None
        out[k] = {"F": f, "R": r, "g": gr, "Wstar": wstar, "p_lapse": lapses[k] / calls[k] if calls[k] else 0.0,
                  "sessions": len(F[k]), "with_R": len(R[k]), "with_g": len(g[k])}
    return out


def units_of(rows):
    """[(start, end)) index ranges; the first starts at 0."""
    starts, cur = [0], place_of(rows[0])
    for j in range(1, len(rows)):
        p = place_of(rows[j])
        if p is not None and p != cur:
            if cur is None:
                cur = p
            else:
                starts.append(j)
                cur = p
        elif p is not None and cur is None:
            cur = p
    return [(s, e) for s, e in zip(starts, starts[1:] + [len(rows)])]


def items_and_refs(rows):
    """items[k] = [(id, tokens)] made by call k; refs[j] = ids of earlier items that call j's acts refer to."""
    by_key = defaultdict(list)       # key -> [(id, k)]
    items, refs, tok = [], [], {}
    for j, r in enumerate(rows):
        got = set()
        for a in r["acts"]:
            for key in a.get("keys") or ():
                for iid, k in by_key.get(key, ()):
                    if k < j:
                        got.add(iid)
        refs.append(sorted(got))
        mine = []
        for ai, a in enumerate(r["acts"]):
            t = a.get("result_tok") or 0
            if t > 0:
                iid = (j, ai)
                tok[iid] = t
                mine.append(iid)
                for key in a.get("keys") or ():
                    by_key[key].append((iid, j))
        items.append(mine)
    return items, refs, tok


def simulate(rows, decide, consts, kind):
    """One policy over one file: counted and meter tokens, replacements, boundaries."""
    items, refs, tok = items_and_refs(rows)
    units = units_of(rows)
    start_of = {s: (s, e) for s, e in units}
    cat, pack = rows[0]["comp"]["catalog"], rows[0]["comp"]["packet"]
    r_start = rows[0]["tokens"]
    removed, dropped, epoch = 0, set(), 0
    counted = meter = 0.0
    n_fresh = n_bound = reread = 0
    prev_eff = prev_out = 0
    for j, c in enumerate(rows):
        w = c["window"]
        reset = j > 0 and w < 0.5 * rows[j - 1]["window"]
        if reset:
            removed, dropped, epoch = 0, set(), j
        replaced = False
        if j > 0 and j in start_of:
            s, e = start_of[j]
            n_bound += 1
            need = {i for jj in range(s, e) for i in refs[jj] if epoch <= i[0] < j and i not in dropped}
            S = sum(tok[i] for i in need)
            We = max(0, w - removed)
            D = max(0, We - cat - pack - S)
            prior = [u for u in units if u[1] <= s]
            m_est = max(1, round(sum(b - a for a, b in prior) / len(prior))) if prior else 1
            ctx = {"W": We, "D": D, "S": S, "m": e - s, "m_est": m_est, "r": r_start, "kind": kind, **consts}
            if decide(ctx):
                replaced = True
                n_fresh += 1
                removed += D
                held = {i for k in range(epoch, j) for i in items[k]} - dropped
                dropped |= held - need
                counted += r_start + S
                meter += WRITE_W * (r_start + S)
        for i in refs[j]:
            if i in dropped:
                dropped.discard(i)
                removed = max(0, removed - tok[i])
                reread += tok[i]
        eff = max(0, w - removed)
        lapse = c["gap"] is not None and c["gap"] > LIFETIME[kind]
        cached = 0 if (j == 0 or replaced or lapse or reset) else min(eff, prev_eff + prev_out)
        counted += eff + c["out"]
        meter += READ_W * cached + WRITE_W * (eff - cached) + OUT_W * c["out"]
        prev_eff, prev_out = eff, c["out"]
    return {"counted": counted, "meter": meter, "fresh": n_fresh, "boundaries": n_bound, "reread": reread}


def policies(kind_consts):
    p = kind_consts["p_lapse"]
    wstar = kind_consts["Wstar"]
    return {
        "stay": lambda x: False,
        "line": lambda x: wstar is not None and x["W"] >= wstar,
        "test": lambda x: not (x["D"] * x["m"] < x["r"] + x["S"]),
        "test_est": lambda x: not (x["D"] * x["m_est"] < x["r"] + x["S"]),
        "test_meter": lambda x: not (DESIGN_READ_W * x["D"] * x["m"] + p * x["W"] * x["m"] < x["r"] + x["S"]),
        "test_meter10": lambda x: not (READ_W * x["D"] * x["m"] + p * x["W"] * x["m"] < x["r"] + x["S"]),
    }


def real_meter(rows):
    return sum(READ_W * r["cr"] + WRITE_W * r["cc"] + r["in"] + OUT_W * r["out"] for r in rows)


def count_routing(calls_path, min_calls=2, keep=None) -> dict:
    consts = constants(calls_path)
    tot = defaultdict(Counter)       # kind -> policy -> sums
    paired = defaultdict(Counter)    # kind -> comparison -> files
    files = Counter()
    for _, rows in iter_files(calls_path, keep):
        if len(rows) < min_calls:
            continue
        rows.sort(key=lambda r: r["n"])
        k = kind_of(rows)
        files[k] += 1
        res = {}
        for name, dec in policies(consts[k]).items():
            res[name] = simulate(rows, dec, consts[k], k)
            for f, v in res[name].items():
                tot[k][f"{name}.{f}"] += v
        tot[k]["real.counted"] += sum(r["tokens"] for r in rows)
        tot[k]["real.meter"] += real_meter(rows)
        for a, b in (("test", "line"), ("test_est", "line"), ("test_meter", "line"), ("test_meter10", "line"),
                     ("test", "stay"), ("line", "stay")):
            for cost in ("counted", "meter"):
                x, y = res[a][cost], res[b][cost]
                paired[k][f"{a}<{b}.{cost}" if x < y else (f"{a}={b}.{cost}" if x == y else f"{a}>{b}.{cost}")] += 1
    return {"constants": consts, "files": dict(files),
            "totals": {k: dict(v) for k, v in tot.items()}, "paired_files": {k: dict(v) for k, v in paired.items()}}
