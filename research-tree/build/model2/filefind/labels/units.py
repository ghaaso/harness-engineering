"""From carried line ranges to the units that are right (spec M8, point 2, last three sentences).

- A unit (a span, a chunk, a line window) is right when it overlaps a carried range.
- A file's skeleton span is right when a carried range lies outside every definition span.
- A right file whose ranges carry to nothing (a binary file, a change of mode) has its skeleton span or first window
  right, with a flag.

The spans are the parser's (`filefind.parse.Span`), parsed at the question's base commit. A "carried range" here is
one maximal run of base lines from one answer hunk (`CarriedHunk.runs`); "lies outside every definition span" is read
as: overlaps no definition span (see NOTES.md, handed back).
"""
from __future__ import annotations

import dataclasses

from .carry import FLAG_NOTHING, MASKED, RIGHT, FileLabel, LabelError

DEFINITION_KINDS = frozenset({"function", "method", "class", "interface", "enum", "type"})
FLAG_FALLBACK = "fallback"      # the file's ranges carried to nothing: skeleton or first window taken
FLAG_NO_UNIT = "no_unit"        # nothing could be marked: no span overlaps, or no skeleton or window to fall back on


def overlaps(start: int, end: int, ranges) -> bool:
    return any(start <= b and a <= end for a, b in ranges)


@dataclasses.dataclass(frozen=True)
class UnitLabel:
    question_id: str
    path: str
    base_path: str
    status: str            # RIGHT or MASKED, as the file's
    right: tuple           # ids of the right spans, in the spans' order
    flags: tuple


def right_spans(label: FileLabel, spans) -> UnitLabel:
    """The right spans of one rankable file (status right or masked) at its base commit."""
    if label.status not in (RIGHT, MASKED):
        raise LabelError(f"{label.question_id} {label.path}: a {label.status} file has no spans at the base commit")
    for s in spans:
        if s.file != label.base_path:
            raise LabelError(f"span {s.id} is of {s.file}, the file at the base commit is {label.base_path}")
    carried = label.carried
    flags = []
    if FLAG_NOTHING in label.flags or not carried:
        skel = [s for s in spans if s.kind == "skeleton"]
        wins = sorted((s for s in spans if s.kind == "window"), key=lambda s: (s.start_line, s.end_line))
        pick = skel[:1] or wins[:1]
        flags.append(FLAG_FALLBACK)
        if not pick:
            flags.append(FLAG_NO_UNIT)
        return UnitLabel(label.question_id, label.path, label.base_path, label.status, tuple(s.id for s in pick),
                         tuple(sorted(flags)))
    defs = [s for s in spans if s.kind in DEFINITION_KINDS]
    outside = [r for r in carried if not overlaps(r[0], r[1], [(d.start_line, d.end_line) for d in defs])]
    right = []
    for s in spans:
        if s.kind == "skeleton":
            if outside:
                right.append(s.id)
        elif overlaps(s.start_line, s.end_line, carried):
            right.append(s.id)
    if not right:
        flags.append(FLAG_NO_UNIT)
    return UnitLabel(label.question_id, label.path, label.base_path, label.status, tuple(right),
                     tuple(sorted(flags)))


def right_ranges(label: FileLabel, units) -> tuple:
    """For any other unit (a chunk, a window) given as (unit_id, start_line, end_line) at the base commit: the ids of
    those that overlap a carried range (M8 point 5: chunks are labelled later from the stored ranges)."""
    carried = label.carried
    return tuple(u for u, a, b in units if overlaps(a, b, carried))
