"""usage: report.py -> prints the per-session tables of RUN-2.5.md (ids, counts, times, exit codes, check names only)."""
import collections, json, os, re, statistics, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

def jl(p):
    try: return [json.loads(l) for l in open(p) if l.strip()]
    except OSError: return []

def pct(v, q):
    v = sorted(v); return v[min(len(v) - 1, int(round(q * (len(v) - 1))))] if v else None

def stats(run, rec):
    D = ROOT + "/" + run; LOG = D + "/hook/log"; sid = rec["sid"]
    rs = jl("%s/%s.jsonl" % (LOG, sid))
    ms = [r.get("ms") or 0 for r in rs]
    ref = collections.Counter(r["refused"] for r in rs if r.get("refused"))
    start = [(r["event"], len(r.get("entries") or []), r.get("chars")) for r in rs[:4] if r["event"] in ("SessionStart", "UserPromptSubmit")]
    ho = next((r for r in rs if r.get("chars") and r.get("entries")), None)
    fl = [f for f in jl(LOG + "/filings.jsonl") if f.get("session") == sid]
    pl = [p for p in jl(LOG + "/places.jsonl") if p.get("session") == sid]
    ld = {l["commit"]: l for l in jl(LOG + "/landing.jsonl")}
    landing = []
    for p in pl:
        l = ld.get(p["commit"])
        if l:
            t = (dt.datetime.fromisoformat(l["t"].replace("Z", "+00:00")) - dt.datetime.fromisoformat(p["t"].replace("Z", "+00:00"))).total_seconds()
            r = l.get("report", {}); landing.append("%s %ds ok=%s passed=%s witnessed=%d" % (p["place"], t, r.get("ok"), r.get("passed"), len(r.get("witnessed", []))))
    return dict(events=len(rs), text=sum(1 for r in rs if r.get("chars")), errors=sum(1 for r in rs if r.get("error")),
                late=sum(1 for r in rs if r.get("late")), refusals=dict(ref),
                ms=(statistics.median(ms) if ms else None, pct(ms, .9), max(ms) if ms else None),
                filings=dict(collections.Counter(f["outcome"] for f in fl)), start=start,
                handover=(len(ho["entries"]), ho["chars"], ho["event"]) if ho else None, landing=landing, places=[p["place"] for p in pl])

def done_parse(p):
    try: t = open(p).read()
    except OSError: return {}
    return dict(failed=[l[5:].split(" (")[0] for l in t.splitlines() if l.startswith("FAIL")],
                against=[l.split()[1] for l in t.splitlines() if l.startswith("AGAINST") and "[end test]" not in l],
                end=[("AGAINST " if l.startswith("AGAINST") else "ok ") + l.split()[1 if l.startswith("AGAINST") else 1] for l in t.splitlines() if "[end test]" in l],
                kept=next((l for l in t.splitlines() if l.startswith("places kept")), ""), pcs=next((l for l in t.splitlines() if l.startswith("place commits")), ""))

out = []
for run in ("T1", "L1", "L2", "T2"):
    for n in (1, 2, 3):
        p = "%s/%s/s%d/record.json" % (ROOT, run, n)
        if not os.path.exists(p): out.append("### %s s%d: not recorded" % (run, n)); continue
        r = read_json(p); s = stats(run, r); d = done_parse("%s/%s/s%d/done.txt" % (ROOT, run, n))
        out.append("### %s s%d (%s arm, step %s, session %d of 3)\n" % (run, n, r["arm"], STEPS_ := {1: "4a", 2: "4b", 3: "4c"}[n], n))
        out.append("- session id `%s`; start %s, end %s; exit %s (%s); model calls %d; summed tokens %d" % (r["sid"], r["started"], r["ended"], r["exit"], r["outcome"], r["calls"], r["tokens"]))
        out.append("- places asked: %s; place commits found: %s; place tests: %s" % (",".join(r["places"]), json.dumps(r["place_commits"]),
                   {k: v["ok"] for k, v in r["tests"].items()}))
        out.append("- done check exit %s; failed items: %s; AGAINST (session diff): %s; end tests: %s; %s; %s" % (r["done_exit"], d.get("failed"), d.get("against"), d.get("end"), d.get("kept"), d.get("pcs")))
        out.append("- hook: events %d, with delivered text %d, errors %d, late %d, refusals %s; ms median/p90/max %s; filings %s; hand-over (ids, chars, event) %s; start events %s; landing %s" % (
            s["events"], s["text"], s["errors"], s["late"], s["refusals"] or "none", s["ms"], s["filings"] or "none", s["handover"], s["start"], s["landing"] or "n/a"))
        out.append("- permission denials %d %s; landing wait %s; clone tip `%s`\n" % (len(r["denials"]), dict(collections.Counter(r["denials"])), r["landing_wait"], r["tip"][:12]))
print("\n".join(out))
