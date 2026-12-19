# Build specification: the 15 open points of the model build, closed (2026-12-02)

Standing: a specification in the hypothesis form, for the owner to see and pass together with the card design
(`COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md`) before any build unit starts (CLAUDE.md rule 9). Written by the session of
stage P item P4 (Fable, kind analyse; brief `research-tree/build/briefs/MODEL-BUILD-SPEC.md`). His words, verbatim, are
in `research-tree/build/MODEL-BUILD-STATE.md` and `research-tree/build/DATA-CONTRACT-STATE.md`; they outrank this file.
Nothing was installed, downloaded, trained or run for it, and no other file was changed.

Not reached by a graph of thoughts: one designer read the record, the eight learning files and the five design files in
full and closed each point once from them; no thoughts were scored or combined as records.

## Names used here

- The five designs, with line numbers as the inventory gives them: **CP** the card design of 2 Dec; **PD** the pipeline
  design of 1 Dec; **DC** the data contract v0.3; **GTH** the hybrid of 30 Nov; **MH** the model hypothesis of 26 Nov.
  The search record behind MH is cited by the names of its thought files (C1.r1, C3.r1, F1.r1, A1.c.1 and so on, in
  `docs/program/hypotheses/search-model/thoughts/`).
- Learning entries: `N x.y` and `D x.y` as everywhere; **G** x.y is `MECHANISMS-GPU-TRAINING.md`; **RK** x.y is
  `MECHANISMS-RANKING.md`; **CAL** x.y is `MECHANISMS-CALIBRATION.md` (CAL point k is point k of its section 9);
  **I** x.y is `MECHANISMS-INTERVALS.md`.
- M1 to M15 are this file's decisions, numbered as the 15 points of `research-tree/build/model-build/facts/INVENTORY.md`
  part B. Units (mb-ROWS and so on) are the rows of `research-tree/build/MODEL-BUILD-ORCH.md` section 3.
- Order of authority used for every decision: his words; then the later design where it says it changes an earlier one
  (CP is the latest); then a mechanism in a learning entry; then a number our own record measured. Where none decides,
  the block names the measurement that does, where in the plan it is taken, and the value the build uses until then.
- What a builder still decides alone: names, file layout, code structure. Nothing that changes an input, a label, a
  loss, a weight, a split or a measure.

## The answer in short

1. **Columns.** One table for the linear stage, the trees arm, the hybrid's starting state and the floor: nine blocks,
   every index set fixed here, with the values our old code measured where they exist. Its width is a count.
2. **Merge and folds.** The pipeline's shortlists are cut by a merge fitted on the merge-fit group, which needs no
   folds. The graph family's first stage is cross-fitted in 5 folds of whole clusters. Both are aimed at right files
   inside the list the next stage reads.
3. **Model B** is the hybrid with attention between two candidate files masked and nothing else changed. It trains on
   all the data.
4. **The graph family's reader** takes the same per-span yes-or-no loss, recipe and code as the pipeline's reader.
5. **Two readers** train on the same lists, the same content and the same order; one content budget; example counts
   computed from the measured speed; compared at equal examples and at equal seconds.
6. **Speed and spanning.** Planned at 4 times, measured in the first 20 minutes, nothing spans cards. Batch and rate
   come from our record or the publisher's recipe, with one stability check on the PC.
7. **Arms.** The card design's seven, the quarter reference they are read against, and each arm's prediction written
   here before any run.
8. **Unit.** The pipeline ranks spans, the graph family files. One rule takes labelled lines to any unit through line
   ranges at the question's own commit. Added files are reported, not ranked.
9. **Groups.** Five. The calibration group is split in two. The validation sample, the weights, the interval and a
   corrected more-hours rule are fixed here.
10. **Top 16** of the linear first stage, for training and checkpoints; at 7:30 the family is also read with the
    hybrid's top 16.
11. **The hybrid.** One question token, 200 files, up to 99 commits; sums divided by one constant per repository and
    relation, never by a file's own degree; gate, bias and read-out fixed.
12. **Calibration.** One cost table and one decision; the shift's direction fixed; its level taken from a separate
    half; repositories as its units; C = 1,900 with the mean's cut beside it; MAPIE not installed.
13. **Negatives.** Every sampled wrong answer keeps its probability and is weighted back. "Soon after" is the
    contract's own measured gap. A question's own files and guarded files are never negatives.
14. **Libraries.** The image's versions as read on 2 Dec; 18 wheels, 64,233,683 bytes; the established trainer and
    cached loss; typed sums with sum aggregation.
15. **Fixture and dates.** A stand-in in the contract's own column names; `test_from` 2025-06-11 only after one read of
    the weights' file history, 2026-04-17 until then.

## Shortfalls and limits, said first

- **Nothing here is measured.** Each block lists its counts; "What stays to be measured" collects them with the value
  used until then.
- **The column table was not where the designs point.** MH 509 and the brief name the T3 report; it holds eight
  measurements and no column list. The definitions were taken from the search record's thoughts, which leave "a few"
  exponents, "a bank" of decay lengths and restart rates open. M1 fixes them from the values our old code ran, and
  from counts where it has none.
- **Four rules of the card design are corrected here, in this file only** (its file is not touched, so that his pass
  is of one text each): which repositories are encoded again at 3:40 (M2); what the graph family's reader reads at a
  checkpoint (M10); the more-hours rule (M9); the calibration step (M12). The last two follow faults that the learning
  sprints of 2 Dec found.
- **Not built in this block, and said:** MH's folder slots for added files, its read-out parts per kind of question
  (at their zero fallback), its bulk and bot splits of the history bank, its double-removal arm, the outcome log and
  the shift that follows one repository's own tasks.
- **The interval lacks one term** unless the corpus states two numbers of its draw (M9).
- **Read in part or pointed at, not copied:** MH's ledger (lines 56 to 465) only through eleven thought files; the
  earlier one-model design only in its first-stage block; three values that live in code of our record (the merge's
  settings, the retriever's temperature and rate, the rank-fusion constant) are named by file, for the builder to read.
- **No gate refused a call** while this was written.

## The graph of decisions

M8 (the unit and the labels) and M9 (the groups, the weights, the interval) come first: every other block reads them.
M1 (the columns) feeds M2 (merge and folds), M3 and M11 (the graph models) and M13 (negatives). M2 fixes the lists
that M5 (the readers) and M10 (the top 16) read. M4 and M5 give M12 (calibration) its inputs. M3 and M11 give M7 (the
arms) its switches. M6 (speed, batch, rate) and M14 (libraries) bind every training unit. M15 (fixture and dates)
comes before the first unit.

### M1. The exact columns, the kinds of link and the floor

**Depends on.** Open point 1. CP 109 and 269 need "exact columns for both families"; MH 496-500 gives categories
only; MH 509 points at a report with no column table; DC 314 leaves features to Player 2. The definitions are in
thoughts C1.r1, C3.r1, A1.c.1, A3.c.1, A4.c.1, A5.c.1, A5.c.3, A6.c.1 and A7.c.1, which leave exponents, decay
lengths, restart rates and an indicator "n_e <= k" without values. Folded in, because they are columns of the same
table: the eight plain baselines (inventory C45, C46: seven defined by name only), the decay of channel H (C14), the
list of link kinds (C07) and the offsets (C39).

**Alternatives.** (a) Each builder writes columns from MH's categories. (b) Model A's pair record alone (C3.r1). (c)
Model B's columns alone (C1.r1). (d) One table that is the union of (b) and (c), in named blocks, every index set
fixed here, read by the linear stage, the trees arm, the hybrid's starting state and the floor.

**Ruled out.** (a): two builders would write two tables, and "linear against trees on the same columns" (CP 274-275)
would compare tables, not learners. (b) and (c) alone: MH's own rule is one record with two readers of it (MH 808-810),
and F1.r1 stores "the union of both designs' exact columns" once. A column set found by trying subsets is a sweep
(rule 9); the block-removal arm reads each block instead.

**Choice.** (d). One row per question and candidate file; a candidate is every file in the tree at `base_commit`
after the question's patch. Everything is computed from git at `base_commit` plus the patch and from the question
text, as of `asked_at` (DC section 4). No table of Player 1 other than the question's own row is read.

Terms. An *event* is a commit reachable from `base_commit` that is not a merge commit. Its size n is the number of
paths it touches (a rename counts once; rename detection as M15 fixes it). Its age in days is `asked_at` minus its
committer time, never below zero; its age in events is the number of later events. A repository's *pace* is its
events per day before `asked_at`. *Start sets* are weighted sets of files: "in the change" (the patch's files, weight
1); "named in the text" (a path in the text that resolves to a file, weight 1; an identifier defined in m files gives
each 1/m); "in the trace" (files of resolved frames, weight 1, with the frame's depth). The *canonical kernel* is the
counting form our record measured as best: weight 1/n times 0.5 to the power (age in days / 365), the arm INV365 of
`research-tree/build/runbig/card/d4/d4lib.py`. PD 228's "one over the commit's other files" is replaced by this
measured 1/n, as C3.r1 already did.

Link kinds, written by the stores unit: import resolved, name matched but unresolved, use, test by import, test by
name, each stored with its direction (so ten directed kinds); folder sibling and joint change, both symmetric. A file
is a test by the pattern rule of `research-tree/build/improve/code/U4/u4lib.py` (`is_test`, `core`), the one such
rule our record has run.

| block | columns (once per start kind unless said) | count before forms |
|---|---|---|
| A, the bank | sum over start files and joint events of w(n) x 0.5^(age/h); w is 1, n^(-1/2), 1/n, or 1 for events of at most 50 files and 0 otherwise (the old data's own filter, kept as a column); h is none, 7, 30, 90, 180 or 365 days (the list our old code ran), and the five finite ones again on the event clock (h times the pace) | 3 x 44 = 132 |
| B, the canonical kernel's variants | its maximum over start files; the number of start files with a joint event; the sum over the candidate's own total and over the start file's own total; the age of the last joint event (days, events); events that hold the candidate and two or more start files; the sum split by what the event did to the candidate (modified, added, renamed, deleted); order: the candidate's later changes, each weighted by 0.5^(days since the start file's last earlier change / 7), and the same with the roles swapped | 3 x 13 = 39 |
| C, the lag curve | the two columns of A5.c.3 (the summed curve and its value at the last joint lag), lags in buckets that double (1, 2-3, 4-7, up to 1,024 events and over); the prior curve is the pooled curve of the training group and the prior's strength is its maximum-likelihood value there | 3 x 2 = 6 |
| D, typed paths | for every path of one link (12 kinds) or two links (144 pairs) from a start kind: the number of paths; the same with each middle file weighted one over its degree in the second kind; the number of distinct start files. Joint-change links carry the canonical kernel. A type whose columns are zero on every training row is dropped | at most 468 x 3 |
| E, reach | a restarted walk from the start set (restart 0.15, 30 steps: `arm_ppr` of the same d4lib) over four groups of links (code links both ways; joint change at canonical weights; the folder tree; all); its mass over the file's stationary mass; hops to the nearest start file, per group | 3 x 12 = 36 |
| F, echo | the 20 earlier events whose message is nearest to the question vote for their files, each vote similarity x 1/n x 0.5^(age/365); once with BM25, once with the frozen base encoder's cosine | 2 |
| G, text and names | best span BM25; BM25 of the path; identifiers of the question that the file defines; paths in the question that resolve to it; named weight; trace flag; smallest frame depth; maximum and top-3 mean cosine of the question (its first 512 tokens) against the file's span vectors from the frozen base encoder | 9 |
| H, the file alone | degree per link kind and direction (12); its own canonical change sum and raw change count; age since creation and since its last change (days, events); size in tokens; test flag; folder depth; "its language is the repository's main one"; "it has definitions"; return probabilities of a random walk on the code links after 2, 3, 4 and 5 steps | 27 |
| R, the repository | files alive, events, pace, median event size, days of history (one value per question) | 5 |

Forms. Every amount enters three ways (A1.c.1, C3.r1): log(1 + x); its percentile among this question's candidates;
x over the largest value among them. Flags enter as they are. A value that does not exist (the age of a file never
changed, a cosine with no vector) sets a flag of its own and is never a zero. Rows are stored as 8-bit codes per
column, bin edges fitted on the training group only (F1.r1). The columns unit writes the manifest (name, block, form
of every column) and asserts its count.

The floor (C45, C46), each one column or one order read from the same stores: (1) counting: block A's canonical
column for the question's own start kind; (2) recently changed: age since the last change, newest first; (3) same
folder: tree distance between folders to the nearest start file, as `FOLDER_DIST` of u4lib; (4) import neighbours:
resolved import links with a start file, either direction; (5) text search: best span BM25; (6) named files: named
weight; (7) trace files: smallest frame depth, innermost first; (8) frozen similarity: maximum cosine. Ties are broken
by one pseudo-random key per question and file, the same key for every baseline and every model.

The offset b of a score "baseline plus a learned part" (MH 646, A7.c.1), in a form that keeps the baseline's order:
for a change, log(1 + baseline 1); for task words, log(1 + baseline 5), and a named file gets the question's largest
such value plus its named weight on top (named files first, then words); for an error, 1 + 1/depth for a trace file
and 0 otherwise.

Channel H of the pipeline (C14) is the canonical kernel from the named files and from the top five files of E, L and
S fused by rank with the constant that `docs/program/hypotheses/one-model/counts/count4.mjs` used (PD 226-229).
Channel P is block F's vote (C16).

**Why.** A count the model is handed cannot be lost while learning, and a mean or a softmax cannot rebuild it (N 9.5).
A hand-built table loses what it did not foresee (D 9.2), so the table is the union and each block has a removal arm.
Amounts relative to the question's own candidates are what a new repository shares with the training ones (N 7.1); a
tree cannot go past the range it saw (D 8.1). A baseline has to be the form that was measured, or beating it says
nothing (D 7.2), so the kernel, the half-lives and the walk are the old code's. No column names a file or a repository
(N 9.10). MH's bulk and bot splits are left out because those flags are columns of Player 1's tables, which the
pipeline does not read at use (DC section 1); what they would carry reaches the bank as the size weights. Three values
have no measurement behind them and bring no new number in: the order columns reuse the bank's shortest half-life;
the return steps 2 to 5 are where the learning entry's own example tells a triangle from a four-cycle (N 9.10, N 10.4);
one restart rate is the one that was run.

**Rests on.** N 9.5; N 9.10; N 7.1; N 10.4; N 2.2; D 5.3; D 6.4; D 7.2; D 8.1; D 9.2; D 9.4; record:
docs/program/hypotheses/search-model/thoughts/C3.r1.md; record:
docs/program/hypotheses/search-model/thoughts/C1.r1.md; record:
docs/program/hypotheses/search-model/thoughts/A4.c.1.md; record: research-tree/build/runbig/card/d4/d4lib.py; record:
research-tree/build/improve/code/U4/u4lib.py; assumption (the order columns' gap, the return steps, one restart
rate); count first: on the training group, the path types with support, which fixes the table's width and the rows'
size on disk; count first: on the pilot, the ages of last joint changes in days and in events (if the bank does not
span their 5th to 95th percentile, half-lives are added at the same spacing, none removed); count first: on the pilot,
the hops from start files to right files that lie beyond two links (if their median is above 6, a second restart rate
of one over that median plus one is added).

**Refuted if.** On the PC's first-stage fits (CP M5, item 5): the trees without a block score inside the interval of
the trees with it, for every block but the bank (the table is wider than the data uses: the blocks are named for the
next build, none is removed before the cards); or raw logarithms do as well as the relative forms in the extreme size
strata (MH 511). A recount by brute force on the fixture that differs in any column refutes the code, not the design.

Units: mb-STORES writes the link kinds (test: each kind against a hand-worked file pair). mb-GCOL writes the table and
its manifest (test: every column against a brute-force recount on the fixture, as of the question's moment; with no
trees and zero weights the order is the offset's). mb-FLOOR reads the eight baselines (test: a hand-worked ranking;
the end check asserts its scores equal the table's columns). mb-CHAN takes H and P from here. mb-ROWS stores the codes.

### M2. Which merge cuts which shortlist, and the folds

**Depends on.** Open point 2. PD 254-255 and 433-442 (the merge fitted on the merge-fit group, then the reader "over
its own shortlists"); CP 184-189 and 269-270 (shortlists frozen before the window "from the untuned first stages",
"from cross-fitted first stages"); CP 209-210 and 232-233 (the merge refitted 4:20-5:00); MH 678-680 and 729-733; DC
218-224; M1, M8, M9. The ranking sprint leaves open the unit of the folds and the merge's target relative to the cut
(RK 5.2, 6.3).

**Alternatives.** For the pipeline: (a) PD's order, the retriever tuned on the training group and that group's
shortlists cut with it; (b) a merge fitted on the merge-fit group over the untuned channels, cutting every other
group's lists; (c) a merge cross-fitted inside the training group. For the graph family's first stage: (d) fitted on
the merge-fit group; (e) fitted on the training group and cross-fitted, in 2 folds (F1.r1) or in 5. The fold's unit:
rows, questions, units of work, clusters. The target: order at the very top (the library's defaults: truncation 30,
reported at 1 to 5), or right files anywhere above the cut.

**Ruled out.** (a): the tuned retriever has seen the training questions, so its scores on them carry its memory of
them and the reader would train on shortlists better than any it meets (RK 6.1); CP 184-186 also rules it out by time.
(c): not needed. The channels before tuning are fitted to nothing, and the merge-fit group shares no cluster with the
training group, so a merge fitted there has never seen a training question (RK 6.2). (d): MH 729-733 fits each model's
first stage "on all its rows", and the merge-fit group is sized for a merge over about twenty columns. Two folds: each
out-of-fold fit sees half the data while the fit used at validation sees all of it, the largest gap between the scores
a later stage trains on and those it runs on (RK 6.4). Folds over rows, questions or units of work: the fit would have
seen the scored question's repository, and at use it never has (RK 6.3; I 2.5). The library's default target trains
and stops the merge for the top five while the reader reads the whole list (RK 5.2).

**Choice.**
1. Pipeline, before the window. Merge v0 is LightGBM `lambdarank` fitted on the merge-fit group over the untuned
   channels. Its rows are a question's candidate files (the union of the channels' outputs). Per channel: the file's
   rank, its score over the question's best, its z-score among the question's candidates, a flag where the channel
   did not return it; plus the kind. The label is 1 for a right file (M8). Merge v0 cuts the frozen shortlists of the
   training, validation and calibration groups; the test group's on the PC, afterwards. No folds.
2. Pipeline, in the window. 3:40-4:20 encodes again the spans of the validation, merge-fit and calibration groups
   (CP 192 says "the evaluation repositories" and does not say whether the merge-fit group is among them: it is, the
   refit needs it). Merge v1 is the same recipe refitted 4:20-5:00 on the merge-fit group with the tuned S and P; it
   cuts the tuned shortlists.
3. Graph family. The linear stage and the trees arm are fitted on the training group, cross-fitted in 5 folds of
   whole clusters, every fold holding clusters of every stratum (scikit-learn's grouped and stratified splitter).
   Out-of-fold scores give each training question's frozen top 200 and top 16; the fit on all five folds scores the
   other groups. One fold file (cluster to fold) is written once and read by every cross-fitted stage. A second split
   with another seed is scored once for its recall at 200 and reported; it freezes nothing.
4. No order in time is imposed between folds. Every row is built as of its own `asked_at`, and no fit sees the scored
   cluster at all, so nothing of the scored repository, past or future, is in the fit. Drift over calendar time is
   read on the test group, which lies after `test_from`.
5. Both first stages are aimed at right files inside the list the next stage reads. LightGBM: the truncation level is
   the median number of files in the frozen shortlist on the merge-fit group; trees are added until the validation
   group's share of right files inside the shortlist's budget (CP 358) stops rising; normalisation per query on.
   Every other setting is the one in `research-tree/build/improve/code/U1/ltr.py`, the one LightGBM ranker of ours
   that was run and scored. The linear stage and the trees arm stop the same way, on recall at 200.
6. Question weights (M9) reach LightGBM as row weights. Whether the library then gives each question its intended
   share is not in the manual's parts read (RK 4.2). A fixture check decides (a question whose rows are duplicated
   must gain exactly the share its weight says). If it fails, whole questions are drawn with probability proportional
   to their weight instead (RK 3.2).

**Why.** A later stage must never train on scores a fit gave to its own training examples (RK 6.1, 6.4; D 6.4). For
the pipeline the contract already provides that: a separate group for the merge. For the graph family the first stage
learns on the training group, so its scores there must come out of fold, and the fold must hold the whole unit that a
use-time question is new to: the repository with its forks (RK 6.3; I 2.5). Five folds is the small round number the
teaching text names and the processor fits allow (RK 6.2). A first stage that feeds a reader is judged by what it
lets through, because the reader replaces the order inside the list (RK 3.7, 5.1); the truncation level decides which
pairs carry weight at all (RK 1.4, 4.2). The time rule binds a repository's own facts (D 9.1, D 9.4), not the order
of other repositories' questions.

**Rests on.** D 6.4; D 7.1; D 9.1; D 9.4; record: docs/program/learning/MECHANISMS-RANKING.md; record:
docs/program/learning/MECHANISMS-INTERVALS.md; record: docs/program/hypotheses/search-model/thoughts/F1.r1.md;
record: research-tree/build/improve/code/U1/ltr.py; assumption (five folds); count first: on the fixture, how
LightGBM's normalisation and row weights act on a question's share of the gradient.

**Refuted if.** Recall at 200 of the out-of-fold fits on the training group differs from the full fit's on the
validation group by more than the spread between repositories (the fold fits are not like the full fit: 10 folds);
or the second split's recall differs by more than that spread (the lists depend on the split); or a reader's
validation score on the tuned shortlists is below its score on the untuned ones (CP 216-217). A planted feature that
shows in out-of-fold scores refutes the code.

Units: mb-MERGE fits both merges, runs the cross-fitting of both families' first stages and freezes every list; it
needs mb-GCOL as well as mb-ROWS (tests: its planted-feature test; the cluster sets of each fold's fitting part and
scored part are disjoint, asserted in code; the fixture check of point 6; a right file moved from rank 40 to above
the cut changes the training loss). mb-GCOL supplies the fit of the linear stage and the trees arm (test: recall at
200 and at 16 reported for every fit). mb-POD runs the refit at 4:20.

### M3. What model B is

**Depends on.** Open point 3. MH 703-704 (three layers of typed, gated sums and a joint reading for the top
sixteen); GTH 10-11 (those layers "replaced by a small hybrid transformer"); CP 108-110 and 199 ("model B as the
hybrid without attention between candidates", "not an arm: it trains on all the data"); GTH 134 ("no card slot");
his ruling that nothing is dropped by argument; M11.

**Alternatives.** (a) MH's model B as written, its own code beside the hybrid's. (b) The hybrid with its whole
attention part removed: sums only. (c) The hybrid with one mask: no attention, content or bias, between two
candidate-file tokens; everything else the hybrid's. (d) No model B (GTH 134).

**Ruled out.** (d): GTH 134 set it aside on one processor test of old data; CP M1 reopened it on his word. (a): two
codes that differ in many small ways cannot be read as one decision (MH 770-771: one decision per arm). (b): it also
removes the attention from the question to the commits, which is the hybrid's form of weighing each past change by
what it was about (GTH 43-45), so the difference between the two models would mix two decisions.

**Choice.** (c). Model B is M11's hybrid in which a candidate-file token attends to itself, to the question token
and to the commit tokens, and not to any other candidate file; question and commit tokens attend to all tokens. The
tokens, the typed gated sums in each of the three layers, the bias on the pairs that remain, the marks, the starting
state with the exact columns, the read-out, the loss, the data and the batch are the hybrid's. It trains on all the
data, beside the hybrid on card 2 (CP 193). The "joint reading for the top sixteen" of MH's model B is the graph
family's 150 M reader (M4, M10). One switch in the model's code makes it; a test holds the two equal when the masked
weights are forced to zero.

**Why.** The later design defines it (CP 108-110) and says it replaces the earlier (CP 5-9, M1). Attention is message
passing on the complete graph, and restricting the pairs turns it into message passing on what is left (N 12.6): with
candidate pairs masked, files reach each other only along typed links and through commits, which is MH's "typed,
gated sums rooted at the question". The one thing the hybrid then adds is one step between any two candidates
(N 11.3), and the difference between the two models reads GTH's first prediction and nothing else.

**Rests on.** N 12.6; N 11.3; N 9.5; record: docs/program/hypotheses/one-model/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md;
record: docs/program/hypotheses/GRAPH-TRANSFORMER-HYBRID-2026-11-30.md; record:
docs/program/hypotheses/MODEL-HYPOTHESIS-2026-11-26.md.

**Refuted if.** On validation repositories the hybrid does not lead model B on questions with three or more right
files beyond the interval (GTH 63-66: the set mechanism adds nothing; model B is the graph model for any further
block).

Units: mb-GMODEL builds the hybrid with the mask as a switch (tests: with every candidate-to-candidate attention
weight forced to zero the hybrid's scores equal model B's; reordering or padding the candidates changes no score).
mb-POD starts model B beside the hybrid on all the data and never in the drop order (CP 325-326).

### M4. The loss of the graph family's reader

**Depends on.** Open point 4. PD 428-430 (binary cross-entropy per span; the softmax "ruled out"); MH 646-647 and
655 ("each right file is ranked against the wrong files only", "for every trained stage of both models"); CP 109-110
(names the reader, no loss); CP 113-117 (both families get the same 150 M reader); CP 358-360 (each family whole is
read after calibration); M8, M10, M13. The ranking sprint leaves it open (its last point for mb-GMODEL).

**Alternatives.** (a) MH's form: for each right file a softmax over that file and the wrong files of the list. (b)
PD's form: a yes-or-no cross-entropy on each item read. (c) A weighted sum of both.

**Ruled out.** (a): its scores order one list and are not probabilities (RK 2.10, 2.13), while CP 358-360 puts the
graph family through the same temperature and cost rule as the pipeline, which needs a probability that means the
same across questions (CAL 6.1, 8.1); and two families with two reader losses would make the family comparison a loss
comparison too. (c): the two parts pull against each other (RK 2.13), and the weight between them would be a setting
with nothing to fix it.

**Choice.** (b), with one recipe and one code for both families' 150 M readers. The graph family's reader reads, for
each of the 16 files of its frozen list, the file's two best spans (the same rule as the pipeline's cut, M5), in the
150 M reader's input format (M5), with the facts line written relative to the question's own start files in place of
anchors: named or not, trace frame, joint changes with each start file and the age of the last, link kind and
direction to each start file, echo votes, the span's ranks in word and vector search. Its training items are all
right spans of the 16 files and 12 wrong spans drawn from the spans read, each with its probability kept and weighted
back (M13). A file's score is its best span's. There is no second pass in the graph family.

**Why.** What MH's rule protects is kept: a per-item loss has no denominator, so one right file never pushes another
down (MH 659), and all 16 files are read, so nothing related is sampled away. What it would add, an aim at the top of
the list, matters little inside 16 items that are all read, and costs the probability the cost rule needs. A
log-loss is a proper rule: trained and judged with it, the score can be calibrated by one monotone map (CAL 6.2,
7.1). The pipeline's design, written after MH, changed its own reader from the softmax to this loss for the same
reason (PD 428-430, 487).

**Rests on.** D 3.2; N 13.6; record: docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; record:
docs/program/learning/MECHANISMS-RANKING.md; record: docs/program/learning/MECHANISMS-CALIBRATION.md; assumption (a
per-item loss orders 16 items as well as a list loss would).

**Refuted if.** At 7:30 the reader's order of its 16 files scores below the first stage's order of the same 16 on
validation repositories beyond the interval (the per-item loss does not serve the order: MH's softmax is trained for
this reader in the queue's first free slot).

Units: mb-READ builds one reader recipe with two list sources (tests: the facts line of a hand-worked case in both
forms; the loss on one item does not change when another item's score changes; the loss falls on fixture-size data).
mb-ROWS writes the items with their probabilities. mb-CALIB takes the graph family's span logits unchanged.

### M5. The two readers: one list, one content, counts by rule

**Depends on.** Open point 5. PD 24-25, 88 and 407 (the 0.6 B is the reader); PD 559-562 (the 150 M "becomes the
first choice"); CP 105-108 (both trained, "on the same frozen shortlists and the same example order"); PD 441 against
PD 570 (45,000 or 200,000 questions); PD 286-289 against PD 566-568 (two input formats); PD 255-256 against PD
564-565 (two budgets); CP 355 (the top 64 at a checkpoint); the plan's own state file, which notes that card 3's last
half hour may not hold a full reading; M2, M8.

**Alternatives.** (a) Each reader with its own shortlist, cut at its own budget, and its own input caps. (b) One
frozen shortlist cut at the larger budget, one content per item for both, each reader in its own template, counts by
CP's rule. (c) One of PD's two fixed counts.

**Ruled out.** (a): the two readers would differ in list, content and size at once, and "at equal examples" (CP 125)
could not be read. (c): both PD figures are estimates at speeds CP replaced (CP 44-47), and a fixed count overruns a
slot or idles a card (CP 307-308).

**Choice.**
1. Both readers train (CP M1). The frozen shortlist is one: the files in merge v0's order, each with its two best
   spans, until 215,000 tokens (PD 564-565, the larger budget); a smaller budget is a prefix of it. Inside a file,
   spans are ordered: exact-name hits first, then by the rank fusion (M1's constant) of their ranks under BM25 and
   under the base encoder's cosine within the file; the skeleton span breaks a tie.
2. One content per item for both readers: the kind, the question's first 200 tokens, the path and the facts line in
   about 70, the code in 430 (PD 566-568), cut once on the text with the 150 M reader's tokenizer as the measure. The
   150 M reader takes it as PD 566-568 says; its score is its classification logit. The 0.6 B takes the same text
   inside its own instruction template (76 tokens more, PD 577); its score is logit(yes) - logit(no). PD 286-289's
   caps of 384 and 512 belonged to the one-reader design and are replaced.
3. Training items per question: all right spans of the list and 12 wrong ones drawn from the list's spans, with their
   probabilities (M13); half the examples with anchor facts, anchors drawn from the truth with one wrong anchor in
   ten; the facts line dropped in 15 % (PD 439-441). One example order serves both readers: every training question
   once, in a random order drawn with M9's weights, and a second such order for a second pass, both written before
   the window. The 0.6 B reads a prefix of the same order; every checkpoint records the examples seen (CP 162-163).
4. Counts: neither 45,000 nor 200,000. A job's count is (its slot - its scoring time) x the rate measured at
   0:05-0:20 / tokens per example (CP 322-323). Planning figures at 4 times: the 150 M about 114,000 questions in
   4:20-7:30; the 0.6 B about 47,000 in 0:20-7:30, if full fine-tuning runs at the measured adapter rate (PD 452's
   assumption, read in the first 20 minutes).
5. Reading. At a checkpoint both readers read the top 64 files of the frozen list (CP 355): the comparison at equal
   examples. At 7:30 each reads what fits its two seconds at use: the 150 M the whole list, the 0.6 B the prefix of
   64,000 tokens (PD 255-256): the comparison at equal seconds (PD 88). At the planning speed card 3's half hour holds
   about 1,900 questions on each of the two lists. If the validation group is larger, questions are drawn per
   repository with their probabilities kept (CP 323-324) and the rest are read on the PC afterwards.

**Why.** A comparison at equal examples needs the same list, content and order, or it compares several things (MH
770-771). A list can be cut shorter, never longer, so the frozen one is the larger. The content budget is the one that
was timed (count 5). A larger model fits training data better and says nothing by that about unseen repositories
(N 1.1), so size is read on validation, twice: at equal examples, and at equal seconds, which is the measurement PD 88
names for choosing the reader. A count cut at the end of a list is a convenience sample; one drawn with known
probabilities can be weighted back (D 1.2, D 3.2).

**Rests on.** N 1.1; D 1.2; D 3.2; record: docs/program/hypotheses/one-model/counts/COUNT5.md; record:
docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; record:
docs/program/hypotheses/one-model/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md; record:
research-tree/build/COMPARISON-PLAN-STATE.md; assumption (full fine-tuning of the 0.6 B at the adapter rate, until
0:20); count first: the validation group's questions against card 3's last half hour.

**Refuted if.** The 0.6 B trails the 150 M at equal examples beyond the interval (CP 125-127: the 150 M is the reader
for both families); or the two comparisons disagree (then both are shown, and the reader for use is the leader at
equal seconds, PD 88's rule).

Units: mb-MERGE cuts the list (tests: the budget is met exactly; the files the cut drops are recorded). mb-ROWS writes
the items, the two orders and the content, cut once. mb-READ builds the two templates (test: both readers' inputs
decode to the same content). mb-POD computes the counts by the rule. mb-EVAL makes both readings.

### M6. Speed, spanning, and how batch and rate are fixed

**Depends on.** Open point 6, and inventory C52. PD 40-41 and 446 (2.5 times); CP 44-47 (4, "4 to 8"); PD 435 (1.8
hours only if three cards share one job); CP 143-146 (spanning ruled out); CP 207-209; CP 271-273 ("global batch and
learning rate fixed on the PC", with no procedure); rule 9 (no sweeps; a default needs its reason); M14.

**Alternatives.** Speed: PD's 2.5 with one job over three cards, or CP's 4 with one job per card and the first 20
minutes. Batch and rate: (a) a search over rates and batches on the PC; (b) the library's defaults; (c) the values of
a run that tuned the same architecture on the same loss, ours or else the publisher's, kept with its batch, and one
check that it is stable.

**Ruled out.** PD's plan: CP changed it and says so (CP 129, 176). (a) as a search on validation scores: a sweep in
place of a reason; and what short runs show of an optimiser's settings carries to long runs only "might" (G 5.6).
(b): a default is a decision with no reason given. A batch changed on the pod: a new, untuned configuration (G 5.3).

**Choice.**
1. CP's figures and slots stand; the times of PD 433-442 are void. Planning speed is 4 times the 12 GB card and every
   count is recomputed from 0:05-0:20 (CP M6). No job spans cards: every training job is one process on one card, and
   the shared runtime has no multi-card path in this build.
2. A job's global batch, rate, warm-up and, for the retriever, temperature come, in this order: from our record where
   it tuned this architecture on this loss (the retriever: the frozen final of unit U2, in
   `research-tree/build/improve/code/U2/trainlib.py` and its result file); else from the publisher's stated
   fine-tuning recipe for that model, which the unit's builder reads on the model's card or paper and quotes in its
   report (the two readers). The recipe's batch is kept as the global batch and reached by accumulation, the
   retriever's by gradient caching, so that its rate applies (CP 271-273). After the warm-up the rate is constant
   (CP 390-392).
3. One check on the PC's card in the smoke test, not a search: over its few hundred steps the training loss falls and
   does not diverge. If it diverges the rate is halved until it does not, and that is recorded.
4. Jobs with no recipe (the hybrid, model B, the arms, the linear stage): three short runs on the PC at 1e-4, 1e-3
   and 1e-2 (the optimiser's documented starting rate and a factor of ten each way); the highest rate whose training
   loss is still falling at the end is taken, one rate for all of them. Read on the training loss only.

**Why.** The batch governs speed and not final quality, and a rate belongs to the batch it was tuned at (G 5.3), so
the recipe's pair is kept and only the number of passes to reach the batch changes on the pod. Time per step against
batch is the test of a full card that needs no counters (G 5.4). Spanning adds no throughput to independent jobs and
ties three cards to one fault (G 9.1). For a model with no recipe the teaching text's own method is a first round of
short runs (G 5.6); reading it on the training loss keeps the validation group out of it.

**Rests on.** record: docs/program/learning/MECHANISMS-GPU-TRAINING.md; record:
docs/program/hypotheses/one-model/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md; record:
research-tree/build/improve/code/U2/trainlib.py; assumption (a recipe tuned on other data holds on ours at the same
batch); count first: the rates of the first 20 minutes (CP M6); count first: the stability check and the three short
runs, in the smoke test.

**Refuted if.** A job's step time moves by more than a fifth after the first 20 minutes (CP 339-340); or a job
diverges on the pod at a rate that was stable on the PC (the PC's check did not stand for the filled micro-batch: the
rate is halved at the next checkpoint and recorded); or a main job's validation curve is flat from its first
checkpoints while its training loss still falls (the rate was too low: read by M9's rule at 7:30, and the queue takes
the card).

Units: mb-TRAIN is single-card (test: k small batches give the gradient of one large one). mb-RETR and mb-READ quote
their recipe in their report. mb-GMODEL takes point 4's rate. mb-POD holds the first-20-minutes script. mb-SMOKE runs
the check and the three short runs, on his word.

### M7. The arms, and each arm's prediction

**Depends on.** Open point 7. CP 196-199, 325-326 and 363; MH 760-767; GTH 62-70; the arm list of F1.r1 with its
predictions; M3, M11.

**Alternatives.** (a) MH's list (it adds: without the joint reading; model A without the record in its reader's head;
one double removal; the bridge as B's graph on A's shortlist against A's reader). (b) CP's list as written. (c) CP's
list, plus the reference on the same quarter that MH 763-764 asks of every card arm ("each beside its reference"),
with every prediction written now.

**Ruled out.** (a): model A is not trained whole in this block (CP M1), so its arms have no reference, and the double
removal has no slot in CP's hours. (b): an arm trained on a quarter and read against a model trained on all the data
mixes the removed decision with the amount of data (MH 775-776).

**Choice.** (c). Card arms, each on the same quarter of the training clusters (one draw with known probability,
shared by all), each read against the reference:

| job | what is switched | prediction, on the segment named |
|---|---|---|
| reference | the hybrid, 3 layers, width 256, on the quarter | within the interval of the hybrid on all the data in every segment below |
| no marks | start marks and start weights set to zero | scores of two questions asked at the same moment in one repository correlate toward 1; it loses on change and error questions |
| no exact columns in the starting state | the map from the columns into the token removed | it loses among right files that have both a text match and joint history with a start file |
| no gate | every gate fixed at 1 | it loses on validation repositories, on questions with at least one joint event |
| kinds merged | one relation for all link kinds, the kind as a feature | it loses among right files tied to a start file by a code link and no joint change, read per kind of link |
| bias removed | attention by content only | it falls toward or below counting on the change question (GTH 68-69) |
| bridge (card 1) | the hybrid on the pipeline's frozen shortlist, its first 200 files | against the reference it leads on questions that name no file; against the pipeline's 150 M reader on the same list at equal questions, it leads on right files within two links that have joint history and the reader leads on right files with no joint history and no code link. It fails if neither holds |
| big form (card 3) | 6 layers, width 512 | it does not lead the reference beyond the interval on validation repositories |

Model B, on all the data and not an arm: the hybrid leads it on questions with three or more right files, most where
the right files are linked to each other, and not on questions with one right file (GTH 63-66). Read with no extra
training, in place of MH's "without the joint reading": the graph family's order before its reader, at 7:30.

First-stage arms on the PC, each with its prediction: the linear stage against trees on the same columns (trees lead
only in the extreme size strata); trees without one block at a time (without E and F they lose on right files with no
joint history and no path of two links); raw logarithms in place of the relative forms (they lose in the extreme size
strata); the merge without channel P (the shortlist loses 2 points or more of right files on questions that name
none, PD 240); the linear stage without M13's sampling correction (it scores lower per validation repository, MH 664).

MH's arm of model A lives on as the queue's third item, the pipeline's reader without anchor facts (CP 396-397). The
double removal is not in this block. Segments are computed from the exact columns and the labels by the evaluation
unit before any run and stored with its package. Arms drop in CP 325-326's order; the reference drops last.

**Why.** One decision per arm is what lets a result be attributed (MH 770-771), and a larger class says nothing by
its training fit (N 1.1). An average can hide a segment where a model is bad (D 7.3), so each prediction names its
segment before the run and can fail there. Deeper and wider graph networks transfer worse (N 8.4), which is the big
form's prediction. Every arm is read against the floor on the same questions (D 7.2).

**Rests on.** N 1.1; N 8.4; D 3.2; D 7.2; D 7.3; record:
docs/program/hypotheses/one-model/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md; record:
docs/program/hypotheses/GRAPH-TRANSFORMER-HYBRID-2026-11-30.md; record:
docs/program/hypotheses/search-model/thoughts/F1.r1.md; count first: validation questions per named segment (MH's
count 7), which decides which predictions can be read at all.

**Refuted if.** The reference differs from the hybrid on all the data in a named segment beyond the interval (the
ladder does not speak for the model, MH 775-776); or a segment holds too few validation questions for its interval to
see the predicted difference (that arm drops first, before the fixed order).

Units: mb-GMODEL holds every switch and the reference job (test: each arm switches off exactly what it names, shown
on a toy input). mb-EVAL computes the segments. mb-POD holds the drop order. mb-GCOL holds the first-stage arms.

### M8. The unit that is ranked, and the way from labelled lines to it

**Depends on.** Open point 8. MH 496 and 704 ("every file alive"); GTH 11; PD 144 ("a file's score is its best
span"); DC 177-194 (labels are lines at `label_base`; "the pipeline maps lines to its own unit"; added files are
answers; a change question's own files are not; incidental files are flagged); PD 50-51 (an added file "is reported
as a miss"); PD 157-158 (spans against 512-token chunks); MH 655 (a slot per folder); CP 355-361; inventory C49 (the
graph family has no set for the set measures).

**Alternatives.** From labels to units: (a) by file only; (b) a span is right if its symbol is a changed symbol; (c)
the fix's line ranges carried to the question's own commit, and any unit that overlaps them is right. Added files:
folder slots (MH), or reported as outside what a file ranker can find (PD). The graph family's delivered set: none,
or its reader's spans through the same cut.

**Ruled out.** (a): the pipeline's unit and the set measures are spans. (b): it depends on the unit, and the contract
keeps labels at line level because the unit can still change (DC 189-190). Folder slots in one family only: the two
families would be scored on different answers, and CP's forms have none.

**Choice.**
1. Right files, for both families and every measure: answer rows whose file exists at `base_commit` (changes M, D and
   R, the last under its old path) with `incidental` = none. Rows with another `incidental` value are neither
   positives nor negatives in training and are counted in a second reading. Added files, and files created between
   `base_commit` and `label_base`, cannot be ranked: they are counted per question and reported beside every measure,
   for both families alike. A question with no rankable right file gives no training pair and has a count of its own.
2. Lines to units. The hunks' old-side ranges are numbered at `label_base`, in general a later commit than
   `base_commit`. For each right file: its path at `base_commit` by git's rename detection; each range carried from
   `label_base` to `base_commit` through the line map of git's diff of that file between the two commits (unchanged
   lines map one to one; lines changed or added in between map to the base lines their hunk replaced; a range of
   length zero, a pure insertion, maps to the line before it and the line after it). The carried ranges are stored. A
   unit (a span, a chunk, a line window) is right when it overlaps a carried range. A file's skeleton span is right
   when a carried range lies outside every definition span. A right file whose ranges carry to nothing (a binary
   file, a change of mode) has its skeleton span or first window right, with a flag.
3. Scores. In the pipeline spans are ranked and a file's score is its best span's (PD 144). In the graph family files
   are ranked by the first stage and the graph models, and its reader scores two spans per file (M4).
4. Measures. The per-file measures of CP 355-358 read rankable right files. The set measures at 7:30 (CP 358-361) are
   per span for both families: the graph family's delivered set is its reader's spans through the same temperature
   and cost rule (M12).
5. The chunk arm of PD 157-158 has no slot in this block. The stored line ranges let chunks be labelled later with no
   new pass over the repositories.

**Why.** A task is an entity, a label and a time: inputs as of the question's commit, while the label may read what
came later (D 9.1; DC 85-88). Storing the ranges, not only span ids, keeps the fact that was observed and lets any
unit be derived from it (D 4.3, D 4.4). A file keeps its identity through a rename, or one thing is counted as two
(D 1.2). An item whose status is unknown is not a safe negative (N 13.6), hence the masking of incidental rows. Two
families are compared on one set of answers.

**Rests on.** N 13.6; D 1.2; D 4.3; D 4.4; D 9.1; record: docs/program/hypotheses/one-model/DATA-CONTRACT.md; record:
docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; count first: on the pilot, per repository and tier,
the share of right files whose ranges carry to nothing and the share of answer rows that are added files.

**Refuted if.** On the pilot the fall-back share is not small in some repository (its habits break the line map: said
before any training, and the rule is looked at again there); or, when PD 157-158's test is run, spans hold a smaller
share of a fix's changed lines than chunks at equal tokens. A hand-worked case of the fixture that maps differently
refutes the code.

Units: mb-LABEL (tests: every fixture label as worked by hand, with a rename, an added and a deleted file, a pure
insertion, a hunk in module-level code and a file created after the base commit; when the two commits are the same
the map is the identity). mb-EVAL reads rankable right files and prints the two side counts. mb-ROWS and mb-READ take
span labels from here. mb-CALIB takes both families' spans.

### M9. The groups, the validation sample, the weights, the interval and the more-hours rule

**Depends on.** Open point 9. PD 433 (four groups) against DC 218-224 and CP 355 (five); CP 354-358 ("500 fixed
validation questions from every validation repository", the weights, "an interval from resampling repositories"); CP
385-392 (rising "if the interval's lower end is above zero"); CP 199-201 (a job "flat by M8's rule at two checkpoints
in a row" hands its card on); CP 373-374 and 410-411; DC 99-102, 139, 143 and 236 (`p_incl`, `n_in_unit`, tiers never
pooled, "the model side computes the weights"); MH 655-657; the intervals sprint's open choices (I 2.10, 5.9, its
section 6) and its points 8 to 13.

**Alternatives.** Groups: four or five. The interval: resampling questions; a bootstrap of clusters, plain or
rescaled within strata; a delete-one-cluster jackknife within strata; schemes that replicate both phases of the draw.
Several looks and six jobs: each interval at its own level; boundaries that spend error over planned looks; one joint
statement per look. "Rising" and "flat": CP's wording, or what the interval has ruled in and out.

**Ruled out.** Four groups: DC v0.3 and CP are later and say five. Resampling questions: too narrow by up to the
factor 1 + (M - 1) r for clusters of M questions correlated at r (I 2.5). The plain bootstrap: short by (n - 1)/n in a
stratum of n clusters (I 2.3). Replicating both phases: it needs the first-phase sample, which the contract does not
deliver (I 2.9, 2.10). Spending boundaries: they assume one parameter estimated on accumulating data and a fixed end;
our looks compare a new pair of checkpoints on the same questions, with no fixed end (I 5.3, 5.4). Each interval at
its own level: with six jobs the rule would propose hours on noise far more often than its stated rate (I 1.6, 5.2).
"Flat when the lower end is not above zero": it stops a job for lack of evidence, not because a gain was ruled out
(I 5.1).

**Choice.**
1. Five groups of whole clusters (DC 218-224). `train`: every trained stage, and the only group whose later history
   a label rule may read (M13). `merge_fit`: the two merges, nothing else. `valid`: every stopping point and setting,
   the checkpoint sample, the 7:30 reading, the more-hours rule. `calib`: split once, by cluster within stratum, into
   half A for the temperature map and the level and half B for the shift (M12). `test`: once, on the PC, afterwards.
2. The checkpoint sample: in every validation repository up to 500 questions (all, if fewer), drawn once without
   replacement, the same number from every tier the repository has, probabilities kept. A measure is computed per
   tier and never on a pooled sample (DC 139). The one number a job's rule reads is the mean over the kinds of
   question of the mean over that kind's tiers: a combination fixed here, before any run.
3. Weights. In a measure a question weighs 1/`n_in_unit` over its draw probability, and a repository weighs one over
   (`p_incl` x the share of its stratum's drawn clusters that went to its group x `p_depth` for tiers that need host
   records); the average is the ratio of the two weighted totals. In training, within a kind of question, a question
   weighs 1/`n_in_unit` scaled so that every repository's total is the same, capped at the weight one question has in
   the repository with the median number of units; each kind's loss is divided by its total weight (MH 655-657).
4. The interval: delete one cluster at a time within its stratum; multiply the weights of the stratum's other
   clusters by n/(n - 1); recompute the whole statistic (both totals and their ratio; for a gain, the difference of
   the two checkpoints on the same replicate). The variance is the sum over strata of (n - 1)/n times the squared
   deviations from the full estimate; the interval's end comes from the t distribution with (clusters - strata)
   degrees of freedom. A stratum with one cluster in the group is joined to its neighbour in the draw's order. Every
   interval is at the level 95 %.
5. The more-hours rule, corrected. At a look the six main jobs are read jointly: each job's lower end is taken at
   1 - 0.05/6. A job is *rising* when that lower end is above zero and its gain is above the noise floor (the size of
   the change between two saves of one run a few hundred steps apart at a constant rate, measured in the smoke test).
   A job is *flat* when its upper end is below the noise floor. Otherwise it is undecided and goes on. A card passes
   to the queue when its job is flat at two checkpoints in a row or its passes are done. An extension is put to the
   owner when a job is rising (CP 388-390), and beside the gains it shows: how often the whole rule proposes hours
   when nothing rises (from a simulation of every look and job on flat curves, run before renting), and that a gain
   read at the look where the rule fired is biased upward (I 5.6).
6. Changes made from results inside a run: the sample grows (CP 373-374) only from an interval's width, never from a
   gain's sign; the raised bar (CP 410-411) applies from the next block on and is said when it is applied. The
   simulation of point 5 includes both as written.

**Why.** The cluster is the unit of inference and of the draw (I 2.5; D 3.2), and weights undo a known inclusion bias
(D 2.9). The jackknife has no simulation error, so a lower end near zero does not change sign with a seed (I 1.5); its
leave-one-out values are the check for one cluster that decides a result (I 4.2, 4.4); and where it errs it errs to
the wide side, the side that does not buy hours on noise. A gain is computed on the same replicate for both
checkpoints, or the pairing is thrown away (I 3.1). Several intervals read together need one joint level (I 1.6). A
decision reads what an interval has ruled out (I 5.1). The interval between two checkpoints holds the uncertainty
over repositories and not the run's own noise (I 5.9), hence the floor. The level is that of the intervals in our
record so far.

**Rests on.** D 2.9; D 3.2; D 6.1; D 7.1; D 7.3; D 7.4; record: docs/program/learning/MECHANISMS-INTERVALS.md; record:
docs/program/hypotheses/one-model/DATA-CONTRACT.md; record:
docs/program/hypotheses/one-model/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md; assumption (the level 95 %; the cap at
the median repository; a stratum of one joined to its neighbour); count first: the validation group's clusters per
stratum, with which the evaluation unit's coverage simulation is run by the real design; count first: the noise
floor, in the smoke test; count first: the whole rule's rate of proposals on flat curves; count first: units per
training repository; count first: the first-phase size and stratum shares of the draw, in `meta.json` (without them
the interval lacks the between-stratum term of I 2.9 and says so on every reading).

**Refuted if.** In the coverage simulation, drawn by the real two-phase design with the group's real counts, the
lower end covers less often than stated (then the rescaled bootstrap within strata, one cluster fewer drawn per
stratum than it holds, is built behind the same interface: I 2.3); or one cluster's removal changes a gain's sign at
a look (the proposal names that cluster: I 4.2); or an extension bought by the rule gains less than its interval (CP
410-411); or, with the training weights, validation scores are lower in every stratum than without them.

Units: mb-LABEL computes both sets of weights (test: every repository's training total as stated). mb-EVAL holds the
sample, the measures, the interval and the rule (tests: hand-computed cases; the coverage simulation; the whole-rule
simulation on flat curves and on curves rising by the noise floor; the leave-one-out report). mb-CALIB takes the two
halves. mb-ROWS writes the training weights into the example orders. mb-SMOKE measures the noise floor.

### M10. The top 16: of which list

**Depends on.** Open point 10. CP 109 and 193 ("its 150 M reader on the linear first stage's top 16"); GTH 122-124
(the hybrid re-scores the shortlist "and the tuned reader reads the top sixteen"); MH 703-704; CP 180-186 (the hybrid
cross-fitted in the window, ruled out by time); CP 355 ("the top 64", written for every reader); the plan's state
file, which notes that what the graph family's reader reads at validation is not said; M2, M4.

**Alternatives.** (a) The linear stage's top 16 everywhere. (b) The hybrid's top 16 everywhere, which needs the
hybrid cross-fitted before its reader trains. (c) Training and checkpoints on the linear stage's top 16, and at 7:30
the family read both ways.

**Ruled out.** (b): CP 184-186, it doubles the hybrid's runs and makes the reader wait. (a) alone: it never shows the
family in the order GTH and MH define for use, with the graph model between the first stage and the reader.

**Choice.** (c). Training: each training question's out-of-fold top 16 of the linear stage (M2), frozen before the
window. Checkpoints: the graph family's reader reads the linear stage's top 16 of the checkpoint sample's questions,
not 64; the order measured is the 16 in the reader's order, then the rest of the top 200 in the linear stage's order.
At 7:30, twice: as trained (the linear stage's 16, then the reader), and as used (the hybrid re-scores the top 200
and the reader reads the hybrid's 16; the same with model B in the hybrid's place). The family's figure in the
comparison with the pipeline is the second, with the first beside it. The hybrid, model B and the arms always read
the top 200.

**Why.** The later design fixes the training list (CP 109, 193). A stage is judged at the depth the next stage reads,
and a reader applied to a list unlike the one it trained on loses quality (RK 3.7, 5.1), so the reader is read at 16
and both orders are measured. This is the card design's own way with its frozen lists, the cost of the mismatch made
a number (CP 205-206), applied to the graph family. A joint reading costs one pass per pair and is spent on a short
list (N 12.1).

**Rests on.** N 12.1; record: docs/program/hypotheses/one-model/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md; record:
docs/program/hypotheses/GRAPH-TRANSFORMER-HYBRID-2026-11-30.md; record: docs/program/learning/MECHANISMS-RANKING.md;
record: research-tree/build/COMPARISON-PLAN-STATE.md; assumption (a reader trained on the linear stage's 16 reads the
hybrid's 16 without loss, until 7:30 shows it).

**Refuted if.** At 7:30 the family read as used is below the family read as trained beyond the interval (the mismatch
costs more than the graph model adds: the next block trains the reader on the hybrid's cross-fitted list).

Units: mb-MERGE freezes the top 200 and the top 16. mb-READ trains and reads at 16. mb-EVAL makes both readings.
mb-POD has the hybrid and model B score the validation lists before the reader's last reading.

### M11. The hybrid: its tokens, its layer, its score

**Depends on.** Open point 11, and inventory C35 to C41. GTH 11-16, 24-47 and 78 (about 200 files "and the recent
commits", three layers, width at most 256, no commit count, "a learned term" in the attention score); CP 109-110 and
244-245; MH 704 ("propagated sums divided by one constant per repository") against MH 813 ("not divided by degree");
MH 546-556 (the gate); C1.r1 (the formulas behind MH's model B); M1, M3.

**Alternatives.** Commit tokens: the most recent; a random sample; the ones that weigh most for this question. Sums:
divided by each file's own degree; not divided; divided by one constant per repository and relation. The gate:
attention from the question to the commits alone (GTH 43-45), or MH's bounded gate on each commit-to-file link.
Sizes: found by search, or the record's.

**Ruled out.** The most recent or a random sample of commits: which neighbours are kept decides what a model can see,
and such a draw mostly keeps unimportant ones (N 14.2; D 2.10). Division by a file's own degree: a mean, which cannot
count (N 9.5, N 13.2). No division: sums grow with a repository's size and leave the range seen in training (N 7.1).
Attention alone as the gate: a softmax is a weighted mean (N 12.6) with no resting point at the exact count. Sizes by
search (rule 9).

**Choice.**
1. Tokens, at most 300 (GTH 36-39). One question token: a linear map of the base encoder's vector of the question's
   first 512 tokens, plus a learned vector per kind of question. File tokens, the linear stage's top 200 (all files
   if fewer): a linear map of the file's row of exact columns, plus a linear map of the base encoder's vectors of its
   best span for this question and of its skeleton span, plus a learned mark vector per start kind times the file's
   start weight. Commit tokens, up to 99: the events with the largest sum, over the start files and listed files they
   touch, of the canonical weight; an event that touches fewer than two of them is not taken. A commit token is a
   linear map of the base encoder's vector of its message and of its size and ages in M1's forms. No token carries an
   identity.
2. A layer; three in all at width 256 (the big form: six at 512). First the typed sum: a token adds, relation by
   relation, its neighbours' vectors through that relation's matrix, each relation's sum divided by that relation's
   mean in-degree over all files alive in the repository at that moment (one constant per repository, relation and
   moment), followed by sign(x) log(1 + |x|) and a small network. There are 19 relations among the tokens: question
   to file and back for each of the three start kinds (6); the five kinds of code link, each with its reverse (10);
   folder sibling (1); commit to file and back (2). Each relation's matrix is a mix of 8 shared matrices. On a
   commit-to-file link the message is multiplied by the gate 2 x sigmoid(b + q' W v), q the question token, v the
   commit token, W of rank 8: at W = 0 and b = 0 the gate is 1 and the sum is exact. Then attention among the pairs
   the mask allows (all pairs in the hybrid; M3's mask in model B), in heads of width 64; a pair's score is its
   content term plus a bias, the head's weight on a small network of the pair's exact relation (the link kinds
   between the two in each direction, their joint-change sum in M1's three forms, their distance in links up to 3
   with a flag for none, and for a question-file pair the file's start kinds and offset). Residual connections go
   round both parts; layer normalisation stands before the attention part only.
3. The score is the offset of M1 plus a correction: one linear read-out of the file's last vector, set to zero at the
   start, so an untrained model ranks exactly as the baseline. There is one read-out for all kinds of question: MH
   679-680's parts per kind are at their zero fallback in this block, and the kind enters through the question token
   and the offset.
4. The loss: for each right file, a softmax over that file and the wrong files among the 200, with no sampling and
   M9's question weights. Files that M13's first point names stay out of the denominator. A question with no right
   file among the 200 gives no loss and is counted.
5. A batch holds whole questions of one repository (CP 205-206), padded to 300 tokens; the bias is built on the card
   (CP 245).

**Why.** MH 704 and MH 813 say one thing: a sum divided by the same constant for every file is still a sum and keeps
every count (N 9.5), while it sits on the repository's own scale (N 7.1); a sum divided by the file's own degree is a
mean. Relations between tokens have their place in the attention score (N 12.7), kinds of link in matrices that share
a few bases (N 13.2, N 13.3). The gate has the exact count as its resting point (MH 546-548). Few layers and a small
width are what transfer allows (N 8.4), and attention over a few hundred tokens is affordable (N 12.1, N 12.3). The
read-out is fixed and shallow (N 5.4), and at zero the model is the baseline on the same questions (D 7.2). Files
arrive with their neighbours when questions are batched per repository (N 14.1).

**Rests on.** N 5.4; N 7.1; N 8.4; N 9.5; N 12.1; N 12.3; N 12.6; N 12.7; N 13.2; N 13.3; N 14.1; N 14.2; D 2.10;
D 7.2; record: docs/program/hypotheses/GRAPH-TRANSFORMER-HYBRID-2026-11-30.md; record:
docs/program/hypotheses/search-model/thoughts/C1.r1.md; assumption (8 shared matrices and rank 8, the search record's
"about 8" used for both; heads of width 64 at both sizes; one read-out for all kinds); count first: on the pilot, the
events eligible as commit tokens per question (where they pass 99 the cap binds, and the bias and the columns still
hold the full sums).

**Refuted if.** GTH 62-70's predictions fail as M7 reads them; or on validation repositories the hybrid scores below
its own offset (the correction hurts: the floor is the model); or beside card 2's reader its step time still breaks
the card design's one-fifth rule after its thread share is halved (CP 171-174).

Units: mb-GMODEL (tests: with the read-out at zero the score is the offset exactly; with the gate at rest each sum is
the exact count; reordering or padding the candidates changes no score; each arm switches off exactly what it names;
two neighbours against four give different sums). mb-ROWS writes the token inputs. mb-TRAIN runs it.

### M12. Calibration: one cost table, one shift, and the data each may read

**Depends on.** Open point 12. PD 43 (C = 2,000, a placeholder) against PD 528 and CP 360 (C = 1,900); PD 528 (mean
or median "open"); PD 321-329 (two cuts, r and s without values, the shift and its level); CP 359-361 ("temperature,
then the cost rule"); the calibration sprint's findings (CAL 8.2, 8.3, its points 1 to 10 and its reading of MAPIE's
manual); M8, M9.

**Alternatives.** The decision: PD's two rules one after the other, or one table of costs and the least expected
cost among three actions. C: the median (1,900) or the mean (10,200). The shift: as PD writes it, or with its
direction, its level's data and its unit fixed. The unit of the shift's sample: questions or repositories. The code:
MAPIE's class, or the one line of arithmetic.

**Ruled out.** Two rules in sequence: they never compare the body with the pointer, and the two cuts imply two
different costs for one missed span (CAL 8.2). PD's shift as written: with p = sigmoid((z - b - lambda)/T) a larger
shift sends less, so "the smallest shift" that meets the bound is the bottom of the grid, everything is sent and the
bound is met for nothing (CAL point 1). A level computed on the same questions as the shift, and a map fitted on
them: the theorem's symmetry is broken (CAL 1.1, point 3). Needed spans the shortlist never held, counted in the
loss: the theorem's condition on the most conservative set fails (CAL 4.1). MAPIE's class: one fixed label matrix,
one threshold for all, no weights; what it would add is one line.

**Choice.**
1. The map: p = sigmoid((z - b)/T), T and b per kind of question, fitted by log-loss on half A with M9's weights; a
   kind with too few questions there takes the pooled pair. It is fitted once on pass 1's logits, for the anchors,
   and once on the final logits.
2. The cost table, for a span of t tokens with probability p: the body costs t; a pointer costs s + p r; nothing
   costs p (C + t). The action taken is the cheapest of the three. s is the pointer's own token count, computed per
   span. r is one later exact read: t plus the cost of one more agent turn. Until that turn cost is counted from our
   transcripts, the reading is made twice: with two actions (body if p >= t/(t + C), else nothing), and with three at
   r = t, the pointer's most favourable case; the true rule lies between. PD 322-323's pointer cut is replaced by the
   table.
3. C. The 7:30 reading uses C = 1,900 as CP 360 writes it, and shows the same measures at the mean, 10,200, beside
   it. Nothing trained depends on C: the cut moves by formula. Least expected tokens call for the mean of C given
   what is known of the span (CAL 8.3), so before use C is counted again, per kind of question and with the tasks
   where the file is never found, and that mean becomes the cell.
4. The shift. Pass 2's anchors are fixed at the cost cut on pass 1, so the final logits do not depend on the shift. A
   span is sent when (z - b)/T - logit(its cost cut) >= -lambda, with lambda >= 0: a larger lambda sends more, the
   sets are nested, and lambda = 0 is the cost rule itself. A repository's loss is the mean, over its questions in
   half B, of the share of needed spans left out among the needed spans the reader read; needed spans the shortlist
   never held are a separate, reported miss share. lambda is the smallest grid value with (sum of w L(lambda) + w') /
   (sum of w + w') <= alpha, summed over half B's clusters, w a cluster's weight from M9, w' the weight of the
   repository the cut is applied to (half B's largest when unknown) (CAL 4.4). alpha is the miss share the cost rule
   alone gives on half A, fixed before half B is read. There is one lambda for all kinds; misses are reported per
   kind.
5. Beside it, labelled an assumption: the same with questions as the units. The 7:30 reading shows the measured miss
   share on validation repositories under both.
6. Not in this build: a shift per repository that follows its own finished tasks (PD 327-329). The teaching material
   has no theorem for such weights on a risk (CAL 4.5), and the outcome log it needs is not built.
7. MAPIE is not installed.

**Why.** The least expected cost comes from one table of costs and one comparison of all actions (CAL 8.1, 8.2), and
it needs a probability that is calibrated (CAL 6.1); one temperature cannot repair a miscalibration that differs by
kind (CAL 7.2). The bound holds for units that are exchangeable, and the claim we need is for repositories never seen
(rule 5), so the unit is the repository, drawn with known probabilities, which is the theorem's known-weight case
(CAL 4.4; D 3.2). Sets must be nested or nothing is controlled (CAL 4.3). Its price is said: with n clusters the
bound cannot bind below about 1/(n + 1) (CAL 4.2). A map fitted on training repositories would be optimistic
(D 6.4); a pattern that differs between calibration and use is itself a shift (D 5.3).

**Rests on.** D 1.2; D 3.2; D 5.3; D 6.4; record: docs/program/learning/MECHANISMS-CALIBRATION.md; record:
docs/program/hypotheses/one-model/PIPELINE-DETAIL-2026-12-01.md; record:
docs/program/hypotheses/one-model/counts/COUNT3.md; assumption (questions exchangeable inside the calibration group,
for point 5 only; one lambda for all kinds); count first: the turn cost, r, and C per kind, from the agent
transcripts we hold; count first: the clusters in half B (if 1/(n + 1) is above alpha the shift sits at its top and
the bound says nothing).

**Refuted if.** On validation repositories the measured miss share is more than twice alpha (PD 344); or the
repository-unit shift sits at the top of its grid on the real half B (the calibration group is too small for the
level: its size is a count for the contract). In simulation with continuous scores, a mean miss share over many
random splits outside [alpha - 2/(n + 1), alpha] refutes the code.

Units: mb-CALIB (its tests replace "the miss share stays under its bound": a known T and b per kind recovered from
made-up logits; the simulation's mean inside the two-sided window, with set sizes printed; a simulation with
repository effects in which question units under-cover and repository units hold; the action taken is the cheapest
of the three; the sets are nested along the grid; the chosen lambda moves when alpha moves). mb-EVAL prints the 7:30
table: both values of C, both units, two and three actions, tokens sent at lambda = 0 and at the chosen lambda.
mb-ENV installs no MAPIE.

### M13. Negatives: what may be one, and how a sample is weighted back

**Depends on.** Open point 13. PD 436-438; MH 646-652 (sampled "with known probabilities and weighted back") with
A7.c.1's sampler, whose three constants are "set on validation"; DC 85-88 (later history for label rules, training
groups only); DC 228-234 (`gap_days`); RK 3.2, 3.4 and 3.5; M8.

**Alternatives.** Probabilities: kept and used (MH), or not kept (PD). "Soon after": a number chosen here, or one the
corpus already measures. The first stage's sampler: A7.c.1's mix with three constants, or uniform with one count.

**Ruled out.** Samples whose probabilities are not kept: the loss being optimised is then unknown (RK 3.2; D 3.1),
and an uncorrected softmax learns the score minus the log of the sampling rate (RK 3.5). A window chosen here: a
preference. A7.c.1's sampler: three constants set by a search on validation (rule 9).

**Choice.**
1. Never a negative, in any trained stage: a span of a right file; a span of the question's own files (its patch); a
   file of an incidental row (M8); and, on the training group only, a file that changes in one event with a right
   file within `gap_days` after `asked_at`. `gap_days` is the contract's measured length of a piece of work, read
   from `meta.json`. All of these stay out of every denominator and every draw.
2. Retriever. An example is a question and one right span. Its wrong spans are 7 drawn uniformly without replacement
   from a pool (the top 50 spans of BM25, the top 50 of the base encoder, the best span of each of the top 20 change
   partners, after point 1), each with probability 7 over the pool's size, and the other examples' spans in the
   batch. Inside the softmax a drawn span's score is lowered by the log of its probability, and an in-batch span's by
   the log of its expected count in a batch (the times it is a positive in the example order x the batch size / the
   number of examples); both are known before training (RK 3.4, 3.5). The publisher's recipe has no such correction:
   this is the one place the retriever's loss departs from it.
3. Readers. 12 wrong spans per question (all, if 12 or fewer), uniform from the list's spans after point 1, each
   weighted by one over its probability in the yes-or-no loss.
4. Linear stage and trees arm. Every candidate with a non-zero column in blocks A to E or a name match is taken
   whole. Of the rest each file is kept independently with probability min(1, 200 / their number) and enters the
   denominator divided by that probability (A7.c.1's loss). The trees arm takes the same rows, the offset as its
   starting score and the weights as row weights; its loss is the library's pairwise one, so that arm differs from
   the linear stage in loss as well as in learner, and its report says so.
5. The hybrid and model B draw nothing (M11).
6. Validation, calibration and test labels are read as they are; the guard reads later history and is for training.

**Why.** A corrupted pair that is a real answer is not a negative; in our record, labelling real earlier pairs as
false took a score from 0.141 to 0.007 (N 13.6). A known inclusion probability is undone by weighting with one over
it (D 2.9, D 3.2); for a per-item loss sampling and weighting are one choice (RK 3.2), and the number drawn changes
the loss, so it is fixed with its reason and never swept (RK 3.4): 7 and 12 are PD's, 200 is the size of the list the
first stage has to fill. Related candidates are taken whole because fewer sampled neighbours mean more variance
(N 14.2; D 2.10). A question's own files as negatives would teach a retriever to push away the text the question is
made of.

**Rests on.** N 13.6; N 14.2; D 2.9; D 2.10; D 3.1; D 3.2; record: docs/program/learning/MECHANISMS-RANKING.md;
record: docs/program/hypotheses/search-model/thoughts/A7.c.1.md; record:
docs/program/hypotheses/one-model/DATA-CONTRACT.md; assumption (the pool's sizes of 50, 50 and 20; 200 sampled
unrelated files); count first: rows per question by repository, and the disk where the work before the window runs
(MH's counts 3 and 10): the 200 rises to what fits and is not lowered to fit the PC.

**Refuted if.** The linear stage without the correction scores the same per validation repository (MH 664; M7's
first-stage arm); or the tuned retriever's share of right files inside the budget is below the untuned one's on
validation (the loss is suspect before the data: the retriever's next pass in the queue runs the publisher's loss
unchanged).

Units: mb-ROWS (tests: no negative from a file that point 1 names; every sampled row carries its probability; a shard
read back equals what was written). mb-RETR (tests: another right span in the batch is never a wrong one; with a
sampler of known probability the corrected loss's gradient, averaged over many draws, approaches the full softmax's
as the draw grows, and without the correction it does not). mb-READ and mb-GCOL (the weights are used: shown on a
fixture question whose sampled rows are doubled).

### M14. Library versions and the training framework

**Depends on.** Open point 14. PD 94 ("Transformers 5.24.1") against PD 545 ("5.24.0"); no trainer and no
gradient-caching code named in the five designs; PD 93-94's notes written for the Windows PC; the image as read on
2 Dec; ORCH section 4; his words ("the contemporary popular frameworks"); M12.

**Alternatives.** Versions: the designs' figures, the newest on the index, or the image's as read. Training code: our
own loops, or the established trainer with our losses as its loss classes.

**Ruled out.** The newest (transformers 5.25.0 of 1 Dec): our speeds were measured on the image's 5.24.0, and a
change of version before the smoke test is a change nothing has timed. Our own loops for the three pretrained
models: against his words, and the established trainer's save and resume is the documented one.

**Choice.** The image's versions as read: Python 3.11.2, torch 2.15.0 with CUDA 13.2, transformers 5.24.0,
sentence-transformers 6.3.0, accelerate 1.16.0, LightGBM 4.7.0, scikit-learn 1.9.1, tree-sitter 0.27.0, SQLite 3.40.1
with FTS5, git 2.39.5. The new image layer installs the image list's 19 wheels less MAPIE: 18 wheels, 64,233,683
bytes, from pypi.org, on his word. The pod installs the same pins, and every SMOKE line prints them. The retriever
and both readers train through sentence-transformers on the transformers trainer: its cached contrastive loss for the
retriever, its cross-encoder trainer for the readers, with M13's masks, corrections and weights written as loss
classes of that library where its own do not take them (if its trainer cannot carry them, the transformers trainer
directly, as ORCH section 11 says). 16-bit arithmetic as CP 152-153. No tracker, no push to the hub, the hub set
offline. The hybrid and model B are PyTorch modules on PyTorch Geometric 2.8.1's message-passing class with sum
aggregation set explicitly (its relational layer's default is a mean), run by the shared training runtime. The
linear stage is one linear layer in PyTorch under M13's loss; the folds are scikit-learn's.

**Why.** A version is part of what was measured. A mean in place of a sum is a fault that trains without an error and
cannot count (N 9.5, N 13.2); a fault of that kind only makes results look plausible (D 6.3). The frameworks are the
ones his words ask for and the image already holds.

**Rests on.** N 9.5; N 13.2; D 6.3; record: research-tree/build/model-build/facts/IMAGE-LIST.md; record:
research-tree/build/MODEL-BUILD-ORCH.md; record: research-tree/build/MODEL-BUILD-STATE.md; record:
docs/program/hypotheses/one-model/counts/COUNT5.md.

**Refuted if.** A SMOKE line of the pod differs from the PC's in any version; or the new layer does not build with
the network off from the 18 hash-checked wheels (a dependency was missed: the list was read from metadata and no
resolver was run).

Units: mb-ENV (the layer builds offline; imports; FTS5; a 16-bit product on the card; no MAPIE). mb-TRAIN, mb-RETR
and mb-READ use the trainer named. mb-GMODEL (the sum-not-mean test of M11). mb-POD installs the same pins.

### M15. The fixture, the dates, and what the smoke test needs first

**Depends on.** Open point 15. DC 272-281 (the fixture's content; its questions and answers "come in a JSON file",
with no schema and no path); DC 228-232 and CP 266-267 (`test_from` from the models' cut-offs); the cut-off facts of
2 Dec (no card states one; the bound from release dates is 2025-06-11; later edits of the three model repositories
were not checked); MH 595-597 (examples marked by the cut-off); inventory C58 and C59 (what "equal" and "chance"
mean); ORCH section 1, rows 3 and 4.

**Alternatives.** The date: the release bound as it stands; the latest edit date of any model repository used; or
the first, after one read that settles which applies. The fixture: wait for Player 1's, or build a stand-in in the
contract's own names now.

**Ruled out.** The release bound as it stands: nobody checked whether a weight file changed after its repository was
created, and the copies we train from are the hub's current files (PD 545-546). Waiting: the contract says Player 2
builds against the fixture meanwhile (DC 298), and it is on no branch and in no folder of this PC.

**Choice.**
1. `test_from`. One read of the hub's file history for the three weight files in use (public model names only,
   nothing downloaded). If none changed after 2025-06-11, the date is 2025-06-11; else the day after the last change.
   Until the read is done, the date Player 2 gives is 2026-04-17, the day after the latest edit of any of the three
   repositories, which holds whatever the edits were. Every question carries a flag "asked after the bound" and every
   repository "created after the bound", and every reading is split by them (MH 595-597, 612-613).
2. The stand-in fixture. Its questions, answers, repository row and dates are JSON records under exactly the
   contract's column names (DC sections 5 to 7 and 9), so one typed reader serves the fixture and the corpus. When
   Player 1's fixture arrives only the JSON adapter can need a change, and every seam test runs again on it. It holds
   what DC 274-276 lists, and the cases this file's rules need: a pure insertion, a hunk in module-level code, a file
   created between a question's commit and its fix, a question whose two commits differ (M8); an event of 51 files
   and a question with two start kinds (M1); a file that changes with a right file inside the gap (M13); a
   repository row with stratum and probabilities (M9).
3. Rename detection: git's own, with the option and threshold Player 1's builder states in `meta.json`, and git's
   default until it is stated. Labels and inputs must agree on which file is which.
4. "Same inputs" means: the stores' rows (spans, word index, change facts, links), the text handed to the encoder
   for every span and commit, each fixture question's record and its row of exact columns are byte-equal after
   sorting between the cut clone and the full clone. Vectors are not compared; they follow from the text.
5. The shuffle test. Answers are shuffled between questions inside each repository. Chance is the level of a ranker
   that ignores the question: per repository, a uniform order's expected measure and the order by how often a file is
   an answer in training, averaged with M9's weights. The test passes when the shuffled model's interval holds that
   level or lies below it. It runs for the linear stage on processors and for the retriever on the PC's card in the
   smoke test (CP 264-265).
6. Before the smoke test: the new image layer; the search model's weights (547,945,013 bytes, his word); the stand-in
   fixture; the date above. A SMOKE line prints the versions, the card, the job, the steps, the loss at fixed steps,
   the examples seen, the checkpoint's hash, whether the resumed run equals the unbroken one, and the scorer's output
   on the fixture.

**Why.** The test must not hold anything a pretrained model may have read, and a later date can only shorten the
test stretch, never leak into it (D 6.1, D 7.1). A leak is silent (D 6.3) and is stopped where data is loaded, which
is what the seam tests check (D 9.4). Deciding when two records are the same file is entity resolution, and the two
sides must decide it alike (D 1.2).

**Rests on.** D 1.2; D 6.1; D 6.3; D 7.1; D 9.4; record: research-tree/build/model-build/facts/CUTOFFS.md; record:
docs/program/hypotheses/one-model/DATA-CONTRACT.md; record: research-tree/build/model-build/facts/EXISTING.md; count
first: the file history of the three weight files; count first: Player 1's `meta.json` (the gap, the rename option,
the draw's first-phase figures) and fixture, when they arrive.

**Refuted if.** Player 1's fixture fails a seam test that the stand-in passed (the stand-in lacked a case: it is
added before more is built on it); or a model's lead over the floor is larger on repositories created before the
bound than after it (MH 612-613: memory, not mechanism).

Units: mb-FIX (tests: two runs give the same commit ids; the planted token is in the clone and reachable from no
question's base commit; every contract column is read back; the added cases are present). mb-REPLAY (no leak; same
inputs as point 4 defines; property tests over generated histories). mb-EVAL holds the shuffle scorer and the chance
level. mb-SMOKE prints the SMOKE lines.

## Consistency across the decisions

- **One record, one baseline.** M1's table is read by the linear stage, the trees arm and the hybrid's tokens, on
  the folds of M2. Its offsets are the floor's own columns, so "the learned part at zero is the baseline" is one
  definition for M11's read-out, the trees' starting score (M13) and the floor.
- **No stage learns from a fit that saw its repository.** The pipeline's lists come from a merge fitted on a group
  apart (M2); the graph family's from out-of-fold fits (M2, M10); the hybrid's own list is read only at 7:30, where
  nothing trains.
- **Both families end the same way.** Spans scored by a reader with one loss and one content (M4, M5, M8), so one
  calibration and one set of measures serve both (M12).
- **One rule says what an answer is.** Right, unknown and possible negative are defined once (M8, M13) and used by
  every trained stage and every measure.
- **One set of weights.** M9's weights are the weights of the measures, of every loss, of the map and of the shift
  (M12); the calibration halves share no cluster with each other or with the validation group the result is read on.
- **Every prediction has its interval.** M7's segments are computed before the run and read with M9's interval.
- **What was timed is what runs.** Versions, batch and rate come as measured or with their recipe (M6, M14); the pod
  changes only the number of passes.
- **One model code.** Model B and every arm are switches of the hybrid (M3, M7, M11).
- **Tensions left standing and said.** The readers learn the untuned first stage's lists, and the graph family's
  reader the linear stage's 16 while it is used on the hybrid's: both are measured at 7:30 (M10). The retriever's
  loss departs from its publisher's by M13's corrections while its batch and rate come from a recipe tuned without
  them (M6): the stability check and M13's refutation watch it. C = 1,900 is the card design's figure while the mean
  is what the decision rule calls for: both are shown (M12). The interval is within-stratum only until the draw's
  first-phase figures exist (M9).

## Changes to the unit list

No unit of ORCH section 3 is added, removed or split. The rows that change:

| unit | change |
|---|---|
| mb-ENV | installs 18 wheels, 64,233,683 bytes; no MAPIE |
| mb-FIX | the stand-in holds M15's added cases; JSON under the contract's column names |
| mb-REPLAY | "same inputs" as M15, point 4 |
| mb-STORES | the link kinds of M1; landing test gains each kind against a hand-worked pair |
| mb-LABEL | landing test gains: the identity when the two commits are the same, a pure insertion, a module-level hunk, a file created after the base commit; carried ranges stored; both sets of weights of M9 |
| mb-GCOL | writes the manifest and asserts its count; landing test gains: a zero learned part gives the offset's order; first-stage arms gain "linear without the sampling correction" |
| mb-FLOOR | unchanged; the end check gains: its eight scores equal the table's baseline columns on the fixture |
| mb-ROWS | every sampled row with its probability; the two example orders; "no negative from a file the guard names" becomes M13, point 1 |
| mb-MERGE | Needs gains mb-GCOL; landing tests gain: folds disjoint by cluster, the LightGBM weight check, the rank-40 case |
| mb-RETR | landing test gains: the corrected loss against the full softmax over many draws |
| mb-GMODEL | one code with switches; the quarter reference job; landing tests gain: the masked hybrid equals model B; a sum, not a mean |
| mb-READ | one recipe for both families; landing test gains: both readers' inputs decode to the same content |
| mb-CALIB | "the miss share stays under its bound in simulation" is replaced by M12's tests |
| mb-EVAL | landing tests gain: the whole-rule simulation, the leave-one-out report, the chance level, the segments, the two readings of M5 and of M10 |
| mb-POD | the 3:40 encoding and the 4:20 refit cover the merge-fit group; the hybrid scores the validation lists before the reader's last reading; the reference drops last |
| mb-SMOKE | also runs the stability check and the three short runs (M6), the noise floor (M9) and the retriever's shuffle test (M15) |

One item joins the preparation stage, before `test_from` goes to Player 1: the read of the three weight files'
history (kind collect, Sonnet, public names only).

## What stays to be measured

| what | where in the plan | used until then |
|---|---|---|
| path types with support; the table's width and size on disk (M1) | when rows are first written, on the PC | the full grammar; nothing narrowed to fit the PC |
| ages of last joint changes; hops to right files beyond two links (M1) | the pilot | the old code's half-lives; restart 0.15 |
| how LightGBM spreads row weights (M2) | the fixture, at the merge unit's landing | row weights |
| each job's rate, micro-batch, the sharing service, the counters (M6) | the pod, 0:00 to 0:20 | 4 times the PC |
| rate stability; three short runs for the graph models (M6) | the smoke test | the recipe's rate; none for the graph models before it |
| validation questions per segment (M7) | the pilot | every arm planned |
| fall-back share of the line map; share of added files (M8) | the pilot | the rule as written |
| validation clusters per stratum; the draw's first-phase figures (M9) | the group draw; `meta.json` | the jackknife, within-stratum only, said on every reading |
| the noise floor (M9) | the smoke test | none: the rule is not applied before it exists |
| the whole rule's proposals on flat curves (M9) | a simulation on the PC, before renting | shown to him with the first proposal |
| units per training repository (M9) | the corpus | the cap at the median repository |
| events eligible as commit tokens (M11) | the pilot | the cap of 99 |
| the turn cost, r, and C per kind (M12) | our transcripts, on the PC | C = 1,900 and 10,200 side by side; two and three actions |
| clusters in the calibration half B (M12) | the group draw | repositories as units, questions beside |
| rows per question; the disk before the window (M13) | the pilot | 200 sampled unrelated files |
| the weight files' history (M15) | one read, before the date is given | 2026-04-17 |
| Player 1's fixture and `meta.json` (M15) | on arrival | the stand-in; git's default rename detection |
| the validation group against card 3's last half hour (M5) | the pilot | a draw per repository, the rest on the PC |

## For the owner

The five design documents left 15 places where a builder would have had to guess. Each is now decided once, from the
designs, the learning notes and our own measurements. Nothing was run. This is for your pass together with the card
plan; no code is written before it.

1. **The graph models' input table.** Open: the designs named kinds of columns, never a list. Decided: one table in
   nine groups (history counts, typed links, reach, similar past work, text and names, facts about the file), with
   every size and decay taken from what our earlier code really ran. From: the search notes behind the 26 Nov design
   and our old counting code.
2. **Which first stage feeds which shortlist.** Open: two designs disagreed, and none said how to stop a model from
   marking its own homework. Decided: the pipeline's lists are cut by a merge fitted on repositories set aside for
   it; the graph family's first stage is fitted five times, each time scoring only repositories it has not seen.
   From: the ranking notes.
3. **Model B.** Open: four definitions. Decided: it is the hybrid with one thing switched off, candidates looking at
   each other. From: the card plan, the latest design.
4. **The graph family's reader.** Open: no training loss was named. Decided: the same yes-or-no training as the
   pipeline's reader, so the two families differ in what finds the files, not in how the reader learns. From: the
   pipeline design and the calibration notes.
5. **The two reader sizes.** Open: different lists, inputs and example counts. Decided: the same list, text and
   order for both; how many examples each sees is computed from the speed measured in the first 20 minutes. From:
   the card plan.
6. **Speed and settings.** Open: 2.5 or 4 times your card; how batch and learning rate get fixed. Decided: plan at
   4, measure, nothing spans cards; settings come from runs that already tuned these models, with one stability
   check on your PC. From: the card plan and the GPU notes.
7. **The comparison's variants.** Open: two lists, and no prediction written down. Decided: the card plan's seven,
   the small reference they need, and for each the result that would prove it wrong, written now. From: both designs.
8. **What counts as a right answer.** Open: labels are lines, models rank files or pieces of files. Decided: one rule
   carries the changed lines back to the code as it was when the question was asked; files the fix creates are
   counted apart, for both designs alike. From: the data contract.
9. **Groups, error bars, more hours.** Open: four groups or five; how the error bar is computed; the bar for buying
   hours. Decided: five groups; error bars by leaving out one repository at a time; and **the rule for extra hours is
   stricter than in the card plan**: the six jobs are judged together, a job must rise by more than its own
   run-to-run wobble, and you are shown how often the rule would cry wolf. From: the notes on intervals; with six
   jobs each judged alone, the plan's wording could propose hours on noise up to about one time in four.
10. **The "top 16".** Open: of which list. Decided: the simple first stage's, for training; at the end the family is
    also read the way it would be used. From: the card plan.
11. **The hybrid's size.** Open: how many past commits, how sums are scaled. Decided: one question, 200 files, up to
    99 commits; sums scaled once per repository, so counts survive. From: the hybrid design and the neural notes.
12. **Needed or not.** Open: constants without values, and two faults the calibration notes found. Decided: one cost
    table decides body, pointer or nothing; **the safety margin is corrected** (as written it would have sent
    everything); results are shown at both values of the search cost, 1,900 and 10,200 tokens. One library is no
    longer installed. From: the calibration notes.
13. **Wrong answers in training.** Open: whether samples keep their odds; what "soon after" means. Decided: every
    sampled wrong answer is weighted back by its odds; "soon after" is the length of a piece of work, which your
    partner measures anyway; a question's own files are never used as wrong answers. From: the 26 Nov design and the
    ranking notes.
14. **Libraries.** Open: version numbers disagreed. Decided: exactly the versions in the image our speeds were
    measured on; the install is 18 packages, 64.2 MB, one fewer than asked before. From: the image as read today.
15. **Test repository and dates.** Open: no test repository on this PC; no model states what it was trained up to.
    Decided: we build a stand-in in the contract's own format; the test start date is 11 June 2025 if one more
    look-up confirms the model files were not changed later, 17 April 2026 until then. From: the contract and the
    look-up of 2 Dec.

Needs your word: the pass of this file and of the card plan; the installs (libraries 64,233,683 bytes, the search
model 547,945,013 bytes); the change to the gates. To agree with your partner: three entries in the corpus's
description (the length of a piece of work, the rename setting, two numbers of the draw).

Not built in this round, and said: places for files that do not exist yet, read-outs per kind of question, the
double-removal variant, a safety margin that learns from one repository's own finished tasks.

What stays to be measured: the table's width; the first 20 minutes on the cards; three readings in the smoke test on
your PC (a stable rate, three short runs for the graph models, the run-to-run wobble); the pilot's counts (validation
questions per segment, repositories per stratum, how many answers are new files, commits per question); how often the
hours rule cries wolf, by simulation; the search-cost table from our own transcripts; the model files' history, for
the date; your partner's test repository and corpus description when they arrive.


DONE
