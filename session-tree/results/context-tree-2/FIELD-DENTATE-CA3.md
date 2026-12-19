# Field file: the dentate gyrus and CA3, from a full reading (field session A, 2026-12-02)

Written by field session A (Fable, transcript ae25ad29) from its own reading of every text below. The first
refuter's version, written from passages, is kept unchanged as `FIELD-DENTATE-CA3.passages.md`. The numbers DG1 to
DG8 mean the same mechanisms as in that version, so that `REFUTATION.md` still points at the right entries; DG9 to
DG14 are new. Organising principles only. Nothing here is a design: each "for sessions" line is a question for the
designer.

His words for this field: "First stage blows the key into a much larger sparse code so similar keys stop colliding.
Second stage completes a hit from a partial cue. Steal: separate the anti-collision step from the lookup. Hashing is
the first. Attractor completion is an index that can answer from a predicate, not only from a full key."

## 1. The sources, tested against his scope rule

Texts are under `research-tree/build/teaching/context-tree/`.

| short name | text | kind | what it covers of his note | read |
|---|---|---|---|---|
| CCN | O'Reilly and others, *Computational Cognitive Neuroscience* ed. 5, chapter 7, sections 7.2 to 7.2.3 (`hippocampus-ccnbook-ed5`); the web page "Attractor" (`dgca3-ccn-attractor`) | textbook | both stages in outline, the trade between them | in full |
| ND | Gerstner and others, *Neuronal Dynamics*, chapter 17, all four sections (`dgca3-neurondynamics-ch17-s1` to `-s4`) | textbook chapter | recall from a part as a model, with its capacity worked out | in full |
| HOP | Hopfield, "Hopfield network", an encyclopedia article by the model's author (`dgca3-scholarpedia-hopfield`) | encyclopedia | the model in its author's words, a worked example of recall from a clue | in full as fetched; the helper cut the last section, "Dense Associative Memory or Modern Hopfield Network", which is **not read** |
| R13 | Rolls 2013, "The mechanisms for pattern completion and pattern separation in the hippocampus" (`dgca3-rolls2013`; the whole text again, with the three sections the helper had cut, in `dgca3-rolls2013-full`, **added**) | review by the theory's author | both stages in the real circuit, with numbers; the way back to the cortex | in full |
| RB | Rolls, *Brain Computations and Connectivity*, 2nd edition 2023, open access, Appendix B: B.3 "Autoassociation or attractor memory", B.4 "Competitive networks" 4.1 to 4.5, B.19 "Forgetting" (`dgca3-rolls-textbook-2023`, **added**) | textbook, by the theory's author | each stage as a mechanism with its list of properties and limits; why such a store must forget | B.3 in full; B.4.1 to B.4.5 in full (B.4.6 to B.4.9, on maps, invariance and algorithm details, not read); B.19 to its last half page |
| KB | Kumaran, Hassabis, McClelland 2016, the boxes cut from the first fetch (`hippocampus-kumaran2016`, read from the PDF) | review by the two-store theory's authors | the sub-regions' jobs; the separation and completion curve | boxes 1 to 9; box 10 and the glossary are read after this file is written |
| H07 | Lecture note 07 "Hash Tables" of the same university database course as the rest of the database material (`dgca3-cmu15445-f26-notes-07-hashtables`, **added**) | course notes | the database side of "hashing is the first" | in full |

**Where the first set fell short, and what was done.** (1) It had no teaching text on the first stage as a
mechanism: the review gives it a few paragraphs. Added: the textbook appendix by the same author on competitive
networks, and on what an associative store needs done to its inputs. (2) His note says "hashing"; the database
material on this PC has no text on hash tables (`FIELD-DATABASE.md` section 9 says so). Added: the course's own
note. (3) The helper had cut from the review the sections on how a recalled item gets back to the cortex. His word
"index" turns on that, so the whole review was re-extracted from the saved file and read. (4) The capacity texts
said a store past its limit fails; none said what makes room. Added: the textbook section on forgetting.

**Not had, or not read.** The textbook's own chapter on the hippocampus (chapter 9, about 140 pages): too long for
this session's limit; the appendix and the review by the same author were read in its place. The paper that
analyses the trade between separating and completing (cited at CCN 7.2.3): not fetched. The paper that states the
hippocampus as an index into the cortex (2007): no open copy in the archive searched; its idea is in CCN 7.2.1, KB
box 2 and R13's section on backprojections. The last section of HOP (above). These are leads for the designer.

## 2. Mechanisms

**DG1. Sparse codes collide rarely, by arithmetic.**
*Function:* store a new item at once without disturbing the stored ones.
*How:* if a unit is active in 1 % of items, two random items share a given unit with probability 0.01 %; at 25 %
(typical of cortex) it is 6.25 % (CCN 7.2.2). For two random patterns of equal sparseness "the average proportion of
neurons in either pattern that is active in the other is equal to the sparsity" (KB box 4). The dentate is put at
0.5 to 1 % active, CA3 at about 2.5 % (KB box 4). Sparseness comes from strong inhibition, so a unit fires only on a
conjunction of several inputs.
*Rests on:* many units, a high threshold.
*Cannot:* represent what two items have in common (`FIELD-HIPPOCAMPUS-CORTEX.md` HC1). And sparseness is a point
on a scale with a cost at each end: one unit per item "minimize[s] interference" and is "inefficient in terms of
representational capacity"; dense codes are the reverse and "relatively difficult to decode" (KB box 4).
*Place:* CCN 7.2.2; KB box 4.

**DG2. A few strong, random connections give each stored item a fresh pattern of its own.**
*How:* each CA3 cell receives about 46 connections from dentate cells, strong enough to set its firing; this "has a
randomizing effect on the representations set up in CA3, so that they are as different as possible from each
other"; the best number is "in the order of 35-50" (R13, "Pattern separation and the sparse connectivity ..."). "It
is because the representations in CA3 are unstructured, or random, in this way that large numbers of memories can
be stored" (same place).
*Rests on:* randomness of the wiring; the strong path being used when storing.
*Standing of "much larger":* the texts do not agree, and none says "much". About a million dentate cells against
some 200 thousand input cells (KB box 4); "approximately three times as many" (RB B.4.4.5); and the review warns
that it "may not represent expansion of numbers relative to the number of entorhinal cortex cells", the
decorrelation coming from many cells with competition and strong inhibition (R13, "Pattern separation and the large
number ..."). After the dentate the code *shrinks*: a million dentate cells feed 300 thousand CA3 cells, and CA3 has
"the smallest number of neurons at any stage of the processing" (R13, "Backprojections ..."). So the texts' picture
is a modest widening into a very sparse code, then a narrowing into the store.

**DG3. Two input paths, one for storing and one for recalling.**
*How:* the strong sparse path through the dentate forces a new, separated pattern during storing; the theory
"predicted that the mossy fibres may be necessary for new learning in the hippocampus, but may not be necessary for
the recall of existing memories", and damage studies agree (R13, the same section and "Mossy fiber inputs to CA3 and
learning"). The weak direct path from the cortex, about 3,600 connections a cell, which learn, starts recall: "the
retrieval cue need not be very strong", because the store's own connections "then take over"; alone this path "is
unable to direct efficient information storage" (R13, "Perforant path inputs ..."). The direct path is strengthened
at storing, "allowing the ERC input to directly activate the pattern in CA3 during retrieval without requiring DG
involvement" (KB box 2).
*Why two paths (the textbook's reason):* "there must be a mechanism for ensuring that during learning" the cells
fire as the outside input dictates and are "not ... influenced much by activity in the recurrent collateral
connections, otherwise the new external pattern ... will not be stored in the network, but instead something will be
stored that is influenced by the previously stored memories" (RB B.3.1.1). The other way round, every recall is
also a small act of storing: at recall the same activity is present that causes strengthening, so "one might expect
another round of synaptic strengthening to occur" (RB B.19).
*Rests on:* a signal that says whether the present moment is for storing or for recalling (a chemical signal that
turns the store's own connections down during learning, R13; a rhythm that alternates the two, CCN 7.3.4); and a
recall path that was taught, at storing, which stored pattern each raw input belongs to.
*Without the field's words:* the step that gives an item its own separate code runs once, when the item is filed.
A lookup does not run that step again; it goes by a second path, learned at filing, that leads from the raw
features of a cue to the code. And while filing, the store must not be allowed to answer, or the new item is
stored bent toward old ones.
*For sessions, this needs:* a filing path and a finding path that are different, with something that says which
of the two an act is.

**DG4. Completion: any sufficient part recalls the whole.**
*Function:* recall by content.
*How:* storing an item strengthens the connections among its own active cells; "a pattern can be recalled or
recognized because of associations formed between its parts" (RB B.3.1). Later a part of it, applied as a cue,
pulls in the rest over a few passes round the loop. The store is "content addressable ... in contrast to a
conventional computer, in which the address of what is to be accessed must be supplied" (RB B.3). Recall is
symmetric: "the whole of the memory can be retrieved and completed from any part", the object from the place or
the place from the object, where a one-way association gives only one direction (R13, "Systems-level functions";
"Recall and completion"). What comes back is the nearest stored item: "the memory recalled in response to a
fragment is that stored in the memory that is closest in pattern similarity (as measured by the dot product, or
correlation)" (RB B.3.3.1). The textbook's own framing: recall is a search for the stored item nearest the cue,
and the network replaces "the explicit algorithmic search for the nearest prototype" through a list by its own
dynamics (ND 17.1.1).
*A worked example by the model's author:* 250 stored items, each a choice of one value in 20 for each of 50
properties; a clue giving 7 of the 50, one of them wrong, recalled the item and corrected the wrong value. In a
more lifelike variant, 232 of 250 items were recalled exactly from clues holding 20 % of an item (HOP,
"Associative memory").
*What helps:* more of the item in the cue, the context included: "keep trying to recall as many fragments of the
original memory situation, including the context, as possible" (RB B.3.3.8); "the more specific you can make your
query, the more likely you will retrieve relevant information" (CCN 7.2.3). A cue with parts missing completes more
easily than a cue with parts wrong (KB box 3).
*Rests on:* stored items unlike each other (DG1, DG2, DG9); a cue specific enough; a load below capacity (DG5).
*Cannot:*
- *say "nothing here".* The dynamics end on a stored state: "the only possible asymptotic result is a state on an
  attractor" (HOP). An ambiguous input falls into "one of the two previously learned" states, "not a mixture" (R13,
  "CA3 and pattern completion"). Recall ends on "the full correct memory trace (or not!)", or hangs short of any
  (CCN, "Attractor"). Nothing in the completing store reports how far the answer was from the cue. Whether an input
  is new is decided elsewhere and earlier (DG6).
- *return more than one item.* It gives the one nearest item, not all items that match. Several at once appear only
  when competition between items is deliberately weak, and then total activity needs its own limit (ND 17.3.2); or
  when the store's output is fed back in as the next cue, which chains related items (KB box 6).
- *answer by any measure of likeness other than the one built in at storing* (overlap of the same code).
- *keep similar items apart by itself.* Stored unseparated, a family of similar items becomes its average: the
  network "responds best to the original (prototype) input vector, with which it has never been presented" (RB
  B.3.3.4). Trained on A, on B and on A-with-B, "completion from either A or B to A + B tends to occur" (RB
  B.3.3.9). Between the stored states there may be further stable states that are "mixtures of several patterns"
  (ND figure 17.9).
- *keep order.* "Using a single attractor network to store sequences does ... not turn out to be very efficient"
  (RB B.3.3.10); see DG13.
*Place:* RB B.3.1 to B.3.3; R13; ND 17.1, 17.2.3; HOP; CCN 7.2.3.
*Without the field's words:* a store that answers from a description of part of an item with the single stored
item most like it, and gives no sign when the likeness is poor.
*For sessions, this needs:* stored items that can be reached from a partial description (a symptom, a phrase, a
place that occurred with it); and, from outside the mechanism, a measure of how good the match was.

**DG5. Capacity is limited, set by connections and not by size, and going past it loses nearly everything.**
*How:* the number of items that can be recalled is about k·C / (a·ln(1/a)): C the changeable connections each cell
receives from the others, a the sparseness, k about 0.2 to 0.3; C = 12,000 and a = 0.02 give about 36,000 (R13,
"Storage capacity"; RB B.3.3.7). "The number of neurons ... is not a parameter that influences the number of
different memories that can be stored" (RB B.3.3.7): more cells with the same connections each store no more. For
the classic model with every cell connected to every other and half of them active, the limit is 0.138 items per
cell, and the chance of a wrong cell rises with the ratio of items to cells; at 0.105 a network of 10,000 cells
holds about 1,000 items with about 10 cells wrong in each (ND 17.2.4).
*Past the limit:* "if this is exceeded, most of the memories in the network become unretrievable" (RB B.19);
"exceeding the capacity can lead to a loss of much of the information retrievable from the network" (R13). One item
too many does not cost one item.
*What lowers the limit:* items that resemble each other ("correlations between patterns reduce the memory
capacity", R13; the theory assumes random patterns, ND 17.2.2); and unevenness. When some pairs of cells were
joined by several connections, the load at which the store failed fell from above 1.2 to about 0.4 in the
simulation, because a few "irregular deep and broad areas ... attract patterns that are some distance away" (RB
B.3.4.4): a few entries much stronger than the rest capture cues that belong to others. At low load the same
unevenness did no harm.
*So it must forget, and the texts give the ways:* steady decay of every connection, old items fading under new
ones, at the price of a capacity about 0.37 of what it would be; a ceiling on each connection's strength; new
items written over old on randomly chosen cells (RB B.19; R13). How long an item lasts then "may well depend on the
acquisition rate of new episodic memories": "days, weeks, or months", and in an unchanging setting nothing is lost
(R13, "Storage capacity"). The limit is "one of the arguments" for passing items on to another store (R13).
*Forgetting by use (the textbook's proposal, not an established fact):* if everything decays slowly and each recall
restores what it recalls to full strength, then "memories being used" stay and unused ones go, which keeps the
store under its capacity "and at the same time ... minimiz[es] interference"; the example is a hotel room number,
kept while it is used and gone soon after (RB B.19). A second proposal: states so deep that they are "recalled
whatever the retrieval cue" can be found by running the store on noise and weakened (RB B.19).
*Counterexample for any test:* "effects found when the storage and retrieval of just a few memories are tested may
not reflect well the operation of the system when it is heavily loaded" (R13, said twice).
*For sessions, this needs:* a stated capacity for whatever store answers from partial cues; a rule for what leaves
it; and a watch on entries that answer too many different questions.

**DG6. Keeping apart and completing pull against each other.**
"Pattern separation makes it more likely that the system will treat the retrieval cue like a novel stimulus, and
thus encode a new distinct engram ... instead of completing to the old one. Likewise, if the system is too good at
pattern completion, it will reactivate old memories instead of encoding new" ones (CCN 7.2.3). The store's response
is a curve, not a rule: "moderate and high overlap results in pattern completion toward the stored memory, but less
overlap results in the creation of a new memory", and where the turn lies "may be shaped by neuromodulatory
factors" and differs between parts of the structure (KB box 3). Separation "is a matter of degree" (KB box 7).
*The two failures named:* a known thing filed as new (a duplicate); a new thing answered with an old one (a wrong
recall, complete and confident).
*Not settled:* how the turn is set for a given moment; the textbook points to control from outside the store "to
emphasize either completion or separation depending on whether the current demands require recall or encoding".

**DG7. Re-use of the same cells for a repeated fragment links episodes.** A fragment that recurs (the same
location) tends to activate the same cells, which gives "economy of use" and makes "some link between different
episodic memories with a common feature" (R13, the paragraph on non-associative plasticity).

**DG8. New units for new items.** New input patterns "are thought to activate a small set of previously
uncommitted" dentate cells, perhaps young ones (KB box 2). With the making of new cells impaired, only closely
similar places were confused, distant ones not (R13, "Neurogenesis ..."). A hypothesis in both texts.

**DG9. The first stage is a competitive network: it pulls moderately similar inputs apart and makes very similar
inputs the same.**
*Function:* prepare inputs so that an associative store can hold many of them.
*How:* output cells compete; the most strongly driven win and learn their input; each cell's total input strength
is held constant so that the same few do not always win (RB B.4.2). The result is two effects at once.
"Similar, that is correlated, input vectors activate the same output neuron" (B.4.1): *categorisation*. Inputs
that belong to different clusters go to different cells: *orthogonalisation*. In the textbook's small simulation,
pairs of inputs more alike than about 0.8 came out more alike, near 1.0; pairs less alike than about 0.7 came out
much less alike (B.4.3.3, figure B.17). The stage also removes repetition and makes the code sparser without
losing information (B.4.3.2, B.4.3.4), and it can give A, B and A-with-B three separate codes, which lets the store
behind it "recall A+B separately from A and B" (B.4.3.6): the answer to DG4's mixing.
*Rests on:* competition across the whole population; the normalising of each cell's inputs; learning.
*Cannot, or at a price:* no more categories than output cells when one cell wins (B.4.3.5). It follows its
inputs: "if the input statistics keep varying, then the competitive network will keep following", so that codes
drift; the remedies named are a learning period that ends, learning "only if it does not already have categorizers
for a pattern", and sparse wiring (B.4.3.7). Frequent inputs take more of the cells (B.4.3.8). And what an input is
*followed by* can pull two inputs' codes together or push them apart (B.4.5): likeness is partly taught.
*Without the field's words:* a learned step that gives inputs short separate codes, treats near-repeats as the
same thing and different things as unrelated, and whose idea of "the same" moves with what it is shown.
*For sessions, this needs:* a decision on what counts as the same finding (to be merged) and what as a different
one (to be kept apart), and the knowledge that a learned separator's codes change unless frozen.

**DG10. A database's hash table, for comparison (H07; the database side of his fourth sentence).**
*What it is:* an array of slots; a function turns a key into a slot number; a scheme says what to do when two keys
get the same slot (look in the next slots; push the richer one on; several functions; a chain per slot). "The same
key should always generate the same hash output."
*What it depends on that the dentate does not have:*
1. *The whole, exact key at lookup.* The function is applied to the key at insert and again at lookup; a part of
   the key, or a similar key, gives an unrelated slot. That is the property the note calls "no sequential access
   with respect to other keys".
2. *The key itself stored beside the value,* "so that we can check if an entry is the desired one". The code only
   narrows the search; an exact comparison decides. A collision costs time and never a wrong answer.
3. *A fixed function.* It does not learn and does not treat any two unequal keys as more alike than any other two.
*What it has that is like the field:* spreading items so that they meet rarely; a table kept about twice as large
as its contents for that reason; growth without a full rebuild by splitting one bucket at a time (extendible and
linear hashing); deletion by a marker left in place, because removing an entry can hide others; and a filter per
bucket that says "not here" with certainty and "maybe here" with a known rate of false alarms.
*So, set against DG2, DG3 and DG9:* in a hash table the anti-collision step and the lookup are one and the same
function. In the field the separating step is learned, sensitive to likeness, run once at storing, and not run at
lookup at all.

**DG11. A hit is only useful through a stable way back from the store's code to the full content.**
*How:* the store holds a compact code, not the content. A stage after it recodes the completed pattern, and a
chain of one-way associations, formed at storing, leads back stage by stage to the areas that held the content, so
that "retrieval involves reinstating the activity that was present in different cortical areas" (R13,
"Backprojections ..."). The theory puts a number on the way back: each receiving cell needs about as many return
connections as a store cell has from its fellows, which "could not possibly" be done in one step; it needs several
stages that widen gradually (same section). The links nearest the store "should not change rapidly ... otherwise
reinstatement in the neocortex of memories stored in the hippocampus would be difficult" (KB box 2). Whether the
store's entries are brought up to date when the content they lead to changes is an open question of the theory
(`FIELD-HIPPOCAMPUS-CORTEX.md` HC15).
*Without the field's words:* a recalled entry is a short random token. What makes it worth having is a mapping,
made when the item was filed and kept steady since, from that token to where the full item lies.
*For sessions, this needs:* for every entry of a store that answers from partial cues, a pointer to the full
content that stays valid while the content is edited, and someone whose job that is.

**DG12. One store for everything against many local stores.** CA3 works as "a single network", so that anything can
be associated with anything, across kinds of content; its capacity is one figure for the whole, "at a premium". The
cortex instead has "many separate attractor networks", each local and each with its own capacity (RB B.3.4.5; R13,
"Arbitrary associations"). The single store buys association across everything and pays with one shared limit.

**DG13. Order needs its own code.** Storing sequences in the same connections "does not work very well"; the
field's answer is to associate each item with a separate signal of when it occurred, and to tell recency by a
trace that fades (RB B.3.3.10; R13, "Temporal order encoding"). The review leaves the site of this unsettled.

**DG14. How sure the whole picture is.** Separation in the dentate "is close to established fact" on the damage and
recording evidence (CCN 7.2). That CA3 is an attractor store is a theory with support from targeted damage and
recordings (R13, "Tests ..."). At the level of the textbook on such networks: "Do such assemblies exist? The short
answer is: We don't know", and whether the sustained activity seen in cortex "has a relation to attractor dynamics"
is "unclear" (ND 17.1.2, 17.4). The capacity formulas are mathematics about a model. Lifelike versions "require
some parameter tuning" (ND 17.3.2).

## 3. His note, point by point

**"First stage blows the key into a much larger sparse code so similar keys stop colliding."**
*For:* DG1, DG2, DG9. Damage to the dentate impairs telling places apart "especially when the places are close
together" (R13, "Dentate granule cells").
*Against:* "much larger" is not what the texts say (DG2: three- to five-fold or no real expansion, then a
narrowing). The separating is done by sparseness, competition and random strong wiring. And "similar keys stop
colliding" holds for moderately similar inputs only: very similar ones are made the same, on purpose, so that a
repeat finds its old entry (DG9, DG6, DG7).
*Not said:* how alike two inputs may be and still be kept apart in the real circuit; the 0.7 and 0.8 are from one
small simulation.

**"Second stage completes a hit from a partial cue."**
*For:* DG4, with evidence: completion from an incomplete cue needs CA3's changeable connections even where plain
recall does not (R13, "Recall and completion").
*Against, as limits:* a hard capacity with collapse beyond it (DG5); one answer, the nearest, with no sign of a
poor match and no "nothing here" (DG4); averages and mixtures unless the inputs were separated first (DG4, DG9).
*Not said:* how large a cue is needed at a given load in the real system.

**"Steal: separate the anti-collision step from the lookup."**
*For:* it is the theory's own prediction, with support, and the textbook gives the reason (DG3).
*What comes with it:* a signal for "storing now" against "recalling now"; a recall path taught at storing, which
has a smaller capacity of its own than the store (3,600 connections against 12,000; R13, "The direct perforant
path ...") and only has to bring the cue near enough; and the rule that the store must not answer while it is being
written.
*Not said:* how an input that is half familiar is sent to one path or the other, beyond DG6's curve.

**"Hashing is the first."**
*For:* both spread items out so that they interfere less, and both act on the way in.
*Against (DG10):* a hash needs the whole exact key again at lookup, the field's first stage is not used at lookup;
a hash keeps the key and checks it, so a collision is never a wrong answer, while the field's store has nothing to
check against; a hash is fixed and blind to likeness, the first stage is learned and merges near-repeats. The
reading of the first stage that the texts support is a learned quantiser, not a hash.
*Not said in my texts:* anything on hashes that are built to keep likeness; that reading belongs to the mushroom
body field.

**"Attractor completion is an index that can answer from a predicate, not only from a full key."**
*For:* recall from any sufficient part, in any direction, without an address; the textbooks draw the same contrast
with a computer's memory (DG4).
*Against, as the word "predicate" is used for a database:* it answers one kind of question, "which stored item is
most like this fragment", by one built-in measure. It returns one item, not the set that satisfies a condition. It
has no order and no ranges. Its answer can be a neighbour, an average or a mixture, and it does not say so. And it
is not an index in the sense of entries that point at rows: it holds codes, and the way from a code to the content
is a second mechanism with its own upkeep (DG11).
*Not said:* how one item is corrected or removed, other than by fading (DG5).

## 4. The questions this field puts to a design for sessions

1. When two findings about the same place differ, are they kept apart or does one overwrite the other (DG1 to DG3,
   DG9)? And when a finding is a repeat, is it recognised as one (DG6, DG7)?
2. Can a session reach a stored item whose key it does not know (DG4)? What happens when the store answers with the
   wrong one, and can anything say "nothing here" (DG4, DG6)?
3. What is the store's capacity, what makes room in it, and is any entry so strong that it answers questions that
   are not its own (DG5)?
4. Is the path that files an item different from the path that finds it, and what tells the two acts apart (DG3)?
5. After a hit, how does the session get from the entry to the full content, and who keeps that link true (DG11)?

## 5. What the full reading changes in the earlier version

- DG2: the earlier caution on "much larger" stands and is sharper: the texts give three different sizes, and the
  code narrows again into the store.
- DG4: completion is nearest-item recall; its list of what it cannot do is new (no "nothing here", one answer, one
  measure, averages and mixtures).
- DG5: capacity does not grow with the number of cells; collapse past the limit is stated outright; the ways of
  forgetting, and what unevenness does, are new.
- New: the first stage as a mechanism with both of its effects (DG9); the database's hash table set beside it
  (DG10); the way back to the content (DG11); one store against many (DG12); order (DG13); the standing of the
  whole (DG14).

## 6. What I am not sure of

- The first stage's two-sided behaviour is documented from a textbook simulation and a theoretical curve, not from
  measurements of the real circuit that I read.
- The capacity figures are for random, unrelated items. Findings about software are neither, and the texts say
  related items lower the capacity without saying by how much for any real case.
- "No 'nothing here'" is my reading of how the model's dynamics end, supported by the passages quoted; no text
  states it as a limit in those words.
- Three texts in this field are by one author and present his theory; the review notes a rival account (recall by
  the direct path alone) and argues against it.
- Not read: the textbook's hippocampus chapter, the trade-off paper, the cut section of HOP, B.4.6 to B.4.9.
