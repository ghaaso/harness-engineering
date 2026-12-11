"""Host side of the bridge timing (brief 1.2b): replays rebuilt trial events a..b-1 through `sh <bridge>` against the
daemon named in argv, in order, wall time per call measured here. Before each event it writes the daemon's config (the
event's run root; the side's own log folder), which the hook reads at every call. Standard library only; runs no project
code. Appends {i, run, kind, wall_ms, reply_chars, decision} to bench/<side>.jsonl; prints indices and times only."""
import json, os, subprocess, sys, time

H = "/Users/eash/ctree-build/hook-1.2b"
side, daemon, bridge, a, b = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5])
evs = [json.loads(l) for l in open(f"{H}/events.jsonl")]
env = dict(os.environ, CTREE_HOOK_DAEMON=daemon)
with open(f"{H}/bench/{side}.jsonl", "a") as f:
    for i in range(a, b):
        e = evs[i]
        cfg = {"root": f"/Users/eash/ctree-build/trial-runs/{e['run']}/kit",
               "map": "/Users/eash/ctree-build/trial-runs/map/754be139db3b090d490a18f7136eb29bac5b78e6.sqlite",
               "store": "/Users/eash/ctree-build/trial/store.jsonl",
               "checks": "/Users/eash/ctree-build/trial-runs/checks.jsonl", "log_dir": f"{H}/bench/log-{side}"}
        with open(f"{H}/bench/cfg/config.json", "w") as c:
            json.dump(cfg, c)
        t = time.perf_counter()
        p = subprocess.run(["sh", bridge], input=json.dumps(e["ev"]).encode(), capture_output=True, env=env)
        ms = 1000 * (time.perf_counter() - t)
        out = json.loads(p.stdout) if p.stdout.strip() else {}
        hs = out.get("hookSpecificOutput") or {}
        rec = {"i": i, "run": e["run"], "kind": e["kind"], "wall_ms": round(ms, 1),
               "reply_chars": len(hs.get("additionalContext") or hs.get("permissionDecisionReason") or ""),
               "decision": hs.get("permissionDecision"), "exit": p.returncode}
        f.write(json.dumps(rec) + "\n")
        f.flush()
        print(i, e["kind"], round(ms), flush=True)
