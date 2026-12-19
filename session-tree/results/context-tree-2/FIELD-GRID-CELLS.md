# Field file: grid cells of the entorhinal cortex, from the full reading (field session B, 2026-12-02)

Written by field session B (transcript 0868b365, Fable, kind analyse) from a reading of every text in full. The first
refuter's version, written from passages, is kept as `FIELD-GRID-CELLS.passages.md`. This file neither defends nor
repairs the design and proposes no replacement. Worked by `METHOD.md` (function first; the mechanism with what it
rests on and what it cannot do; a restatement without the field's words; what a transfer would need).

## 1. What was read, and the scope test

Texts are under `research-tree/build/teaching/context-tree/<directory>/`. "Whole" means every line of the text file
named; figures were not seen (only their captions).

| short name | directory | what it is | read |
|---|---|---|---|
| SCH | `gridcells-scholarpedia` | Moser and Moser, "Grid cells", Scholarpedia: encyclopedia article by the discoverers | whole (`text.txt`; its "Future" section was cut by the helper) |
| NOB | `gridcells-moser-nobel` | E. Moser, Nobel lecture 2014 | whole, sections 1 to 8 |
| FBB | `gridcells-fiete2008` | Fiete, Burak, Brookings 2008, "What grid cells convey about rat location": paper | whole, with "Experimental tests", "Discussion" and the appendix taken from `text.full.txt`; the body of its Table 1 did not survive extraction |
| WPB | `gridcells-wei2015` | Wei, Prentice, Balasubramanian 2015, "A principle of economy predicts the functional architecture of grid cells": paper | Introduction to Discussion whole; **not read:** Materials and methods (the derivations) and Appendix 1 |
| SF | `gridcells-sreenivasan-fiete2011` (new) | Sreenivasan and Fiete 2011, "Grid cells generate an analog error-correcting code": paper. The first round listed it as having no open copy; an open copy was on a physics summer school's site | main text whole; **not read:** Online Methods and the supplement. Formula symbols are damaged in the text layer; the argument was read from the prose |
| WBF | `gridcells-welinder2008-review` (new) | Welinder, Burak, Fiete 2008, "Grid cells: the position code, neural network models of activity, and the problem of learning": tutorial review by the theorists, from an author's laboratory page | whole |
| CMU | `gridcells-cmu15883-lecture` (new) | Touretzky, "Grid Cells and Path Integration", lecture 3.7 of a university course on computational models of neural systems (2023): lecture slides | whole (slide text; pictures not seen) |
| BB | `gridcells-barry-burgess2014-primer` (new) | Barry and Burgess 2014, "Neural mechanisms of self-location": a journal's primer | whole |
| RNS | `gridcells-rns-lecture` (new) | Parhami, slides to the textbook "Computer Arithmetic", Part I: chapter 4, "Residue Number Systems" (slides 69 to 91) | chapter 4 whole; chapters 1 to 3 not read. Slides, so thin; symbols partly lost |

**Scope test (rule 8 and rule 1).** His note needs five things from the field: the lattices as measured (how many,
what step between them); the code (a place as a set of phases; "incommensurate"); the lookup; the update; and the
limits. Teaching texts in the rule's sense are SCH, NOB, CMU, BB and RNS; WBF is a teaching review by the people who
made the theory; FBB, WPB and SF are single papers, read for their model sections. Every part of the note now has at
least one teaching text and the paper in which the mechanism is derived. **Where the scope is still short:** (a) no
course or textbook text teaches the *code* itself. The neuroscience lectures stop at "the path integrator"; the two
readings of the code live in papers and in WBF. The only textbook-level text on the arithmetic of such a code is RNS,
and it is slides; a chapter in prose was looked for and three hosts did not answer. (b) How the code is read out is
taught nowhere; it is in FBB and SF, and both call that part speculative or one model among others.
**Not read at all:** Stensola and others 2012 (the measurement of the modules; taken here from NOB and BB), Mathis and
others 2012, Burak and Fiete 2009, and Moser, Rowland, Moser 2015 (fetched by the first round, dropped for size; it
repeats NOB). **Not had:** nothing that the first round listed as missing for this field.

## 2. What is observed (the facts the theories read)

**G1. Each cell fires on a regular triangular lattice; a lattice has three parameters: spacing, orientation, phase.**
(SCH, "An entorhinal spatial map"; NOB 3; BB.) Nothing like the pattern exists in the senses; it is made inside the
circuit (NOB 3).

**G2. The lattices come in a few discrete steps ("modules").** In one animal the spacing rises in steps: "there were
only four or five levels of spacing", found in recordings that covered part of the structure; going down the
structure "new modules were recruited in an additive manner", and "the number of cells in each module decreased
substantially" from the finest to the coarsest. The smallest spacing is about 30 cm, others above a metre. "Despite
considerable variation in the scale ratios, the mean ratio was almost constant, between 1.40 and 1.43 ... just like
in a geometric progression" (NOB 3, figure 12: 32 modules in 11 rats). Other counts: 1.64 with a spread of 0.09 in
six pairs from an earlier study, 1.42 with a spread of 0.17 in 24 pairs (WPB, "Comparison to experiment"). An
estimate of the total: about ten modules (WPB, Discussion); "room for at least a dozen" (CMU, Conclusions).

**G3. Inside a module the cells differ only in phase, and all phases are present.** Same spacing, same orientation;
the phases of neighbouring cells look scattered at coarse resolution, with some fine-scale order (NOB 3 and 6). Often
the orientation is shared across modules too (NOB 5).

**G4. A module is rigid; modules are loose against each other.** Two cells of one module keep their phase relation
across rooms and experiences; "cells from different modules might have unpredictable spatial relationships". "A grid
module operates like a universal map that does not care about the detailed content of the environment", unlike the
place cells downstream, which take "completely different configurations" in a new room (NOB 4). The structure is
there "instantly in novel environments" (CMU).

**G5. The pattern is tied to the surroundings and bent by them.** Its orientation settles a few degrees off the
walls, and walls shear it (NOB 5). Moving a cue card rotates it (CMU; WBF). Stretching a familiar box at first
stretches the lattice with it; with repetition that fades (BB, "Combining ..."). Modules can respond differently to
the same change of shape (BB).

## 3. Mechanisms

**G6. Updating: each module is a network that holds one pattern in any shift, and movement shifts it.** Mutual
inhibition makes a stable pattern of activity; all its translations are equally stable states; inputs carrying speed
and direction push the pattern along, so the active set tracks the animal (NOB 7; BB, "Continuous attractor
networks"; WBF, "Continuous-attractor models"; CMU). *Rests on:* a quantity that changes by known increments; wiring
that is the same for every cell of the module; enough cells per module (models need thousands, WBF). *Cannot:* stay
right by itself. "By its nature, path integration is an iterative process and errors will accumulate unless
corrected by reference to environmental information"; hamsters in the dark manage about three circuits before they
are lost (BB, "Neural processing of self-motion"). In the models a noisy network integrates for about ten minutes and
a hundred metres before the single-cell pattern is destroyed (WBF). How the wiring comes about "has received
relatively little attention" (WBF, "Learning ..."); a second family of models (interfering oscillations) explains the
same pattern from single cells, and neither is settled: "as yet no direct evidence that grid cell firing patterns
perform path integration in the way envisaged" (BB).
*Without the field's words:* a small register that holds one coordinate modulo its own length and adds each
increment as it arrives; it drifts unless something outside resets it.

**G7. The remainder reading of the code: a place is the list of its remainders against each period.** With N periods
a position x is held as (x mod period 1, ..., x mod period N), "an unusual yet well known numeral system ... called
the residue number system" (FBB, "Formal mathematical description"). In whole numbers with periods that share no
factor the list is unique up to the product of the periods: 3 and 4 give 12 places; 13, 15, 16, 17, 19 give
1,007,759. With real periods and phases known only to a fifth of a period, twelve lattices of 30 to 74 cm still
separate about 2,000 m at 6 cm, by the paper's count; range grows as a power of phase precision and exponentially
with the number of lattices (FBB, "Capacity of grid cells"). *Rests on:* periods whose ratios are "not small rational
numbers" (SF, "Range grows exponentially"); phases read finely; and one assumption the paper calls its only one, that
the lattices stay periodic with unchanged periods over ranges far beyond the largest period, which "it will be
important to test" (FBB, "Experimental tests"). *Counterexample inside the text:* periods 6.3, 11.9 and 15.4 cm
"might naively" give 2,356 cm; with 1 cm of phase uncertainty the code repeats after 108 cm (FBB).
*Without the field's words:* several short wrap-around counters with unrelated lengths name one point in a range far
longer than any of them.

**G8. In that reading no register is the top one, and an update never carries.** All periods can be of similar size
without loss of range; all change at about the same rate; information is shared "democratically", so losing some
lattices should hurt "equally at all scales" (FBB, "Narrow range of grid periods"). Adding a displacement is done by
each lattice separately: "no coordination (and therefore no recurrent processing) is required between lattices"
(FBB, "Carry-free arithmetic"). The arithmetic text says the same of machines: one small adder per modulus, side by
side (RNS 4.1). *Rests on:* the change being an increment known to every register.

**G9. What that arithmetic cannot do.** The textbook slides give the price under the heading "Why are RNS
applications limited?": "Sign test and magnitude comparison are difficult" (six numbers are shown whose order cannot
be read from their remainders); general division is difficult; to compare or to read the number out one converts,
either to a place-value form or through a table with one entry per value of each remainder; and the method pays only
when much adding and multiplying is done between converting in and converting out (RNS 4.3, 4.4). The neuroscience
paper finds the same without naming it: "faraway points are regularly mapped very close to each other" (with periods
17, 18, 19 the codes (16,16,16) and (16,17,18) are places 16 and 5,813); beyond one firing field "closeness in real
space is unrelated to closeness in the grid cell representation"; a simple read-out "cannot compute distance" (FBB,
"Distance metric is not preserved"). A network that turns the phases back into a distance is sketched in the
appendix; it needs an inner representation as fine and as long as the range, hence many cells (FBB, appendix).
*Counterexample for any use as an index:* such a code answers "is this the same key" and "add this much"; it cannot
answer "which is larger", "what lies between" or "what is near" without converting back.

**G10. Read whole, the code is fragile; used over a small part of its range with a decoder, it corrects itself.**
Over its full range the code is "pathologically sensitive to noise": a small error in one phase names a place
anywhere in the range (SF, "Extreme noise sensitivity"). If only a small part of the range is ever used, the valid
codes lie far apart, a damaged code falls between them, and mapping it to the nearest valid one repairs it; the
error left shrinks exponentially with the number of lattices at a fixed ratio of used to possible range (SF,
"Abstract structure ..."; FBB, "Robustness": with periods 15, 17, 19, 22 and a used range of 250, an error of one in
any phase points beyond 6,000 and is flagged). *Rests on:* a decoder that knows the valid codes. In the model that
is a layer of read-out cells, each wired during actual visits to the lattice cells active at its place: "These
weights constitute templates ... The visited locations in the learning run determine" the valid range; the best
match wins and resets the lattices (SF, "GPC decoding can be performed by a simple neural network"; WBF, "The role
of interactions ..."). *Cannot:* (i) Above a threshold of noise "practically no information can be recovered" (SF,
figure 3). (ii) An error common to all lattices, such as a wrong speed signal, "cannot be corrected" (SF,
Discussion). (iii) Without the decoder the code is worse than a plain one (SF, Predictions, second). (iv) The
decoder is the cost: "If the readout is unary ... and its complexity is included ... the relative advantage ...
declines substantially"; "readout complexity may be why the brain employs" plainer codes elsewhere, "if fast readout
is critical and representational noise is not the bottleneck" (SF, "Readout network complexity"). (v) About half the
code's range is given up for the correction in the paper's examples (SF, figure 3 caption).
*Without the field's words:* spend a large key space on few keys; a damaged key then matches nothing and is snapped
to the nearest real one; the price is a table of all real keys that every reading goes through.

**G11. Looking a place up: two read-outs, and where the entries are.** (a) The label read-out: a sparse cell (a
place cell) wired to the phases of one place fires when the current phases match its template; that is a match, not
a search. It can tell two like-looking places apart and recognise a place whose look has changed, but "cannot be
used to compute ... vectors" between places. (b) The metric read-out: a separate network that inverts the code
(G9); whether animals have one is unknown (FBB, "Downstream uses ..."). The entries of the index are therefore the
read-out cells, one small set per stored place, and their number grows with the places stored, not with the logarithm:
with the cell count of the rat's hippocampus a one-place-per-cell code covers at most about 20 by 20 m at that
resolution, so "spatially compact place fields will only form at salient locations" (FBB, "Place-label readout" and
prediction 7). A read-out cell must pool "many or a majority" of the lattices in the remainder reading (FBB,
prediction 3); anatomy gives each place cell perhaps a quarter of them (WPB, Discussion).
*Without the field's words:* the periodic code is the key; the store is a second structure with one entry per stored
key; lookup compares the current key with the stored templates all at once and takes the best.

**G12. The lattices are not a map and hold nothing.** "Grid cells do not assign unique labels" to their cells of
space; the whole code "does not specify at any one instant in time a layout for all space. Rather, it is a system
that produces the label for any location once the rat moves to that location ... more accurately resembles the
output of a global positioning system device than a map" (FBB, "Grid cells and the concept of a map of space").
Memories of places and routes are put elsewhere (NOB 4; WBF, "The role of interactions ...").
*Counterexample:* the code cannot list what is stored, cannot be scanned, and does not grow or shrink with the
content.

**G13. The nested reading: coarse lattices settle which stretch, fine ones settle where in it.** The other theory
takes the largest period "to be comparable to the range" and asks which arrangement reaches a required resolution
with the fewest cells. Each scale must remove the ambiguity the next finer one leaves, so the next period must
exceed the width of this scale's firing field. Result: a constant ratio between neighbouring periods (a geometric
progression), a triangular lattice, and a ratio of about 1.44 to 1.65 in two dimensions depending on the decoder,
with a flat optimum (within 5 % of the fewest cells for ratios from about 1.3 to 1.9); the number of scales grows
with the logarithm of range over resolution (WPB, Results and Discussion). It is, in the paper's words, "a neural
analog of a base-b number system", and the best base for a code whose cost is base times number of digits is e
(WPB, Discussion). *Rests on:* a range no larger than the largest period; a fixed resolution demanded by behaviour;
cells as the cost. *Cannot:* reach beyond the largest period; for that the lattices would have to grow or the world
be cut "into large sections ... across which remapping occurs", and "remapping occurs readily over relatively small
(meter length) scales" (WPB, Discussion).
*Without the field's words:* a place-value number written in a small base; one digit per scale; read from coarse to
fine.

**G14. The two readings exclude each other in what they predict, and the field has not decided.** Remainder reading:
periods of like size, unrelated; any lattice lost blurs everything a little; range far beyond the largest period
(FBB; SF). Nested reading: a geometric ladder; losing fine lattices costs precision, losing coarse ones confuses
distant places; range about the largest period (WPB, Discussion, on lesions). What is measured (G2) is a geometric
ladder with a ratio near 1.4, which the nested theory derives and which the remainder papers did not assume: "As
originally proposed, the grid scales in this scheme were not hierarchically organized (as we now know they are)"
(WPB, Discussion). The theorists of the remainder reading themselves leave open whether the brain uses it: the
lattices may instead be read one at a time over separate small regions, or all together over the same small region
at different resolutions (WBF, "Position coding by grid cells", last paragraphs). The nested theory allows that the
spare range of a ladder "sometimes" serves error correction (WPB, Discussion).

**G15. One code per setting.** Across rooms the modules can shift against each other (G4), and then the cells
downstream change wholesale; resetting only some lattices gives a partial change (CMU; FBB, prediction 8). The
remainder papers suggest the spare range might be cut into blocks, one per context (FBB, "Place-label readout",
end): a suggestion, untested there.

## 4. His note, point by point

His words: "The entorhinal cortex does not store a map as a tree. It runs several hexagonal lattices at once, each a
fixed step coarser than the last. A location is the set of phases across those lattices, not a path down a
hierarchy. Steal: a spatial index as a handful of periodic codes at incommensurate scales, instead of a deeper B+
tree. Lookup is a phase match. Insert does not split a page."

| point | what the texts say for it | what they say against it | what they do not say |
|---|---|---|---|
| "does not store a map as a tree" | there is no tree anywhere in the account | it does not store a map at all (G12); the store is the layer downstream (G11) | nothing compares it with a tree index |
| "several hexagonal lattices at once, each a fixed step coarser than the last" | four or five found, about ten estimated; mean step 1.40 to 1.43 (G2) | the step varies "considerably" between pairs; cells per module fall steeply towards the coarse end (G2) | the count over the whole structure in one animal |
| "A location is the set of phases across those lattices, not a path down a hierarchy" | the remainder reading (G7, G8) | the nested reading derives the measured step from exactly a coarse-to-fine hierarchy (G13); the two readings exclude each other and the field has not decided (G14) | which one the animal uses |
| "a handful of periodic codes at incommensurate scales, instead of a deeper B+ tree" | range grows exponentially with the number of lattices, as a tree's reach does with depth; all lattices are read at once (G7, G8) | "incommensurate" is the remainder reading's condition, while "a fixed step" is the nested reading's result: the sentence joins two theories that predict different things (G14). The code is a key, not an index: the entries are elsewhere and grow with content (G11, G12) | whether a constant step and unrelated periods can hold together. *My arithmetic, not a text's:* a step of 1.40 to 1.43 makes every second period 1.96 to 2.04 times the first, close to a simple ratio; count first |
| "Lookup is a phase match" | the label read-out and the decoder are template matches, best match wins (G10, G11) | it needs one template per stored key and a comparison against all of them; "what is near" and "what lies between" are lost (G9); the decoder is named as the cost (G10) | how fast or how large such a match can be outside nerve tissue |
| "Insert does not split a page" | nothing in the code is reorganised when a new place is met: the label exists as soon as the animal is there, the structure is "expressed instantly" (G4, G12) | the range is fixed in advance; past it the code repeats (ambiguity instead of a split), and the answer in the texts is to cut the world into separately anchored maps (G13, G15). What is inserted is an entry in the downstream store (G11), about which the texts give no cost | what insertion costs in the store |

## 5. For a transfer to sessions, this needs (questions for the designer, not answers)

1. **Something that plays the part of position.** Every mechanism here is about a low-dimensional quantity with a
   distance, whose changes arrive as increments (G6, G8). The texts treat physical space only; none of the nine says
   anything about codes for things that are not places.
2. **If the key is an arbitrary name** (a file, a topic, a decision), its remainders are several unrelated hash
   functions of it. What survives of the field then: exact-match lookup, and detection of a damaged key through spare
   range (G10). What does not: nearness, order, ranges (G9), and the carry-free update, which needs increments (G8).
3. **A store of valid keys that every lookup goes through** (G10, G11), which grows with content.
4. **An outside reference that resets the code** (G6), and a rule for when a setting gets a code of its own (G15).
5. **A decision between the two readings.** The nested one is a place-value hierarchy with a small base, whose
   optimum comes from a stated cost (cells per scale times scales at a fixed resolution); it carries over only if a
   session-side cost has the same terms (`METHOD.md` point 3). The remainder one gives equal registers and repair,
   at the price of G9 and of the decoder.
