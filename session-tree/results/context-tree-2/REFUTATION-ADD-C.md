# Addendum C to the refutation: chromatin and the immune repertoire, from the full reading (2026-12-02)

Field session C (session c5c86ffa, Fable, kind analyse). About `REFUTATION.md` points B5 and B6, its table and the
paragraph "In short" of part B, and about `METHOD.md`. I changed nothing in `REFUTATION.md`. I am part of the
refuter's work: I neither defend nor repair the design ("H"), and I design nothing. Nothing was built, run or
measured. As in the refutation, a field gives a reason to look and never a proof (`METHOD.md` 2.1).

## 1. What this rests on

- **Read in full by me:** every text of the two fields, with the additions below (`FIELD-CHROMATIN.md` and
  `FIELD-IMMUNE.md`, section 1 of each, say which and what was left out); `REFUTATION.md`; `METHOD.md`; of the
  method texts the survey of analogy whole (sections 1 to 5), all six practitioner pages, and the synthesis
  training text whole.
- **H was not read in full by me.** I opened it only at the lines that B5, B6 and A9 name (D3 point 2, D4 point 5,
  D5 points 2 and 9, D8 point 7 iii, the D11 rows on the entry's form and on the ghost list). What I say of H
  beyond those lines rests on the refutation and says so.
- **Fetched by me** (public addresses only; no project name left this PC; four web searches on public titles):
  course notes of a university course (Kellis and others, on bio.libretexts.org, the book "Computational Biology:
  Genomes, Networks, and Evolution"), chapter 19 pages 19.1, 19.2, 19.5, 19.6, 19.8 and chapter 22 pages 22.1 to
  22.8; Bergtrom's textbook, chapter 12 pages 12.1, 12.4, 12.5; Hardison's course text, chapter 20 (an outline
  page); and one article on original antigenic sin (pmc.ncbi.nlm.nih.gov/articles/PMC8546681). Each is in its own
  folder under `research-tree/build/teaching/context-tree/` (`chromatin-kellis-*`, `chromatin-bergtrom-ch12-*`,
  `chromatin-hardison-ch20`, `immune-oas-review-pmc8546681`).
- **Stopped by a bot check, not got round, for the owner:** on the NCBI Bookshelf, Alberts and others, Molecular
  Biology of the Cell (4th edition), chapter 4 (two sections on packing and on the global structure of chromosomes)
  and chapter 24 (the adaptive immune system); Janeway, Immunobiology (immunological memory; B-cell activation by
  helper T cells; self-tolerance and its loss); Frank, Immunology and Evolution of Infectious Disease (specificity
  and cross-reactivity; immunodominance, with original antigenic sin). **Immunodominance is still not covered.**

## 2. His question, answered for these two fields

He asked whether the first refuter got sources of the right scope or brushed over them. For these two fields:

- It read 30 to 60 KB of each at passages, as it said.
- **Two of the texts it was given were damaged, and nobody had seen it.** The helper's extraction of the review of
  domains (chromatin) and of the germinal-centre review (immune) dropped the start of every paragraph: about half
  of the first and two thirds of the second. The first refuter's CH7 ("this is all I read on the cold tier") came
  from the damaged file. I re-extracted both (`text-full.txt` beside each) and read them whole. The fault is in the
  XML mode of `_tools-C/strip.mjs`; **any other text taken through that mode by the other helpers should be
  checked** (a sign: a `text.txt` far smaller than its source, paragraphs that begin in mid-sentence).
- The chromatin field had no course or textbook text on its two thin items. It has now: lecture notes on the
  contact map as a measurement and on chromatin states, and textbook pages on open against closed. Still no full
  chapter of a standard textbook.
- The immune field had a teaching text and textbook pages; they were read at passages or not at all. Read in full
  they change two entries (IM2, IM7) and add six.

## 3. B5, chromatin: confirmed, corrected, added

**Confirmed.** The base order gives most locality (CH1). Two organisers work on top of it and compete (CH2). A
misplaced border does harm (CH3). Grouping shifts odds about two-fold (CH4). What is seen depends on resolution and
method (CH5). A9's count (how much co-use is not adjacent in the code map) is the count this field asks for first.

**Corrected.**
1. *"H holds one of its two organisers", the one by fixed marks.* True in kind, but the full reading changes what
   that organiser is. In the field the fixed marks do not make the grouping: without the motor, groups still form
   in every cell, at different places each time. The marks and the motor make the cut fall at the same place every
   time, at a continuous cost in fuel, and the loops are rebuilt after every division (CH2b, CH4). H's borders are
   asked to do the grouping itself. Whose limit: the design's.
2. *"H does have the answer to CH3 after the fact: a wrong split is merged" (H D4 point 5).* Half. H's test finds a
   border that parts what belongs together (reads across the separator). The harm the field names is the other
   one: things put together that then act on each other when they should not (CH3). Nothing in the lines of H I
   opened looks for that. And the field also shows that removing every border at once changed little at first
   (CH3, "against"), which fits A1: border placement is not where the weight lies.
3. *B5's use of CH5* ("a hierarchy read off a coarse co-use map can be an artefact") stands as a caution and is
   weaker than written: the texts disagree among themselves, and one of the three still calls the folding
   hierarchical. What they agree on is that the level called "the domain" is chosen by function and by method.
4. *The cold tier.* The passages file had one sentence. Read in full: closed is graded and of several kinds, marked
   on the item, the larger part (64 %), interleaved with the open part down to single items, and opened in an
   order, the neighbourhood first and then the item (CH7 to CH10). B5 says nothing of H here. From the lines I
   opened: H's ghost list and its "read at least twice" are marks of use kept per item (H D5 point 2), which is a
   true counterpart in kind of the field's marks, and more than B5 credits. What H does with them is decide, item
   by item, what to carry. It does not use them to bring forward together the items that are in the same state, and
   a pointer is "expanded only when used", one item at a time, with no opening of the neighbourhood first.
5. *"The co-access matrix is measurable."* A9 and B5 say H measures co-use by registered reads and uses it as a
   tie-breaker. Two things from CH11 and CH4: (a) H's measure is better in kind than the field's, since it records
   use, where the field's table records nearness; (b) the field's table means something only as an average over
   very many cells; in one cell the groups are "mere tendencies". H places a border from the reads of one job.
   Count first: how stable the pattern of co-reads is from job to job on one codebase.

**Added.**
6. *Most of the table can be predicted from a label per item plus the border marks* (CH12). For sessions the
   question becomes: can co-reading be predicted from the code map and a label per file? If yes, no table is
   needed; if no, the code map is the wrong base order. That is A9 again, sharpened into one count.
7. *What survives a restart is the marks, not the machine-made grouping* (CH9, CH2b). In the field, state marks
   outlast division and rebuild the grouping by state; loops are made anew each time. A window is the thing that
   does not survive; a mark in the record does.
8. *The grouping follows use at least as much as it prepares it* (CH13), and the base order itself is regrouped
   only slowly, in whole units (CH14). By the refutation's A9, H's key order (the code map) is fixed before use; its borders are then placed during the run by load, with co-reads as a tie-breaker. So the order is prepared and only the cuts follow use. (Corrected: the first version of this file said the ranges were fixed before any use.)
9. *The critical difference* (METHOD 2.2): in the nucleus everything is present and the question is who meets whom;
   the closed part is kept inside at no carrying cost the texts name. In a window every held item is paid for on
   each call (H D1, as the refutation quotes it). So "closed chromatin is the cold tier" carries over as a state
   mark on items in the record, not as a tier inside the window.

## 4. B6, the immune repertoire: confirmed, corrected, added

**Confirmed.** H prices one kind of miss, the re-read; it checks an entry's form and not its content; a single
entry is trusted; notes are merged and not improved by use. IM1 to IM9 stand as written, with two changes below.

**Corrected.**
1. *"H's rule prices a miss ... the miss the field prices ... has no term."* Sharper than that. The field's result
   is that the best allocation gives a frequent target *less* than its frequency (the square root, for harm that
   grows with waiting) and that what is already large should grow less (IM2). H selects what to carry by what the plan names and, beyond that, by frequency
   ("read at least twice") and takes the chance of need from past hits (H D5 points 2 and 9). By the field's
   result that rule leans the wrong way for anything rare whose absence is costly. (The part chosen by the plan is a choice by expected need, which is the field's own starting point; the leaning applies to the part chosen by count.) This transfer can be put as a
   determination (METHOD 2.3): it holds for sessions if a miss costs more the later it is noticed and if the carry
   budget is fixed. Both are for the designer to show. Whose limit: the design's.
2. *"Entries that hit are rewritten."* Not in place. On copies, in a closed site, with changing, multiplying and
   choosing kept apart because the changing machinery is dangerous; the first version stays; the weaker copies are
   what is kept as memory (IM7). H merges "by field into one current note, the latest value winning" (H D8 point
   7 iii): the field never lets the latest overwrite. (I read only that line of H; whether the earlier entries stay
   in its record I did not check.)
3. *"Nothing asks for a second witness."* True, with one credit and one price. Credit: "read at least twice" is a
   persistence check of two steps, which is the field's proofreading in its smallest form (IM10); H has it. It has
   no reset and no brake against many weak items at once. Price: in the field a witness costs nothing, cells being
   made by the billion; a second witness in a session is a second read by a model. The refutation did not say so.

**Added.**
4. *The field names the price of favouring what was hit before* (IM12): the old entry answers first, wins by being
   old, and blocks the learning of the right new one when the new need resembles the old. This is the field's own
   counterexample to his "local rewrites only on the keys that keep getting hit", and it bears on any design that
   carries forward what the last session used. From the refutation's account, H tells a session when an item it
   registered has changed (H D6 point 4): a guard for the same item changed, not for a like item taken for the
   same.
5. *A match that is not confirmed counts against the entry* (IM6a): the field switches such an entry off. H's carry rule prices an unneeded carry in expectation (the chance it is not needed times its size, H D5 point 9); I found no
   rule for a carried item that was read and not used.
6. *The forbidden set has to be shown where entries are made* (IM5), and the breadth of an entry follows from the
   size of that set (IM3). For sessions the forbidden set would be what a note must never contradict; nothing in
   the lines of H I opened puts it at the place where an entry is written.
7. *Three critical differences* (METHOD 2.2): the field's target fights back and a codebase does not, so part of
   the field's diversity has no reason on the session side (IM15); a hit is observed there by physics and here only
   if a program records it (A4); entries there are cheap and thrown away, here dear (IM14).

## 5. The refutation's summary lines for these two fields, as they would read after this

- Table row, chromatin: fixed borders drawn by a program, asked to do the grouping that in the field happens
  without them; marks of use kept per item (registered reads, the ghost list) but not used to group; a test for a
  border that parts what belongs together and none for what was wrongly joined; co-use read from one job.
- Table row, immune: a priced re-read, chosen by frequency where the field's optimum flattens frequency; a two-read
  persistence check; no test of content when an entry is made, no second witness, no rule for an unconfirmed match,
  no guard against the old entry that wins by age.
- "In short", item (3) (two fields keep two organisations side by side): stands for chromatin with this added, that
  the two also weaken each other. To the list of failures that come with a mechanism add CH2b's standing cost and
  IM12.

## 6. The method material

`METHOD.md` is faithful to its sources at every place I checked against the full texts (its points 2.1 to 2.5). From
the parts the first refuter did not read:
- Analogy does not confirm; at most it makes a hypothesis worth serious investigation (the survey, 5.1). Same as
  METHOD 2.1.
- Differences between source and target are material for building a concept, not only reasons against (5.2). The
  "critical differences" in the two field files are meant for that use.
- A guiding analogy can become entrenched and lead its users to "construct ... data that conform to it" (section 1).
  That warning holds for any guiding picture here, the B-tree one included.
- **Where the scope is short.** (a) The survey says its own scheme does not cover reasoning from several sources at
  once, and gives only a pointer to combining analogies of moderate strength with other evidence (2.2, 3.6.2). Our
  task has nine sources that partly disagree (in this file: the immune field says frequency should be flattened,
  the buffer-pool picture selects by frequency). The training text's rule, to reconcile conflicting findings by
  their contexts, is the only tool in the three texts I read. Five texts of the bank I did not read, one of them on weighing competing explanations, so this is not a finding about the whole bank; I did not weigh fields against each other. (b) As the first
  refuter found, nothing in the bank teaches the review of a finished design. (c) The training text is about social
  programmes; only its form "in this context, this mechanism gives this outcome" carries over.

## 7. What I am not sure of

- H beyond the lines named in section 1.
- The loop model is from reviews of 2016 to 2019, which themselves call it unproven in living cells; the
  three-compartment account of the germinal centre is one group's proposal; the article on original antigenic sin
  is an opinion piece whose examples I did not check at their sources.
- The course notes on the contact map are scribe notes and contain at least one contradiction (noted in the field
  file).
- Spend: in the state file's log, part counted and part estimated.

## 8. After the limit was raised (2026-12-02): what is still not done

The limit was raised to 9 M with three parts to finish: the method texts not yet read, the design at the places
the refutation names, and another look for teaching texts. **None of the three was done.** This session's window
was past its line (652 K read against 588 K) and the hook refuses every read, search and command; only writes to
these files pass. What changed in this file after the raise: four statements about H were corrected or softened
from what I already had (section 3 item 8; section 4 items 1 and 5) and one about the method material (section 6,
a). Every statement about H in sections 3 and 4 is still unchecked against H itself; `HAND-OVER-C.md` lists them
one by one with the lines to open, and says what a fresh session has to read for the other two parts. One of my
statements (section 3 item 4, that nothing opens the neighbourhood first) may be contradicted by a line of H that
gives a new session the pointers of its own range; it is marked there.
