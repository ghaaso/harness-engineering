"""Channel H, joint changes (plan row C14; PD 113, 226-229; spec M1 block A and "Channel H").

The weight of a partner file is the canonical kernel summed over the start files and the events that touch both:
    H(p) = sum over start files s and events e that touch s and p of  w_s * (1 / n_e) * 0.5 ** (age_e in days / 365)
the "canonical" column of M1's block A (n_e: paths the event touches, a rename once; events: commits that are not
merges; age: `asked_at` minus committer time, never below zero). The counting is stores.changes.joint_pairs.
`starts` maps each start file to its weight w_s (M1's start sets: 1 for a named path, 1/m for an identifier defined in m
files, 1 for a trace file; the top five files of E, L and S fused by rank come from common.top_files). A start file
that is not a file of the store, or a weight that is not a positive finite number, raises. Partners are files of the
tree (the candidates); a start file may also be a partner of another.
"""
from __future__ import annotations

import math

from filefind.stores import changes


def channel_h(con, starts, asked_at) -> dict:
    """{partner path: weight}, partners in path order."""
    tree = {p for (p,) in con.execute("SELECT path FROM files")}
    for s, w in starts.items():
        if s not in tree:
            raise KeyError(f"start file {s} is not a file of this store")
        if not (isinstance(w, (int, float)) and math.isfinite(w) and w > 0):
            raise ValueError(f"weight of {s} must be a positive finite number, got {w!r}")
    pairs = changes.joint_pairs(con, list(starts), asked_at)
    out: dict = {}
    for (s, p), st in pairs.items():
        if p in tree:
            out[p] = out.get(p, 0.0) + starts[s] * st.kernel
    return dict(sorted(out.items()))
