# The session tree, round two: the designer's notes (2026-12-02)

Designer session 9337d7a9 (Fable, kind analyse). These are working notes: the decisions as they were reached, what
was read, and the checks the brief asked for. The hypothesis is
`docs/program/hypotheses/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md`. Nothing was built, run or measured. "H" is the
first design, `docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md`.

## 1. The decisions, as reached (written to disk before the source checks; the hypothesis is the full text)

**The turn.** H steers when a session is replaced. By H's own formula that is the lever with least effect (the
refutation's A1, arithmetic redone here and found right). This design steers what is in a window: what enters, at
what fineness, when it enters, and which window gets which work. It needs what H lacks and what the owner names:
an access method for what sessions know.

1. **Cost law and unit.** A session of n calls reads n(C + P) + the sum over items of size times the calls the item
   stays (its residence). C is the catalog (fixed start), P the start packet. Nothing leaves a running window, so an
   item's cost is fixed when it enters: enter smaller, enter later, end sooner, or never enter (a child window).
   H's F + g n/2 + R/n is the special case with F, g, R taken as given; here they are the variables. The smallest
   unit is fixed first (vessel field): one act on one place and what it needs in front of it. Every tier is sized
   from its own two costs. On the meter the same law runs with other weights (fresh 1, cached about 0.01, a lapse
   writes the whole window): both are computed.
2. **Tiers and the placement rule.** Catalog (every call of every session of a kind); site prefix (kit v2); start
   packet; delivered at the act by a hook; fetched by the session; done in a child window; the record itself. One
   rule places each item: carry it from the start only if nearly every act needs it or no key can bring it;
   otherwise it arrives at the act, which shortens its residence. Carried by chance of need times harm, not by
   frequency alone (immune field). The catalog is a budget an item earns a place in by measured misses.
3. **The store.** Two stores kept apart: what happened (acts logged by programs, entries as written, transcripts;
   append-only, exact) and what is known (joins, rules, conventions, the map, the settled view per place). An entry
   is one claim, with a part attached by programs (reads with content hashes, checks, the span of the transcript).
   Several independent keys per entry and none is the top one: place path (the base order, from the map), the exact
   identifiers it names, kind, state, episode. State marks sit on the entry in the record. Nothing is moved,
   nothing is overwritten: views are derived.
4. **The access path.** Three program steps: the act's features (from the tool input and the map); candidates by
   reach (exact, from the map's users of a name) and by overlap of rare identifiers (posting lists; each entry
   indexed under its most specific features only); a check of each candidate (hash against the code now, state,
   witness). Inner nodes carry summaries that compose from their children: a feature filter (an exact skip), counts
   by kind and state, and the widest reach below. A program runs the opening test. No content summary stands in for
   a particular fact.
5. **Delivery at the act.** The hook brings what binds the act, in full, and headlines of the rest up to a budget;
   it says "met before" before a re-derivation is paid; it checks that every identifier the act names exists (a
   name that matches nothing is flagged with the nearest valid ones). This is the stand-in for the page fault.
6. **The gate on what enters.** A read is cut to the place's range, large output goes to the record with a handle,
   bulk reading runs in a child window that returns a result. The threshold is a set point, not a fixed cap.
7. **The write path.** Filing by exact key, a different path from finding. A test at entry from both sides: form,
   every pointer resolves, a repeat counts as a confirmation and not as a new entry, and what it may contradict is
   put in front of the writer at that moment. An entry is unconfirmed until a witness that is not the same model
   reading again: a check that passes, or use followed by a pass. A delivery followed by a failure counts against
   it. Originals stay; "latest wins" is replaced by "settled wins, contested shown as contested".
8. **Routing: his split and merge.** Before a unit of work is given out, a program compares the windows it could go
   to: dead weight times the unit's calls, against the price of a fresh start plus what would have to be read
   again. One test gives continue, split (the unit goes elsewhere) and merge (two units whose working sets overlap
   share one window). No forecast of a whole range is needed. No large window is parked. H's line stays as the
   backstop with compaction blocked; H's ledger, epochs and commit rules stay.
9. **Keeping the store in shape.** Offline only. Views are recomputed for keys in demand, in order of worth (what
   it would change times how soon it is needed), from marks set after the fact that expire. Promotion to the
   general tier is slow, for settled entries, under a fixed budget with competition. Unused unconfirmed entries go
   cold, never deleted. Stale by hash is exact; the rest have a clock and the longest unchecked are re-checked on
   purpose. An entry delivered to too many different acts is flagged.
10. **Self-tuning.** Each set point is held by feedback on a priced pair of errors (false triggers against misses;
    insufficient extracts against tokens saved; start mistakes against catalog size), from rates measured on the
    job, updated slowly.
11. **The plug.** Kit v2's map gives features and reach, its site record and prefix are two tiers, its ledger holds
    postings, marks and manifests, its dispatcher runs the routing test. What it must add is listed. Three doors H
    closed are kept open: child windows, clearing in a loop the harness runs, compaction steered as backstop.
12. **His eight notes and the database field, placed one by one,** each through the transfer test.

## 2. What was read, and how

| material | how |
|---|---|
| both briefs' sections of his words; the round's state file; `HAND-OVER.md`, `HAND-OVER-A.md`, `HAND-OVER-C.md`; `METHOD.md` | in full |
| the first design H (1,418 lines) | in full |
| `REFUTATION.md`, `REFUTATION-ADD-A.md`, `-B.md`, `-C.md` | in full |
| the nine `FIELD-*.md` files (not the `.passages.md` versions) | in full |
| `harness-kit-v2/ARCHITECTURE.md`; the research method rules; `KIT-ARCH-CURRENT.md` (all of it) | in full |
| `MECHANISMS-NEURAL.md`, `MECHANISMS-DATA.md` | in full, no offset, no limit |
| `KIT-ARCHITECTURE-2026-12-02.notes.md`, sections 1 to 3 (the bank, the 98 rules, the working method) | in full |
| the practitioners' toolbox, six pages | in full |
| `FINISH.md` (the finishing session's file), complete | in full: lines 18 to 456 as they stood while the file grew (their positions and size were checked unchanged afterwards), and its head and lines 457 to 578 once it was complete. Also the paragraphs marked [finisher] that it added to three field files (the two small tables of texts inside them were not printed; the same texts are listed in its part 3). `METHOD-HEUER.md` and `METHOD-ULRICH.md` (its helpers' extracts): not opened; the two books were opened by me at the two places named in section 8 |
| the saved platform pages: hooks, context editing, sub-agents | opened at the places named in D5, D6, D11 |
| teaching texts of the fields | about twenty-five places opened, listed in 6.2; none read whole |
| the method texts: the survey of analogy, the synthesis training text, Heuer, the primer, the handbook sections | opened at one place each; not read |
| the database teaching material | opened at three places; otherwise through `FIELD-DATABASE.md` and H |
| H's notes file; `SPLIT-RULE`, `SUMMARY-CHECK`, `AFTER-COMPACTION`; the journal entries H cites | not opened; their figures are taken as H cites them |

No web request was made and nothing was fetched. No helper was started.

## 3. The method, as learned and as applied

Learned from: the kit round's working method (its notes, section 3, M0 to M9, each part resting on numbered rules
with their places), the six toolbox pages, and the finishing session's check of `METHOD.md` against the three
texts it works by. Applied so:

- *Frame first (M0).* The problem as function plus wanted qualities: his three aims. My window as the limiting
  resource: the reading was budgeted, and each narrowing is in the table above.
- *A model of the problem before any solution (M1).* The cost law of D1, from two platform facts and nothing
  else.
- *The chart (M2).* Not made again: the nine field files are the chart (each mechanism with its function, what it
  rests on, what it cannot do, what a transfer needs). For the alignment across fields I used the finishing
  session's table of eight mechanisms that recur (its part 1). They land in the design like this: a bounded store
  with a rule for what is kept (D2, D9); a match by likeness (D4); two organisations kept apart (D3); a guard at
  making and at use (D7, D5); a size from the cost of its level (D1, D2); a short stand-in under a test (D4); a
  cheap "met before" (D5); upkeep on a selection off the path (D9).
- *Functions before forms (M3).* Ten functions: know the cost of each tier; hold knowledge outside windows so it
  can be found; find what bears on an act; bring it without being asked; keep what enters small; take in what was
  learned safely; decide which window does which work; keep the store in shape; tune itself; plug into kit v2.
- *Several architectures on one sheet, criteria first, read for what speaks against (M4 to M6):* section 4 below.
- *The transfer test in writing for every part from another field (M6, rule A23):* the table of D12 and the "Why"
  of each block: the connection in the source, what it depends on, whether that is known absent here (then not
  taken), not shown either way (then "count first"), or present.
- *Review as a system (M7):* section 5 below. *Attack (M8):* the "Refuted if" paragraphs and section 6 of the
  hypothesis.

Not done, and said: the toolbox's "Discover" step (a search by function for fields beyond his eight); nothing was
looked for on the unseen miss outside the nine fields. The answer to it here comes from the database field's own
page fault, the tree code's program-run test, the "met before" filter and the check of keys.

## 4. Five architectures on one sheet

Mandatory: his purpose (windows in range by themselves; stored and pruned; never compacting; automatic; a part of
kit v2); no trained part now; feasible for Claude Code sessions. Telling them apart: acts on the levers with the
largest share; has a mechanism for the first aim; a miss is seen; errors are priced; works for his own
conversation; can be tested from the inside out.

| | steers | a miss is seen by | first aim | what speaks against |
|---|---|---|---|---|
| I. the first design: an ownership tree with a line | mostly the timing and the cut of a range; the start in one block | nobody, except a re-read | none stated | A1 as corrected by the finisher's C1; A3; A4; A6; five acts on a forecast (A10) |
| II. kit v2 alone: every piece of work a short worker | the unit of work | nobody | lenses after the fact | leaves lane 1, chains, planners and his conversation unmanaged; its cheap start is its own unproven bet (its A1); no path beyond the site record |
| III. pruning in place, in a loop the harness runs | what stays in a running window | nobody | none | not open to a Claude Code session; the API clears oldest first, not what is dead; every clearing rewrites the cache behind it |
| IV. a store the model searches | what the model asks for | the model, if it knows to ask | none | the unseen miss stays; a call per lookup at the window's size; a trained index is outside kit v2's rule |
| V. a store walked by programs, delivery at the act, routing by overlap (chosen) | what enters, how large, when, and which window | a program, at the act | delivery, the check of names, the tested entry | needs features on which alike means something; needs sessions to heed what is delivered; many parts, none exercised |

V keeps I's ledger and line, has II as its limiting case, and can use III's door where it opens.

## 5. The design reviewed as a system

- *Where the limit moves.* Once what enters is steered, the catalog is the largest single share of a call (60 to
  90 K here): the next place to act, by D2's earning rule. After that, the model's own output.
- *The new persistent source of defects.* A wrong entry that is settled is delivered wherever its reach goes, and
  everything built on it until it is caught is wrong (the kit round's rule on a stage that has gone bad). What
  bounds it: the witness before trust, the marks against, the hash, and the flag for an entry that answers too
  much. This is the part to test hardest.
- *Loops and their delays.* Delivery acts at once. Set points move between jobs. Promotion to the catalog is the
  slowest loop and the one whose errors are paid on every call.
- *Where things wait.* Entries waiting for a witness; views waiting in the upkeep queue. Neither blocks an act.
- *Simplicity.* Twelve blocks is a lot. The inner core is small: the hook at the act, entries of one claim, lists
  per identifier. The rest can be added one at a time in the order of section 6 of the hypothesis.

## 6. The checks the brief asked for

**6.1 Additions B and C against the first design.** I checked the eight statements of `HAND-OVER-C.md` and the
three of addition B against H from my own full reading before the finishing session's file arrived; its part 2a
then agreed on every one. In short: 3.2 holds; 3.4 does not hold for a start (H opens a range's items together
there) and holds during a run; 3.5 and 3.8 hold; 4.1 holds once H's pinned class is added; 4.3 does not hold as
written (the count is per stretch, and the carry list is cut at a budget); 4.5 holds; 4.6 holds for a test of the
entry, not for the binding set being absent from the window. Addition B: the levels are taken (from kit v2's
boxes, areas and places) and not derived; the hook is not used to bring what bears on an act; "needs a trained
part" is H's row and holds for features of meaning only.

**6.2 Sources opened, and what each showed.**

| statement the design leans on | opened at | result |
|---|---|---|
| a hook's added text: 10,000 characters, inserted where it fired, read on the next request | hooks page | as stated; this is why delivery is tied to the first read of a place |
| a hook can change a tool call's input | hooks page | named there (the changed input of a tool call); not exercised |
| a sub-agent has its own window and returns results | sub-agents page | as stated |
| the API clears tool results | context-editing page | by rule, oldest first, with a placeholder: not "what is dead". D11's door (ii) is written to that |
| prioritized sweeping; a wrong model may never be detected; a bonus for the long untried | the reinforcement-learning textbook, 8.3 and 8.4 | as stated |
| worth as gain times need; zero if either is zero; "myopic"; not a process account | the utility paper | as stated |
| marks attached during or shortly after encoding | the sleep-triage review | as stated ("salience tags") |
| feedback, not a threshold alone | the paper on the inhibitory neuron | the authors' "perhaps": written as their suggestion |
| the fly scheme makes keys only; a count that varies separates better | the follow-up paper | as stated |
| candidates must be checked | the textbook lecture on similar items | "false negatives, and even false positives" without the check |
| the square-root share; a tiling by few receptors | the optimal-repertoire paper | as stated; not taken as a law (finisher's M3) |
| a match without the second signal | the tolerance review | "a state of long-term hyporesponsiveness" |
| an old entry beats a fresh one | the article on original antigenic sin | as stated |
| the junction rule is necessary, not sufficient; the terminal unit is size-invariant; 70 % of resistance in the small vessels | the three vessel texts | as stated |
| worst-case error unbounded; the bound uses information about the contents; keys in a hash table; the reduced tree per worker | the tree-code paper and course notes | as stated |
| while storing, the store must not shape the item | the memory textbook, B.3.1.1 | as stated |
| the decoder is the cost | the paper on error correction | "Readout network complexity", as stated |
| carry-free; no simple rule for order | the grid paper's table; the arithmetic slides | as stated |
| the maps are predictable from one label per item; domains as tendencies | two genome reviews | as stated |
| the summary table and filter per file; compaction keeps the latest change | database notes 05 | as stated |
| the average access time | the operating-systems chapter 22 | as stated |
| several analogies add little by their number | the survey of analogy | as stated (its guideline G8) |
| the five tools for sources that conflict | the synthesis training text, 7.1 | as stated |

Not confirmed by my own opening, and taken from the field file: the quorum of the immune field (IM6c); "closest
in pattern similarity" (DG4). Neither carries a decision alone.

**6.3 What the finishing session's file changed here.** Six statements about H in the hypothesis were corrected
(its C1, C2, C4, C11, C15, C16), and two reasons (its M3 and M6). Its M5 set how the grid note is placed in D12.
Its M2 gave the test for D9's transfer. The second half of its part 1 was read after all twelve blocks
were written; it added the paragraph on what the method itself costs (its point 4: is it affordable) and the
sentence on which counts decide between designs (its point 5). Its points 2 and 6 (the eight fields were picked on
purpose, so their number carries no weight; a proven part in a new setting is a new part) were already how D12 and
the standing line are written.

**6.4 Sources still missing, and whether a decision leans on them.** A teaching text on how replay selects: not
had; D9 uses the computation from its textbook and says so. The hashing paper's supplement with its proof: not
had; D4 does not rest on that proof, since it uses exact identifiers and the similar-items method's own texts.
Immunodominance; a standard textbook chapter on chromatin or on the immune response: not had; no decision turns on
them.

## 7. What I am not sure of

- The placement rule and the routing test are written with "about": the half-way arrival, the price of bringing
  the working set again, and what counts as dead weight are approximations, to be replaced by counted figures.
- Whether exact identifiers predict need, and whether a session heeds what a hook delivers: the two assumptions
  the whole design hangs on. Step 0 (3) and step 1 of the hypothesis test them first.
- The final picture was re-rendered after one label was moved and looked at again: the labels no longer overlap.
- Everything about kit v2 is from its document.

## 8. After the finishing session's file was complete: the decisions gone through one by one

Its report: eighteen statements about the first design in the refutation and its additions do not hold as
written, five of them change a finding (its C1 to C5); the method texts are read; five missing sources are read
into two field files; three texts on the fly's circuit could not be had. "Said" below means the hypothesis already
carries the correction.

| decision | rests on | verdict | why |
|---|---|---|---|
| D1, the cost law and the unit | A1, A7, A11, B7a; the vessel field | stands | C1: the first design does work on the start and its price in one block, with estimates, and the ranking of the levers stands (said). C5: nothing here says "dearer than no line". M6: the cost law is derived from platform facts, not carried over from the vessels (said) |
| D2, the tiers | A4, B6, B7a; the immune field through addition C | stands | C11: the first design pins what binds a range (said). M3: the square-root share is not a law here; chance times harm is what carries (said). Part 3: closed is the default and costs nothing, which fits "cold is a mark, not a tier" |
| D3, the store | B2, B3, B5; additions A and C | stands, sharpened now | C4: "the latest value winning" is in the first design's note, not in its ledger (said). C14: it keeps a catalog beside its notes (said). Part 3: open is kept up by work and an entry falls back by itself; what is kept is the list of read events, and counts are derived from it. Both are now in the text |
| D4, the access path | A3, A4, B8a; addition B | stands; one route rests on a count, as before | C16 and C3 (said). The proof behind the fly-hashing reading is still not had after three more routes; no part of D4 uses it, since the lists and the candidates follow the similar-items method's own texts. Whether shared identifiers predict need stays the count named there |
| D5, delivery | A4, B4 | stands | A4 is confirmed: the first design's hook sees every act and brings nothing. The genome field's "neighbourhood first, then the item, as two events" now rests on a full chapter of a course text |
| D6, the gate | B4, A8 | stands | C15: the first design admits by place and has nothing at the grain of a call (said) |
| D7, the write path | A5, B3, B6; addition C | stands | C4, C11, C13: in the first design the binding set is in the writer's window from its start; what is added here is the test of the entry against it. The first design's two checks of content (a brief against the record; code that landed) do not test a finding |
| D8, routing | A2, A7, A9, A10, A13 | stands | C2: the first design has rules on lapses; its rule for a stopped session is made general here (said). A10 confirmed |
| D9, upkeep | B2; addition A; the text on how replay selects, which was missing | stands, sharpened now; two points rest on assumptions | Part 3: what the reviews support is expected later use; selection in two stages (marks collected, a budget spent by them); what is not selected fades. All three are now in the text, with the spreading of "due for a check" along reach. Still no course or textbook text on the selection: said. Assumptions, named in the block: that worth can be read from marks; that marks should expire |
| D10, set points | B4; the mushroom-body field | stands | No text on that circuit could be added; his "retuned" still has nothing behind it beyond a held set point, and the block already rests its adaptation on control rules |
| D11, the plug | A8, A13 | stands | C7 is used (what of the first design can run before kit v2). A8 is confirmed, with its second ground (a clearing rewrites the cache behind it), which point 5 carries |
| D12, the notes placed | part B; the three additions; how fields are combined | stands, two rows sharpened now | M1 to M6 and part 1 were used when it was written. The two rules the comparison of architectures was worked by were opened at their texts and stand: the most probable explanation is "the one with the least evidence against it" (Heuer, chapter 8), and several directions are followed "only as far as necessary" to judge them (Ulrich, chapter 4). The rows for the two-store field and the genome field follow part 3 |

No decision changed its choice. The picture stands as rendered: no box needed changing. On the form check: the
gate judges a write of the whole file on form and does not judge an edit. Two sentences brought in by edits
tripped it (the word "record" followed by a colon in ordinary prose); session C found them by running the gate's
own check, both were reworded, and the check's result is in the state file's log.

For the owner's word, from the finishing session's part 3 and not acted on here: a preprint that tests the hashing
reading of the fly's circuit against its measured wiring; and three items that take a person at a browser (the
hashing paper's proof, a primer on that circuit, a standard textbook chapter on chromatin).
