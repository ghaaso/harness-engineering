"""The facts line (plan row C25; spec M4, M5 point 3; PD 275-277, 286-289, 439-447): what a reader is told about a
candidate span beside its text, as one line.

PD 288-289 names the facts, in this order: named or not, trace frame, joint changes with each anchor as a count of
that file's changes and the age of the last, link kind and direction to each anchor, votes from similar past changes,
the span's ranks in L and S. The line has two forms (M4), and a third with no references:
- "anchor" (the pipeline): relative to anchors, the spans above the cut at use (pass 2); at training anchors drawn
  from the truth with one wrong anchor in ten (PD 441, `draw_anchors`). The span being judged is never one of its own
  anchors (the row's check): the exclusion is made here, per line, so it holds at training and at use alike;
- "start" (the graph family, M4): relative to the question's own start files in place of anchors;
- "none": pass 1, and the training examples without anchor facts (PD 441).

Read literally, the references are files: joint changes and links are facts of a pair of files (the store's touches and
edges), so an anchor stands in the line as its file, once, in the anchors' order. What is built as the text reads, and
handed back (NOTES.md): the wording, the separators and the number formats (the designs name the facts, not their
words); "named" and "trace frame" taken per file, as M1's start sets are; one wrong anchor in ten read as each anchor
drawn wrong with probability 1/10, in place of a right one.
"""
from __future__ import annotations

import dataclasses

import numpy as np

from filefind.channels.common import channel_ranks
from filefind.stores import DIRECTED, neighbors
from filefind.stores.changes import age_days, file_events

FORMS = ("none", "anchor", "start")
P_WRONG_ANCHOR = 0.1     # PD 441: "anchors drawn from the truth with one wrong anchor in ten"


class FactsError(ValueError):
    pass


@dataclasses.dataclass(frozen=True)
class SpanFacts:
    span_id: str
    file: str
    named: bool              # channel E: the question names the file, by its path or by a symbol of it
    trace_frame: object      # channel E: the depth of the innermost trace frame that names the file, or None
    votes: float             # channel P: the file's vote from similar past changes, 0.0 when it has none
    rank_l: object           # the span's rank in channel L (word search), None when it is not in L's list
    rank_s: object           # the span's rank in channel S (vector search), None when it is not in S's list


@dataclasses.dataclass(frozen=True)
class Tie:
    joint: int               # events (commits that are not merges) that touched both files before the moment
    age_last: object         # days from the last of them to the moment, None when there is none
    links: tuple             # the directed link kinds from the file to the reference (stores.DIRECTED), sorted


@dataclasses.dataclass(frozen=True)
class Anchor:
    span_id: str
    file: str
    right: bool              # at training: drawn from the truth (True) or the wrong anchor in its place (False)


def span_facts(span_file: dict, e_hits, l_hits, s_hits, p_votes: dict) -> dict:
    """{span id: SpanFacts} for every span of `span_file`, from the channels' outputs as mb-CHAN gives them: E's hits
    (EHit: file, kind path|symbol|frame, depth), L's and S's hits (span_id, score; ranked by channel_ranks, M1's rank
    rule), P's votes ({file: vote})."""
    named, frame = set(), {}
    for h in e_hits:
        if h.kind in ("path", "symbol"):
            named.add(h.file)
        elif h.kind == "frame":
            if h.depth is None:
                raise FactsError(f"a trace frame of {h.file} without its depth")
            frame[h.file] = min(frame.get(h.file, h.depth), h.depth)
        else:
            raise FactsError(f"unknown kind of a named item: {h.kind!r}")
    rl = channel_ranks([(h.span_id, h.score) for h in l_hits])
    rs = channel_ranks([(h.span_id, h.score) for h in s_hits])
    return {s: SpanFacts(s, f, f in named, frame.get(f), float(p_votes.get(f, 0.0)), rl.get(s), rs.get(s))
            for s, f in span_file.items()}


def ties(con, pairs, asked_at) -> dict:
    """{(file, reference): Tie} from the question's store (built from the replay cut at its moment): the events that
    touched both paths (stores.changes.file_events; a file with itself: its own events) and the directed link kinds
    whose neighbours of the file hold the reference (stores.neighbors)."""
    if asked_at is None:
        raise FactsError("asked_at is required: every count is a view at the question's moment")
    events: dict = {}

    def ev(path):
        if path not in events:
            events[path] = {sha: t for sha, t, _, _ in file_events(con, path)}
        return events[path]

    out = {}
    for f, r in sorted(set(pairs)):
        a, b = ev(f), ev(r)
        joint = [a[s] for s in a if s in b]
        age = min(age_days(asked_at, t) for t in joint) if joint else None
        links = tuple(k for k in DIRECTED if r in neighbors(con, f, k))
        out[(f, r)] = Tie(len(joint), age, links)
    return out


def _num(x: float) -> str:
    return f"{x:.3g}"


def _rank(r) -> str:
    return "none" if r is None else f"{r:g}"


def render(f: SpanFacts, refs, tie_of, label: str) -> str:
    """The line, in PD 288-289's order; `refs`: the reference files in order; `tie_of`: {(file, ref): Tie}."""
    parts = [f"named {'yes' if f.named else 'no'}",
             f"trace frame {'none' if f.trace_frame is None else f.trace_frame}"]
    for r in refs:
        if (f.file, r) not in tie_of:
            raise FactsError(f"no tie of {f.file} with {r}: compute it with ties() first")
        t = tie_of[(f.file, r)]
        s = f"{label} {r}: {t.joint} joint changes"
        if t.age_last is not None:
            s += f", last {int(t.age_last)} days ago"
        s += ", links " + (" ".join(t.links) if t.links else "none")
        parts.append(s)
    parts.append(f"votes {_num(f.votes)}")
    parts.append(f"rank L {_rank(f.rank_l)}, S {_rank(f.rank_s)}")
    return "; ".join(parts)


class FactsLine:
    """callable(span id) -> its facts line, for one question in one form (the `facts_line` input of mb-ROWS's
    `RowInputs`, and the reader's line at use). `refs`: anchors (Anchor) for "anchor", start files for "start", empty
    for "none". `tie_of` must hold every (span's file, reference file) pair: `needed_pairs` lists them."""

    def __init__(self, facts: dict, tie_of: dict, form: str, refs=()):
        if form not in FORMS:
            raise FactsError(f"form {form!r} is not one of {FORMS}")
        refs = tuple(refs)
        if form == "none" and refs:
            raise FactsError("the form without references takes none")
        if form == "anchor" and not all(isinstance(a, Anchor) for a in refs):
            raise FactsError("the anchor form takes Anchor records (span and file)")
        if form == "start" and not all(isinstance(r, str) for r in refs):
            raise FactsError("the start form takes start files (paths)")
        self.facts, self.tie_of, self.form, self.refs = facts, tie_of, form, refs

    def anchors_of(self, span_id: str) -> tuple:
        """The anchors the line of `span_id` is written against: never the span being judged."""
        if self.form != "anchor":
            return ()
        return tuple(a for a in self.refs if a.span_id != span_id)

    def refs_of(self, span_id: str) -> tuple:
        """The reference files of the line, each once, in order."""
        if self.form == "anchor":
            return tuple(dict.fromkeys(a.file for a in self.anchors_of(span_id)))
        return tuple(dict.fromkeys(self.refs))

    def needed_pairs(self) -> set:
        return {(f.file, r) for s, f in self.facts.items() for r in self.refs_of(s)}

    def __call__(self, span_id: str) -> str:
        if span_id not in self.facts:
            raise FactsError(f"no facts for span {span_id}")
        return render(self.facts[span_id], self.refs_of(span_id), self.tie_of, self.form)


def draw_anchors(truth, wrong_pool, span_file: dict, rng) -> tuple:
    """Training anchors of one question (PD 441): every span of `truth` (its right spans, in the given order) is an
    anchor, except that each is replaced with probability 1/10 by a wrong span drawn uniformly, without replacement,
    from `wrong_pool` (the reader's wrong pool: not right, not of a guarded file, M13 point 1). An empty pool leaves the
    right span (recorded: every Anchor says whether it is right)."""
    if not isinstance(rng, np.random.Generator):
        raise FactsError("rng must be a numpy Generator: every draw is reproduced from its seed")
    truth = list(dict.fromkeys(truth))
    pool = list(dict.fromkeys(wrong_pool))
    both = set(truth) & set(pool)
    if both:
        raise FactsError(f"spans both right and in the wrong pool: {sorted(both)[:3]}")
    out = []
    for s in truth:
        if rng.random() < P_WRONG_ANCHOR and pool:
            w = pool.pop(int(rng.integers(len(pool))))
            out.append(Anchor(w, span_file[w], False))
        else:
            out.append(Anchor(s, span_file[s], True))
    return tuple(out)


def facts_line_for(con, facts: dict, form: str, refs, asked_at) -> FactsLine:
    """The FactsLine of one question with the ties it needs computed from the question's store."""
    probe = FactsLine(facts, {}, form, refs)
    return FactsLine(facts, ties(con, probe.needed_pairs(), asked_at), form, refs)
