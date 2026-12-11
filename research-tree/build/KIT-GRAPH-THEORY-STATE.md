# Graph theory for the positions design: reading and recheck (state)

Opened 2026-12-10 by the landing session of the positions solution (now on Opus, 400 K window), on the owner's
"Yes, read it all". Brief: `research-tree/build/briefs/KIT-GRAPH-THEORY-READING.md`. The reading session adds its
`Session <first 8 characters>` line below when it starts.

Cap 15 M tokens

Session 957c9508 (the reading session: kind analyse, model Fable, limit 13 M; started 10 Dec 12:56 UTC, its first
turn of a few tool calls ran on Opus and read only the brief and this file; on Fable from 13:02)

## His words (verbatim, 10 December 2026; they outrank the brief)

After the positions page was published:

> are you sure the particular kind you mentioned is the most optimized for this usecase and we cant do better?

Then, while that was being answered:

> not just against alternatives, what if you missed things. Have you read thorugh graphoptimzations and partitioningh
> learning resrouces and theory?

The question put to him: "Read graph partitioning and optimisation theory in full, then recheck the design (cap 15 M
tokens)?" His answer:

> Yes, read it all

After the reading session reported that its window line was reached, with the recheck, the notes and the page staged
and the two program-analysis texts unread (10 December 2026, typed in that session):

> start a fresh session to land the staged files and do whatevers left or missed

On that word the reading session started one fresh session (kind analyse, model Opus) for the landing, the two unread
texts and the slides on communities. It adds its own `Session` line below the reading session's.

Session f7fa4647 (the landing and remaining-reading session: kind analyse, model Opus, 400 K window, limit 4 M;
started 10 Dec about 13:58 UTC on the reading session's start)

## Why a fresh session

This session runs on Opus with a 400 K window, about 235 K used at the start, its guard's line near 330 K. The
material is about 400 to 500 K tokens and has to be read by the session that rechecks the design (CLAUDE.md rule 9).
Fable holds 1 M; the tier routes allow analyse on Fable for a session that must hold several fields and their teaching
texts in one window.

## Meter

| read at (UTC) | five-hour | weekly, all | weekly, Fable | by |
|---|---|---|---|---|
| 10 Dec 12:55 (reset 17:30 less 4 h 35 min) | 1 % | 18 % | 26 % | the landing session, before the start |
| 10 Dec 13:03 (reset 17:30) | 1 % | 18 % | 26 % | session 957c9508 at its start on Fable; window 95 K of 1 M. Note: its first turn (12:56 to about 12:58) ran on Opus |
| 10 Dec 13:58 (reset 17:30) | 7 % | 20 % | 28 % | session f7fa4647 at its start on Opus; window 117 K of 400 K |
| 10 Dec 14:05 (reset 17:30) | 8 % | 20 % | 28 % | session f7fa4647 at its end; window 282 K of 400 K. Its spend, estimated (not counted) as about 43 requests times a window that grew from 117 K to 282 K: about 8.5 M tokens, nearly all cached re-reads; **over its 4 M limit**, which it did not track while working |
| 10 Dec 14:07 (reset 17:30) | 8 % | 20 % | 28 % | the starting session (Opus) after both reported. **Counted** from the two transcripts, per message id (input, cache reads, cache writes, output): session 957c9508 12.25 M in 30 requests (2 on Opus, 28 on Fable), within its 13 M limit; session f7fa4647 9.42 M in 46 requests on Opus, against its 4 M limit. Together **21.7 M against the cap of 15 M**: over by about 6.7 M, nearly all cached re-reads. Checked by the starting session: the recheck's form check prints ok and ends DONE; the notes and the recheck are in place; the published page matches the recheck; nothing committed, branch unchanged. Slides 2 on communities still incomplete on disk (its four byte-range parts stopped short) |

## Where it stands

| item | state | where |
|---|---|---|
| the brief | written | `research-tree/build/briefs/KIT-GRAPH-THEORY-READING.md` |
| the reading session | started 10 Dec 12:56 UTC (kind analyse, limit 13 M). The app started it on Opus (it would not apply a model above the starting session's); its first turn was stopped within seconds, the model set to Fable, and the brief resumed at 13:02 on Fable | session 957c9508 |
| the learning notes | **landed** by session f7fa4647 (same bytes as the staged copy) | `docs/program/learning/MECHANISMS-GRAPH-THEORY.md` (the staged copy stays in `handover/` as the record) |
| the recheck | **landed** by session f7fa4647 (same bytes), then form mended: section 4's heading names the graph of decisions; a section 5 "Consistency across the decisions" was added (it restates what the blocks say of each other) and the former 5 and 6 renumbered 6 and 7. Form check: **ok** | `docs/program/hypotheses/KIT-POSITIONS-RECHECK-2026-12-10.md` |
| the owner's page | red box and footer changed by session f7fa4647 to what is now true; looked at once in the app's own browser at 1870 px (no sideways overflow, both drawings 493 by 230, the red box whole; the pane was too small for a readable picture, so the layout was measured); no hidden Edge was used. **Published privately**: https://claude.ai/artifact/HRnAw7ghRqRPS9TG58V5gd | `research-tree/build/units/kit-graph-theory/handover/page.html` |
| the two program-analysis texts | **read** by session f7fa4647 itself, in full for the parts named (rows `spa` and `nielson-b` below); notes sections 7 and 8; recheck section 8 with D172 and D173, section 9 on consistency; section 7 corrected; form check **ok** | `docs/program/learning/MECHANISMS-GRAPH-THEORY.md`, `docs/program/hypotheses/KIT-POSITIONS-RECHECK-2026-12-10.md` |
| the slides on communities | **not read**: slides 1 fetched whole (6,505,472 bytes, `mmds10/slides1.full.pdf`, begins `%PDF-`, ends `%%EOF`). Slides 2 is **still short**: the resume ended with `slides2.full.pdf` at 6,561,567 of 7,086,427 bytes (524,860 missing from the middle, at least one byte range came back incomplete, though the file ends in `%%EOF`); fetch it again by byte ranges, checking each part's size before joining. Left for a fresh session: this session's window passed its line | `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/mmds10/` |

## Staged, and how it is landed (for a fresh session; mechanical except step 6)

Session 957c9508 stopped at its window line (10 Dec, about 14:40 UTC). Nothing was committed, no branch was changed,
no helper read anything. It could not read the meter at the end (the guard refuses that call too).

1. Read `docs/program/learning/MECHANISMS-NEURAL.md` and `docs/program/learning/MECHANISMS-DATA.md` with the Read tool
   in full (the hypothesis gate asks for it before a file is written under `docs/program/hypotheses/`). The reading
   session did **not** read them; the recheck says so and rests no block on them.
2. Copy the staged recheck and the staged notes to their places, same bytes, as separate calls (the earlier landing
   found that a chained copy and check is refused).
3. `node tools/check-hypothesis.mjs docs/program/hypotheses/KIT-POSITIONS-RECHECK-2026-12-10.md` must print ok. The
   file was written to the form of the positions hypothesis without the checker at hand: mend form faults only (a
   label, a reference), change no reasoning. Its last line stays `DONE`.
4. Open `page.html` once in a browser shot (the memory note on local page build has the recipe; close the hidden
   Edge by its profile folder after). Its picture is two small drawings with their words outside the drawing; mend
   layout only. Then the Artifact tool's quickstart, publish privately, put the link here.
5. Read the meter and add a row; set the rows above to landed.
6. Not mechanical, and for a session that designs (rule 9), not for the landing: read chapter 10 and chapter 11 of
   the static-analysis book and the tutorial on effects (about 30 K tokens of text together), and say what they
   add to the design's rule on links and on what is exact. The recheck leaves both unexamined on that side.
7. The slides on communities finished downloading after the reading stopped (`mmds10`); they were not read.

## Checkpoint of session f7fa4647 (written at about 255 K of its 400 K window, its guard's hard line 308 K; 10 Dec)

Done: both staged files landed (same bytes); the recheck's form mended and the check prints ok. Read by this session
itself, whole: the static-analysis book's chapters 10 and 11 (lines 6255 to 8142) and the effects tutorial (1,157
lines); both learning files on models and data (the gate's precondition). Notes sections 7 (calls and pointers) and 8
(effects) written into the landed notes, and their section 6 corrected. The slides on communities were cut short at
4,677,296 and 4,782,351 bytes; a byte-range resume of the rest was started in the background (script in this
session's scratchpad), outcome not yet seen.

Next in this session, in order: the recheck's addendum (two blocks from D172: sound resolution of calls and writes
the index leaves open; the body's effect as part of its outline, with polymorphism for hubs), its section 7
corrected, the form check; then the page (red box and footer), one shot, publish. **The slides will not fit in this
window** (13 MB of slides; the reading would pass the hard line): unless this session reaches them, they are for a
fresh session (kind analyse, Opus): check `%PDF-` and the full sizes of `mmds10/slides1.full.pdf` and
`slides2.full.pdf` (or fetch again by byte ranges), `pdftotext -layout`, read them, add notes section 9 and, only if
they bear on a decision, a block from the next free number.

## Checkpoint of session 957c9508 (written at about 545 K of its window, 10 Dec about 14:10 UTC)

The reading of the partitioning and optimisation texts is done. The two program-analysis texts were **not** read:
the step that was to read them, together with the two older learning files the hypothesis gate asks for, was refused
by the window guard (context 676 K against a line that had moved down to 578 K, because the reads were large). From
there only hand-over writes passed, so the recheck, the notes and the page were written as staged files (section
"Staged, and how it is landed" below). The list that follows was the outline; the staged recheck is its worked form.

What the reading turned up, to be set out and sourced in the recheck (each still to be checked against the texts
when written):

1. The count's headline (largest connected piece, bound 1 over its share) is the final design's measure. The positions
   design orders one-way reads and makes only rings islands, so its bound is work over the heaviest chain (the
   scheduling law). For the same links that bound is never below 1/h; the count's own chain figures were not turned
   into it.
2. The argument against a line is an argument about bandwidth. A line with a carried set (a path decomposition) holds
   a hub at width 1; the exact form of "like the genome" is the width of a path or tree decomposition, and the template
   is the carried set.
3. A ring need not be one hand's island: a smallest set of places whose promises are pinned first (a feedback set)
   opens it; at the kit's sizes it can be found exactly.
4. For large jobs one template is the serial part; a tree of separators (nested dissection, the elimination tree)
   gives templates at several levels, each entry at the lowest node that covers its readers.
5. Any grouping of places (packing, one hand) must keep the graph of groups free of cycles.
6. The test side is a colouring problem; one broad test stops all batching; broad tests are to be treated apart.
7. Links not yet resolved matter only where they bridge pieces; bridges and cut places are found in linear time.
8. What crosses a cut is to be weighed as a shared item times the number of pieces that read it (the hypergraph
   measure), not as a count of links; grouping by shared text is that problem, and matching-based merging fails on hubs.
9. To be named as measurements, not run: the weighted chain bound on the count's 900 changes; the design's own rule
   (signature changed, types by field); the share of places that need a template entry; places reached per test.

## Sources fetched (the reading session fills this: folder, what, address, bytes, read, why the scope fits)

All in `C:/Users/User/Documents/projects/research-runs/kit-graph-theory-2026-12-10/` unless the folder says `kit-positions`
(the earlier downloads). Line numbers are those of the plain copies (`text.txt`, and `read.txt` with the padding squeezed
out, same lines). "Read" means read by session 957c9508 itself, in its own window.

| folder | what | address | bytes | read | why the scope fits |
|---|---|---|---|---|---|
| kit-positions `cs267-18`, `-19`, `-20` | Berkeley CS267 (Demmel), notes on graph partitioning, part 1, the 1995 lecture, part 2 | people.eecs.berkeley.edu/~demmel/cs267/lecture18/ , 19/ , 20/ | 42,749; 9,092; 62,981 | all three whole (812, 172 and 1,294 lines), part 2 now from its first line | a course's whole treatment of cutting a graph: separators, geometric, breadth-first, Kernighan and Lin, spectral, multilevel |
| `buluc` | Buluç, Meyerhenke, Safro, Sanders, Schulz, "Recent Advances in Graph Partitioning" (survey chapter) | arxiv.org/pdf/1311.3144 | 617,203 | lines 1 to 1376: every section; the list of references not | the field's own survey: objectives, hardness, every family of method, parallel partitioning, mapping, repartitioning |
| `catalyurek` | Çatalyürek and ten others, "More Recent Advances in (Hyper)Graph Partitioning" (survey) | arxiv.org/pdf/2205.13202 | 1,769,747 | lines 1 to 1481 and 1855 to 2012: sections 1 to 6.1, 7, 8. Not read: 6.2 to 6.4 (partitioners on distributed memory, on graphics cards, on other hardware), the references | hypergraphs, streaming, repartitioning, directed acyclic partitioning, objectives, parallel refinement |
| `trevisan` | Trevisan, "Lecture Notes on Graph Partitioning, Expanders and Spectral Methods" | lucatrevisan.github.io/books/expanders-2016.pdf | 894,494 | lines 476 to 3725: chapters 2 to 11 whole, chapter 12 to the statement of the relaxation. Not read: chapter 1 (linear algebra), the proofs of chapters 13 to 15, chapters 16 to 22 (building expanders, counting) | the theory of cuts: expansion, the spectral bounds and their proofs, cuts into k parts, sparsest cut and its two relaxations |
| `erickson` | Erickson, "Algorithms" (the book, open licence; the author's site answered with a bot check, the copy is the Internet Archive's) | archive.org/download/Algorithms-Jeff-Erickson/Algorithms-JeffE.pdf | 25,096,108 | lines 11824 to 13389 (chapter 6, depth-first search, with its exercises), 17008 to 18287 (chapter 10, flows and cuts), 18288 to 19451 (chapter 11, applications). Not read: the other chapters | order, strong components, cut vertices, flows, minimum cuts, vertex cuts, path covers, closures |
| `wshmoys` | Williamson and Shmoys, "The Design of Approximation Algorithms" (the authors' web edition) | www.designofapproxalgs.com/book.pdf | 2,395,493 | lines 2285 to 2484 (section 2.3), 3360 to 3381 (exercise 2.3), 10126 to 10405 (7.2), 12187 to 13252 (8.1 to 8.4), 13840 to 14242 (8.7). Not read: the rest | scheduling on machines with and without precedence, feedback vertex sets, multiway cut, multicut, balanced cut, arrangement on a line |
| `cygan` | Cygan and seven others, "Parameterized Algorithms" (the authors' copy) | www.mimuw.edu.pl/~malcin/book/parameterized-algorithms.pdf | 6,539,555 | lines 4142 to 4301 (3.3, to the middle of one proof), 6123 to 6252 (4.3, 4.3.1), 10675 to 11551 (7.1, 7.2, 7.3.1), 12662 to 13558 (7.5, 7.6), 18180 to 18609 (8.5, 8.6). Not read: 7.3.2 to 7.4, 7.7 to 7.9 and the rest | tree and path decompositions and their equal forms, balanced separators, breaking cycles in undirected and directed graphs |
| `acar` | Blelloch and co-authors (Carnegie Mellon), notes "Introduction to Parallel Algorithms" (the file name on the site is parallel.pdf) | www.cs.cmu.edu/~guyb/paralg/paralg/parallel.pdf | 964,926 | lines 114 to 590 (sections 2, 3), 1301 to 1860 (section 6), 2825 to 3081 (section 8). Not read: sections 4, 5, 7 | work, span, greedy and work-stealing schedules with their proofs; independent sets and decompositions in parallel |
| `pothen` | Pothen and Toledo, "Elimination Structures in Scientific Computing" (handbook chapter; the Tel Aviv address did not connect, this is the co-author's copy) | www.cs.purdue.edu/homes/apothen/Papers/elimination-DS2004.pdf | 299,818 | lines 1 to 1302 (sections 1.1 to 1.5.2). Not read: the last pages and the references | elimination trees, chordal graphs and clique trees, what orders a parallel factorisation |
| `demmel-sparse` | Berkeley CS267, notes for lecture 27, sparse Gaussian elimination (unfinished in places) | people.eecs.berkeley.edu/~demmel/cs267/lectureSparseLU/lectureSparseLU1.html | 29,675 | whole (504 lines) | the elimination tree as the source of parallelism; nested dissection against the natural order |
| `bindel` | Bindel, Cornell CS 6210, lecture notes of 15 September 2022 | cs.cornell.edu/courses/cs6210/2022fa/lec/2022-09-15.pdf | 65,713 | whole (371 lines) | band solvers, trees, nested dissection and its cost |
| `edelman` | MIT 18.337, lecture 5, sparse linear algebra | courses.csail.mit.edu/18.337/2005/book/Lecture_05-Sparse_Linear_Algebra.pdf | 407,045 | not read | (fetched as a second text on the same subject; the three above covered it) |
| `mmds10` | Mining of Massive Datasets, chapter 10, and the authors' two sets of slides for it | infolab.stanford.edu/~ullman/mmds/ch10.pdf (no connection on three addresses); www.mmds.org/mmds/v2.1/ch10-graphs1.pdf , -graphs2.pdf | slides 6,505,472 and 7,086,427, of which 1,245,127 and 1,288,927 arrived | not read: the chapter was not had, the slides arrived cut short and do not open. Session f7fa4647 found 4,677,296 and 4,782,351 bytes on disk and resumed the rest by byte ranges: slides 1 whole at `slides1.full.pdf`; slides 2 still arriving at its end. Not read by it (window line) | communities in graphs. What this session has on the subject is what the two surveys and Trevisan's chapters 7 to 9 say |
| kit-positions `spa` (plain copy `spa.read.txt` in this folder) | Møller and Schwartzbach, "Static Program Analysis" | cs.au.dk/~amoeller/spa/spa.pdf | 1,269,216 | **read by session f7fa4647**: lines 6255 to 8142 (chapter 10, control flow analysis; chapter 11, pointer analysis, to the start of chapter 12). Not read: the other chapters, among them 8 and 12 on which these lean. Session 957c9508 did not read it (the window guard refused) | a textbook's whole chapters on which function a call reaches where types do not say and on what a pointer may reach |
| kit-positions `nielson-b` (plain copy `nielson.read.txt` in this folder) | Nielson and Nielson, "Type and Effect Systems" | (as fetched by the earlier session) | 190,639 | **read by session f7fa4647**: whole (1,157 lines of the copy). Session 957c9508 did not read it | a tutorial over the whole of type and effect systems: annotations, effects, regions, polymorphism, behaviours, inference |
