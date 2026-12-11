import json, collections
RUNS=["A-S1","A-S2","A-C1","A-C2","A-W1","A-W2","B-S1","B-S2","B-C1","B-C2","B-W1","B-W2"]
D={r:json.load(open(f"out/run-{r}.json")) for r in RUNS}
for job in "AB":
  for arm in "SCW":
    rs=[D[f"{job}-{arm}{n}"] for n in (1,2)]
    acc=sum(r["accepted"] for r in rs); c=sum(r["counted"] for r in rs)
    print(job,arm,"acc",[r["accepted"] for r in rs],"counted",[r["counted"] for r in rs],"per-unit(sum/sum)",round(c/acc) if acc else None,"meter_d",[r["meter_design"] for r in rs],"wall",[r["time"]["wall_s"] for r in rs])
