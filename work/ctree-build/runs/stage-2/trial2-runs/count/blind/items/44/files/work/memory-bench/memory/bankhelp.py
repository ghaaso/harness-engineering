"""Test helpers: read the family bank (bank/manifest, bank/siblings) and put its teach siblings into a store.

Entries are written straight as events (no check is run), so tier-0 tests need neither Postgres nor a repo."""
from __future__ import annotations

import glob
import json
from pathlib import Path

import mask
import store

BANK = Path(__file__).resolve().parent.parent / "bank"


def manifests() -> dict:
    out = {}
    for f in sorted(glob.glob(str(BANK / "manifest" / "*.json"))):
        m = json.loads(Path(f).read_text())
        out[m["family"]] = m
    return out


def symptom(sibling: dict) -> dict:
    return json.loads((BANK / sibling["dir"] / "symptom.json").read_text())


def teach_sibling(manifest: dict):
    return next((s for s in manifest["siblings"] if s["role"] == "teach"), None)


def add_entry(conn, entry_id, symptom_text, cause, fix, *, check_cmd="exit 1", status="verified", seed=False,
              failed_approaches=(), ambiguous=False, template=None):
    """Record an entry the way `mem add` would have, without running a check."""
    template = template or mask.mask(symptom_text)
    body = dict(symptom=symptom_text, template=template, template_hash=mask.template_hash(template), cause=cause,
                fix=fix, failed_approaches=list(failed_approaches), check_cmd=None if seed else check_cmd,
                footprint=[], author_model="haiku-5-5", seed=int(seed), source="planted", ambiguous=int(ambiguous))
    store.append_event(conn, entry_id, "recorded", body, "test")
    if not seed and status in ("verified", "suspect"):
        store.append_event(conn, entry_id, "check_passed", {}, "test")
        store.append_event(conn, entry_id, "reviewed", {"reviewer": "opus-5-5", "verdict": "upheld"}, "opus-5-5")
    if status == "suspect":
        store.append_event(conn, entry_id, "suspect", {}, "test")
    if status == "retired":
        store.append_event(conn, entry_id, "retired", {}, "test")
    store.refresh_entry(conn, entry_id)


def bank_store(path, kinds=("test", "calibration"), check_cmd="exit 1"):
    """A store holding the teach sibling of every family of the given kinds; returns (conn, {family: entry_id})."""
    conn = store.init(path)
    ids = {}
    for fam, m in manifests().items():
        teach = teach_sibling(m)
        if m["kind"] not in kinds or teach is None:
            continue
        fix = (BANK / teach["dir"] / "fix.patch").read_text()
        failed = [{"approach": "the tempting change below", "why_failed": m["dead_end_why"]}]
        add_entry(conn, teach["id"], symptom(teach)["traceback"], m["cause"], fix, check_cmd=check_cmd,
                  failed_approaches=failed)
        ids[fam] = teach["id"]
    return conn, ids
