# Field file: the hippocampus and the neocortex as two memory stores (refuter b4b0f003, 2026-12-02)

**Read by me, at passages** (texts under `research-tree/build/teaching/context-tree/`; record of the fetch:
`FETCH-A.md`): O'Reilly and others, *Computational Cognitive Neuroscience*, 5th edition, chapter 7 "Memory", sections
7.2 to 7.3.2 ("CCN"); Kumaran, Hassabis, McClelland 2016, the sections "Summary of the theory", "Replay of
hippocampal memories and interleaved learning" and "Rapid schema-dependent consolidation" ("KHM"). **Not read:**
Squire and others 2015 (fetched; by its headings it is on the time gradients of amnesia); the rest of KHM (inference
and generalisation, the links to machine learning); CCN 7.1 and 7.3.3 onward. Organising principles only.

His words for this field: a fast store in front, a slow store behind; replay of what was surprising or rewarded;
"compact by utility, not by size ratio".

## Mechanisms

**HC1. Two stores with opposite settings, because the two jobs conflict.**
*Function:* keep the particulars of single experiences, and also extract what holds across many.
*How (the connection in the field):* the slow store is "parametric rather than item-based": knowledge sits in shared
connection weights "optimized for the entire domain". Such a store must learn slowly, for two stated reasons: "each
experience represents a single sample", so only a small step per sample estimates the statistics; and "the optimal
adjustment of each connection depends on the values of all of the other connections". Forcing one new item in by
large changes "can severely disrupt the representation of existing knowledge" (catastrophic interference). The fast
store holds items individually in sparse, separated codes, in one exposure. "The functional demands for these two
different kinds of learning are in direct conflict, so the best overall functionality can be achieved by having two
complementary learning systems"; "the things you do to make the generic ... model better at episodic memory actually
interfere with its ability to be a good model of neocortex."
*Rests on:* a slow store whose entries share parameters, so that a fast write damages what is already there.
*Cannot:* the fast store alone "would also be insufficient due to capacity limitations and its limited ability to
generalize"; separated codes "disregard shared structure between experiences". The text's counterexample: people
with exceptional memory for episodes "often suffer from a commensurate difficulty with generalizing".
*Place:* KHM "Summary of the theory"; CCN 7.3 with figures 7.6 and 7.7.
*Without the field's words:* one store takes each event whole and at once, cheaply and without disturbing the
others; a second store holds what is common to many events and is changed in small steps.
*For sessions, this needs:* a slow store whose content is general (rules, the map, what every start loads) and can
be damaged by a hasty write from one episode. A set of notes written by key is not that: one note does not corrupt
another. Of the two reasons only the first carries over as it stands (one episode is one sample).

**HC2. Replay: the fast store re-presents its items to the slow store while idle, many times, mixed with other
material.**
*Function:* lets the slow store take in a new item without losing old ones.
*How:* during rest and sleep the hippocampus reactivates recent experiences, "time compressed by a factor of about
20", which "allows a single event to be replayed many times"; the new item is "interleaved with replay and/or ongoing
exposure to other experiences". Disrupting the events "produces a significant impairment in systems level
consolidation".
*Rests on:* idle time; the item still intact in the fast store when its turn comes.
*Cannot / not settled:* "Which other memories are selected for interleaving ... remains an open question." Measured
reactivation is "relatively weak", and the time gradients are disputed in animal work; the textbook's own verdict is
that consolidation occurs "at least to some extent, in at least some situations".
*Place:* KHM "Replay ..."; CCN 7.3.2.

**HC3. What is replayed is chosen by significance, not by how often or how recently it occurred.**
*Function:* keeps rare but important events from being "swamped by the wealth of typical experiences".
*How:* "replay may be biased towards rewarding events"; the authors' wider hypothesis is that the fast store lets
"the general statistics of the environment ... be circumvented by the reweighting of experiences", by "preferential
storage and/or stabilization" and "preferential replay". What makes an experience significant: "surprising or novel;
high in reward value (either positive or negative) or in ... informational content (e.g. in reducing uncertainty
about the best action to take)". The weight can be set afterwards: episodes "may be retrospectively reweighted if
their significance is enhanced by subsequent events".
*Rests on:* a signal of significance that reaches the store at the event or later; a store of limited capacity, so
that choosing matters.
*Cannot:* the reweighting can run away: "a unique aversive experience may be transformed into a persistent and
dominant representation through a runaway process of repeated reactivation".
*How sure:* the reward bias is reported as evidence; novelty, surprise and information value are the authors'
hypothesis.
*Place:* KHM "Proposed role for hippocampus in circumventing the statistics of the environment".
*Without the field's words:* what is promoted from the fast store to the lasting one is picked by a recorded worth
(it broke an expectation, it was followed by success or failure, it changed what was done next), and the worth may
be assigned after the fact.
*For sessions, this needs:* a worth per stored trace that a program can read (a check that failed or passed after
it, a correction by the owner, a later re-use); a rule against runaway; idle time, which sessions have.

**HC4. What arrives in the slow store is not what left the fast one.**
Consolidated memories "become more 'semanticized' and generalized, integrating with other existing memories, as
compared to the more distinct and crisp pattern separated representations originally encoded". So promotion loses
the particulars by design; they exist only while the fast store keeps them. *Place:* CCN 7.3.2.
*For sessions, this needs:* two questions kept apart: what happened in that episode (fast store, exact), and what is
now known (slow store, general).

**HC5. How fast the slow store takes an item depends on whether it fits what is already there.**
Animals that had slowly learned a set of associations learned new ones of the same kind in one exposure, and these
no longer needed the hippocampus two days later; in an unfamiliar setting no such rapid learning occurred. In the
model, consistent items were learned rapidly "without disrupting existing knowledge", inconsistent ones "much more
slowly and necessitated interleaved training". The authors amend the theory: the slow store's rate is
"prior-knowledge dependent, rather than being slow per se". *Place:* KHM "Rapid schema-dependent consolidation".
*Counterexample this gives:* "new things must wait in the fast store" is false for things that fit.
*For sessions, this needs:* a test of fit between a new finding and what is stored; what fits can be filed at once,
what contradicts needs the slow path (and is exactly what HC3 would mark as significant).

**HC6. Recall uses both stores together, and frequent use moves the load.**
Tasks fall "on a continuum, with varying degrees of dependence on the two learning systems". "If a memory pattern
is reactivated frequently, then these cortical connections can be strong enough to drive reactivation of the full
memory, without the benefit of the hippocampus at all." *Place:* KHM "Joint contribution to task performance"; CCN
7.2.1.

**HC7. Replay also recombines.** It can be initiated far from the current position, "reflect novel shortcut paths by
stitching together components of trajectories", "support look-ahead online planning", and run through places "seen
but never visited". Replay is not only a copy operation. *Place:* KHM "Additional roles of replay".

## Against his wording

"Drops the rest" is not said in the passages read. What they say: the fast store has limited capacity (HC1); see
`FIELD-DENTATE-CA3.md` DG5 for the text that it must forget. "Replays what was surprising or rewarded" is HC3, with
the standing given there.
