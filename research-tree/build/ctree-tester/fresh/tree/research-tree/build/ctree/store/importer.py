"""The import of the job's hand-made store (piece 2.3b, unit ct-witness-feed; JOB.md section 7 and section 8 item 8).

    rep = import_store(journal, "store.jsonl", "checks.jsonl")        # {"ids": [...], "witnessed": {...}, "checks": n}

Keeps the ids as given: each id is `ks-<slug>-<6 hex>` and the hex must be the content's hash (the journal's own rule,
so the same entry has the same id in both arms); the slug is read from the given id, so the id is kept whole (the filed record is written whole: Journal.file cuts a slug to four words). All ids
are tested before anything is written. The witness is the body's last sentence, as JOB.md fixes it: "Settled by the
owner's word: <ref>" is a witness by `owner` (a ruling, a decision), "Settled by a check that passed: <ref>" is one
witness by `check`. Each check of the checks file is recorded as proposed; arming is 2.3c's runner. Importing again
writes nothing new. Entries are filed by job "owner", session "import".
"""
from __future__ import annotations

import json
import re

from .journal_iface import Repeat, _when, digest
from .jsonl import StoreError

_END = re.compile(r"Settled by (the owner's word|a check that passed): (.*?)\s*$", re.S)
_ID = re.compile(r"ks-(?P<slug>[a-z0-9-]+)-(?P<hex>[0-9a-f]{6})$")
FIELDS = ("kind", "claim", "body", "places", "body_only", "handles", "trace", "not_when")


def _lines(path):
    with open(path, encoding="utf-8") as f:
        return [json.loads(x) for x in f if x.strip()]


def import_store(journal, store_path, checks_path=None, *, job="owner", session="import", t=None) -> dict:
    rows = _lines(store_path)
    plan = []
    for n, d in enumerate(rows, 1):
        m = _ID.fullmatch(str(d.get("id")))
        if not m or m["hex"] != digest(d)[:6]:
            raise StoreError(f"{store_path} line {n}: id {d.get('id')!r} does not match its content")
        if d.get("superseded_by"):
            raise StoreError(f"{store_path} line {n}: a superseded entry is not imported")
        e = _END.search(d["body"])
        if not e:
            raise StoreError(f"{store_path} line {n}: the body does not end with who settled it")
        plan.append((d, "owner" if e[1].startswith("the owner") else "check", e[2][:300] or "import"))
    out = {"ids": [], "witnessed": {}, "checks": 0}
    for d, by, ref in plan:
        r = {"rec": "filed", "t": _when(t), **{k: d[k] for k in FIELDS}, "job": job, "session": session, "place": None,
             "supersedes": [], "differs": [], "because": "", "entry": d["id"]}
        try:
            journal._put(r)          # the record as Journal.file writes it, with the id as given (its slug is not cut)
        except Repeat:
            pass
        eid = d["id"]
        if not any(w[0] == by for w in journal.marks(eid).witnesses):
            journal.record("witnessed", eid, by=by, ref=ref, t=t)
        out["ids"].append(eid)
        out["witnessed"][eid] = by
    for c in _lines(checks_path) if checks_path else ():
        if c["id"] in out["witnessed"] and journal.marks(c["id"]).act_check != c["act_check"]:
            journal.record("check_proposed", c["id"], check=c["act_check"], t=t)
            out["checks"] += 1
    return out
