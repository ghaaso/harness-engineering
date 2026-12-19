"""The split of calib into halves A and B by cluster, within each stratum (spec M12 point 1: A fits the map and fixes
the level, B sets the shift; the two never share a cluster). Made once and stored; every later step reads the file.

Within a stratum the calib clusters are ordered by sha256(seed + "\\x1f" + cluster_id); the first n // 2 go to A,
the rest to B, and in a stratum with an odd count the middle cluster goes to the half named by `odd_to`. The seed and
`odd_to` are required: neither is stated (NOTES.md, "Handed back", point 3).
"""
from __future__ import annotations

import hashlib
import json
import os
from collections import defaultdict

from .costs import CalibError
from .data import HALVES


def split_halves(repos, *, seed: str, odd_to: str) -> dict[str, str]:
    """{cluster_id: "A" | "B"} for the clusters of the repositories whose group is calib."""
    if not isinstance(seed, str) or not seed:
        raise CalibError("seed must be a non-empty string")
    if odd_to not in HALVES:
        raise CalibError(f"odd_to must be one of {HALVES}, got {odd_to!r}")
    stratum_of = {}
    for r in repos:
        if r.group != "calib":
            continue
        if stratum_of.setdefault(r.cluster_id, r.stratum) != r.stratum:
            raise CalibError(f"cluster {r.cluster_id} is in two strata: {stratum_of[r.cluster_id]!r}, {r.stratum!r}")
    if not stratum_of:
        raise CalibError("no repository of group calib")
    by_stratum = defaultdict(list)
    for c, st in stratum_of.items():
        by_stratum[st].append(c)
    out = {}
    for st in sorted(by_stratum):
        cs = sorted(by_stratum[st], key=lambda c: (hashlib.sha256((seed + "\x1f" + c).encode()).hexdigest(), c))
        n_a = len(cs) // 2 + (1 if len(cs) % 2 and odd_to == "A" else 0)
        for i, c in enumerate(cs):
            out[c] = "A" if i < n_a else "B"
    return out


def write_split(path, halves: dict, *, seed: str, odd_to: str) -> str:
    """Writes the split once (refuses an existing file) with its sha256 beside it; returns the sha256."""
    if not halves or not set(halves.values()) <= set(HALVES):
        raise CalibError("halves must map clusters to A or B")
    body = json.dumps({"seed": seed, "odd_to": odd_to, "halves": dict(sorted(halves.items()))}, sort_keys=True,
                      indent=1).encode()
    digest = hashlib.sha256(body).hexdigest()
    try:
        with open(path, "xb") as f:
            f.write(body)
    except FileExistsError:
        raise CalibError(f"{path}: the split is made once; the file exists") from None
    with open(str(path) + ".sha256", "x", encoding="ascii") as f:
        f.write(digest + "\n")
    return digest


def read_split(path) -> dict[str, str]:
    """The stored split, checked against its sha256."""
    with open(path, "rb") as f:
        body = f.read()
    sidecar = str(path) + ".sha256"
    if not os.path.exists(sidecar):
        raise CalibError(f"{path}: no sha256 beside the split")
    with open(sidecar, encoding="ascii") as f:
        want = f.read().strip()
    if hashlib.sha256(body).hexdigest() != want:
        raise CalibError(f"{path}: the split does not match its sha256")
    halves = json.loads(body)["halves"]
    if not set(halves.values()) <= set(HALVES):
        raise CalibError(f"{path}: a cluster outside A and B")
    return halves
