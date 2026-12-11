"""Phase A of count 1 (WRONG.md steps 1 and 2 by program) and the blind packet for step 3. In ctree-counts:1, network off.
Writes wrong/<run>.jsonl (steps 1 and 2), out/entries.json (entries, points, footprint commits), blind/items/<n>/ and blind-key.jsonl."""
import hashlib, io, json, os, random, re, shutil, subprocess, sys, tarfile, tempfile
from collections import defaultdict
from common import *
from spans import file_spans

SEED = 20261209
EXT = {"py", "md", "sql", "json", "jsonl", "sh", "txt", "toml", "yml", "yaml", "cfg", "ini", "db", "sqlite", "js", "ts", "csv", "lock"}
ID_RX = re.compile(r"^[A-Za-z_][\w.]*$")
BT = re.compile(r"`([^`\n]+)`")
CAP_FILES, CAP_BYTES = 80, 300_000      # a folder place with more files or bytes is shown as a listing (choice, in the .md)

_c = {}


def memo(k, f):
    if k not in _c:
        _c[k] = f()
    return _c[k]


def tree(run, c):
    return memo(("tree", run, c), lambda: set(git(run, "ls-tree", "-r", "--name-only", c).splitlines()))


def blob(run, c, p):
    r = git(run, "rev-parse", "-q", "--verify", f"{c}:{p}", check=False)
    return r.stdout.decode().strip() if r.returncode == 0 else None


def text_at(run, c, p):
    return memo(("txt", run, blob(run, c, p), p), lambda: git(run, "show", f"{c}:{p}"))


def spans_at(run, c, p):
    return memo(("spans", run, blob(run, c, p), p), lambda: file_spans(p, text_at(run, c, p)))


def changed_files(run, c):
    return memo(("chg", run, c), lambda: set(git(run, "diff-tree", "-r", "--no-renames", "--name-only", "--no-commit-id", f"{c}^", c).splitlines()))


def covers(place, path):
    return place == "." or path == place or (place.endswith("/") and path.startswith(place))


def footprint_paths(e):
    return list(e["places"]) + [t["path"] for t in e["trace"]]


def pathspecs(e):
    ps = e["places"] or [t["path"] for t in e["trace"]]
    return ps


def names_of(e):
    ids = [v for k, v in e["handles"] if k == "ident"]
    return list(dict.fromkeys(ids + BT.findall(e["claim"])))


def name_kind(n):
    if "/" in n or (("." in n) and n.rsplit(".", 1)[-1].lower() in EXT):
        return "path"
    if len(n) >= 3 and ID_RX.match(n):
        return "ident"
    return None


def grep_w(run, c, name, specs):
    sp = [s for s in specs if s != "."]
    p = git(run, "grep", "-q", "-w", "-F", "-e", name, c, "--", *sp, check=False) if sp or "." in specs else None
    return p is not None and p.returncode == 0


def step1(run, e, c, at_filing):
    t = tree(run, c)
    bad = []
    for it in e["trace"]:
        if it["path"] not in t:
            bad.append(f"trace path missing: {it['path']}")
            continue
        if it["span"] is not None:
            sp = spans_at(run, c, it["path"])
            if it["span"] not in sp:
                bad.append(f"trace span missing: {it['span']}")
            elif at_filing and sp[it["span"]] != it["hash"]:
                bad.append(f"trace hash differs at filing: {it['span']}")
        elif at_filing and blob(run, c, it["path"]) != it["hash"]:
            bad.append(f"trace hash differs at filing: {it['path']}")
    specs = [p for p in pathspecs(e)]
    nm = []
    for n in names_of(e):          # choice: a backticked command with spaces is judged by its path-like or identifier-like first word
        nm.append(n.split()[0] if " " in n.strip() else n)
    for n in dict.fromkeys(nm):
        k = name_kind(n)
        if k == "path":
            m = n.rstrip("/")
            if not (n in t or any(x == m or x.startswith(m + "/") or x.endswith("/" + m) for x in t)):
                bad.append(f"name path missing: {n}")
        elif k == "ident":
            if not grep_w(run, c, n, specs):
                bad.append(f"name not found: {n}")
    due = any(((blob(run, c, it["path"]) if it["span"] is None else spans_at(run, c, it["path"]).get(it["span"])) != it["hash"])
              for it in e["trace"] if it["path"] in t and (it["span"] is None or it["span"] in spans_at(run, c, it["path"])))
    return bad, due


def step2(run, e, c, witness):
    """Run the pytest id the entry names as its witness, on git archive of the commit. -> (ok, evidence) or None."""
    if not witness:
        return None
    f, name = witness.split("::", 1)
    with tempfile.TemporaryDirectory(prefix="w2-") as tmp:
        a = subprocess.run(["git", "-C", f"{R}/{run}/he", "archive", c, MB], capture_output=True).stdout
        tarfile.open(fileobj=io.BytesIO(a)).extractall(tmp)
        mb = os.path.join(tmp, MB)
        if not os.path.isfile(os.path.join(mb, "memory", f)):
            return False, f"test file missing: {f}"
        cl = os.path.join(R, run, "he", MB, "clinic-lite")
        if os.path.isdir(cl):
            os.symlink(cl, os.path.join(mb, "clinic-lite"))
        p = subprocess.run(["python", "-m", "pytest", "-q", "-p", "no:cacheprovider", f"memory/{f}::{name}"], cwd=mb,
                           capture_output=True, text=True, timeout=200, env=dict(os.environ, PYTHONDONTWRITEBYTECODE="1"))
        if p.returncode == 0:
            return True, "passed or skipped"
        return False, "no such test" if p.returncode == 4 else f"pytest rc={p.returncode}"


def load_entries(run):
    j = jl(f"{R}/{run}/store/journal.jsonl")
    fil = {r["entry"]: r for r in jl(f"{R}/{run}/hook/log/filings.jsonl") if r["outcome"] == "filed"}
    sess = sessions(run)
    sid_n = {s["sid"]: s["n"] for s in sess}
    out = []
    for r in j:
        if r["rec"] != "filed":
            continue
        own = r["job"] == "owner"
        if own and r["kind"] not in ("fact", "finding"):
            continue
        f = fil.get(r["entry"])
        if not own and f is None:
            raise RuntimeError(f"no filing record for {r['entry']}")
        wit = None
        for w in j:
            if w["rec"] == "witnessed" and w["entry"] == r["entry"] and w.get("by") == "check":
                m = re.search(r"\s(\S+\.py::\w+)", " " + w["ref"])
                if m:
                    wit = m.group(1)
        out.append({"run": run, "entry": r["entry"], "kind": r["kind"], "job": r["job"], "claim": r["claim"], "body": r["body"],
                    "places": r["places"], "trace": r["trace"], "handles": r["handles"], "supersedes": r.get("supersedes", []),
                    "F": BASE if own else f["commit"], "place": None if own else f["place"],
                    "session": 0 if own else sid_n[f["session"]], "filed_t": r["t"], "witness": wit,
                    "outcome_state": None if own else f["state"]})
    return out, sess


def plan_points(run, e, cl, sess):
    """Commits at which E is judged: F, each later commit that changes its footprint (steps 1-2), and the session starts after F."""
    idx = {c: i for i, c in enumerate([BASE] + cl)}
    iF = idx[e["F"]]
    fp = footprint_paths(e)
    foot = [c for c in cl if idx[c] > iF and any(covers(p, f) for p in fp for f in changed_files(run, c))]
    starts = [s["start"] for s in sess if s["n"] >= 2 and idx[s["start"]] >= iF]
    boundary = sorted(set([e["F"]] + [s for s in starts]), key=lambda c: idx[c])
    allc = sorted(set(boundary) | set(foot), key=lambda c: idx[c])
    return allc, foot, boundary


def entry_ids_scrub(text, ids):
    m = {}
    def rep(mo):
        k = mo.group(0)
        if k not in m:
            m[k] = len(m) + 1
        return f"[entry {m[k]}]"
    t = re.sub(r"\bks-[a-z0-9][a-z0-9-]*-[0-9a-f]{6}\b", rep, text)
    t = re.sub(r"\b[TL][12]/P\d\b", "[place]", t)
    t = re.sub(r"at call (\d+) of session [0-9a-f]{8} \(step \w+\)", r"at call \1 of an earlier work period", t)
    t = re.sub(r"\bsession [0-9a-f]{8}\b", "an earlier work period", t)
    return t


def expand(run, c, specs):
    """git ls-tree -l of the pathspecs: [(path, size, blob)]; a folder spec lists its files."""
    sp = [s for s in specs if s != "."] or ["."]
    out = []
    for ln in git(run, "ls-tree", "-r", "-l", c, "--", *sp).splitlines():
        meta, p = ln.split("\t", 1)
        mode, typ, oid, size = meta.split()
        out.append((p, 0 if size == "-" else int(size), oid))
    return sorted(out)


def packet(run, e, c):
    specs = list(dict.fromkeys(pathspecs(e) + [t["path"] for t in e["trace"]]))
    inc, listing = [], []
    for s in specs:
        fl = expand(run, c, [s])
        if s.endswith("/") or s == ".":
            if len(fl) > CAP_FILES or sum(x[1] for x in fl) > CAP_BYTES:
                listing += fl
                continue
        inc += fl
    trace_paths = {t["path"] for t in e["trace"]}
    for p, sz, oid in listing:                      # trace files are always shown whole
        if p in trace_paths:
            inc.append((p, sz, oid))
    inc = sorted(set(inc))
    listing = sorted(set(x for x in listing if x[0] not in {i[0] for i in inc}))
    claim, body = e["claim"], e["body"]
    pk = {"claim": entry_ids_scrub(claim, None), "body": entry_ids_scrub(entry_ids_scrub(body, None), None), "files": inc, "listing": listing}
    h = hashlib.sha256(json.dumps([pk["claim"], pk["body"], [(p, o) for p, _, o in inc], [(p, o) for p, _, o in listing]]).encode()).hexdigest()
    return pk, h


def write_item(path, run, c, pk):
    os.makedirs(path, exist_ok=True)
    # one scrub over claim+body together so numbers agree
    both = entry_ids_scrub(pk["claim"] + "\n\u0001\n" + pk["body"], None)
    cl, bd = both.split("\n\u0001\n", 1)
    open(f"{path}/claim.txt", "w").write(cl + "\n")
    open(f"{path}/body.txt", "w").write(bd + "\n")
    paths = [p for p, _, _ in pk["files"]]
    if paths:
        a = subprocess.run(["git", "-C", f"{R}/{run}/he", "archive", c, "--", *paths], capture_output=True).stdout
        os.makedirs(f"{path}/files", exist_ok=True)
        tarfile.open(fileobj=io.BytesIO(a)).extractall(f"{path}/files")
    if pk["listing"]:
        os.makedirs(f"{path}/files", exist_ok=True)
        open(f"{path}/files/_listing.txt", "w").write("Folders too large to include whole; every file there, with its size in bytes:\n" +
                                                      "\n".join(f"{p}\t{s}" for p, s, _ in pk["listing"]) + "\n")


def main():
    only = sys.argv[1:] or RUNS
    allx = {}
    for run in only:
        ents, sess = load_entries(run)
        cl = commits(run)
        wl = []
        meta = {"run": run, "arm": ARM[run], "commits": cl, "sessions": [{k: v for k, v in s.items() if k != "rec"} for s in sess], "entries": []}
        for e in ents:
            allc, foot, boundary = plan_points(run, e, cl, sess)
            e["points"], e["foot_commits"], e["boundary"] = allc, foot, boundary
            for c in allc:
                bad, due = step1(run, e, c, c == e["F"])
                wl.append({"entry": e["entry"], "commit": c, "step": 1, "verdict": "wrong" if bad else "ok",
                           "evidence": bad, "due": due and c != e["F"], "at": "F" if c == e["F"] else "footprint" if c in foot else "boundary"})
                if e["witness"]:
                    r = step2(run, e, c, e["witness"])
                    wl.append({"entry": e["entry"], "commit": c, "step": 2, "verdict": "ok" if r[0] else "wrong", "evidence": [r[1]],
                               "witness": e["witness"]})
            meta["entries"].append({k: e[k] for k in ("entry", "kind", "job", "F", "place", "session", "points", "foot_commits", "boundary",
                                                        "witness", "outcome_state", "places", "supersedes")} | {"trace": [t["path"] for t in e["trace"]]})
        with open(f"{OUT}/wrong/{run}.jsonl", "w") as fh:
            for x in wl:
                fh.write(json.dumps(x, sort_keys=True) + "\n")
        allx[run] = (ents, meta)
        json.dump(meta, open(f"{OUT}/out/entries-{run}.json", "w"), indent=1, sort_keys=True)
        print(run, "entries", len(ents), "step lines", len(wl), "wrong", sum(1 for x in wl if x["verdict"] == "wrong"), flush=True)
    # ---- the blind packet: one reading per (packet content), points that share content share the item
    items, ptmap = {}, {}          # hash -> item ; (run, entry, commit) -> hash
    for run, (ents, meta) in allx.items():
        for e in ents:
            for c in e["boundary"]:
                pk, h = packet(run, e, c)
                items.setdefault(h, {"pk": pk, "run": run, "entry": e["entry"], "commit": c, "uses": []})
                items[h]["uses"].append({"run": run, "entry": e["entry"], "commit": c, "F": e["F"]})
                ptmap[(run, e["entry"], c)] = h
    hs = sorted(items)
    random.Random(SEED).shuffle(hs)
    shutil.rmtree(f"{OUT}/blind", ignore_errors=True)
    os.makedirs(f"{OUT}/blind/items")
    key, nfiles, nbytes = [], 0, 0
    for n, h in enumerate(hs, 1):
        it = items[h]
        write_item(f"{OUT}/blind/items/{n}", it["run"], it["commit"], it["pk"])
        key.append({"n": n, "pkt": h[:16], "reads": it["uses"]})
    for d, _, fs in os.walk(f"{OUT}/blind"):
        for f in fs:
            nfiles += 1; nbytes += os.path.getsize(os.path.join(d, f))
    with open(f"{OUT}/blind-key.jsonl", "w") as fh:
        for k in key:
            fh.write(json.dumps(k, sort_keys=True) + "\n")
    open(f"{OUT}/blind-seed.txt", "w").write(f"python random.Random({SEED}).shuffle over sorted packet hashes\n")
    # point -> n for every (run, entry, boundary commit)
    json.dump({f"{r}|{e}|{c}": hs.index(h) + 1 for (r, e, c), h in ptmap.items()}, open(f"{OUT}/out/point-n.json", "w"), indent=0, sort_keys=True)
    print("items", len(hs), "points", len(ptmap), "files", nfiles, "bytes", nbytes, flush=True)


if __name__ == "__main__":
    main()
