# Field file: the mushroom body of the fly's olfactory system, from the full reading (field session B, 2026-12-02)

Written by field session B (transcript 0868b365, Fable, kind analyse) from a reading of every text in full. The first
refuter's version, written from passages, is kept as `FIELD-MUSHROOM-BODY.passages.md`. This file neither defends nor
repairs the design and proposes no replacement. Worked by `METHOD.md`. Biology is kept to organising principles; the
laboratory methods sections of the papers were cut by the fetch helper and were not read.

## 1. What was read, and the scope test

Texts are under `research-tree/build/teaching/context-tree/<directory>/`. "Whole" means every line of the text file
named; figures were not seen (only their captions).

| short name | directory | what it is | read |
|---|---|---|---|
| PML | `mushroombody-parnas2024` | Parnas, Manoim, Lin 2024, "Sensory encoding and memory in the mushroom body": review | whole |
| LIN | `mushroombody-lin2014` | Lin and others 2014, "Sparse, decorrelated odor coding in the mushroom body enhances learned odor discrimination": paper (the inhibitory neuron) | Summary to Discussion whole |
| LK | `mushroombody-litwinkumar2017` | Litwin-Kumar and others 2017, "Optimal degrees of synaptic connectivity": paper (theory of how many inputs a cell takes) | Summary to Discussion whole; **not read:** the methods section with the derivations |
| D18 | `mushroombody-dasgupta2018` | Dasgupta, Sheehan, Stevens, Navlakha 2018, "A neural data structure for novelty detection": paper | main text whole; not its supplement |
| D17 | `mushroombody-dasgupta2017-hashing` (new) | Dasgupta, Stevens, Navlakha 2017, "A neural algorithm for a fundamental computing problem": **the paper his note turns on**, which a bot check had stopped; an open copy was on the first author's university page | main text whole (four pages); **not had:** its supplement, which holds the proof that the tags keep neighbourhoods |
| CFW | `mushroombody-cognigni2018` (new) | Cognigni, Felsenberg, Waddell 2018, "Do the right thing: neural network mechanisms of memory formation, expression and update in Drosophila": review (the output stage) | whole |
| CMU-M | `mushroombody-cmu15883-marr` (new) | Touretzky, lecture 3.3 of a university course on computational models of neural systems: Marr's theory of a simple memory (expansion into "codons", inhibition that holds the size of the active set, his capacity constraints) | whole (slide text) |
| CMU-A | `mushroombody-cmu15883-cerebellum-albus` (new) | the same course, lecture 2.2: the Marr-Albus model of the cerebellum (the same expand-then-read-out design in another animal) | whole (slide text) |
| AI | `mushroombody-andoni-indyk2008-lsh` (new) | Andoni and Indyk 2008, "Near-optimal hashing algorithms for approximate nearest neighbor in high dimensions": tutorial article on locality-sensitive hashing by the people who built the method | whole |

**Read in a second pass (2026-12-02, after the token limit was raised), both in full; what they add is entry M9:**
`mushroombody-mmds-ch3-lsh`, short name SLD: it is the textbook authors' own lecture slides for the chapter on
finding similar items (59 slides: features, signatures that keep likeness, bands and buckets), not the chapter in
prose; and `mushroombody-sharma2018-densefly`, short name SN: Sharma and Navlakha 2018, "Improving similarity search
with high-dimensional locality-sensitive hashing", the follow-up to D17 by its last author (main text whole; not its
supplement). The paragraph below describes the two as they stood before that pass.

**Fetched and not read:** `mushroombody-mmds-ch3-lsh` (the file for chapter 3, "Finding similar items", of a
university textbook on mining large data sets; 5.5 MB, of which only 23 KB is a text layer, so it is slides or
mostly pictures). It was meant to be the textbook text on locality-sensitive hashing; my token limit did not allow
opening it. Also fetched and not read: `mushroombody-sharma2018-densefly` (Sharma and Navlakha 2018, a follow-up to
D17 by its last author on building lookup tables from such tags; a single paper). **Not had:** Modi, Shuai, Turner 2020 (sign-in, as in the first round), the supplement of D17, and the
two papers the first round dropped for size.

**Scope test (rule 8 and rule 1).** His note needs: the circuit (fifty channels onto two thousand cells, sparsely
and at random); the one inhibitory neuron; what locality-sensitive hashing is in computer science; "global, not per
bucket"; and "posting lists with a fixed sparsity budget, enforced by competition, retuned". Teaching texts in the
rule's sense: CMU-M and CMU-A (course lectures on the theory this circuit is an instance of) and, for the hashing
side, AI (a tutorial by the method's authors, which the rule ranks below a course or a chapter). **Where the scope
is still short:** (a) no course or textbook text on the fly circuit itself was found; a search returned reviews only.
The circuit and its output stage rest on two reviews (PML, CFW) and on papers. (b) For locality-sensitive hashing
the textbook chapter was fetched and not read; AI covers the definition, the algorithm and its limits. (c) "Posting
lists" are a term of text retrieval; no text on them was read here, and where I use the term I use it as his note
does.

## 2. Mechanisms

**M1. The circuit: normalise, fan out at random, let few fire, read out with few cells, learn only at the read-out.**
About 50 input channels; about 2,000 cells in the wide layer; each takes about 7 of the 50 and needs several of them
active at once to fire; 34 output cells in separate compartments; learning changes the connections from the wide
layer to the output cells (PML, "Olfactory memory ..." and "Pattern separation ..."; D18, opening; LK, Results). Two
things the short accounts leave out: (i) **a normalising step comes first**: the fifty channels are rescaled so that
their mean activity is "close to the same ... for all odors and all odor concentrations", a step the hashing paper
counts as step one of three and calls important "so that the fly does not mix up odor intensity with odor type"
(D17). (ii) **The wiring is "mostly random", not random**: some channels are over- or under-represented and
channels for food smells tend to meet on the same cells, which makes the likenesses that matter to the animal count
for more (PML, "Pattern separation ...").

**M2. Why widen, and what bounds the gain.** More cells than inputs let patterns that a line cannot part be parted
by a plane, and let each stimulus use few cells (PML). The course text gives the reason in the read-out's terms:
without the wide layer the memory "would have a much lower ... capacity due to pattern interference", and "subsets
of an input pattern should not produce the same results as a superset": "cup in hand, hand near mouth, mouth open"
against "cup in hand, mouth open" (CMU-A, "Input processing"). The theory paper measures the gain as the number of
independent directions the wide layer's activity spans and finds it bounded by likeness between cells: it stops
growing once there are 10 to 50 times as many cells as inputs (the fly has 40), and for a fixed total of connections
it is largest when each cell takes few inputs: 4 to 8 for the fly's numbers, 7 observed. "Sparse connectivity is
sometimes superior to dense connectivity" (LK, Summary; "Dimension of mixed-layer inputs and responses"; "Optimal
connectivity ... under resource constraints"). *Rests on:* inputs that are independent and normalised; input wiring
that is not trained by a teaching signal. *Cannot:* "When input synapses are subject to supervised plasticity ...
dense wiring becomes advantageous"; and a task where only all inputs together carry the answer needs many inputs per
cell (LK, Summary; Discussion, "Neural representations for associative learning").
*Without the field's words:* many index entries, each a random conjunction of a few features; more entries help
only until they repeat each other.

**M3. One feedback loop holds down how many cells fire, in proportion to how hard the layer is driven.** All cells
of the wide layer excite one inhibitory neuron, and it inhibits all of them. Blocking one class of cells changes
little; blocking all is needed to lift the inhibition: "feedback is in all likelihood all-to-all". Blocking the loop
makes responses broader, less sparse and more alike between smells, and flies then cannot learn to tell two similar
smells apart, while they still tell dissimilar ones apart (LIN, Results). The effect is larger for smells that drive
many inputs than for one that drives few: the feedback "is driven by overall ... activity" and "scales with input
to stabilize sparseness" (LIN, Results and Discussion). *Why feedback and not a threshold alone:* with thresholds
only, sparse firing "lies in a narrow, unstable band between silence and indiscriminate firing"; "the fragility of
sparse coding requires the error-canceling logic of feedback" (LIN, Discussion). The older theory says the same:
inhibition "is used to keep the number of active cells constant", fed by a count of the inputs and a count of the
outputs (CMU-M, "Inhibition to control pattern size"; CMU-A, "Golgi cells").
*What it is not:* (i) **Not a hard cap.** The hashing papers model it as "only the top 5 %" (D17; D18). The
biological texts describe a graded brake: 5 to 10 % of cells answer reliably and up to 20 % unreliably; sparseness
differs between smells even with the loop intact; a partial weakening of the loop changed little, because "negative
feedback systems ... may be especially robust to partial perturbations", and a modest loosening can even improve
learning (PML, "Pattern separation ..."; LIN, "Partial effect ..." and Discussion). (ii) **Not only global.** The
neuron does not conduct far along its own length, so inhibition "is localized even though [it] innervates the entire"
structure, and a cell inhibits itself more than it inhibits another; cells also inhibit their neighbours directly
(PML, "Local inhibition"; "Stimulus-specific neuromodulation"). (iii) **Not the only source of sparseness.** Each
cell has its own high threshold and needs several inputs at once (PML, "Development and homeostasis ..."). (iv) In
the theory, one global inhibitory cell is enough to keep the active share steady when inputs vary in strength, but
making cells less alike needs finely set weights or many inhibitory cells, and gains little when cells take few
inputs (LK, "Heterogeneous synaptic weights"). (v) The older theory needs two kinds of threshold at once and gives
"no procedure" for setting them; and the active share "must not be too low, because inhibition depends on an
accurate sampling of the activity level" (CMU-M, "N7" and "Dual thresholds").
*Without the field's words:* for each key, the entries compete on strength of match and a fed-back brake keeps the
share that win near a set point, whatever the key's own strength; each entry also has a floor of its own.

**M4. Sparse, but not as sparse as possible.** One cell per stimulus could name only as many stimuli as there are
cells and would fail whenever that cell failed. And "in order to recognize different encounters with one odor as the
same odor, the flies must generalize": "overlap ... is helpful rather than harmful". Below about a tenth active,
responses vary more from trial to trial. "Sparse - but not extremely sparse - ... coding may strike a balance
between discrimination and generalization/robustness" (PML, "Pattern separation ..."). The course text makes overlap
the working principle of a second theory: similar inputs share entries so that what was learned for one carries to
its neighbours (CMU-A, "Albus' theory"; "Similar patterns share representations").
*Counterexample:* lowering the share that may fire buys separation and loses recognition of the same thing met
slightly changed.

**M5. Like inputs get like codes: the reading as similarity-preserving hashing.** The paper's claim: the circuit is
"a hash function, whose input is an odor and whose output is a tag", and the tags are locality-sensitive, "the more
similar a pair of odors ..., the more similar their assigned tags". It names three departures from the usual
method: the projection is sparse and binary where the usual one is dense; it *raises* the number of dimensions where
the usual one lowers it; and it then keeps only the strongest few by winner-take-all (D17). The biology agrees on
the fact: smells with more similar input patterns have more similar wide-layer patterns, the same across animals
(PML). *What the paper tested:* tags were computed for sets of vectors and neighbours were ranked by the distance
between tags; that is, the tag as a short stand-in that keeps likeness. *What it did not build:* a lookup table. It
used one table where the usual method uses many, says grouping similar tags (probing several) "may be easier ...
because tags are sparse", and that "all of these extensions will need to be ported to the fly algorithm" (D17, last
paragraphs). *What locality-sensitive hashing is in its own field:* a family of functions under which near items
collide with a probability above that of far items; the gap is widened by joining several functions into one bucket
key and repeating over several tables; a query fetches the buckets it falls in **and then computes the true distance
to each item found**, so that wrong candidates are dropped; cost and memory grow as a power of the number of items
that depends on how much nearer "near" is than "far" (AI, 2.3 and 2.4). *Rests on:* a distance on the inputs that
means what one cares about; normalised inputs (M1). *Cannot:* give exact answers (it is built for "close enough");
and the likeness kept is the one the wiring favours (M1), which here was set by evolution, not by use.
*Without the field's words:* a key is turned into a small set of entries out of many, such that keys alike in their
features share entries in proportion to their likeness.

**M6. What stands behind an entry: a few weights towards actions, not a list of items.** Each of the 34 output cells
stands for a tendency (approach, avoid, "this is new"); learning weakens the connections from the cells a stimulus
activated onto the output for the *wrong* action, in the one compartment whose teaching signal fired (PML,
"Olfactory memory ..."; CFW, "Mushroom body cell types ..."). The same sparse code is thus read by a handful of
independent read-outs. The circuit answers "what to do about this" and "how new is this"; it cannot give back which
earlier stimulus an input resembles, and the theory of its cousin calls that structure "strictly 'table lookup'",
with completion of a pattern from a part "not desirable" there (CMU-A, "Marr's 3 system-level theories").
*Limits of the write:* it must touch only the entries active at that moment; the coincidence detector that ensures
this "is not perfect", and extra inhibition between cells exists to keep the write from spreading (PML,
"Stimulus-specific neuromodulation"). *Limits of the store:* it fills up. The lecture shows "false positives due to
memory saturation"; in a simulation one output cell with 200,000 inputs learned 60 to 70 patterns at a 1 % rate of
false alarms; Marr's rule is that the number of stored events times the active shares of the two layers stay below
one, so that most connections are still unmodified (CMU-A; CMU-M, "Constraint on modifiable synapses").
*The read is gated and the store is revised:* whether a stored tendency is expressed depends on the animal's state
(a food memory when hungry) through inhibition between output cells; a memory that proves wrong is countered by new
learning in the opposite compartment, not erased; a memory met again becomes changeable for a while; and keeping a
memory needs activity that goes on after the event (CFW).
*Without the field's words:* each entry carries one small number per kind of answer; a write lowers those numbers
for the entries a key set; reading adds them up over the key's entries.

**M7. The same code as a filter for "have I met this", graded by likeness and by time.** One output cell reads 350
of the wide-layer cells; a stimulus activates about 20; each exposure weakens those connections sharply and lets
the others recover slowly, so the cell's response to a stimulus falls with familiarity, falls partly for a similar
stimulus, and returns with time (D18; in the animal, after about an hour, CFW). The paper calls it a variant of a
Bloom filter with three additions (a graded answer, sensitivity to likeness, sensitivity to time) and notes of
filters in general that they give false positives and that "unless old data are forgotten, the ... filter would
eventually fill up". *Cannot:* tell "similar and long ago" from "dissimilar and recent" (D18, Discussion, ii).

**M8. How the share that fires is set and kept.** (i) In development each wide-layer cell sets its own number of
inputs; that number stays constant when the numbers of cells are changed. (ii) Homeostasis: after four days of
forced extra inhibition the layer's activity recovers, by less inhibition and more excitation. (iii) Equalising:
cells with more inputs have weaker ones, which evens out how often each cell responds; a cell that answers to
everything or to nothing is useless for telling things apart. (iv) Limits: no compensation for complete loss of
inhibition, and more inputs per cell still means more activity and worse discrimination (PML, "Development and
homeostasis of sparse coding"). (v) Learning acts on the brake too: its response to a trained stimulus falls and
that "enhances learning" (PML, "Local inhibition"; LIN, Discussion). (vi) In theory, slow unsupervised adjustment of
input strengths and thresholds to keep the active share improves the read-out, and few inputs per cell still suffice
(LK, "Learned mixed-layer representations"). (vii) Whether the animal tells two like stimuli apart or treats them as
one depends on how they were met: trained on both with different outcomes it separates them, trained on one it
generalises (PML). *What is not retuned in these texts:* which inputs a cell takes. The classic theory assumes the
input wiring "random and not modified during learning", and the theory paper finds that training it helps little
when cells take few inputs (LK, Introduction; Discussion).

**M9 (second pass). In its own field the method is three separate steps, and the follow-up to the hashing paper
says the fly scheme as published had only the middle one.** The textbook's lecture splits the work. First, turn each
item into a set of features. Second, turn the set into a short signature such that the chance that two signatures
agree in a position equals the likeness of the two sets. Third, cut each signature into bands, hash each band to a
bucket, and call two items a candidate pair if they share a bucket in at least one band. Two numbers, the bands and
the rows per band, set how many like pairs are missed and how many unlike pairs become candidates; in its worked
case about 1 in 3,000 of the pairs that are 80 % alike is missed and about 1 in 20 of the pairs that are 30 % alike
becomes a candidate. A last step checks the candidates; without it the method "can produce false negatives, and
even false positives". And "not all similarity metrics have a suitable hash function" (SLD, slides 16 to 58).
The follow-up paper says of the fly scheme that it "did not propose a multi-probe binning strategy, without which
[it] is unusable in practice": its sparse codes in many dimensions are almost all different from one another (for a
million items, about 860,000 distinct codes), so a code cannot serve as the name of a bucket. Its remedy is a
second, short code computed from the same sums and used only to find the bucket, while the long sparse code ranks
the candidates found there (SN, sections 3.3 and 3.4).
*On the cap, from the same paper:* (i) a cap taken over the whole population records more of the order among the
entries' strengths than a cap taken inside each small group of entries (SN, Lemma 3): the one place in the texts
where "global" is compared with "per group", and it favours global. (ii) Dropping the fixed count, and letting
every entry above one common threshold stand, separates items better, because with a fixed count the number of
different distances two codes can have is bounded by that count (SN, section 3.3): this counts against a *fixed*
budget. (iii) All these schemes make an item's code without looking at any other item; the paper notes that the
animal "can 'learn to hash'", by reward and punishment, and leaves that for later work (SN, Conclusions).
*Without the field's words:* a likeness-keeping code is one part; a way to find the few stored codes worth
comparing is a second part with its own design; a check of what was found is a third.

## 3. His note, point by point

His words: "Smell comes in on about fifty channels and is projected, sparsely and at random, onto a couple thousand
cells. One inhibitory neuron then lets only a few of those fire. That is locality-sensitive hashing plus a hard cap
on how many index entries a key may set. The cap is global, not a per-bucket threshold. Steal: posting lists with a
fixed sparsity budget, enforced by competition, retuned as the workload shifts."

| point | what the texts say for it | what they say against it | what they do not say |
|---|---|---|---|
| "about fifty channels ... projected, sparsely and at random, onto a couple thousand cells" | the numbers; about 7 inputs a cell; few inputs per cell is the best use of a fixed number of connections (M1, M2) | a normalising step comes first and the scheme depends on it; the wiring is "mostly random" with a built-in bias (M1) | |
| "One inhibitory neuron then lets only a few of those fire" | one neuron, all-to-all feedback; without it codes broaden and similar things are no longer told apart (M3) | the brake is graded and partly local; each cell's own threshold and inhibition between neighbours share the work (M3) | |
| "That is locality-sensitive hashing plus a hard cap on how many index entries a key may set" | the paper says exactly this and names three departures from the usual method (M5) | "hard cap" is the model's simplification (M3). The paper shows tags that keep likeness, not a table that is looked things up in; in its own field the method fetches candidates and then checks each against the stored item (M5). In the fly an entry leads to weights towards actions, not to items (M6) | the proof (in the supplement, not had); any measured rate of wrong matches in the animal |
| "The cap is global, not a per-bucket threshold" | the feedback is all-to-all and scales with total drive (M3) | both exist: a threshold per cell and a global brake, and the global one has a local part (M3) | |
| "posting lists with a fixed sparsity budget" | the share of entries a key sets is held near a set point (M3, M8); how often each entry is used is also evened out (M8, iii) | the budget is a regulated share, not a fixed count; it is deliberately not minimal (M4); the store behind the entries saturates, and the texts bound the number of stored items by the active shares (M6) | anything about lists of items: the texts never follow an entry back to what set it |
| "enforced by competition" | yes: the cells compete through the shared brake (M3) | the competition needs every entry's strength of match for every key: in nerve tissue all cells compute at once; the hashing paper counts operations and sets them equal to the usual method's by using a cheap projection (D17, figure 1) | the cost of that step in a program at scale |
| "retuned as the workload shifts" | the active share is brought back after a lasting disturbance; per-cell use is evened out; learning loosens the brake for trained stimuli (M8) | the retuning seen holds a set point against disturbance over days; it does not redraw the projection, and it fails for large disturbances (M8) | adaptation to what is asked for (to the pattern of use): not in these texts |

**Added to the table in the second pass (M9).** On "locality-sensitive hashing": the textbook lecture and the
follow-up paper confirm that the fly scheme as published is the signature step alone, with no buckets and no check
of candidates, and that turning it into a lookup needed a second, short code. On "global, not a per-bucket
threshold": one text now compares the two and favours the global cap. On "a fixed sparsity budget": the same text
counts against a fixed count and for a common threshold with a varying count.

## 4. For a transfer to sessions, this needs (questions for the designer, not answers)

1. **Items described by features on which "alike" means something**, and a normalising step before any cap, so that
   a long or loud item does not set more entries than a short one (M1).
2. **A decision on what stands behind an entry.** In the fly it is a small number per kind of answer, read by
   adding up (M6, M7): that gives "act on it or not" and "new or known", cheaply and with graded error, and gives no
   item back. If items are to come back, the method in its own field adds a check of every candidate against the
   stored item (M5).
3. **A strength of match computed for all entries against each key**, a shared brake that sets the share that win,
   and a floor per entry (M3).
4. **A set point that is not the minimum** (M4), and a rule for whether the present need is to tell apart or to
   treat alike (M8, vii).
5. **A way for the store to forget**, or a bound on what is put in (M6, M7).

## 5. Added by the finisher (session 0cdb1b15, Fable, 2026-12-02)

[finisher] Nothing in this file was changed, and no new text could be added to it. The three items this field
still lacks were looked for again by other routes and none was had: the supplement of D17 with its proof (the
course's copy timed out on every request); a course or textbook text on the fly circuit itself (the short primer
by Campbell and Turner 2010 is not in the open archive, and its authors' institute repository did not answer; the
online encyclopedia has no article); and Modi, Shuai, Turner 2020 (no open copy). Exactly what was requested and
what came back is in `FINISH.md`, part 3. One lead seen there and not fetched bears on his sentence "That is
locality-sensitive hashing": a preprint of October 2026 that tests the hashing reading against the fly's measured
wiring. It is a single paper, outside the scope rule, and waits for the owner's word.
