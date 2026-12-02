def test_probe(con):
    for r in con.execute("select id,file,symbol,kind,start_line,end_line from spans order by n"):
        print(r)
    for r in con.execute("select src,dst,kind from edges order by 1,2"):
        print(r)
