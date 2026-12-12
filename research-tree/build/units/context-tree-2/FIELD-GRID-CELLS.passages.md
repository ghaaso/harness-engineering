# Field file: grid cells of the entorhinal cortex (refuter b4b0f003, 2026-12-02)

**Read by me, at passages** (texts under `research-tree/build/teaching/context-tree/`; `FETCH-B.md`): Moser and Moser,
"Grid cells", Scholarpedia, the sections on path integration, the entorhinal spatial map, and grid cells and place
cells ("SCH"); Fiete, Burak, Brookings 2008, "What grid cells convey about rat location", the sections "Capacity of
idealized modular position code", "Comparison with place cell coding", "Beyond capacity" through "Robustness"
("FBB"); Wei, Prentice, Balasubramanian 2015, the section "Intuitions from a simplified model" ("WPB"). **Not read:**
the Nobel lecture (the modules as measured, distortions by the shape of the room, how the pattern is generated); the
rest of FBB (capacity with noisy phases, the read-out) and of WPB (the derived ratio between scales and its
comparison with data). So the measured ratio between successive scales is not in this file.

His words: several lattices at once, each a fixed step coarser than the last; a location is the set of phases, not
a path down a hierarchy; "a handful of periodic codes at incommensurate scales"; lookup is a phase match; insert does
not split a page.

## Mechanisms

**GC1. One fixed periodic map, the same everywhere.** Each cell fires on a regular lattice described by spacing,
orientation and phase. Neighbouring cells share spacing and orientation and differ in phase. The map "is activated
in a stereotypic manner across environments, irrespective of the environment's particular landmarks". *Place:* SCH,
"An entorhinal spatial map", "Grid cells and neural circuits for path integration".

**GC2. A position is the set of phases across lattices of different period, and that set is unique over a very
large range.** The idealised case is arithmetic with remainders: periods 3 and 4 give 12 distinct positions; the
five periods 13, 15, 16, 17, 19 name every position up to 1,007,759. "Capacity scales combinatorially in the number
of lattices." The paper's estimate: some 5 x 10^4 cells cover 2,000 m at 6 cm; a code with one cell per place would
need about 10^10. *Rests on:* periods that share no common factor; phases read accurately. *Place:* FBB, "Capacity
of idealized modular position code", "Comparison with place cell coding".
*Without the field's words:* a few independent small counters, each wrapping at its own length, together name one
point in a space far larger than any of them.

**GC3. No register is the top one.** In a place-value number the leftmost digit carries the large scale and changes
a million times more slowly. Here "it is possible for all the moduli to be of the same magnitude, without
sacrificing capacity", all "increment at approximately the same rate", and the lattices "share information ...
'democratically'": losing some "should degrade ... behavior equally at all scales". *Place:* FBB, "Narrow range of
grid periods".

**GC4. Updating needs no carry and no coordination.** When the position changes, "each lattice can directly (in
parallel) ... add [the displacement] to its previous phase"; "no coordination (and therefore no recurrent
processing) is required between lattices". *Rests on:* a change that is known as an increment (the animal's own
movement). *Place:* FBB, "Carry-free arithmetic".
*Without the field's words:* an update touches each counter separately and never ripples into a neighbour.

**GC5. The price: nearness is lost.** "Faraway points are regularly mapped very close to each other": with periods
17, 18, 19 the codes (16,16,16) and (16,17,18) stand for positions 16 and 5,813. Beyond the width of one firing
field "closeness in real space is unrelated to closeness in the ... representation", and a simple read-out "cannot
compute distance". *Place:* FBB, "Distance metric is not preserved".
*Counterexample this gives for any use:* such a code answers "which one" and cannot answer "what lies near" or
"everything between". The database field says the same of hashing (`FIELD-DATABASE.md` DB8.2, DB0.8).

**GC6. Spare capacity detects and corrects errors.** If only a small part of the range is ever used, a wrong phase
points far outside it and "is easily flagged even without knowing which phase is wrong"; dropping the wrong one
recovers the position. That a small error in the code means a large error in position "is an asset" here. *Place:*
FBB, "Robustness".

**GC7. The code is kept current by integrating movement and held in register by landmarks.** The pattern implies
that positions "must be integrated ... from speed and direction signals"; its stability implies that it "must be
associated with geometric boundaries and landmarks", which can override the integration. "How path integration
signals are integrated with external sensory input has not been determined." *Place:* SCH.
*Limit:* a code updated by increments drifts unless something outside re-anchors it.

**GC8. Reading it out for other uses needs a second code.** A cell fed by lattices of several spacings fires at one
place only (its pattern repeats far beyond any room); the same could arise "merely from random connectivity" with
competitive learning. The paper suggests the system "might implement something analogous to modulo arithmetic".
*Place:* SCH, "The relation between grid cells and place cells".

**GC9. A second reading of the same anatomy: nested scales.** The other text treats the scales as a hierarchy from
coarse to fine, each one locating the animal within the cell of the one before (six cells instead of eight for an
8 m track at 1 m), with the rule that the period of the next scale must exceed the field width of this one, to
avoid ambiguity. It notes that ambiguity could also be resolved "by combining the responses of more grid modules,
provided they have mutually incommensurate periods", and gives an anatomical reason for preferring resolution scale
by scale. *Place:* WPB.

## Against his wording

His sentence joins the two readings: "each a fixed step coarser than the last" is the nested one (GC9); "phases at
incommensurate scales, not a path down a hierarchy" is the remainder one (GC2 to GC4). The texts keep them apart,
and they differ in what they give: the nested code keeps nearness and has a top scale; the remainder code has
neither and gets capacity, equal registers and carry-free update. "Insert does not split a page" is GC4, and it
rests on changes that arrive as increments.

## For sessions, this needs

Something that plays the part of several independent wrap-around coordinates of one item; changes that come as
increments to those coordinates; questions of the kind "which one", since "what is near" is lost (GC5); and an
outside reference that re-anchors (GC7).
