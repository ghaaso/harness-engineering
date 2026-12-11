"""`mem refresh` and `mem check` (PLAN.md 3.5), and the run-local suspect test of 3.6.

An entry's footprint is the files its check reads, each with the sha256 taken at control_good.
  changed_paths   the footprint files of a copy that differ from those hashes (a missing file differs)
  refresh         appends a `suspect` event for each live entry whose footprint changed (store opened for writing)
  run_status      the same test for one lookup, in memory only: a run never writes the store (3.6)
  check           runs one entry's check on a copy; with record=True, a check that fires clears `suspect`
                  (a `check_passed` event that also carries the footprint hashes of this copy)
"""
from __future__ import annotations

import hashlib
import json
from pathlib import Path

import store


def _sha(repo, rel):
    """sha256 of a file under `repo`, or None if it is missing or outside the folder."""
    root = Path(repo).resolve()
    f = (root / rel).resolve()
    if root not in f.parents or not f.is_file():
        return None
    return hashlib.sha256(f.read_bytes()).hexdigest()


def changed_paths(footprint, repo):
    """Footprint paths whose file in `repo` differs from the stored hash. Entries with no hash are skipped."""
    if isinstance(footprint, str):
        footprint = json.loads(footprint or "[]")
    out = []
    for f in footprint or []:
        if isinstance(f, dict) and f.get("path") and f.get("sha256") and _sha(repo, f["path"]) != f["sha256"]:
            out.append(f["path"])
    return out


def run_status(entry, repo):
    """The status a lookup works with: a live entry whose footprint changed in the run's copy is suspect.

    Nothing is saved. Without a copy to compare, the stored status stands."""
    if entry["status"] in ("retired", "suspect") or not repo or not Path(repo).is_dir():
        return entry["status"]
    return "suspect" if changed_paths(entry["footprint"], repo) else entry["status"]


def refresh(con, repo, actor="mem refresh", dry_run=False):
    """Compare every live entry's footprint with `repo`. Appends one `suspect` event per entry that changed
    (an entry that is already suspect gets none, so running it twice adds nothing) and rebuilds.
    A dry run writes nothing and works from `entries` as they are (the store may be read-only)."""
    if not repo or not Path(repo).is_dir():
        raise store.StoreError("no folder to compare against: pass --repo")
    if not dry_run:
        store.rebuild(con)
    rows = con.execute("SELECT id, status, footprint FROM entries WHERE status != 'retired' ORDER BY id").fetchall()
    newly, already, unchanged = [], [], 0
    for r in rows:
        paths = changed_paths(r["footprint"], repo)
        if not paths:
            unchanged += 1
        elif r["status"] == "suspect":
            already.append(r["id"])
        else:
            newly.append({"id": r["id"], "changed": paths})
    if newly and not dry_run:
        with con:
            for n in newly:
                store.append_event(con, n["id"], "suspect", actor, {"changed": n["changed"]})
        store.rebuild(con)
    return {"checked": len(rows), "newly_suspect": newly, "already_suspect": already, "unchanged": unchanged,
            "dry_run": dry_run}


def check(con, entry_id, repo, timeout=300, record=False, actor="mem check"):
    """Run one entry's check on `repo`. Outcomes as the verify gate counts them: passed (exit 1, the cause is
    found here), failed (exit 0, quiet), blocked (no check, no copy, a timeout or another exit code).

    With record=True (the store must be open for writing) a passed check on a suspect entry appends
    `check_passed` with this copy's footprint hashes, so the entry is no longer suspect; any other
    outcome leaves it as it is. A quiet check never clears it: it cannot tell "fixed" from "the check no
    longer looks at the right code"."""
    import lookup  # late: lookup imports this module
    row = con.execute("SELECT * FROM entries WHERE id = ?", (entry_id,)).fetchone()
    if row is None:
        raise store.StoreError("no entry %s" % entry_id)
    outcome, reason = lookup.verify(row, repo, timeout)
    res = {"id": entry_id, "outcome": outcome, "reason": reason, "status": row["status"], "recorded": False}
    if record and outcome == "passed" and row["status"] == "suspect":
        fp = []
        for f in json.loads(row["footprint"] or "[]"):
            h = _sha(repo, f["path"])
            fp.append({"path": f["path"], "sha256": h if h else f.get("sha256")})
        with con:
            store.append_event(con, entry_id, "check_passed", actor, {"footprint": fp})
        store.rebuild(con)
        res["recorded"] = True
        res["status"] = con.execute("SELECT status FROM entries WHERE id = ?", (entry_id,)).fetchone()["status"]
    return res
