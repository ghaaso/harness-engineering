# Hand-over for the designer (2026-12-02)

First written by the first refuter (session b4b0f003, Fable) when it stopped at its window line with two fields
unread. Brought up to date by the second refuter (session 8a680352, Fable), which read those two. Lines kept from
the first refuter are marked (1st); what the second refuter wrote or changed is marked (2nd).

**State in one paragraph (2nd).** The refuter's work is complete. Database engineering was read in full; the way
to combine fields was learned from its texts; all eight of the owner's fields are read and written (six at
passages by the first refuter, the blood-vessel tree and the Barnes-Hut tree in full by the second); the refutation
holds both parts. Nothing is committed. Nothing was built, run or measured. No question was put to the owner.

## What is stored where (all under `research-tree/build/units/context-tree-2/`)

| file | what it holds |
|---|---|
| `METHOD.md` (1st) | how fields are combined, as learned, with places; how the files are worked by it; narrowings |
| `FIELD-DATABASE.md` (1st) | database engineering, 40-odd mechanisms: does, rests on, cannot, place; section 0 is what the whole field stands on; section 9 is what the course material does not teach |
| `FIELD-HIPPOCAMPUS-CORTEX.md`, `FIELD-DENTATE-CA3.md`, `FIELD-CHROMATIN.md`, `FIELD-IMMUNE.md`, `FIELD-GRID-CELLS.md`, `FIELD-MUSHROOM-BODY.md` (1st) | six fields: mechanisms with places, a restatement without the field's words, what a transfer to sessions would need, and where his own wording differs from the text |
| `FIELD-CIRCULATORY-BRANCHING.md` (2nd) | the vessel tree, six mechanisms VB1 to VB6 in the same form, the scope test, "Against his wording", what the texts do not give |
| `FIELD-BARNES-HUT.md` (2nd) | the tree code, seven mechanisms BH1 to BH7 in the same form, the scope test, "Against his wording", what the texts do not give |
| `REFUTATION.md` (1st, completed by 2nd) | the short version (items 8 and 9 are 2nd); part A: thirteen points on the design against database engineering and its own figures; "What stands"; part B: the eight fields against the design (B1 to B8 are 1st; B7a and B8a, marked [2nd], hold the two fields now read); what the design declined and never considered; a table; two sections of doubts |
| `FETCH-BRIEF.md`, `FETCH-A.md` to `FETCH-D.md` (1st) | the helpers' brief and their records: every text with its URL, size and section headings by line |
| `count.mjs` | the token counter (session C's) |

Texts: `research-tree/build/teaching/context-tree/<field>-<name>/text.txt` (not committed).

## What was read, how, and by whom

| material | how |
|---|---|
| the database material (course notes 03 to 06, 08 to 10, 22 to 24, the distributed slides, the course project, both Deep Dive pages, the operating-systems chapters 21 to 23) | (1st) in full; not the buffer-pool slides (no text layer). (2nd) not read: the second refuter has it only through `FIELD-DATABASE.md` |
| the design `CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` | in full, by each refuter |
| the refuter's brief with his words, the round's state file, the method rules, `KIT-ARCH-CURRENT.md` sections 3 to 5, kit v2's section 13.3 | in full, by each refuter |
| the texts on combining fields | (1st) at passages (listed in `METHOD.md`); the notes of the kit round as a map only. (2nd) not opened; worked by `METHOD.md` |
| hippocampus and cortex; dentate gyrus and CA3; chromatin; immune repertoire; grid cells; mushroom body | (1st) at passages, 30 to 60 KB a field, listed at the head of each file. (2nd) not read; of the six field files only the chromatin one was read, as the model of the form |
| blood-vessel branching (four texts, 103 KB); Barnes-Hut (four texts, 132 KB); `FETCH-D.md` | (2nd) in full, every line; three defects of the extracted text are named at the head of the two field files |
| the design's notes file, kit v2's `ARCHITECTURE.md` beyond 13.3, the records of 14 November, the platform pages | not at all, by either; where the refutation speaks of them it quotes the design |

## Where to start (2nd)

1. His words, in `research-tree/build/briefs/CONTEXT-TREE-REFUTE-BRIEF-2026-12-02.md`. They outrank everything.
2. `METHOD.md`: a likeness between fields is a reason to look and never a proof; the test of a transfer is the
   feature the mechanism depends on in its own field.
3. `REFUTATION.md`: the short version, part A, "What stands", then part B. In B7a and B8a read "Where the transfer
   breaks" before using either field.
4. The field file of whichever function is taken up. Each ends with "Against his wording".

## His wording against the texts, at a glance

(1st) His wording differs from the texts in four places; each field file has a section "Against his wording". The
differences matter for a design: the two readings of the grid code give different things; cross-reactivity is
coverage, not the false positive; the genome's base order still does most of the work; "drops the rest" was not
found in the passages read.

(2nd) Two more fields, six more places:
- Vessels. The number of daughters per branch is the same at every level in the model read; what changes is the
  size of a daughter against its parent. Equal cross-section belongs to the large vessels and its reason is the
  pulse wave, not drag; drag governs the small vessels, under the cube rule, where cross-section grows. A branch's
  size follows from the load through it, and the smallest unit is fixed first.
- Barnes-Hut. The method as first made does not look at error: it compares size over distance with a fixed angle,
  and its worst case is unbounded. The form he describes is the later, corrected one. A summary is not
  error-bounded by itself: the bound needs more stored numbers about the content, a law of how influence falls
  with distance, and an answer that is a sum.

## Worth doing by the designer

(1st) Read the passages skipped in the six fields (each file lists them). The ones that bear most: how sparseness
is kept steady in the mushroom body (his "retuned as the workload shifts" is not confirmed); the derived ratio
between grid scales; antigen discrimination by thresholds and proofreading; how a region moves between open and
closed chromatin.

(2nd) The counts that B7a and B8a name as "count first", none of them made: what one crossing of each tier of the
store costs; each tier's share of a call's tokens; what one act on one place needs in front of it. And one check
neither refuter made: A8, on how far "no pruning in place" is the platform's own limit, needs the saved platform
pages.

## Gaps in the fetched material

(1st, as the helpers reported them, not checked by the first refuter)
- Mushroom body: the paper that reads the circuit as similarity-preserving hashing was stopped by a bot check and
  is not on disk; the fuller review of the output stage was replaced by a shorter one.
- Grid cells: the paper on the code as error-correcting has no open copy.
- Immune: nothing on immunodominance or original antigenic sin; no open copy of the classic physicists' review.
- Chromatin: no dedicated text on the contact map as a measurement or on switching between open and closed.
- Several `text.txt` files are not valid UTF-8 and have very long lines; read them by small line ranges.

(2nd, checked while reading)
- Vessels: no table of the tiers (number, radius, total cross-section, speed, pressure at each), only end-to-end
  ratios and shares of resistance; no measurements at real junctions; the two original papers on minimum work not
  had, their derivation is in the review; the local rule in words only. The helper's record names two more texts
  it fetched and did not store (a tier-by-tier teaching text, a paper on junction exponents).
- Barnes-Hut: the original paper, its author's guide and the paper on the failure of the simple opening rule not
  had; the failure is stated by its authors in the 1993 paper read. Nothing on updating a tree against rebuilding
  it; individual time steps are named and not taught.
- The line-folded reading copies made for the eight texts were in the second refuter's scratch folder and are not
  kept; folding at about 200 characters makes every `text.txt` readable in one call.

## What we are not sure of

(1st)
- Everything in part B is "worth investigating", by the method's own rule. No field shows the design wrong.
- A8 (how far "no pruning in place" is the platform's own limit) needs the platform pages; I did not read them.

(2nd)
- The first refuter's doubt about the vessel field (a point from prior knowledge) is settled: the source confirms
  it (field file, VB5 and "Against his wording").
- I did not check part A or B1 to B6 against their sources; `REFUTATION.md`, in its last section, lists what I
  built on and how each was checked.
- In B7a the list of the store's tiers is my reading of the design, and nothing was counted. In B8a one point is
  my own inference and is marked.

## Window and spend, for whoever plans the next session

- (1st) The database material alone took the window to 372 K: the distributed slides are 3,655 short lines of
  slide animation; the notes of lecture 24 hold the same content in 93 lines. The design is about 55 K tokens.
- (1st) That session's hook gave a hard line between 654 K and 669 K (it moves). Reads are refused past it; writes
  to these files pass.
- (2nd) A fresh session that read the brief, the state file, this hand-over, the method, the refutation, the
  design, two field files and the eight texts (235 KB) stood at 305 K. The designer will read more than that: all
  nine field files, the refutation and the design come to about 115 K tokens before any source text is opened.
- Spend: both refuters' figures are in the log of `research-tree/build/CONTEXT-TREE-ROUND2-STATE.md`.
