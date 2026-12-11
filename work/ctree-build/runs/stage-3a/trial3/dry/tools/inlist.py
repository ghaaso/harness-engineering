import duckdb, glob
ids = {16944764: "lepture/mistune", 80946973: "lark-parser/lark", 143660809: "frostming/marko", 4067434: "andialbrecht/sqlparse", 11380094: "msiemens/tinydb"}
for f in sorted(glob.glob("/lists/*/list.parquet")):
    con = duckdb.connect()
    cols = [r[0] for r in con.execute(f"describe select * from '{f}'").fetchall()]
    n = con.execute(f"select count(*) from '{f}'").fetchone()[0]
    idc = next((c for c in cols if c in ("repo_id", "id", "repo.id")), None)
    namec = next((c for c in cols if c in ("repo_name", "name", "full_name", "repo")), None)
    hits = []
    if idc:
        hits = con.execute(f"select * from '{f}' where {idc} in ({','.join(map(str, ids))})").fetchall()
    elif namec:
        hits = con.execute(f"select * from '{f}' where lower({namec}) in ({','.join(repr(v) for v in ids.values())})").fetchall()
    print(f, n, cols[:8], "hits:", hits)
