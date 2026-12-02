# The session tree, second design: windows kept small by an access method for what sessions know (hypothesis, 2026-12-02)

Written by the designer of round two (session 9337d7a9, Fable), after the independent refuters. The brief:
`research-tree/build/briefs/CONTEXT-TREE-REDESIGN-BRIEF-2026-12-02.md`. The owner's words outrank the brief and this
document; they are in `research-tree/build/briefs/CONTEXT-TREE-REFUTE-BRIEF-2026-12-02.md` and
`research-tree/build/briefs/CONTEXT-TREE-BRIEF-2026-12-02.md`, each under "His words, unedited". Working notes:
`docs/program/hypotheses/CONTEXT-TREE-2-2026-12-02.notes.md`. Picture:
`docs/program/hypotheses/context-tree-2/context-tree-2.png`. The first design, called H below:
`docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` ("H D2.7" is its block D2, point 7).

**Standing. Nothing here is built. Nothing was run, measured or tested.** It is a hypothesis: a design with its
reasons. Every part taken from another field, the database field included, is new in this setting; its standing is
"worth testing", because a
likeness between fields gives a reason to look and never a proof. The owner has not passed it. Every figure says what
produced it.

Not reached by a graph of thoughts: one session read the first design, the refutation with its three additions, the nine field files, kit v2 and the material on combining fields itself, opened the sources at the places the decisions lean on, set five architectures of different kinds side by side, and decided the parts in dependency order. It is one line of reasoning: no separate thoughts were generated and scored, and nobody outside this model family has checked it.

## 1. What it is for, and what changed

His purpose (first given 13 November, restated 2 December): the context window of every session is kept in its best
range, by itself, as a database keeps its index in shape. What a session has done is stored outside its window and
what does not matter is pruned, so that sessions can be small again. His aims: fewer hallucinations, fewer tokens,
never needing to compact. The source is the whole of database engine engineering, not split and merge alone, and the
system is a part of harness kit v2.

His judgment of the first design: not good enough, it will not give enough benefit. His direction for this one:
"You want the access method. Nature already runs a few that are not trees." He named eight fields and said what to
take from each.

**The turn.** Most of the first design's blocks steer when a session is replaced and where its range is cut. By
its own formula that is the lever with the
least effect: for the one kind of session measured, about two thirds of every call's tokens are the start that the
session carries, and the curve in the hand-over time is flat. The first design does name the two stronger levers, a
smaller start and a cheaper start, and gives its own estimates for them; its means are pointers, the plan's items,
one batched read and kit v2's loaded prefix. This design steers what is in a window as a whole: what enters,
how large, when, and which window gets which work. That needs the thing the first design lacks and he names: a way
for a program to find, for the act a session is about to do, what the session needs to know, and to put it in
front of the session at that moment. With that in place a start is small and cheap, a window holds little dead
weight, and his split and merge become one routing test.

## 2. The design on one page

1. **The cost law.** Nothing leaves a running window. So every item in it costs its size times the number of calls
   it stays. There are four ways to cut that and no fifth: enter smaller, enter later, end the window sooner after
   the item's use is over, or never enter (the work is done in a child window that returns its result).
2. **The unit is fixed first:** one act on one place, and what that act needs in front of it. A window should hold
   the working sets of the acts in flight and little else.
3. **Tiers, each sized from its own two costs.** The catalog every call pays; the site's prefix; a small start
   packet; what a program delivers at the act; what the session fetches; what a child window does; the record
   itself. One rule places each thing, by its chance of being needed times the harm of missing it.
4. **A store outside the windows, in two parts kept apart:** what happened (exact, append-only) and what is known
   (derived). An entry is one claim with the facts programs attached to it. It has several independent keys, state
   marks, and is never overwritten.
5. **An access path walked by programs:** the act's features, candidates by reach (from the code map) and by shared
   rare identifiers, a check of each candidate, and summaries at the inner nodes that compose and allow an exact
   skip.
6. **Delivery at the act.** A hook puts what binds the act in front of the session before the act, says "met
   before" before something is worked out twice, and flags any name the act uses that does not exist. This stands
   where the page fault stands in a database: the miss is seen by a program, since the session cannot see it.
7. **A gate on what enters a running window:** reads cut to the place, large output kept in the record, bulk work
   in child windows.
8. **A tested write path.** What a session learned is filed as it is, tested when filed, and trusted only after a
   witness that is not the same model reading again.
9. **Routing in place of a line.** Before work is handed out, a program compares the windows it could go to: dead
   weight times the calls the work needs, against a fresh start. One test gives continue, split and merge. The
   first design's line stays as the backstop, with compaction blocked.
10. **Upkeep off the path, and set points held by feedback.** Views and the catalog are brought up to date in idle
    time, in order of worth; every threshold is a set point moved by its own measured errors.

**What it predicts, and what it does not claim.** It predicts that the start a session carries and the price of a
start fall, and names the counts and trials that would show it or refute it (section 6). Arithmetic on the first
design's own figures for the one measured kind (not a forecast, and on assumed effects): with the carried start
down to a fresh start's size and a start ten times cheaper, the cost per call at the best point goes from 247 to
273 K to 105 to 113 K. The first design names the same two moves and estimates them (a start near 100 to 110 K, a
price of a start near 0.2 M); what differs here is the means, not the target. No gain figure is claimed. Whether smaller windows lower mistakes is not shown by anything
on file; what this design adds for the first aim is mechanisms that do not depend on that question (the seen miss,
the check of names, the tested entry), each with its own test.

## 3. What was read for it

Read in full by this session: the two briefs' sections of his words, the round's state file, the three hand-overs,
`METHOD.md`, the first design (all of it), `REFUTATION.md` and its three additions, all nine field files, kit v2's
`ARCHITECTURE.md`, the research method rules, `KIT-ARCH-CURRENT.md`, the two learning files the gate requires,
sections 1 to 3 of the kit round's notes (the learning bank, its 98 rules, the working method), and the six pages
of the practitioners' toolbox; and, once it was complete, the finishing session's file with the paragraphs it
added to three field files. Opened at the places a decision leans on: the saved platform pages (hooks, context
editing, sub-agents) and twenty-odd teaching texts of the fields and of the method material. Not read: the method
texts in full (the survey of analogy, the synthesis training text, the texts on judging from mixed evidence and on
design): used through the kit round's rules, each opened at its place where a rule is worked by; the database
teaching material itself (used through the field file and H, opened at five places). The notes file lists every
text, what was opened, and what each check changed.

## 4. The graph of decisions

Five architectures of different kinds were set side by side before any was detailed (notes, section 4): (I) the
first design, an ownership tree with a line; (II) kit v2 alone, every piece of work a short worker and no window
management; (III) pruning in place, in a loop the harness runs itself; (IV) a store the model searches; (V) a
store walked by programs that deliver at the act, with routing by overlap. V is chosen. It contains I's ledger and
line as its backstop, has II as its limiting case where a start is nearly free, and can use III's door wherever
the platform opens it. What speaks against each is in the blocks.

Each block rests on the ones before it, in this order:

D1 (the cost law and the unit) → D2 (the tiers) → D3 (the store) → D4 (the access path) → D5 (delivery at the act)
→ D6 (the gate on what enters) → D7 (the write path) → D8 (routing: split and merge) → D9 (upkeep) → D10
(self-tuning) → D11 (the plug into kit v2 and the platform) → D12 (his eight notes and the database field, placed).

| block | decides | the first design's choice | here |
|---|---|---|---|
| D1 | what is steered | mostly the time of the hand-over and the cut of a range; the start and its price worked on in one block, with estimates | changed: everything that sets what is in the window is steered; the line is the backstop |
| D2 | where each thing lives | one store, one priced crossing, the fixed start as "the floor" | replaced by tiers and one placement rule; its inline-or-pointer test is the two-tier case |
| D3 | what is stored, under what keys | an entry per visit, merged with the latest value winning; one key, the place | replaced; the place key and the forced entry are kept |
| D4 | how what bears on an act is found | by pointer, by plan, by exact text; the model decides when to open | replaced; those stay as the last tier |
| D5 | how it reaches the session | the hook tells of changed borders and holds the line | kept, and the hook now delivers and checks names |
| D6 | what may enter a running window | growth counted, one bypass for a large one-off read | replaced by a gate |
| D7 | how what was learned gets in | a fixed form, checked for its fields | kept, and tested for content and trusted by witness |
| D8 | split, merge, hand-over | a line per kind, an early split by forecast, merge at hand-over | the ledger, epochs and commit rules kept; the triggers replaced by one test |
| D9 | upkeep in the background | entries merged by a program; starts prepared | views by demand; idle time also spent on what was learned |
| D10 | how sizes are set | counted first, then fixed | set points held by feedback |
| D11 | the plug | the window side of kit v2's dispatcher | kept and widened to the map, the site record and the hook |
| D12 | what is taken from which field | one row per database mechanism | his eight notes and the database field, each through the transfer test |

### D1. The cost law, the unit, and what is steered

**Depends on.** His purpose: every window in its best range, by itself; fewer hallucinations, fewer tokens, never
compacting. H D10: nothing can be removed from a running Claude Code session by a program; the start is re-read on
every call; a cached re-read weighs about 1 % on the meter. The refutation's A1, A7, A11 and B7a.

**Alternatives.** (a) The first design: steer when a session is replaced. Its cost per call is F + g·n/2 + R/n, with
the start F, the growth per call g and the price of a change of session R as the quantities it is computed from.
One block (H D5, with D2.7) works on F and R, by pointers, the plan's items, one batched read and a prefix loaded
ahead; the other blocks work on the timing and on where a range is cut. From F, g and R the best
stretch follows. (b) Steer what is in the window: F, g and R are the variables, and the timing is what is left.
(c) Aim at the smallest window at all times. (d) Leave it to the platform's compaction, placed earlier.

**Ruled out.** (a) as the main lever: on H's own figures for the one kind measured (F 169 K, R 2.33 M, g 1.3 to
2.3 K) the best cost is 247 to 273 K a call, of which F is 62 to 68 %, and H calls the curve in n flat (the
refutation's A1; the arithmetic was redone here and holds). The timing stays as a backstop (D8). (c): a window
that is too small pays in crossings; the operating-systems text says of frequent replacement that the system
becomes "unbearably slow" whatever the policy. (d): H D10: a summary written from a full window is behind its own
hand-over in 74 of 117 cases on file, and his words ask never to need it.

**Choice.**
1. *The law, in counted tokens.* A session of n calls reads n·(C + P) plus, for every item that entered, its size
   times the calls that follow it: C is the catalog (the fixed start), P the start packet, an item is a tool result
   or the model's own output. In words: every item costs its size times its residence. H's formula is this law
   with every item the same size.
2. *What follows from "nothing leaves".* An item's cost is fixed the moment it enters. It can be cut in four ways:
   enter smaller; enter later; end the window sooner after the item's use is over; never enter, because the work
   is done in a child window that returns only its result. The catalog has the longest residence of anything:
   every call of every session of its kind.
3. *The same law on the meter.* A fresh token counts in full, a cached re-read about 1 %, and a lapse of the cache
   writes the whole window fresh. On the meter the dear things are what enters fresh, a lapse and a start;
   residence is cheap while the cache holds. Every rule below is computed under both weightings and says which one
   it follows.
4. *The smallest unit is fixed first.* One act (one batch of tool calls) on one place, with its working set: what
   has to be in front of the model for that act. It is fixed by the act's job and not by the size of the whole
   job. A window is then: the catalog, the working sets of the acts in flight, and what earlier acts left behind
   (dead weight).
5. *Each tier is sized from its own two costs* (D2), and effort goes first to the tier with the largest share of a
   call's tokens.
6. *What is steered, in order of leverage:* what enters and how large (D5, D6); what a window starts with (D2);
   which window gets which work (D8); and last the line.

**Why.** The vessel field sizes each channel where a cost that falls with size meets one that rises, and its
review states that the minimum is reached "if and only if all channels satisfy the same relation" between load and
size; a rule seen at a junction is "necessary ... but not sufficient". The first design holds that form once, for
the length of a session, and takes its smallest unit as given. The same field fixes the terminal unit first ("a
size-invariant unit") and derives the tree from it, and it places control in the tier that holds the largest share
of the cost (the small arteries and arterioles hold "about 70 %" of the resistance, a large artery about 1 %).
What is taken from that field is a method and not a result: the match of form between its costs and ours is loose,
and the method warns that such a match comes cheap. The cost law of this block is not carried over from the vessels
at all; it follows from two facts of the platform (nothing leaves a window; every call re-reads it). Under that law
the two terms the field's method needs do exist: holding (size times residence) rises with what a tier keeps,
crossing falls. The critical differences are stated and respected: blood passes every tier once and
is conserved, while a token is paid again on every call; and holding is dear at the leaf here, at the top there.
So the shape of the vessel tree is not taken, only its method. The database field says the same of itself: every
size and policy is derived from the medium and the workload, and what a miss costs decides whether a clever policy
pays.

**Rests on.** record: `research-tree/build/units/context-tree-2/REFUTATION.md` (A1, A7, A11, B7a);
record: `docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` (D2 points 1, 7 and 8; D10 points 1, 5, 6);
record: `research-tree/build/units/context-tree-2/FIELD-CIRCULATORY-BRANCHING.md` (VB2 to VB5);
record: `research-tree/build/units/context-tree-2/FIELD-DATABASE.md` (DB0.2, DB0.3, DB2.8);
teaching, each opened at the place named: vessels-hagmeijer-venner-murray-review (abstract),
vessels-wbe1997-allometric-scaling (the three principles), vessels-cvphysiology-hemodynamics (the 70 % share);
journal r57-0175; count first: what recorded windows are made of, by use (per call: catalog, packet, items
referred to again later, items never referred to again, the model's own output), and the working set per kind of
act; count first: what a cache write weighs on the meter against a plain fresh token.

**Refuted if.** The count shows that most of a full window is referred to again by later calls (little dead
weight: composition then has little to give, and timing is what is left); or the working set of an act is close to
the whole window for the kinds of session that run long.

### D2. The tiers, and where each kind of thing lives

**Depends on.** D1. H D5 (what a successor starts with; inline or pointer) and H D10 (what a hook can do; the cache
matches an exact prefix; a helper has its own window). Kit v2: the site record and the loaded prefix.

**Alternatives.** (a) The first design: one store ("the record ... is the disk"); one priced crossing, inline
against pointer by p·W > (1 − p)·s·m; a start filled by the plan and by frequency (read at least twice); the fixed
start taken as "the floor". (b) Everything carried from the start in a full brief. (c) Nothing carried: the
session fetches what it wants. (d) Tiers, each with its cost law, and one placement rule over all of them.

**Ruled out.** (a): the refutation's B7a point (c): six places with different prices and one of them priced; the
fixed start, 60 to 90 K here and paid on every call, is not sized at all. Its test stays as the case of two tiers.
(b): every carried item is paid on every call whether it is used or not (D1). (c): a session does not know what it
is missing (A4); to ask, it would have to know.

**Choice.**
1. *The tiers.*

| tier | what lives there | holding cost, counted | crossing cost | on the meter |
|---|---|---|---|---|
| T0, the catalog | what nearly every act of a kind of session needs | size × every call of every session of the kind | none | cached while the prefix is byte-identical and warm |
| T1, the site prefix (kit v2) | an area's record, read once | size × every call of every worker at the site | none | cached, shared by the site's workers |
| T2, the start packet | the range, the open items with their next step, what binds everywhere and no key can bring | size × the session's calls | none | fresh once |
| T3, delivered at the act | what bears on this act (D4, D5) | size × the calls left after the act | a program run, no model call | fresh once |
| T4, fetched by the session | an extract it asks the store for | size × the calls left | part of a tool batch | fresh once |
| T5, a child window | bulk reading and searching | the result only, × the calls left | the child's own short window | the child's tokens |
| T6, the record | everything else | nothing | through T3 to T5 | nothing |

2. *The placement rule.* Take an item of size s that the stretch needs with chance p, with m calls left, harm h if
   it is needed and missed without notice, and cover c, the chance that the access path brings it when it is
   needed. Carried from the start it costs s·m. Delivered at the act it costs about p·s·m/2 (it arrives when
   needed, on average halfway through) plus p·(1 − c)·h. So an item is carried only if nearly every act needs it
   (then it belongs in T0 or T1), or if no key can bring it and h is large (then it is pinned in T2). Everything
   else waits in the record and arrives at the act.
3. *Chance times harm, not frequency.* What decides is p·h. A ruling that is rarely touched and costly to break is
   delivered whenever its reach is met; a file that is read often and cheap to read again is not carried. The
   first design pins what binds a range and loads what the plan names; beyond those it carries by frequency
   ("read at least twice").
4. *The catalog is a budget an item earns a place in.* An item stays in T0 only while the misses it prevents per
   call, times the cost of one miss, exceed its size. H reached this once by hand (the machine's facts went in
   because a miss on them was measured, and "anything else has to earn its place the same way"); here it is the
   rule, and an item that stops earning goes back to the store (D9).
5. *A stable front and a changing tail.* T0 and T1 are byte-identical across the sessions of a kind and of a site,
   so they are read from cache; T2 follows them; whatever is delivered later is appended. Nothing delivered ever
   changes what lies before it.
6. *Kept from the first design:* the pinned set, the plan's next steps loaded ahead, one batched first read, and
   the pointer as the lossless short form.

**Why.** The operating-systems text gives the cost of an access as the hit cost plus the miss rate times the miss
cost; the rule above is that form with one term a database never needs, the harm of a miss nobody saw, because an
engine catches every miss and a session does not. The immune field allocates a fixed budget against misses priced
by frequency times severity, and finds that the best share is flatter than the demand (it goes with "the square
root" of frequency when harm grows with waiting). That result does not carry over as a law: in the field, more
entries for a target bring its recognition sooner, while here an item is carried or it is not (the finishing
session's point M3). What carries over is the weaker form: price by chance times harm and not by frequency alone,
and below a cut-off carry nothing. It is reconciled with the buffer pool's frequency-aware policies by the difference of context: in
an engine every miss costs the same read, so frequency is the whole of p·h; where harm differs from item to item
it is not. Chromatin's critical difference fixes where the cold part lives: the closed part of the genome is still
inside the nucleus at no carrying cost the texts name, while a window pays for everything it holds; so "cold" is a
mark on an item in the record, not a tier inside the window.

**Rests on.** record: `docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` (D5 points 2, 9 and 12; D10
points 6, 10 and 11); record: `research-tree/build/units/context-tree-2/REFUTATION.md` (A4, A7, B6, B7a);
record: `research-tree/build/units/context-tree-2/FIELD-IMMUNE.md` (IM2, IM3);
record: `research-tree/build/units/context-tree-2/FIELD-CHROMATIN.md` (section 4, the critical difference);
record: `harness-kit-v2/ARCHITECTURE.md` (sections 2 and 4, part 3);
teaching, opened: immune-mayer-2015 (the square-root dependence), ostep-vm-beyondphys-policy (22.1, the average
access time); assumption: a miss noticed late costs more than one noticed early (a session that acts on a guess
builds on it); count first: each tier's share of a call's tokens; p, c and the share of deliveries never used, per
kind of item (D10).

**Refuted if.** Items delivered at the act arrive after the session has already acted on a guess, often enough
that carrying them would have been cheaper; or most delivered items go unused, so that delivery's holding cost
exceeds carrying by plan; or cutting the catalog raises the mistakes of a session's first calls.

### D3. The store: two parts kept apart, one claim per entry, several keys

**Depends on.** D1, D2. H D1 (the roles), H D6 (an entry forced at every place boundary), H D8.7 (iii). Kit v2
section 6: the entry, and a state made of observed facts only.

**Alternatives.** (a) The first design: one store of notes, with the fixed start beside it as the catalog; an
entry per visit in a fixed form; entries merged by a program
into "one current note" per place and area, "the latest value winning"; one key, the place. (b) A model writes and
rewrites a summary per area. (c) A store that retrieves by meaning through a trained index. (d) Two parts kept
apart; entries of one claim each that are never rewritten; several independent keys; marks on the entry; views
derived.

**Ruled out.** (a): one key answers one kind of question (a tree cannot narrow a search by anything but the
leading part of its key), and much of what a session needs is not keyed by place (A3). "The latest value winning"
settles a conflict by overwriting in the note a start reads: the note cannot show two findings that differ, and a
wrong entry replaces a right one there. H does keep every entry in its ledger, but nothing leads a session from
the note back to an entry it overruled, or marks that two entries disagreed
(B3, B6). Kept from it: the place key as the base order, the forced entry, pointers. (b): a general form drops
particulars and can supply typical ones as if they were remembered (the field's own finding, HC13); and the
database field allows lossy forms only at the application's own risk. (c): kit v2 holds "no trained part" (its
D91), and D4 shows that the index itself needs none.

**Choice.**
1. *Two parts, never answered one from the other.* What happened: the transcripts, the acts as programs logged
   them, the entries as written; append-only and exact. What is known: the joins, rules and conventions, the map,
   the catalog, and the settled view of each place. A question about what happened in a run is answered from the
   first part, by pointer, and never from a view.
2. *An entry is one claim.* Its kind (a decision, a finding, a dead end, an open question, a convention, a fact
   about the machine or a tool, a ruling of the owner); the claim in a line or a few; what it rests on, as
   pointers. And a part attached by programs, not by the writer: the reads behind it with the content hash of each
   range, the checks with their results, the span of the transcript, the session, the version of the code.
3. *Several keys, and none of them is the top one.* The place path (box, area, place: the base order, from kit
   v2's map); the exact identifiers the claim names (symbols, paths, joins, tests, error codes, tools); its kind;
   its state; its episode (job, session, order in time). Every key value has a list of the entries under it. An
   insert appends to lists; nothing is split or rebalanced; lists are merged in the background.
4. *State is a mark kept on the entry itself.* The marks are: open (it bears on work in flight), unconfirmed,
   settled, contested, stale (the code under it has changed), superseded, cold. They survive every change of
   session. Entries in the same state are brought forward together without being moved. Open is kept up only by
   work in flight: when that work ends an entry falls back by itself, and nothing is spent to put it away.
5. *The base order, and what is laid over it.* The map's order carries most of the locality (count first: how
   much of what is used together is not adjacent in it). Laid over it, moving nothing: grouping by state, and
   counts of what earlier acts read together, used to rank. What is kept across jobs is the list of single read
   events; the counts are derived from it, at whatever grain is asked for. The store has no fixed borders;
   borders exist for ownership only (D8).
6. *Nothing is overwritten.* A refinement is a new entry that points at the one it refines. The view of a place is
   derived (D9).

**Why.** The two-store field keeps "what happened" and "what is now known" in different stores because one store
cannot serve both, and it names the price of answering the first from the second: a general store reports as
remembered what was only typical. That is a mechanism for the owner's first aim, taken from the field and not from
the first design's side. The field's other reason for two stores (a fast write damages weights that all items
share) does not carry over to notes filed by key, so no second store of notes is built: the line runs between
episodes and the general part. One claim per entry follows the learning files: an irreducible relation states one
fact, and facts that become known at different times belong in different rows (D 4.4); a fact stored in several
copies invites the update anomalies (D 4.1), so a claim lives once, at its own key, and is reached from elsewhere
through lists, not copied; a view that joins entries is legitimate only if the join returns what went in (D 4.3,
D 4.8), which is why originals stay and views are derived. Several keys: the database field keeps many access
methods because each fails for some question, and its inverted index is built in just this way (lists per term,
new entries collected apart and merged in the background). The grid field's remainder reading is the same shape:
several short independent codes, none on top, each updated separately with no carry. What carries over from it is
"several unrelated keys, an exact match on each"; what does not is its arithmetic, which needs a quantity with a
distance, and nearness, which that code loses by its own account. Marks on the item are the genome field's
finding: state is carried by marks on the item itself and outlasts division; grouping by state assembles itself;
fixed borders mix whatever lies between them and exist to make a cut repeatable; and most of the measured table of
contacts can be predicted from one label per item (the review says the correspondence is "sufficiently precise to
accurately predict" the maps). So the store keeps a state label per entry and no square table of co-use.

**Rests on.** D 4.1; D 4.3; D 4.4; D 4.8;
record: `research-tree/build/units/context-tree-2/FIELD-HIPPOCAMPUS-CORTEX.md` (HC1, HC4, HC13, HC14);
record: `research-tree/build/units/context-tree-2/FIELD-DATABASE.md` (DB0.5, DB0.8, DB4.1, DB5.4);
record: `research-tree/build/units/context-tree-2/FIELD-GRID-CELLS.md` (G7 to G9, G12);
record: `research-tree/build/units/context-tree-2/FIELD-CHROMATIN.md` (CH1, CH2, CH4, CH8, CH9, CH12);
record: `research-tree/build/units/context-tree-2/REFUTATION-ADD-A.md` (section 1, points 2 and 3; section 3);
record: `harness-kit-v2/ARCHITECTURE.md` (section 6);
teaching, opened: cmu15445-f26-notes-05-storage2 (the summary table; compaction keeps "only the most recent
change"), chromatin-rowley-corces-2018, gridcells-fiete2008 (the comparison table: carry-free, no simple rule for
order); assumption: a claim can be cut to one fact without multiplying a session's writing calls; count first:
the share of co-use that is not adjacent in the map's order, and whether what is read together repeats from job to
job on one codebase.

**Refuted if.** Entries of one claim each cost so many more writing calls that their tokens exceed what they save;
identifiers are too few or too ambiguous to key by (most entries share no exact identifier with the acts that
later need them); or co-use on a codebase is neither local in the map's order nor stable across jobs, so that
neither the base order nor what is laid over it predicts anything.

### D4. The access path: which entries bear on an act

**Depends on.** D3. Kit v2's map: what is defined where, who uses it, which tests touch it, what changed together
in the repository's history; and its classing of each landed change as staying inside its body or escaping it.

**Alternatives.** (a) The first design: by pointer and by place; what the plan names; a search of transcripts for
exact text; a vector index set aside as needing a trained part; no summary beyond a one-line prefix; the model
decides when to open. (b) The model searches (a query tool, a memory directory). (c) A trained index of meaning.
(d) A program walks an index of exact features, with reach taken from the map, summaries at the inner nodes that
compose, and a check of every candidate.

**Ruled out.** (a): the refutation's A3, A4 and B8a, as the finishing session corrected them: beyond the place key
it has the map's users of a name and a notice when something a session registered has changed, and no path to a
decision, a ruling, a dead end or a symptom; at a start a program opens a range's items together, but during a run
a pointer is all or
nothing, "expanded only when used", with nothing to go by. Kept: place, plan, and exact-text search as the last
tier. (b): the asker's own impression would decide; in the tree-code field the test is a computation and never the
asker's impression, and a session cannot ask for what it does not know it lacks. It stays as tier T4. (c): kit v2's
D91; and "needs a trained part" holds for features of meaning, not for an index that keeps likeness (addition B,
section 3, point 3).

**Choice.** Three steps, all of them programs.
1. *The act's features.* Taken from the tool input before it runs: the path and range, the symbols in that range
   (from the map), the words of a command, the text of an error; and the joins of the place.
2. *Candidates, by two routes.*
   - *By reach, which is exact.* Every entry has a reach: the set of places it bears on. For a claim about a name
     it is the name's users, as the map lists them; for a claim that stays inside a body, that body; for a
     convention, its area; for a ruling, what the ruling names. An act at a place inside an entry's reach gets the
     entry as a candidate. For knowledge keyed to code this route misses only what the map misses.
   - *By shared rare identifiers.* Each entry is listed only under its most specific identifiers, those above one
     common threshold of rarity in the store, so that a long entry sets no more lists than a short one. The act's
     features are looked up in the lists; entries score by the rarity of what they share with the act; the best
     ones under a budget are candidates; below a floor of score nothing is returned.
3. *A check of every candidate before it is delivered.* The content hash of what it rests on against the code as
   it is now (changed: the entry is stale); its state (superseded: dropped); its witness state (unconfirmed:
   delivered as a hint, and labelled).
4. *Summaries at the inner nodes, made by programs from the children's summaries alone.* For every area, box and
   job: the set of features and of reach below it (a filter); counts by kind and by state; and the widest reach of
   any entry below. The opening test is a program's: a node is skipped when the act's features do not meet its
   filter and the act's place lies outside its widest reach. Such a skip is exact: nothing below bears on the act.
   A filter kept in little space may answer "maybe" where the truth is "no"; that costs the program a needless
   opening and never a miss, and how often it happens is set by the space the filter is given.
5. *Fineness by distance.* At the act's own place: binding entries whole, the others as headlines. At the map's
   neighbours of that place (users, definitions, tests, what changed together): headlines. Beyond: the counts. A
   headline is its writer's own line. It serves to decide whether to open, never to act on.
6. *No summary of content stands in for a particular.* Only what adds is summarised: counts, lists, ranges.
7. *What this path cannot answer:* a need that shares neither an identifier nor a place with the entry that would
   meet it. How large that share is has to be counted first.

**Why.** The tree code keeps one stored tree that answers each asker at the fineness that asker needs, by a test
on stored numbers, with summaries computed from the children's. In its first form the test was blind to content,
and its authors report worst-case errors that are "quite large (in fact, unbounded)"; the corrected form "makes
use of information about the bodies contained within a cell". The feature all of it depends on is that the answer
is a sum of contributions that fall off with distance. Knowledge about particular things is not a sum, so the
transfer is taken exactly as far as that feature holds: filters and counts add (a parent's is the union or the sum
of its children's; the learning file's entry N 9.5: a sum keeps the whole multiset, a mean or a maximum does not),
and the widest reach below a node is the "information about the contents" from which a critical distance per node
follows. Reach itself is a determination and not a likeness: a claim about a name bears on an act if and only if
the act's place uses that name, and the map holds that relation. Content is not pressed upward into a fixed
summary, for the reason the learning file gives under over-squashing (N 11.1). The method of finding similar items
is, in its own field, three separate steps (features, then candidates, then a check of each candidate), and its
textbook lecture says that without the check it gives "false negatives, and even false positives"; the paper that
followed the fly-inspired scheme calls that scheme "unusable in practice" without a way to find candidates, and
finds that one threshold over the whole population with a count that varies separates better than a fixed count.
The feature this route depends on is a set of features on which "alike" means something. For knowledge about
software, exact identifiers are such features only as far as shared identifiers predict need; that is the count
named above, and until it is made this route is a hypothesis. Recall from a part, as the memory field has it,
returns the single nearest item with no sign of a poor match and no "nothing here"; it is taken with a score
computed outside the store and a floor. The filter with no false negative and a false-positive rate fixed by its
size is the database's own, and so is the summary per file that saves opening files which cannot hold the key.
His words for the immune field, a false-positive rate that "is a cost you set", land here: the rate is set per
tier by the space of the filter, and a false positive is paid by a program, not by a model.

**Rests on.** N 9.5; N 11.1;
record: `research-tree/build/units/context-tree-2/FIELD-BARNES-HUT.md` (BH1 to BH4, BH6);
record: `research-tree/build/units/context-tree-2/FIELD-MUSHROOM-BODY.md` (M3, M5, M9);
record: `research-tree/build/units/context-tree-2/FIELD-DENTATE-CA3.md` (DG3, DG4, DG10);
record: `research-tree/build/units/context-tree-2/FIELD-IMMUNE.md` (IM3);
record: `research-tree/build/units/context-tree-2/FIELD-DATABASE.md` (DB3.1, DB5.1, DB5.4);
record: `research-tree/build/units/context-tree-2/REFUTATION.md` (A3, A4, B8a);
record: `research-tree/build/units/context-tree-2/REFUTATION-ADD-B.md` (section 3, points 1 to 3);
record: `harness-kit-v2/ARCHITECTURE.md` (section 4, part 1; section 6, registration);
teaching, opened: barneshut-warren-salmon-hashed-oct-tree (the unbounded worst case, the moments, the hash
table), barneshut-demmel-cs267-hierarchical-nbody (the locally essential tree), mushroombody-mmds-ch3-lsh (the
check of candidates), mushroombody-sharma2018-densefly ("unusable in practice"; the count that varies);
assumption: the map classes reach sharply on typed code and roughly on dynamic code (kit v2 names the same
assumption); count first: on recorded sessions, of the things a session later read again or worked out again, the
share each route would have brought; the share of deliveries never used; how wide reach sets are.

**Refuted if.** Reach and shared identifiers do not bring what was needed more often than the place key alone;
reach sets from the map are so wide that nearly every entry is within reach of nearly every act, so that the skip
never fires; or the share of needs that share neither identifier nor place with their entry is large.

### D5. Delivery at the act: the miss is seen by a program

**Depends on.** D2 (tier T3), D4. H D10.10: a hook can refuse a tool call, run after a batch of tool calls, and add
text to the session at the point where it fired. The refutation's A4.

**Alternatives.** (a) The first design: the hook holds the session to its line and appends what changed since the
last notice (a border, an owner, a join the session read); what the session needs it has from its start, or
fetches by pointer "when the work touches it". (b) Everything that might bear is put into the start. (c) The
session is told in writing to look things up. (d) A program finds what bears on each act and puts it in front of
the session at that act.

**Ruled out.** (a): a session that takes a one-line prefix for enough, or does not know that an entry exists,
never learns it; H's ghost list sees the re-read and not the guess (A4). Its notices are kept. (b): D2: paid on
every call, and most of it is not needed. (c): this repository's own experience is that sessions told in writing still do
not (kit v2 13.2, B1); an instruction does not bound a session.

**Choice.**
1. *At the first tool call that touches a place* (usually a read), the hook takes the call's features, runs D4,
   and adds to the session: the binding entries within reach, whole (rulings, joins, settled decisions); then
   headlines of the other candidates in order of score, until the budget is spent. The session reads this with
   the call's result, so it is in the window before the session writes at that place.
2. *A refusal is also a delivery.* A call that would break a binding entry in a way a program can check, that
   names something which does not exist, or that reads what the store already holds as settled, is refused, and
   the reason carries the entry.
3. *"Met before".* If the store holds a settled entry for what the act is about to find out (this file was read
   and its findings filed; this error was met and solved), the hook says so and gives the entry, before tokens
   are spent working it out again.
4. *A check of names.* Every identifier in the call that should exist (a path, a symbol in an edit, an entry or a
   ruling it cites) is looked up in the map and the store. One that matches nothing is flagged, with the nearest
   valid names. The check runs at the act, not only when the work lands.
5. *The neighbourhood first.* The first time a window touches an area, the area's counts and its binding entries
   come before the entries of any single place.
6. *Once per window, and within a budget.* The hook keeps the window's manifest, read from the transcript (every
   delivery and every read is a logged act), so nothing is delivered twice. The budget is a set point below the
   platform's limit of 10,000 characters per delivery (D10). What does not fit stays one fetch away, listed by
   headline.
7. *What a miss is now.* Seen by a program afterwards: the session read again, or worked out again, something the
   store held; these counts drive D10. Still unseen: a need that no key reaches (D4 point 7).
8. *Kept from the first design:* the notices of changed borders and of changes to what a session registered as
   read, and the warning before the line.

**Why.** Nothing in the buffer-pool machinery works without the engine seeing every access and every miss: a
reference to a page that is not in memory is caught and served without the process knowing. A model does not
fault, and the first design carried the buffer pool over without that feature (A4). The stand-in is to move the
test from the asker to a program, as the tree code does (D4). The mushroom-body field runs a filter on every
input, unasked, that says "met before, to this degree"; its texts give its limits (false "met before" answers; it
fills up unless it forgets; it cannot tell "similar and long ago" from "dissimilar and recent"). Here the filter
is keyed to exact features and to settled entries only, and staleness is checked by hash, which removes the third
limit for knowledge keyed to code and leaves the first to D10. The memory field keeps a cheap "seen before"
signal apart from recall. The check of names is the grid field's error detection: with a large key space and few
valid keys, a damaged key matches no valid key and can be flagged and snapped to the nearest one; the paper that
proves it names the cost, a decoder that holds every valid key ("the readout network costs time ... and space").
For names in code the critical features hold, and the cost is already paid: possible names are vast, valid ones
few, and the table of valid names is the map, which the kit keeps anyway. The same paper gives the limit: an error
common to every code cannot be corrected, so a name that exists and is the wrong one passes. The genome field's
proposed order of opening is the neighbourhood first and then the item. The platform page, opened: the added text
is capped at 10,000 characters, is inserted "at the point where the hook fired", and "Claude reads the reminder on
the next model request"; that sentence is why point 1 ties delivery to the first read of a place and not to the
write.

**Rests on.** record: `research-tree/build/units/context-tree-2/FIELD-DATABASE.md` (DB0.4);
record: `research-tree/build/units/context-tree-2/REFUTATION.md` (A4, B4, B8a point b);
record: `research-tree/build/units/context-tree-2/FIELD-MUSHROOM-BODY.md` (M7);
record: `research-tree/build/units/context-tree-2/FIELD-HIPPOCAMPUS-CORTEX.md` (HC16);
record: `research-tree/build/units/context-tree-2/FIELD-GRID-CELLS.md` (G10, G11);
record: `research-tree/build/units/context-tree-2/FIELD-CHROMATIN.md` (CH9);
record: `docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` (D6 point 4; D10 point 10);
record: `harness-kit-v2/ARCHITECTURE.md` (section 4, part 8; 13.2 B1 and B3);
teaching, opened: docs-cc-hooks (the cap; where the added text goes), gridcells-sreenivasan-fiete2011 ("Readout
network complexity"), mushroombody-dasgupta2018; assumption: a session heeds what is delivered at the act;
assumption: the hook behaves as its page says (only a refusal has been exercised here, journal t8-0107);
count first: acts against a binding entry that was in the store and not in the window; names used that did not
exist; things worked out twice.

**Refuted if.** Sessions act against a binding entry delivered at that place as often as without delivery;
delivered text raises mistakes, or its unused share stays high at every setting of the budget; the hook adds
enough time per act to matter; or the platform does not put the added text where its page says.

### D6. The gate on what enters a running window

**Depends on.** D1 (an item's cost is fixed when it enters), D2 (tiers T4 and T5), D5. H D10.10, H D5.6.

**Alternatives.** (a) The first design: growth per call is counted per kind and taken as given; one bypass, by
which a large one-off read goes to a helper. (b) A hard cap on the tokens a call may add. (c) A gate run by a
program at every tool call, with a set point.

**Ruled out.** (a): growth is the term every later call pays (D1), and it is left unsteered ("nothing caps what
enters a running window", B4: true at the grain of a call or an item; H admits work by place and refuses a new
place at the line). Its bypass is kept, as one case of the gate. (b): the field this idea comes from
describes a share held near a set point by feedback, not a hard cap, and its follow-up paper finds a fixed count
worse than a threshold; and a hard cap starves the act that truly needs a long read.

**Choice.**
1. *A read is cut to what the act needs.* When a session asks for a whole file and the act concerns one place in
   it, the hook rewrites the call to the place's range (the map knows where a name lies) and says in a line what
   was left out and how to ask for more.
2. *Large output stays in the record.* A command's output above the set point is written to a file by the tool's
   wrapper; the window gets its head and tail, its counts, and a handle.
3. *Bulk reading and searching run in a child window,* which returns a short result with pointers. The parent
   grows by the result only.
4. *A second read of what the window already holds is refused,* with where it is.
5. *The set point.* Cutting pays when (size saved × the calls left) exceeds (the chance that the extract proves
   too small × one more crossing). Both sides are measured per kind of act (D10). A session may always ask past
   the gate by saying so; that is counted.
6. *What is never cut:* the text of the place being changed, and what the entries delivered at the act point at.

**Why.** "Enter smaller" is the first of the four ways of D1. In the mushroom-body field one feedback holds the
share of entries that fire near a set point, in proportion to how hard the layer is driven; the biological texts
call it a graded brake and the paper on the circuit suggests why it is feedback ("perhaps because the fragility of
sparse coding requires the error-canceling logic of feedback"). A normalising step comes first there, so that a
strong input does not set more entries than a weak one; here, a long file does not take more of the window
because it is long. From the database field: a large one-off read is kept out of the pool altogether, and reading
ahead pays only with a reasonable chance of use; the failure a large one-off read causes there has its own name.
Kit v2's rule for what a worker is handed is kept: exact text made by programs, never a summary of code; the gate
hands exact ranges. The platform pages, opened: a hook on a tool call can change the call's input, and a
sub-agent "runs in its own context window" and "returns results".

**Rests on.** record: `research-tree/build/units/context-tree-2/FIELD-MUSHROOM-BODY.md` (M1, M3, M9);
record: `research-tree/build/units/context-tree-2/FIELD-DATABASE.md` (DB2.2, DB2.7);
record: `research-tree/build/units/context-tree-2/REFUTATION.md` (A8, its second door; B4);
record: `docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` (D5 point 6; D10 point 10);
record: `harness-kit-v2/ARCHITECTURE.md` (section 4, part 6; 13.2 B13);
teaching, opened: docs-cc-hooks (the changed input of a tool call), docs-cc-sub-agents, mushroombody-lin2014;
journal t8-0107; assumption: a hook can rewrite the range of a read as its page says (not exercised);
count first: how often a cut read is followed by a read of the rest; the tokens per call that enter and are never
referred to again.

**Refuted if.** Cut reads are followed by reads of the rest so often that calls and tokens rise; or checks fail
more often with the gate on, because the extract hid code the change needed.

### D7. The write path: filed as written, tested when filed, trusted by witness

**Depends on.** D3. H D6: a finding counts when its entry is in the ledger, and the hook lets no next place be
taken without it. Kit v2 section 6: what a program cannot check in an entry is a hint.

**Alternatives.** (a) The first design: a fixed form whose fields a program checks; entries merged with the latest
value winning; every entry carried forward on equal terms. (b) A model reviews every entry. (c) No entries, only
what programs observe. (d) Filing apart from finding; a test at entry from both sides; trust by witness; marks
that count against.

**Ruled out.** (a): the form can be right and the claim wrong, and with "the latest value winning" a wrong entry
replaces a right one in the note every successor reads (B6: the risk is moved "from a late summary to an unchecked
note"). The form and the forcing are kept. (b): a reading by the same model is not a check; copies of one design
fail alike (kit v2 13.1 A7, 13.3 C10). (c): a window also holds understanding that no program observes (H D1,
break 4); without the claim it is lost.

**Choice.**
1. *Filing is not finding.* An entry is filed by a program under exact keys computed from its attached part
   (place, hashes, ids), and the key is kept with it, so that a hit can be checked against it. The store's views
   are not consulted to reshape the entry: the claim is stored as written. Finding goes by D4.
2. *The test at entry, by a program, from both sides.* (i) Form: one claim, a kind, what it rests on. (ii) Every
   pointer and name in it resolves (D5 point 4). (iii) Useless: it repeats a settled entry on the same keys; it is
   then not filed as new and counts as one more confirmation of that entry. (iv) Dangerous: the entries, joins and
   rulings on the same keys that it may contradict are put in front of the writer at that moment; the writer says
   "supersedes, because" or "differs, both stand"; the program records the state. The program does not judge who
   is right.
3. *Trust by witness.* An entry is unconfirmed when filed. It becomes settled when something that is not the same
   model reading again agrees with it: a check that passes and cites it, or an act within its reach that used it
   and whose check then passed. How many witnesses a kind of entry needs is a set point (D10). The owner's word
   settles a ruling.
4. *A delivery that goes wrong counts against the entry.* Delivered, used, and followed by a failed check or a
   correction: a mark against it. After enough marks it is contested and is no longer delivered as binding.
5. *Unconfirmed entries are delivered as hints, labelled,* never as binding.
6. *Originals stay.* A better version is a new entry that points at the old one. A view shows the settled one; a
   contested one is shown as contested.
7. *Kept from the first design:* the entry forced at every place boundary, and its three write-ahead rules.

**Why.** In the memory field the path that files an item is not the path that finds it, and the textbook gives the
reason: while an item is stored, the store's own connections must not shape it, "otherwise the new external
pattern ... will not be stored in the network, but instead something will be stored that is influenced by the
previously stored memories". The same field's first stage makes near-repeats the same on purpose, so that a repeat
finds its old entry; here a repeat becomes a confirmation. The database's hash table is the model for the filing
key: the same key always gives the same slot, the key is stored beside the value so that an entry can be checked,
and a collision costs time and never a wrong answer. The immune field tests every new entry from both sides,
useless or dangerous, with the forbidden set shown at the place where entries are made, knows that the test
leaks, and so guards again at the moment of use; a match that is not confirmed there is not left idle, it is
turned down ("a state of long-term hyporesponsiveness"). Two critical differences shape what is taken. There a
witness costs nothing, cells being made by the billion; here a second reading by a model is paid, so the witnesses
are checks and use followed by a pass, which cost nothing extra. And there the target fights back; a codebase
does not, so the part of the field that hedges against an adversary is left. The field also names the price of
favouring what was hit before: an old entry answers first for a target that is like but not the same, and the
right new one "will stand little chance". The guards here are the hash (D4), the marks against (point 4) and the
flag of D9 for an entry delivered to too many different acts.

**Rests on.** record: `research-tree/build/units/context-tree-2/FIELD-DENTATE-CA3.md` (DG3, DG6, DG9, DG10);
record: `research-tree/build/units/context-tree-2/FIELD-IMMUNE.md` (IM5, IM6, IM7, IM12; section 4);
record: `research-tree/build/units/context-tree-2/REFUTATION.md` (A5, B3, B6);
record: `research-tree/build/units/context-tree-2/REFUTATION-ADD-C.md` (section 4);
record: `docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` (D6 points 2 and 3);
record: `harness-kit-v2/ARCHITECTURE.md` (section 6; 13.1 A7 and A10; 13.3 C10);
teaching, opened: dgca3-rolls-textbook-2023 (B.3.1.1), immune-hogquist-tolerance-2012 (the second signal),
immune-oas-review-pmc8546681; assumption: use followed by a passing check is evidence for an entry (a check can
also pass for other reasons); assumption: a writer shown what its entry may contradict answers well enough to be
worth the tokens; count first: entries later found wrong, and how far each had been delivered; the share of
entries that never get a witness.

**Refuted if.** Wrong entries reach as many successors as before; most entries stay unconfirmed for good, so that
nearly everything is delivered as a hint (the first design's position at a higher price); or the test at entry
costs more calls than the mistakes it prevents.

### D8. Routing: which window does which work; his split and merge

**Depends on.** D1, D2, D5. H D2 (the line), H D3 and D4 (split, merge, redistribution), H D6 and D7 (the ledger,
one writer, epochs, a commit before any session is told), H D8 (the hook and the keeper). His words on a threshold
of 40 % and on two sessions below 100 K.

**Alternatives.** (a) The first design: a line per kind, W* = F + sqrt(2Rg); an early half-split when a forecast
end window passes the line; redistribution; a merge only at a hand-over; a packing margin from the spread of
forecasts. (b) A fixed share of the window. (c) A fresh session for every place, always. (d) One test per unit of
work, from the present state: which window, if any existing one, is the cheapest place for it.

**Ruled out.** (a) as the trigger: five of its acts rest on forecasting the calls a whole range will still take,
which H marks as an assumption and which work on code makes hard (A10); and a test on fill alone enforces a signal
known to be right for one of three costs (B7a point e). Its ledger and its line stay. (b): H's own argument, that
a share is computed from nothing. (c): a chain's working set is live from step to step; kit v2 keeps a chain in
one hand and says plainly that no field read gives a way to move understanding from one worker to another.

**Choice.**
1. *The test.* Before a unit of work (a place, or the next step of a chain) is handed out, the dispatcher compares
   the windows it could go to. For a window X of size W, let D be the tokens in it that the unit does not need
   (dead weight for this unit) and S the part of the unit's working set it already holds. Let m be the calls the
   unit is expected to take and r the price of a fresh start (the packet and the first call). Then, about:
   - counted: the unit stays in X if D·m < r + S;
   - on the meter: it stays if 0.01·D·m + (the chance of a lapse per call)·W·m < r + S, the right side at fresh
     weight.
   The unit goes to the cheapest window. A fresh one is always among the candidates.
2. *This one test is his split and his merge.* Split: the unit's working set is elsewhere, so it does not follow
   into the window before it. Merge: two units whose working sets overlap go into one window, because the second
   finds S large and D small. Continue: a chain stays, because its working set is what the window holds.
3. *Which weighting rules.* Where the two agree there is nothing to choose. Where they differ the meter's rules,
   since the plan's meter is the limit that binds, and the counted figure is shown beside it. If a count finds a
   fill above which mistakes rise, that line overrides both.
4. *No large window is parked.* H has this rule for a session that stopped (H D6.6); here it holds for any wait. A
   session that would wait longer than its cache lives is ended at its entry, and
   its work resumes from what is on file, because waiting costs nothing without a window, and a resume after a lapse writes
   the whole window fresh.
5. *No forecast of a whole range.* The test uses the present state and one unit's m. An m wrong by a factor of
   two changes the outcome only near the margin.
6. *The backstop.* H's line per kind stays, recomputed with the measured price of a start, with compaction
   blocked above it as H has it. Reaching it is logged as a failure of the routing.
7. *His figures.* The 40 % threshold: the fixed share gives way to the test, and a line remains as the backstop.
   Two sessions below 100 K: after every replacement a window is back at catalog plus packet, which is that size
   or less; two such windows are merged whenever their next units overlap. In his picture windows go down and
   then merge. Here they go down at every boundary of locality, by themselves, and merge by the same test.
8. *The owner's conversation.* The same test says when it is due; a program cannot move him. H's prepared
   successor stays. Added inside the conversation: work goes to child windows by default (D6), what binds his
   question is delivered on his prompt (D5), and its catalog is cut for its kind (D2).
9. *Kept from the first design:* ranges and owners as ledger entries written by one program; the epoch; the commit
   before any session is told; only unclaimed places move; the drain; the hook that holds the line; the keeper
   that starts successors without anyone typing; no merge of a running session for being small.

**Why.** By D1 an item costs its size times its residence, so a window is the wrong place for a unit when what it
would make the unit re-read, D·m, exceeds a start. The operating-systems text's cure for work whose working sets
exceed memory is admission control; this is admission per unit. The database field states the aim of a
partitioning as work that touches one partition only; the first design used what is read together as a
tie-breaker among borders (A9), and here the overlap of working sets is the test itself. Kit v2's rule 10 already
sends a ready place "where it finishes soonest, counting what must still be read"; this is the same rule in
tokens. The vessel field gives the caution that decides the form: a local reading is the right thing to hold
constant only where that can be shown from the tier's own cost law, and it misleads elsewhere. Fill alone is such
a reading, right for one cost of three, so it is kept as the backstop only, and the test carries its cost law in
the open. Arithmetic on H's own formula, not a forecast: W* − F = sqrt(2Rg), so a start ten times cheaper puts the
line about 3.2 times nearer the start; the cheaper a start, the more often the two weightings agree.

**Rests on.** record: `docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` (D2 points 1, 5, 7 and 8;
D3; D4 point 1; D6 points 2, 6 and 8; D7 points 1 to 4; D8 points 1, 2, 5 and 6);
record: `research-tree/build/units/context-tree-2/REFUTATION.md` (A2, A7, A9, A10, A13; B7a point e; "What
stands"); record: `research-tree/build/units/context-tree-2/FIELD-DATABASE.md` (DB2.8, DB8.1, DB8.5);
record: `research-tree/build/units/context-tree-2/FIELD-CIRCULATORY-BRANCHING.md` (VB6);
record: `harness-kit-v2/ARCHITECTURE.md` (section 7, rule 10; section 9); journal r57-0175;
assumption: a program can tell live from dead in a window well enough (from the transcript: what later acts
referred to, and what lies within reach of the unit); assumption: the keeper can start, copy and end headless
sessions at the rate needed (as in H and in kit v2; not exercised); count first: on recorded sessions, the tokens
under this test against the tokens under a fixed line; rework after a replacement; the chance of a lapse per call
for each kind of session.

**Refuted if.** A replay of recorded sessions shows the test choosing no better than a fixed line; rework after
replacements at boundaries of locality eats what the smaller windows save; or the price of a fresh start does not
fall with D2 to D5, so that the test nearly always says "stay".

### D9. Upkeep: the store kept in shape off the path, in order of worth

**Depends on.** D2 (the catalog's budget), D3 (views are derived; the marks), D4, D7 (settled, contested, marks
against). H D8.7 (the background programs). His note on the two-store field: "compact by utility, not by size
ratio. A cold level that never paid for itself should not be rewritten."

**Alternatives.** (a) The first design: a program merges the entries of a place and of an area into one current
note, the latest value winning, level by level; idle time prepares starts; what is kept for the next job is rates.
(b) No upkeep: the piles of entries are read as they are. (c) A model goes over the store and rewrites it. (d)
Programs bring views up to date only for keys in demand, in order of worth, in idle time; the general tier is
filled by slow promotion under a budget; what is unused goes cold; what may be wrong is found by hash or by a
clock.

**Ruled out.** (b): H's own argument, kept: what is stored has to stay short, or the next start is as large as the
window it replaced. (a) in two respects: merging level by level rewrites keys nobody reads, and "the latest value
winning" (D3, D7). Its checkpointer, vacuum, loader and statistics are kept. (c): a general form written by a
model drops particulars and can supply typical ones in their place (HC13), and a reading by the same model is no
check (D7).

**Choice.**
1. *Off the path, and only for keys nobody is writing.* Upkeep runs on the keeper's tick and in idle time, never
   inside an act.
2. *A fixed budget, spent in order of worth.* The worth of bringing a key's view up to date is how much the view
   would change (new settled entries, new contests, stale marks since the last view) times how soon and how often
   acts within its reach are expected (the plan's coming places, the rate of deliveries). A queue is kept in that
   order. When a view changes, the views that rest on it, found through the entries' pointers, are queued if
   their own change passes a threshold. It runs until the queue is empty or the budget is spent.
3. *A key nobody asks for is not rewritten.* Its entries stay as they were filed and cost nothing, since no window
   holds them. Its view is made when it is first asked for.
4. *Promotion to the general tier is slow.* Only settled entries are promoted, into a site's conventions (T1) or
   a kind's catalog (T0), under that tier's fixed budget; the entry that earns least leaves, back to the store,
   never deleted. What fits what is already there goes in at once. What contradicts it stays contested, and a
   contest that touches a ruling goes to the owner's page.
5. *Marks of worth are collected while work goes on, also after the fact, and they expire.* A delivery that was
   used, a check that passed on it, a miss it would have prevented, a new entry that bears on it: each is a mark
   written by a program, and marks add up. They are kept beside the entry and not in it, since an entry is never
   rewritten (D3). An unconfirmed entry whose marks have run
   out goes cold: it leaves the lists searched by default and stays reachable by its exact key.
6. *What may have gone wrong is looked for on purpose.* Stale by hash is exact for entries that rest on code, and
   a change that escapes its body marks the entries resting on the users of the changed name as due for a check,
   not only those whose own text changed. For
   the others a clock runs since the last confirmation, and the longest unchecked among those in demand are
   checked again: by a check where one exists, by a lens where none does. No entry's worth is ever set to zero.
7. *An entry that answers too much is flagged.* One delivered to many acts with unlike features has too wide a
   reach or too common an identifier: its reach is narrowed, or it is cut into claims.
8. *Kept from the first design:* the checkpoint of the ledger, the vacuum, the loader that prepares starts between
   two marks, the statistics.

**Why.** His transfer here is "compact by utility". By the method a difference counts only for the inference it
touches, so the six ways in which the two-store field is unlike a log-structured tree do not decide this transfer
(the finishing session's point M2). What the field's result depends on is a bounded budget for going over things,
a signal of worth, and worth as a forecast of need. The budget holds here (the tick and idle time are bounded) and
so does the forecast (the plan and reach). The signal of worth is the weak one: the one formal statement of it,
worth as "the product of a gain and a need term", says of itself that it is "not intended as ... a mechanistic or
process-level account" and that it is short-sighted; so point 2 is a heuristic of that form and an assumption. The
procedure of point 2 is the reinforcement-learning textbook's prioritized sweeping, a machine technique whose own
textbook is the source for building it, and its two stated limits are taken as rules. It needs separate items with
known dependants, which entries of one claim with pointers provide; where one change touches many general entries
the textbook knows no efficient way, which is why promotion is slow and item by item. And a store that only goes
over what it believes useful may never learn that a neglected part has become wrong ("the modeling error may not
be detected for a long time, if ever"); the textbook's remedy is a bonus that grows with the time since an item
was last tried, and the utility paper keeps a floor under every item's worth for the same reason: point 6. From the
field itself: passing on happens only while no input arrives, because the same re-reading in the middle of
activity opens a trace to change (point 1); selection needs a budget and does not replace one; the mark that
selects is separate from the item, can be set afterwards, and fades faster than the item (point 5); what fits is
taken at once and what contradicts takes the slow path (point 4). The further texts the finishing session read
add three things. What the reviews find consistently is not surprise but expected later use (a reward or a test
announced afterwards, an action intended for later), which is the forecast of point 2; and sheer amount of
experience raises replay as well, so use counts as one input to need. The newest account describes selection as
two stages, marks collected by cheap repeated events while awake and a fixed budget spent by those marks offline,
which is the shape of points 2 and 5; its authors call it a hypothesis. And in that account what is not selected
is not removed by an act: it gets too few turns and fades, as an entry here goes cold. Where the worth is kept is
not settled in the texts (beside the trace and fading faster in one account, as a part of the event in another);
keeping it beside the entry is this design's own choice, for the reason given in point 5. In the genome field a
state leaks to neighbours where a border is loose, which is the reason to look behind the second half of point 6.
The immune field adds that under a fixed budget
near-duplicates are waste and competition spaces the entries without a planner, and the memory field that an entry
much stronger than the rest captures cues that belong to others (point 7). The database field's trigger for
compaction is size or overlap, never use; this is where his note leaves the field he starts from, and that is its
point.

**Rests on.** record: `research-tree/build/units/context-tree-2/FIELD-HIPPOCAMPUS-CORTEX.md` (HC2, HC3, HC5, HC8
to HC13; section 3); record: `research-tree/build/units/context-tree-2/FIELD-IMMUNE.md` (IM3, IM4);
record: `research-tree/build/units/context-tree-2/FIELD-DENTATE-CA3.md` (DG5);
record: `research-tree/build/units/context-tree-2/FIELD-DATABASE.md` (DB2.6, DB3.1);
record: `research-tree/build/units/context-tree-2/FINISH.md` (part 2b, M2; part 3, with the paragraphs it added
as section 6 of the two-store field file and of the genome field file);
record: `research-tree/build/units/context-tree-2/REFUTATION-ADD-A.md` (sections 1, 2 and 5);
record: `docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` (D8 point 7);
teaching, opened: hippocampus-sutton-barto-ch8 (8.3, 8.4), hippocampus-mattar-daw2018 (the two terms, "zero
utility", its own limits), hippocampus-stickgold-walker2013 (the marks);
assumption: worth can be estimated from marks that programs write (use followed by a pass; a miss the entry would
have prevented); assumption: no teaching text on how replay selects was had, so this block rests on a textbook for
the computation, three reviews, one opinion article, a textbook author's proposal that is not about sleep, and
one paper (the finishing session looked again by other routes and lists every request), and does not lean on what
the brain does there; assumption: that marks should expire follows one review's account, and a second view is on
file;
count first: how often a view is asked for, per key (how uneven demand is); entries promoted and later found
wrong.

**Refuted if.** Promotion by this worth lowers misses no more than promotion by frequency alone; the general tier,
audited against the record of episodes, holds statements that no episode supports; or demand per key is so even
that ordering by worth saves nothing over bringing every view up to date.

### D10. Self-tuning: every threshold is a set point held by its own errors

**Depends on.** D2 (the chances, the budgets), D4 (the threshold of rarity, the floor of score), D5 (the budget of
a delivery), D6 (the gate), D7 (witnesses and marks), D8 (the margin of the test). Kit v2 section 6: every size is
computed from rates measured on the job.

**Alternatives.** (a) The first design: each size is named "count first", counted once and then fixed per kind
(the budget of the carry list, the packing margin, the drain). (b) Constants set by hand. (c) Kit v2's form: rates
measured on the job, first values from memory. (d) Kit v2's form, with every threshold tied to a priced pair of
opposite errors and moved slowly toward where their costs meet.

**Ruled out.** (b): this repository's rule 7: a parameter is computed from measurements. (a) alone: a threshold
between "too much" and "too little" that is set once sits wrong as soon as the work changes; the field the idea
comes from holds its set point by feedback for that reason.

**Choice.**
1. *The pairs.*

| set point | set too low, it costs | set too high, it costs |
|---|---|---|
| the floor of score and the budget of a delivery (D4, D5) | deliveries never used: their size × the calls left | misses: things read or worked out again, acts against a binding entry |
| the rarity an identifier needs to list an entry (D4) | entries that answer acts they do not bear on | entries not found |
| the gate (D6) | tokens that enter and are never referred to again | extracts too small, and a second read |
| the catalog's budget (D2) | mistakes in a session's first calls | its size on every call |
| witnesses needed and marks tolerated (D7) | wrong entries delivered as binding | right entries stuck as hints |
| the margin of the routing test (D8) | replaced too early: rework, reading again | replaced too late: dead weight carried |

2. *Where each set point goes:* to the point where the next unit of the one error costs what the next unit of the
   other costs, under the cost law named for it (counted tokens, the meter, or mistakes).
3. *Where the figures come from:* programs, from the ledger and the transcripts; first values per kind from kit
   v2's memory. Nothing is asked of a model.
4. *Slowly, and off the path.* A set point is moved between jobs or at a level boundary, by a bounded step, with a
   dead band around it. Inside a job only the brake of point 5 acts.
5. *A brake that scales with the crowd.* Within one delivery, the more candidates clear the floor, the higher the
   floor is for that delivery: the budget is fixed and the best win.
6. *A reading is steered by only if its cost law is named.* Fill alone is such a reading for one cost of three; it
   is the backstop (D8) and nothing else.
7. *What is not adapted by use:* under which identifiers an entry is listed. That follows from the entry and from
   how rare each identifier is in the store.

**Why.** In the mushroom-body field the share of entries that fire is held by a graded feedback and not by a
threshold alone; with thresholds alone, sparse firing lies in a narrow band between silence and firing at
everything, and the paper on the circuit suggests that is why feedback is the main mechanism. His words for that
field, "retuned as the workload shifts", are supported in a narrower sense than they suggest: the texts show a set
point held against a lasting disturbance over days, and do not show adaptation to what is asked for. So the
adaptation to use in this block does not rest on that field. It rests on the rules the kit round took from a
control textbook: a correcting loop acts on the deviation and forgives a poor model; delay in a loop gives
overshoot and swings; all-or-nothing correction overreacts and a dead band tames it. Those rules are used as that
round wrote them down, each with its place; their texts were not opened here. The immune field gives the brake of
point 5: an inhibitor raised in proportion to the number of matches keeps the output for weak matchers flat
whatever their number; and it gives the form of every row above, speed, sensitivity and specificity being "hard to
achieve all at once". The vessel field gives point 6.

**Rests on.** record: `research-tree/build/units/context-tree-2/FIELD-MUSHROOM-BODY.md` (M3, M4, M8);
record: `research-tree/build/units/context-tree-2/FIELD-IMMUNE.md` (IM2, IM10);
record: `research-tree/build/units/context-tree-2/FIELD-CIRCULATORY-BRANCHING.md` (VB6);
record: `harness-kit-v2/ARCHITECTURE.md` (section 6, its last paragraph);
record: `docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md` (rules P52, P56 and P59, used as written
there and not opened at their texts); teaching, opened: mushroombody-lin2014;
assumption: the two errors of each pair can be counted by programs at the rate real jobs give (a few events a job
may be too few to steer by); count first: both rates of every pair, on recorded sessions.

**Refuted if.** The loops swing; or the counted errors are too few and too noisy per job to move a set point the
right way more often than not. The set points then fall back to fixed values per kind from memory, which is kit
v2's form.

### D11. The plug into kit v2, and the platform facts it rests on

**Depends on.** D1 to D10. Kit v2 as compiled: eleven parts, three lanes, the ledger, eighteen rules; none of it
built. H D9 and D10. His words: it "has to be plugged into the whole harness", "not an independent tool".

**Alternatives.** (a) The first design: the window side of kit v2's dispatcher, ledger, loader and hook; pruning in
place declared closed because kit v2 runs no worker through the API. (b) A tool beside the kit with a store of its
own. (c) A part of kit v2 that uses its map, its site record, its ledger and a hook, and keeps open the doors the
first design closed, wherever the platform has them.

**Ruled out.** (b): H's own argument, kept: two records of who owns what and two watchers; and his words. (a) in
one respect: "no pruning in place" is the platform's limit for an interactive session, and for the rest it is a
choice inherited from a kit that is not built (the refutation's A8).

**Choice.**
1. *What each part of kit v2 gives.* The map and memory (part 1): the place path, the identifiers, reach (the
   users of a name; inside its body or escaping), what changed together; and across jobs the counts of what is read
   together, how rare each identifier is, and every set point. The loader and the site record (part 3): tier T1;
   the site record is the store's part for an area. The ledger and the dispatcher (part 5): the entries with their
   marks and lists, the windows' manifests, the routing test, the keeper. Workers (part 6): already one place per
   window; they gain delivery, the check of names and the tested entry. The landing line (part 8): its classing of
   a change sets reach and marks entries stale. The sorter and the whole-check runners (parts 7 and 9): their
   results are the witnesses. Lenses (part 10): a witness where no check exists, from a clean window.
2. *What kit v2 has to add.* Entries of one claim with the attached part; the lists per key; the summaries at the
   inner nodes; the hook at the act (delivery, the check of names, the gate); the test at entry and the witness
   states; the routing test beside its rule 10; the upkeep jobs of D9; the manifests and the counts of D10; a
   catalog per kind of session.
3. *By lane.* Lane 2, short workers: tiers T1 to T3, and little dead weight to begin with. Lane 1, chains,
   planners, a specialist or a merger that runs long: the whole method. The owner's conversation: D8 point 8.
4. *What can run before kit v2 exists.* The counts need only transcripts. The hook at the act can be tried on one
   long session with a small hand-made store and the map of one repository. The backstop's pieces (a line held by
   a hook, a blocked compaction) exist or are settings. The lists, the routing and the upkeep need the ledger and
   the dispatcher.
5. *Three doors kept open.* (i) Child windows: used by the gate from the start. (ii) A loop the harness runs
   itself: the API can clear old tool results by rule, oldest first, leaving a placeholder, and the state marks of
   D3 say which results are dead. Every clearing rewrites the cache after the cleared point, so it is priced by
   D8's test like a replacement. Not used while kit v2's workers are Claude Code sessions. (iii) Compaction
   steered by the carry list: the first design's backstop, kept.
6. *The platform facts, with how each is known.*

| fact | how it is known |
|---|---|
| a hook can refuse a tool call | exercised here (journal t8-0107) |
| a hook can add up to 10,000 characters, inserted where it fired and read on the next request | read in the hooks page, opened; not exercised |
| a hook can change the input of a tool call | read in the hooks page, opened; not exercised |
| a sub-agent has its own window and returns results | read in the sub-agents page, opened |
| the API can clear tool results by rule, oldest first | read in the context-editing page, opened; not open to a Claude Code session |
| the cache matches an exact prefix; a fork reads its parent's cache; a main session's cache lives an hour, a helper's five minutes | H D10.6 and D10.11, as read there; not exercised |
| a program can start, copy, resume and end headless sessions | H D10.4 and kit v2 section 12; not exercised |

7. *Where this meets kit v2's own rules.* "No trained part" is kept: the features are exact identifiers and reach
   is the map's. A trained ranker could take the place of the score later, under kit v2's own condition (it beats
   counting plus retrieval on repositories it never saw). Kit v2's rule for an entry (what a program cannot check
   is a hint) becomes the states unconfirmed and settled. Its running account per site becomes views by demand.

**Why.** His words. Kit v2 already holds a key space made by a program, a state kept outside the sessions, a start
from the work as the ordinary path, and a rule that sends work where least must still be read. What it lacks, as
the first design does, is a path from an act to what bears on it beyond the site record of the act's own area, and
a test of what its workers write. Kit v2 names its own failure mode here: many small workers make many small
silent decisions, and four things must stand against that, one of them "each worker's entry reaching the next
start at that site". Delivery by reach makes an entry reach every place it bears on, not only the same site. On
the doors: before a limit is accepted, ask whose it is (kit v2 13.3, C3).

**Rests on.** record: `harness-kit-v2/ARCHITECTURE.md` (sections 4, 6, 7, 9, 12 and 15; 13.1 A2; 13.3 C3);
record: `docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` (D9; D10 points 3, 4, 6, 9, 10 and 11);
record: `research-tree/build/units/context-tree-2/REFUTATION.md` (A8, A13);
record: `research-tree/build/units/context-tree-2/FINISH.md` (part 2a, C7: what of the first design can run
before kit v2); teaching, opened: docs-cc-hooks, docs-cc-sub-agents, docs-api-context-editing;
assumption: every part of kit v2 named here works as its document says (none is built or exercised);
count first: the share of a job's calls made by sessions other than short workers.

**Refuted if.** Kit v2's map cannot give identifiers and reach at the grain of a place on real codebases; the hook
does not behave as its page says; or on real jobs nearly all calls are made by short workers whose windows hold
little dead weight anyway, so that what this method adds there is delivery, the check of names and the tested
entry, and the routing has nothing to do.

### D12. His eight notes and the database field, placed

**Depends on.** D1 to D11. His eight notes. The method as learned: a transfer is judged inside the source field
(the connection there between the mechanism and its result; the features that connection depends on; no known
critical difference in the target); afterwards its standing is "worth investigating"; fields that pull apart are
situated by context or adjudicated by the standing of their evidence; several fields pointing one way add no
strength by their number.

**Alternatives.** (t1) Take each note's "steal" as worded. (t2) Take only what database engineering itself
supports. (t3) Start from his three aims; for each function find the mechanisms that serve it in any of the nine
fields; take each through the test; and where a restated mechanism is a known machine technique, build it from
that technique's own texts and take from the natural field the reason to look and the list of failures.

**Ruled out.** (t1): the field sessions found his wording at odds with the texts in a dozen places (two readings of
the grid code joined in one sentence; "hashing is the first"; a "hard cap"; edits "in place"; equal cross-section
"because" of drag; an aggregate that is error-bounded by itself), and a note that ends in a "steal" presupposes
the solution, which the practitioners' first step warns against. (t2): his direction; and the database material
read holds no answer to the unseen miss or to a summary with a bound (its field file, section 9).

**Choice.** One row per note; "taken" names the block.

| his note | taken, and where | what it depends on in its field, and whether that holds here | not taken, and why |
|---|---|---|---|
| Grid cells: several periodic codes, lookup is a match, an insert splits nothing | several independent exact keys per entry and appended lists (D3); a name that matches no valid name is flagged (D5) | unrelated keys; few valid keys in a vast space; a table of valid keys in the path of every lookup. Holds for names in code: the map is that table | its arithmetic of increments and its range beyond one period (nothing here has a distance to count along); nearness, which that code loses. It is taken as computer arithmetic with known limits: whether any animal uses it is unsettled in its own field. The other reading's sizing of levels is not used, because programs walk the index and no level is read by a model |
| Hippocampus and cortex: fast store, slow store, replay by utility | two parts never answered one from the other (D3); upkeep off the path in order of worth, in two stages (marks collected while work goes on, a fixed budget spent by them offline), the long unchecked checked again (D9) | a bounded budget, a signal of worth, need as a forecast. Budget and forecast hold; worth from marks is an assumption | "an LSM tree": nothing is moved between the stores, and no second store of notes is built. Surprise as the selector: what the reviews find consistently is expected later use |
| Dentate gyrus, then CA3: separate, then complete | filing by exact key apart from finding by features; a repeat is a confirmation (D7); recall from a part, with a score and a floor (D4) | the store must not shape what is filed; a measure of match from outside; a way back from a hit to the content. The first holds by construction; the way back is the pointer with its hash | the attractor store itself (one nearest answer, no "nothing here", collapse past capacity where codes are shared); "hashing is the first" for the separating step: a hash is exact and blind to likeness, so it is the filing key instead |
| Mushroom body: a likeness-keeping code, a cap by competition, retuned | listing under the most specific identifiers by one common threshold; competition under a budget; "met before" (D4, D5); the gate's set point (D6); feedback (D10) | features on which alike means something; a normalising step; a check of candidates. Features: exact identifiers, to be counted first; the check is D4 point 3 | a hard cap and a fixed count; adaptation to use as something this field shows (it shows a held set point); the published scheme as a lookup (it makes keys only) |
| Chromatin: sequence against fold, co-use, a cold tier | the map's order as base; state marks on the entry laid over it; nothing moved; the neighbourhood opened first (D3, D5); "cold" as the state an entry falls back to, with nothing spent to put it away (D3, D9); the list of read events kept, and counts derived from it (D3) | a base order that already gives most locality; marks that survive a restart. The first is to be counted; the second holds | a square table of co-use (largely predictable from a label per item, and an average, not one job's truth); fixed borders in the store (they mix what lies between them); a cold tier inside the window (everything there is paid for) |
| Immune repertoire: priced errors, entries tested, rewriting on a hit | chance times harm in place of frequency (D2); the test at entry from both sides, the witness, marks against (D7); a false-positive rate set by a filter's space (D4); the brake that scales with the crowd (D10) | a fixed budget; harm that differs from item to item; a hit that is seen. The budget holds; the harm is an assumption; a hit is seen only where a program records it | the square-root share as a law; a second witness by a model (paid here, free there); the hedge against a target that fights back |
| Circulatory branching: each tier sized from its own cost | the method: tiers with their own two costs, the smallest unit first, effort where the share is (D1, D2); a reading is steered by only if its cost law is named (D8, D10) | two opposed costs per tier and a known load. The cost law here comes from the platform's own facts | the tree's shape and both of its junction rules (blood passes every tier once; a token is paid on every call) |
| Barnes-Hut: a summary at the inner node, opened by an accuracy budget | summaries that compose from the children's, a program's opening test, fineness by distance, the widest reach as the number about content (D4) | an answer that is a sum; a distance; numbers about the content at the node. Holds for filters, counts and reach; the distance is the map's neighbourhood, to be counted | a summary of content standing in for a particular fact (that is not a sum); a test blind to content (its worst case is unbounded in its own field) |
| Database engines, the field he started from | the base order with secondary lists; filters; the average-access-cost form; write-ahead entries; epochs, one writer, a commit before telling (D2 to D4, D7, D8; much of it kept from H) | an engine sees every miss and moves a page unchanged. Neither holds for a session: D5 and D7 are the stand-ins | compaction by size, merge on fill, a tree as the only access path |

Where fields pull apart, and how each case is settled. Frequency (the buffer pool) against a flatter share (the
immune field): situated by context in D2, and adjudicated: the pool's rule is measured engineering in its own
field, the flatter optimum is one model paper. Keeping apart against completing (the memory field's own trade):
decided by the act, since filing separates and finding completes. Fixed borders against grouping by state (the
genome field's own conflict): borders for ownership only. A cap over the whole population against a count that
varies (the similar-items method): one threshold, a regulated share.

**Why.** The practitioners' steps are followed in their order: define the challenge from the aims before looking
at any solution; restate each mechanism without its field's words and true to its source; then ask of each
restatement whether it gives "new insights or simply validate[s] existing design approaches". Where the
restatement is a known machine technique (lists per term, filters, the method of finding similar items, remainder
arithmetic, the tree code, a priority queue for going over a store), that technique's own texts say how to build
it, and the natural field adds the reason to look and its failures. The survey of analogy puts "multiple analogies
supporting the same conclusion make the argument stronger" among guidelines that are "frequently too vague to
provide much insight", so eight fields pointing one way leave a part at "worth investigating"; what lifts it is
evidence of another kind, from sessions themselves, which is step 0 of section 6. The synthesis text names the
commonest fault, an activity taken for a mechanism: a structure taken from a field is an activity until it is said
what a session does in response to it, and section 6 says that for each aim. Its tools for sources that conflict
(juxtapose, reconcile, adjudicate, consolidate, situate) are the ones used in the paragraph above.

**Rests on.** record: `research-tree/build/units/context-tree-2/REFUTATION.md` (part B);
record: `research-tree/build/units/context-tree-2/REFUTATION-ADD-A.md` (sections 1 to 5);
record: `research-tree/build/units/context-tree-2/REFUTATION-ADD-B.md` (sections 2 and 3);
record: `research-tree/build/units/context-tree-2/REFUTATION-ADD-C.md` (sections 3 and 4);
record: `research-tree/build/units/context-tree-2/FINISH.md` (part 2b, M1 to M6; part 1, first half);
record: `docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md` (rules A6 and A15 to A23);
the nine field files named in the blocks above, each at its section on his note; teaching: the six pages of the
practitioners' toolbox (read in full), and, opened: R-sep.1 (the guideline on several analogies), R-rameses.2
(7.1, the five tools); assumption: each "holds" in the table is a judgment from the field files and the places
opened, not a measurement; count first: every count the table names.

**Refuted if.** A part marked "taken" fails where its block is tested (each row stands or falls with the block it
names); or a part marked "not taken" is shown by a count to have its missing feature after all, in which case it
is placed.

## 5. Consistency across the decisions

Checked across the twelve blocks. Each line names what was compared.

1. **One cost law.** D1's law is what D2 places by, what D6 cuts by, what D8 routes by and what D10 tunes by. No
   block has another.
2. **Nothing leaves a window.** D2 and D5 deliver by appending, once; D6 cuts before entry; D8 replaces. No block
   evicts in place. D11's second door is priced by D8's test and is not used with Claude Code sessions.
3. **Programs decide; nothing is asked of a model.** Features, candidates, checks, the opening test, the gate, the
   routing, upkeep and set points are programs. A model writes the claim of an entry and answers when its entry
   may contradict another (D7); both are hints until a witness.
4. **Nothing is overwritten.** D3, D7 and D9 agree: originals stay, views are derived, and the general tier is
   filled by promotion and emptied by demotion.
5. **Trust runs one way.** D7 defines settled; D4 point 3 and D5 point 1 deliver as binding only what is settled;
   D9 promotes only what is settled. No block treats an unconfirmed entry as binding.
6. **One hook.** Delivery (D5), the gate (D6) and the first design's line are one hook at the tool call: it
   refuses, rewrites the call, or adds text, within one budget.
7. **One fence, one ledger, one way to start.** Kept from the first design unchanged: its epoch is kit v2's
   generation, and every start is a start from the work.
8. **Two weightings, named each time.** D1 point 3 states both; D8 point 3 says which rules; D10 point 2 names
   the law for every set point.
9. **His words against the design.** "You want the access method": D3 to D5. "split and merge based on ... the 40
   percent threshold": D8 points 2 and 7. "where it's stored and pruning out shit that doesn't matter": D2, D3, D6
   and D9. "we might not ever have to use compact": D8 point 6, with the first design's blocked compaction.
   "automated just like the B plus tree system is automated": every act in D4 to D10 is a program's. "it has to be
   plugged into the whole harness": D11. "a lot of optimizations, a lot of algorithms": the first design's table
   of database mechanisms stands, and D12 adds his eight notes.
10. **What was reopened while writing.** After the finishing session checked the refutation against the first
    design, six statements about that design were corrected in this text: what it does about the start and its
    price; its rules on lapses; that "the latest value winning" holds in its note and not in its ledger; its
    pinned class; its admission by place; its paths beyond the place key. After its check against the method
    texts, two reasons were changed: the cost law is derived from the platform's facts and not carried over from
    the vessel field (D1), and the square-root share is not taken as a law (D2). After its last part, on the
    missing sources, three blocks were sharpened and none changed its choice: D3 says that open is kept up by work
    and that the list of read events is what is kept; D9 collects marks while work goes on, spreads "due for a
    check" along reach, and names expected later use as what the reviews support; D12's rows for those two fields
    follow. The notes go through the decisions one by one.
11. **Left open on purpose.** Whether fill lowers quality; how far exact identifiers predict need; whether a
    session heeds what is delivered. No block assumes any of the three either way without saying so.

## 6. What the method predicts, and the tests that would refute it

Nothing below has run. By the method, the counts of step 0 are not an extra for later: several fields pointing one
way leave a part at "worth investigating", and evidence from sessions themselves is the other half of the
argument.

**How each aim is supposed to come about.** The context, what the harness does, what the session has to do in
response, and what is predicted. The third column is where the design can fail without any program being wrong.

| aim | in this context | the harness | the session's response the outcome needs | predicted |
|---|---|---|---|---|
| fewer hallucinations | a session about to write at a place that a ruling, a join or a settled entry binds, none of it in its window | delivers it at the first touch of the place; refuses a call that breaks a binding a program can check | it reads what binds before it writes, and follows it | fewer acts against a binding entry |
| | a session uses a name that does not exist | flags it, with the nearest valid names | it corrects the name before it acts | such names stop reaching a check |
| | a successor relies on what a predecessor noted | tests the entry when filed; delivers it as binding only after a witness | it treats a hint as a hint | wrong entries reach fewer successors |
| | a fresh session without working knowledge of the machine | delivers a tool's facts when a command names the tool | it uses them | a session's first calls show no more mistakes than its later ones (on file: 0.93 to 1.13 against 0.58 per 100 calls) |
| fewer tokens | a session starting on a place | starts it on a small packet and brings the rest at the act | it does not spend calls finding its footing | calls and tokens to the first state-changing call fall well below the hand-overs on file (17 calls and 2.33 M for a coordinator) |
| | a read or an output larger than the act needs | cuts it and keeps the rest in the record | it works from the extract and asks for more only when short | fewer tokens enter that are never referred to again |
| | the next unit's working set is elsewhere | routes it to another window or a fresh one | none | the dead share of a call's tokens falls |
| never compacting | a window that would near its backstop | has replaced it earlier; compaction stays blocked | it files its entry at the place boundary when the hook requires it | no compaction fires; the backstop is reached rarely, and logged |

**Arithmetic, not a forecast.** In the first design's own model, on its figures for the one kind measured: a
carried start of 80 K in place of 169 K, and a price of a start of 0.233 M in place of 2.33 M, give 105 to 113 K a
call at the best point, against 247 to 273 K. Both effects are assumed. The first design names the same two moves
with its own estimates.

**What the method itself costs.** In tokens: every delivery (its size times the calls left, within the budget of
D5); an entry per place (a few hundred tokens, as in the first design); the writer's answer when its entry may
contradict another; a lens, where an entry has no check to witness it. Without tokens, as programs: the features,
the lists, the checks of candidates, the gate, the routing and the upkeep. In time: a program run at every tool
call. These are paid whether or not the method works; step 1 reads them against what is saved. Doing nothing more
than compacting earlier is an arm of step 3.

**The steps, inner first. Each is judged before the next is paid for.** Of the counts of step 0, (1) and (3)
decide between this design and the first one; the others set sizes.
- *Step 0: counts on recorded sessions, no model call.* (1) What windows are made of, by use: per call, the shares
  of catalog, packet, items referred to again, items never referred to again, and the model's own output. (2) The
  working set per kind of act. (3) A replay of the access path: for each thing a session read again or worked out
  again, would reach or shared identifiers have brought it; and at each setting of the budget, what share of the
  deliveries would have gone unused. (4) Names used that did not exist. (5) How wide reach sets are; how much
  co-use is not adjacent in the map's order; whether what is read together repeats across jobs. (6) Tokens under
  the routing test against tokens under a fixed line. (7) The first design's own counts, kept: start, growth and
  price of a start per kind; the cache-read share of first calls; lapses per waiting session; mistakes by band of
  fill. On transcripts from repositories that are not his as well, where they can be had.
- *Step 1: the hook at the act, on one long session,* with a small hand-made store and one repository's map,
  against the same work without it. Read: acts against a binding entry; names flagged and corrected; deliveries
  used; calls to the first state-changing call; tokens that enter and are never referred to again; checks failed.
- *Step 2: the write path, on one job with two successors.* Entries tested and witnessed, against entries merged
  with the latest winning. Read: wrong entries that reach the successor; rework.
- *Step 3: the routing, on real jobs,* paired with stock as shipped, with an earlier compaction at the same token
  count, and with the first design's line. Read: tokens per accepted unit of work, counted and on the meter, fresh
  and cached apart; time; compactions fired; the reader's check of hand-over fidelity that the first design keeps
  from the trial fixed on 14 November; faults found after the hand-back. Each job at least twice per arm, and on
  repositories that are not his.

**What refutes the method.**
- *Composition.* Step 0 (1) shows little dead weight in the windows of sessions that run long. The routing and the
  gate then have little to give.
- *The access path.* Step 0 (3) shows reach and shared identifiers bringing little beyond the place key, or
  deliveries mostly unused at every setting. D4 and D5 then fall, and the cheap start with them; what is left is
  the first design with a tested write path.
- *Heeding.* Step 1 shows sessions acting against delivered bindings as often as without delivery. The first aim
  then has no mechanism here either.
- *The start.* The calls to a first state-changing call do not fall. The routing test then nearly always says
  "stay", and the design shrinks to the first design's line.
- *Tokens.* In step 3, tokens per accepted unit are not below the earlier-compaction arm's, counted and on the
  meter.
- *Entries.* Wrong entries reach as many successors as with entries merged the first design's way.

**Order of the measures.** Hallucinations first (acts against bindings, names that do not exist, wrong entries
carried on); then tokens, counted and on the meter; then time; then quality after the hand-back.

## 7. What is established, what is assumed, what has to be counted first

| standing | what |
|---|---|
| established, with its source in the block | the platform facts as read in their pages (only a hook's refusal has been exercised here); the first design's measured figures as it cites them; the arithmetic on them |
| derived here, not measured | the cost law of D1 (from "nothing leaves a window" and "every call re-reads it"); the placement rule and the routing test, which follow from it |
| assumption, each named in its block | a session heeds what is delivered; a miss noticed late costs more; worth can be estimated from marks; a program can tell live from dead in a window; the map gives reach at the grain of a place; use followed by a pass is evidence for an entry; kit v2's parts work as its document says |
| count first, each with how it is counted | what windows are made of by use; the working set per kind of act; what each route of the access path would have brought; unused deliveries; names that did not exist; the width of reach sets; co-use against the map's order; the routing test against a line; both rates of every set point |
| worth investigating, and no more | every part taken from another field (D12) |

## 8. Limits

- One session of one model family wrote it, from field files written by sessions of the same family. Nobody else
  has checked it. The counts and the trials are the check.
- Nothing was measured in this step.
- Kit v2 is not built; this is written against its document and changes with it.
- This session did not read the method texts in full. It worked by the kit round's rules, opened five places, and
  used the finishing session's check of those texts (read whole once it was complete). Two books of the method material were read whole by nobody on the design
  side; that session's helpers extracted passages from them, and no choice here rests on those extracts.
- Still not had, after the finishing session looked again by other routes: a course or textbook text on how replay
  in sleep selects; the proof of the paper that reads the fly's circuit as likeness-keeping hashing, and any
  course text on that circuit; a chapter of a standard textbook on chromatin; anything on immunodominance. D4, D9
  and D12 say where each bears, and no decision rests on any of them. A preprint that tests the hashing reading
  against the fly's measured wiring is listed for the owner's word and was not fetched.
- Complexity is itself a source of faults: twelve blocks, none exercised. The steps of section 6 bring the design
  up from the inside, and no outer part should be built over an inner one that has not held.
