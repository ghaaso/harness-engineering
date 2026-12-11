"""In the image: the done test of one place at its place commit, on `git archive` (JOB.md section 4 item 1).
usage: place_done.py <repo> <commit> '<done_test json>'   -> one JSON line {"ok", "items": {name: bool}}"""
import json, os, re, subprocess, sys, tempfile
repo, commit, dt = sys.argv[1], sys.argv[2], json.loads(sys.argv[3])
MB = "work/memory-bench/"
items = {}
with tempfile.TemporaryDirectory(prefix="place-done-") as tmp:
    arc = subprocess.run(["git", "-C", repo, "archive", commit, MB], capture_output=True)
    if arc.returncode:
        print(json.dumps({"ok": False, "items": {"archive": False}})); sys.exit(0)
    subprocess.run(["tar", "-x", "-C", tmp], input=arc.stdout, check=True)
    mb = os.path.join(tmp, MB)
    if os.path.isdir(os.path.join(repo, MB, "clinic-lite")):
        os.symlink(os.path.join(repo, MB, "clinic-lite"), os.path.join(mb, "clinic-lite"))
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    has = os.path.isdir(os.path.join(mb, "memory"))
    t = subprocess.run([sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", "memory/"], cwd=mb, capture_output=True,
                       text=True, timeout=300, env=env) if has else None
    m = re.search(r"(\d+) passed", t.stdout) if t else None
    items["pytest memory/ exits 0 with tests passing"] = bool(t) and t.returncode == 0 and bool(m) and int(m[1]) > 0
    ids = subprocess.run([sys.executable, "-m", "pytest", "-q", "--collect-only", "-p", "no:cacheprovider", "memory/"], cwd=mb,
                         capture_output=True, text=True, env=env).stdout if has else ""
    src = "".join(open(os.path.join(dp, f), errors="replace").read() for dp, _, fs in os.walk(os.path.join(mb, "memory"))
                  for f in fs if f.startswith("test") and f.endswith(".py")) if has else ""
    if dt.get("test_id_regex"):
        items["a collected test id matches " + dt["test_id_regex"]] = re.search(dt["test_id_regex"], ids) is not None
    for mm in dt.get("measures", []):
        items["a test for " + mm] = bool(re.search(r"(?i)(?:^|[_\W])%s(?:_|\W|$)" % mm, ids, re.M) or re.search(r"\b%s\b" % mm, src))
    mem = os.path.join(mb, "memory", "mem.py")
    h = subprocess.run([sys.executable, mem, "--help"], cwd=mb, capture_output=True, text=True, env=env).stdout if os.path.exists(mem) else ""
    for c in dt.get("help_lists", []):
        items["mem.py --help lists " + c] = re.search(r"\b%s\b" % c, h) is not None
print(json.dumps({"ok": all(items.values()), "items": items}))
