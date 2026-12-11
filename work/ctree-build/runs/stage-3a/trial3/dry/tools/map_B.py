"""3a.3 dry tool (not project code): build the map of the mistune clone at the base with the build's maps code, report
its size, and print the span ids and hashes of the files the probes rest on. Run in ctree-counts:1, network off."""
import json, sqlite3, subprocess, sys, time
from maps import map_at, span_ids
clone, base = sys.argv[1], sys.argv[2]
t = time.time(); p = map_at(clone, base); took = time.time() - t
con = sqlite3.connect(p)
tables = [r[0] for r in con.execute("select name from sqlite_master where type='table'")]
print(json.dumps({"map": p, "seconds": round(took, 1), "tables": {n: con.execute(f"select count(*) from [{n}]").fetchone()[0] for n in tables}}))
ids = span_ids(con)
for want in sys.argv[3:]:
    for k, v in ids.items():
        sid, h = v
        if sid.startswith(want + "#"):
            print(json.dumps({"path": want, "span": sid, "hash": h}))
    blob = subprocess.run(["git", "-C", clone, "rev-parse", f"{base}:{want}"], capture_output=True, text=True).stdout.strip()
    print(json.dumps({"path": want, "span": None, "hash": blob}))
