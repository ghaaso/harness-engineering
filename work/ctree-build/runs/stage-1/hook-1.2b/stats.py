"""Per event kind: median, p90 (nearest rank) and max of the bridge wall times (before, after) and of the hook's own
ms (trial log, before-replay log, after log); and the after log's errors, late replies, deliveries and largest text."""
import glob, json, math, statistics
H = "/Users/eash/ctree-build/hook-1.2b"
evs = [json.loads(l) for l in open(f"{H}/events.jsonl")]
kind = [e["kind"] for e in evs]

def logrecs(side):
    return [json.loads(l) for f in sorted(glob.glob(f"{H}/bench/log-{side}/*.jsonl")) if "outcome" not in f for l in open(f)]

def key(e):
    return (e["ev"]["session_id"], e["ev"].get("tool_use_id"), e["ev"]["hook_event_name"])

def by_event(recs):
    m = {(r["session"], r.get("tool_use_id"), r["event"]): r for r in recs}
    return {i: m.get(key(e)) for i, e in enumerate(evs)}

def fig(xs):
    xs = sorted(xs)
    if not xs:
        return "-"
    p90 = xs[math.ceil(0.9 * len(xs)) - 1]
    f = lambda v: f"{v/1000:.2f}"
    return f"{f(statistics.median(xs))} ({f(p90)}, {f(xs[-1])}) n={len(xs)}"

wall = {s: {r["i"]: r["wall_ms"] for r in map(json.loads, open(f"{H}/bench/{s}.jsonl"))} for s in ("before", "after")}
inb, ina = by_event(logrecs("before")), by_event(logrecs("after"))
rows = [("trial log, inside the hook", {i: e["ms_trial"] for i, e in enumerate(evs)}),
        ("before, bridge wall (completed)", {i: v for i, v in wall["before"].items() if inb[i]}),
        ("before, bridge wall (all; 6 killed = lower bound)", wall["before"]),
        ("after, bridge wall", wall["after"]),
        ("after, inside the hook", {i: r["ms"] for i, r in ina.items() if r})]
for name, d in rows:
    print(name)
    for k in ("prompt", "command", "read", "write", "all"):
        print(f"   {k:8s}", fig([v for i, v in d.items() if k == "all" or kind[i] == k]))
ra = [r for r in ina.values() if r]
print("after log records", len(ra), "errors", sum(1 for r in ra if r.get("error")), "late", sum(1 for r in ra if r.get("late")),
      "with delivery", sum(1 for r in ra if r.get("delivered")), "max chars", max(r.get("chars") or 0 for r in ra),
      "entries+spans delivered", sum(len(r.get("entries") or []) + len(r.get("spans") or []) for r in ra),
      "refused", sum(1 for r in ra if r.get("refused")), "cut", sum(1 for r in ra if r.get("cut")),
      "over_budget", sum(1 for r in ra if r.get("over_budget")))
rb = [r for r in inb.values() if r]
print("before log records", len(rb), "errors", sum(1 for r in rb if r.get("error")), "with delivery",
      sum(1 for r in rb if r.get("delivered") and not r.get("error")))
print("after replies with text", sum(1 for r in map(json.loads, open(f"{H}/bench/after.jsonl")) if r["reply_chars"]),
      "before", sum(1 for r in map(json.loads, open(f"{H}/bench/before.jsonl")) if r["reply_chars"]))
