"""Piece 0.2 counts (1), (2), (7), D11's share and each catalog item's p, from per-call records.

`Tally.add(meta, calls)` takes one transcript; `Tally.result()` is plain JSON. Constants below are my choices
where the design is silent (NOTES.md, "Choices").
"""
from collections import defaultdict

SHORT_CALLS = [10, 30, 100]  # a short worker is a helper transcript with at most this many calls; 30 is the headline
HEADLINE_SHORT = 30
LONG_CALLS = 50  # a session "that runs long" has at least this many calls
LAPSE_TTL_S = {"main": 3600, "helper": 300}  # cache lifetime by kind, D10.11 as read there (not exercised)
WAITING_S = 300  # a session that waited has at least one gap above this
FIRST_CALLS = 5  # "first calls" for mistakes per 100 calls
BANDS = [(0, 50_000), (50_000, 100_000), (100_000, 200_000), (200_000, 400_000), (400_000, 10**12)]
CATS = ("catalog", "packet", "again", "dead", "own", "other")


def band(w):
    for lo, hi in BANDS:
        if lo <= w < hi:
            return f"{lo // 1000}K-{hi // 1000}K" if hi < 10**12 else f"{lo // 1000}K+"


def quant(xs, q):
    if not xs:
        return None
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(q * len(xs)))]


def stats(xs):
    return {"n": len(xs), "median": quant(xs, 0.5), "p90": quant(xs, 0.9)} if xs else {"n": 0}


def sgroup(meta):
    return "main" if not meta["helper"] else "helper"


class Tally:
    def __init__(self):
        self.files = self.calls = 0
        self.comp = defaultdict(lambda: {"calls": 0, "window": 0, **{c: 0 for c in CATS}, "dead_share": [],
                                         "neg_other": 0})
        self.ws = defaultdict(lambda: {"ws": [], "share": []})
        self.sessions = []
        self.band = defaultdict(lambda: {"calls": 0, "errs": 0})
        self.first = {"first": [0, 0], "later": [0, 0]}  # [calls, errs]
        self.jobs = defaultdict(lambda: {"calls": 0, "tokens": 0, "short": {s: 0 for s in SHORT_CALLS}})
        self.cat = defaultdict(lambda: {"held": 0, "used": 0, "acts": 0, "calls": 0})

    def add(self, meta, calls):
        if not calls:
            return
        self.files += 1
        self.calls += len(calls)
        g = sgroup(meta)
        n = len(calls)
        # (1) composition
        for grp in ("all", g, "long" if n >= LONG_CALLS else "under50"):
            d = self.comp[grp]
            for c in calls:
                d["calls"] += 1
                d["window"] += c["window"]
                for k in CATS:
                    d[k] += c["comp"][k]
                d["dead_share"].append(c["comp"]["dead"] / c["window"] if c["window"] else 0)
                d["neg_other"] += c["comp"]["other"] < 0
        for c in calls:
            b = self.band[band(c["window"])]
            b["calls"] += 1
            b["errs"] += c["errs"]
            f = self.first["first" if c["n"] <= FIRST_CALLS else "later"]
            f[0] += 1
            f[1] += c["errs"]
            # (2) working set per kind of act
            for a in c["acts"]:
                kind = a["tool"] + (":" + a["cmd_words"][0] if a["tool"] == "Bash" and a["cmd_words"] else "")
                w = self.ws[kind]
                w["ws"].append(a["ws"])
                w["share"].append(a["ws"] / c["window"] if c["window"] else 0)
        # (7) start, growth, price of a start, first-call cache share, lapses
        first = calls[0]
        ttl = LAPSE_TTL_S[g]
        gaps = [c["gap"] for c in calls if c["gap"] is not None]
        mut = next((c for c in calls if c["mut"]), None)
        self.sessions.append({
            "group": g, "kind": meta["kind"], "n": n, "start": first["window"],
            "growth": (calls[-1]["window"] - first["window"]) / (n - 1) if n >= 5 else None,
            "first_cr_share": first["cr"] / first["window"] if first["window"] else None,
            "start_calls": mut["n"] if mut else None,
            "start_tokens": sum(c["tokens"] for c in calls[:mut["n"]]) if mut else None,
            "lapses": sum(1 for x in gaps if x > ttl), "waiting": any(x > WAITING_S for x in gaps),
            "max_gap": max(gaps) if gaps else None})
        # D11
        j = self.jobs[meta["job"]]
        j["calls"] += n
        j["tokens"] += sum(c["tokens"] for c in calls)
        for s in SHORT_CALLS:
            if meta["helper"] and n <= s:
                j["short"][s] += n
        # catalog p
        used = meta["uses"]
        for kind, name, _tok in meta["catalog"]:
            e = self.cat[(g, kind, name)]
            e["held"] += 1
            e["calls"] += n
            if used.get(f"{kind}:{name}"):
                e["used"] += 1
                e["acts"] += used[f"{kind}:{name}"]

    def result(self):
        r = {"files": self.files, "calls": self.calls}
        r["count1_composition"] = {}
        for grp, d in self.comp.items():
            w = d["window"] or 1
            r["count1_composition"][grp] = {
                "calls": d["calls"], "token_share": {k: round(d[k] / w, 4) for k in CATS},
                "dead_share_per_call": stats(d["dead_share"]), "calls_with_negative_other": d["neg_other"]}
        r["count2_working_set"] = {k: {"acts": len(v["ws"]), "ws_tokens": stats(v["ws"]), "ws_share_of_window": stats(v["share"]),
                                       "share_ge_half_window": sum(1 for x in v["share"] if x >= 0.5) / len(v["share"])}
                                   for k, v in sorted(self.ws.items(), key=lambda kv: -len(kv[1]["ws"]))}
        by = defaultdict(list)
        for s in self.sessions:
            by[s["kind"]].append(s)
        r["count7_first_design"] = {}
        for kind, ss in sorted(by.items()):
            nc = sum(s["n"] for s in ss)
            ttl = LAPSE_TTL_S["main" if kind == "main" else "helper"]
            wait = [s for s in ss if s["waiting"]]
            r["count7_first_design"][kind] = {
                "sessions": len(ss), "calls": nc, "start_window": stats([s["start"] for s in ss]),
                "growth_per_call": stats([s["growth"] for s in ss if s["growth"] is not None]),
                "calls_to_first_state_change": stats([s["start_calls"] for s in ss if s["start_calls"]]),
                "price_of_start_tokens": stats([s["start_tokens"] for s in ss if s["start_tokens"]]),
                "sessions_with_no_state_change": sum(1 for s in ss if s["start_calls"] is None),
                "first_call_cache_read_share": stats([s["first_cr_share"] for s in ss if s["first_cr_share"] is not None]),
                "lapse_ttl_s": ttl, "waiting_sessions": len(wait),
                "lapses_per_waiting_session": (sum(s["lapses"] for s in wait) / len(wait)) if wait else None,
                "lapses_per_call": sum(s["lapses"] for s in ss) / nc if nc else None}
        r["count7_mistakes_per_100_calls"] = {
            "first_calls": 100 * self.first["first"][1] / self.first["first"][0] if self.first["first"][0] else None,
            "later_calls": 100 * self.first["later"][1] / self.first["later"][0] if self.first["later"][0] else None,
            "by_window_band": {b: {"calls": v["calls"], "per_100": 100 * v["errs"] / v["calls"]}
                               for b, v in sorted(self.band.items(), key=lambda kv: int(kv[0].split("K")[0])) if v["calls"]}}
        tot = sum(j["calls"] for j in self.jobs.values()) or 1
        totk = sum(j["tokens"] for j in self.jobs.values()) or 1
        d11 = {}
        for s in SHORT_CALLS:
            shorts = sum(j["short"][s] for j in self.jobs.values())
            per_job = [1 - j["short"][s] / j["calls"] for j in self.jobs.values() if j["calls"]]
            d11[f"short_worker_le_{s}_calls"] = {"share_of_calls_by_others": 1 - shorts / tot,
                                                 "per_job": stats(per_job)}
        r["d11_share"] = {"jobs": len(self.jobs), "headline_short_worker_calls": HEADLINE_SHORT, **d11}
        r["catalog_p"] = [{"group": g, "kind": k, "item": n, "sessions_holding": v["held"], "sessions_using": v["used"],
                           "p_session": v["used"] / v["held"], "p_call": v["acts"] / v["calls"] if v["calls"] else 0}
                          for (g, k, n), v in sorted(self.cat.items())]
        return r
