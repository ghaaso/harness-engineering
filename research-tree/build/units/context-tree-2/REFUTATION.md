# Where the first design is limited and lacking (refuter session b4b0f003, 2026-12-02)

About: `docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` (below "H"; "H D2.7" = its block D2, point 7).
I did not write H, I do not repair it, and I design nothing here.

**Standing.** Nothing was built, run or measured. Every figure below is either quoted from H or is arithmetic on H's
own figures and says so. A point that rests on another field of science says only that an idea is worth
investigating (`METHOD.md` 2.1). Each point names its place in H, what it rests on (field files: `FIELD-*.md`, entry
numbers), and **whose limit it is: the problem's, the platform's, or this design's own.**

**Completed by the second refuter (session 8a680352, Fable, 2026-12-02).** The first refuter stopped with two of the
eight fields unread. I read both in full and added to this file. I changed nothing the first refuter wrote. Every
addition of mine carries the mark **[2nd]**: items 8 and 9 of the short version, one paragraph at the opening of
part B, B7a and B8a, one paragraph under "What H declined", two rows of the table, and a section of my own doubts at
the end. Where the first refuter's text says a field is not read, B7a and B8a now hold the reading. I am as
independent of the design as the first refuter was: I do not repair H and I design nothing.

## The short version

1. **By its own formula H steers the quantity that matters least.** Tokens per call at the best hand-over point are
   F + sqrt(2Rg). H manages *when* a session is replaced, on a curve it calls flat. It leaves F as "the floor", hands
   R to kit v2's loader, and takes g as a measured rate. For the one measured case F is about two thirds of the cost.
2. **H has no access method for knowledge.** Its tree indexes who is responsible for which place. Nothing in it
   shortens what a session has to read to do a place. That reading is R and most of F, the two terms that carry the
   cost.
3. **The buffer-pool picture is carried over without its two critical features.** A database sees every miss, and
   writes a page back unchanged. A session does not know what it is missing, and its write-back is a model's own
   short note.
4. **The first aim, fewer hallucinations, has no mechanism in H,** and H's acts add fresh starts, which its own cited
   counts show as the mistake-prone stretch of a session.
5. **On the weekly meter, which is the limit the owner lives under, H's line is dearer than no line for a session
   that never waits,** by H's own arithmetic, and H does nothing about the two things that are dear there: a cache
   lapse and a fresh start.
6. **The structure stands on three things nobody has measured:** that work is local in the code map's order, that a
   place's future load can be predicted, and all of kit v2.
7. **The session that burns most today, the owner's own long conversation, gets least:** a prepared successor he has
   to move to by hand.
8. **[2nd] H solves its one sizing equation for one unit and takes the smallest unit as given.** The vessel field
   sizes every tier from the cost that governs that tier and fixes the smallest unit first. H's store has six
   places with very different prices of a crossing, priced by one rule, and H's own figures put most of the cost
   in the part it does not size.
9. **[2nd] Every stored thing in H is all or nothing, and the model decides when to open it.** Nothing in H carries
   a statement of how wrong it may be. The tree-code field shows what a bounded summary takes: numbers about the
   content at the node, a tolerance, and a program that runs the test. Its theory holds for answers that are sums.
   For knowledge that is not a sum, the one summary with a guaranteed error is the one that says nothing below it
   bears on the question.

## Part A. H judged as a transfer from database engineering, and against its own figures

**A1. The controlled variable has the least leverage.**
*Where:* H D2.1, D2.3, D2.7; section 2 "What this gives"; D5.12; D9.6.
*What it rests on.* H's cost per call is c(n) = F + g·n/2 + R/n, least at c* = F + sqrt(2Rg). H states the curve is
flat: handing over at half or at twice the best stretch costs "under a tenth". H's replay gives a lower line 22 to
41 % of re-read tokens and 6 to 11 % on the meter, and shows a split "not ... ahead of an earlier compaction at the
same line". Arithmetic on H's figures for the roots (F 169 K, R 2.33 M, g 1.3 to 2.3 K): c* is 247 to 273 K a call, of
which F is 62 to 68 %. Cutting R tenfold (H's own estimate for a batched start) brings c* to 194 to 202 K; bringing F
to the size of a fresh start (80 K) with R unchanged brings it to 158 to 183 K; both together, 105 to 113 K. So the
ranking of levers in H's own model is F, then R, then far behind the timing n. H's eleven blocks spend themselves on
n (the line, the band, the early split, the merge tests, the margin, the keeper). F gets one sentence ("the fixed
start is the floor"), R is handed to kit v2's loader ("a start becomes a switch"), and g is "counted per kind".
And F is not a platform constant: 60 to 90 K of it is the fixed start; the rest (some 80 to 110 K for the roots) is
what the successor read to find its feet, carried on every later call. That is working-set load: the thing an
engine's access methods exist to shrink.
*Whose limit:* the design's. The database field says the same of itself: a checkpoint interval trades normal running
against recovery (FIELD-DATABASE DB7.3) and is a tuning knob, not where an engine's performance comes from; and "if
you were performing frequent replacements, your system became unbearably slow" whatever the policy (DB2.8).

**A2. H's own law says the best tree is no tree.**
*Where:* H D2.7, D9.6, D4 "Refuted if", D9 "Refuted if".
*What it rests on.* H: when a start is nearly free "the best stretch then shrinks toward one place, which is kit
v2's worker", a session that "neither splits nor rolls over". H also says merging "is a small part of the design" if
merges at hand-over prove rare, and that the tree is "a small part of kit v2" if long sessions rarely near their
line. So the more the real lever (a cheap, small start) is pulled, the less the split, the merge, the
redistribution and the keeper have to do. The design's machinery is sized for the case in which its own best move
has failed (D9.6: "the tree matters most exactly where kit v2's own bet is lost").
*Whose limit:* the design's.

**A3. There is no access method for knowledge; the tree is a routing table for ownership.**
*Where:* H section 2 point 1 ("an index over the work, not over storage"); D1 "where the mapping breaks" 7; D5.2,
D5.5, D5.8; D8.7(iii); D11 rows "inverted index", "vector index", "summary table and key filter".
*What it rests on.* A B+ tree's product is a short path from the root to any key and a walk in key order, for data
far larger than memory (DB4.1); split and merge are its upkeep (DB4.2). H keeps the upkeep and has no lookup that is
ever costly: "which session owns place X" is a few ledger rows read by a program. The costly lookup in a session's
life is "what must I know to do this place, and where is it". For that H offers: what the plan names, pointers to
what was read twice, the note kept per place and area, a pointer followed "when the work touches it", and a search
of transcripts for exact text. That is one key (the place), plus a scan by the model at the price of a full window
per call. The field's own warning applies: a tree "cannot ... narrow the search" by anything that is not the leading
part of its key (DB4.1), and the field keeps several access methods because each fails for some question (DB0.8).
A decision, a ruling, a dead end, a symptom, "what else changes when this changes" are not keyed by place.
*Whose limit:* the design's. The owner's words to this session name it: "You want the access method."

**A4. A miss is invisible, and the buffer-pool transfer depends on seeing it.**
*Where:* H D1 (the roles), D5.2 (the ghost list), D5.9, D6.4, D10.10.
*What it rests on.* Every replacement policy, pin, prefetch and ghost list in the field counts accesses and misses,
and the machinery catches every reference to what is not in memory (DB0.4). A model does not fault. When something
it needs is not in its window it goes on: it re-reads if it happens to notice, and otherwise it guesses or redoes.
H's ghost list counts only the first kind ("a successor's re-read is known as a miss on something evicted"). The
second kind is the owner's hallucination, and nothing in H sees it. This is a critical feature missing on the target
side (METHOD 2.2), not a detail. H does establish one tool that could stand where the fault handler stands: a hook
can add up to 10,000 characters to a session at a step boundary (H D10.10). H uses it to tell a session of changed
borders and of changes to what it registered as read (D6.4). It is not used to bring what binds an act to the
session at the moment of the act.
*Whose limit:* the problem's in part (a model cannot be made to fault); the design's in that no substitute for the
fault is designed and the transfer is made as if one existed.

**A5. The write-back is lossy and is done by the model; "one place ahead of the record" overstates it.**
*Where:* H D5.3, D6.2, D6.3, D6 "Rests on" (assumption: "entries in a fixed form hold enough for a successor").
*What it rests on.* An engine writes a dirty page back unchanged; "any kind of lossy compression has to be performed
at the application level" (DB0.5). H cites that sentence to rule out summaries (D5, r6), and then rests its whole
store on a short entry the model writes at each place boundary. A program can check that the entry exists and has
its fields. It cannot check what the entry left out. That is a summary, made more often and in a fixed form. H's
claim that "a window is never more than one place ahead of the record" holds for the fields of the form and for
nothing else; H's own break 4 says a window "also holds understanding". Whether many small notes lose less than one
large summary is an open question that H marks as an assumption and tests in its step 1.
*Whose limit:* the problem's (understanding is not bytes); the design's for the claim and for having no measure of
what an entry loses other than the pilot.

**A6. The first aim has no mechanism, and the acts multiply the stretch H's own counts show as worst.**
*Where:* H section 2 ("The case on hallucinations is not shown by anything on file"); D2.2; D2 "Ruled out" (s4);
section 6.
*What it rests on.* H cites: 1.35 mistakes per 100 calls in the 30 calls after a compaction, 0.58 before, and 0.93
to 1.13 for a fresh start. A fresh start is what every hand-over, split and merged successor produces. A lower line
and splits mean more of them. H notes the conflict in one sentence ("these argue for fewer hand-overs; the
platform's 'context rot' argues for smaller windows") and then sets the line by tokens. Its objective function holds
tokens only; quality enters as a line W_q that "nothing on file shows". By the method's test (METHOD 2.5) split,
merge and hand-over are activities; the mechanism that would turn them into fewer hallucinations in a session is
not stated. The only candidate is "a program-made brief from forced entries carries state better than a
compaction summary", which is A5's open question.
*Whose limit:* the design's. The absence of a count linking mistakes to fill is a fact of the record, not a fault;
choosing the line and the acts without it is the design's choice.

**A7. On the meter the line is misplaced, and the dear events are not managed.**
*Where:* H D2.8, D2 "Why", D10.6, D10.11.
*What it rests on.* H's weights: a cached re-read is about 1 % of a fresh token. Then a cached re-read of a 250 K
window weighs about 2.5 K, which is about what one call's new tokens weigh (g, 1.3 to 2.3 K, fresh). What is dear on
the meter is a lapse of the cache (the whole window written fresh) and a fresh start (H: R_m 169 K). H computes the
meter's own best line at about 430 K for a session that never waits and says its count line "costs about a fifth
more on the meter". It keeps the count line "erring toward quality" while stating that nothing links quality to fill
(A6). And nothing in H works on lapses: no ordering of work to keep a window inside its cache life, no rule for what
sits in the stable front of a window and what in its changing tail, beyond copying a loaded prefix.
*Whose limit:* the design's. The cache rules themselves are the platform's.

**A8. "No pruning in place" is taken as a fact of the platform; part of it is a fact of an unbuilt architecture.**
*Where:* H D10.1, D10.3, D10.9; D5.1; D11 "Why".
*What it rests on.* H establishes that a program can remove nothing item by item from a running interactive
session, and also that on the interface where a program runs its own loop old tool results can be cleared by rule,
compaction can be steered, and a memory directory exists (D10.3). It then closes that door because "kit v2 runs no
worker through the API", and marks as an unread assumption whether the session kit carries those controls. Kit v2 is
not built, and the owner's words on it are "we can't really be sure of what to be considering and what to be not".
So the sentence that shapes the whole design ("a window never falls", H section 5 point 4) is in part the platform's
limit and in part a choice inherited from a document. The owner's picture (sessions that become small again, and
then merge) is declared impossible on that ground; H D4.7 turns his 100 K into "the size of a merged start".
A second door H leaves almost shut: work done in a child window returns only its result to the parent (H D1, m1;
D5.6). H uses that for large one-off reads only.
*Whose limit:* the platform's for interactive sessions; the design's for treating the rest as closed. To be checked
by the designer in the saved platform pages before anything is built on either reading (count first: H lists the
pages it did not read).

**A9. The order of the keys is the code's order, and locality in that order is not measured.**
*Where:* H D1 (keys; "Refuted if"), D3.2, D3 "Refuted if" (2).
*What it rests on.* The field has two goals; the second is to keep "pages that are used together often" close
(DB0.7), and its one mechanism in the course is order by the key of a clustered index. H takes kit v2's code map as
that order. A change to software often crosses the map (an interface, its users, its tests). H knows it: locality
is its own "count first", and "if most [reads] cross ... the keys become plan items". The measure of what is
touched together exists in H (registered reads) and is used only to choose among borders near the median of the
load. The field's stated aim for a partitioning is "to maximize single-node transactions" (DB8.1): coupling is the
objective there, and a tie-breaker in H. State that crosses ranges "goes to neither side" (D3.2), so both sides read
it.
*Whose limit:* the design's (one order, chosen before the count).

**A10. A tree splits on an exact overflow at a trivial price; H has to predict.**
*Where:* H D3.1(a), D3.9, D4.6, D8.2; D3 "Rests on" (assumption) and "Refuted if" (3).
*What it rests on.* A node's fill is known to the byte and a split copies entries (DB4.2). H's early split,
admission, redistribution, merge tests and packing margin all need the calls a place will still take. H marks that
as an assumption with nothing measured. Work on code has a long tail (one place can take many times the usual
calls). A margin set from a high quantile then packs sessions lightly, which buys more starts, each costing R; a
low margin overflows into roll-overs. Either way the design leans on a forecast where the source mechanism needed
none.
*Whose limit:* the problem's (the future is not known); the design's for resting five acts on it.

**A11. The workload is never characterised.**
*Where:* H D2 "Rests on" (count first), D5, section 6 step 0.
*What it rests on.* In the field every size and policy follows from the workload and the medium (DB0.2), and whether
any policy pays follows from the miss cost and the locality of the reference stream (DB0.3). H plans to count F, g,
R and misses. It does not plan to count what a window is made of by use: how much of a full window is ever referred
to again, how large the set is that a stretch of work keeps touching. That number decides whether a window in range
is reachable at all and how small a start can be. The course material itself is thin here (FIELD-DATABASE section
9: no working-set model), and H inherits the gap; its "thrashing" is read off hand-over frequency after the fact.
*Whose limit:* the design's and the material's.

**A12. Many rows of the mechanism table rename; they do not transfer.**
*Where:* H D11.
*What it rests on.* A transfer needs the connection in the source between the mechanism and its benefit, and the
features that connection depends on (METHOD 2.2). Most "yes" rows give a likeness of role and a pointer to a block.
Examples: "balance ... holds by construction"; "partial index: only sessions that can reach the line are managed";
"scan sharing: one loaded prefix"; "I/O scheduling: the dispatcher's order"; "inverted index: search of transcripts".
These name parts kit v2 or common practice already has. "Node size by storage medium → the best range by the price
of a start" joins two different reasons: a node is sized so that fewer, larger reads reach a key; H's range comes
from a renewal trade. The rows that would change what a call reads are the "no" rows, and they fall to three stated
facts, the first of which is A8's.
*Whose limit:* the design's.

**A13. Nothing of it can run before kit v2 exists, and the largest present cost is outside its reach.**
*Where:* H D9.5, section 6 (steps), D8.5; `research-tree/build/CONTEXT-TREE-STATE.md`, log.
*What it rests on.* H assumes kit v2's ledger, map, dispatcher, loader, guards and registered reads; its pilot rides
on kit v2's test steps. The record of the design step itself says where tokens go today: the top session spent
18.67 M, "mostly re-reads of its own window at 250-340K (the problem this design is for)". For that kind of session
H offers a successor prepared in the background that he moves to "in one step"; "the keeper cannot move him". That is
today's hand-over with a better note.
*Whose limit:* the platform's (a person's conversation cannot be moved by a program) and the design's (no relief
inside a conversation is looked for; see A8's second door).

## What stands (so that the next design does not throw it out)

- The parent as a program, the fence by epoch, the commit before any session is told: sound readings of DB8.5 and
  DB7.1. They are mostly kit v2's.
- Forcing what was learned to the record at boundaries instead of at the end: the reasoning from non-determinism is
  the field's own (DB7.2: logging the operation fails where re-execution differs).
- No merge on fill: a correct reading of DB4.3, and of which way the cost runs for a small window.
- The platform facts for interactive sessions, as far as the pages were read.
- Its plain statement of what it does not claim. Points A1, A2, A6 and A7 use its own sentences.

## Part B. What his eight fields show that H lacks

**Standing of this part.** Six fields were read at passages (their files say which); **two were not read at all:
the blood-vessel tree and the Barnes-Hut tree** (B7, B8). For those two this part says only what H holds, which I
did read. A field shows that a function is served somewhere by a mechanism; it does not show that the mechanism
would work for sessions (`METHOD.md` 2.1, 2.2). Each point gives the features that would have to hold.

**In short.** H has one of everything: one key order, one address per thing, one store organised one way, one
resolution, selection by plan and by count. The six fields read each keep something H has no place for:
(1) four of them run a store of fixed capacity in which what stays is chosen by worth or by competition (HC3, MB3,
IM2 to IM4, DG5); H has a budget only at a start, filled by plan and frequency. (2) Three retrieve by likeness or
from a part, with the error priced (DG4, MB5 and MB6, IM1 and IM3); H retrieves by exact key or exact text.
(3) Two keep two organisations side by side because one cannot serve both needs (HC1, CH2). (4) Two guard what
enters the store (IM5, IM6, DG1 to DG3); H checks an entry's form. And each field names a failure that comes with
its mechanism (GC5, DG6, CH3, MB4, IM5, HC3's runaway): a design that takes the mechanism takes the failure.

**[2nd] The two fields read afterwards add two more.** (5) One derives the size of every level from the cost that
governs that level, starting from a smallest unit fixed by its job (VB3 to VB5); H has the form of that derivation
once, for the length of a session, and takes its smallest unit as given. (6) The other keeps one stored tree that
answers each asker at the fineness that asker needs, by a test on stored numbers that bounds the error (BH3, BH4);
H's stored things have two states, a one-line prefix and the whole. Both fields also name their failures: a
junction rule that looks optimal and is not (VB3); a local signal that misleads where the flow is disturbed (VB6);
a test blind to content, with an unbounded worst case (BH4).

**B1. Grid cells: no counterpart.**
*The field:* a few independent wrap-around codes name one point in a huge space; no code is the top one; an update
adds to each code separately and never ripples (FIELD-GRID-CELLS GC2 to GC4). *Its price:* nearness is lost; it
answers "which one", not "what is near" (GC5).
*H:* every thing has one address, a path box / area / place in one hierarchy (H D1 "where the mapping breaks" 8); a
change of structure is a commit that rewrites entries (H D6.8). H's table of mechanisms has no row for a code of
this kind; its nearest rows are hashing, set aside because it would "destroy locality" (H D11), which is the
field's own GC5.
*Would need:* GC's last section. *Whose limit:* the design's (never considered), and the material's
(FIELD-DATABASE section 9: the lecture on hash tables was not among the files).

**B2. Hippocampus and cortex: two tiers exist in H, the principle of selection does not.**
*The field:* what is promoted from the fast store to the lasting one is chosen by significance, "statistically
unusual but significant", and the weight can be set after the fact; promotion happens in idle time, by repeated
re-presentation mixed with other material; what arrives is general, not particular; how fast an item is taken in
depends on whether it fits what is known (FIELD-HIPPOCAMPUS-CORTEX HC2 to HC5).
*H:* entries per visit are merged by program "into one current note, the latest value winning" (H D8.7 iii): the
field's fast and slow tiers, joined by recency. What a start carries is what the plan names and what was read at
least twice (H D5.2): selection by count, which HC3 names as the thing significance overrides. Idle time is used to
prepare starts (H D8.5, D8.7 iv), not to go over what was learned. The statistics kept for the next job are rates
(H D8.7 v), not content. The principle appears once in H, by hand: the PC's facts go into the fixed start "because
a miss on them was measured; anything else has to earn its place the same way" (H D5.12).
*Would need:* a worth per stored trace that a program can read, and a guard against runaway (HC3). One of the
field's two reasons for having two stores does not carry over to notes kept by key (HC1).
*Whose limit:* the design's.

**B3. Dentate gyrus and CA3: no recall from a part, and the merge rule is the opposite of separation.**
*The field:* a step on the way in keeps similar items apart; a different path recalls a whole item from any
sufficient part of it, "content addressable", where a pointer "has no relationship to the actual content"; capacity
is limited and failure past it is abrupt; keeping apart and completing pull against each other, with two named
failures (FIELD-DENTATE-CA3 DG1 to DG6).
*H:* a stored thing is reached by its pointer, by its place, or by "search of transcripts and the record for exact
text" (H D5.5, D11); a vector index is set aside as "none now: it needs a trained part" (H D11), a rule inherited
from kit v2. Two findings on one place are merged with "the latest value winning" (H D8.7 iii): a collision is
settled by overwriting. A session that does not know the key of what it needs has no way to it, which is A4's
invisible miss seen from the store's side.
*Would need:* items reachable from a partial description, a stated capacity, a rule for what leaves, and an answer
to wrong recall (DG4 to DG6). The field's mechanism is association formed at storing among the parts of one item;
whether that needs a trained part is for the designer to settle, not assumed here.
*Whose limit:* the design's; the constraint it cites is an unbuilt kit's.

**B4. Mushroom body: a budget exists at a start; nothing competes, and nothing caps what enters a running window.**
*The field:* for each input a fixed small share of all entries is set, those that match it best, enforced over the
whole population by one feedback; the share is placed between too dense (false triggers) and too sparse (the same
thing not recognised twice); overlap is kept because it carries likeness; a filter says "met before", graded by
likeness and time (FIELD-MUSHROOM-BODY MB3 to MB6).
*H:* "the carry list is ranked and cut at a budget, pinned items first" (H D5.10): a cap, once per start, on a
fixed ranking, not a competition against the present need. During a session nothing limits what a call adds: the
window is append-only and g is "counted per kind" (H D2, D10.1); only a large one-off read is sent round (H D5.6).
The filter H mentions is a plain one over a closed session's reads, "in part, count first" (H D11).
*Whose limit:* the design's for the selection; the platform's for the running window as far as A8 holds.

**B5. Chromatin: the field cuts both ways, and H holds one of its two organisers.**
*The field:* the base order gives most locality for free (FIELD-CHROMATIN CH1), which supports starting from a map
*if* use is local in it. On top of it two organisers work and compete: grouping by current state of use,
self-assembling, and grouping by fixed marks along the base order (CH2). A misplaced border does harm (CH3).
Grouping shifts the odds of meeting about two-fold, no more (CH4). And a hierarchy read off a coarse co-use map
can be an artefact of the binning (CH5).
*H:* ranges with borders in the code map's order: the second organiser only. Registered reads, H's co-use measure,
choose among borders near the median of the load (H D3.2); nothing groups by what is in use now. H's box / area /
place levels come from kit v2's map, before any co-use count (A9). H does have the answer to CH3 after the fact: "a
wrong split is merged" (H D4.5).
*Whose limit:* the design's.

**B6. Immune repertoire: H prices one kind of miss; it does not guard what enters the store, and a single entry is
trusted.**
*The field:* a fixed budget of entries is allocated against misses priced by frequency times severity and by
delay; with broad matching the best set is few entries spaced apart, near-duplicates being waste, and competition
among entries reaches that set without a planner (FIELD-IMMUNE IM2 to IM4). Every new entry is tested from both
sides, useless or dangerous, and the test is known to leak, so a second guard at the moment of use asks for several
independent entries to agree (IM5, IM6). Entries that hit are rewritten in rounds under selection that must be
neither too hard nor too soft (IM7).
*H:* the rule "inline or pointer" (H D5.9) is a true counterpart in kind: it prices a miss against the cost of
carrying. But the miss it prices is a re-read, with p from the ghost list (A4); the miss the field prices, harm from
acting without the item, rare and severe included, has no term. H's check on an entry is its form: "fields a
program can check" (H D11; D6.2). Nothing tests an entry against what is already known before it is carried to
every successor; with "the latest value winning", a wrong entry replaces a right one. Nothing asks for a second
witness. Notes are merged, never improved by use.
*Whose limit:* the design's. This bears directly on the first aim: H moves the risk from a late summary to an
unchecked note.

**B7. Blood-vessel branching: field not read.** *H, read:* sizes do differ by kind in H: "a line per kind of
session", "the range follows the price of a start", a fixed start cut per kind (H D2.7, D5.12). But H's tree has
one tier of sessions under a program; there are no tiers of different width to size, and nothing in H sizes a
level from what crossing it costs (the hop between a session and the record, between the record and a search, are
not priced apart). Whether the field supports more than that is open until it is read
(`FIELD-CIRCULATORY-BRANCHING.md`, including a point about his wording to check at the source).

**B7a. [2nd] Blood-vessel branching, read in full (`FIELD-CIRCULATORY-BRANCHING.md`): H has the field's form once,
for one unit; the smallest unit is taken as given and the store's tiers are not priced apart.**
*The field:* a branch is sized from the load it carries, where a cost that falls with size meets one that rises
(VB3). Which costs govern differs along the tree, and the sizing rule changes with them, in a step (VB5). The
smallest unit is fixed first, by its job, and the tree is derived from it; depth grows as the logarithm of the
number of smallest units, with the same number of daughters at every level (VB4). The cost of passing sits in the
small tiers and the cost of holding in the large ones; an adjustment pays in proportion to its tier's share, and
regulation is done in the tier with the largest share (VB2). Each branch reaches its size from one local signal,
which is the optimum under one cost law and not under another (VB6).
*H, point by point.*
(a) *H holds the field's central form, once.* D2's cost per call, F + g·n/2 + R/n, is VB3's balance: a part that
rises with the size of the unit against a part that falls, with a flat curve around the best point. D2.7 states
the dependence on the medium ("the line follows the price of a start"). So H has more than "sizes per kind": it
has the derivation. It applies it to one unit, the length of a session, and to nothing else.
(b) *The smallest unit is taken, not derived.* The field starts from what the terminal unit needs and derives
everything above it (VB4). H takes its smallest unit from kit v2 ("a short worker per place") and its start as
"the floor" (H D5.12). What one act on one place needs in front of it is never asked. This is A1 and A11 seen from
this field. I redid A1's arithmetic on H D2.1's figures: F is 169 K of a best cost of 247 to 273 K a call, 62 to
68 %. That is the quantity the field's method would fix first.
(c) *The store has tiers; H prices one crossing.* Between an act and what it needs to know, H names six places
with different prices: the window (every item re-read on every call: H D1, break 3); the loaded prefix (read from
cache: H D10.6, D10.11); the record reached by pointer (one more call at the window's size: H D5.9); a search of
closed transcripts (H D5.5); a question to a closed session (one call at the old window: H D5.11); and a read done
by a helper that returns a short result (H D5.6). One rule prices one of these crossings (H D5.9, inline or
pointer). Otherwise "the record ... is the disk" (H D1): one store. The field's point is that each tier has its
own law and its own size (VB1, VB5) and that the shares have to be known before choosing where to act (VB2). The
field's own example: a large artery can lose half its radius with little effect, because it holds 1 % of the
resistance. H's blocks act on the timing of a hand-over, on a curve H calls flat.
(d) *What the field does not fault.* H's tree of sessions is flat under a program parent, and H says of depth and
fan-out that "with a program parent no window bounds the fan-out" (H D11, the rows from the t1 report). The field
agrees in its own terms: a level whose crossing costs next to nothing needs no sizing, and the number of daughters
is not what the field varies (VB4). On growth too: a larger body adds levels at the top and keeps the levels next
to the leaf (VB5); in H a larger job adds kit v2's planning levels. So this field gives no ground for a deeper
tree of sessions.
(e) *The local signal.* H's hook holds each session to a line by reading one local quantity, the fill (H D8.1). In
the field such a rule is right exactly when constancy of the signal can be shown to be the optimum under that
tier's cost law, and it misleads where the law is different (VB6). H's line is the optimum for counted tokens. H
itself computes that it is not the optimum on the meter (H D2.8) and says nothing links it to quality (H D2,
"Ruled out", s4). So the hook enforces a signal that is known to be right for one of three costs.
*Where the transfer breaks (METHOD 2.2).* In a vessel tree every unit of blood passes through every tier once, so
the costs add along one path. A session's knowledge comes from one tier or another, not through all of them. Blood
is conserved at a junction; a token is not: an item is paid for again on every call it stays in the window (H D1,
break 3). And holding is dear at the top of a vessel tree, where the volume sits, while in sessions holding is
dear at the leaf, the window. So the *shape* of the vessel tree cannot be carried over. What is worth
investigating is its *method*: size each tier from its own two costs, fix the smallest unit first, act where the
share is.
*Would need, each a count first:* what one crossing of each tier costs; each tier's share of a call's tokens (the
count named in A11 would give it); what one act needs in front of it.
*Whose limit:* the design's, for taking the smallest unit as given and the store as one tier. It is not the
problem's: H's own figures can be cut by tier. Nothing here shows that sizing the tiers would pay.

**B8. Barnes-Hut: field not read.** *H, read:* no stored thing in H carries a statement of how wrong it may be, and
no rule decides between using a summary and opening what lies under it. The inner entries hold range, owner,
epoch, fill and load, for the keeper (H D1); the note per place and area is "current", with no bound (H D8.7 iii);
a worker gets a pointer that "is expanded only when used" (H D11), that is, all or nothing. FIELD-DATABASE section
9 records that the course material holds no summaries in inner nodes beyond a key range and a filter, so H could
not have taken this from its sources. What the field itself allows is open until it is read
(`FIELD-BARNES-HUT.md`).

**B8a. [2nd] Barnes-Hut, read in full (`FIELD-BARNES-HUT.md`): no stored thing in H has a second fineness or a
stated error, and the field's own theory covers only answers that are sums.**
*The field:* every inner node of a tree stores a small summary of all below it, computed from its children's
summaries (BH2). An asker walks from the top, and at each node a test on stored numbers decides between the summary
and one level down. So one stored tree serves each asker fine nearby and coarse far off, and one setting trades
error for work, with the exact answer at one end (BH3). In its simple form the test bounds each use against itself
and not the answer, and its worst case is unbounded; a real bound needs more numbers at the node about its
content, and a tolerance in the terms of the answer (BH4). All of it rests on the answer being a sum of
contributions that fall off smoothly with distance (BH1). It fails nearby, and where the answer is a small
remainder of large opposing parts (BH7). In the texts read, the summaries are rebuilt from nothing at every step
(BH2).
*H, point by point.* The first refuter's B8 said, from H alone, that nothing stored carries a statement of how
wrong it may be and that a pointer is all or nothing. I opened H at D1, D5.4, D8.7 (iii) and D11: both hold. Read
against the field:
(a) *One fineness.* A place or an area has "one current note", merged from its entries "by field ... the latest
value winning" (H D8.7 iii). A carried item is "a short prefix inline and a pointer to the full text" (H D5.4). So
a stored thing has two states, a line and the whole. The area's note is the nearest thing in H to a summary at an
inner node; no rule builds it from the notes of its places, and nothing says what it leaves out.
(b) *Who decides to open, and on what.* In the field a program runs the test on stored numbers (BH3). In H a
pointer "is expanded only when used" (H D11) and an item is brought back "when the work touches it" (H D5.5): the
model decides, with nothing to go by. This is A4's unseen miss again: a session that takes a one-line prefix for
enough never learns that it was not. H does have one program test of this family, at the start of a session:
inline or pointer, by p·W > (1 − p)·s·m (H D5.9). It weighs the cost of carrying against the cost of a re-read.
Neither side has a term for the harm of acting on the short form.
(c) *Near whole, far absent.* A new session gets its own range's items and "never ... other ranges" (H D5.2); what
crosses ranges "goes to neither side" (H D3.2). The field's shape is fine near and coarse far. H's is whole near
and nothing far, plus exact notices for what a session registered a read on (H D6.4, D7.3). Whether a session
needs a coarse view of the rest of the job is not shown by anything on file.
(d) *What H has of this field.* A brief worked out by a program from the range alone (H D3.3) is, in kind, the
field's reduced tree for one worker (BH6). A pointer made of path, commit or ledger id, and an account "kept on
the place itself" (H D1, D11), is an address computed from the subject (BH6), for knowledge keyed by place; A3
says what is not keyed so. And H's refusal of a free summary of everything (H D5, r6) agrees with the field's own
warning (BH4). The field does not say "summarise more". It says a summary may be used where its error for this
question is bounded.
*Where the transfer breaks (METHOD 2.2).*
1. *The answer must be a sum.* Children's summaries compose into the parent's, and a group can stand in for its
   members, because contributions add (BH1, BH2). A session mostly asks about one particular thing: what a function
   returns, what he ruled on a point. No aggregate answers that. For such a question the only summary whose error
   is known is the one that says nothing below this node bears on it: the exact skip. H names that kind once, as
   the course's "summary table and key filter per run", marked "in part ... count first" (H D11). So his phrase
   "error-bounded aggregate" covers two different things for sessions: a skip summary, which is exact and answers
   "need I open this", and a content summary, which stands in for the content and for which the field's error
   theory holds only where the content adds.
2. *A distance.* The test needs the asker's distance from a node and a law for how influence falls with it. For
   work on code nothing on file gives either. Kit v2's map and its registered reads are candidates; A9 records
   that locality in the map is not measured.
3. *A bound needs numbers about the content.* The field ran for years on a test blind to content, with an
   unbounded worst case, and its best-known fault came from that (BH4). A store of notes opened on a rule blind to
   content (H's "when the work touches it") is in that position, with no law of physics to bound it.
4. *Upkeep.* The field rebuilds every summary at every step and can afford to, because a summary there is
   arithmetic. H lets only programs merge notes (H D8; D5, r6). A summary of knowledge that a program can compute,
   and that composes from children, is then limited to what can be counted or listed: fields, ids, ranges, counts.
   Whether that is enough to decide "open or not" is a question this field cannot answer.
5. *The worst case.* The field's method is worst where the answer is a small remainder of large opposing parts
   (BH7). My own inference, not from a text: for a session the like case is an answer that turns on one exception
   among many regular cases, which is what a summary drops first.
*Whose limit:* the design's, for having no stored thing at more than one fineness, no statement of error and no
program test for opening. H never considered it; the first refuter records that H's course material did not hold
it (FIELD-DATABASE section 9; I did not check that absence myself). The problem's, for the fact that knowledge
about particular things does not add, so no content summary of it has a bound of this field's kind. The rule that
only programs may summarise is H's own choice, taken from kit v2.

## What H declined, and what it never considered

*Declined, with its reason:* eviction in place ("no session of kit v2 can be pruned in place", H D5.1; see A8);
merging small running sessions (H D4.1; sound, see "What stands"); a vector index ("needs a trained part", H D11);
hashing of any kind ("destroy locality", H D11); a model as watcher or summariser (H D8, D5 r6); managing helpers'
windows (H D1, m1).
*Never considered (no alternative, row or sentence found):* an access path to knowledge other than the place key
(A3); a substitute for the fault (A4); a test of an entry's content (B6); promotion by worth (B2); recall from a
part (B3); more than one address or order for the same thing (B1, B5); a cap on what enters a running window (B4);
stored summaries with a stated error (B8); the composition of a window by use (A11); cache lapses as a thing to
manage (A7); relief inside the owner's own conversation (A13).

*[2nd] Added from the two fields read afterwards. Never considered (no alternative, row or sentence found in H):*
the size of the smallest unit as something to derive (B7a); the tiers of the store priced apart, and each tier's
share of a call's tokens (B7a); a stored account at more than one fineness (B8a); a statement of error on anything
stored (B8a); a program test for opening with a term for accuracy (B8a); a coarse view of the ranges a session does
not own (B8a). *Considered by H, and answered in a way these two fields do not fault:* a flat tree of sessions
under a program parent, with no fan-out to size (H D11; B7a point d); no free summary of everything (H D5, r6; B8a
point d).

## His eight fields against H, at a glance

| field | counterpart in H | where |
|---|---|---|
| grid cells | none | B1 |
| hippocampus and cortex | two tiers, joined by recency; selection by worth absent | B2 |
| dentate gyrus and CA3 | none for recall from a part; merge overwrites | B3 |
| mushroom body | a budget at a start; no competition, no cap in a running window | B4 |
| chromatin | one of two organisers (fixed borders); co-use as a tie-breaker | B5, A9 |
| immune repertoire | a priced re-read; no test of entries, no second witness | B6 |
| blood-vessel branching | sizes per kind; no tiers; **field not read** | B7 |
| Barnes-Hut | none; **field not read** | B8 |
| **[2nd]** blood-vessel branching, read | the sizing form once, for one unit (H D2); the smallest unit given; the store's tiers not priced apart | B7a |
| **[2nd]** Barnes-Hut, read | none for a summary with a bound or a second fineness; a cost test for inline or pointer (H D5.9) with no term for error | B8a |

[2nd] The two rows marked "field not read" are the first refuter's; the two rows under them replace them.

## What I am not sure of

- The eight fields were read at passages or not at all; a passage I did not read may qualify a point. The files
  list what was read.
- Part A's arithmetic uses H's own figures, which are estimates on one kind of session (Opus coordinators).
- A8 turns on platform pages I did not read; H lists which of them it read.
- Whether any of this would work is not shown by anything here. Nothing was run.

## [2nd] What the second refuter is not sure of

- Both fields were read in full, but only from the eight texts fetched. What those texts do not hold is listed at
  the end of each field file: no table of the vessel tiers and no measurements at real junctions; nothing on
  updating a tree against rebuilding it.
- Three defects of the extracted texts: the paper on the whole vessel tree lost its Greek letters and signs, so I
  read each exponent from the words around it; the course notes on the tree code lost every passage after a
  less-than sign, which I read in the saved source page; the formula of the error bound is unreadable and I have
  it in the paper's words only.
- Of the first refuter's work I read this file, `METHOD.md`, the hand-over, the database field file and the
  chromatin field file. I did not check part A or B1 to B6 against their sources. What I build on, and how each
  was checked: A1's shares (arithmetic redone on H D2.1's figures); the statements about H in B7 and B8 (opened in
  H at the places named); the stub's caution on the two vessel rules (confirmed at the source, FIELD file VB5).
  FIELD-DATABASE section 9, on what the course material does not hold, is cited as the first refuter's statement
  and is unchecked.
- B7a point (c): the list of tiers is my reading of H, and the prices are H's own statements. Nothing was counted.
- B8a break 5 is my own inference and says so.
- As for all of part B: a field gives a reason to look, never a proof. Nothing was built, run or measured.

