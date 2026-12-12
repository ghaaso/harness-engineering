# Finish: the three parts the field sessions left undone (finisher, session 0cdb1b15, Fable, 2026-12-02)

For the designer. Written as I go. **In it now: part 2a** (every statement about the design, checked against the
design), **part 2b** (how the additions combine a field with database engineering, checked against the method
texts), **part 1** (what the method texts change: the three that `METHOD.md` works by, then the others) and
**part 3** (the missing sources: five texts got and read, the rest listed with every request made). All parts
are in. A last note at the end says what I read in full and what I did not.

**Standing.** Nothing was built, run or measured. I am on the refuter's side: I repair nothing in the design and
design nothing. "H" is the design, `docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md`; "H D5.2" is its
block D5, point 2; line numbers are H's.

**Read by me in full for part 2a:** H, all 1,418 lines; `REFUTATION.md`; `REFUTATION-ADD-A.md`, `-B.md`, `-C.md`; the
nine `FIELD-*.md` files; `METHOD.md`; the three hand-overs. **Not opened:** the `.passages.md` files; H's notes file;
kit v2's own document; the database course notes. So a statement that turns on the wording of a course note or of
kit v2 is marked "not checkable here".

## Part 2a. The statements about the design, against the design

### The result in short

Most of it holds. Every quotation from H that the four files give is in H at the place given, and every piece of
arithmetic on H's figures comes out as stated (A1's 247 to 273 K, 62 to 68 %, 194 to 202 K, 158 to 183 K, 105 to
113 K; the "under a tenth" of the flat curve). **Eighteen statements do not hold as written.** The first five change
a finding the designer may be building on.

**C1. "H leaves the size of a start and the price of a start nearly untouched" (A1; short version item 1; the state
file's summary of the refuter) is not what H says.** A1's ranking of the levers (F, then R, then the timing n) is
right, by H's own formula. But H does act on F and R. D5 is the block for them: what a start holds, as pointers and
not as content (D5.2, D5.4, lines 478 to 497); one batched read, "the first thing a start is built to cut" (D5.8);
inline or pointer by a rule that counts an unused item on every later call (D5.9); a ranked list cut at a budget
(D5.10); the fixed start cut per kind (D5.12). D2.7 and D8.7 (iv) work on R (a batched read, a prefix loaded ahead,
starts prepared off the path). H also gives its own figures for the result: a start near 100 to 110 K against the
roots' measured 169 K (D2.3, D2.7, D4.7) and R of about 0.2 M against 2.33 M (D2.7), both marked as estimates. These
are the two moves A1's own arithmetic prices at 105 to 113 K a call. And H says itself that its token case rests on
"starts made cheaper, and work divided before it enters a window" (section 2, last paragraph). *What still stands
of A1:* (a) the means for R are a batched read and kit v2's loaded prefix, neither built, and R after them is one
assumed figure (H section 7); (b) the fixed start, 60 to 90 K and so more than half of a pruned start, has one rule
and no figure (D5.12); (c) nothing shortens what a session must read to do a place except carrying pointers and
the plan's items (A3, which stands); (d) D3, D4, D7 and most of D8 act on when a session is replaced and where its
range is cut, on a curve H calls flat. So the finding is "H has the right levers in one block and no measure of
what they bring", not "H ignores them".

**C2. "Nothing in H works on lapses" and "H does nothing about a cache lapse and a fresh start" (A7; short version
item 5; the list "never considered") is wrong.** H has four rules on lapses: a waiting session's lapses lower its
line (D2.1, lines 373 to 375; D2.8, the term λ); after a stop longer than the cache's life a session is started
from the work and not resumed, "since a resume then writes the whole window fresh" (D6.6, lines 868 to 870); wakes
of a waiting planner are batched because each wake is a full re-read (D7.6); the loader's clock is the cache's life
(D9.3) and a blocking checkpoint is ruled out for the same reason (D6, c3). On the fresh tokens of a start: a
successor is a copy of a loaded prefix, "so its reading is paid ahead" (D3.3), and H names the count that decides
it (D10.6, "count first"; D10 "Refuted if", third clause). *What still stands of A7:* H keeps the count line
although its own arithmetic puts it about a fifth dearer on the meter for a session that never waits; nothing
orders work so that a window stays inside its cache life; and beyond the copied prefix no rule says what sits in
the stable front of a window and what in its changing tail.

**C3. "A pointer is opened one item at a time, with no opening of the neighbourhood first" (ADD-C 3.4; its author
marked it as doubtful) is contradicted for the start of a session.** At a start H opens the neighbourhood first, in
two ways: the new session is a copy of the loaded prefix of its range's site, to which its brief is appended (D3.3,
lines 615 to 616; D11, "scan sharing": one prefix "copied by every worker of the area"); and what the plan names is
read "in the successor's first call, side by side ... never one item a call" (D5.8). Only the later opening, during
the run, is item by item and on the model's own move (D5.5). So the field's order "the neighbourhood, then the
item" (CH9) has a counterpart in H at a start and none during a run.

**C4. "The latest value winning: a wrong entry replaces a right one", "a collision is settled by overwriting" (B3,
B6; ADD-A section 3; ADD-C 4.2, which left it open) holds for the note a start reads, not for the record.** Every
entry is a numbered ledger record (D6.1); records are "archived, never deleted" (D6.5, line 862); new entries stand
"beside the merged note until the next merge" (D11, line 1176). So H does keep the first version, which is what
IM7 asks. What H lacks is anything that leads a session from the current note back to an entry it overruled, or
that marks that two entries on one field disagreed.

**C5. "On the meter H's line is dearer than no line" (short version item 5; the state file's summary) is not H's
arithmetic.** H D2.8 says the count line is about a fifth dearer than *the meter's own best line* (about 430 K) for
a session that never waits. Against no line at all H computes nothing. A7's body has it right; the short form does
not.

The other thirteen, each with its place:

- **C6. A9, "registered reads ... used only to choose among borders".** Three uses: the tie-break at a cut (D3.2
  iii); the test for a wrong split (D4.5, which B5 itself cites); the notices to a session (D6.4, D7.3). None of
  them groups work by co-reads ahead: that part stands.
- **C7. A13, "nothing of it can run before kit v2 exists".** Step 0 of H's own pilot is counts from transcripts
  with no model call (section 6); a line held by a hook exists already as kit v1's window ceiling (D9.4; D10.10);
  blocking a compaction and switching idle compaction off are settings and one hook (D10.7, D10.8). What needs
  kit v2 is the ranges, the keeper's four acts, the guards and the loader.
- **C8. The list "never considered (no alternative, row or sentence found)" is wrong for five of its eleven
  items.** An access path other than the place key: three rows of D11 (inverted index, placed as search for exact
  text and "the map's users of a name"; vector index, declined; key filter, "in part"). Cache lapses: C2. A cap on
  what enters a running window: D5's alternatives (b1) and (b2) with D5.6 for a large read, and the admission test
  by place (D3.9); not at the grain of an item or a call, and never as a competition. More than one order for the
  same thing: D11's row on row and column layouts, "a lens reads one angle across places" (in part; kit v2).
  Relief inside the owner's conversation: it "is not woken at all: it gets a page" (D7.6), besides D8.5. The other
  six items of the list stand: I found no sentence in H for a substitute for the fault, a test of an entry's
  content, promotion by worth, recall from a part, a stated error on a stored summary, or the make-up of a window
  by use.
- **C9. B1, "every thing has one address, a path box / area / place".** One address per thing holds. But only a
  place has that path (D1, break 8). An item's address is a pointer of one of three kinds, "path and lines, commit,
  ledger id" (D1, "page"); a note sits on its place or area (D11, "index-organised storage").
- **C10. ADD-C 4.3, "read at least twice has no reset and no brake against many weak items".** The count is taken
  "in the stretch" (D5.2), so it starts anew at every hand-over; and the carry list is "ranked and cut at a budget,
  pinned items first" (D5.10), which is a brake on many items. What stands: nothing between the two reads resets
  the count (the item changed, or proved wrong), and H does not say how items below the pinned ones are ranked.
- **C11. The pinned class is left out by B2, B6, ADD-A section 2 and ADD-C 4.1 and 4.6.** A start carries "always"
  the owner's words that bind the range, the decisions that bind it, the open items and what it must not touch
  (D5.2, lines 480 to 482; D3.3), ahead of anything chosen by plan or count. Two consequences. ADD-C 4.1's "the
  rule leans the wrong way for anything rare whose absence is costly" applies only to what is outside the pinned
  class and the plan. And ADD-C 4.6's "nothing puts what a note must never contradict at the place where an entry
  is written" needs splitting: the binding set *is* in the window of the session that writes the entry, from its
  start, by pointer and id; what is missing is a test of the entry against it at the place boundary (D6.2 and D11
  check that the entry exists and has its fields).
- **C12. A12, "the rows that would change what a call reads are the 'no' rows".** Several "yes" rows change what a
  start holds and so what every call re-reads: short value inline or pointer, items read twice, pre-fetching,
  the pointer expanded only when used, the merged note, the catalog cut per kind (all D5 or D8.7). True of the
  "no" rows is that they are the ones that would take something out of a *running* window.
- **C13. ADD-C section 5, "no guard against the old entry that wins by age" (IM12).** H has two rules here with
  opposite leanings. For notes the *latest* wins (D8.7 iii), so IM12's failure is not that rule's; its failure is
  B6's (a new wrong entry over an old right one, in the note). For the carry list what was used before is
  favoured (D5.2, D5.9: p from past hits), and there IM12 applies.
- **C14. ADD-A section 2, "H has one store of notes".** True of notes. But H does keep a general store apart from
  the record of episodes, which is what ADD-A says the field argues for: the fixed start, "the catalog" (D1, the
  table's first row; D5.4; D5.12), loaded by every session and changed only where "a miss ... was measured". So B2's
  "two tiers exist in H" is better read as catalog and record than as entries and merged note.
- **C15. B4, "nothing caps what enters a running window".** Nothing does at the grain of a call or an item. At
  the grain of a place the dispatcher admits work only if the projected window stays under the line (D3.9), and the
  hook refuses a new place at the line (D8.1).
- **C16. A3, "'what else changes when this changes' [is] not keyed by place".** For code H has two paths to it: the
  map's "users of a name" (D11, "inverted index") and the notice to a session when something it registered a read
  on has changed (D6.4, D7.3). For a decision, a ruling, a dead end or a symptom A3 stands.
- **C17. ADD-C 3.4 and section 5, marks of use "not used to bring forward together the items that are in the same
  state".** The items read at least twice in a stretch are carried forward together, as pointers, inside one range
  (D5.2). What stands: marks of use do not group work or ranges, and they do not open content together.
- **C18. B8a, "the rule that only programs may summarise".** Programs merge (D8.7); the model writes each entry
  (D5.3, D6.2), as A5 says. What H rules out is a model's summary of everything (D5, r6) and a model as watcher
  (D8, a2).

### Point by point

"Confirmed" means: I opened H at the place and it says what the point reports.

**`REFUTATION.md`, the short version.** 1: arithmetic confirmed, account of H corrected (C1). 2: confirmed in A3's
wording; the short form ("nothing in it shortens what a session has to read") overstates, see C1 (c). 3:
confirmed; H names the second gap itself (D1, break 4; D5.3, last sentence) and not the first: none of D1's eight
breaks is the unseen miss. 4: confirmed, with one figure to keep beside it: by the counts H cites a fresh start
(0.93 to 1.13) is worse than a running session (0.58) and better than one just compacted (1.35), and compaction is
the arm H compares itself with (D2.2). 5: corrected twice (C2, C5). 6: confirmed (D1 and D3 "Refuted if"; D3
"Rests on"; D9.5). 7: confirmed for what H offers (D8.5; D8's assumption); that this session "burns most today"
comes from another state file, not from H: not checked. 8: confirmed; all six places are in H where B7a (c) puts
them; D5.11 states a price without a rule; on the smallest unit see B7a below. 9: confirmed (D5.4, D5.5, D11); at
a start a program decides what is open (D5.2, D5.8, D5.9), during a run the model does.

**Part A.**

| point | verdict | what to keep beside it |
|---|---|---|
| A1 | arithmetic confirmed; account of H corrected | C1. Also: H has one lever on g, the bypass of large reads (D5.6, D3.7) |
| A2 | confirmed | every quotation is at its place (D9.6, D3.9, D4 and D9 "Refuted if") |
| A3 | confirmed, one detail corrected | C16; the short form of it overstates (C1 c) |
| A4 | confirmed | H has two seen faults of another kind: an act on a place no longer owned is refused with the owner named (D3.5, D7.2), and a stale read is notified (D6.4). Neither sees what a session never loaded. A PreToolUse hook sees each act before it is sent (D10.10, D8.1): H uses that to hold the line, not to bring anything |
| A5 | confirmed | H states the loss itself and bounds it "to one place" (D5.3; D6.6); the entry holds "decisions, findings, reasons, dead ends" (D5.3), written by the model |
| A6 | confirmed | as item 4 above |
| A7 | corrected | C2, C5 |
| A8 | confirmed, one ground added | H gives a second reason against clearing in place even where a program runs the loop: it "invalidates cached prompt prefixes", so "each clearing is paid as a rewrite of what follows it" (D10.9). A8 quotes only the first. H lists both doors itself as what would refute it (D10 "Refuted if") |
| A9 | confirmed, one word corrected | C6. Also: where work is not on code the keys are plan items in plan order (D1, "key") |
| A10 | confirmed | H's fallback needs no forecast: the line trigger and the roll-over read only the fill (D3.1 b; D3 "Refuted if" 3). "Work on code has a long tail" is not from H: not checked |
| A11 | confirmed | the nearest counts H plans are "how often a carried item is never read" (D5 "Rests on") and places landed per stretch (D3) |
| A12 | quotations confirmed; one sentence corrected | C12. Its judgment that "node size by medium" joins two different reasons turns on course note 08, section 3.1: not checkable here |
| A13 | corrected in its heading | C7 |

**Part B.**

| point | verdict | what to keep beside it |
|---|---|---|
| B1 | confirmed, one phrase corrected | C9. The hashing row (line 1246) is about dealing work out, as ADD-A says |
| B2 | confirmed, two things added | C11 (the pinned class), C14 (the catalog). "Statistics ... are rates, not content" is right (D8.7 v) |
| B3 | confirmed, one statement placed | C4 |
| B4 | confirmed at the grain of a call | C15 |
| B5 | confirmed | C6; nothing in H groups work by what is in use now, apart from C17's carry list |
| B6 | confirmed, three things added | C4; C11; and two checks of content that H does have: a new session "checks its brief against the record" before it writes "taken" (D3.5), and a change to code counts only when it has landed through kit v2's guards (D6.2). Neither tests a finding or a decision |
| B7 (from H alone) | confirmed | H calls its planners leaves too (D9.3), so "one tier of sessions under a program" is H's own picture |
| B7a | confirmed, one qualification | (b) "the smallest unit is taken, not derived": H does give a place an upper bound, after the fact: one whose working set does not fit "goes back to its planner to be cut" (D3.7). It is found by repeated hand-overs, not sized ahead. (e): the keeper reads a second quantity, the open load (D8.2); the hook's line is on the fill alone |
| B8, B8a | confirmed, two details | (c) "nothing far": the brief does carry the borders, "what it must not touch" and the binding decisions by id (D3.3); no account of what other ranges hold. (d) "an account kept on the place itself" is in D11 only, not D1. C18 |
| the list "declined" | confirmed, all six | |
| the list "never considered" | five of eleven corrected | C8 |
| the [2nd] list | confirmed | with B7a's qualification, and this: H keeps notes at two levels of the key, place and area (D8.7 iii), each merged from its own entries; the area's is not built from its places' |

**`REFUTATION-ADD-A.md`** (its author read H section 2, D5, D8 and four rows of D11; the four line numbers it gives
are the right rows). Every statement about H in it is confirmed, with C14 added and one gap closed: section 2 asks
whether H D6 answers "no clock since an item was last confirmed". It answers a part. A running session is told
when something it registered a read on has changed (D6.4, D7.3): that is driven by the change, for items a session
is holding. Nothing re-checks a stored note that no session holds, and no item carries an age. ADD-A's statement
stands.

**`REFUTATION-ADD-B.md`** (its author did not open H). Every statement in it about H is taken from `REFUTATION.md`
and is confirmed against H:
- Section 2 point 1, "one address by levels" and "the levels come from kit v2's map": yes, for a place (D1, break
  8: "kit v2's box, area and place"). H derives neither the number of levels nor the step between them; its one
  rule on levels is that a level with one child is removed (D11, "trie, radix tree", in part). C9 applies.
- Section 3 point 2, the hook that can add text and is not used to bring what bears on an act: confirmed (D10.10;
  used in D6.4, D8.1, D3.3). See A4's row for what the hook sees.
- Section 3 point 3, "needs a trained part": the row is there (D11, line 1222), and it cites kit v2's rule. It is
  about the course's vector index, which takes its vectors as given. ADD-B's point, that a likeness-keeping index
  needs features and not training, is about the field and is not contradicted by H.
- Section 4, never considered "a second address for a thing or a competition for entry into a running window":
  confirmed, with C8 and C9.
- Its map from old entry numbers to new fits every use the refutation makes of them (B1: G7 to G9; B4: M3, M4,
  M5, M7). The `.passages.md` files were not opened.

**`REFUTATION-ADD-C.md`** (its author opened H at single lines). The eight statements of `HAND-OVER-C.md`:

| addendum | verdict | the place in H |
|---|---|---|
| 3.2, a test for a border that parts what belongs together, none for what was wrongly joined | confirmed | D4.5 is the first. H does cut a range that is too large or too busy (D3.1 a and c, D3.7), but those test fill and load, not harm from what shares a window |
| 3.4, no opening of the neighbourhood first | corrected | C3; and C17 |
| 3.5, a border placed from the reads of one job | confirmed | registered reads belong to the running job (D7.3); what is kept for the next job is rates and window figures per kind (D8.7 v, D9.3). The ghost lists stay in the record (D5.2) and are not used for borders |
| 3.8, the key order fixed before use, only the cuts follow use | confirmed | D1 "key"; D3.2; the re-pack keeps key order (D4.4) |
| 4.1, carried by plan and by frequency; chance of need from past hits | confirmed, one class added | C11 |
| 4.3, "read at least twice" has no reset and no brake | corrected | C10 |
| 4.5, an unneeded carry priced in expectation; no rule on the particular item | confirmed | H counts "how often a carried item is never read" per kind and feeds p and the budget (D5.2, D5.9, D5 "Rests on"). Nothing acts on the one item, and nothing sees "read and not used" |
| 4.6, the forbidden set not shown where an entry is written | split | C11 |

Its other statements about H: 3.1 (borders are asked to do the grouping) and 3.9 confirmed; 4.2 completed by C4;
4.4 confirmed (D6.4); section 5's two table rows stand with C3, C10, C13 and C17 applied.

### What could not be checked here, and why

- A12 on node size, and every "sound reading of DB..." line under "What stands": they turn on the course notes.
- Anything that turns on kit v2's own text (what a registered read records; rules 10 to 15): H's quotation only.
- A13's 18.67 M and item 7's "burns most today": another state file.
- `FIELD-DATABASE.md` section 9, on what the course material does not hold: the first refuter's statement.

## Part 2b. How the additions combine a field with database engineering, against the method texts

**Read by me in full for this**, from `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\D\text\`:
the survey of reasoning by analogy (the encyclopedia article, sections 1 to 5, both files; "the survey" below); all
six pages of the design practitioners' toolbox ("the toolbox"); the training text on synthesis by mechanism,
sections 1 to 9 ("the training text"). These are the three that `METHOD.md` works by.

**`METHOD.md` itself.** Its points 1 to 5 are faithful to the texts at every place it quotes; I found each
quotation in its text (the survey 2.3, 2.4, 3.3.1, 3.3.3, 3.4, 3.5.2, 4.1; the toolbox, "Biologize" and
"Abstract"; the training text 2.1, 2.2, 7.1 and its table 5). Point 6 ("whose limit") is not from these texts; it
is from kit v2. What `METHOD.md` leaves out is in part 1 below.

**The additions.** Each one works in the form the method asks for: the mechanism with what it rests on in its own
field, then the features a transfer would need, then "a reason to look, never a proof". Six places need a
correction or a label.

- **M1. The standard of the test is "no known critical difference", not "every feature shown".** The survey's
  second condition is that "there must be no critical disanalogy between the domains", and a feature is a critical
  difference when it is "known to lack" a counterpart in the target (3.5.2). So the lines "for sessions, this
  needs" hold two different cases, and the files do not always say which. *Known absent:* the inference fails. The
  additions have four of these and treat them rightly: the collapse past capacity does not carry over to notes
  filed by key (ADD-A section 3); a cold tier held inside the window (ADD-C 3.9); a summary with a bound for
  knowledge that does not add (B8a, break 1); the shape of the vessel tree (B7a). *Not shown either way:* the idea
  stays "worth investigating", and what settles it is a count on the session side. Most of the lists are of this
  kind (features on which likeness means something; a worth a program can read; whether a miss costs more the
  later it is seen).
- **M2. A difference is critical only for the inference it touches** ("what counts as essential should vary with
  the analogical argument", the survey 3.3.3). ADD-A 1.4 lists six differences between the hippocampal system and
  a log-structured store and concludes that his picture "does not survive the method's test". All six are in the
  texts. But they test the sentence "that is an LSM tree" (one source compared with another). His transfer is a
  different argument: "compact by utility, not by size ratio". For that one, the features that count are those
  the field's own result depends on: a bounded budget for going over things (HC12), a signal of worth (HC9), and
  worth as a forecast of need (HC10). Of the six differences only two bear on it (the trigger is idle time and an
  expiring mark, not fullness; the work per item depends on its relation to what is stored). So the picture
  falling does not take the transfer with it. ADD-A says as much in its 1.1; its 1.4 should not be read more
  widely.
- **M3. ADD-C 4.1 puts the immune field's "square root" result as a determination and names two of its
  conditions (a fixed budget; a miss that costs more the later it is noticed). A third is missing.** A
  determination holds only if source and target agree on every factor that fixes the outcome (the survey 4.1). In
  the field the result also rests on this: more entries allotted to a target bring its first recognition sooner,
  in proportion (FIELD-IMMUNE, IM2: "harm that grows with the time until first recognition"; IM4). A carried item
  in a session is carried or not. Nothing on file says that carrying "more" of an item makes a miss be noticed
  sooner. Without that factor what carries over is the weaker form: price an item by frequency times harm and not
  by frequency alone, and below a cut-off carry nothing (IM2's last case).
- **M4. ADD-C section 6 (a): "the training text's rule, to reconcile conflicting findings by their contexts, is
  the only tool in the three texts".** The same passage of the training text gives five (7.1, "Conceptual
  tools"): juxtaposing, reconciling, adjudicating "based on the quality of research", consolidating, situating.
  And the survey gives one more for analogies that conflict: a "clearly superior" rival analogical argument
  defeats the weaker one (2.3). Part 1 says what follows.
- **M5. ADD-B section 5 calls its treatment of the two readings of the grid code a reconciling by context.** For
  a design that is fair: each reading is a code with its own conditions. For the biology they are two rival
  accounts of one set of data, and the tool is adjudication by the standing of the evidence. FIELD-GRID-CELLS G14
  has that evidence: the measured ladder is what the nested reading derives, and the theorists of the remainder
  reading leave open whether any animal uses it. So "nature runs it" is weak for the remainder code. What is
  strong for it is the arithmetic, which is a machine technique with its own textbook (G9). The designer should
  take the remainder code as a piece of computer arithmetic with known limits, not as a natural index.
- **M6. B7a (a), "H holds the field's central form".** The likeness is that both costs are a sum of one part
  that rises with the size of the unit and one that falls. That is a loose formal match (the exponents differ),
  and the survey warns that a structural match "can come cheap" and is "at best a fallible marker" (3.4). B7a
  draws only a method from it and lists where the transfer breaks, which is the right use.

**The grouping across fields in `REFUTATION.md`, part B, "In short".** This is the toolbox's one step for several
sources (sort the restated strategies by shared mechanism, context and constraint: "Emulate", tip 1). The first
refuter made it from passages; the three additions corrected who belongs where. After their corrections, checked
against the field files: (1) a bounded store in which something chooses what stays: hippocampus (HC3, HC12), immune
(IM2 to IM4), and CA3 only as a proposal (DG5); **not** the mushroom body, whose competition picks what the present
input sets (M3). (2) Likeness: three fields code or match by it (M5; DG9; IM1), one retrieves by it (DG4), and only
one prices the error (IM2, IM3); "with the error priced" is wrong for DG4 and for the mushroom body. (3) Two
organisations side by side: HC1 with HC14, and CH2, where they also weaken each other. (4) A guard on what enters:
the immune field only (IM5, IM6); the dentate step tests nothing.

## Part 1, first half. What the method texts change in the way the fields are combined

Three things the round's method did not carry, each from a text read in full.

**1. Adding fields does not add strength; another kind of evidence does.** The survey says its scheme does not
"accommodate reasoning with multiple analogies", and counts "multiple analogies supporting the same conclusion make
the argument stronger" among guidelines "frequently too vague to provide much insight" (2.2, 3.1). ADD-B and ADD-C
report this correctly. What the survey does offer: analogies "of moderate strength" are combined "with other forms
of evidence to yield strong conclusions" (3.6.2); and "the greater the extent of our ignorance about the two
domains, the weaker the analogy" (3.1, G3). For this work: eight fields pointing the same way still leave an idea
at "worth investigating". What can lift it is evidence of another kind from the target itself, which here means
the counts on recorded sessions that the refutation marks "count first". They are not a later step after the
design. By the method they are the other half of the argument.

**2. The training text is the one text whose subject is ours, and it gives the way to combine.** Its subject is
an intervention on agents who reason: "an intervention itself does not directly cause outcomes; it is the
participants' reaction to the opportunities provided by the program that triggers the change"; "a mechanism is not
inherent to the intervention, but is a function of the participants and the context" (2.1). A harness is that: it
gives a model resources (a brief, a note, a hook's line) and the outcome comes from what the model does with them.
ADD-C section 6 (c) says only the text's form carries over; I read it as carrying over more than any other text in
the bank. Its way of combining sources:
- The unit is a theory at middle range, written as "in this context, this mechanism gives this outcome", and
  evidence from anywhere is aligned "against the element of program theory to which" it refers (2.2, 7.1). The
  work starts from the outcome and goes "backwards and outwards" (4.1).
- Evidence from outside the programme is sought on purpose "where it can be reasonably inferred that the same
  mechanism(s) might be in operation" (table 3; 5.3, case study 5). That is a second warrant for using his eight
  fields, beside the survey's: not "sessions are like a nucleus" but "the same mechanism runs there, in another
  context".
- The comparison is of one mechanism across contexts (7.1, "The logic of comparison"). Sources that conflict are
  handled by the five tools of M4. Each piece of evidence is weighed by relevance and by rigour, piece by piece
  and not source by source (section 6); building a theory needs less rigour than testing one (5.1).
- Its named commonest fault: activities taken for mechanisms, and outcomes "assumed to be caused by the
  program" (table 5). The refutation uses this against H (A6). It applies as much to the fields: a structure
  taken from a field is an activity until it is said what a model does in response to it.
*What this changes.* The refutation sets the fields against H one at a time (B1 to B8a). The training text would
set each field's evidence against one stated theory of how his three outcomes come about in a session, mechanism by
mechanism. Two examples of what that gives. (a) *Frequency against the flattened allocation* (ADD-C section 6 (a)
names this conflict and leaves it). Situated: choosing by frequency is right where every miss costs the same and
every miss is seen, which is the buffer pool (FIELD-DATABASE DB0.3, DB0.4); the flattened allocation is right where
harm differs by target and grows with delay (IM2). So the question for sessions is one count: does the harm of a
miss differ much from item to item? H's own answer for the items it knows to be costly is to pin them (C11).
Adjudicated: the buffer-pool rules are engineering measured in their own field; the flattened optimum is one
model paper whose derivation is not on disk (FIELD-IMMUNE section 1). (b) *The same mechanism in several fields.*
Read across the nine field files, eight mechanisms recur; the table is the alignment the method asks for. It is
made from the field files, it ranks nothing, and it designs nothing.

| mechanism, in plain words | where it runs (entries) | what differs between those contexts |
|---|---|---|
| a bounded store, with a rule for what is kept or gone over again | HC3, HC10, HC12; IM2 to IM4; DG5; M6; the buffer pool (DB2.1 to DB2.3) | what is bounded (time for replay, entries, links, frames); what a miss costs (the same for all in the pool; by severity and delay in IM; by what it would change in HC); whether a hit or a miss is seen (always in the pool; by physics in IM; not in a session, A4) |
| a code or a match by likeness | M5; DG9, DG4; IM1; the vector index (DB5.5) | where the measure of likeness comes from (the nose's channels; learned; physics; given vectors); what comes back (graded answers in M6; one nearest item with no "nothing here" in DG4); whether a wrong match is checked (always in the hashing method's own field, M5, M9) |
| two organisations of the same content, kept apart | HC1, HC14; CH2; row and column layouts and several access methods (DB3.2, DB0.8); the tree near and the grid far (BH7) | the reason for two (two kinds of question in HC and DB; state against position in CH; near against far in BH); whether they compete (CH2) |
| a guard when an entry is made and another when it is used | IM5, IM6, IM10; DG3; HC5; the key kept beside the value (DG10); spare range that shows a damaged key (G10) | what is tested (a forbidden set in IM; fit to what is known in HC5; exact equality in DG10); what a witness costs (nothing in IM; a model's read in a session, ADD-C 4.3) |
| a size derived from the cost that governs the level, smallest unit first | VB3 to VB5; G13; M2; node and page size by medium (DB0.2); H D2 | which two costs (VB1, VB3); what is fixed first (the capillary in VB4; a resolution in G13; nothing in H, B7a) |
| a short stand-in used in place of the content, under a test | BH3, BH4; the summary and filter per file (DB3.1); the general form (HC4, HC13); a label per item (CH12) | who runs the test (a program on stored numbers in BH and DB); whether the error is bounded (only for sums in BH; exact "not here" in DB; false particulars in HC13) |
| a cheap "met before" signal, apart from recall | M7; HC16; the filter and the ghost cache (DB5.1, DB2.3) | graded or exact; whether it fills up (M7) |
| upkeep on a selection, away from the live path | HC2, HC8; IM7; background writing and compaction (DB2.6, DB3.1); the rebuild at every step (BH2); the loops (CH2b) | whether it can run beside live input (yes in DB; no in HC8); what it costs to keep doing (fuel in CH2b; a full rebuild in BH2; a closed site and copies in IM7) |

**3. The toolbox, read whole, has two steps the round skipped and one test it can still use.**
- *Define* comes first: say what the design must do, "for whom, and in what context", as a question neither too
  broad nor too narrow; a statement that "presupposes too many details about the solution" is its example of too
  narrow. Each of his eight notes ends in a "steal", which is of that form. The field sessions corrected for it by
  writing each mechanism from the field's own function first and his note point by point after. The designer
  should start from his three aims as the question, not from the eight steals.
- *Discover* (named on the process page; its own page is not in the bank): look for models "that need to address
  the same functions and context as your design solution". The eight fields were named by him, not found by a
  search on a function. Nothing was looked for on the functions the refutation finds unserved and no field
  covers, the unseen miss (A4) above all. That is a gap of the round, not a fault of a session.
- *The test* ("Abstract", tip 6): does the restated strategy "give you new insights or simply validate existing
  design approaches?" Several restatements land on known machine techniques (likeness-keeping hashing, remainder
  arithmetic, tree codes, a priority queue for replay). There the field adds a reason to look and a list of
  failures; the technique's own field is the better source for how to build it.

**Where the scope of these three texts is short for this task.** (a) No text gives a rule for how much several
analogies add; point 1 is all there is. (b) On reviewing a finished design the bank has the toolbox's "Evaluate"
page (judge against the criteria and constraints set at "Define", look at the whole system, name what blocks
feasibility, repeat) and the training text's table 5. That is thin, and it is what the first refuter did in part
A. (c) The training text takes its examples from social programmes; nothing in it is about machines. Part 1,
second half, says whether the other texts close (a) or (b).

## Part 1, second half. The other texts of the bank

**Read by me in full:** the primer on structured analytic techniques (`cia-tradecraft-primer.sq.txt`, "the
primer"); the three sections of the systems engineering handbook, on logical decomposition, on defining a design
solution and on decision analysis (`nasa-se-4-3`, `-4-4`, `-6-8`, "the handbook"); and `gale-framework.txt`.
**Not read by me:** Heuer's book and Ulrich's book, 704 KB together, which my window could not hold beside the
rest. The primer is built on Heuer's book and gives its techniques in short form. What was done about the two
books is at the end of this part.

*A correction first.* `gale-framework.txt` is not a text "on evaluating" (as `HAND-OVER-A.md` lists it) and not on
design. It is an article on a way of analysing interview material in teams drawn from several disciplines: a table
with one row per case and one column per topic, each cell a short summary that keeps its pointer to the source.

What these texts add to the way the fields are combined:

1. **A rule for weighing explanations that compete (gap (a) above).** The primer's method for it: name "all the
   reasonable alternative hypotheses", then set every piece of evidence against every one of them, "rather than
   evaluating the plausibility of each hypothesis one at a time"; work "on disproving hypotheses rather than
   proving one"; a piece of evidence that fits every hypothesis is "unimportant to determining which hypothesis
   is more likely correct"; ask "what evidence is not being seen but would be expected"; report the weaker ones
   too ("Analysis of Competing Hypotheses"). ADD-C section 6 guessed this text might hold such a rule; it does.
   *For this work:* the refutation judges H alone, which was its brief. A field fact that would be true under
   any design of a session store (a bounded store needs some rule for what stays) tells nothing between designs.
   The facts that do tell are the ones where two candidate rules predict different things, as in M4's example of
   frequency against priced harm.
2. **Several sources are not a substitute for one good one.** "Having multiple sources on an issue is not a
   substitute for having good information that has been thoroughly examined"; judgments get "anchored to weak
   information", and the caveats once attached to them are "forgotten or ignored over time" (the primer, "Quality
   of Information Check"). The framework article says the same of counting cases: a statement such as "13 out of
   20 participants said X" is "meaningless" where the cases were picked on purpose and not drawn to represent
   anything (its "Discussion"). The eight fields were picked on purpose. So "four of them run a store of fixed
   capacity" (REFUTATION part B, "In short") carries no weight as a count; and each field finding has to keep its
   standing with it when it enters a design. The field files carry that standing (HC10 "how sure"; CH2 "standing
   in the texts"; DG14; G14); the short forms in the refutation mostly drop it.
3. **A refutation is one-sided by its job, and should be read so.** The primer's contrarian techniques build "the
   best possible case" against a held view, and it warns that such a product must be marked as what it is,
   "otherwise, the reader can become confused" about the balanced view ("Devil's Advocacy"). Its three possible
   results are: the view was sound; it is still the strongest but needs work; it has serious flaws. `REFUTATION.md`
   has a section "What stands", which is the right counterweight. Part 2a above found the overstatements such a
   product tends to make: in C1, C2 and C8 the refutation says H lacks something that H has.
4. **How a finished design is reviewed (gap (b) above).** The handbook gives two checks. *Verify* against the
   requirements: the design "is realizable within the constraints", its requirements trace both ways to what the
   stakeholders expect, and its "decisions and assumptions" are consistent with them (4.4.1.2.7). *Validate*
   against the expectations themselves, with three questions: "Does the system work as expected? How does the
   system respond to failures, faults, and anomalies? Is the system affordable?" (4.4.1.2.8). Part A of the
   refutation fits this without having had it: A6 is an expectation (fewer hallucinations) with nothing in the
   design that traces to it; A9 to A11 are the assumptions; A13 is whether it can be realised; A1 and A7 are
   whether it is affordable; A4 and A5 are how it answers faults.
5. **Which unknowns matter.** "Uncertainty matters in a particular analysis only if there is a non-zero
   probability that uncertainty reduction could alter the ranking of alternatives" (the handbook, 6.8.1.2.4). The
   refutation and its additions name some thirty things to "count first". By this rule the designer counts first
   the ones whose answer would change which design is chosen, and can leave the rest. The handbook also asks that
   the alternatives include doing nothing (6.8.1.2.2), which here is "compact earlier", H's own comparison.
6. **A proven part moved to a new setting counts as a new part.** The handbook warns that the maturity of
   "heritage" parts is overestimated when they are put "into different architectures and operating in different
   environments from the ones for which they were designed" (4.4.1.2.2). That holds for every mechanism in the
   nine field files, the database ones included: proven in an engine or observed in an animal says nothing yet
   about a session.
7. **Functions before parts, and more than one design.** Break the top aims into functions, each described by
   "inputs, outputs, failure modes, consequence of failure"; develop "at least one, but preferably multiple"
   architectures; avoid "a premature focus on a single design"; and because designers "become fond of the designs
   they create", someone has to stay "an outsider" (4.3.1.2.1, 4.3.1.2.2, 4.4.1.2.2). For the combining step this
   says the same as the training text: set each field's mechanism against a function that follows from his aims,
   not against a block of H.
8. **Analogy to a past case** is named once in the primer, in its reading list: sort what is said of the two
   cases into what is "known, unclear and presumed". It agrees with M1.

*So are the two gaps closed?* (a) In outline, yes, by points 1 and 2; nothing gives a weight in numbers, and
nothing is specific to analogies. (b) In outline, yes, by point 4. Both come from texts about analysts and about
spacecraft; neither is about software.

**Heuer and Ulrich.** Two helpers on Sonnet each read one of the two books whole, for a fixed list of questions,
and wrote out the passages word for word with their places: `METHOD-HEUER.md` and `METHOD-ULRICH.md`, beside this
file. That is a helper's extraction and not my reading. A design choice must not rest on it (rule 9): the
designer opens the book at the places those files give. For Heuer the two chapters that bear most are chapter 4
(strategies for judgment, with comparison to past cases among them) and chapter 8 (the method of point 1 at full
length). What came back from the helpers is noted at the end of part 3.

## Part 3. The sources still missing: what was got, what was not, and exactly what was tried

Rules kept: only public titles and addresses left this PC; no sign-in and no bot check was got round; each text
is in its own directory under `research-tree/build/teaching/context-tree/`, with the original, `text.txt` and a
`SOURCE.txt`; of the biology only organising principles are recorded. I fetched these myself with one script and
five web searches, after the start of fetch helpers was refused. What each text says is in the field file
concerned, in a last section whose paragraphs carry the mark [finisher]; nothing else in those files was changed.

**Got, and read by me in full.**

| field | text (directory) | kind by his rule | where its content went |
|---|---|---|---|
| hippocampus and cortex | Rasch and Born 2013, the sections on selectivity and on reactivation (`hippocampus-rasch-born2013-sections`, 40 KB cut from a review of some 400 KB) | a review of book length; not teaching material by itself | FIELD-HIPPOCAMPUS-CORTEX section 6 |
| same | Rolls's textbook, 9.2.8.4 and 9.2.8.5 (`hippocampus-rolls-textbook-2023-s9-2-8`, 22 KB, cut from the file on disk) | textbook; the author's own proposal | same |
| same | van der Meer and Bendor 2025 (`hippocampus-bendor2025-review`, 40 KB) | an opinion article; not teaching material | same |
| chromatin | Hardison's course text, chapter 20 whole (`chromatin-hardison-ch20-chromatin`, 63 KB) | a full chapter of a course text | FIELD-CHROMATIN section 6 |
| same | the online book on contact-map data, chapter 1 (`chromatin-ohca-principles`, 22 KB) | book chapter | same |

**What they change, in five lines.**
1. *"It replays what was surprising or rewarded."* Rewarded holds, most firmly as expected later use. Surprising
   has one text for it now, as that text's hypothesis, and one finding against it as stated (HC10). Sheer amount
   of experience also raises replay. No course or textbook text teaches the selection; this rests on reviews.
2. *Selection is described as two stages:* marking while awake, by cheap repeated events, also after the fact;
   then spending a fixed offline budget by the marks.
3. *What is not selected* is, in the newest account, not removed by an act: it gets too few turns and fades.
4. *"Closed chromatin is the cold tier":* closed is the default and costs nothing; open is made and kept up by
   running work; a neighbourhood is made ready before an item in it is used, as a separate event; a state leaks
   to neighbours where a border is loose.
5. *"The co-access matrix is measurable":* what is measured is a list of events; the matrix is a lossy summary of
   it at a chosen grain, and the list is kept.

**Not got, with every request made.**

*A course or textbook text on how sleep replay selects.* One web search ("lecture notes sleep memory consolidation
hippocampal replay which memories are selected for consolidation course slides"): research papers and reviews
only. A look-up by title in the open archive's index for the teaching article of 2023 on sleep and systems
consolidation (Brodt, Inostroza, Niethard, Born, in Neuron): listed, not open access, no archive copy; the
journal's page was not requested. The review of 2013: the archive's full-text service answered 503; the archive's
own page gave it. Not tried: course sites by name; the 2018 review of replay in memory and planning (open, PMC5847173).

*The fly's mushroom body: all three items.*
- The supplement of the hashing paper with its proof. The course's copy
  (www.its.caltech.edu/~jkenny/nb250c/papers/Dasgupta-2017-supp.pdf): three requests, by https with 120 s and
  240 s allowed and by http with 150 s; each ended in a time-out with 0 bytes. Any further route tried is in the
  note at the end of this part.
- A course or textbook text on the circuit. The primer by Campbell and Turner 2010 in Current Biology: the open
  archive's index lists it as not open access; the address from its DOI returned a page of 2.6 KB without the
  article; the record in its authors' institute repository (repository.cshl.edu/id/eprint/15381/) timed out with
  0 bytes. The online encyclopedia of the field has no article under "Mushroom body" (it answers "There is
  currently no text in this page"). One web search for slides of a university course on algorithms in nature:
  none found.
- Modi, Shuai, Turner 2020: the open archive's index lists it as not open access, with no archive copy. The
  journal asks for a sign-in; not requested.
- *Two leads seen in search results and not fetched.* A classroom edition of the hashing paper by its journal's
  publisher (scienceintheclassroom.org/node/2045): the same paper with teaching notes, so it would add no proof.
  And a preprint of October 2026, "A Connectome Test of the Fly Hashing Algorithm" (arxiv.org/abs/2610.09114): a
  single paper, outside his scope rule and outside the rule on downloads, but it tests against the measured
  wiring the reading his note rests on. It needs his word.

*Chromatin.* A chapter of a standard cell-biology textbook: still not had; the bookshelf that holds it sits
behind a bot check and was not requested. The open textbook leads in `HAND-OVER-C.md` were not fetched: the
round's fetch brief records that this publisher's licence notice forbids such use, which I did not check. Open
courseware was not searched.

*Not in my task and not done:* the immune leads of `HAND-OVER-C.md`; immunodominance is still not covered.

**Removed again, my own downloads of the same hour:** chapter 4 of the course text, fetched by mistake for
chapter 20; chapter 2 of the contact-map book, which is a programming chapter. **Left in place and safe to
delete:** `research-tree/build/teaching/context-tree/_method-reading-copies/`, the two books cut into parts for
the readers.

**Note at the end of part 3: three more routes for the supplement, and what the two readers brought back.**

*The supplement and the primer, further requests (45 s allowed each).* A guessed address beside the paper on its
first author's university pages: 404. The journal's own address for the supplement: 403, a refusal page. The
preprint server's copy of the paper: 403, a refusal page. A refusal to a script is a bot check, and it was not
got round. The primer's record page at its second author's institute answered and holds no link to a file. So
all three items for the mushroom body stand as not had. Reaching them takes a person at a browser.

*Heuer and Ulrich.* Each book was read whole by a helper on Sonnet (nine parts and six parts; each helper reports
every part readable). Their files, beside this one: `METHOD-HEUER.md` (179 passages under five questions) and
`METHOD-ULRICH.md` (122 passages under five questions), each passage with chapter, heading and the words quoted.
**Not checked by me:** I opened neither file, and neither helper checked its quotations against the book after
writing; the Heuer quotations keep the scan's dropped letters. What the helpers themselves put first, in short,
with their places:
- Heuer, chapter 8: weigh each piece of evidence by how far it separates the explanations; prefer the
  explanation with the least evidence against it, not the most for it. Chapters 4 and 14: use a comparison with
  another case to suggest explanations and to find differences; rest a conclusion on it only when the two cases
  are shown alike in every respect that matters. Chapters 8 and 14: an explanation not yet proven is not
  disproved, and "no evidence" counts only where evidence would be expected. Chapters 3 and 7: the mind holds
  about seven things at once, so write a problem down as parts and a table. Chapters 5 and 6: past a minimum,
  more information raises confidence and not accuracy.
- Ulrich, chapter 3: state what is wanted and not how; ask why some five times. Chapter 4: explore several
  directions side by side, each only far enough to judge it. Chapters 4 and 5: judge on cheap representations
  first, and test once few are left. Chapter 6: an architecture is the functions, their mapping onto parts, and
  the interfaces; the choice is which functions to make separable. The helper adds that the book "has no rule on
  analogy as such".
If these stand at the places given, they agree with part 1: Heuer's rule on comparison is M1 and point 1 of the
first half, his chapter 8 is point 1 of the second half, and Ulrich's chapter 3 is the toolbox's "Define".

## What I read in full, and what I did not

*In full, by me:* the design (all 1,418 lines); `REFUTATION.md` and its three additions; the nine field files;
`METHOD.md`; the three hand-overs; both briefs with his words; the round's state file; of the method bank the
survey of analogy, the six toolbox pages, the synthesis training text, the primer, the three handbook sections
and the framework article; and the five texts of part 3.
*Not by me:* Heuer's and Ulrich's books (helpers; see above). The bank's manifest. The `.passages.md` files, the
design's notes file, kit v2's document and the database course notes, so that what turns on them is marked "not
checkable here" in part 2a. The record book's board beyond the table its start hook prints.
*Not done:* the three mushroom-body items; a course or textbook text on how sleep replay selects; a chapter of a
standard cell-biology textbook; the immune leads. Each is listed in part 3 with what was requested.

## Spend

Counted from my transcript with `count.mjs` when part 3 was written: 4,770,741 tokens over 10 messages, window
772 K. The two readers: 226,532 and 136,375 tokens. Two closing messages follow at about 0.78 M each, so the
session ends near 6.7 M against its limit of 8 M (the last step is an estimate). Three starts of helpers were
refused for their form before one passed, and one command was stopped by a safety check on a file removal; no
message was spent on a refusal alone.
*Corrected at the close:* the closing call was refused once for its wording and had to be sent again, which is one
more message. So the session ends near 7.5 M, not 6.7 M (an estimate, as before).
