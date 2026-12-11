"""Compares diffc-new.jsonl and diffc-old.jsonl candidate by candidate. Prints counts, ids, field names and float
differences only."""
import json
H = "/Users/eash/ctree-build/hook-1.2b/out"
new = {r["i"]: r for r in map(json.loads, open(f"{H}/diffc-new.jsonl"))}
old = {r["i"]: r for r in map(json.loads, open(f"{H}/diffc-old.jsonl"))}
F = ["what", "id", "file", "routes", "distance", "features", "labels", "hash", "entry"]
for i in sorted(old):
    a, b = new[i], old[i]
    print("event", i)
    for part in ("binding", "others", "dropped"):
        x, y = a[part], b[part]
        kx = [tuple(c[:2]) if part != "dropped" else tuple(c[:2]) for c in x]
        ky = [tuple(c[:2]) if part != "dropped" else tuple(c[:2]) for c in y]
        print(f"  {part}: new {len(x)} old {len(y)} same keys {kx == ky} same set {set(kx) == set(ky)}",
              "only new", len(set(kx) - set(ky)), "only old", len(set(ky) - set(kx)))
        if part == "dropped":
            continue
        by = {tuple(c[:2]): c for c in y}
        fields, fdiff = {}, {}
        for c in x:
            d = by.get(tuple(c[:2]))
            if d is None:
                continue
            for k, (u, v) in enumerate(zip(c, d)):
                if u != v:
                    fields[F[k]] = fields.get(F[k], 0) + 1
                    if F[k] == "features":
                        fu, fv = dict(map(tuple, u)), dict(map(tuple, v))
                        for name in set(fu) | set(fv):
                            if fu.get(name) != fv.get(name):
                                rec = fdiff.setdefault(name, [0, 0.0, []])
                                rec[0] += 1
                                if name in fu and name in fv:
                                    rec[1] = max(rec[1], abs(float(fu[name]) - float(fv[name])))
                                else:
                                    rec[2].append("new" if name in fu else "old")
        print("    fields differing (count of candidates):", fields)
        for name, (n, mx, side) in fdiff.items():
            print(f"    feature {name}: {n} candidates, max abs diff {mx:.3g}, missing on one side {len(side)} {set(side)}")
        if kx != ky and set(kx) == set(ky):
            first = next(k for k, (p, q) in enumerate(zip(kx, ky)) if p != q)
            print("    first order change at position", first, "of", len(kx))
    oa, ob = a["outcome"], b["outcome"]
    if isinstance(oa, dict):
        print("  outcome keys differing:", [k for k in set(oa) | set(ob) if oa.get(k) != ob.get(k)])
    else:
        print("  outcome type", type(oa).__name__, "same", oa == ob)
