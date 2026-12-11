"""Staying true (PLAN.md §3.5): `mem refresh`, `mem check`, `mem diff`.

An entry's footprint is [{path, sha256}] of the files its check protects, hashed at the good commit.
- footprint_changes: which of those files differ in a copy of the project (a missing file counts as changed).
- refresh: every verified entry whose footprint changed becomes `suspect` (a `suspect` event). With save=False
  it only reports, which is what a run's own lookup does (§3.6): suspect is worked out there, never saved.
- check: re-run one entry's check. It passes when the control pair still flips (bad -> exit 1, good -> exit 0)
  and the check gives a definite answer on the project as it is; then a `check_passed` event re-baselines the
  footprint and a suspect entry is verified again.
- diff: apply a patch to a copy of the project; warn for each entry whose footprint the patch touches and whose
  check fires (exit 1, the cause is present) on the result. The project itself is never changed.
"""
from __future__ import annotations

import hashlib
import json
import re
import subprocess
import tempfile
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


def patch_files(patch_text: str) -> list:
    """The files a unified diff touches (old and new names; /dev/null left out)."""
    names = []
    for line in patch_text.splitlines():
        m = re.match(r"(?:---|\+\+\+) (\S+)", line)
        if m and m.group(1) != "/dev/null":
            n = m.group(1)
            n = n[2:] if n[:2] in ("a/", "b/") else n
            if n not in names:
                names.append(n)
    return names


def diff(conn, patch_text: str, repo, timeout=600) -> dict:
    """`mem diff PATCH`: {ok, touched, considered, warnings: [{id, files, check_exit, cause}]}, or
    {ok: False, reason} if the patch does not apply. Entries that have a check, are not retired, and whose
    footprint the patch touches are checked on a patched copy; a check that exits 1 means the change brings
    that cause back."""
    touched = set(patch_files(patch_text))
    rows = [r for r in conn.execute("SELECT * FROM entries WHERE status != 'retired' AND check_cmd IS NOT NULL ORDER BY id")
            if touched & {i["path"] for i in json.loads(r["footprint"])}]
    result = {"ok": True, "touched": sorted(touched), "considered": [r["id"] for r in rows], "warnings": []}
    if not rows:
        return result
    repo = Path(repo)
    with tempfile.TemporaryDirectory(prefix="mem-diff-") as tmp:
        work = Path(tmp) / "work"
        work.mkdir()
        gate._copy_tree(repo, work)
        pf = Path(tmp) / "change.patch"
        pf.write_text(patch_text)
        p = subprocess.run(["git", "apply", "--whitespace=nowarn", str(pf)], cwd=str(work), capture_output=True, text=True)
        if p.returncode:
            return {"ok": False, "reason": "the patch does not apply: %s" % p.stderr.strip()[-300:]}
        for r in rows:
            code, _ = gate.run_check_in(work, repo, r["check_cmd"], timeout)
            if code == 1:
                files = sorted(touched & {i["path"] for i in json.loads(r["footprint"])})
                result["warnings"].append({"id": r["id"], "files": files, "check_exit": 1,
                                           "cause": " ".join(r["cause"].split())[:200]})
            elif code != 0:
                result.setdefault("unanswered", []).append({"id": r["id"], "check_exit": code})
    return result
