"""usage: report.py [run ...] -> per-run, per-window lines for RUN-3a.4.md (ids, counts, times, exit codes, check names only)."""
import collections, json, os, statistics, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

def jl(p):
    try: return [json.loads(l) for l in open(p) if l.strip()]
    except OSError: return []

def pct(v, q):
    v = sorted(v); return v[min(len(v) - 1, int(round(q * (len(v) - 1))))] if v else None

def tsec(a, b):
    f = lambda s: dt.datetime.fromisoformat(s.replace("Z", "+00:00"))
    return round((f(b) - f(a)).total_seconds(), 1)

runs = sys.argv[1:] or sorted(x for x in os.listdir(ROOT) if re.fullmatch(r"[AB]-[SCW][12]", x))
for run in runs:
    D = ROOT + "/" + run; LOG = D + "/hook/log"
    fin = read_json(D + "/final.json") if os.path.exists(D + "/final.json") else {}
    print("### %s  stop=%s tokens=%s windows=%s" % (run, fin.get("stop"), fin.get("tokens"), fin.get("windows")))
    wins = [read_json(D + "/" + x + "/record.json") for x in sorted(os.listdir(D)) if re.fullmatch(r"w\d+", x) and os.path.exists(D + "/" + x + "/record.json")]
    sids = {w["sid"] for w in wins}
    for w in wins:
        u = w["usage"]; rs = jl("%s/%s.jsonl" % (LOG, w["sid"])); ms = [r.get("ms") or 0 for r in rs]
        ref = collections.Counter(r["refused"] for r in rs if r.get("refused"))
        print("- w%d sid %s %s..%s exit %s (%s) calls %d in/cw/cr/out %d/%d/%d/%d total %d first-window %s compactions %d done_exit %s"
              % (w["n"], w["sid"], w["started"], w["ended"], w["exit"], w["outcome"], u["calls"], u["input"], u["cache_write"], u["cache_read"],
                 u["output"], u["total"], w.get("first_window"), w["compactions"], w["done_exit"]))
        print("  hook: events %d errors %d late %d refusals %s ms p50/p90 %s/%s; places %s tests %s"
              % (len(rs), w["errors"], w["late"], dict(ref) or "none", statistics.median(ms) if ms else None, pct(ms, .9),
                 sorted(w["place_commits"]), {k: v["ok"] for k, v in w["tests"].items()}))
    ln = [r for r in jl(LOG + "/line.jsonl") if r.get("session") in sids]
    if ln:
        print("- line: %d records, past-line acts %d allowed / %d refused" % (len(ln), sum(1 for r in ln if r.get("allowed")), sum(1 for r in ln if not r.get("allowed"))))
    fl = [f for f in jl(LOG + "/filings.jsonl") if f.get("session") in sids]
    ld = {l["commit"]: l for l in jl(LOG + "/landing.jsonl")}
    pl = [p for p in jl(LOG + "/places.jsonl") if p.get("session") in sids]
    print("- filings %s; landings %s" % (dict(collections.Counter(f.get("outcome") for f in fl)),
          ["%s %ss" % (p["place"], tsec(p["t"], ld[p["commit"]]["t"])) for p in pl if p["commit"] in ld]))
