"""Channel G, links (plan row C15; PD 114, 226-227): the neighbours of the start files in the stored link edges, each
with its kind and direction. The ten directed kinds of M1 (import, name_unresolved, use, test_import, test_name, each
`_out` from the start file and `_in` to it). folder_sibling and joint_change are not edges (joint change is channel H)."""
from __future__ import annotations

from dataclasses import dataclass

from filefind.stores import DIRECTED, neighbors


@dataclass(frozen=True)
class LinkHit:
    start: str
    neighbor: str
    kind: str    # one of DIRECTED
    n: int       # references found (stores.neighbors)


def channel_g(con, starts) -> list:
    """[LinkHit] sorted by start, kind, neighbor. `starts`: paths of files in the store (else it raises)."""
    tree = {p for (p,) in con.execute("SELECT path FROM files")}
    out = []
    for s in sorted(set(starts)):
        if s not in tree:
            raise KeyError(f"start file {s} is not a file of this store")
        for kind in DIRECTED:
            for nb, n in sorted(neighbors(con, s, kind).items()):
                out.append(LinkHit(s, nb, kind, n))
    return sorted(out, key=lambda h: (h.start, h.kind, h.neighbor))
