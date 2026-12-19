# Field file: the dentate gyrus and CA3 (refuter b4b0f003, 2026-12-02)

**Read by me, at passages** (texts under `research-tree/build/teaching/context-tree/`; `FETCH-A.md`): O'Reilly and
others, *Computational Cognitive Neuroscience*, chapter 7, sections 7.2 to 7.2.3 ("CCN"); Rolls 2013, "The mechanisms
for pattern completion and pattern separation in the hippocampus", the sections "Storage capacity", "Recall and
completion", and "Pattern separation of CA3 cell populations ..." through the paragraph on neurogenesis ("Rolls");
Gerstner and others, *Neuronal Dynamics*, section 17.2.4 "Memory capacity" ("ND"). **Not read:** the rest of Rolls
(the direct input path in detail, tests, recall to cortex), ND 17.1 to 17.2.3 and 17.2.5 to 17.3, the Scholarpedia
article on the Hopfield network, the short web page on attractors. Organising principles only.

His words for this field: first blow the key into a much larger sparse code so that similar keys stop colliding;
then complete a hit from a partial cue; "separate the anti-collision step from the lookup".

## Mechanisms

**DG1. Sparse codes collide rarely, by arithmetic.**
*Function:* store a new item at once without disturbing the stored ones.
*How:* if a unit is active in 1 % of items, two random items share a given unit with probability 0.01 %; at 25 %
(typical of cortex) it is 6.25 %. Sparseness comes from strong inhibition; a unit then fires only on a conjunction
of several inputs. *Rests on:* many units, a high threshold. *Cannot:* represent what two items have in common;
that is the price (see `FIELD-HIPPOCAMPUS-CORTEX.md` HC1). *Place:* CCN 7.2.2.

**DG2. A few strong, random inputs per storage cell set a fresh pattern for each item.**
*How:* each CA3 cell receives about 46 connections from the dentate's cells, strong enough to dominate its firing;
"this has a randomizing effect on the representations set up in CA3, so that they are as different as possible from
each other". The best number is "in the order of 35-50". The dentate has many cells (a million in the rat, against
300,000 in CA3), sparse firing and strong inhibition.
*Rests on:* randomness of the wiring; the strong path being used when storing.
*Standing of "much larger code":* the text is careful: the dentate's number "may not represent expansion of numbers
relative to the number of" its input cells; the decorrelation comes from many cells with competition and strong
inhibition. *Place:* Rolls, "Pattern separation and the sparse connectivity of the mossy fibre inputs" and the two
sections after it.

**DG3. Two input paths, one for storing and one for recalling.**
*How:* the strong sparse path through the dentate forces a new, separated pattern during learning; it "may be
necessary for new learning ... but may not be necessary for the recall of existing memories". The weak direct path
from the cortex, whose connections learn, is what reactivates a stored pattern "especially when [the inputs]
represent only a partial memory retrieval cue". A chemical signal can turn down the recurrent connections during
learning so that the outside input dominates.
*Rests on:* a signal that says whether the present moment is for storing or for recalling.
*Place:* Rolls (the prediction on the mossy fibres; the paragraph on acetylcholine); CCN 7.2.1.
*Without the field's words:* the step that keeps similar items apart is applied on the way in; a lookup does not
pass through it.

**DG4. Completion: any sufficient part recalls the whole.**
*Function:* recall by content.
*How:* the storage cells are connected to each other; storing an item strengthens the connections among its active
cells, so that later "a subset ... can trigger recall of the remainder". "The whole of the memory can be retrieved
and completed from any part", in either direction (the object from the place, the place from the object). The
textbook's contrast: this is "content addressable memory - any sufficiently specific subset of information can serve
as a retrieval cue", where "memory in a computer is accessed by a memory address or a variable pointer, which has no
relationship to the actual content"; and "the more specific you can make your query, the more likely you will
retrieve relevant information".
*Rests on:* stored items sufficiently unlike each other (DG1, DG2); a cue specific enough.
*Place:* CCN 7.2.3; Rolls "Recall and completion".
*Without the field's words:* an index that answers from a description of part of the item, not from its key.
*For sessions, this needs:* stored items that can be reached from a partial description (a symptom, a phrase, a
co-occurring place), which is neither a pointer nor a search for exact text.

**DG5. Capacity is limited, known in form, and failure past it is not gentle.**
*How:* the number of items that can be recalled is about k·C / (a·ln(1/a)): C the modifiable connections each cell
receives from the others, a the sparseness, k about 0.2 to 0.3. The worked figure: C = 12,000 and a = 0.02 give
about 36,000. For the classic fully connected model the limit is 0.138 items per unit, and the chance of a wrong
bit rises with items per unit. "Exceeding the capacity can lead to a loss of much of the information retrievable
from the network", so "it is necessary to have some form of forgetting in this store"; new items overwrite old.
The limit is one argument the text gives for moving items on to another store. Items that resemble each other lower
the capacity ("correlations between patterns reduce the memory capacity"); the theory assumes random patterns.
*Place:* Rolls "Storage capacity" and the opening of "Pattern separation of CA3 cell populations"; ND 17.2.4.
*Counterexample for any test:* behaviour with "just a few memories ... may not reflect well the operation of the
system when it is heavily loaded".
*For sessions, this needs:* a stated capacity for whatever store answers from partial cues, and a rule for what
leaves it.

**DG6. Keeping apart and completing pull against each other.**
"Pattern separation makes it more likely that the system will treat the retrieval cue like a novel stimulus, and
thus encode a new distinct engram ... instead of completing to the old one. Likewise, if the system is too good at
pattern completion, it will reactivate old memories instead of encoding new" ones. The anatomy is read as tuned to
this trade, with help from outside control "to emphasize either completion or separation depending on whether the
current demands require recall or encoding". *Place:* CCN 7.2.3.
*The two failures named:* a known thing filed as new (a duplicate); a new thing answered with an old one (a wrong
recall, confidently complete).

**DG7. Re-use of the same cells for a repeated fragment links episodes.** A fragment that recurs (the same location)
tends to activate the same cells, "making some link between different episodic memories with a common feature".
*Place:* Rolls, the paragraph on non-associative plasticity.

**DG8. New units for new items.** If new dentate cells matter, their role would be "new sets of random connections";
with their production impaired, only closely similar locations were confused, distant ones not. A hypothesis in the
text. *Place:* Rolls, "Neurogenesis ...".

## For sessions, the pair of questions this field puts

1. When two findings about the same place differ, are they kept apart (DG1 to DG3) or does one overwrite the other?
2. Can a session reach a stored item it does not know the key of (DG4), and what happens when the store answers
   with the wrong one (DG6)?
