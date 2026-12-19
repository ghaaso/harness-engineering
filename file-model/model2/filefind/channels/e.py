"""Channel E, exact names (plan row C11; PD 110, 226): the question record's `named`, looked up in the span table.

Each named item gives hits, in the record's order:
- a path (`Named.kind == "path"`): one file-level hit, no span (which span stands for a file named whole is not given);
- a symbol: one hit per span that defines it (`Named.spans`), weight 1 / m with m the files that define it (M1's "named
  weight": an identifier defined in m files gives each 1/m);
- a trace frame: the span holding the line (none if module-level code: a file-level hit), weight 1, and its depth.
`depth` counts the in-repository frames from the innermost (1 is innermost), so the caller says which end of the text
is the innermost: `innermost` is "last" (Python, "most recent call last") or "first" (V8); no default.
A span id of the record that is not in the store, or a named file that is not in it, raises.
"""
from __future__ import annotations

from dataclasses import dataclass

from .common import span_files


@dataclass(frozen=True)
class EHit:
    file: str
    span_id: str | None
    kind: str          # path, symbol, frame
    token: str
    weight: float
    depth: int | None  # frames only


def channel_e(con, record, innermost: str) -> list:
    if innermost not in ("first", "last"):
        raise ValueError("innermost must be 'first' or 'last'")
    frames = [n for n in record.named if n.kind == "frame"]
    order = list(reversed(frames)) if innermost == "last" else frames
    depth = {id(n): i + 1 for i, n in enumerate(order)}
    tree = {p for (p,) in con.execute("SELECT path FROM files")}
    span_file = span_files(con, [s for n in record.named for s in n.spans])
    out = []
    for n in record.named:
        for p in n.paths:
            if p not in tree:
                raise KeyError(f"{p} is named but is not a file of this store")
        if n.kind == "path":
            out.append(EHit(n.paths[0], None, "path", n.token, 1.0, None))
        elif n.kind == "symbol":
            for s in n.spans:
                out.append(EHit(span_file[s], s, "symbol", n.token, 1.0 / len(n.paths), None))
        elif n.kind == "frame":
            if n.spans:
                out.extend(EHit(span_file[s], s, "frame", n.token, 1.0, depth[id(n)]) for s in n.spans)
            else:
                out.append(EHit(n.paths[0], None, "frame", n.token, 1.0, depth[id(n)]))
        else:
            raise ValueError(f"unknown kind of a named item: {n.kind!r}")
    return out


def e_file_scores(hits) -> dict:
    """A file's score in the fusion: its largest named weight."""
    out: dict = {}
    for h in hits:
        out[h.file] = max(out.get(h.file, 0.0), h.weight)
    return out
