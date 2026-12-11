"""Staying true (PLAN.md §3.5): footprints, `mem refresh` and `mem check`.

An entry's footprint is the files it covers, each with the sha256 it had when the entry was checked.
 - `changed(row, root)`   which footprint files differ from a code copy (a missing file counts as changed).
 - `refresh(...)`         writes a `suspect` event for each entry whose footprint changed; with save=False it
                          only reports, which is what a run does (§3.6: a run's own suspect is never saved).
 - `recheck(...)`         `mem check`: runs one entry's check on a copy. With record=True a conclusive answer
                          writes a `check_passed` event that carries the footprint's new hashes, and that
                          lifts `suspect`.

A check exits 1 where the cause is present, 0 where it is not; any other exit means the check is broken.
"""
from __future__ import annotations

import hashlib
import json
from pathlib import Path

import gate
import store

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
