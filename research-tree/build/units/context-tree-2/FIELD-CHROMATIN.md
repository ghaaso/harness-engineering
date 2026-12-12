# Field file: how the genome is arranged in the nucleus, from the full reading (field session C, 2026-12-02)

Session c5c86ffa, Fable, kind analyse. This file replaces the first refuter's version, which was written from passages
and is kept beside it as `FIELD-CHROMATIN.passages.md`. Entries CH1 to CH7 keep the subjects they had there, so the
references in `REFUTATION.md` (B5, A9) still point at the right entry; CH8 to CH14 are new. Organising principles
only: no laboratory method is recorded here. Nothing was built, run or measured.

## 1. What was read, and how the sources stand against his scope rule

All of it read by me, in full (texts under `research-tree/build/teaching/context-tree/`).

| mark | text | kind (rule 1) | read |
|---|---|---|---|
| SC | Essentials of Cell Biology 2.2, "DNA is extensively compacted with proteins" (`chromatin-scitable-...`) | textbook page | whole |
| B8, B12 | Bergtrom, Basic Cell and Molecular Biology, 8.4; **new:** 12.1, 12.4, 12.5 (`chromatin-bergtrom-ch8-4`, `-ch12-1`, `-ch12-4`, `-ch12-5`) | textbook pages | whole |
| HA | **new:** Hardison, Working with Molecular Genetics, chapter 20 (`chromatin-hardison-ch20`) | course text; the page holds the chapter's outline and a few lines, not its full text | whole, as far as the page goes |
| K19 | **new:** Kellis and others, course notes of a university course in computational biology, chapter 19 "Epigenomics / chromatin states": 19.1, 19.2, 19.5, 19.6, 19.8 (`chromatin-kellis-19-*`) | lecture notes | whole. Not fetched: 19.3 and 19.4 (laboratory assay and read handling: the biology rule), 19.7 (a list of tools) |
| K22 | **new:** the same course, chapter 22 "Chromatin interactions", 22.1 to 22.8 (`chromatin-kellis-22-*`) | lecture notes | whole. 22.3 describes laboratory methods; I took from it only what each measurement counts |
| DM | Dekker and Mirny 2016, "The 3D genome as moderator of chromosomal communication" | review by two founders of the field | whole |
| RC | Rowley and Corces 2018, "Organizational principles of 3D genome architecture" | tutorial review | whole |
| SZ | Szabo, Bantignies, Cavalli 2019, "Principles of genome folding into topologically associating domains" | review | whole, **from my own re-extraction** (`chromatin-szabo-2019/text-full.txt`); reference list not read |

**A defect found in the first round.** The helper's extraction of SZ (`text.txt`, 28 KB) had lost the start of every
paragraph up to its first inline mark: about half the article, among it the whole section on mammals and the
paragraphs on single cells. The first refuter's entry CH7 rested on that file. The same fault hit one immune text
(see `FIELD-IMMUNE.md`). The other texts were extracted by a different mode and are whole.

**Scope test (rule 8).** His note needs five things from this field: sequence order against fold; things used
together brought into contact; closed as the cold tier; the contact map as a measurement; and whether grouping by
co-use pays. After the additions: the cold tier and the change between open and closed are covered at textbook and
course level (SC, B8, B12, HA, K19); the contact map as a measurement is covered by course notes (K22.3 to 22.5,
22.7) and by RC and SZ. What remains short: (a) no full chapter of a standard cell-biology textbook. The two I
tried (Alberts and others, Molecular Biology of the Cell, 4th edition, chapter 4, "Chromosomal DNA and its packaging
in the chromatin fiber" and "The global structure of chromosomes", on the NCBI Bookshelf) are **behind a bot check;
not got round; listed for the owner.** (b) The course notes on the contact map are short (32 KB for the chapter) and
are students' scribe notes; one page contradicts another (K22.2 says the regions at the nuclear edge go with high
gene expression, K22.4 says low; I follow K22.4, which agrees with SZ and RC). (c) How loops form and how the two
organisers compete is still carried by the three reviews. That knowledge dates from 2015 to 2019 and has not reached
the open teaching texts I could fetch.

## 2. Mechanisms

**CH1. The base order already gives locality; how often two places meet is the currency.**
*Function:* let two places on a very long chain act on each other. *How:* the forces reach 1 to 5 nm, so two places
attract "only if located closer"; "formation of most genomic interactions will rely on initially stochastic
contacts". On a chain, neighbours meet most. For a free chain: about 1 cell in 100 at 100 kb apart, 1 in 1,000 to
10,000 at 1 Mb, and at 10 Mb as rarely as places on different chromosomes (a few in 100,000). With the real
compaction, places under 1 Mb apart find each other within a cell cycle, at 100 kb within minutes, at 10 Mb not.
The map shows it as "a strong diagonal ... regions that are close together in 1D are also likely to interact in
3D"; contact falls with distance by a power law with exponent near -1. *Place:* DM "Short-range character",
"Polymeric nature", "Localized dynamics", "3D Genome Compartmentalization"; K22.4; SZ Introduction.
*Cannot:* make distant partners meet reliably or keep near non-partners apart. "For small genomes ... this may be
sufficient"; for large ones chance contact gives "tremendous cell-to-cell variation" (DM, "Difficulty to insulate").
*Without the field's words:* one fixed linear order gives cheap access to what is near in that order; everything
else in the field is a correction on top of it, needed only past a certain size.

**CH2. Two organisers work on top of the base order; they are independent, and they pull against each other.**
(a) *By state.* Stretches in the same state of activity associate with each other, also far apart, by the mutual
affinity of what is bound to them (two classes of many-handed proteins forming separate phases; inactive units
stick, active ones do not). It needs no motor. It is found in every organism examined, also in those without the
loop machinery (plants, yeast, bacteria: borders sit at active genes). The contact map can be predicted "accurately"
from measures of activity alone. Such domains can be as small as one gene.
(b) *By loops.* A motor loads onto the fibre at a random place and reels it into a growing loop until it is released
or meets a boundary mark that faces it (92 % of loops lie between marks facing each other). The loop's size is the
motor's time on the fibre: if release is blocked the loops grow larger. It is "an active (ATP consuming) process",
about 6,000 units of fuel a loop and 3 x 10^8 to form all of them once; the loops are dynamic, "constantly extruded
and dispersed", vanish at every cell division and are rebuilt within tens of minutes (375 to 850 base pairs a
second). It walks the base order: it brings together whatever lies between two marks, whatever its state.
*They compete:* without the boundary protein the loops vanish and the state domains stay; without the motor the
loops vanish and the state domains become sharper, "a finer ... compartmentalization that accurately reflects the
underlying [state] landscape"; with the motor kept on, loops lengthen and state grouping weakens. A loop can enclose
one state and wall it off, or enclose two and mix them.
*Place:* RC "Compartmental Domains and Transcription", "Formation ...", "CTCF Loop Domains ...", "Mechanisms of Loop
Extrusion", "CTCF loops versus Compartmental Domains in 3D organization" with figure 3; DM "3D genome as an active
moderator"; SZ "TADs and compartments", "General and specific features".
*Standing in the texts:* (a) is observed everywhere. (b) is a model that fits the maps and the removal experiments;
DM calls it "largely hypothetical", RC says it "has not been directly measured or visualized" for this motor in
living cells, SZ reports it seen outside the cell for a sister motor.
*Without the field's words:* one grouping follows what is in use now, assembles itself and costs next to nothing to
keep; the other is made by a machine that runs along the base order between fixed marks, costs fuel continuously,
and mixes whatever lies between two marks. More of the second blurs the first.

**CH3. A border decides who can act on whom; a misplaced border does harm; and yet removing all borders at once
changes little at first.**
"There is only limited specificity" between a control element and a gene; what decides is "co-location within the
same insulated ... domain". Moving a border put a set of control elements in the same domain as another gene and
switched it on in the wrong tissue; such faults are linked to defects of development and to cancer. Genes in one
domain vary together. Domains are the unit that survives evolution: 75.9 % of mouse borders are found in human;
breaks between species fall at borders; a domain lets a change act locally "without affecting surrounding" places.
*Place:* DM "The 3D genome as censor"; SZ Introduction, "TADs and genome evolution".
*Against:* sudden removal of every loop changed few genes (2 genes by five-fold or more in one study; 370 genes, 43
of them five-fold, in another), although lasting loss is lethal: "gene expression is often surprisingly resilient to
acute changes". A new domain made by a duplication can be harmless when it is "well insulated". *Place:* RC "CTCF
Loops versus Compartmental Domains in Gene Regulation"; SZ "TADs and genome evolution".
*Counterexample this gives:* clustering is not harmless (what is put together acts on each other), and borders
matter for particular places and over the long run, not uniformly.

**CH4. Grouping only shifts odds, and the map is an average over many cells.**
Inside a domain contacts are "about two-fold" more frequent than across its border; a loop cuts outside contacts by
about 30 %. "Such modest increase ... cannot significantly insulate"; an amplifier is supposed, and the texts'
candidate is the motor itself, which brings two places into exact contact only inside one domain. In single cells
domains are "mere tendencies that become more visible when averaged over a population". Without the motor,
domain-like units still form in each cell, but their borders fall at different places in different cells: the marks
and the motor do not create the grouping, they make the cut fall at the same place every time. *Place:* DM "The 3D
genome as censor", "3D genome as an active moderator"; SZ "TADs in mammals", "TAD structure and dynamics".

**CH5. What structure is seen depends on the resolution and on the method of reading the map.**
At 1 Mb bins the state compartments looked megabases wide and seemed to contain the smaller domains: "a hierarchical
model". At 5 kb bins they are as small as one gene, and RC's reading is "similarly sized compartmental domains and
... loops", not levels inside levels. The count of domains in one organism went from 1,300 to over 2,000 or over
4,000 "despite similar ... resolution", by the method used. The texts do not agree among themselves: SZ still
concludes that "hierarchical folding ... is a conserved feature" and calls the domain a "functionally privileged
scale". The same holds for states: the course's model tried 2 to 80 states, the best fit had 79, the authors kept
51, later work used 15 or 18. *Place:* RC "Features of Chromatin Organization", figure 1; SZ Introduction, "TADs in
Drosophila", Conclusions; K19.5 "Choosing the number of states".
*Counterexample this gives:* a tree, or a fixed list of classes, read off a co-use map is partly made by the bin
size and the method.

**CH6. A stable core and a part that is regrouped by state.**
The loop domains are "to a large extent tissue invariant"; the larger state compartments differ by cell type. Of
the association with the nuclear edge about 70 % is the same in every cell type and 30 % varies; between mouse and
human 91 % of the constant part agrees, 67 % of the variable part; and the constant part can be predicted from the
base composition of the sequence itself. In the state model, active-start states are "highly stable across all cell
types", distant-control states are specific to a cell type. *Place:* DM "3D Genome Compartmentalization"; K22.6;
K19.5 "Multiple cell types".

**CH7. The inactive part is the larger part, packed denser, at the edge, and it groups with itself.**
Repressed regions "form discrete and compacted domains, with active chromatin domains located at their periphery";
silent domains "occupy the largest portion of the genome and are larger"; the repressed states cover 64 % of the
genome in the course's model; the edge domains are 0.1 to 10 Mb wide with sharp borders, low in genes and in
activity. Inactive regions meet each other as active ones do ("both types ... are primarily self-interacting").
*Place:* SZ "TADs in Drosophila", "TAD structure and dynamics"; K19.5 "Results"; K22.4.

**CH8. Open and closed is a graded, marked, reversible state, of several kinds; it is not two tiers.**
Packing is "malleable" and "highly regulated"; chromatin exists "in more or less condensed forms". The state is
carried by marks on the packing proteins and by where they sit: positions are "stable, yet mutable. This property
... is a prerequisite for any form of [such] information". Over 100 kinds of mark are known and they act in
combination. In the state model there is "no one-to-one relationship" between a state and a kind of element: three
different states mark the same kind of place by how much it is used, and "the marks encode a history of
activation". The closed part has at least four kinds: repressed and able to reopen, permanently closed, bare of any
mark, and repeats. *Place:* SC "Why is complex packing critical"; B8; K19.1, K19.2, K19.5 "Results"; SZ "TADs in
Drosophila" (four classes).

**CH9. How a region changes state: in an order, at two scales, by spending energy; and place alone does not do it.**
The proposed order of opening: first open the whole domain (move it away from the permanently closed material, set
an open configuration across it, "can extend over ... hundreds of kb", "can be tissue specific"), then switch on
the single item. A signal from outside starts it; marks are added or removed by dedicated enzymes; packing units
are slid aside by machines that burn fuel. Some changes show "less than a minute" after the mark; others, in
development, are slow and "not easily undone". Closing can spread along the fibre, and borders stop the spread. A
region may move to the edge in one step and be silenced only in a later one; a region tied to the edge by force was
silenced in half the cases. States outlast cell division ("must be remembered in its descendants"); marks that stay
through division "may be sufficient to restore" the state grouping, while the loops have to be made again.
*Place:* HA "Proposed sequence for gene activation", "Generate an open, accessible chromatin structure"; B12.1,
B12.4 D, B12.5; K19.2; K22.4, K22.8; SZ "TADs and compartments"; RC "Mechanisms of Loop Extrusion".
*Cannot be said from these texts:* what opening one closed region costs, or a rule for which region gets closed.
HA is an outline; the full chapter text is not on its page.

**CH10. Closed means not readable until opened; it is kept, guarded, and out of the way.**
"Highly compacted chromatin simply isn't accessible to the enzymes"; cells package "not only to protect it, but
also to regulate which genes are accessed and when". At division everything is packed and "all genes are largely
inactive". *Place:* SC; B12.4 D. *Limit:* the split is statistical: the active compartment holds some unused
regions and the inactive one some used genes (RC "Features").

**CH11. The contact map as a measurement: what it is and what it cannot tell.**
*What it is:* a square table, one row and one column per stretch of the sequence; entry (i, j) is the count of times
i and j were found close together, summed over millions of cells. Narrower designs exist (one place against one, one
against all, many against many). The raw counts carry a bias per stretch, taken as multiplicative and removed by
balancing rows and columns; the result is then set against what the distance along the sequence alone predicts, to
show what is "enriched or depleted"; the table's first principal component gives the two state compartments as one
number per stretch. *What limits it:* (1) resolution is bought with counts, and a table has the square of the
number of bins: 10 million pairs gave 1 Mb bins, 200 to 300 million gave 40 kb, 5 billion gave 5 kb. (2) It is an
average over cells; a strong spot may mean every cell or a stable contact in some. The single-cell form gives at
most one contact per fragment and has "coverage and resolution limitations". (3) Contact is not distance, and going
from the table to a structure is an inverse problem. (4) It is pairwise; what looks like several places meeting at
once "may be a consequence of the cell populations". (5) It assumes the reference order is right. (6) The domains
read off it depend on the method (CH5). (7) Contact is not action: "collisions are abundant within as well as
between" domains; what acts may be a rarer, exact arrangement. *Place:* K22.3 "Measuring DNA-DNA contacts", K22.4
"Interpreting Hi-C data", K22.5, K22.7; RC Introduction, "Features", "Shrinking genome organization"; SZ "TAD
structure and dynamics"; DM "3D genome as an active moderator".

**CH12. The map is largely predictable from one-dimensional tracks.**
The correspondence between contacts and state is "sufficiently precise to accurately predict" the maps from
activity measures or marks; one loop model "claims to be able to compute" them from the positions of the boundary
protein; marks on a distant control element correlate with marks on the item it controls and have "proven useful in
matching" the two. The course sums 2.4 billion reads in 15 states. *Place:* RC "Compartmental Domains and
Transcription"; DM "3D genome as an active moderator"; K19.5 "Multiple cell types".
*Without the field's words:* a state label per item plus the positions and directions of the border marks carries
most of what the square table shows.

**CH13. The grouping follows use at least as much as it prepares it.**
"The 3D organization of the genome may not be just a determinant, but also a consequence of its function"; in the
embryo domains appear as items start to be used; the open question in all three reviews is how far domains "regulate
... as opposed to emerging as a consequence". *Place:* RC Abstract, "Compartmental Domains and Transcription"; SZ
Conclusions; K22.8.

**CH14. Over evolutionary time the base order itself is rearranged, in whole domains.**
Items used together are "often clustered in the genome"; pairs inside one domain stay neighbours across species more
than pairs in adjacent domains; rearrangements break at borders and domains move as "intact modules". *Place:* SZ
"TADs in Drosophila", "TADs and genome evolution". Within one lifetime the base order is not rearranged.

## 3. His note, point by point

His words: "The genome's logical order is the sequence. The physical order is the fold. Regions that are used
together are looped into contact. Closed chromatin is the cold tier. The co-access matrix is measurable. Steal:
cluster bytes by what is touched together, not by primary-key order. The B+ tree clusters the wrong axis whenever
the predicate is not the key."

| his point | the texts say for it | the texts say against it or qualify it | the texts do not say |
|---|---|---|---|
| The sequence is the logical order, the fold the physical one | Levels of packing; places far apart in sequence do meet (SC, B8, K22.1, DM) | The fold is not an order. It is a spread of arrangements that differs from cell to cell and is reshuffled at every division (CH4; DM); the sequence order remains the strongest predictor of who meets whom (CH1) | That the fold is laid out for speed of access. The texts argue reliability and timing in words, with CH1's figures, not a measured gain |
| Regions used together are looped into contact | Control elements and their items are held together; active places group with active; items in one domain vary together (CH2, CH3) | It joins two different things. The loops are made by a motor between fixed marks and take in whatever lies between, used or not; grouping by use is not looping and needs no motor (CH2). The gain is about two-fold (CH4). Unused regions are grouped as well, and tighter (CH7). Grouping largely follows use (CH13) | Any step in which future co-use is predicted and the layout prepared for it |
| Closed chromatin is the cold tier | The inactive part is packed, at the edge, unreadable until opened, and kept (CH7, CH10) | It is graded and of several kinds (CH8); it is the majority, 64 % (CH7); it lies interleaved with the active part along the sequence, down to single items, so nothing is moved to a cold place in the order: the item is marked and the marked group together; part of it is fixed and readable from the sequence itself (CH6); moving to the cold place and being closed are two steps (CH9) | What reopening costs; a rule for what is closed |
| The co-access matrix is measurable | A full pairwise table exists, with a stated cleaning procedure (CH11) | It measures being near, not being used together (CH11.7); it is an average over cells, pairwise, biased, and its resolution costs with the square (CH11); the groups read off it depend on the method (CH5); most of it can be predicted from a state label per item and the border marks (CH12) | That the cell uses such a table. It does not: the table is the observer's. The cell keeps marks per item |
| Cluster by what is touched together, not by key order | A second organisation by state is laid over the fixed order without moving anything, and it assembles itself (CH2a); over evolution the order itself is regrouped by domain (CH14) | The base order still does most of the work (CH1); the overlay shifts odds, it does not fix them (CH4); a wrong grouping does harm (CH3); the loop overlay costs fuel all the time and is rebuilt after every division (CH2b); the two overlays fight (CH2) | Whether regrouping pays for a store whose base order already fits its use. The field only shows it paying past the size where the order's own locality fails (CH1) |

## 4. For sessions, this needs (questions for the designer; none is an answer)

- A base order in which most co-use is already adjacent, and a count of how much is not (CH1). This is the count
  REFUTATION A9 asks for; the field says nothing else is needed below some size.
- A state per stored item that a program can read and set, kept on the item, surviving a restart (CH8, CH9), and a
  way for items in the same state to be brought forward together without moving them in the base order (CH2a).
- A decision whether fixed borders are wanted at all, since they mix what lies between them and weaken grouping by
  state (CH2), and since their job in the field is repeatability of the cut, not the grouping (CH4).
- A price for a wrong grouping (CH3) and for reopening what was closed (CH9); neither is in the texts.
- If co-use is to be measured: per what unit, over how many jobs, and whether a state label per item would not
  predict it (CH11, CH12). A co-use table is a population average; it does not bind one job (CH4).
- The critical difference to state (METHOD 2.2): in the nucleus everything is present at once and the question is
  who meets whom; in a window the question is what is present at all. The field's "closed" is still inside the
  nucleus, at no carrying cost that the texts name. A session's closed item is outside the window, or it is paid
  for on every call.

## 5. What these texts do not hold

No full standard-textbook chapter (bot check, section 1). No figure for the cost of opening or closing a region. No
measured gain in speed from folding. Nothing on how the motor chooses where to load beyond "random". The reviews are
from 2016 to 2019; the loop model was confirmed or revised since, and I read nothing later.

## 6. Added by the finisher (session 0cdb1b15, Fable, 2026-12-02): two texts for the two thin items

Every paragraph of this section is the finisher's and carries the mark [finisher]. Nothing above it was changed.
What was tried and what could not be had is in `FINISH.md`, part 3. Organising principles only: both texts
describe laboratory procedures, and nothing of those is recorded here.

[finisher] **Texts added, against his scope rule.**

| mark | text | kind | read |
|---|---|---|---|
| HA20 | Hardison, *Working with Molecular Genetics*, chapter 20, "Regulation by changes in chromatin structure", the full chapter (`chromatin-hardison-ch20-chromatin`; the author's university pages, www.bx.psu.edu/~ross/workmg/TxnlRegChromatinCh20.pdf, 2.5 MB; text 63 KB) | a full chapter of a university course text. Section 1's "HA" was only the outline page of this chapter | whole, its exercises included. It dates from about 2000: nothing on loops or compartments |
| OH1 | Serizay, *Orchestrating Hi-C analysis with Bioconductor*, chapter 1 (`chromatin-ohca-principles`; bioconductor.org/books/release/OHCA/pages/principles.html, 91 KB; text 22 KB) | an open online book on handling contact-map data, chapter level | whole. It is about files and processing, not about what the map means |

[finisher] **Scope after this.** Open against closed, and the change between them, now has one full chapter of a
course text (HA20). A chapter of a standard cell-biology textbook is still not had. The contact map as a
measurement has, beside the course notes K22, a book chapter on how the table is made (OH1).

[finisher] **On CH8 and CH10: closed is what packed material falls to; open is made and kept up (HA20).** Packed
into chromatin, a stretch is read "much less efficiently" than bare, which the chapter calls a "nonspecific"
repression: closed needs no reason. Open is held by a running balance: the marks that go with activity are
"added and taken off every few seconds", and an active region is one where adding outruns removing. Removing them
is "associated with repression or silencing", and one mark of closure draws in the machinery that removes the open
marks, so closure reinforces itself. Degrees: the region of an active gene is 3 to 10 times more accessible than
the bulk; short control spots about 100 times. *Limits in the text:* condensed is inactive only "(usually)"; "some
genes are in accessible chromatin whether they are expressed or not"; and what the open and the closed forms
look like "ha[s] not been clearly defined".

[finisher] **On CH9: the neighbourhood first, then the item, as two separate events (HA20).** This is the full
text behind the outline CH9 used. The accessible stretch reaches far past the item (20 kb around a single gene in
one case; over 60 kb on one side and over 100 kb on the other for a cluster). "Opening of a chromatin domain is
distinct from transcriptional activation": different control sequences are needed for each, and a deletion can
leave a domain open and its genes unused. Opening goes with moving away from the permanently closed material,
which "may be a prerequisite for activation" and "does not necessarily lead to" it. The proposed order: open the
domain (move it, set an open configuration across it), then switch on the item. On how a control protein gets at
packed material the chapter gives two models and says each fits some cases: it gets in only at the moment the
packing is off for copying, or it displaces the packing by itself. Four kinds of help are named (several factors
binding together; carrier proteins; marks; machines that burn fuel and leave a "stably altered" but reversible
unit), with one worked order of arrival and the caution that the order differs from gene to gene. *Still not in
any text:* a figure for what one opening costs.

[finisher] **On CH3 and CH4: the closed state leaks across a border that is not sharp (HA20).** The textbook case:
an item moved next to permanently closed material is silenced in some cells and not in others, because "there is
not a precise boundary"; the outcome is fixed per line of descendant cells and gives a patchwork. "The main point
is that a wild-type ... gene can either be expressed or not, depending on the type of chromatin it is in." Borders
that stop this are "only a few ... well characterized", and may play "a passive role", shielding from neighbours.
*Without the field's words:* an item's state is partly its neighbours' state; a border is what stops a state from
spreading, and where no sharp border exists the result differs from copy to copy.

[finisher] **On CH11: the table is a lossy summary of a list that is kept (OH1).** The measurement comes first as
a list of pairs, one line per observed contact, "lossless". The table is made from it by choosing a bin width and
counting; it "is a lossy file format, as it 'rounds up' the position" of each end. The same list is kept counted
at several widths in one file. Only non-empty cells are stored. Cleaning is a filter on the pairs and then a
normalisation of the table, which this chapter names and does not explain (K22 does). The chapter says nothing
on what the table cannot tell.

[finisher] **His note, three points touched.** "Closed chromatin is the cold tier": the tier picture has the
effort the wrong way round. Nothing is spent to put a region away; effort is spent to open it and to keep it
open. And open is not the same as in use. "Regions that are used together are looped into contact": HA20 adds
only that the unit which is made ready is the domain, before any one item in it is used. "The co-access matrix is
measurable": what is measured is a list of events; the matrix is one of several summaries of it.

[finisher] **For sessions, this needs** (questions, as in section 4): whether "ready" is a state that must be kept
up by work while "put away" is what an item falls back to when nothing is done; whether making a neighbourhood
ready and using one item in it are kept apart; whether an item's state can leak to its neighbours where a border
is loose; and whether the list of single read events is kept, so that co-use can be counted again at another
grain (H's ghost list is such a list: H D5.2).
