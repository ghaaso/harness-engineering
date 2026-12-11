"""Staying true (PLAN.md §3.5): `mem refresh`, `mem check`.

An entry's footprint is [{path, sha256}] of the files its check protects, hashed at the good commit.
- footprint_changes: which of those files differ in a copy of the project (a missing file counts as changed).
- refresh: every verified entry whose footprint changed becomes `suspect` (a `suspect` event). With save=False
  it only reports, which is what a run's own lookup does (§3.6): suspect is worked out there, never saved.
- check: re-run one entry's check. It passes when the control pair still flips (bad -> exit 1, good -> exit 0)
  and the check gives a definite answer on the project as it is; then a `check_passed` event re-baselines the
  footprint and a suspect entry is verified again.
"""
from __future__ import annotations

import hashlib
import json
from pathlib import Path

import gate
import store


def _hash_file(repo, rel):
    root = Path(repo).resolve()
    p = (root / rel).resolve()
    if (root != p and root not in p.parents) or not p.is_file():
        return None
    return hashlib.sha256(p.read_bytes()).hexdigest()


def footprint_changes(footprint, repo) -> list:
    """The footprint paths whose file in `repo` differs from the stored hash (or is gone)."""
    items = json.loads(footprint) if isinstance(footprint, str) else (footprint or [])
    return [i["path"] for i in items if _hash_file(repo, i["path"]) != i.get("sha256")]


def refresh(conn, repo, save: bool = False) -> dict:
    """Compare every live entry's footprint with `repo`. Returns {checked, changed: [{id, status, files, saved}]}.
    Only a verified entry can become suspect; the others are reported with saved False."""
    rows = conn.execute("SELECT id, status, footprint FROM entries WHERE status != 'retired' ORDER BY id").fetchall()
    changed = []
    for r in rows:
        files = footprint_changes(r["footprint"], repo)
        if not files:
            continue
        saved = False
        if save and r["status"] == "verified":
            conn.execute("BEGIN IMMEDIATE")
            try:
                store.append_event(conn, r["id"], "suspect", {"files": files}, "mem refresh")
                store.refresh_entry(conn, r["id"])
                conn.execute("COMMIT")
            except BaseException:
                conn.execute("ROLLBACK")
                raise
            saved = True
        changed.append({"id": r["id"], "status": r["status"], "files": files, "saved": saved})
    return {"checked": len(rows), "changed": changed}


def check(conn, entry_id, repo, timeout=600, save: bool = True) -> dict:
    """`mem check ID`: re-run one entry's check. Returns {ok, id, reason, ...}; on ok (and save) the entry has a
    new `check_passed` event with the footprint as it is now, so a suspect entry is verified again."""
    e = conn.execute("SELECT * FROM entries WHERE id = ?", (entry_id,)).fetchone()
    if e is None:
        return {"ok": False, "id": entry_id, "reason": "no such entry"}
    if e["status"] == "retired":
        return {"ok": False, "id": entry_id, "reason": "the entry is retired"}
    if not e["check_cmd"]:
        return {"ok": False, "id": entry_id, "reason": "the entry has no check (an unverified seed)"}
    out = {"id": entry_id, "was": e["status"]}
    if e["control_bad"] and e["control_good"]:
        for name, want in (("control_bad", 1), ("control_good", 0)):
            code, tail = gate.run_check(repo, e[name], e["check_cmd"], timeout)
            if code != want:
                return dict(out, ok=False, reason="the control pair no longer flips: the check gave %s on %s, wanted %s. %s"
                            % (code, name, want, tail.strip()))
    code, tail = gate.run_check_tree(repo, e["check_cmd"], timeout)
    if code not in (0, 1):
        return dict(out, ok=False, reason="the check gave no answer on this project (%s). %s" % (code, tail.strip()))
    out.update(ok=True, tree_exit=code, reason="the control pair flips and the check answers on this project")
    footprint = []
    for item in json.loads(e["footprint"]):
        h = _hash_file(repo, item["path"])
        if h is None:
            return dict(out, ok=False, reason="footprint file %s is not in this project" % item["path"])
        footprint.append({"path": item["path"], "sha256": h})
    if save:
        conn.execute("BEGIN IMMEDIATE")
        try:
            store.append_event(conn, entry_id, "check_passed", {"footprint": footprint, "tree_exit": code}, "mem check")
            store.refresh_entry(conn, entry_id)
            out["now"] = conn.execute("SELECT status FROM entries WHERE id = ?", (entry_id,)).fetchone()[0]
            conn.execute("COMMIT")
        except BaseException:
            conn.execute("ROLLBACK")
            raise
    return out
