# The second session-tree design against the owner's five points (read, 2026-12-02)

Session 1 of the pipeline step (kind read). Source: `docs/program/hypotheses/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md`
(read in full, all 1179 lines), its notes `CONTEXT-TREE-2-2026-12-02.notes.md` (in full), and its picture
`context-tree-2/context-tree-2.png` (looked at). The brief's sections "His words, unedited", "Settled" and "Session 1" were read.
His words outrank the brief; nothing in them disagrees with it, so nothing is overridden here.
Nothing was built, run or measured. This is a map, not the basis of a design choice: session 2 reads the design itself (rule 9).
Standing words (r57-0010): the design is a hypothesis throughout. "Exercised" means tried here; only a hook's refusal has been (journal t8-0107).

## The answer first

| point | answered by | blocks? |
|---|---|---|
| 1. The write side | D7 (with D3, D5 pt 4, D9) | does not block; one weak spot to settle (witness where no check exists) |
| 2. Delivery at every step | D5 (with D4, D2 tier T3, D6) | does not block |
| 3. Context bloat | D1, D6, D8, D2 (with D9) | does not block |
| 4. The fixed start | D2 (with D9 pt 4, D10) | does not block; the catalog has a rule but no size |
| 5. The lookup | D4 (with D3 keys, D5, D11 pt 7) | does not block; it is the design's most assumption-bound part |

No point is left without a decision, and no two decisions contradict each other (checked below, "Contradictions looked for").
So by the brief's own definition nothing blocks session 2. Everything untested is listed per point.

## 1. The write side (how entries are written into the store and come to be trusted)

**Which decisions.** D7 "The write path: filed as written, tested when filed, trusted by witness". It leans on D3 (the entry:
one claim, a part attached by programs, never overwritten), D5 point 4 (the check of names, reused as the test that every pointer
resolves) and D9 (marks, cold, flag for an entry that answers too much).

**From which fields.** Dentate gyrus and CA3 (filing apart from finding; FIELD-DENTATE-CA3 DG3, DG6, DG9, DG10; teaching:
Rolls textbook B.3.1.1). Immune repertoire (test of every new entry from both sides, "useless or dangerous"; the second signal;
original antigenic sin as the price of favouring old entries; IM5, IM6, IM7, IM12; teaching: Hogquist tolerance review, OAS review).
Database field: the hash table as the filing key, key stored beside the value. Learning files D 4.1, 4.3, 4.4, 4.8 for one claim per entry.

**What it does.**
- An entry is filed by a program under exact keys computed from its attached part. It is stored as written; the store's views never reshape it.
- A program tests it at entry: form (one claim, a kind, what it rests on); every pointer and name resolves; a repeat of a settled entry counts as one more confirmation, not a new entry; the entries, joins and rulings it may contradict are put in front of the writer, who answers "supersedes, because" or "differs, both stand". The program records the state and does not judge who is right.
- It is unconfirmed when filed (delivered only as a labelled hint). It becomes settled only through a witness that is not the same model reading again: a check that passes and cites it, or an act within its reach that used it and whose check then passed. The owner's word settles a ruling.
- A delivery followed by a failed check or correction puts a mark against the entry; enough marks make it contested and it is no longer delivered as binding. Originals stay; "latest value wins" is replaced by "settled wins, contested is shown as contested".
- Kept from the first design: the entry forced at every place boundary, its three write-ahead rules.

**What stays open until tested** (the design's own "Refuted if" and assumptions).
- Refuted if: wrong entries still reach as many successors as with the first design's merging; most entries stay unconfirmed for good, so nearly everything is a hint; or the test at entry costs more calls than the mistakes it prevents.
- Assumptions, each unmeasured: use followed by a passing check is evidence for an entry (a check can pass for other reasons); a writer shown what its entry may contradict answers well enough to be worth the tokens; one claim per entry does not multiply writing calls.
- Count first: entries later found wrong and how far each had been delivered; the share of entries that never get a witness.
- The design names this as its new persistent source of defects: a wrong entry that becomes settled is delivered wherever its reach goes (notes, section 5). "The part to test hardest."
- Step 2 of its test order (one job, two successors) is the test.

**Weak spot to settle in the architecture (not a block).** D7 point 3 rules out a second reading by the same model as a witness (kit v2 13.1 A7). Yet D9 point 6 and D11 point 1 name "a lens where no check exists" as a witness, and a lens is a model reading from a clean window. For claims that no program can check (a decision, a dead end, an understanding), the witnesses left are use followed by a pass, and the owner for a ruling. The design does not say whether a lens counts as a witness for them. Read strictly, D7 says it does not. Session 2 should settle this in one line.

**Blocks?** Does not block. The point is answered; what it needs is tests, and the weak spot above is a wording to settle.

## 2. Delivery at every step ("at each tab": what reaches a session at the moment it acts)

**Which decisions.** D5 "Delivery at the act: the miss is seen by a program". It rests on D4 (the access path that finds the entries), D2 (tier T3, "delivered at the act") and D6 (the same hook, cutting what enters).

**From which fields.** Database field: the page fault, where the engine sees every miss (DB0.4; teaching: operating-systems text). Mushroom body: a "met before" filter run on every input unasked (M7; teaching: Dasgupta 2018). Hippocampus/cortex: a cheap "seen before" signal kept apart from recall (HC16). Grid cells: error detection by a key that matches no valid key (G10, G11; teaching: Sreenivasan and Fiete 2011, "readout network complexity"). Chromatin: the neighbourhood first, then the item (CH9). Platform page, opened: docs-cc-hooks.

**What it does.** A hook sees every tool call before it runs. At the first call that touches a place it takes the call's features, runs the access path (D4), and adds to the session: the binding entries within reach, whole; then headlines of the other candidates up to a budget. The added text is read on the next model request, so it is in front of the session before it writes at that place.
- A call that breaks a binding entry a program can check, or names something that does not exist, is refused, and the reason carries the entry.
- "Met before": if the store holds a settled entry for what the act is about to find out, the hook says so before tokens are spent.
- Check of names: every path, symbol, entry or ruling the call cites is looked up in the map and the store; a name matching nothing is flagged with the nearest valid names.
- The first touch of an area brings the area's counts and binding entries first.
- Once per window: a manifest read from the transcript prevents delivery twice. The budget is a set point below the platform cap of 10,000 characters per delivery; the rest stays one fetch away, listed by headline.
- A miss is now seen afterwards by a program (the session re-read or re-worked something the store held); those counts drive set points (D10).

**On the words "at every step".** The full delivery is at the first touch of a place in a window, once; the check of names and the refusals run at every call. This is a design choice with a reason (the platform's text arrives on the next request; no repeats), not a gap. The owner's phrase is best read as "at every act that needs it".

**What stays open until tested.**
- Refuted if: sessions act against a delivered binding as often as without it; delivered text raises mistakes or its unused share stays high at every budget; the hook adds enough time per act to matter; the platform does not put the added text where its page says.
- Assumptions: a session heeds what is delivered at the act (one of the two on which the design hangs); the hook behaves as its page says (only a refusal has been exercised); a miss noticed late costs more than one noticed early.
- Count first: acts against a binding entry that was in the store and not in the window; names used that did not exist; things worked out twice.
- Still unseen even in this design: a need that no key reaches (D4 point 7). The check of names cannot catch a name that exists and is the wrong one (the grid-cell limit, stated).
- Step 1 of its test order (one long session, a hand-made store, one map) is the test, and it can run before kit v2 exists.

**Blocks?** Does not block.

## 3. Context bloat (what may enter a running window, and what keeps it in range)

**Which decisions.** D1 (the cost law: every item costs its size times the calls it stays, since nothing leaves a running window; four ways to cut it), D6 "The gate on what enters a running window", D8 "Routing: which window does which work" (replacement and the backstop line), D2 (what is carried at all). D9 and D10 keep the sizes tuned.

**From which fields.** Circulatory branching, as a method only (size each tier from its own two costs; fix the smallest unit first; act where the share is; VB2 to VB6; teaching: vessel reviews, WBE 1997). Mushroom body: share held near a set point by feedback, normalising so a long input does not take more (M1, M3, M9; teaching: Lin 2014). Database field: keep a large one-off read out of the pool; read-ahead only with a good chance of use (DB2.2, DB2.7); partitioning so work touches one partition (DB8.1). Operating-systems text: admission control. The cost law itself is not from a field; it comes from two platform facts.

**What it does.**
- The gate (D6): a read of a whole file is cut to the place's range (the hook rewrites the call) with a line saying what was left out; large output is kept in the record with a head, tail, counts and a handle; bulk reading and searching run in a child window and return only a result; a second read of what the window already holds is refused; the text of the place being changed and what delivered entries point at are never cut. The set point: cut when size saved times calls left exceeds the chance the extract is too small times one more crossing. A session may ask past the gate; that is counted.
- Routing (D8): before a unit of work is handed out, a program compares the windows it could go to. The unit stays in a window if its dead weight times the unit's calls is less than the price of a fresh start plus the part of the working set it already holds. One test gives continue, split and merge. No large window is parked. The first design's line stays as a backstop, with compaction blocked. This is how his 40 % threshold and "two sessions below 100 K" are placed.
- Nothing is evicted in place: the platform does not allow it in a Claude Code session; the API's clearing of tool results is kept as a door, not used.

**What stays open until tested.**
- Refuted if (D1): a count shows most of a full window is referred to again (little dead weight), or an act's working set is close to the whole window. Refuted if (D6): cut reads are followed by reads of the rest so often that calls and tokens rise, or checks fail more with the gate on. Refuted if (D8): replay shows the test choosing no better than a fixed line, rework after replacement eats the saving, or the price of a fresh start does not fall so the test always says "stay".
- Assumptions: a hook can rewrite a read's range as its page says (not exercised); a program can tell live from dead in a window well enough; the keeper can start, copy and end headless sessions at the needed rate (not exercised).
- Count first: what windows are made of by use (catalog, packet, items referred to again, items never referred to again, own output); the working set per kind of act; the cache-write weight against a fresh token; the lapse chance per call.
- The design states no gain figure. Its arithmetic on the first design's figures for one measured kind (start 169 K to 80 K, price of a start 2.33 M to 0.233 M gives 105 to 113 K per call against 247 to 273 K) rests on both effects being assumed.
- Named but not answered: once what enters is steered, the model's own output is the next largest share (notes section 5). And whether smaller windows lower mistakes is not shown by anything on file; the design says so and rests its first aim on other mechanisms.

**Blocks?** Does not block. One caution for session 2: the owner's wording "pruning out what doesn't matter" is met here by entering less and replacing earlier, not by removing from a running window, which the platform does not allow for Claude Code sessions (stated in D1 and D11 pt 5).

## 4. The fixed start (what every fresh session carries before its first piece of work)

**Which decisions.** D2 "The tiers, and where each kind of thing lives": T0 the catalog (same bytes for every session of a kind), T1 the site prefix (kit v2), T2 the start packet. With D9 point 4 (slow promotion of settled entries into T0/T1 under a fixed budget) and D10 (the catalog's size is a set point: mistakes in a session's first calls against its size on every call).

**From which fields.** Database field: average access time = hit cost + miss rate x miss cost (teaching: operating-systems ch. 22). Immune repertoire: price by chance times harm, not by frequency alone; below a cut-off carry nothing (IM2, IM3; teaching: Mayer 2015, with the square-root share explicitly not taken as a law). Chromatin: "cold" is a mark in the record, not a tier inside the window (section 4). Circulatory branching: put effort in the tier with the largest share. Kit v2 sections 2 and 4 for the site record and prefix.

**What it does.** One placement rule: carry an item from the start only if nearly every act needs it (T0 or T1), or no key can bring it and the harm of missing it is large (pinned in T2); everything else waits in the record and arrives at the act. The catalog is a budget an item earns a place in: it stays only while the misses it prevents per call, times the cost of a miss, exceed its size; an item that stops earning returns to the store. Front tiers are byte-identical across sessions of a kind so they are read from cache; delivered text is only appended. The start is small: catalog + packet, with the rest at the act. The first design's pinned set, plan-next-steps loading, one batched first read and pointers are kept.

**What stays open until tested.**
- Refuted if: items delivered at the act arrive after the session has acted on a guess, often enough that carrying would have been cheaper; most delivered items go unused; cutting the catalog raises mistakes in a session's first calls.
- Assumptions: a miss noticed late costs more than one noticed early. The harm term h is an assumption (not measured here).
- Count first: each tier's share of a call's tokens; p (chance of need), c (cover of the access path) and the share of deliveries never used, per kind of item.
- No size is given for the catalog. The design records the catalog as the largest single share of a call after steering (60 to 90 K on the measured kind; notes section 5) and gives only the earning rule and an arithmetic target (about 80 K carried). Its sizing is entirely "count first". On the meter a cached re-read weighs about 1 %, so the catalog is cheap per call while the cache holds and costly after a lapse.
- Its test: the step-0 replay, and a check that a session's first calls show no more mistakes than later ones.

**Blocks?** Does not block. It depends on point 5: what is not carried must be found at the act, so the fixed start is only as small as the lookup is reliable.

## 5. The lookup (how a session finds what it needs)

**Which decisions.** D4 "The access path: which entries bear on an act", on D3's several keys (place path, exact identifiers, kind, state, episode; an insert appends to lists, nothing is split). Delivered by D5. Tier T4 (a session may fetch from the store itself) is the fallback. D11 point 7 leaves a slot for a trained ranker.

**From which fields.** Barnes-Hut / tree code: summaries that compose from children, a program's opening test, fineness by distance (BH1 to BH4, BH6; teaching: Warren-Salmon, Demmel CS267). Mushroom body / similar-items method: features, then candidates, then a check of every candidate (M3, M5, M9; teaching: MMDS ch. 3, Sharma 2018). Dentate/CA3: recall from a part with a score computed outside and a floor (DG3, DG4, DG10). Immune: false-positive rate set by a filter's size (IM3). Database field: lists per term, filters, summary per file (DB3.1, DB5.1, DB5.4). Grid cells: several independent exact keys (G7 to G9).

**What it does.** Three programs. (1) Take the act's features from the tool input: path and range, symbols in that range from kit v2's map, a command's words, an error's text, the place's joins. (2) Find candidates by two routes: by reach (exact: every entry has the set of places it bears on, from the map's users of a name, a body, an area or a ruling's named scope) and by shared rare identifiers (entries listed only under their most specific identifiers; scored by rarity of what they share; best under a budget; nothing below a floor). (3) Check every candidate: content hash of what it rests on against the code now (stale), its state (superseded is dropped), its witness state (unconfirmed goes as a labelled hint). Inner nodes hold summaries made only from children's (a feature filter, counts by kind and state, the widest reach); a node is skipped only when no feature and no place can meet it, which is exact (a false "maybe" costs a program a needless opening, never a miss). Detail falls with distance: whole at the act's place, headlines at the map's neighbours, counts beyond. No summary of content stands in for a particular fact.

**What stays open until tested.**
- Refuted if: reach and shared identifiers bring what was needed no more often than the place key alone; reach sets from the map are so wide that nearly every entry is within reach of every act and the skip never fires; or the share of needs sharing neither identifier nor place with their entry is large.
- What it cannot answer, in its own words (D4 point 7): a need that shares neither an identifier nor a place with the entry that would meet it. The size of that share must be counted.
- Assumptions: exact identifiers predict need (the design's central assumption, "to be counted first"); the map classes reach sharply on typed code and roughly on dynamic code (kit v2's own assumption); kit v2's map exists and works as its document says (none of it built).
- Count first: for what sessions later read again or worked out again, the share each route would have brought; how wide reach sets are; how much co-use is not adjacent in the map's order; whether co-use repeats across jobs. This is step 0 (3), one of the two counts that decide between this design and the first.
- Everything here is exact identifiers and reach; nothing is meaning-based. The design says why: kit v2 holds "no trained part" (its D91) and the exact route needs none.
- The design does not use the knowledge store (`docs/program/KNOWLEDGE-STORE-DESIGN-2026-11.md`): the store in D3 is its own, and the knowledge store is not among its nine fields or in D11. So the owner's question (whether the knowledge store and the model training fix the lookup) is not answered by this design. It is session 2's join to make, with D11 point 7 as the slot: a trained ranker could take the place of the score under kit v2's own condition (it beats counting plus retrieval on repositories it never saw).

**Blocks?** Does not block: the point is answered by D4. But it is the part most dependent on an unmeasured assumption, and a refutation at step 0 (3) would take D4, D5 and the cheap start with it (design, section 6, "The access path"). It is where the knowledge store and a trained ranker can add the most.

## Contradictions looked for

- Settled versus hint: D4 pt 3, D5 pt 1, D9 pt 4 and D7 agree that only settled entries are binding or promoted. No conflict.
- Witness by a lens: see point 1, a wording to settle, not a conflict between decisions.
- "Nothing leaves a window" (D1) against "end the window sooner" and routing (D8): consistent; replacement, not eviction.
- Two weightings (counted tokens and the meter): each rule names which one it follows (D1 pt 3, D8 pt 3, D10 pt 2). No conflict.
- The gate cutting reads (D6) against "never cut the text of the place being changed" (D6 pt 6) and D5 delivering whole what binds: consistent.
- "No trained part" (D4, D11 pt 7) against the owner's wish to use one where it lifts the result: not a contradiction inside the design; it leaves a slot and a test. It is session 2's join to make.

## What the design leaves for later (for session 2, not solved here)

- The knowledge store is absent from the design; where its track fits and where it falls short for these five points is session 2's task.
- Rule 9's hypothesis form (alternatives, strengths and weaknesses, why, what refutes) is yet to be written for each join between the design, kit v2, the store and the ranker.
- Everything about kit v2 is from its document; none of it is built (design, section 8).
- The design's own order of tests (step 0 counts, step 1 hook on one session, step 2 write path, step 3 routing) is its answer to "what stays open"; none has been run.

DONE 2026-12-02T09:56:10Z
