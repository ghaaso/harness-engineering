"""Staying true (PLAN.md §3.5): footprints, `mem refresh`, `mem check`, `mem diff`.

An entry's footprint is the files it covers, each with the sha256 it had when the entry was checked.
 - `changed(row, root)`   which footprint files differ from a code copy (a missing file counts as changed).
 - `refresh(...)`         writes a `suspect` event for each entry whose footprint changed; with save=False it
                          only reports, which is what a run does (§3.6: a run's own suspect is never saved).
 - `recheck(...)`         `mem check`: runs one entry's check on a copy. With record=True a conclusive answer
                          writes a `check_passed` event that carries the footprint's new hashes, and that
                          lifts `suspect`.
 - `diff(...)`            `mem diff`: for a patch, warns about each verified entry whose footprint the patch
                          touches and whose check starts to fire on the patched copy.

A check exits 1 where the cause is present, 0 where it is not; any other exit means the check is broken.
"""
from __future__ import annotations

import hashlib
import json
import shutil
import subprocess
import tempfile
from pathlib import Path

import gate
import store

SKIP_DIRS = {".git", ".venv", "__pycache__", ".pytest_cache", "node_modules"}
OUTCOMES = {1: "fires", 0: "quiet"}               # anything else is "broken"


def sha256_file(path: Path):
    try:
        return hashlib.sha256(Path(path).read_bytes()).hexdigest()
    except OSError:
        return None


def footprint(row) -> list:
    try:
        items = json.loads(row["footprint"] or "[]")
    except ValueError:
        return []
    return [i for i in items if isinstance(i, dict) and i.get("path")]


def safe_path(root: Path, rel: str):
    p = Path(rel)
    if p.is_absolute() or ".." in p.parts:
        return None
    return root / p


def changed(row, root) -> list:
    """Footprint paths whose file in `root` differs from the stored hash, or is missing or unreadable."""
    out = []
    for item in footprint(row):
        target = safe_path(Path(root), item["path"])
        have = sha256_file(target) if target is not None else None
        if have is None or have != item.get("sha256"):
            out.append(item["path"])
    return out


def stale_in(workdir):
    """A function row -> changed paths for lookups in a run, or None when there is no copy to compare."""
    if not workdir or not Path(workdir).is_dir():
        return None
    return lambda row: changed(row, workdir)


# --- mem refresh ------------------------------------------------------------------------------------

def refresh(con, root, save: bool = True, actor: str = "mem refresh") -> dict:
    rows = con.execute("SELECT * FROM entries WHERE status <> 'retired' ORDER BY id").fetchall()
    out = {"checked": 0, "unchanged": [], "newly_suspect": [], "already_suspect": [], "no_footprint": [],
           "saved": bool(save)}
    for row in rows:
        if not footprint(row):
            out["no_footprint"].append(row["id"])
            continue
        out["checked"] += 1
        files = changed(row, root)
        if not files:
            out["unchanged"].append(row["id"])
        elif row["status"] == "suspect":
            out["already_suspect"].append(row["id"])
        else:
            out["newly_suspect"].append(row["id"])
            if save:
                store.append(con, row["id"], "suspect", actor, {"changed": files})
    if save and out["newly_suspect"]:
        store.rebuild(con)
    return out


# --- mem check --------------------------------------------------------------------------------------

def run_outcome(cmd, cwd, timeout: int) -> tuple:
    if not cmd or not Path(cwd).is_dir():
        return "broken", None
    try:
        code = gate.run_check(cmd, Path(cwd), timeout)
    except OSError:
        return "broken", None
    return OUTCOMES.get(code, "broken"), code


def recheck(con, entry_id: str, root, timeout: int = 120, record: bool = False, actor: str = "mem check") -> dict:
    """Runs the entry's check on `root`. `fires` or `quiet` means the check still gives an answer on this
    code; `broken` (no check, a timeout, any other exit) does not. With record=True a conclusive answer
    adds `check_passed` with the footprint's current hashes (which ends `suspect`), unless a footprint
    file is gone, which needs a new entry rather than a recheck."""
    row = con.execute("SELECT * FROM entries WHERE id = ?", (entry_id,)).fetchone()
    if row is None:
        raise store.StoreError("no entry %s" % entry_id)
    outcome, code = run_outcome(row["check_cmd"], root, timeout)
    out = {"id": entry_id, "outcome": outcome, "exit": code, "status": row["status"], "recorded": False}
    if not record:
        return out
    if row["status"] == "retired":
        out["reason"] = "retired entries stay retired"
        return out
    if outcome == "broken":
        out["reason"] = "the check gave no answer here, so the entry stays as it was"
        return out
    fresh = []
    for item in footprint(row):
        target = safe_path(Path(root), item["path"])
        digest = sha256_file(target) if target is not None else None
        if digest is None:
            out["reason"] = "footprint file %s is missing here" % item["path"]
            return out
        fresh.append({"path": item["path"], "sha256": digest})
    store.append(con, entry_id, "check_passed", actor, {"workdir_check": outcome, "footprint": fresh})
    store.rebuild(con)
    out["recorded"] = True
    out["status"] = con.execute("SELECT status FROM entries WHERE id = ?", (entry_id,)).fetchone()["status"]
    return out


# --- mem diff ---------------------------------------------------------------------------------------

def patch_paths(text: str) -> list:
    """Every file a unified diff (git or plain) touches, as repository-relative paths."""
    paths = []

    def add(p):
        p = p.strip().split("\t")[0].strip('"')
        if p.startswith(("a/", "b/")):
            p = p[2:]
        if p and p != "/dev/null" and p not in paths:
            paths.append(p)

    for line in text.splitlines():
        if line.startswith("diff --git "):
            parts = line.split()
            if len(parts) >= 4:
                add(parts[2])
                add(parts[3])
        elif line.startswith(("--- ", "+++ ")):
            add(line[4:])
        elif line.startswith(("rename from ", "rename to ", "copy from ", "copy to ")):
            add(line.split(" ", 2)[2])
    return paths


def snapshot(root, dest: Path) -> None:
    """Copies the code under `root` to `dest`, leaving out .git, virtual environments and caches."""
    root = Path(root)
    for src in sorted(root.rglob("*")):
        rel = src.relative_to(root)
        if SKIP_DIRS.intersection(rel.parts):
            continue
        target = dest / rel
        if src.is_symlink():
            continue
        if src.is_dir():
            target.mkdir(parents=True, exist_ok=True)
        elif src.is_file():
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(src, target)


def apply_patch(patch: str, cwd: Path) -> str:
    """Applies the patch (-p1) in `cwd`. Returns "" or the reason it did not apply."""
    done = subprocess.run(["git", "apply", "-p1", "--whitespace=nowarn", "-"], cwd=str(cwd), input=patch,
                          capture_output=True, text=True)
    return "" if done.returncode == 0 else (done.stderr.strip() or "git apply failed")[-300:]


def diff(con, patch: str, root, timeout: int = 120) -> dict:
    """The warnings for one patch. A verified entry warns when the patch touches a footprint file, its check
    fires on the patched copy, and it did not fire on the copy before. Where it fired before already, the
    cause was here first, so it is listed under `already_present` and is not a warning."""
    touched = patch_paths(patch)
    out = {"touched": touched, "considered": 0, "warnings": [], "already_present": [], "unchecked": [],
           "applied": False}
    rows = [r for r in con.execute("SELECT * FROM entries WHERE status = 'verified' ORDER BY id").fetchall()
            if r["check_cmd"] and {i["path"] for i in footprint(r)} & set(touched)]
    out["considered"] = len(rows)
    if not rows:
        return out
    with tempfile.TemporaryDirectory(prefix="mem-diff-") as tmp:
        base, patched = Path(tmp) / "base", Path(tmp) / "patched"
        base.mkdir()
        patched.mkdir()
        snapshot(root, base)
        snapshot(root, patched)
        problem = apply_patch(patch, patched)
        if problem:
            raise store.StoreError("the patch does not apply to %s: %s" % (root, problem))
        out["applied"] = True
        for row in rows:
            hit = sorted({i["path"] for i in footprint(row)} & set(touched))
            after, _ = run_outcome(row["check_cmd"], patched, timeout)
            if after == "quiet":
                continue
            if after == "broken":
                out["unchecked"].append(row["id"])
                continue
            before, _ = run_outcome(row["check_cmd"], base, timeout)
            if before == "fires":
                out["already_present"].append(row["id"])
                continue
            out["warnings"].append({"id": row["id"], "paths": hit, "cause": row["cause"], "fix": row["fix"],
                                    "do_not": [{"approach": a, "why_failed": w} for a, w in _warn(row)]})
    return out


def _warn(row) -> list:
    try:
        items = json.loads(row["failed_approaches"] or "[]")
    except ValueError:
        return []
    return [(str(i.get("approach", "")), str(i.get("why_failed", ""))) for i in items if isinstance(i, dict)]


def diff_text(res: dict) -> str:
    if not res["warnings"]:
        note = "no warning: the patch touches %d file(s) and none of the %d entries covering them fires" % (
            len(res["touched"]), res["considered"]) if res["considered"] else \
            "no warning: the patch touches nothing a stored entry protects"
        return note
    lines = []
    for w in res["warnings"]:
        lines.append("WARNING %s: this change touches %s and the check for a stored cause now fires on the "
                     "result." % (w["id"], ", ".join(w["paths"])))
        lines.append("  cause: " + " ".join(w["cause"].split())[:400])
        lines.append("  stored fix: " + " ".join(w["fix"].split())[:400])
        for d in w["do_not"]:
            lines.append("  do not: %s (why: %s)" % (" ".join(d["approach"].split()),
                                                    " ".join(d["why_failed"].split())))
    return "\n".join(lines)
