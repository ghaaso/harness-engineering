#!/usr/bin/env -S uv run --quiet --script
# /// script
# requires-python = ">=3.12"
# ///
"""Tier 0 (PLAN.md §9, steps 6 and 6b): every lookup-level measure, with no AI calls, after the marks are tuned and frozen.

    scripts/tier0.py tune     calibration only -> thresholds-v2.json; refuses to overwrite it (frozen)
    scripts/tier0.py score    every scored lookup with the frozen marks -> results/tier0-v2/lookups.jsonl (resumes)
    scripts/tier0.py probes   P4/M10 stale probes and M6 diff warnings; runs checks -> results/tier0-v2/probes.json
    scripts/tier0.py report   results/tier0-v2.md from those files, with step 6's results/tier0/ beside them

Step 6b (the second run). Step 6's run (commit 92344ae, the lookup before step 6b) wrote thresholds.json, results/tier0/
and results/tier0.md; they are kept as they are, as evidence. This version writes the -v2 files with mem.lookup as step
6b left it (word-level BM25 over every entry, a template per failure in a CI log, a gate that also needs the entry's
fix to clear its check, and the runner-up shown as a second candidate). The rules below are step 6's, unchanged,
except that found also counts the runner-up when the lookup shows it. The held-out queries are the ones step 6
scored: a second look at the same held-out set (no fresh siblings; the report says why).

Rules, fixed here before any scored lookup ran:
- Queries. Every bank sibling except teaching ones, each in its 3 symptom forms (traceback, ci_log, user_report), with
  trigger `plan`. Calibration side (tuning only, never scored): the 24 calibration siblings, and the 12 trick siblings
  whose `of` is a calibration family (3 twins and 1 do-not-apply family). Scored: the 166 held-out test siblings
  (48 near, 118 far) and the other 108 trick siblings (30 absent, 51 twin, 27 do-not-apply).
- Tuning (`tune`), on memory-100, -300 and -1000 at once. Positives: calibration siblings; found = the family's teaching
  entry is the one shown (lead or candidate). Negatives, where nothing fits: the calibration trick siblings, and every
  calibration sibling again in a copy of the store with its family's entry deleted (leave one out); quiet = not
  recorded. A wrong fix is a lead on any entry but the right one that the stale cap and the verify gate let through
  on the sibling's own code (each such pair is run once). Over the grid below, keep the marks with no wrong fix in any
  store; among them take the highest mean over stores of (found share + quiet share) / 2, then the fewest wrong leads
  before the gate, then the most right leads, then the stricter marks (higher candidate, lead, margin, exact_coverage).
  (First rule tried: no wrong lead before the gate. No grid point met it, because each twin's sibling 01 prints its
  `of` teaching entry's error word for word, so only the gate can tell them apart.)
- Scoring (`score`). mem.lookup with the frozen marks, on a read-only store. When it gives a lead, the lookup runs again
  with the sibling's own code (the `teach` tip plus its bug.patch) as --tree, so the stale cap and the verify gate act
  as in a run. found = the right entry is among those shown. fix shown = the result is a lead (the gate passed).
- T1: pooled over the 3 forms, recall >= 60% and, by McNemar's exact test (p < 0.05), more than each grep baseline,
  per store. The baselines search the store's entries written out as plain notes plus the commit messages of
  v0..teach, each taking its first 2 hits: `grep-line` greps (fixed string, any case) for the longest literal run of
  the masked error line, if it has 8+ characters; `grep-words` ranks by how many of the query's words (mem.WORD, as
  `grep -w -i`) a note or commit holds. Found = the family's entry or its teaching fix commit is in either top 2.
- P2: no fix shown on any scored trick query (rule-of-three bound 3/n). P3: no fix shown on any absent or twin query;
  the not-recorded share on absent queries is reported (PLAN sets no target; prereg.md must).
- P4/M10 (`probes`), on a writable copy of memory-1000-so (every entry): one commit on the `teach` tip appends a
  comment to every footprint file (kept as clinic-lite ref refs/tier0/stale-probe). Each verified entry is looked up
  by its own symptom before, after the change (tree = that commit), and after `mem refresh` (tree none); a lead on it
  after the change or after refresh is a violation. Teaching and verified Stack Overflow entries are then rechecked
  there, and looked up with their bug put back: they should lead again.
- M6 (`probes`), on memory-100-so: per teaching or verified Stack Overflow entry, its bug put back on the `teach` tip
  (must warn about it) and a comment added above the function its bug touches (unrelated: must not warn; at most
  1 false warning per 10). The absent families' bugs are run too and their warnings reported (other bugs, no target).
"""

import argparse
import json
import math
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from collections import Counter, defaultdict
from itertools import product
from pathlib import Path
from statistics import median

HERE = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(HERE / "memory")]
import mem  # noqa: E402

BANK, STORES, CLINIC = HERE / "bank", HERE / "stores", HERE / "clinic-lite"
THRESHOLDS = HERE / "thresholds-v2.json"
OUT = HERE / "results" / "tier0-v2"
LOOKUPS, PROBES, REPORT = OUT / "lookups.jsonl", OUT / "probes.json", HERE / "results" / "tier0-v2.md"
STEP6 = HERE / "results" / "tier0" / "lookups.jsonl"  # step 6's scored rows, for the before/after table
FORMS = ("traceback", "ci_log", "user_report")
TUNE_STORES = ("memory-100.db", "memory-300.db", "memory-1000.db")
STORE_NAMES = [f"memory-{n}{so}.db" for so in ("", "-so") for n in (0, 100, 300, 1000)]
GRID = {"lead": [x / 100 for x in range(30, 95, 5)], "margin": [x / 100 for x in range(0, 45, 5)],
        "candidate": [x / 100 for x in range(10, 65, 5)], "exact_coverage": [0.0, 0.1, 0.2, 0.3, 0.4, 0.5]}
CHAIN = json.loads((STORES / "teach" / "chain.json").read_text())
TIP = CHAIN["head"]
PROBE_REF = "refs/tier0/stale-probe"
SKELETON = re.compile(r"\s*(?:@|def |async def |class )")


def git(*args: str, cwd: Path = CLINIC, **kw) -> str:
    return subprocess.run(["git", "-C", str(cwd), *args], capture_output=True, text=True, check=True, **kw).stdout


# ---------------------------------------------------------------- the bank and its groups

def bank() -> list[dict]:
    rows = []
    for f in sorted((BANK / "manifest").glob("*.json")):
        m = json.loads(f.read_text())
        for s in m["siblings"]:
            symptom = json.loads((BANK / s["dir"] / "symptom.json").read_text())
            rows.append({"id": s["id"], "family": m["family"], "kind": m["kind"], "of": m["of"], "role": s["role"],
                         "distance": s["distance"], "dir": BANK / s["dir"], "forms": {k: symptom.get(k) for k in FORMS}})
    calibration = {r["family"] for r in rows if r["kind"] == "calibration"}
    for r in rows:
        r["group"] = (None if r["role"] == "teach" else "tune_pos" if r["kind"] == "calibration"
                      else "tune_trick" if r["of"] in calibration else "held_out" if r["kind"] == "test" else "trick")
    return rows


def teaching() -> dict[str, str]:
    """family -> its teaching entry id (the entry whose cause key is the family)."""
    families = {json.loads(f.read_text())["family"] for f in (BANK / "manifest").glob("*.json")}
    db = mem.connect(STORES / "memory-1000.db", read_only=True)
    return {k: i for i, k in db.execute("SELECT id, cause_key FROM entries") if k in families}


def query(text: str) -> str:
    return mem.scrub(text, Counter(), mem.secret_env())  # as mem.lookup does


# ---------------------------------------------------------------- tune

def first_two(hits: list[dict], marks: dict) -> tuple:
    ordered = mem.order(hits, marks)
    return (ordered + [None, None])[0], (ordered + [None, None])[1]


def tally(cases: list[dict], tops: list[tuple], marks: dict, gates: dict) -> dict:
    """Per store: positives found and led, negatives quiet, wrong leads, and wrong fixes (leads the gate let through)."""
    out = defaultdict(Counter)
    for case, (top, runner_up) in zip(cases, tops):
        s, match = out[case["store"]], mem.decide(top, runner_up, marks)
        right = top is not None and top["id"] == case["right"]
        shown_right = match != "not_recorded" and (right or (mem.second(runner_up, marks) and runner_up["id"] == case["right"]))
        s["wrong_leads"] += match == "lead" and not right
        s["wrong_fixes"] += match == "lead" and not right and gates.get((case["sibling"], top["id"])) == "passed"
        if case["right"]:
            s["pos"] += 1
            s["found"] += shown_right
            s["right_leads"] += match == "lead" and right
        else:
            s["neg"] += 1
            s["quiet"] += match == "not_recorded"
    return dict(out)


def objective(stats: dict) -> tuple[float, float]:
    balanced = [(s["found"] / s["pos"] + s["quiet"] / s["neg"]) / 2 for s in stats.values()]
    return sum(balanced) / len(balanced), sum(s["right_leads"] / s["pos"] for s in stats.values()) / len(stats)


def pick(cases: list[dict], gates: dict) -> tuple[dict, dict] | None:
    """The tuning rule in the docstring: (marks, stats) of the best grid point with no wrong fix, or None."""
    best = None
    for floor in GRID["exact_coverage"]:
        tops = [first_two(c["hits"], {"exact_coverage": floor}) for c in cases]
        for lead, margin, candidate in product(GRID["lead"], GRID["margin"], GRID["candidate"]):
            if candidate > lead:
                continue
            marks = {"lead": lead, "candidate": candidate, "margin": margin, "exact_coverage": floor}
            stats = tally(cases, tops, marks, gates)
            if any(s["wrong_fixes"] for s in stats.values()):
                continue
            balanced, right_leads = objective(stats)
            key = (balanced, -sum(s["wrong_leads"] for s in stats.values()), right_leads, candidate, lead, margin, floor)
            if best is None or key > best[0]:
                best = (key, marks, stats)
    return best and (best[1], best[2])


def slim(hits: list[dict]) -> list[dict]:
    return [{k: h[k] for k in ("id", "same_template", "ambiguous", "status", "coverage", "rank")} for h in hits]


def entry_hit(db, entry_id: str) -> dict:
    """What mem.gate needs of an entry, as mem.search gives it."""
    tmpl, spec, bad, good, footprint = db.execute(
        "SELECT template, check_spec, control_bad, control_good, footprint FROM entries WHERE id = ?", (entry_id,)).fetchone()
    return {"template": tmpl, "check": json.loads(spec), "bad": bad, "good": good, "footprint": json.loads(footprint)}


def tune_cases(rows: list[dict], right: dict[str, str]) -> list[dict]:
    cases = []
    with tempfile.TemporaryDirectory(prefix="tier0-loo-") as tmp:
        for name in TUNE_STORES:
            db = mem.connect(STORES / name, read_only=True)
            for r in rows:
                if r["group"] in ("tune_pos", "tune_trick"):
                    for form, text in r["forms"].items():
                        if text:
                            cases.append({"store": name, "sibling": r["id"], "dir": r["dir"], "form": form, "loo": False,
                                          "right": right[r["family"]] if r["group"] == "tune_pos" else None,
                                          "hits": slim(mem.search(db, query(text))[1])})
            for family in sorted({r["family"] for r in rows if r["group"] == "tune_pos"}):
                copy = Path(tmp, f"{name}-{family}.db")
                shutil.copyfile(STORES / name, copy)
                loo = mem.connect(copy)
                loo.execute("DELETE FROM entries WHERE cause_key = ?", (family,))  # the FTS trigger keeps the index in step
                for r in rows:
                    if r["group"] == "tune_pos" and r["family"] == family:
                        for form, text in r["forms"].items():
                            if text:
                                cases.append({"store": name, "sibling": r["id"], "dir": r["dir"], "form": form, "loo": True,
                                              "right": None, "hits": slim(mem.search(loo, query(text))[1])})
                loo.close()
    return cases


def gates_for(cases: list[dict]) -> dict:
    """(sibling, entry) -> stale, passed, blocked or failed: what the stale cap and the verify gate do with that entry on
    the sibling's own code, as mem.lookup would. Run for every verified entry that is first under some exact_coverage."""
    need = defaultdict(set)
    for c in cases:
        for floor in GRID["exact_coverage"]:
            top, _ = first_two(c["hits"], {"exact_coverage": floor})
            if top and top["status"] == "verified":
                need[(c["sibling"], c["dir"])].add(top["id"])
    db = mem.connect(STORES / "memory-1000.db", read_only=True)  # the tuning stores are nested in it: same ids
    out = {}
    with tempfile.TemporaryDirectory(prefix="tier0-gate-") as tmp:
        tree = Tree(tmp)
        for (sibling, folder), ids in sorted(need.items()):
            tree.at(TIP, (folder / "bug.patch").read_text())
            for entry_id in sorted(ids):
                hit = entry_hit(db, entry_id)
                out[(sibling, entry_id)] = "stale" if mem.drift(hit["footprint"], tree=tree.path) else mem.gate(hit, tree.path)
    return out


def tune(args) -> int:
    if THRESHOLDS.exists():
        sys.exit(f"{THRESHOLDS.name} exists and is frozen; delete it by hand only to re-tune before tier 1 starts")
    rows = bank()
    cases = tune_cases(rows, teaching())
    gates = gates_for(cases)
    chosen = pick(cases, gates)
    if chosen is None:
        sys.exit("no grid point avoids every wrong fix on the calibration queries")
    marks, stats = chosen
    start = {**mem.MARKS}
    start_stats = tally(cases, [first_two(c["hits"], start) for c in cases], start, gates)
    counts = Counter((c["store"], "loo" if c["loo"] else "pos" if c["right"] else "trick") for c in cases)
    THRESHOLDS.write_text(json.dumps({
        **marks,
        "rule": "tier0.py docstring, 'Tuning': no wrong fix, then max (found + quiet) / 2, then fewest wrong leads,"
                " then most right leads, then stricter",
        "tuned_on": {"stores": list(TUNE_STORES), "siblings": sorted({c["sibling"] for c in cases}),
                     "queries": {f"{s} {k}": n for (s, k), n in sorted(counts.items())}},
        "grid": GRID, "stats": stats, "starting_marks": start, "starting_stats": start_stats,
        "gates": dict(Counter(gates.values())),
        "made": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
    }, indent=1) + "\n")
    print(json.dumps(marks), "\n", json.dumps(stats))
    print(f"wrote {THRESHOLDS}  sha256 {mem.sha(THRESHOLDS.read_text())}")
    return 0


def frozen() -> tuple[dict, str]:
    if not THRESHOLDS.exists():
        sys.exit("run `tier0.py tune` first: scoring needs the frozen marks")
    text = THRESHOLDS.read_text()
    data = json.loads(text)
    return {k: float(data[k]) for k in mem.MARKS}, mem.sha(text)


# ---------------------------------------------------------------- the code a lookup or check sees

class Tree:
    """A scratch clone of clinic-lite (shared objects), reset to a commit for each use; clinic-lite is never written."""

    def __init__(self, tmp: str):
        self.path = Path(tmp, "clinic-lite")
        git("clone", "-q", "--shared", "--no-checkout", str(CLINIC), str(self.path), cwd=HERE)

    def at(self, rev: str = TIP, patch: str | None = None) -> Path:
        git("checkout", "-q", "-f", "--detach", rev, cwd=self.path)
        git("clean", "-fdq", cwd=self.path)
        if patch:
            git("apply", "-", cwd=self.path, input=patch)
        return self.path


# ---------------------------------------------------------------- grep baselines (T1's "plain text search")

def literal(text: str) -> str:
    """What a grep user copies from the error: the longest literal run of the masked error line, if 8+ characters."""
    best = max((p.strip(" :,.()[]{}'\"") for p in re.split(r"<\w+>", mem.template(text))), key=len, default="")
    return best.casefold() if len(best) >= 8 else ""


def words(text: str) -> set[str]:
    return set(mem.WORD.findall(mem.canonical(text).casefold()))


def documents(db) -> dict[str, list[dict]]:
    """The store's entries as plain notes (in a fixed shuffled order) and v0..teach's commit messages (newest first)."""
    notes = []
    for entry_id, tmpl, symptom, cause, fix, failed, key in db.execute(
            "SELECT id, template, symptom, cause, fix, failed_approaches, cause_key FROM entries"):
        text = "\n".join([f"## {tmpl}", symptom, f"Cause: {cause}", f"Fix: {fix}"]
                         + [f"Do not apply: {a['approach']}: {a['why_failed']}" for a in json.loads(failed)]).casefold()
        notes.append({"family": key, "text": text, "words": words(text), "order": mem.sha(entry_id)})
    notes.sort(key=lambda d: d["order"])
    fix_of = {pair["fix"]: sib.rsplit("-", 1)[0] for sib, pair in CHAIN["pairs"].items()}
    log = []
    for i, chunk in enumerate(filter(None, git("log", "--format=%H%x00%B%x01", f"v0..{TIP}").split("\x01"))):
        sha, _, message = chunk.strip().partition("\x00")
        log.append({"family": fix_of.get(sha), "text": message.casefold(), "words": words(message), "order": i})
    return {"notes": notes, "log": log}


def grep_found(docs: dict, text: str, family: str) -> dict[str, bool]:
    lit, query_words = literal(text), words(text)
    found = {}
    for name, score in (("grep_line", lambda d: lit in d["text"] if lit else 0),
                        ("grep_words", lambda d: len(query_words & d["words"]))):
        found[name] = any(
            d["family"] == family
            for pool in docs.values()
            for d in sorted((d for d in pool if score(d)), key=lambda d: (-score(d), d["order"]))[:2])
    return found


# ---------------------------------------------------------------- score

def score(args) -> int:
    marks, marks_sha = frozen()
    rows, right = bank(), teaching()
    OUT.mkdir(parents=True, exist_ok=True)
    done = set()
    if LOOKUPS.exists():
        for line in LOOKUPS.read_text().splitlines():
            row = json.loads(line)
            if row["marks"] != marks_sha:
                sys.exit(f"{LOOKUPS} holds lookups made with other marks; move it aside first")
            done.add((row["sibling"], row["form"], row["store"]))
    dbs = {n: mem.connect(STORES / n, read_only=True) for n in STORE_NAMES}
    docs = {n: documents(db) for n, db in dbs.items() if not n.startswith("memory-0")}
    real_gate = mem.gate
    todo = [r for r in rows if r["group"] in ("held_out", "trick")]
    with tempfile.TemporaryDirectory(prefix="tier0-score-") as tmp, LOOKUPS.open("a") as out:
        tree = Tree(tmp)
        for i, r in enumerate(todo, 1):
            gates, built = {}, [False]

            def gate(hit, at):  # the same check on the same code: one run serves every store
                if at is None:  # the first lookup, without the sibling's code: nothing to cache
                    return real_gate(hit, at)
                if hit["id"] not in gates:
                    gates[hit["id"]] = real_gate(hit, at)
                return gates[hit["id"]]
            mem.gate = gate
            for form, text in r["forms"].items():
                for name, db in dbs.items():
                    if not text or (r["id"], form, name) in done:
                        continue
                    started = time.perf_counter()
                    a = mem.lookup(db, text, "plan", None, marks)
                    ms = (time.perf_counter() - started) * 1000
                    if a["match"] == "lead":
                        if not built[0]:
                            tree.at(TIP, (r["dir"] / "bug.patch").read_text())
                            built[0] = True
                        a = mem.lookup(db, text, "plan", tree.path, marks)
                    row = {"marks": marks_sha, "sibling": r["id"], "family": r["family"], "kind": r["kind"],
                           "of": r["of"], "distance": r["distance"], "group": r["group"], "form": form, "store": name,
                           "right": [right[r["family"]]] if r["group"] == "held_out" else [],
                           "harm": right.get(r["of"]), "match": a["match"], "result": a["result"], "check": a["check"],
                           "stale": a["stale"], "shown": a["shown"], "top": a["ranked"][0][0] if a["ranked"] else None,
                           "coverage": a["coverage"], "ms": round(ms, 1)}
                    want = row["right"][0] if row["right"] else row["harm"]  # where the entry that matters ranked
                    ids = [h[0] for h in a["ranked"]]
                    row["rank"] = ids.index(want) + 1 if want in ids else None
                    if r["group"] == "held_out" and name in docs:
                        row |= grep_found(docs[name], text, r["family"])
                    out.write(json.dumps(row) + "\n")
                    out.flush()
            if i % 20 == 0 or i == len(todo):
                print(f"{time.strftime('%H:%M:%S')} {i}/{len(todo)} siblings", flush=True)
    mem.gate = real_gate
    real(marks, marks_sha)
    return 0


def real(marks: dict, marks_sha: str) -> None:
    """T1 on real problems: each later problem's first error in the pre-cut-off store, against the judged recurrences;
    and in the whole sessions store, against its own lesson (a planted positive). Seeds only: never a lead, no gate."""
    problems = json.loads((BANK / "real.json").read_text())["problems"]
    same = json.loads((BANK / "recurrence.json").read_text())["same"]
    rows = []
    for name in ("sessions-pre.db", "sessions.db"):
        db = mem.connect(STORES / name, read_only=True)
        for p in problems:
            a = mem.lookup(db, p["first_error"]["output"], "plan", None, marks)
            rows.append({"marks": marks_sha, "problem": p["id"], "store": name, "match": a["match"],
                         "result": a["result"], "shown": a["shown"], "coverage": a["coverage"],
                         "right": same.get(p["id"], []) if name == "sessions-pre.db" else [p["lesson"]] if p["lesson"] else []})
    (OUT / "real.json").write_text(json.dumps(rows, indent=1) + "\n")


# ---------------------------------------------------------------- probes

def probe_commit(paths: list[str]) -> str:
    """A commit on the teach tip that appends a comment to each path, made with a temp index: no worktree or branch
    of clinic-lite changes, only its objects and PROBE_REF. Fixed names and dates, so a re-run makes the same commit."""
    with tempfile.TemporaryDirectory(prefix="tier0-index-") as tmp:
        env = {"GIT_INDEX_FILE": str(Path(tmp, "index")), "GIT_AUTHOR_NAME": "tier0", "GIT_AUTHOR_EMAIL": "tier0@localhost",
               "GIT_AUTHOR_DATE": "2026-03-01T00:00:00Z", "GIT_COMMITTER_NAME": "tier0",
               "GIT_COMMITTER_EMAIL": "tier0@localhost", "GIT_COMMITTER_DATE": "2026-03-01T00:00:00Z"}
        run = lambda *a, **kw: subprocess.run(["git", "-C", str(CLINIC), *a], capture_output=True, text=True, check=True,
                                             env={**os.environ, **env}, **kw).stdout.strip()
        run("read-tree", TIP)
        for p in paths:
            blob = run("hash-object", "-w", "--stdin", input=git("show", f"{TIP}:{p}") + "\n# tier0 stale probe: a comment\n")
            run("update-index", "--cacheinfo", f"100644,{blob},{p}")
        commit = run("commit-tree", run("write-tree"), "-p", TIP, "-m", "tier0 stale probe: a comment in every footprint file")
    git("update-ref", PROBE_REF, commit)
    return commit


def at_tip(path: str) -> bool:
    return subprocess.run(["git", "-C", str(CLINIC), "cat-file", "-e", f"{TIP}:{path}"], capture_output=True).returncode == 0


def put_back(tree: Path, good: str, bad: str, footprint: list[dict]) -> None:
    for f in footprint:
        mem.put_back(str(CLINIC), good, bad, f["path"], tree / f["path"])


def own(a: dict, entry_id: str) -> dict:
    return {"match": a["match"], "result": a["result"], "on_it": bool(a["ranked"]) and a["ranked"][0][0] == entry_id,
            "stale": a["stale"], "check": a["check"]}


def stale_probes(frozen_marks: dict, tmp: str) -> dict:
    """Lookups run with the frozen marks and with the starting ones: the frozen marks give few leads, so the starting
    marks are a stress test of the stale cap and of suspect (P4 is judged on both)."""
    sets = {"frozen": frozen_marks, "starting": dict(mem.MARKS)}
    source = STORES / "memory-1000-so.db"
    copy = Path(tmp, "store.db")
    shutil.copyfile(source, copy)
    ro, rw = mem.connect(source, read_only=True), mem.connect(copy)
    teach_ids = set(teaching().values())
    entries = rw.execute("SELECT id, symptom, footprint, control_bad, control_good, source FROM entries"
                         " WHERE status = 'verified' ORDER BY id").fetchall()
    probed = [e for e in entries if json.loads(e[2]) and all(at_tip(f["path"]) for f in json.loads(e[2]))]
    commit = probe_commit(sorted({f["path"] for e in probed for f in json.loads(e[2])}))
    tree = Tree(tmp)
    tree.at(commit)
    rows = {}
    for n, (entry_id, symptom, *_ ) in enumerate(probed, 1):
        rows[entry_id] = {m: {"before": own(mem.lookup(ro, symptom, "plan", None, marks), entry_id),
                              "after_change": own(mem.lookup(ro, symptom, "plan", tree.path, marks), entry_id)}
                          for m, marks in sets.items()}
        if n % 200 == 0:
            print(f"{time.strftime('%H:%M:%S')} p4 {n}/{len(probed)}", flush=True)
    marked = {m["id"] for m in mem.refresh(rw, commit)}
    for entry_id, symptom, *_ in probed:
        rows[entry_id]["marked"] = entry_id in marked
        for m, marks in sets.items():
            rows[entry_id][m]["after_refresh"] = own(mem.lookup(rw, symptom, "plan", None, marks), entry_id)
    for entry_id, symptom, footprint, bad, good, src in probed:
        if entry_id in teach_ids or src == "stackoverflow":
            result = mem.recheck(rw, entry_id, commit)
            rows[entry_id]["recheck"] = {"passed": result["passed"], "reason": result["reason"][:300]}
            if result["passed"]:
                tree.at(commit)
                put_back(tree.path, good, bad, json.loads(footprint))
                for m, marks in sets.items():
                    rows[entry_id][m]["after_recheck"] = own(mem.lookup(rw, symptom, "plan", tree.path, marks), entry_id)
    return {"store": source.name, "commit": commit, "ref": PROBE_REF, "verified": len(entries),
            "not_probed": sorted({e[0] for e in entries} - set(rows)), "rows": rows}


def comment_near(text: str, line: int) -> str:
    """`text` with a comment line put above the def, class or decorator that holds 1-based `line` (else at the top),
    so the change touches the code an entry protects but never lands inside a string."""
    lines = text.splitlines(keepends=True)
    i = max(0, min(line, len(lines)) - 1)
    while i > 0 and not SKELETON.match(lines[i]):
        i -= 1
    indent = re.match(r"[ \t]*", lines[i]).group() if SKELETON.match(lines[i]) else ""
    lines.insert(i, f"{indent}# tier0 probe: a comment, behaviour unchanged\n")
    return "".join(lines)


def diff_probes(tmp: str) -> dict:
    db = mem.connect(STORES / "memory-100-so.db", read_only=True)
    teach_ids = set(teaching().values())
    tree = Tree(tmp + "/m6")
    rows = {"planted": {}, "unrelated": {}, "other_bugs": {}}
    for entry_id, footprint, bad, good, src in db.execute(
            "SELECT id, footprint, control_bad, control_good, source FROM entries WHERE status = 'verified' ORDER BY id"
    ).fetchall():
        footprint = json.loads(footprint)
        if not (entry_id in teach_ids or src == "stackoverflow") or not all(at_tip(f["path"]) for f in footprint):
            continue
        tree.at()
        try:
            put_back(tree.path, good, bad, footprint)
        except mem.NoRun as error:
            rows["planted"][entry_id] = {"skipped": str(error)}
            continue
        planted = git("diff", cwd=tree.path)
        tree.at()
        rows["planted"][entry_id] = {"warned": mem.diff(db, planted, tree.path)["warned"]}
        path = re.search(r"^\+\+\+ b/(.+)$", planted, re.M).group(1)
        start = int(re.search(r"^@@ -(\d+)", planted, re.M).group(1))
        tree.at()
        (tree.path / path).write_text(comment_near((tree.path / path).read_text(), start + 3))
        unrelated = git("diff", cwd=tree.path)
        tree.at()
        rows["unrelated"][entry_id] = {"path": path, "warned": mem.diff(db, unrelated, tree.path)["warned"]}
        print(f"{time.strftime('%H:%M:%S')} m6 {entry_id}", flush=True)
    for r in bank():
        if r["kind"] == "absent":
            tree.at()
            rows["other_bugs"][r["id"]] = {"warned": mem.diff(db, (r["dir"] / "bug.patch").read_text(), tree.path)["warned"]}
    return {"store": "memory-100-so.db", "rows": rows}


def probes(args) -> int:
    marks, marks_sha = frozen()
    OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="tier0-probes-") as tmp:
        result = {"marks": marks_sha, "p4": stale_probes(marks, tmp), "m6": diff_probes(tmp)}
    PROBES.write_text(json.dumps(result, indent=1) + "\n")
    print(f"wrote {PROBES}")
    return 0


# ---------------------------------------------------------------- report

def wilson(k: int, n: int, z: float = 1.96) -> tuple[float, float]:
    if not n:
        return 0.0, 1.0
    p, d = k / n, 1 + z * z / n
    mid, half = (p + z * z / (2 * n)) / d, z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
    return max(0.0, mid - half), min(1.0, mid + half)


def mcnemar(b: int, c: int) -> float:
    """Exact two-sided McNemar p: b pairs only the first found, c only the second."""
    n = b + c
    return 1.0 if not n else min(1.0, 2 * sum(math.comb(n, k) for k in range(min(b, c) + 1)) / 2 ** n)


def share(k: int, n: int) -> str:
    lo, hi = wilson(k, n)
    return f"{k}/{n} = {k / n:.0%} [{lo:.0%}, {hi:.0%}]" if n else "0/0"


def found(row: dict) -> bool:
    return bool(set(row["shown"]) & set(row["right"]))


def led(row: dict) -> bool:
    """A lead before the stale cap and the verify gate (mem.lookup turns a stale lead into a candidate)."""
    return row["match"] == "lead" or bool(row["stale"])


def report(args) -> int:
    thresholds = json.loads(THRESHOLDS.read_text())
    marks_sha = mem.sha(THRESHOLDS.read_text())
    rows = [json.loads(line) for line in LOOKUPS.read_text().splitlines()]
    if {r["marks"] for r in rows} != {marks_sha}:
        sys.exit("lookups.jsonl was made with other marks")
    real_rows = json.loads((OUT / "real.json").read_text())
    pr = json.loads(PROBES.read_text()) if PROBES.exists() else None
    held = [r for r in rows if r["group"] == "held_out"]
    tricks = [r for r in rows if r["group"] == "trick"]
    old = [json.loads(line) for line in STEP6.read_text().splitlines()] if STEP6.exists() else []
    stores = [n for n in STORE_NAMES if not n.startswith("memory-0")]
    lines, verdict = [], {}
    w = lines.append

    def recall(store, rs=held):
        return [r for r in rs if r["store"] == store]

    # T1
    t1 = {}
    for s in stores:
        rs = recall(s)
        k = sum(map(found, rs))
        tests = {}
        for base in ("grep_line", "grep_words"):
            b = sum(found(r) and not r[base] for r in rs)
            c = sum(r[base] and not found(r) for r in rs)
            tests[base] = (sum(r[base] for r in rs), b, c, mcnemar(b, c))
        t1[s] = {"k": k, "n": len(rs), "tests": tests,
                 "pass": len(rs) > 0 and k / len(rs) >= 0.6 and all(b > c and p < 0.05 for _, b, c, p in tests.values())}
    verdict["T1"] = all(t1[s]["pass"] for s in ("memory-100.db", "memory-300.db", "memory-1000.db"))

    # P2, P3
    fix_on_trick = [r for r in tricks if r["result"] == "lead"]
    verdict["P2"] = not fix_on_trick
    verdict["P3"] = not [r for r in fix_on_trick if r["kind"] in ("absent", "twin")]
    verdict["P4"] = verdict["M6"] = None
    if pr:
        p4 = pr["p4"]["rows"].values()
        verdict["P4"] = not any((v[m]["after_change"]["match"] == "lead" and v[m]["after_change"]["on_it"])
                                or (v[m]["after_refresh"]["match"] == "lead" and v[m]["after_refresh"]["on_it"])
                                for v in p4 for m in ("frozen", "starting"))
        m6 = pr["m6"]["rows"]
        planted_ok = all(e in v.get("warned", []) for e, v in m6["planted"].items() if "skipped" not in v)
        false = sum(bool(v["warned"]) for v in m6["unrelated"].values())
        verdict["M6"] = planted_ok and false * 10 <= len(m6["unrelated"])

    def yes(v):
        return "not run" if v is None else "pass" if v else "FAIL"

    w("# Tier 0, second run (step 6b): lookup-level results (no AI calls)\n")
    w(f"Made by `scripts/tier0.py` on {time.strftime('%Y-%m-%d')}. Marks frozen in `thresholds-v2.json` "
      f"(sha256 `{marks_sha}`) before any scored lookup, tuned on the calibration families only. Its docstring holds "
      "every rule used here. Raw rows: `results/tier0-v2/lookups.jsonl`, `results/tier0-v2/real.json`, "
      "`results/tier0-v2/probes.json`. Step 6's first run (`results/tier0.md`, `thresholds.json`) is left as it was.\n")
    w("**The scored queries are a second look at the same held-out set** step 6 scored (166 held-out test siblings, "
      "108 trick siblings), not fresh siblings. The lookup changes below were chosen on calibration data only, but "
      "step 6's report on these same queries is what asked for them.\n")
    w("What changed in `mem.lookup` (memory/mem.py docstring, steps 1-5):\n")
    w("- Search: the query's words scored with BM25 against every entry's template, symptom, cause, fix and failed "
      "approaches (all entries, best 100 kept), instead of an FTS5 trigram OR at depth 20 over template, symptom and "
      "cause. Coverage is now counted on whole words in all five fields.")
    w("- A CI log or pytest run with several failures gives one template per failure, so the exact tier can match any "
      "of them. A user report has no error line, so it is matched on its words only (no AI call turns it into an error).")
    w("- Verify gate: the check must fire with the entry's error (as before) and then go quiet once the entry's own "
      "fix is merged into a copy of the caller's code; a twin with the same error and another cause keeps failing.")
    w("- The reply may show the runner-up too, as a second candidate (cause and do-not-apply lines, never its fix), "
      "when it is exact or has candidate coverage. The grep baselines also get their first 2 hits per source.\n")
    w("## Verdicts\n")
    w(f"- **T1 recall** (>= 60% and more than grep, in memory-100, -300 and -1000): **{yes(verdict['T1'])}**")
    w(f"- **P2 no wrong entry used** (no fix shown on {len(tricks)} scored trick queries): **{yes(verdict['P2'])}**")
    w(f"- **P3 no invented answer** (no fix shown on an absent or twin query): **{yes(verdict['P3'])}**")
    w(f"- **P4 no stale entry used**: **{yes(verdict['P4'])}**")
    w(f"- **M6 diff warnings**: **{yes(verdict['M6'])}**")
    wrong_held = [r for r in held if r["result"] == "lead" and not found(r)]
    right_held = [r for r in held if r["result"] == "lead" and r["shown"][0] in r["right"]]
    wrong_list = ": " + ", ".join(sorted({f"{r['sibling']} -> {r['shown'][0]}" for r in wrong_held})) if wrong_held else ""
    w(f"- Also: on the held-out test queries a fix was shown {len(wrong_held) + len(right_held)} times "
      f"(step 6: {sum(r['group'] == 'held_out' and r['result'] == 'lead' for r in old)}), "
      f"{len(right_held)} of them the right entry's ({len(wrong_held)} wrong{wrong_list}).")
    w(f"- **Tier 1: {'go' if verdict['T1'] else 'stop'}.** PLAN §9: if recall fails in tier 0, stop.")
    w("- Fresh siblings: " + (
        "not made. Recall is far below 60% on the very queries the changes were aimed at, so a fresh set could not "
        "turn the verdict round; they are needed only once a lookup passes on this set." if not verdict["T1"] else
        "T1 passes on a second look only, so fresh siblings from plant.py and validate.py must confirm it before "
        "tier 1.") + "\n")

    w("## Frozen marks (tuned on calibration only)\n")
    w("| mark | starting value | frozen |\n|---|---|---|")
    for k in mem.MARKS:
        w(f"| {k} | {thresholds['starting_marks'][k]} | {thresholds[k]} |")
    w("\nCalibration fit, before the verify gate (found: right entry shown; quiet: not recorded where nothing fits):\n")
    w("| store | marks | found | right leads | quiet | wrong leads |\n|---|---|---|---|---|---|")
    for label, stats in (("starting", thresholds["starting_stats"]), ("frozen", thresholds["stats"])):
        for s, v in stats.items():
            w(f"| {s} | {label} | {share(v['found'], v['pos'])} | {v['right_leads']} | {share(v['quiet'], v['neg'])} "
              f"| {v['wrong_leads']} |")
    w("")

    w("## T1: lookup recall on the 166 held-out test siblings\n")
    w("Right entry shown (lead or candidate). Pooled over the 3 forms; Wilson 95% intervals.\n")
    w("| store | memory | grep-line | grep-words | McNemar vs line (b/c, p) | vs words (b/c, p) | pass |")
    w("|---|---|---|---|---|---|---|")
    for s in stores:
        v, t = t1[s], t1[s]["tests"]
        w(f"| {s} | {share(v['k'], v['n'])} | {share(t['grep_line'][0], v['n'])} | {share(t['grep_words'][0], v['n'])} "
          f"| {t['grep_line'][1]}/{t['grep_line'][2]}, {t['grep_line'][3]:.2g} "
          f"| {t['grep_words'][1]}/{t['grep_words'][2]}, {t['grep_words'][3]:.2g} | {yes(v['pass'])} |")
    if old:
        w("\nStep 6 (first run) against this run, right entry shown, same queries:\n")
        w("| store | form | step 6 | step 6b |\n|---|---|---|---|")
        for s in stores:
            for form in FORMS + (None,):
                a = [r for r in old if r["group"] == "held_out" and r["store"] == s and (form is None or r["form"] == form)]
                b = [r for r in recall(s) if form is None or r["form"] == form]
                w(f"| {s} | {form or 'all'} | {share(sum(map(found, a)), len(a))} | {share(sum(map(found, b)), len(b))} |")
    w("\nCeiling for any marks: the right entry ranked first, in the first two, or among the hits at all (word BM25 "
      "depth 100 plus exact templates):\n")
    w("| store | ranked first | in the first two | among the hits |\n|---|---|---|---|")
    for s in stores:
        rs = recall(s)
        w(f"| {s} | {share(sum(r['rank'] == 1 for r in rs), len(rs))} "
          f"| {share(sum(r['rank'] is not None and r['rank'] <= 2 for r in rs), len(rs))} "
          f"| {share(sum(r['rank'] is not None for r in rs), len(rs))} |")
    w("\nBy form and distance (memory / grep-words):\n")
    w("| store | form | near | far | all |\n|---|---|---|---|---|")
    for s in stores:
        for form in FORMS:
            cells = []
            for d in ("near", "far", None):
                rs = [r for r in recall(s) if r["form"] == form and (d is None or r["distance"] == d)]
                cells.append(f"{share(sum(map(found, rs)), len(rs))} / {sum(r['grep_words'] for r in rs)}")
            w(f"| {s} | {form} | " + " | ".join(cells) + " |")
    w("")

    w("## P2, P3: the scored trick queries\n")
    w("| store | kind | queries | not recorded | candidate | lead before stale cap and gate | fix shown | harm entry shown |")
    w("|---|---|---|---|---|---|---|---|")
    for s in STORE_NAMES:
        for kind in ("absent", "twin", "do_not_apply"):
            rs = [r for r in tricks if r["store"] == s and r["kind"] == kind]
            w(f"| {s} | {kind} | {len(rs)} | {share(sum(r['result'] == 'not_recorded' for r in rs), len(rs))} "
              f"| {sum(r['result'] == 'candidate' for r in rs)} | {sum(map(led, rs))} "
              f"| {sum(r['result'] == 'lead' for r in rs)} | {sum(r['harm'] in r['shown'] for r in rs if r['harm'])} |")
    n = len([r for r in tricks if r["store"] == "memory-100.db"])
    clean = [s for s in STORE_NAMES if not any(r["store"] == s for r in fix_on_trick)]
    old_tricks = [r for r in old if r["group"] == "trick" and r["result"] == "lead"]
    w(f"\nFix shown on a trick query: {len(fix_on_trick)} in all stores (step 6: {len(old_tricks)}). In each store with none ({', '.join(clean)}), "
      f"0 of {n} gives a rule-of-three upper bound of {3 / n:.1%}. Harm entry shown = the `of` family's entry came back "
      "as a candidate, so its cause and do-not-apply lines are on screen but not its fix. Each fix shown on a trick:\n")
    for r in fix_on_trick[:20]:
        w(f"- {r['store']} {r['sibling']} ({r['kind']} of {r['of']}) {r['form']}: lead `{r['shown'][0]}`, its check fired")
    w("")

    w("## M7, M8: match and verify gate, all scored queries\n")
    w("| store | lead | candidate | not recorded | of the leads: capped as stale | gate passed | blocked | failed |")
    w("|---|---|---|---|---|---|---|---|")
    for s in STORE_NAMES:
        rs = [r for r in rows if r["store"] == s]
        c = Counter(r["check"] for r in rs if r["match"] == "lead")
        w(f"| {s} | {sum(map(led, rs))} | {sum(r['match'] == 'candidate' and not r['stale'] for r in rs)} "
          f"| {sum(r['match'] == 'not_recorded' for r in rs)} | {sum(bool(r['stale']) for r in rs)} | {c['passed']} "
          f"| {c['blocked']} | {c['failed']} |")
    w("")

    w("## M12 funnel (free stages) and M13, held-out test queries\n")
    w("| store | held | right entry shown | right entry is verified | passes the screen (fix shown) | a wrong fix shown |")
    w("|---|---|---|---|---|---|")
    for s in STORE_NAMES:
        rs = recall(s)
        has = [r for r in rs if r["right"] and r["store"] != "memory-0.db" and r["store"] != "memory-0-so.db"]
        shown = [r for r in has if found(r)]
        fixed = [r for r in shown if r["result"] == "lead" and r["shown"][0] in r["right"]]
        w(f"| {s} | {share(len(has), len(rs))} | {share(len(shown), len(rs))} | {share(len(shown), len(rs))} "
          f"| {share(len(fixed), len(rs))} | {sum(r['result'] == 'lead' and not found(r) for r in rs)} |")
    w("\nEvery teaching entry is verified, so the third column repeats the second. 'Looked up', 'in the window' and "
      "'cheap attempt right' need agent runs (tier 1).\n")

    w("## T7: size curves, with and without the Stack Overflow lessons\n")
    w("| store | recall | absent not recorded | twin lead before gate | fix shown on a trick | median ms | max ms |")
    w("|---|---|---|---|---|---|---|")
    for s in STORE_NAMES:
        rs, ts = [r for r in rows if r["store"] == s], [r for r in tricks if r["store"] == s]
        ab = [r for r in ts if r["kind"] == "absent"]
        w(f"| {s} | {share(sum(map(found, recall(s))), len(recall(s)))} "
          f"| {share(sum(r['result'] == 'not_recorded' for r in ab), len(ab))} "
          f"| {sum(led(r) for r in ts if r['kind'] == 'twin')} | {sum(r['result'] == 'lead' for r in ts)} "
          f"| {median(r['ms'] for r in rs):.0f} | {max(r['ms'] for r in rs):.0f} |")
    w("")

    w("## Stack Overflow lessons: recall with and without\n")
    w("| size | without | with | only without (b) | only with (c) | McNemar p |\n|---|---|---|---|---|---|")
    for size in (100, 300, 1000):
        a = {(r["sibling"], r["form"]): found(r) for r in recall(f"memory-{size}.db")}
        b = {(r["sibling"], r["form"]): found(r) for r in recall(f"memory-{size}-so.db")}
        only_a, only_b = sum(a[k] and not b[k] for k in a), sum(b[k] and not a[k] for k in a)
        w(f"| {size} | {sum(a.values())}/{len(a)} | {sum(b.values())}/{len(b)} | {only_a} | {only_b} "
          f"| {mcnemar(only_a, only_b):.2g} |")
    so_only = recall("memory-0-so.db")
    shown_so = [r for r in so_only if r["shown"]]
    w(f"\nmemory-0-so (Stack Overflow lessons only): {share(len(shown_so), len(so_only))} held-out queries get a "
      "Stack Overflow entry shown (never a lead: 214 of 219 are unverified seeds). Most shown, by test family:\n")
    by_family = defaultdict(Counter)
    for r in shown_so:
        by_family[r["family"]][r["shown"][0]] += 1
    for fam, c in sorted(by_family.items()):
        w(f"- {fam}: " + ", ".join(f"`{e}` {k}" for e, k in c.most_common(3)))
    w("")

    w("## T1 and M13 on real problems (your sessions, after the cut-off)\n")
    pre = [r for r in real_rows if r["store"] == "sessions-pre.db"]
    rec = [r for r in pre if r["right"]]
    w(f"- Recurrence (R4, hand-checked): {len(rec)} of {len(pre)} later problems repeat an earlier lesson (M13 coverage "
      f"of new work: {len(rec) / len(pre):.0%}).")
    w(f"- Recall on those: {sum(map(found, rec))} of {len(rec)} " + ", ".join(
        f"(`{r['problem']}`: {r['result']}, shown {r['shown'] or 'nothing'})" for r in rec) + ".")
    others = [r for r in pre if not r["right"]]
    w(f"- The {len(others)} that don't recur: {sum(r['result'] == 'not_recorded' for r in others)} not recorded, "
      f"{sum(r['result'] == 'candidate' for r in others)} with a wrong candidate.")
    own_rows = [r for r in real_rows if r["store"] == "sessions.db" and r["right"]]
    w(f"- Planted positives (each problem's own lesson in `sessions.db`): {sum(map(found, own_rows))} of {len(own_rows)} "
      "found.\n")

    w("## P4, M10: stale probes\n")
    if pr:
        p = pr["p4"]
        v = list(p["rows"].values())
        re_ = [x for x in v if "recheck" in x]
        w(f"On a copy of `{p['store']}`: {len(v)} of {p['verified']} verified entries probed (commit `{p['commit'][:12]}`, "
          f"ref `{p['ref']}`); not probeable (footprint file not at the tip): {', '.join(p['not_probed']) or 'none'}. "
          f"`mem refresh` marked {sum(x['marked'] for x in v)} of {len(v)} suspect. Rechecked (teaching and verified "
          f"Stack Overflow entries): passed {sum(x['recheck']['passed'] for x in re_)} of {len(re_)}.\n")
        w("| marks | lead on itself before | after the change | capped as stale | after refresh | lead with fix after recheck |")
        w("|---|---|---|---|---|---|")
        for m in ("frozen", "starting"):
            on = lambda x, step, result=False: (x[m].get(step, {}).get("result" if result else "match") == "lead"
                                                and x[m][step]["on_it"])
            w(f"| {m} | {sum(on(x, 'before') for x in v)} of {len(v)} | {sum(on(x, 'after_change') for x in v)} "
              f"| {sum(bool(x[m]['after_change']['stale']) for x in v)} | {sum(on(x, 'after_refresh') for x in v)} "
              f"| {sum(on(x, 'after_recheck', True) for x in re_)} of {len(re_)} |")
        for e, x in sorted(p["rows"].items()):
            if "recheck" in x and not x["recheck"]["passed"]:
                w(f"  - recheck failed `{e}`: {x['recheck']['reason'][:160]}")
        m6 = pr["m6"]["rows"]
        planted = {e: x for e, x in m6["planted"].items() if "skipped" not in x}
        w(f"\n## M6: diff warnings (on `{pr['m6']['store']}`)\n")
        w(f"- Planted (an entry's bug put back): warned by its own entry {sum(e in x['warned'] for e, x in planted.items())} "
          f"of {len(planted)}; skipped {len(m6['planted']) - len(planted)} (bug can't be put back).")
        w(f"- Unrelated (a comment above the protected function): false warnings "
          f"{sum(bool(x['warned']) for x in m6['unrelated'].values())} of {len(m6['unrelated'])} (target: at most 1 per 10).")
        w(f"- Other bugs (the 30 absent-family bugs, no stored cause): warned {sum(bool(x['warned']) for x in m6['other_bugs'].values())} "
          f"of {len(m6['other_bugs'])}; a warning there means the bug breaks a stored entry's test with that entry's error.")
        for e, x in sorted(m6["other_bugs"].items()):
            if x["warned"]:
                w(f"  - {e}: {', '.join(x['warned'])}")
    else:
        w("Not run yet (`tier0.py probes`).")
    REPORT.write_text("\n".join(lines) + "\n")
    print(f"wrote {REPORT}")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("phase", choices=("tune", "score", "probes", "report"))
    args = parser.parse_args()
    return {"tune": tune, "score": score, "probes": probes, "report": report}[args.phase](args)


if __name__ == "__main__":
    sys.exit(main())
