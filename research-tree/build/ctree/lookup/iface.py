"""The lookup's interface (piece 1.1a, unit ct-lookup-iface): what 1.1b, 1.2 and 1.4 call and get.

J9 (architecture section 5): one lookup, five steps. 1.1a builds steps 1 to 4 (the question record with the scrubber,
the candidates, the check of each candidate, binding first); 1.1b builds step 5 (score, cut, pack) over `Lookup.others`;
1.2 (the hook) makes an `Act` from a tool call and calls `lookup`; 1.4 builds the store's read side as a `Store`.
The settled starting sizes are VERDICT-0.6 section 3's. See NOTES-1.1a.md for the choices where the design is silent.
"""
from __future__ import annotations

import dataclasses
import datetime as dt
import posixpath
from typing import Iterable, Mapping, Optional, Protocol, Tuple, runtime_checkable

# ---- settled starting sizes (VERDICT-0.6, section 3) ----
RARITY = 0.001      # an identifier is rare when the entries listing it are at most max(1, RARITY * entries) (D4 point 2)
SCORE_FLOOR = None  # D4 point 2's floor of score: never replayed, an unset set point under D10 (review S6)
REACH_KINDS = ("import", "name_unresolved", "use", "test_import", "test_name")  # one hop over the map's five link kinds

# ---- vocabularies ----
ACT_KINDS = ("place", "prompt", "edit", "error", "command")      # J9 step 1: an act at a place, a prompt, an edit, ...
ENTRY_KINDS = ("decision", "finding", "dead_end", "open_question", "convention", "fact", "ruling")  # D3 point 2
ENTRY_KINDS += ("defect", "trap", "do_not_apply", "open_defect", "rule_without_case")  # the store's own, kept (A S1; KS 3.2)
STATES = ("open", "unconfirmed", "settled", "contested", "stale", "superseded", "cold")             # D3 point 4
HANDLE_KINDS = ("ident", "tmpl", "frames", "ctx", "doc_ref", "action", "prose")  # D3 point 3 idents; KS 3.3 handles
EXACT_HANDLES = ("tmpl", "frames", "ctx", "doc_ref", "action")   # matched exactly (KS 4.1 step 2); prose by words
ENTRY_ROUTES = ("place", "area", "reach", "met_before", "ident") + EXACT_HANDLES + ("prose",)
SPAN_ROUTES = ("E", "L", "H", "G", "P")   # mb-CHAN: exact names, words, history, links, similar past changes (words)
DISTANCES = ("place", "neighbour", "beyond")  # D4 point 5: the act's own place, the map's neighbours, beyond


def _rel(p: str, what: str) -> str:
    if not isinstance(p, str) or not p or p.startswith("/") or "\\" in p or ".." in p.split("/"):
        raise ValueError(f"{what} must be a repository-relative POSIX path, got {p!r}")
    return p


def is_area(place: str) -> bool:
    """A place ending in '/' is a folder (an area); '.' is the whole repository; anything else is a file."""
    return place == "." or place.endswith("/")


def holds(place: str, path: str) -> bool:
    """Whether a file `path` lies at or under `place`."""
    return place == "." or place == path or (place.endswith("/") and path.startswith(place))


# ---- what the hook (1.2) hands over ----

@dataclasses.dataclass(frozen=True)
class Manifest:
    """What the window already holds (D5 point 6): entry ids and span stable ids delivered, files read whole or in part.
    Kept by the hook from the transcript (1.2). Nothing it holds is offered again."""
    entries: frozenset = frozenset()
    spans: frozenset = frozenset()
    places: frozenset = frozenset()


@dataclasses.dataclass(frozen=True)
class Act:
    """One act, before it runs, as the hook sees it. Raw: nothing here is scrubbed yet (step 1 does it first).

    kind: ACT_KINDS. root: the repository root, absolute. time: UTC. path: the file the act touches (absolute, or
    relative to root). range: (first, last) lines, both inclusive, or None for the whole file. text: a prompt, an edit's
    new text, an error's output. command: a shell command. cwd: where the command runs."""
    kind: str
    root: str
    time: dt.datetime
    path: Optional[str] = None
    range: Optional[Tuple[int, int]] = None
    text: str = ""
    command: Optional[str] = None
    cwd: Optional[str] = None

    def __post_init__(self):
        if self.kind not in ACT_KINDS:
            raise ValueError(f"act kind must be one of {ACT_KINDS}, not {self.kind!r}")
        if not isinstance(self.root, str) or not self.root.startswith("/"):
            raise ValueError("root must be an absolute path")
        if not isinstance(self.time, dt.datetime) or self.time.utcoffset() != dt.timedelta(0):
            raise ValueError("time must be a timezone-aware UTC datetime")
        if self.range is not None and not (len(self.range) == 2 and 1 <= self.range[0] <= self.range[1]):
            raise ValueError(f"range must be (first, last) with 1 <= first <= last, got {self.range!r}")


# ---- what the store (1.4) holds and answers ----

@dataclasses.dataclass(frozen=True)
class Trace:
    """One item an entry rests on (D4 point 3; KS 3.5): a file by its git blob id (span None), or a span by its stable id
    from `maps.span_ids` and its content hash. The check compares it with the map of the work tree."""
    path: str
    hash: str
    span: Optional[str] = None

    def __post_init__(self):
        _rel(self.path, "trace path")


@dataclasses.dataclass(frozen=True)
class Entry:
    """One claim (D3 point 2). places: its place keys (files, or areas ending in '/'; a ruling's are what it names).
    body_only: a claim that stays inside a body; its reach is its places only, not their users (D4 point 2).
    handles: (kind, value) pairs, kinds in HANDLE_KINDS; ('ident', x) are its identifiers. trace: what it rests on.
    not_when: discriminators (KS 3.3); a match caps the entry below binding and is shown. superseded_by: its successor."""
    id: str
    kind: str
    state: str
    claim: str                      # the headline: the writer's own line
    body: str = ""                  # delivered whole when binding
    places: tuple = ()
    body_only: bool = False
    handles: tuple = ()
    trace: tuple = ()
    not_when: tuple = ()
    superseded_by: Optional[str] = None

    def __post_init__(self):
        if not self.id:
            raise ValueError("an entry needs an id")
        if self.kind not in ENTRY_KINDS:
            raise ValueError(f"entry kind must be one of {ENTRY_KINDS}, not {self.kind!r}")
        if self.state not in STATES:
            raise ValueError(f"entry state must be one of {STATES}, not {self.state!r}")
        for p in self.places:
            _rel(p, "place")
        for h in self.handles:
            if len(h) != 2 or h[0] not in HANDLE_KINDS or not h[1]:
                raise ValueError(f"a handle is (kind in {HANDLE_KINDS}, value), got {h!r}")
        for t in self.trace:
            if not isinstance(t, Trace):
                raise TypeError("trace items must be Trace")

    def values(self, kind: str) -> tuple:
        return tuple(v for k, v in self.handles if k == kind)


@runtime_checkable
class Store(Protocol):
    """The store's read side as the lookup calls it (J9 steps 2 and 3; D3 point 3: several keys, none on top).
    1.4 implements it over the store's file; `lookup.fake_store.FakeStore` is the hand-made stand-in for tests."""

    def count(self) -> int:
        """Entries in the store, every state (the n of the rarity rule)."""

    def at_place(self, place: str) -> frozenset:
        """Ids of the entries with exactly this place key (a file, or an area ending in '/', or '.')."""

    def with_handle(self, kind: str, value: str) -> frozenset:
        """Ids of the entries listing this handle exactly. For kind 'ident' its size is the identifier's df."""

    def by_words(self, text: str, limit: int) -> list:
        """The prose word index (KS 3.3 'prose', 4.1 step 4b): [(id, coverage)] best first, ties by id, coverage > 0
        only; coverage = summed IDF of the query words the entry holds over that of all query words, words the store
        lacks counted at the largest IDF."""

    def get(self, entry_id: str) -> Entry:
        """The entry; KeyError for an id the store does not hold."""


# ---- what the lookup gives (to 1.1b's score and cut, and to 1.2's delivery) ----

@dataclasses.dataclass(frozen=True)
class Question:
    """J9 step 1, the question record, made from a scrubbed act. path and places are repository-relative files of the
    map. idents: the identifiers the identifier route looks up. handles: (kind, value) pairs for the exact handles.
    named: filefind's `Named` items (the code channels' input). Every text field is scrubbed."""
    kind: str
    text: str
    time: dt.datetime
    path: Optional[str] = None
    range: Optional[Tuple[int, int]] = None
    places: tuple = ()
    symbols: frozenset = frozenset()
    idents: frozenset = frozenset()
    handles: tuple = ()
    named: tuple = ()
    command: Optional[str] = None
    manifest: Manifest = Manifest()


@dataclasses.dataclass(frozen=True)
class Candidate:
    """One thing that may be delivered. what: 'entry' or 'span'. id: an entry id or a span's stable id. file: the
    entry's place nearest the act, or the span's file. routes: the routes that brought it (ENTRY_ROUTES or SPAN_ROUTES).
    distance: DISTANCES (D4 point 5). features: numbers for the score (J11 contract input), e.g. 'ident_score',
    'ident_shared', 'coverage', 'E', 'L', 'H', 'G', 'P'. labels: what delivery must show: 'hint' (unconfirmed, or
    brought by identifiers alone), 'contested', 'stale:<path>' (the code under it changed), 'not_when:<text>', 'open',
    'cold'. entry: the Entry, for entries. hash: the span's content hash, for spans."""
    what: str
    id: str
    file: Optional[str]
    routes: frozenset
    distance: str
    features: Mapping = dataclasses.field(default_factory=dict)
    labels: tuple = ()
    entry: Optional[Entry] = None
    hash: Optional[str] = None


@dataclasses.dataclass(frozen=True)
class Lookup:
    """binding: settled entries whose reach holds the act's place (and settled 'met before' entries), checked, in
    delivery order, delivered whole before anything is scored; nothing may rank them away (J9 step 4). others: every
    other checked candidate, for 1.1b's score and cut. dropped: (id, reason) for what the check removed."""
    question: Question
    binding: tuple = ()
    others: tuple = ()
    dropped: tuple = ()


# ---- recipes shared with the store's write side (the same functions stage 0 replayed) ----

def template(error_text: str) -> str:
    """The error template handle ('tmpl'): counts.reader.error_template, as replayed in stage 0."""
    from counts.reader import error_template
    return error_template(error_text or "")


def command_context(command: str) -> str:
    """The command-context handle ('ctx'): the program words of the command (counts.reader.command_words), joined by
    a space, as replayed in stage 0 ('' for none)."""
    from counts.reader import command_words
    return " ".join(command_words(command or ""))


def stem(path: str) -> str:
    """A file's stem, one of an act's identifiers as replayed (counts.replay.stem)."""
    b = posixpath.basename(path)
    return b.split(".", 1)[0] if not b.startswith(".") else b


def lookup(act: Act, store: Store, con, *, tree=None, manifest: Manifest = Manifest(), rarity: float = RARITY,
           score_floor: Optional[float] = SCORE_FLOOR, scrubber=None, code_channels: bool = True) -> Lookup:
    """J9 steps 1 to 4 for one act. con: an open mb-STORES map (sqlite3) the code channels and reach read; tree: the map
    of the work tree the check compares against (default con); scrubber: a `lookup.scrub.Scrubber` (default: from the
    process environment and root's .env files). code_channels False: the store's side alone, no span candidates (the
    hook's cheap path, piece 2.3a). Built in unit ct-lookup-a."""
    from .steps import run
    return run(act, store, con, tree=tree, manifest=manifest, rarity=rarity, score_floor=score_floor,
               scrubber=scrubber, code_channels=code_channels)
