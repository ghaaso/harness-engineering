"""The FTS5 part of channel L for one event's text: match only, then with bm25, three times on one kept connection.
Prints counts and times only."""
import datetime as dt, json, sqlite3, sys, time
import lookup.steps as S
from hook.act import act_of
from lookup.scrub import Scrubber
from filefind.stores.words import query_terms

M = "/Users/eash/ctree-build/trial-runs/map/754be139db3b090d490a18f7136eb29bac5b78e6.sqlite"
evs = [json.loads(l) for l in open("/Users/eash/ctree-build/hook-1.2b/events.jsonl")]
e = evs[int(sys.argv[1])]
root = f"/Users/eash/ctree-build/trial-runs/{e['run']}/kit"
act = act_of(e["ev"], root, dt.datetime.fromisoformat(e["t"]))
con = sqlite3.connect(f"file:{M}?mode=ro", uri=True)
con.execute("PRAGMA cache_size = -262144")
q, rec = S.question(act, con, Scrubber.from_env(root=root))
terms = query_terms(rec.text)
m = " OR ".join(f'"{t}"' for t in terms)
print("terms", len(terms))
for rnd in range(3):
    a = time.perf_counter(); n = con.execute("SELECT count(*) FROM words WHERE words MATCH ?", (m,)).fetchone()[0]
    b = time.perf_counter(); r = con.execute("SELECT rowid, bm25(words) FROM words WHERE words MATCH ?", (m,)).fetchall()
    c = time.perf_counter()
    print(f"round {rnd} rows {n} match {1000*(b-a):.0f}ms bm25 {1000*(c-b):.0f}ms")
