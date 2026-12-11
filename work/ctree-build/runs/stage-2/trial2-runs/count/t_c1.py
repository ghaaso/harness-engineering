import count1, json
o = count1.compute()
json.dump(o, open(f"{count1.OUT}/out/count1.json", "w"), indent=1, sort_keys=True)
for run, d in o["runs"].items():
    print(run, d["arm"], d["counts"], d["reaches_by_label"])
