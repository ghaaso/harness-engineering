# What was lost in the session tree's fields: the list (fetch session c44b17e7, Opus, 2026-12-07)

From the record only. Sources of each row: FIN = `research-tree/build/units/context-tree-2/FINISH.md` part 3;
H2 = `docs/program/hypotheses/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md` sections 3 and 8; F-x = the field file
`units/context-tree-2/FIELD-<x>.md` (its source table or its closing section on what the texts do not hold);
REF = `REFUTATION.md` and its additions A, B, C (sections "not sure"); HO = `HAND-OVER.md`, `HAND-OVER-A.md`,
`HAND-OVER-C.md`; ST = `research-tree/build/CONTEXT-TREE-ROUND2-STATE.md`, "Teaching material fetched";
FD = `FETCH-A.md` to `FETCH-D.md` in the same folder.

Why-lost codes: **L** left out on purpose (size, token limit, biology rule); **D** download failed (time-out,
error); **S** sign-in or paywall; **B** bot check; **N** licence notice; **NL** never looked for; **P** on disk,
read at passages only or not at all; **R** results not kept (the field's sizes and conditions missing from the
field file).

State now: **open** (to fetch), **owner** (only he can get it), **on disk** (to read whole and index), and, as this
round proceeds, **got** / **read** with the place in `SOURCES-INDEX-TREE.md`. Texts of this round go to
`C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\tree\<field>\<source>\`; texts already on disk
stay in `research-tree/build/teaching/context-tree/` and are not downloaded again.

Priority: **1** = a point of his note turns on it; **2** = a gap the field file names; **3** = sizes (results).

## Database engine engineering

| # | item | why | where recorded | prio | state |
|---|---|---|---|---|---|
| DB-1 | The whole database teaching set on disk (course notes 03-06, 08-10, 22-24; distributed slides; three OS chapters; the range-partitioned store project; two teaching pages; 341 KB of text). Read in full by the first refuter; the designer of the second design used it "through the field file, opened at five places" | P | H2 s3 | 1 | on disk: read whole, index |
| DB-2 | The buffer-pool slides: no text layer, never read | P | F-DATABASE head | 3 | on disk (pictures) |
| DB-3 | The working-set model and page-fault-frequency control (one sentence in OS22) | NL | F-DATABASE s9 | 2 | open |
| DB-4 | LRU-K and ARC, the algorithms (named only) | NL | F-DATABASE s9 | 2 | open |
| DB-5 | Write-optimised trees (buffer trees, B-epsilon trees): any analysis | NL | F-DATABASE s9 | 1 | open |
| DB-6 | Hash tables that grow without a stop-the-world rebuild | NL | F-DATABASE s9 | 2 | got in round 2 (course note 07, `dgca3-cmu15445-f26-notes-07-hashtables`, read by field session A) |
| DB-7 | Query planning and cost estimation from statistics (planning under a cost or accuracy budget) | NL | F-DATABASE s9 | 1 | open |
| DB-8 | Multi-dimensional and spatial indexes | NL | F-DATABASE s9 | 1 (grid cells) | open |
| DB-9 | Summaries kept in inner nodes beyond key range and filter; node size that differs by level; how a range merge is done; prefix and suffix truncation in depth | NL | F-DATABASE s9 | 1 (Barnes-Hut, vessels) | open |
| DB-10 | Multi-version concurrency | NL | F-DATABASE s9 | 2 | open |
| DB-R | Sizes for the mechanisms DB0 to DB8 (fill factors, fan-outs, hit rates, log costs) as the texts give them | R | F-DATABASE | 3 | on disk (DB-1) |

## Grid cells

| # | item | why | where | prio | state |
|---|---|---|---|---|---|
| GC-1 | A course or textbook text that teaches the code itself and its read-out | NL / not found | F-GRID-CELLS s1 (a), (b) | 1 | open |
| GC-2 | Stensola and others 2012, the measurement of the modules (scale step, count) | L | F-GRID-CELLS s1 | 1 | open |
| GC-3 | Mathis and others 2012; Burak and Fiete 2009 | L | F-GRID-CELLS s1 | 2 | open |
| GC-4 | Moser, Rowland, Moser 2015 (PMC4315928), dropped for size; remapping | L | F-GRID-CELLS s1; FD-B | 2 | open |
| GC-5 | Derivation sections: Wei 2015 methods and appendix; Sreenivasan-Fiete 2011 online methods and supplement | P | F-GRID-CELLS s1 | 3 | on disk (Wei); supplement open |
| GC-6 | A prose chapter on residue number systems (three hosts did not answer) | D | REF-ADD-B s6 | 2 | open |
| GC-7 | Figures never seen (captions only); Table 1 of Fiete 2008 lost in extraction | P | F-GRID-CELLS s1 | 3 | on disk (pictures) |

## Hippocampus and cortex

| # | item | why | where | prio | state |
|---|---|---|---|---|---|
| HC-1 | A course or textbook text on how sleep replay selects ("surprising or rewarded") | NL / not found | FIN p3; H2 s8; HO-A item 2 | 1 | open |
| HC-2 | Rasch and Born 2013 whole (PMC3768102); only two sections cut out were read | L | FIN p3; ST | 1 | open |
| HC-3 | The founding paper of 1995 (two stores), fetched and dropped at 297 KB | L | F-HIPPOCAMPUS s1 | 2 | open |
| HC-4 | A 2019 mechanisms review (no open copy found) | S? | F-HIPPOCAMPUS s1 | 2 | open |
| HC-5 | Brodt, Inostroza, Niethard, Born 2023 (Neuron), teaching article on sleep and systems consolidation: not open access | S | FIN p3 | 1 | owner |
| HC-6 | Sutton and Barto 8.5 to 8.8 not fetched; the final second edition's chapters on psychology and neuroscience not checked | L | F-HIPPOCAMPUS s1; HO-A | 2 | open |
| HC-7 | 2018 review of replay in memory and planning (PMC5847173); PMC10710481; PMC4721959 | NL | FIN p3; HO-A | 2 | open |
| HC-8 | Rolls textbook chapter 9 (hippocampus, about 140 pages), on disk in `dgca3-rolls-textbook-2023/src.pdf`; only 9.2.8.4-5 read | P | F-DENTATE-CA3 s1; HO-A | 1 | on disk |
| HC-R | Sizes: replay rates, compression factors, how many traces are kept against dropped, time scales of consolidation, under what conditions | R | F-HIPPOCAMPUS | 3 | on disk + new |

## Dentate gyrus and CA3

| # | item | why | where | prio | state |
|---|---|---|---|---|---|
| DG-1 | Rolls textbook chapter 9 (above, HC-8); B.4.6 to B.4.9 | P | F-DENTATE-CA3 s1, s6 | 1 | on disk |
| DG-2 | The paper on the trade between separating and completing (cited at CCN 7.2.3; O'Reilly and McClelland 1994) | NL | F-DENTATE-CA3 s1 | 1 | open |
| DG-3 | The paper stating the hippocampus as an index into the cortex (2007): no open copy found | D | F-DENTATE-CA3 s1 | 1 | open |
| DG-4 | The last section of the Hopfield article ("Dense associative memory"), cut by the helper | P | F-DENTATE-CA3 s1 | 2 | open (re-extract or re-fetch) |
| DG-5 | Kumaran 2016 box 10 and glossary | P | F-DENTATE-CA3 s1 | 3 | on disk |
| DG-R | Sizes: cell counts per stage, expansion ratio, sparseness, capacity per synapse count, for correlated items | R | F-DENTATE-CA3 s6 | 3 | on disk |

## The mushroom body

| # | item | why | where | prio | state |
|---|---|---|---|---|---|
| MB-1 | Supplement of Dasgupta, Stevens, Navlakha 2017 (the proof that the tags keep neighbourhoods): course copy timed out three times; journal 403; preprint server 403 | D, B | FIN p3; REF-ADD-B second pass | 1 | open (other routes) |
| MB-2 | A course or textbook text on the fly circuit itself (Campbell and Turner 2010 primer: not open, repository timed out) | S, D | FIN p3; F-MUSHROOM s1 | 1 | open |
| MB-3 | Modi, Shuai, Turner 2020 (Annu Rev Neurosci): sign-in | S | FD-B; FIN p3 | 2 | owner |
| MB-4 | Preprint October 2026 "A Connectome Test of the Fly Hashing Algorithm" (arxiv.org/abs/2610.09114): held for his word under round 2's rule; this round's brief allows papers as texts | L | FIN p3; H2 s8 | 1 | open |
| MB-5 | Classroom edition of the hashing paper (scienceintheclassroom.org/node/2045) | NL | FIN p3 | 3 | open |
| MB-6 | Derivations: Litwin-Kumar 2017 methods; supplements of Dasgupta 2018 and Sharma 2018; posting lists (text retrieval) never read | P / NL | F-MUSHROOM s1 (c) | 2 | on disk / open |
| MB-7 | The two papers the first round dropped for size | L | F-MUSHROOM s1 | 3 | open |
| MB-R | Sizes: 50 channels, about 2,000 cells, about 6-7 inputs a cell, 5-10 % active, learning rates, as the texts give them with conditions | R | F-MUSHROOM | 3 | on disk |

## Chromatin

| # | item | why | where | prio | state |
|---|---|---|---|---|---|
| CH-1 | A chapter of a standard cell-biology textbook (Alberts, Molecular Biology of the Cell, ch. 4 and 24, NCBI Bookshelf) | B | F-CHROMATIN s1, s5; FIN p3; HO-C | 1 | owner; open route: another open textbook or open courseware of the same level |
| CH-2 | Open courseware on chromatin and the contact map (never searched) | NL | FIN p3; HO-C | 1 | open |
| CH-3 | Anything after 2019 on loop formation and the competition of the two organisers | NL | F-CHROMATIN s5 | 2 | open |
| CH-R | Sizes: cost of opening or closing a region; loop sizes, domain sizes, extrusion speed, contact-probability exponent | R | F-CHROMATIN s5 | 1 | on disk + new |

## The immune repertoire

| # | item | why | where | prio | state |
|---|---|---|---|---|---|
| IM-1 | Immunodominance at book level: Frank, Immunology and Evolution of Infectious Disease (chapters on specificity and cross-reactivity, and on immunodominance, with original antigenic sin), on the NCBI Bookshelf | B | F-IMMUNE s1, s5; H2 s8 | 1 | open (author's own copy) / owner |
| IM-2 | Janeway, Immunobiology (memory; B-cell activation; self-tolerance) | B | F-IMMUNE s1 | 1 | owner; open route: open courseware |
| IM-3 | Mayer and others 2015, appendices where the optimum is derived (not on disk) | L | F-IMMUNE s1, s5 | 2 | open (preprint version) |
| IM-4 | Altan-Bonnet, Mora, Walczak: sections II.A-C, IV, V, VII.A, B, D, glossary, methods | P | F-IMMUNE s1 | 2 | on disk |
| IM-5 | Perelson and Weisbuch 1997 (Rev Mod Phys), the classic physicists' review | S | FD-C | 2 | open / owner |
| IM-6 | Any price for autoimmunity set against the price of a miss in one cost function | NL | F-IMMUNE s5 | 1 | open |
| IM-R | Sizes: repertoire size, cross-reactivity per receptor, deletion fractions, mutation and selection rates in the germinal centre | R | F-IMMUNE | 3 | on disk |

## Blood-vessel branching

| # | item | why | where | prio | state |
|---|---|---|---|---|---|
| VB-1 | A table of the tiers (number, radius, total cross-section, speed, pressure) | D / L | F-CIRC s end; FD-D; HO | 1 | open (Duke notes fetched, not stored) |
| VB-2 | The two original papers on minimum work (Murray 1926) | NL | F-CIRC end; HO | 1 | open |
| VB-3 | Measurements at real junctions; junction exponents (Keelan and Hague 2020, arXiv 2007.07039, fetched, not stored) | L | FD-D; F-CIRC end | 1 | open |
| VB-4 | The local rule (remodelling by flow) in equations | NL | F-CIRC end | 2 | open |
| VB-5 | Veins; the cost of building or rebuilding a vessel | NL | F-CIRC end | 2 | open |
| VB-R | Sizes at each tier, as above | R | F-CIRC | 1 | open |

## The Barnes-Hut tree code

| # | item | why | where | prio | state |
|---|---|---|---|---|---|
| BH-1 | Barnes and Hut 1986 and its author's guide to the treecode | NL / S | F-BARNES-HUT end | 1 | guide open; paper owner |
| BH-2 | Salmon and Warren 1994, "Skeletons from the treecode closet" (failure of the simple opening rule) | S | F-BARNES-HUT end; FD-D | 1 | owner / open route |
| BH-3 | Salmon's 1991 thesis (Caltech thesis library): connection error twice | D | FD-D | 2 | open |
| BH-4 | Updating a tree as bodies move, against rebuilding it | NL | F-BARNES-HUT end | 1 | open |
| BH-5 | Individual time steps | NL | F-BARNES-HUT end | 2 | open |
| BH-6 | The error-bound formula of Warren and Salmon 1993 (garbled in extraction) | P | F-BARNES-HUT end | 2 | on disk (pictures) |
| BH-R | Sizes: opening angle against error and cost, interactions per body, cost of the tree build against the force step | R | F-BARNES-HUT | 3 | on disk + new |

## Common to all

| # | item | why | where | prio | state |
|---|---|---|---|---|---|
| X-1 | Texts taken through the helper's XML mode of round 2 (`_tools-C/strip.mjs`) lose the start of each paragraph; checked and redone for two texts only | P | HO-C s3 | 2 | on disk: check every `text.txt` against its source |
| X-2 | The method texts on combining fields (Heuer, the primer, the handbook sections, Gale, Ulrich), never read whole by a designer | P | H2 s3, s8 | outside this session's brief (method, not a field) | noted only |

## State after the fetch (2026-12-07, from the helpers' records `FETCH-TREE-H1.md` to `H3.md`)

**Got** (folders under `research-runs\kit-redo-2026-12-07\tree\`; nothing read yet unless `SOURCES-INDEX-TREE.md`
part 2 says so):
- database: DB-3 Denning 1968 (the 1980 paper is a scan without text); DB-4 LRU-K, ARC; DB-5 Bender's B-epsilon
  introduction, Arge's buffer tree (paper and two course notes), the LSM-tree paper; DB-7 course notes 15 and 16
  (query optimisation); DB-10 course note 21 (multi-versioning); DB-8 Guttman's R-tree (an OCR scan) and four
  course decks on spatial indexes; Comer 1979 on the B-tree.
- grid cells: GC-3 Burak and Fiete 2009 (not Mathis 2012); GC-4 Moser, Rowland, Moser 2015; GC-5 the supporting
  information of Sreenivasan and Fiete 2011; GC-1 and GC-6 slides only (thin); extra: Moser and Moser 2014.
- hippocampus and cortex: HC-2 Rasch and Born 2013 whole (585 K characters); HC-6 Sutton and Barto, final second
  edition whole, with chapters 8, 14 and 15 as separate texts; HC-7 all three; a 2015 review on consolidation.
- dentate gyrus and CA3: DG-2 O'Reilly and McClelland 1994; DG-4 the whole Hopfield article and Krotov and
  Hopfield 2016.
- mushroom body: **MB-1 the supplement with the proof** (the course copy answered this time); **MB-4 the connectome
  test preprint**; for MB-2 only a review (the primer is not open).
- chromatin: two open textbook pages (not whole chapters), the MIT computational-biology notes chapter on the
  contact map (bench sections left out), a university's lecture slides on the contact map, three reviews by the
  field's founders (2019, 2021, 2024: the candidates for CH-3 and CH-R).
- immune: **IM-1 Frank's whole book from the author's own link** (the author marks it a "trial version"); IM-3
  Mayer 2015 with appendices; IM-6 Mayer 2019 and a preprint on diversity against self-reactivity; seven open
  courseware lecture notes (tolerance, B and T cells, memory) for IM-2; two reviews of immunodominance (narrow:
  one on helper cells, one on one virus).
- vessels: VB-3 Keelan and Hague, Huo and Kassab, Savage and others 2008; VB-4 two papers by Pries and Secomb;
  VB-5 two reviews of pruning; VB-1 partial (a hemodynamics review and a university's lecture slides with area and
  velocity per tier; the Duke notes hold no table).
- Barnes-Hut: BH-1 Barnes's treecode guide and code pages (from a web archive copy; his host timed out) and his
  2026 treecode note; BH-3 Salmon's thesis whole; BH-4 and BH-5 GADGET-2, Dehnen 2002 and 2014, two texts on
  individual and block time steps; five course notes on tree codes and the multipole method.

**Needs the owner** (sign-in, paywall or bot check; exact links in the helpers' records): CH-1 Alberts
(ncbi.nlm.nih.gov/books/NBK21054/); IM-2 Janeway (ncbi.nlm.nih.gov/books/NBK10757/); VB-2 Murray 1926, three papers
(PMC1084489, PMC1084544, PMC2140901: the PDF route answered with a proof-of-work challenge, the publishers with
403); a 2020 preprint on discrimination and autoimmunity (bioRxiv 403); HC-4 Klinzing 2019; HC-5 Brodt 2023; DG-3
Teyler and Rudy 2007; GC-2 Stensola 2012; MB-3 Modi 2020; BH-1 Barnes and Hut 1986 (doi 10.1038/324446a0); BH-2
Salmon and Warren 1994 (doi 10.1006/jcph.1994.1050); 2Q (vldb.org 403); DB-9 Graefe's "Modern B-tree techniques"
(doi 10.1561/1900000028) and Prefix B-trees (doi 10.1145/320521.320530); MB-5 the classroom edition (403).
Two copies were seen in places of unclear licence and not taken (HC-5, GC-2).

**Not reached, worth one more try from another network** (time-outs and resets, not refusals): HC-3 the 1995
founding paper; MB-6 the information-retrieval textbook chapters on posting lists; GC-3 Mathis and others 2012.

**Not found anywhere open:** HC-1 a course or textbook text on how sleep replay selects (several searches; papers
and reviews only); a course text on the fly circuit itself (MB-2); a full chapter of a standard textbook on
chromatin (CH-1); a five-column table of vessel tiers (VB-1).
