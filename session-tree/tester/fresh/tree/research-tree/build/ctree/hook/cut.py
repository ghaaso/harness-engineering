"""The read cut to the place (D6 points 1, 5 and 6).

A Read that asks for a whole file (no offset, no limit), of a file the act concerns at one place, is rewritten to the
place's range, and a line says what was left out and how to ask for more. A Read with an offset or a limit is the
session asking past the gate (D6 point 5) and is never cut; it is counted in the log.

The place: the map's spans of the file whose symbols the window has named since the last prompt (the prompt, the tool
inputs, the tool results), and lines of the file a tool result named as `path:line` (a search hit), each widened to the
map's span that holds it. What is never cut (D6 point 6): lines the window changed in the file, and what the entries
delivered at the act point at (a span, or the whole file when an entry rests on the whole file: then nothing is cut).
The map's lines are trusted only when the file on disk is the map's blob; otherwise nothing is cut.
"""
from __future__ import annotations

import hashlib
import re

MIN_LINES = 200       # set point (D6 point 5, not measured yet): files shorter than this are never cut
MAX_SHARE = 0.5       # set point: cut only when the place's range is at most this share of the file
PAD = 3               # lines kept around the place
_IDENT = re.compile(r"[A-Za-z_][A-Za-z0-9_]{2,}")


def blob_id(data: bytes) -> str:
    return hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest()


def _span_lines(con, path):
    """The file's spans by start line, from the map's index (the spans table has no index on file: a query read the
    whole code table, 1 s on the trial map). Their order among equal start lines decides nothing here."""
    from lookup.steps import cached
    return cached(con, "file_spans").get(path, [])


def place_lines(con, path, named, total):
    """[(first, last, why)] for the place in `path` the window's text `named` points at."""
    spans = _span_lines(con, path)
    if not spans:
        return []
    names = {r[0] for r in con.execute("SELECT DISTINCT name FROM symbols WHERE file = ?", (path,))}
    text = "\n".join(named)
    said = set(_IDENT.findall(text)) & names
    out = []
    if said:
        sid = {r[0] for r in con.execute(
            f"SELECT span_id FROM symbols WHERE file = ? AND name IN ({','.join('?' * len(said))})",
            (path, *sorted(said)))}
        out += [(a, b, s) for i, s, k, a, b in spans if i in sid]
    hit = re.compile(r"(?:^|[\s\"'/])" + re.escape(path) + r"[:-](\d+)[:-]", re.M)
    for m in hit.finditer(text):
        n = int(m.group(1))
        if 1 <= n <= total:
            holding = [(a, b) for i, s, k, a, b in spans if a <= n <= b]
            a, b = min(holding, key=lambda x: x[1] - x[0]) if holding else (n, n)
            out.append((a, b, f"line {n}"))
    return out


def plan(con, root, path, named, keep_spans, whole_kept, edits):
    """The cut for a whole-file Read of `path`, or None: {first, last, total, place: [...]}.
    keep_spans: map span stable ids that delivered entries point at; whole_kept: an entry points at the whole file;
    edits: [(first, last)] the window changed."""
    if whole_kept:
        return None
    try:
        with open(f"{root}/{path}", "rb") as f:
            data = f.read()
    except OSError:
        return None
    row = con.execute("SELECT blob FROM files WHERE path = ?", (path,)).fetchone()
    if not row or row[0] != blob_id(data):
        return None           # the map's lines are not this file's lines
    total = data.count(b"\n") + (0 if data.endswith(b"\n") or not data else 1)
    if total < MIN_LINES:
        return None
    place = place_lines(con, path, named, total)
    if not place:
        return None
    keep = [(a, b) for a, b, _ in place] + list(edits or ())
    if keep_spans:
        from lookup.steps import cached   # the map's span ids, read once per map (a whole-table read)
        ids = {stable: sid for sid, (stable, _h) in cached(con, "span_ids").items() if stable.split("#", 1)[0] == path}
        for st in keep_spans:
            if st in ids:
                r = con.execute("SELECT start_line, end_line FROM spans WHERE id = ?", (ids[st],)).fetchone()
                keep.append((r[0], r[1]))
    first = max(1, min(a for a, _ in keep) - PAD)
    last = min(total, max(b for _, b in keep) + PAD)
    if last - first + 1 > MAX_SHARE * total:
        return None
    return {"first": first, "last": last, "total": total,
            "place": sorted({w for _, _, w in place})}


def note(path, c):
    left = []
    if c["first"] > 1:
        left.append(f"1-{c['first'] - 1}")
    if c["last"] < c["total"]:
        left.append(f"{c['last'] + 1}-{c['total']}")
    return (f"ctree: this Read of {path} was cut to lines {c['first']}-{c['last']} of {c['total']}, the place this work"
            f" is at ({', '.join(c['place'])}). Left out: lines {' and '.join(left)}. To read more, call Read again"
            f" with offset and limit (a Read with either is never cut).")
