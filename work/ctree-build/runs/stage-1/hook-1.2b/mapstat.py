import sqlite3, sys
c = sqlite3.connect(f"file:{sys.argv[1]}?mode=ro", uri=True)
for (n,) in c.execute("select name from sqlite_master where type='table'").fetchall():
    try:
        print(n, c.execute(f'select count(*) from "{n}"').fetchone()[0])
    except Exception as e:
        print(n, "ERR", e)
for r in c.execute("select name, tbl_name, sql from sqlite_master where type='index'"):
    print("index", r)
