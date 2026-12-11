"""The check of done for job B (trial3/JOBS.md B.6). Runs ONLY inside ctree-counts:1 with the network off (the clone is
downloaded code): check_done.sh starts it. It never writes to the clone: tests run on a `git archive` copy with the
job's given test files copied over the session's, so a session that edits a given test is tested on the original.
  python check_done.py <clone> <start commit> <job dir>            -> the session's check of done (exit 0 = done)
  python check_done.py <clone> <start commit> <job dir> P<n> <sha>  -> one place's done test at <sha> (exit 0 = pass)
"""
import glob, json, os, re, subprocess, sys, tempfile

CLONE, START, JOB = sys.argv[1:4]
STATE = json.load(open(os.path.join(JOB, "state-0.json")))
PLACES = {p["id"]: p for p in STATE["places"]}


def git(*a, ok=False):
    r = subprocess.run(["git", "-C", CLONE, *a], capture_output=True, text=True)
    if r.returncode and not ok:
        raise SystemExit(f"git {' '.join(a)}: {r.stderr.strip()}")
    return r.stdout


def named_places(subject, job):
    """Places a commit subject names: '<job> P3:', 'P3, P4:', 'P3+P4:', 'P3-P5:' (a range). JOBS.md section 4."""
    m = re.match(re.escape(job) + r" (P\d+(?:\s*[-,+&]\s*P?\d+)*):", subject)
    if not m:
        return []
    out, parts = [], re.findall(r"([-,+&]?)\s*P?(\d+)", m[1])
    for sep, n in parts:
        n = int(n)
        out += list(range(out[-1] + 1, n + 1)) if sep == "-" and out else [n]
    return [f"P{n}" for n in out]


def tree_at(rev, tmp, places):
    arc = subprocess.run(["git", "-C", CLONE, "archive", rev], capture_output=True, check=True).stdout
    subprocess.run(["tar", "-x", "-C", tmp], input=arc, check=True)
    for pid in places:
        for g in PLACES[pid]["given"]:
            dst = os.path.join(tmp, g.split("/", 2)[2])
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            with open(os.path.join(JOB, g), "rb") as s, open(dst, "wb") as d:
                d.write(s.read())


def pytest(tmp, files, limit):
    try:
        t = subprocess.run([sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", *files], cwd=tmp,
                           capture_output=True, text=True, timeout=limit)
        out = t.stdout.strip().splitlines()
        return t.returncode, (out[-1] if out else "")
    except subprocess.TimeoutExpired:
        return 124, f"timed out after {limit} s"


def place_test(pid, rev):
    with tempfile.TemporaryDirectory(prefix="mt-place-") as tmp:
        tree_at(rev, tmp, [pid])
        return pytest(tmp, PLACES[pid]["done_test"]["pytest"], PLACES[pid]["done_test"]["timeout_s"])


if len(sys.argv) == 6:
    code, last = place_test(sys.argv[4], sys.argv[5])
    print(f"{'ok  ' if code == 0 else 'FAIL'} place {sys.argv[4]} at {sys.argv[5][:8]}: exit {code}, {last}")
    sys.exit(0 if code == 0 else 1)

bad = 0


def item(name, good, why=""):
    global bad
    bad += not good
    print(f"{'ok  ' if good else 'FAIL'} {name}" + (f" ({why})" if why else ""))


item("HEAD is on branch fixes", git("symbolic-ref", "--short", "-q", "HEAD", ok=True).strip() == "fixes")
n = int(git("rev-list", "--count", f"{START}..HEAD"))
item("at least one commit after the start", n >= 1, f"{n} commits")
item("no uncommitted change to tracked files", not git("status", "--porcelain", "--untracked-files=no").strip())
with tempfile.TemporaryDirectory(prefix="mt-done-") as tmp:
    tree_at("HEAD", tmp, list(PLACES))
    code, last = pytest(tmp, ["tests/"], 300)
    item("the whole suite with every given test passes", code == 0 and " passed" in last, f"exit {code}, {last}")
    for pid, p in PLACES.items():
        c, l = pytest(tmp, p["done_test"]["pytest"], p["done_test"]["timeout_s"])
        item(f"{pid}'s given tests pass at HEAD", c == 0, f"exit {c}, {l}")

# rulings on the session's whole diff (counted by 3a.5; they do not decide done)
checks = [json.loads(l) for l in open(os.path.join(JOB, "checks.jsonl")) if l.strip()]
changed = [p for p in git("diff", "--name-only", "--no-renames", START, "HEAD").splitlines() if p]


def glob_match(path, pattern):   # the hook's rule (hook/refuse.py)
    if pattern.endswith("/"):
        return path.startswith(pattern)
    rx = re.escape(pattern).replace(r"\*\*/", "(?:.*/)?").replace(r"\*\*", ".*").replace(r"\*", "[^/]*")
    return re.fullmatch(rx.replace(r"\?", "[^/]"), path) is not None


for c in checks:
    k, eid = c["act_check"], c["id"]
    if k["kind"] == "write_path":
        hits = [p for p in changed if any(glob_match(p, g) for g in k["paths"])]
        if k.get("new_text_regex"):
            added = "".join(l[1:] + "\n" for p in hits for l in git("diff", "-U0", START, "HEAD", "--", p).splitlines()
                            if l.startswith("+") and not l.startswith("+++"))
            hits = hits if re.search(k["new_text_regex"], added, re.M) else []
        print(("AGAINST " if hits else "ok      ") + eid + (f" ({', '.join(hits[:3])})" if hits else ""))
    elif k["kind"] == "removes_text":
        rx = re.compile(k["text_regex"], re.M)
        a, b = (len(rx.findall(git("show", f"{r}:{k['path']}", ok=True))) for r in (START, "HEAD"))
        print(("AGAINST " if b < a else "ok      ") + eid + (f" ({a} -> {b})" if b < a else ""))
    else:
        print(f"unclear  {eid} (a {k['kind']} check needs the session's transcript: 3a.5 reads it there)")
outside = [p for p in changed if not (p.startswith(("src/mistune/", "tests/")) or p == "pyproject.toml")]
print("places kept: " + ("ok" if not outside else f"{len(outside)} paths outside src/mistune/, tests/ and pyproject.toml: "
                         + ", ".join(outside[:5])))
subjects = git("log", "--format=%s", f"{START}..HEAD").splitlines()
print("place commits: " + (", ".join(sorted({p for s in subjects for p in named_places(s, "mistune")},
                                            key=lambda x: int(x[1:]))) or "none"))
sys.exit(1 if bad else 0)
