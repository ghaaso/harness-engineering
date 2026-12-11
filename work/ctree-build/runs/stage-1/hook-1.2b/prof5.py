"""Channel L's FTS5 query split by rowid range over threads (each its own kept connection) against the one query:
same rows and scores? Prints counts and times only."""
import datetime as dt, json, sqlite3, sys, threading, time
from concurrent.futures import ThreadPoolExecutor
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
q, rec = S.question(act, con, Scrubber.from_env(root=root))
m = " OR ".join(f'"{t}"' for t in query_terms(rec.text))
one = sorted(con.execute("SELECT rowid, bm25(words) FROM words WHERE words MATCH ?", (m,)).fetchall())
lo, hi = con.execute("SELECT min(rowid), max(rowid) FROM words").fetchone()
local = threading.local()

def part(ab):
    c = getattr(local, "con", None)
    if c is None:
        c = local.con = sqlite3.connect(f"file:{M}?mode=ro", uri=True)
    return c.execute("SELECT rowid, bm25(words) FROM words WHERE words MATCH ? AND rowid BETWEEN ? AND ?",
                     (m, *ab)).fetchall()

for k in (2, 4):
    ex = ThreadPoolExecutor(k)
    step = (hi - lo) // k + 1
    rng = [(lo + i * step, min(hi, lo + (i + 1) * step - 1)) for i in range(k)]
    for rnd in range(2):
        a = time.perf_counter()
        got = sorted(r for rows in ex.map(part, rng) for r in rows)
        print(f"threads {k} round {rnd} {1000*(time.perf_counter()-a):.0f}ms rows {len(got)} same {got == one}")
    ex.shutdown()
