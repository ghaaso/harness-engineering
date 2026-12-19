"""The lookup (piece 1.1a; J9 steps 1 to 4). Interface in iface.py; NOTES-1.1a.md has it on one page.

    from lookup import Act, lookup
    res = lookup(Act("place", root, now, path="pkg/a.py", range=(1, 40)), store, con)
    res.binding   # delivered whole, first        res.others   # for 1.1b's score and cut
"""
from .iface import (ACT_KINDS, DISTANCES, ENTRY_KINDS, ENTRY_ROUTES, EXACT_HANDLES, HANDLE_KINDS, RARITY, REACH_KINDS,
                    SCORE_FLOOR, SPAN_ROUTES, STATES, Act, Candidate, Entry, Lookup, Manifest, Question, Store, Trace,
                    command_context, holds, is_area, lookup, stem, template)

__all__ = ["ACT_KINDS", "DISTANCES", "ENTRY_KINDS", "ENTRY_ROUTES", "EXACT_HANDLES", "HANDLE_KINDS", "RARITY",
           "REACH_KINDS", "SCORE_FLOOR", "SPAN_ROUTES", "STATES", "Act", "Candidate", "Entry", "Lookup", "Manifest",
           "Question", "Store", "Trace", "command_context", "holds", "is_area", "lookup", "stem", "template"]
