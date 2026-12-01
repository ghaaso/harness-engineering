# Audit F: the kit's architecture against chemistry and chemical engineering (2 December 2026)

Auditor session of the kit's architecture audit, part F (brief `research-tree/build/briefs/KIT-ARCH-AUDIT.md`; the
owner's words in `research-tree/build/KIT-SPEED-STATE.md`, "The owner on the delivered design" and "The owner's go for
the audit", outrank it). Kind analyse, on Fable. Audited: `docs/program/hypotheses/KIT-ARCHITECTURE-HYPOTHESIS-2026-12-02.md`
(read whole) and its notes file, sections 2.2, 3 and 4 to 13. Against: `arch/LANE-F.md` (read whole) and the teaching
texts it rests on, under `research-runs/kit-arch-2026-12-01/F/` (every text that extracted was read; section 9 lists
what was not).

**Standing.** Nothing was run, counted, simulated, built or fetched. No count over past jobs was made. Where this file
says what a mechanism would do in a session, that is an auditor's reading of a teaching text, marked [reading]; its
standing is "worth testing", no more. Short names of texts are the field file's (DK, PM, UB, SK, C, IC2, L1, L7, L8,
UCD, HMC, M2, M23, W1 to W3, KU, UO, WSP, WOP, LS). Nothing here is about how compounds are made: planning logic and
process design only.

## 0. Judgment

The spine of the design is this field used properly: the plan as a set of exact joins, one worker along a dependent
run, a maker with a sorter behind it, a way back and a way out, one written operation over many places. Around that
spine the field was picked from: the design took what the field permits and left most of what the field demands in
return, and it calls its first step serial by nature where the field's own planning is recursive.

- **Strongest thing taken:** the plan is the list of joins, made backwards from the finished change, with the
  details of the pieces left open (F1, decision D84). It is taken as taught and it is what lets work start in many
  places.
- **Most important thing left:** that the field divides the planning itself. Below every cut each side is its own
  target with its own plan, and a boxed part is designed apart; only the coarse levels and a last pass over what
  touches everything stay in one hand. The design keeps one planner for the whole job and says the field "did not
  give" planning by many hands (section 5, finding 1).
- **The hand-over:** the field has it, in three forms, and the design has the first half of one (section 6). Runs
  are bounded and thrown away; no part says what passes to the next worker; the planner's own window has no way out.
- **Of the 16 principles:** 5 used as taught (F5, F8, F11, F14, F15); 1 changed soundly (F3: the tree of pairwise
  joins dropped); 5 used with a change that costs something (F1, F6, F10, F13, F16); 3 half used with the other half
  absent, two of them marked "used" (F7, F9, F12); 2 not used for a reason that does not stand against the text (the
  balance half of F2; F4).
- **On the figures:** the bracket of 3.6 to 4.8 is arithmetic on past jobs in a model of a job the design itself
  dropped. Nothing in this field puts a ceiling there (section 7). This audit gives no figure of its own.

## 1. How this audit was done

Each step names the rule of the notes file (section 2.2) it rests on.

1. **All material in before any verdict** (A1). Order: brief; the owner's words; the field file whole; every kept
   text; only then the design and its notes.
2. **How each item is known, kept apart** (A9, A21). Three grades: the text at its place, read here; the field
   file's account of it; an auditor's reading. A verdict on the design rests on the first grade wherever the text
   speaks.
3. **A chart with fixed columns, nothing left out** (A3, A11): one row per principle (section 2) and per candidate
   part (section 3); a cell with nothing in it is kept as a finding.
4. **The mechanism and the condition it needs, not the activity** (A16, A17): each row says what produces the result
   in the field and what that depends on.
5. **The transfer test for every "changed" and "not used"** (A23): the connection in the home field, the features it
   depends on, whether one of them is missing in a session. The design's own reasons were put through the same test.
6. **Read for what speaks against** (A7, A10): for every "used", the part of the same teaching that the design did
   not take was looked for; that is where "picked from" shows.
7. **Assumptions named** (A8): every reason that rests on a count of the owner's past jobs is listed (section 7),
   with what the field's teaching says to the same choice, as he ruled.

**The field file checked against its texts.** The places cited under all 16 principles were opened. The account is
faithful: quotations, figures and places agree with the texts. Five points where it goes beyond or stops short of
them are in section 4; three of them matter for the design.

## 2. Every principle: what the text teaches, what the design did, the verdict

| | what the field teaches (place) | what the design did | verdict |
|---|---|---|---|
| **F1** plan backwards, as a tree; the plan is the set of joins | The target is taken apart with no starting point assumed; each precursor becomes a target and is treated the same way, until pieces are available or straightforward (C, lines 97 to 138; IC2 p. 2). One cut gives two smaller targets; the plan fixes the joins and leaves the means open (L1 pp. 3 to 7). | D84: the planner writes the joins only; details of pieces left open; a place handed out when its borders are fixed. | **Used; changed twice, each a loss.** (a) The recursion is flattened: sub-targets go to writers, never to a planner of their own (finding 1). (b) The stop rule that sets the size of a piece (cut until it exists already or is one straightforward write) is in the chart and in no decision; the grain is left to a count. The change "from the moment the shape is fixed" is sound. |
| **F2** where to cut: a join of known kind, and balance | Cut where a reliable join exists; a good cut makes both sides clearly simpler, a bad one leaves a side as complex as the whole (IC2 p. 2). Sides of about equal size and complexity shorten the longest chain (UCD, convergent synthesis). Complexity is read from structure (C, lines 147 to 165). A strong cut is worth preparatory steps (C, lines 147 to 152). | First half in D84 (a seam is a signature, a schema or a test). Balance refused: "size is not visible before the work; balance is restored while running (D85)". | **Half used as taught. Balance: not used, and the reason does not stand.** In the text "simpler" is judged from structure on the target, not from a time; the design's own code map gives structure. Taking over unstarted places moves independent places only; it cannot shorten a side that is one dependent chain (finding 4). |
| **F3** the longest chain carries loss and time; parts exact before the join | Loss compounds along the longest linear sequence, not over the number of steps; the same steps joined as a tree have a shorter chain (UCD; L8 pp. 6 to 7). Each fragment must be exactly one thing or the join multiplies the ambiguity (UCD, stipulations). | Exact seams before work (D84), the seam's check at the write (D87). Tree of pairwise joins refused (D88): a failed landing is refused and loses nothing. | **Exact-before-join: used as taught. The tree: not used, and the reason stands.** The ground in the text is material lost at each step; here nothing is lost. A batch with a split costs one check when it passes and about as many as a tree when it fails. The field file's claim that a failed pairwise join names its pair holds only at the leaves. |
| **F4** simple until late; the doubtful step first; a second route | An ideal plan keeps intermediates simple until late and has a second way for each step (L8 p. 5). The design procedure goes depth-first with least commitment because a late decision can sink everything (DK p. 122). Obstacles are recognised on the target and steer the plan (C, strategy 6). Ideas are proved at small scale before the plant (PM L2-3). | Least commitment used (D84). Risk first and the second route refused: "nothing tells beforehand ... which step is doubtful". | **Not used, and the reason does not stand.** The text tells the doubtful step from the plan: a join with no known precedent, an obstacle unit, a step applied to a complex intermediate. A planner that writes a join knows whether it is of a standard kind (finding 3). |
| **F5** order, then selectivity, then protection | Protection costs two steps a site; prefer another order of steps, then a selective step; one kind of guard in many places, lifted together; chosen after the full plan (L7 pp. 2 to 6). | Own copies; the frozen joins as the one guard; stubs built after the joins (D84, D85). | **Used as taught.** |
| **F6** the work-up costs more than the steps; dependent steps in one pot | A step ends in a work-up of several operations (UO p. 5); dependent steps are run with no isolation between them (WOP); adjacent tasks are merged up to the cycle time (UB section 6). | D85: a writer keeps a run of "nearby" places; an idle writer takes a slow run's unstarted places. | **Used; changed; one condition missing.** The field's run is defined by dependence, the design's by nearness in the code. Nothing stops rule 6 from giving the next dependent steps of a slow writer's chain to another writer, which is the hand-over this principle removes (finding 5). |
| **F7** on a support: completion by excess, one generic wash | The growing product stays bound to a carrier; leftovers are washed off; intermediates need no purification; the same operation for every step makes automation possible (UO pp. 2 to 5). Leftovers can also be captured mechanically (KU, scavengers, resin capture). | One filter for all, the kit brings checks where there are none (D87). Excess (two attempts) behind a count. | **Wash: used as taught. Excess: not used, reason stands** in the field's own terms: excess is for where nothing can be checked between steps, and the design checks at every write. **The support as the carrier of the work from one hand to the next: absent** (section 6). |
| **F8** one operation, many substrates; identity by place or tag | Operations grow as a sum, results as a product, when one operation is valid on every member (KU; WSP). Each vessel holds one product; a tag built alongside records each step (UO pp. 4, 7). A negative test of a pool clears all members (UO p. 6). | D85 (e) one written operation applied by a program; own copies; batches at landing (D88). | **Used as taught.** The field file dropped the mixture of variants; agreed. |
| **F9** the slow step; a rate per site that saturates | Where one step is far the slowest, what is before it waits; a catalyst works through a fixed number of sites and more input adds nothing once they are full (M23). | Hand-out and taking-in by a program (D89): more turnover per site. | **Half used. "More sites" (several planners, one per branch: the field file's N14) is absent from the list of verdicts**, while the design's own review names the planner's naming of places as the next limit. |
| **F10** level by level, coarse first; boxes; a value that only falls | Detail is added in layers; a part may be boxed when its inside does not affect the rest; weakly coupled matters come last, with backtracking (DK pp. 120 to 122). The value falls at every level; stop when it is too low (PM L2-22). Size decides batch or continuous first (PM L2-7). | D83: the gate, two looks. D84: a box given away when its border is fixed, while the planner goes on. | **Gate: used; changed; sound** (the text's value only falls because the production rate is fixed input; a job's size is not). **Early release: the permission was taken without its conditions** (finding 2). The text supports putting a box aside, not starting inside it early; the early start is the field file's own step. |
| **F11** no unit complete: maker, sorter, recycle | A low yield per pass becomes a high one overall because what did not react is separated and sent back; every unit in the loop carries the larger flow (HMC slides 2, 9; PM L2-8). Conversion per pass is a design variable (PM L2-13). A cheap coarse split first (PM L2-29). | D87: a program's checks at each write, the failure back to the same writer, cheap checks first. | **Used as taught.** One branch dropped by the field file and not looked at again: the by-product sent back until no more of it is made (PM L2-10; finding 8). |
| **F12** every loop needs a way out | What enters a loop and cannot leave builds up: purge it (PM L2-8; HMC slide 12; DK p. 124; SK rule 7). The purge loses good material with the bad; a recovery unit goes on the purge when the loss is worth it, on the recycle when the thing harms the reactor (PM L2-28). | D87: a piece leaves the retry loop after a computed number of passes. D85: a run ends at a computed length. | **The exit from the retry loop: used as taught. The field file's second half (a window is such a loop; its purge is a fresh session with a short hand-over) is absent, though F12 is marked used** (section 6). |
| **F13** set the rate at the bottleneck; fix a flow in the loop | Where the rate is set decides the rest of the stock control; it belongs at the last constraint to become active; stocks are controlled outward from it; in a loop back it sits inside the loop; it is hard to move later (SK slides 3 to 9, 29, 30; rules 4 to 6). | D88, D89: no new place while the backlog before the landing check is above its size. | **Used; changed; sound only when the landing check is what binds.** The text finds the place per case. When the writers' slots or the planner bind, its rule would have the planner pulled by free writers; the design has no such rule (finding 7). |
| **F14** layers by speed; feedback and feed-forward | A fast local loop under a slow one; act on what is at its limit, never on the cost itself; important limits belong in the fast layer (W1 to W3; SK slides 75 to 94, rules 1, 3, 8, 9). | Four loops nested by speed; decisions from observed limits; no gate "to the second" on time. | **Used as taught.** Not carried, because the field session read these texts in part: the order in which a cascade is brought up, and what happens when the master fails (section 4). |
| **F15** batch plants: the slowest stage, storage, merging, one vessel | Cycle time is the slowest stage over its parallel units; storage lets stages run at their own pace and batch size; adjacent short tasks merge; like batches run in a row; transfer is at once, held in the unit, or to storage (UB sections 2 to 6). | D83 (small job in one session); D85 (merge, like work in a row); D88 (a stock before the landing check, which takes its own batch). | **Used as taught**, the transfer rules included. Of the two remedies at the limiting stage, only storage: parallel units there are not among D88's alternatives. |
| **F16** the order of separations | The plentiful and easy first, the hard last on the least material, few units inside a loop, the feed cleaned only of what poisons (PM L2-11, L2-33 to L2-36). | D87: a fixed set of checks in rising cost. | **Used; changed; small.** The text orders by how much each step removes as well as by cost, measured; the design orders by cost alone. |

## 3. The field file's candidate parts

| part | in the design | verdict |
|---|---|---|
| N1 backward plan that outputs joins | D84 | used; its second test on every cut (balance, cut the large side again) and its stop rule are not in D84 |
| N2 size gate with a falling limit | D83 | used; changed soundly |
| N3 boxes given away during the front; the weakly coupled level last | D84 for the first half | first half used; second half absent from the list of verdicts (the combine step of D88 does part of it) |
| N4 tree of joins; parts exact first | D87 for "exact" | tree not used, reason stands |
| N5 no hand-over along a chain; short neighbours merged | D85 | used; changed (nearness for dependence) |
| N6 sorter, way back, exit; a fixed number in redo | D87 | used; the fixed number in redo is not stated (the backlog rule gives it only if redone pieces count in it) |
| N7 one wash for all | D87 | used as taught |
| N8 guards last | D84, D85 | used as taught |
| N9 one operation over many sites | D85 (e) | used as taught |
| N10 the slow place pulls, found per job | D88, D89 | used; changed (fixed at the landing check) |
| N11 the check train in measured order | D87 | used; changed (cost only) |
| N12 risk first, a second route | none | not used; reason does not stand |
| N13 excess where nothing can be checked | none | not used; reason stands in the field's terms; its switch is a count over jobs |
| N14 more sites, faster turnover | D89 for turnover | half used; "several leads, one per branch" absent |

## 4. Where the field file differs from its own texts

1. **"The planning itself is not parallel"** (its section 5). True as a description: no text shows several planners.
   But the texts give the independence that planning by several hands needs: each precursor is its own target (C,
   lines 127 to 131; L1 p. 3), and a boxed part is designed apart, with tools of its own (DK p. 121; p. 127: the
   separation train and the heat network are worked out by separate programs). The field file's own N14 says so.
2. **"As soon as a box's border is fixed its inside can be given away"** (F10). The text says a box may be put aside
   when its inside does not touch the rest. Starting work inside it before the outer levels are done is the field
   file's step, not marked as its reading. The text also says border values move as later levels are added, which is
   why the design is carried as a function of its variables (DK p. 122, the overall picture).
3. **The falling bound** is put as "one box: none", which reads as a bound that rises. In the text the first figure
   is the most hopeful one (PM L2-15, L2-22).
4. **"A failed pairwise join names its pair"** (F3): only where the two sides are single parts.
5. **The control texts were read in part** (about the first 8,500 characters of each). Not carried: a cascade is
   brought up inner loop first, with the outer one held by hand (W3, "Starting up a cascade system"); a cascade
   makes a system quicker, not safer, and if the master fails the whole fails unless there is a spare, a person, or
   the last setting is held (W3, "Failure"); the lower layer is built so that it need not change and can be run by
   hand (SK slide 79).

## 5. What this field would change in the design if it were used properly

Findings, each with the decision it touches and why it follows from the teaching. None is a redesign, and none is
tested.

1. **D84: the first step is not serial by nature; the field divides it by levels and boxes.** The design says this
   step is the one that cannot be divided and that the field "did not give" planning by many hands. In the text,
   only the coarse levels are one hand's work: what goes in and out of the whole, which boxes exist, what crosses
   their borders. Below a cut each side is planned as its own target (C; L1). A box's inside is designed apart (DK).
   What comes back to one hand is a last pass over matters that touch every box (L7 p. 5: guards after the whole
   plan; DK p. 121: the weakly coupled level). And a single planner is one occupied site in the sense of F9. So by
   this field a box too large for one write gets a planner of its own, which fixes the joins inside it and gives its
   places away; only a change at the box's border goes up. The design routes every found place and every changed
   join through one session for the whole job. [reading, from the texts' structure; no text shows it done by
   sessions]
2. **D84: early release needs the order of levels.** The design took "give a box away once its border is fixed".
   What makes that safe in the text: decisions inside a level are in precedence order; the coarse picture of the
   whole comes before any detail; a part is boxed only where its independence is known; the points to go back to are
   listed beforehand (DK pp. 121 to 122). D84 does not say that all boxes and borders are named, coarsely, before
   the first box is given away, nor which boxes may go early. The design pays for this with its "dear loop" (a
   changed join re-opens its places) and guards it with two checks of the seams' form.
3. **D84: the doubtful join first and small, with a second route named.** The planner can sort its joins into those
   of a standard kind and those nobody has seen work. The field puts the second kind first, tries it small before
   anything is built against it, and writes the other way down (L8 p. 5; PM L2-3). The design's checks of the joins
   test their form, not whether the approach works. This bears on the design's own second weakest point (how often
   the first step is wrong).
4. **D83, D84: the largest side is cut again, and a cut may be made.** When the second look finds one side as hard as
   the whole, the field's answer is to cut that side again, and where no good cut exists, to spend preparatory steps
   that create one (IC2 p. 2; UCD; C, lines 147 to 152). The design's answer is to lower the expected gain or to rely
   on taking over unstarted places. With this goes the stop rule of F1 as the rule for the size of a piece.
5. **D85, rule 6: do not take the next dependent step from the writer that holds its predecessor.** Sound for
   independent places; for dependent ones it re-introduces what F6 removes.
6. **A part for the hand-over** (section 6).
7. **D88, D89: where the pace is set is found per job.** By SK it is the last limit to become active, and the stock
   control runs outward from it. The design fixes it at the landing check. Its own review lists the limits in the
   order they move (writing, landing, the planner, the platform). Where the limit is upstream of the landing, the
   field would hold back what feeds the limit, here the planner's naming ahead of free writers. And of UB's two
   remedies at the limiting stage the design uses one.
8. **D87: a fault seen at several writers is told to all once.** The design holds that writers of one model err
   alike. That is the condition under which the field's cheap remedy pays: what keeps being made wrongly is fed back
   into every pass until no more of it is made (PM L2-10), at the price of a larger stream. In the design a failure
   goes back to its own writer only. [reading] Small.
9. **Section 11 (testing): bring the loops up from the inside.** The inner loop (writer and sorter) is made tight
   first with the outer ones held by hand; an outer loop judged over a loose inner one says nothing (W3). The
   design's last step tests the whole pipeline at once. Small, and outside the architecture.

## 6. The hand-over

**What the owner remembers is in the field file.** F6 states the problem: the hand-over between steps is the
work-up and costs more than the steps, so dependent steps stay with one worker; but a session's window fills, and
"chemistry has no word for" that. F12 gives the answer: a window is a loop in which failed attempts build up, and
"the purge is a fresh session with a short hand-over".

**What the texts teach about it.** Three forms, the first two in the field file, the third partly.

1. **Do not hand over along dependent steps** (WOP; UB section 6). Taken: D85.
2. **A loop that fills needs a purge, and the purge has a recovery question** (PM L2-8, L2-28; HMC slide 12). The
   purge is the cheap way out: cheaper than a separator inside the loop, and it loses good material with the bad.
   The text then asks one thing: is what is lost worth recovering? If yes, a recovery unit goes on the purge stream;
   if what builds up harms the maker, the cleaning goes on the stream that returns to it; if neither, none. For a
   session [reading]: a separator inside the loop is trimming the window; the purge is a fresh session; the recovery
   unit is the hand-over note, and it is a separation, keeping what is of value and leaving the rest; what goes back
   to a writer after a failed check should be clean of what misleads.
3. **Carry the work on a support, so that the hand can change at any finished step** (UO pp. 2 to 4, 7; WSP, encoded
   synthesis and string synthesis; KU). This is how the field made step-to-step transfer mechanical. The work in
   progress is bound to a carrier that outlasts every reagent. Each step is driven to completion before the next. One
   generic wash removes everything that is not bound. A tag built alongside by the same acts records each step; it
   must be small, made under the same conditions as the work, separable from the product, and quick to read by a
   machine (UO p. 7). Identity is the place on the rack or the tag, not anybody's memory. For a session [reading]:
   the carrier is the writer's own copy of the code; the tag is the record a program keeps from observed writes and
   check results; the wash is the sorter leaving only passed work in the copy; a successor is put on the same copy
   with its tag and its part of the joins, and needs nothing from the window that was closed.

Two smaller teachings. The batch transfer rules (at once; held in the unit, which blocks it; into storage) are about
finished work moving between stages, and the design has them (D84 at once, D88 into a stock). The control texts say
what makes the top layer replaceable: the lower loops hold their set points without it, and on a failed master the
last setting is held or a person takes over (SK slide 79; W3, "Failure").

**Does the design have it?** The first half of form 2 and the makings of form 3, but no hand-over.

- It has: no hand-over along a run (D85); a bounded run, which is a purge of the writer's window; an exit from the
  retry loop (D87); own copies, a program's record of claims and done-state, a check at every write, and "never a
  place in work" taken by another (D85, D89). Its notes say plainly that understanding in a worker's window is
  "thrown away at the end of a run".
- It lacks, with no decision and no alternative weighed:
  - **what a successor gets when it follows another worker on the same stretch.** D86 hands every writer the same
    thing, its part of the joins and locations from the map, whether or not someone was there before. The time a
    successor needs to its first write is the value lost at that purge. It is also the design's first weakest point.
    The design works on it from the feed side only (what planner and map hand in), never from the purge side.
  - **whose copy the successor works in.** For a step that depends on work not yet landed, the successor needs the
    predecessor's copy, not a fresh one. The design does not say.
  - **the piece that leaves the retry loop** "to one fresh, stronger session": what goes with it is not said.
  - **the writer that is stopped for looping or stalling** (D89): what becomes of its place in work is not said. In
    the field's terms the copy at its last passed write, with its record, is what the next worker takes.
  - **the planner.** It is the one session that lives the whole job and receives every found place and every changed
    join. Its window is the loop of F12 with no way out. Because the joins are written down, a successor is
    possible; none is designed.
- The design's rule "locations, never a summary of code" (from the agent-systems field) answers the recovery
  question with "none", without having asked how much is lost. The field's own criteria for a tag point the same
  way as that rule and further: a record made by a program from the acts themselves, plus the decisions the leaving
  worker made that later places inherit, which by D84 are joins and belong with the planner.

So the top session's reading holds for this field: the design bounds a writer's run and has no hand-over for a
session that fills its window. In the list of verdicts F12 stands as "used (D87)"; only its retry-loop half is.

## 7. Choices that rest on counts of the owner's past jobs

He ruled that such a reason does not stand by itself and that the field's teaching is to be asked.

| choice | the count it rests on | what this field says |
|---|---|---|
| D85: no fresh session per file or per place | counts 13, 15 | Supports it (F6; the merge rule of UB section 6). The notes call the count "the stronger ground"; under the ruling the teaching is the ground and the count a later check. |
| D83: a gate | count 15 | Supports it: size decides first, as a rough guide (PM L2-7). |
| D87: not one check at the end | count 2 | Supports it (F11; W1 on the lag of a check far from the fault). |
| D89: decisions not by the lead's turns | count 15 | Supports it (F9: one occupied site). |
| D84: no complete plan before work starts | the ceiling table (the front as 38 % of the old limit) | **Opposes it in its own setting**: the field plans to a complete base case first, because a late level can sink everything (DK p. 122; L7 p. 5). The choice can still stand, on the argument that planning here is paid in the same currency as doing (the field file's section 5), which is no count; then the field's conditions for early release come with it (finding 2). |
| D80: "refuted if" the longest chain in past many-file jobs is above half the work | a count yet to be made on past jobs | **Cannot refute, by this field.** The chain belongs to the plan: the same steps give a chain of 10 or of 6, of 7 or of 3, by how they are joined (UCD; L8 pp. 6 to 7). Past jobs were cut forwards and by file; their chains are an upper limit for a backward plan, not the job's nature. This is the owner's own doubt about a ceiling "specific to our jobs". |
| Section 6: a cap between 3.6 and 4.8 | the earlier table, in the earlier model of a job | Not a ceiling of this design, as its own limits section says. For work made side by side between fixed joins the field's arithmetic gives: the planning step, plus the largest part that cannot be cut, plus the join and its check. The field has a means against each term, and the design left one of each: planning by levels and boxes (finding 1), cutting the largest side again (finding 4), units at the limiting stage (finding 7). How large the gain is, is not known; no figure is offered here. |

Not counts, but assertions with nothing under them: "size is not visible before the work" (F2) and "nothing tells
beforehand which step is doubtful" (F4). One of the texts gives the caution itself: a rate law that fits the data
does not show the mechanism is right (M23, first slide).

## 8. The judgment, plainly

Used properly where it was used; picked from in what was left. Every mechanism the design took from this field is
taken as the text teaches it, with one exception that costs (the run defined by nearness). What it left falls into
one pattern: the field's permissions are in (cut and start early, keep a worker on its run, send back what failed,
set the pace at one place), and the field's matching duties are out (cut in balance and cut again, order the levels
and box only what is known independent, take the doubtful step first, find the limiting place per job, give a full
loop its way out with a decision on what is recovered). Two of the lefts are not small. The first step is called
serial by nature where the field divides it. And there is no hand-over, where the field has a worked answer and the
design already holds its pieces.

## 9. What was not read, and limits of this audit

- **Texts.** Corey's lecture after line 545 (the worked syntheses: left out on purpose, as the field session did,
  and as the brief's rule on making compounds requires). Everything that came through as pictures only: the balance
  equations of HMC, DK's figures 9 and 12, the figure-only slides of SK, the structure drawings of L1, L7, L8 and
  IC2. The texts the field file lists as never fetched or failed.
- **Where this field's direct teaching on hand-over would be, none of it on disk** [general knowledge, carries no
  weight]: process chemistry's choice of isolation and hold points in a telescoped sequence; batch records and shift
  hand-over in plant operation; start-up and shut-down; the cycle between regenerations of a catalyst that loses
  activity (the nearest plant case to a window that fills; PM L2-5 only names it as input data). Reading them needs
  the owner's "approve:".
- **In the repository.** Not read, as instructed: the other field files, the measurements, the record book's long
  records, and the notes file's sections 1 and 2.1. So the counts the design cites were not checked, and where the
  design leans on a rule P its wording was taken from the hypothesis.
- **This audit** is one session's reading. Its mappings from a text to a session are marked [reading] and are
  untested. It judged the design against one field only; a part it finds missing may be supplied by another field's
  teaching that this session did not read.
- Tokens of this session: not counted. Nothing committed.
