import json, sqlite3
from maps import span_ids
m = dict(span_ids(sqlite3.connect("file:/map/he/8e52a5217af6d74ded43226a354fac1eee1585a6.sqlite?mode=ro", uri=True)).values())
rows = [e for e in map(json.loads, open("/t/store.jsonl"))]
n = sum(1 for e in rows for t in e["trace"] if t["span"])
bad = [(e["id"], t["span"]) for e in rows for t in e["trace"] if t["span"] and m.get(t["span"]) != t["hash"]]
print("span traces", n, "bad", len(bad)); print(bad)
