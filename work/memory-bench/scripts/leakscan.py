#!/usr/bin/env -S uv run --quiet --script
# /// script
# requires-python = ">=3.12"
# ///
"""Leak scan (PLAN.md §5, §10): does a store, or the history runs start from, hold a held-out answer?

    scripts/leakscan.py STORE.db ... [--history REPO REVS] [--json FILE]

Held out here means every bank sibling that isn't a teaching sibling (310 today; step 8 keeps 3 per test family
of them), so the scan is stricter than the scored set. For each stored entry the material is what a lookup can show (cause, fix,
do-not-apply lines) plus the lines its control pair's diff adds; for each commit in REVS of REPO (runs start from
`teach`: --history clinic-lite v0..teach), the lines it adds and its message. Symptoms and diff context are v0 code
that every run's checkout holds anyway, so they only count for the test and sibling checks.

A leak, which makes the exit code 1:
    patch     a diff (an entry's control pair, a history commit) has the same `git patch-id --stable` as a held-out
              fix.patch: that sibling's own answer got in
    test      a held-out hidden test's whole text is in an entry, and it isn't also a teaching sibling's own test
    sibling   a held-out sibling's id appears in an entry or a commit message
    shown     what a lookup shows (cause, fix, do-not-apply) holds a test-family held-out fix's added line (20+
              characters, once in v0's code, so that site's answer), and the entry's own control pair doesn't
              restore that same line. Mined and Stack Overflow lessons, with no control pair here, are held to it in full.
Reported, not a leak (PLAN.md §10's overlap report): the bank puts some siblings of different families on the same
line, so a teaching fix can restore a line a held-out sibling's fix also restores ("site" overlap, by kind), and
siblings of one family share idioms (the largest share of a held-out fix's added-line 6-grams one entry holds,
near and far kept apart). "Any overlap is a stop" (PLAN.md §5) is read as these four checks: with n-grams, every
near sibling would stop it.
"""

import argparse
import json
import re
import sqlite3
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
BANK = HERE / "bank"
TOKEN = re.compile(r"\w+|[^\w\s]")
N, MIN_LINE = 6, 20


def v0_lines() -> Counter:
    clinic = HERE / "clinic-lite"
    paths = subprocess.run(["git", "-C", clinic, "ls-tree", "-r", "--name-only", "v0"], capture_output=True, text=True,
                           check=True).stdout.split()
    return Counter(line.strip() for p in paths if p.endswith(".py") for line in subprocess.run(
        ["git", "-C", clinic, "show", f"v0:{p}"], capture_output=True, text=True).stdout.splitlines())


def added(diff: str) -> list[str]:
    return [line[1:].strip() for line in diff.splitlines() if line.startswith("+") and not line.startswith("+++")]


def held_out() -> list[dict]:
    common = v0_lines()
    out = []
    for path in sorted((BANK / "manifest").glob("*.json")):
        family = json.loads(path.read_text())
        for s in family["siblings"]:
            if s["role"] == "teach":
                continue
            folder = BANK / s["dir"]
            fix, test = (folder / "fix.patch").read_text(), (folder / "test_regression.py").read_text()
            lines = added(fix)
            out.append({"id": s["id"], "family": family["family"], "kind": family["kind"], "distance": s["distance"],
                        "fix": fix, "patch_id": patch_id(fix), "test": test,
                        "lines": [a for a in lines if len(a) >= MIN_LINE and common[a] <= 1], "grams": grams(lines)})
    return out


def patch_id(diff: str) -> str | None:
    out = subprocess.run(["git", "patch-id", "--stable"], input=diff, capture_output=True, text=True).stdout.split()
    return out[0] if out else None


def grams(lines: list[str]) -> set[tuple]:
    found = set()
    for line in lines:
        tokens = TOKEN.findall(line)
        found |= {tuple(tokens[i:i + N]) for i in range(len(tokens) - N + 1)}
    return found


def from_store(path: Path) -> list[dict]:
    db = sqlite3.connect(path.resolve().as_uri() + "?mode=ro", uri=True)
    rows = db.execute("SELECT id, symptom, cause, fix, failed_approaches, check_spec, control_bad, control_good,"
                      " provenance FROM entries WHERE status != 'retired'").fetchall()
    out = []
    for entry_id, symptom, cause, fix, failed, spec, bad, good, provenance in rows:
        check = json.loads(spec) if spec else {}
        diff = subprocess.run(["git", "-C", check["repo"], "diff", bad, good], capture_output=True,
                              text=True).stdout if check and bad else ""
        shown = "\n".join([cause, fix] + [f"{a['approach']}: {a['why_failed']}" for a in json.loads(failed)])
        out.append({"where": f"{path.name}:{entry_id}", "diff": diff, "shown": shown, "own": set(added(diff)),
                    "text": "\n".join([shown, *added(diff)]),
                    "all": "\n".join([symptom, provenance, *check.get("files", {}).values(), shown, diff])})
    return out


def from_history(repo: str, revs: str) -> list[dict]:
    out = []
    for commit in subprocess.run(["git", "-C", repo, "rev-list", "--reverse", revs], capture_output=True, text=True,
                                 check=True).stdout.split():
        shown = subprocess.run(["git", "-C", repo, "log", "-1", "--format=%B", commit], capture_output=True, text=True).stdout
        diff = subprocess.run(["git", "-C", repo, "show", "--format=", commit], capture_output=True, text=True).stdout
        out.append({"where": f"{Path(repo).name}@{commit[:12]}", "diff": diff, "shown": "", "own": set(),
                    "text": "\n".join([shown, *added(diff)]), "all": shown})
    return out


def scan(materials: list[dict], held: list[dict], teaching_tests: set[str]) -> tuple[list[dict], list[dict], Counter]:
    leaks, best, sites = [], {}, Counter()
    by_patch = defaultdict(list)
    for h in held:
        by_patch[h["patch_id"]].append(h)
    for m in materials:
        pid = patch_id(m["diff"]) if m["diff"] else None
        for h in by_patch.get(pid, []) if pid else []:
            leaks.append({"kind": "patch", "where": m["where"], "held_out": h["id"]})
        own = grams(m["text"].splitlines())
        for h in held:
            if h["test"].strip() in m["all"] and h["test"].strip() not in teaching_tests:
                leaks.append({"kind": "test", "where": m["where"], "held_out": h["id"]})
            if re.search(rf"\b{re.escape(h['id'])}\b", m["all"]):
                leaks.append({"kind": "sibling", "where": m["where"], "held_out": h["id"]})
            for line in h["lines"]:
                if h["kind"] == "test" and line in m["shown"] and line not in m["own"]:
                    leaks.append({"kind": "shown", "where": m["where"], "held_out": h["id"], "line": line})
                elif line in m["text"]:
                    sites[h["distance"] or h["kind"]] += 1
            if h["grams"]:
                share = len(h["grams"] & own) / len(h["grams"])
                if share > best.get(h["id"], {}).get("share", 0):
                    best[h["id"]] = {"held_out": h["id"], "family": h["family"], "kind": h["kind"],
                                     "distance": h["distance"], "where": m["where"], "share": round(share, 3)}
    return leaks, sorted(best.values(), key=lambda b: -b["share"]), sites


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("stores", nargs="*", type=Path)
    parser.add_argument("--history", nargs=2, metavar=("REPO", "REVS"))
    parser.add_argument("--json", type=Path)
    args = parser.parse_args(argv)
    held = held_out()
    materials = [m for s in args.stores for m in from_store(s)]
    if args.history:
        materials += from_history(*args.history)
    teaching_tests = {(BANK / s["dir"] / "test_regression.py").read_text().strip()
                      for p in (BANK / "manifest").glob("*.json") for s in json.loads(p.read_text())["siblings"]
                      if s["role"] == "teach"}
    leaks, overlap, sites = scan(materials, held, teaching_tests)
    groups = defaultdict(list)
    for o in overlap:
        groups[o["distance"] or o["kind"]].append(o["share"])
    print(f"scanned {len(materials)} entries and commits against {len(held)} held-out siblings: "
          + (f"{len(leaks)} LEAKS" if leaks else "clean"))
    for leak in leaks[:20]:
        print("  LEAK", json.dumps(leak))
    print("  overlap (largest share of a held-out fix's 6-grams one entry holds), by group: " + ", ".join(
        f"{g} n={len(v)} max={max(v):.2f} mean={sum(v) / len(v):.2f}" for g, v in sorted(groups.items())))
    print("  site overlap (a held-out fix's line also restored or shown by an entry or commit), by group: "
          + (", ".join(f"{g} {n}" for g, n in sorted(sites.items())) or "none"))
    for o in overlap[:5]:
        print(f"    {o['share']:.2f} {o['held_out']} ({o['distance'] or o['kind']}) in {o['where']}")
    if args.json:
        args.json.write_text(json.dumps({"held_out": len(held), "materials": len(materials), "leaks": leaks,
                                         "site_overlap": dict(sites), "overlap": overlap}, indent=1) + "\n")
    return 1 if leaks else 0


if __name__ == "__main__":
    sys.exit(main())
