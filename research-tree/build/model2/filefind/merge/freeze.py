"""The frozen lists, written once before the window (plan rows C18, C20; spec M2 points 1 and 3, M5 point 1, M10;
CP 184-189, 269-270).

Two kinds, each a directory written once (an existing one raises) holding the lists as JSON lines and a manifest with
the file's SHA-256; reading checks the hash, so a list changed after it was frozen raises.
- `shortlists/<name>`: the pipeline's lists, one per question: `cut.Shortlist` (budget, tokens, the spans as (file,
  span id, tokens), the dropped files and spans, the files with no span) and the merge that cut it. mb-EVAL and
  mb-ROWS read the spans as (file, span id, tokens).
- `top_lists/<name>`: the graph family's lists, one per question: the first stage's top 200 and top 16 and the source
  of its scores (out of fold k for a training question, the full fit otherwise; `crossfit.top_lists`).
"""
from __future__ import annotations

import hashlib
import json
import os

from .crossfit import TOP_LIST, TOP_READ
from .cut import Shortlist

LISTS, MANIFEST = "lists.jsonl", "MANIFEST.json"


class FreezeError(ValueError):
    """A list that is not written once, or that changed after it was frozen."""


def _write_once(root: str, kind: str, name: str, records: list, meta: dict) -> str:
    d = os.path.join(root, kind, name)
    try:
        os.makedirs(d)
    except FileExistsError:
        raise FreezeError(f"{d} exists: frozen lists are written once") from None
    body = "".join(json.dumps(r, sort_keys=True) + "\n" for r in records).encode("utf-8")
    with open(os.path.join(d, LISTS), "xb") as fh:
        fh.write(body)
    man = {"kind": kind, "name": name, "questions": len(records), "sha256": hashlib.sha256(body).hexdigest(),
           "meta": meta}
    with open(os.path.join(d, MANIFEST), "x", encoding="utf-8") as fh:
        json.dump(man, fh, indent=1, sort_keys=True)
    return d


def _read(root: str, kind: str, name: str) -> tuple:
    d = os.path.join(root, kind, name)
    with open(os.path.join(d, MANIFEST), encoding="utf-8") as fh:
        man = json.load(fh)
    with open(os.path.join(d, LISTS), "rb") as fh:
        body = fh.read()
    if hashlib.sha256(body).hexdigest() != man["sha256"]:
        raise FreezeError(f"{d}: the lists changed after they were frozen (hash differs)")
    recs = [json.loads(line) for line in body.decode("utf-8").splitlines()]
    if len(recs) != man["questions"]:
        raise FreezeError(f"{d}: {len(recs)} lists, the manifest says {man['questions']}")
    return man["meta"], recs


def write_shortlists(root: str, name: str, shortlists: dict, merge: str) -> str:
    recs = []
    for q, sl in sorted(shortlists.items()):
        if q != sl.question_id or sl.tokens > sl.budget or sl.tokens != sum(s[2] for s in sl.spans):
            raise FreezeError(f"{q}: not a shortlist of this question within its budget")
        recs.append({"question_id": q, "budget": sl.budget, "tokens": sl.tokens, "spans": [list(s) for s in sl.spans],
                     "dropped_files": list(sl.dropped_files), "dropped_spans": [list(s) for s in sl.dropped_spans],
                     "no_span_files": list(sl.no_span_files)})
    return _write_once(root, "shortlists", name, recs, {"merge": merge})


def read_shortlists(root: str, name: str) -> tuple:
    meta, recs = _read(root, "shortlists", name)
    out = {r["question_id"]: Shortlist(r["question_id"], r["budget"], tuple(tuple(s) for s in r["spans"]), r["tokens"],
                                       tuple(r["dropped_files"]), tuple(tuple(s) for s in r["dropped_spans"]),
                                       tuple(r["no_span_files"])) for r in recs}
    return meta, out


def write_top_lists(root: str, name: str, lists: dict, stage: str) -> str:
    recs = []
    for q, v in sorted(lists.items()):
        t200, t16 = list(v["top_200"]), list(v["top_16"])
        if len(t200) > TOP_LIST or len(set(t200)) != len(t200) or t16 != t200[:TOP_READ]:
            raise FreezeError(f"{q}: the top {TOP_READ} must be the first files of a top {TOP_LIST} without repeats")
        recs.append({"question_id": q, "top_200": t200, "top_16": t16, "source": v["source"]})
    return _write_once(root, "top_lists", name, recs, {"stage": stage})


def read_top_lists(root: str, name: str) -> tuple:
    meta, recs = _read(root, "top_lists", name)
    return meta, {r["question_id"]: {"top_200": r["top_200"], "top_16": r["top_16"], "source": r["source"]}
                  for r in recs}


def freeze_pipeline(root: str, name: str, merge, tables: dict, lists: dict, cluster_of: dict,
                    budget: int | None = None) -> str:
    """M2 point 1: the merge cuts the frozen shortlists of a group (train, valid, calib; test on the PC afterwards):
    `tables` {question: MergeTable}, `lists` {question: ListInputs}, `cluster_of` {question: cluster}."""
    from .cut import FROZEN_BUDGET
    from .fit import cut_with
    b = FROZEN_BUDGET if budget is None else budget
    return write_shortlists(root, name, {q: cut_with(merge, t, lists[q], cluster_of[q], b)
                                         for q, t in sorted(tables.items())}, merge.name)


def freeze_graph(root: str, name: str, stage: str, cf, tables: dict) -> str:
    """M2 point 3, M10: a first stage's top 200 and top 16, out of fold on the training group, the full fit elsewhere."""
    from .crossfit import top_lists
    return write_top_lists(root, name, top_lists(cf, tables), stage)
