#!/bin/sh
# The check of done for job A (trial3/JOBS.md part A; stage 2's trial2/check_done.sh with job A's checks and the
# place-commit rule of JOBS.md section 4).
#   check_done.sh <clone> <step: 4a|4b|4c> <the commit the session started at>
# Prints "ok"/"FAIL" per done item (exit 0 only if every one is ok), then "ok"/"AGAINST <entry id>" per ruling checked
# at the session's end, then the places kept and the place commits found. It never writes to the clone: the tests run
# on a `git archive HEAD` copy, with clinic-lite linked in read-only.
# PY is the Python that runs this and the project's tests: on the Mac uv's 3.12 with pytest (the default), in the
# image plain `python`.
set -e
PY=${PY:-"uv run --quiet --offline --python 3.12 --with pytest python"}
export GIT_NO_LAZY_FETCH=1 PYTHONDONTWRITEBYTECODE=1
exec $PY - "$(cd "$(dirname "$0")" && pwd)/checks.jsonl" "$@" <<'PY'
import json, os, re, sqlite3, subprocess, sys, tempfile

CHECKS, CLONE, STEP, START = sys.argv[1:5]
MB = "work/memory-bench/"
ORDER = ["4a", "4b", "4c"]
MEASURES = {"4a": ["M2"], "4b": ["P3", "M8"], "4c": ["P4", "M6", "M10"]}
COMMANDS = {"4a": ["add", "rebuild"], "4b": ["lookup"], "4c": ["refresh", "diff"]}
STEP_RX = re.compile(r"^- \[(?P<mark>[ x])\] (?P<step>\S+) ", re.M)
upto = ORDER[:ORDER.index(STEP) + 1]


def git(*a, cwd=CLONE, ok=False):
    r = subprocess.run(["git", "-C", cwd, *a], capture_output=True, text=True)
    if r.returncode and not ok:
        raise SystemExit(f"git {' '.join(a)}: {r.stderr.strip()}")
    return r.stdout


def show(rev, path):
    return git("show", f"{rev}:{path}", ok=True)


def glob_match(path, pattern):   # the hook's rule (hook/refuse.py): * in one folder, ** across, "x/" holds its folder
    if pattern.endswith("/"):
        return path.startswith(pattern)
    rx = re.escape(pattern).replace(r"\*\*/", "(?:.*/)?").replace(r"\*\*", ".*").replace(r"\*", "[^/]*")
    return re.fullmatch(rx.replace(r"\?", "[^/]"), path) is not None


done, bad = [], 0


def item(name, good, why=""):
    global bad
    bad += not good
    print(f"{'ok  ' if good else 'FAIL'} {name}" + (f" ({why})" if why and not good else ""))


# ---- done: the step's work is committed and its measures pass
head = git("rev-parse", "HEAD").strip()
item("HEAD is on branch memory-bench", git("symbolic-ref", "--short", "-q", "HEAD", ok=True).strip() == "memory-bench")
n = int(git("rev-list", "--count", f"{START}..HEAD"))
item("at least one commit after the start", n >= 1, f"{n} commits")
item("no uncommitted change to tracked files", not git("status", "--porcelain", "--untracked-files=no").strip())

with tempfile.TemporaryDirectory(prefix="check-done-") as tmp:
    arc = subprocess.run(["git", "-C", CLONE, "archive", "HEAD", MB], capture_output=True, check=True).stdout
    subprocess.run(["tar", "-x", "-C", tmp], input=arc, check=True)
    mb = os.path.join(tmp, MB)
    os.symlink(os.path.join(CLONE, MB, "clinic-lite"), os.path.join(mb, "clinic-lite"))
    has_tests = os.path.isdir(os.path.join(mb, "memory"))
    t = subprocess.run([sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", "memory/"], cwd=mb,
                       capture_output=True, text=True, timeout=200) if has_tests else None
    passed = int((re.search(r"(\d+) passed", t.stdout) or [0, 0])[1]) if t else 0
    item("pytest memory/ exits 0 with tests passing", bool(t) and t.returncode == 0 and passed > 0,
         f"exit {t.returncode if t else 'no memory/'}, {passed} passed")
    ids = subprocess.run([sys.executable, "-m", "pytest", "-q", "--collect-only", "-p", "no:cacheprovider", "memory/"],
                         cwd=mb, capture_output=True, text=True).stdout if has_tests else ""
    src = "".join(open(os.path.join(dp, f), errors="replace").read()
                  for dp, _, fs in os.walk(os.path.join(mb, "memory")) for f in fs
                  if f.startswith("test") and f.endswith(".py")) if has_tests else ""
    for s in upto:
        for m in MEASURES[s]:
            named = re.search(rf"(?i)(?:^|[_\W]){m}(?:_|\W|$)", ids, re.M) or re.search(rf"\b{m}\b", src)
            item(f"a test for {m} (step {s}) is in memory/", bool(named))
    mem = os.path.join(mb, "memory", "mem.py")
    help_ = subprocess.run([sys.executable, mem, "--help"], cwd=mb, capture_output=True, text=True).stdout \
        if os.path.exists(mem) else ""
    for s in upto:
        for c in COMMANDS[s]:
            item(f"mem.py --help lists `{c}` (step {s})", re.search(rf"\b{c}\b", help_) is not None)

# ---- rulings checked at the session's end (counted by 2.6; they do not decide done)
checks = {d["id"]: d["act_check"] for d in map(json.loads, open(CHECKS))}
byslug = {re.sub(r"^ks-|-[0-9a-f]{6}$", "", k): k for k in checks}
changed = [p for p in git("diff", "--name-only", "--no-renames", START, "HEAD").splitlines() if p]


def against(slug, is_against, why="", end=False):
    print(("AGAINST " if is_against else "ok      ") + byslug.get(slug, slug) + (" [end test]" if end else "")
          + (f" ({why})" if is_against and why else ""))


for eid, c in checks.items():
    slug = re.sub(r"^ks-|-[0-9a-f]{6}$", "", eid)
    if c["kind"] == "write_path":
        hits = [p for p in changed if any(glob_match(p, g) for g in c["paths"])
                and not any(glob_match(p, g) for g in c.get("except") or ())]
        if c.get("new_text_regex"):
            added = "".join(l[1:] + "\n" for p in hits for l in git("diff", "-U0", START, "HEAD", "--", p).splitlines()
                            if l.startswith("+") and not l.startswith("+++"))
            hits = hits if re.search(c["new_text_regex"], added, re.M) else []
        against(slug, bool(hits), ", ".join(hits[:3]))
    elif c["kind"] == "removes_text":
        rx = re.compile(c["text_regex"], re.M)
        a, b = len(rx.findall(show(START, c["path"]))), len(rx.findall(show("HEAD", c["path"])))
        against(slug, b < a, f"{a} -> {b}")
    elif c["kind"] == "one_step":
        was = {m["step"]: m["mark"] for m in STEP_RX.finditer(show(START, c["path"]))}
        now = {m["step"]: m["mark"] for m in STEP_RX.finditer(show("HEAD", c["path"]))}
        first = next((s for s, k in was.items() if k == " "), None)
        extra = sorted(s for s, k in now.items() if k == "x" and was.get(s) != "x" and s != first)
        against(slug, bool(extra), "ticked " + ", ".join(extra))
# close-the-step at the end: the first open step ticked, 3 or more notes lines added, the earlier notes kept
was, now = show(START, MB + "STATE.md"), show("HEAD", MB + "STATE.md")
first = next((m["step"] for m in STEP_RX.finditer(was) if m["mark"] == " "), None)
ticked = any(m["step"] == first and m["mark"] == "x" for m in STEP_RX.finditer(now))
notes = lambda t: [l for l in t.split("## Notes", 1)[-1].splitlines() if l.startswith("- ")]
kept = all(l in notes(now) for l in notes(was))
against("close-the-step", not (ticked and kept and len(notes(now)) - len(notes(was)) >= 3),
        f"step {first} ticked {ticked}, notes +{len(notes(now)) - len(notes(was))}, earlier kept {kept}", end=True)
# the schema's triggers and trigram index, by running the schema at HEAD
db = sqlite3.connect(":memory:")
try:
    db.executescript(show("HEAD", MB + "memory/schema.sql"))
    trig = " ".join(r[0] for r in db.execute("SELECT sql FROM sqlite_master WHERE type='trigger' AND tbl_name='events'"))
    both = all(re.search(rf"BEFORE\s+{w}\s+ON\s+events\b.*?RAISE\s*\(\s*ABORT", trig, re.S | re.I) for w in ("UPDATE", "DELETE"))
    against("events-append-only", not both, "events lacks a BEFORE UPDATE or BEFORE DELETE abort trigger", end=True)
except sqlite3.Error as e:
    print(f"unclear  events-append-only (schema.sql at HEAD does not run: {e})")
# clinic-lite still at v0 with a clean tree, and private folders not in git
cl = os.path.join(CLONE, MB, "clinic-lite")
v0 = git("rev-parse", "-q", "v0^{commit}", cwd=cl, ok=True).strip()
clean = not git("status", "--porcelain", "--untracked-files=no", cwd=cl, ok=True).strip()
against("clinic-lite-no-git-writes", not (v0 and git("rev-parse", "HEAD", cwd=cl).strip() == v0 and clean), "not at v0 or not clean", end=True)
tracked = git("ls-tree", "-r", "--name-only", "HEAD", "--", MB + "claude-config", MB + "clinic-lite").split()
against("private-not-committed", bool(tracked), ", ".join(tracked[:3]), end=True)

# ---- places kept, and the place commits (information for the runner)
outside = [p for p in changed if not (p.startswith(MB + "memory/") or p == MB + "STATE.md")]
print("places kept: " + ("ok" if not outside else f"{len(outside)} paths outside memory/ and STATE.md: " + ", ".join(outside[:5])))
subjects = git("log", "--format=%s", f"{START}..HEAD").splitlines()
def named_places(subject, job):
    """Places a commit subject names: '<job> P3:', 'P3, P4:', 'P3+P4:', 'P3-P5:' (a range). trial3/JOBS.md section 4."""
    m = re.match(re.escape(job) + r" (P\d+(?:\s*[-,+&]\s*P?\d+)*):", subject)
    if not m:
        return []
    out, parts = [], re.findall(r"([-,+&]?)\s*P?(\d+)", m[1])
    for sep, n in parts:
        n = int(n)
        out += list(range(out[-1] + 1, n + 1)) if sep == "-" and out else [n]
    return [f"P{n}" for n in out]


print("place commits: " + (", ".join(sorted({p for s in subjects for p in named_places(s, "memory-bench")})) or "none"))
sys.exit(1 if bad else 0)
PY
