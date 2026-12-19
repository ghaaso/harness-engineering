# The amended transfer record (step 3 of the kit's final-design round, the join)

Written by the head J3 (Fable, effort xhigh), 10 December 2026, on the last section of
`research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`. His words for the round are in
`research-tree/build/KIT-FINAL-DESIGN-STATE.md` (lines 7 to 21) and in `research-tree/build/KIT-REDO-STATE.md`
("His words for this round"); they outrank this file.

**Standing. Nothing here was run, built, measured, fetched or tried. This file designs nothing, chooses nothing and
judges no design.** It is a map over the work of thirteen carrying sessions: 3,601 account entries, of which 3,105
are carried as 558 blocks and 496 are listed as not carried, each with its reason. No block was moved, rewritten or
shortened; the blocks are in the group files, whole. Every size for the kit that a block gives is that session's
arithmetic on a field's law and is marked so in the block; none is a result.

**How each statement of this file is known.** Three marks, given at the foot of each paragraph of section 3 and
holding for the tables after it:
- *opened*: in this session I read the block's own "Law carried", "Condition carried" and "Competes with" lines in
  the group file (their first 450, 280 and 220 characters; 88 blocks). For five blocks of S6a (S6a-2, S6a-18,
  S6a-22, S6a-29, S6a-36) the law line was not reached that way and only the condition and the competes line were
  read; for S6a-28 and S6b-1 the law was read directly in the group file.
- *list*: taken from the carrying session's own list (c), (d) or (e), which I read whole. A key such as `c:S1#2`
  names row 2 of S1's list in `LISTS-c.md`; `d:` and `e:` name `LISTS-d.md` and `LISTS-e.md`; `r5:#3` is row 3 of
  the record's section 5 and `r6:#7` item 7 of its section 6.
- *index*: the row of `INDEX.md` alone, which holds the first 70 characters of a block's law, condition and size
  lines. A statement that rests on the index alone says what a block is about, not what its law gives.

A choice that leans on any block needs the block read whole, and where the block says "account only" or marks a
statement [account], the source opened first (CLAUDE.md rule 9).

Contents: 1 how to read the set · 2 the groups · 3 how the mechanisms of each group fit together or exclude one
another · 4 the places where mechanisms compete · 5 the measurements, cheapest first · 6 what changed against
`TRANSFER.md` · 7 what was never read, and what rests on an account only

---

## 1. How to read the set

T = `research-tree/build/units/kit-final/transfer/`.

| the need | the file | what it holds |
|---|---|---|
| the groups, how their mechanisms meet, the open places, the measurements, the changes to the record | `T/TRANSFER-FINAL.md` (this file) | pointers by block id; no block's content is repeated here |
| to find a block by id or by subject; to see whether a law, a condition and a size are carried and whether a source was opened | `T/INDEX.md` | one row per block: id, name, first group, the rest of its Group line, the first 70 characters of its law, condition and size lines, "opened" or "account only", and the line in `CARRY-<code>.md` |
| a decision: every mechanism that bears on it, at full strength | `T/GROUP-01.md` to `GROUP-10.md` and the nineteen `T/GROUP-new-<name>.md` | the blocks whole, each with its nine lines (From, In the field, In the kit, Law carried, Condition carried, Size carried, Group, Competes with, Opened). A block lies in the file of the first group its Group line names. The table of section 2 gives each file its final group |
| the blocks that bear on a group and lie in another file | the fourth column of `T/INDEX.md` ("rest of Group line") | a block names its other groups there. For the new names the blocks are listed at the end of section 2; for a numbered group, search that column for the number |
| a field read in its own order | `T/CARRY-<code>.md` (thirteen) | the same blocks in the session's order, with its head. A reader takes the whole or its five parts, not both |
| whether a field holds nothing on a subject, or holds it and it was not carried | `T/LISTS-a.md` | the 496 entries not carried, grouped, each group with its reason |
| a number of the platform or of a field (a cap, a lifetime, a limit, a price) | `T/LISTS-b.md` | plain facts as tables of fact, value and place |
| the full wording behind a row of sections 4, 5 and 6 | `T/LISTS-d.md`, `LISTS-e.md`, `LISTS-c.md` | each session's rows in its own words; the keys of this file point at them |
| a session's marks and how it writes ids | `T/PREAMBLES.md` | for example S8b writes the two O6 accounts' entries as O6g-n and O6m-n |
| what a session could not do, and what opening the sources showed | `T/CARRY-<code>-HANDBACK.md` | the three counts, the blocks on an account only, the places opened, the limits |
| the ten groups' own reasoning: what the kit's side would have to be, the derived sizes, whose limit each is; the quantities Q1 to Q14 and the relations R1 to R3 | `research-tree/build/units/kit-redo/TRANSFER.md` (the record, never edited) | this file does not repeat it; section 6 says where it no longer stands |
| what the last design lost on the way | `research-tree/build/units/kit-final/STEP1-MAP.md`, sections (c) and (d) | the pieces of item D, the eleven competitions and the 32 measurements set against v3 |
| the law itself | the accounts (`units/kit-final/accounts/ACC-*.md`, `units/kit-redo/FIELD-*.md`) and the texts under `research-runs\` | each block's From and Opened lines give the places |

Two things about the index. (1) Its law cell is empty for 48 blocks (most of S6a, some of S2 and S6b) because those
sessions write the label with a mark before the colon ("Law carried [mine]:") or a full stop after it; the blocks
hold the law. (2) "opened" in its eighth column means that at least one place of the block was opened by the
carrying session; inside such a block single statements can still be marked [account].

---

## 2. The groups

### 2.1 The ten of the record and the nineteen new names

The ten groups of `TRANSFER.md` section 3 stand as they are, each with the blocks whose Group line names it first
(456 blocks). The thirteen sessions named nineteen new groups (102 blocks). Set against each other by their blocks:

**One group under two names.** "Enforcement by the platform" (S4a's name) and "enforcement outside the model"
(S4b's name, used also by S3b, S5a and S6b) are one group: where a rule is held by a program in front of the
model's action, what such a gate sees, and which way it fails. S4b's hand-back says so ("S4a's pages are the wider
account of the same thing"), and S4a-25 and S4b-32 carry the same fact from two sets of pages (a gate that fails
lets the action through unless it is told otherwise) [opened]. Final group 15.

**A narrower name inside a wider one.** "The read table as a measurement" (S8a's name, used by S6a) lies inside
"measuring the result" (S7's name, used by seven sessions): both blocks of the first, S8a-24 and S6a-17, are about
how one table of counts is corrected and against which base it is read, and each names the other group in its
"Competes with" line [opened]. Final group 16, in two parts.

**Neighbours set under one final group, their parts kept apart.**
- "The job's description kept apart from its running" (S2's name) and "one narrow interface between the parts"
  (S5b's name). S5b-17 names S2-40 as "the nearest group of another session" [opened]. Both rest on one condition
  (a fixed written form, with no shared state behind it, so that each side can be changed and tested alone); they
  differ in what the form separates: the job from the kinds of worker (S2-40, S6b-41), and part from part (S5a-12,
  S5b-17, S3b-49) [opened]. Final group 14, parts (a) and (b).
- "The tree's own shape and upkeep" (S7's name), "the shape and sizes of a supply tree" (S8a's name) and "batched
  work through levels" (S7's name). S8a's hand-back calls the first two neighbours: one is the tree of summaries
  over the code, the other the tree that hands out work and text. They are set together here because their blocks
  give laws for the same quantities (the number of levels, the fan-out, what each level holds, when a level is
  made again): S7-27 reads a prefix as a path in the tree of areas, S8b-8 and S8a-3 both size the path, and the
  last two, with S7-3 of group 9, sharpen the same lines of the record (903 to 905) [opened; list]. S7-19 carries one law to three places, of
  which one is the upkeep of summaries (where it competes with S7-11) and one is the record's section 5, row 7
  [opened]. Final group 24, parts (a), (b) and (c).

**Standing alone**, each with the numbered groups it neighbours (table 2.3): locating (11), invalidation and reuse
(12), when the plan is made (13), how the kit's sizes are computed (17), the platform's forms of a worker (18),
running unattended (19), packaging the kit as one unit (20), search over the harness's own design (21), selection
turned into training (22), the life of a working part (23).

Final groups: 24. The numbers 11 to 24 continue the record's and say nothing about weight or order.

### 2.2 Every group file, its final group, its blocks

"Opened" and "account only" are the index's eighth column, counted per file.

| final group | name | group file | blocks | opened | account only | block ids |
|---|---|---|---|---|---|---|
| 1 | Width from independence that is made before the work starts | `GROUP-01.md` | 70 | 40 | 30 | S1-1 to S1-8, S1-14, S1-17, S1-29, S1-36, S1-45, S1-47, S2-1 to S2-9, S3a-2, S3a-4, S3a-7, S3a-21, S3a-29, S3a-52, S3b-1 to S3b-8, S3b-12, S3b-16, S3b-51, S4a-1, S5a-1 to S5a-11, S5a-39, S5a-40, S5a-51, S5b-1 to S5b-4, S5b-6, S5b-7, S5b-31, S5b-36, S6a-11, S6a-13, S6b-7, S6b-8, S7-14, S8b-6, S8b-10 |
| 2 | Starts prepared ahead and in excess; a reserve that fires by itself | `GROUP-02.md` | 22 | 17 | 5 | S1-25, S2-10 to S2-12, S3a-27, S3a-32, S3a-33, S3a-35, S3b-11, S3b-15, S3b-47, S3b-50, S4b-15, S6a-1 to S6a-5, S6a-8, S6a-12, S8a-7, S8a-14 |
| 3 | Accuracy from independent looks, with a reset between them | `GROUP-03.md` | 55 | 35 | 20 | S1-19, S1-26, S1-46, S1-48, S2-13 to S2-16, S3a-9, S3a-13 to S3a-15, S3a-18, S3a-42, S3a-55, S3b-25, S3b-35, S3b-54, S4a-23, S4a-27, S4a-29, S4a-30, S4a-36, S4a-37, S4b-29, S5a-30, S5a-41, S5b-21, S5b-23, S6a-6, S6a-7, S6a-9, S6a-14, S6a-21 to S6a-23, S6a-28 to S6a-30, S6b-28 to S6b-32, S6b-35, S6b-40, S6b-45, S6b-46, S7-16, S8a-25, S8b-2, S8b-5, S8b-31, S8b-34, S8b-39 |
| 4 | Many variants, a target held on display, the winners expanded | `GROUP-04.md` | 34 | 27 | 7 | S1-49, S2-17, S2-18, S3a-38, S3a-40, S3a-56, S3b-42, S3b-52, S4a-2, S5a-24, S5a-27, S5a-28, S5a-31, S5a-32, S5a-36, S5b-8, S5b-20, S5b-25 to S5b-27, S5b-30, S5b-32, S6a-18 to S6a-20, S6a-24, S6a-25, S6a-27, S8a-15, S8b-33, S8b-35 to S8b-38 |
| 5 | Control: layers of simple loops, the rate set at the bottleneck, no centre | `GROUP-05.md` | 70 | 59 | 11 | S1-33, S1-39, S1-40, S1-42, S2-19 to S2-27, S3a-24, S3a-36, S3a-44, S3a-46, S3a-48, S3a-50, S3a-51, S3a-53, S3a-54, S3b-14, S3b-19, S3b-23, S3b-26, S4a-6, S4a-9, S4a-31 to S4a-33, S4b-7, S4b-9, S4b-25 to S4b-28, S4b-35, S5a-16, S5a-25, S5b-15, S5b-29, S6a-35, S6a-37 to S6a-39, S6b-13 to S6b-15, S6b-17 to S6b-27, S6b-33, S7-12, S8a-1, S8a-8 to S8a-13, S8a-16 |
| 6 | A target computed before any design; the tree of prefixes; a model by strength | `GROUP-06.md` | 31 | 22 | 9 | S2-28, S2-29, S2-31, S3a-22, S3a-28, S3a-49, S3b-17, S3b-24, S3b-46, S4a-3, S4a-5, S4b-8, S4b-10, S4b-16, S4b-17, S5a-13, S5a-33, S5b-5, S5b-22, S5b-38, S6b-1 to S6b-6, S7-10, S7-24, S7-30, S8a-2, S8b-7 |
| 7 | Conversion per pass: the loop, the size of a piece, the end of a pass | `GROUP-07.md` | 33 | 23 | 10 | S1-37, S1-41, S2-30, S2-32, S3a-16, S3a-30, S3a-43, S3a-45, S3b-10, S3b-27, S3b-29, S3b-34, S3b-40, S3b-48, S3b-53, S4a-10, S4b-30, S5a-19, S5a-21, S5a-42, S5a-50, S5b-19, S5b-28, S6a-10, S6a-26, S6a-32 to S6a-34, S6a-36, S6b-9 to S6b-12 |
| 8 | State outside the worker: short runs composed through a kept record | `GROUP-08.md` | 49 | 27 | 22 | S1-50, S2-33 to S2-37, S3a-11, S3a-17, S3a-19, S3a-20, S3a-26, S3b-18, S3b-20 to S3b-22, S3b-32, S3b-38, S3b-44, S3b-55, S4a-11, S4a-13, S4b-14, S4b-18 to S4b-20, S4b-36, S4b-37, S5a-15, S5a-18, S5a-20, S5a-22, S5a-26, S5a-29, S5a-37, S5a-38, S5a-43, S5b-10 to S5b-12, S5b-16, S5b-18, S5b-37, S6a-40, S6b-37 to S6b-39, S7-18, S7-26, S8b-28 |
| 9 | What a worker is given to see (the session tree's fields), sub-groups (a) to (f) | `GROUP-09.md` | 68 | 49 | 19 | S1-27, S1-28, S2-38, S3a-23, S3a-25, S3a-34, S3b-13, S3b-33, S3b-36, S3b-39, S3b-41, S3b-45, S4a-4, S4a-8, S4a-14 to S4a-17, S4b-11, S4b-12, S5a-14, S5a-44, S5a-48, S5b-9, S7-1 to S7-6, S7-8, S7-9, S7-13, S7-20 to S7-23, S7-29, S8a-17 to S8a-23, S8b-1, S8b-3, S8b-9, S8b-11 to S8b-27, S8b-29, S8b-30, S8b-32 |
| 10 | Several writers on text that is not independent | `GROUP-10.md` | 24 | 19 | 5 | S1-18, S1-43, S1-44, S2-39, S3a-1, S3a-3, S3a-5, S3a-6, S3a-8, S3a-10, S3a-12, S3b-37, S3b-43, S4a-12, S4a-18, S4a-19, S4a-28, S4b-21 to S4b-24, S5b-34, S5b-35, S7-25 |
| 11 | Locating: the places a change touches, found before the work | `GROUP-new-locating.md` | 21 | 15 | 6 | S1-9 to S1-13, S1-15, S1-16, S1-20 to S1-24, S1-30, S1-31, S4b-13, S5a-46, S5a-47, S5a-49, S5b-14, S6a-15, S6a-16 |
| 12 | Invalidation and reuse | `GROUP-new-invalidation-and-reuse.md` | 8 | 5 | 3 | S1-32, S1-34, S1-35, S1-38, S3b-28, S5a-23, S5a-34, S5b-13 |
| 13 | When the plan is made | `GROUP-new-when-the-plan-is-made.md` | 5 | 1 | 4 | S2-41, S2-42, S3a-31, S3b-31, S5a-17 |
| 14 (a) | A fixed form between the parts: the job's description kept apart from its running | `GROUP-new-the-job-s-description-kept-apart-from-its-running.md` | 2 | 1 | 1 | S2-40, S6b-41 |
| 14 (b) | A fixed form between the parts: one narrow interface between the parts | `GROUP-new-one-narrow-interface-between-the-parts.md` | 3 | 0 | 3 | S3b-49, S5a-12, S5b-17 |
| 15 | Enforcement outside the model (under S4a's name, enforcement by the platform) | `GROUP-new-enforcement-by-the-platform.md` | 9 | 8 | 1 | S4a-20 to S4a-22, S4a-24 to S4a-26, S4a-38 to S4a-40 |
| 15 | Enforcement outside the model (under S4b's name) | `GROUP-new-enforcement-outside-the-model.md` | 7 | 5 | 2 | S3b-30, S4b-31 to S4b-34, S5a-45, S6b-34 |
| 16 (a) | Measuring: the result | `GROUP-new-measuring-the-result.md` | 14 | 10 | 4 | S3b-9, S3b-56, S4a-7, S4b-38, S5a-52 to S5a-54, S5b-33, S6a-31, S6b-16, S6b-36, S6b-47, S7-15, S7-17 |
| 16 (b) | Measuring: the read table | `GROUP-new-the-read-table-as-a-measurement.md` | 2 | 2 | 0 | S6a-17, S8a-24 |
| 17 | How the kit's sizes are computed | `GROUP-new-how-the-kit-s-sizes-are-computed.md` | 1 | 0 | 1 | S3a-47 |
| 18 | The platform's forms of a worker | `GROUP-new-the-platform-s-forms-of-a-worker.md` | 6 | 6 | 0 | S4b-1 to S4b-6 |
| 19 | Running unattended | `GROUP-new-running-unattended.md` | 3 | 3 | 0 | S4a-34, S4a-35, S4a-43 |
| 20 | Packaging the kit as one unit | `GROUP-new-packaging-the-kit-as-one-unit.md` | 2 | 0 | 2 | S4a-41, S4a-42 |
| 21 | Search over the harness's own design | `GROUP-new-search-over-the-harness-s-own-design.md` | 3 | 0 | 3 | S3a-37, S3a-39, S3a-41 |
| 22 | Selection turned into training | `GROUP-new-selection-turned-into-training.md` | 2 | 2 | 0 | S5a-35, S5b-24 |
| 23 | The life of a working part | `GROUP-new-the-life-of-a-working-part.md` | 3 | 3 | 0 | S6b-42 to S6b-44 |
| 24 (a) | The trees: the tree's own shape and upkeep | `GROUP-new-the-tree-s-own-shape-and-upkeep.md` | 6 | 3 | 3 | S7-7, S7-11, S7-27, S7-28, S8b-4, S8b-8 |
| 24 (b) | The trees: the shape and sizes of a supply tree | `GROUP-new-the-shape-and-sizes-of-a-supply-tree.md` | 4 | 3 | 1 | S8a-3 to S8a-6 |
| 24 (c) | The trees: batched work through levels | `GROUP-new-batched-work-through-levels.md` | 1 | 1 | 0 | S7-19 |

Blocks per final group: 1: 70; 2: 22; 3: 55; 4: 34; 5: 70; 6: 31; 7: 33; 8: 49; 9: 68; 10: 24; 11: 21; 12: 8; 13: 5; 14: 5; 15: 16; 16: 16; 17: 1; 18: 6; 19: 3; 20: 2; 21: 3; 22: 2; 23: 3; 24: 11. All: 558 blocks in 29 files.

### 2.3 The new final groups and the numbered groups they neighbour

| final group | named by | neighbours in the record | why it is not inside a numbered group |
|---|---|---|---|
| 11 Locating | S1; used by S4b, S5a, S5b, S6a | group 1 (the cut; section 5, row 11), group 2 (what can be prepared), group 9 (a) (what a worker is given); the record's section 9 | the record takes the places a change touches as given by "the map"; these blocks are how such a set is made and how wrong it can be |
| 12 Invalidation and reuse | S1; used by S3b, S5a, S5b | group 6, point 6 (a finished place is not run twice), group 8, group 1 (when a margin is still true) | the record has one sentence on reuse by equal key; these blocks hold what is redone after a change, where the redoing stops, and what a key has to hold |
| 13 When the plan is made | S2; used by S3a, S3b, S5a | group 1, point 2; group 2, point 5; section 5, rows 3 and 11 | the record has the question as two competitions; the blocks are the forms between their two sides |
| 14 A fixed form between the parts | S2 (a), S5b (b); used by S6b, S3b, S5a | group 2 (released before use), group 8, group 1 (the unit) | no group of the record says how the kit's parts meet |
| 15 Enforcement outside the model | S4a, S4b; used by S3b, S5a, S6b | group 3 (points 3 and 6), group 5 (point 6), group 8 (point 4), group 10 (point 1) | the record says what the looks are and how many; these blocks say what carries a rule so that it holds, and how it fails |
| 16 Measuring | S7 (a), S8a (b); used by S3b, S4a, S4b, S5a, S5b, S6a, S6b | the record's section 6; group 1 (the share s), group 3, group 9 (d) | the record lists what to measure; these blocks are how a result is measured and where each number can be read |
| 17 How the kit's sizes are computed | S3a | group 6 (a target before design), group 5 (point 9), final group 16 | one block: where closed forms stop and a model that runs takes over |
| 18 The platform's forms of a worker | S4b | the record's section 2 (R1, R3, Q14); group 1 (the unit), group 4 (point 1), group 6 (1 (a)) | the record has what a worker costs as a relation; these blocks are the six forms a worker can take on this platform |
| 19 Running unattended | S4a | group 5, group 7 (the way out), group 8 (point 4), final group 15 | the platform's stops that wait for a person, and a program's answer to each |
| 20 Packaging the kit as one unit | S4a | final groups 14 and 15 | the platform's unit of installation; nothing in the record |
| 21 Search over the harness's own design | S3a | group 4 (rounds; section 5, row 1), group 9 (f) | the object varied and selected is the harness, not a place |
| 22 Selection turned into training | S5b; used by S5a | group 4 (point 9), group 9 (f), group 6 | what is changed is a model's weights; S5b-24 states that for a local model it needs the owner's word and a written hypothesis first (CLAUDE.md rules 3 and 9) |
| 23 The life of a working part | S6b | group 7 (points 3 and 6), group 8, group 9 (b) | the record placed its one old entry (K8) in group 7; S6b's hand-back asks for it beside group 7 |
| 24 The trees: shape, sizes, upkeep | S7 (a), (c), S8a (b); used by S8b | group 9 (a), group 6 (1 (a)), group 5 (point 1); section 5, row 7 | the record takes the tree over the code and the tree of prefixes as given |

### 2.4 Blocks that name a new group second and lie in another file

From the index's fourth column. For "measuring the result" two of them lie in other new files.

| new name | blocks that name it second (their own file in brackets) |
|---|---|
| locating | S1-14 (1), S1-25 (2), S1-26 (3), S3b-41 (9), S3b-45 (9), S5a-11 (1), S5a-14 (9), S5b-25 (4), S8b-9 (9), S8b-11 (9), S8b-15 (9) |
| invalidation and reuse | S1-4 (1), S1-29 (1), S1-33 (5), S1-36 (1), S1-37 (7), S3b-50 (2), S5b-27 (4), S8b-13 (9), S8b-16 (9), S8b-28 (8) |
| the job's description kept apart from its running | S3b-5 (1), S3b-26 (5) |
| when the plan is made | S5a-29 (8), S5a-33 (6), S5a-44 (9), S5a-47 (locating), S5b-16 (8), S5b-30 (4) |
| how the kit's sizes are computed | S3b-14 (5), S6b-5 (6), S6b-18 (5), S6b-27 (5), S6b-35 (3) |
| measuring the result | S3b-53 (7), S3b-54 (3), S5a-4 (1), S5a-9 (1), S5a-35 (selection turned into training), S6b-8 (1), S6b-43 (the life of a working part) |
| enforcement outside the model | S3b-34 (7), S3b-55 (8), S5a-39 (1), S5a-43 (8), S6b-32 (3) |
| one narrow interface between the parts | S5a-11 (1) |
| running unattended | S3b-23 (5), S3b-47 (2), S6b-33 (5) |
| the platform's forms of a worker | S5a-6 (1), S5a-7 (1), S5a-37 (8) |

The other nine new names are named second by no block of another file. Four blocks of S4a that lie in numbered
files are the same subject as final group 18 without naming it: S4a-1 (group 1: one request sent by a program),
S4a-2 (group 4: the fork), S4a-8 (group 9: the subagent) and S4a-4 (group 9: what a worker of the session kind
carries on every request) [index].

---


## 3. How the mechanisms of each group fit together or exclude one another

Each group: what its blocks from different fields say together, where one sets a condition on another, and where
two cannot both hold at one place (those places are rows of section 4, named here as "place n"). The record's own
text for groups 1 to 10 is not repeated. At the foot of each group: which blocks were opened here, which
statements come from a session's list; every other block named rests on the index's row alone.

### Group 1. Width from independence that is made before the work starts (70 blocks)

*What independence is, and how far a program can show it.* The field on the structure of code gives the record's
"pieces whose reach does not meet" a test and a limit. S1-1 states a dependence as two accesses to one location,
one of them a write, in an order. S1-3 states what an analysis can answer: "independent (proved)" or "may
depend", never a proof of dependence; one place of unknown reads makes a set not runnable all at once; the
condition is met for statically resolved names in typed code and broken for names built at run time, reflection,
configuration and generated code. S1-4 orders the tests (cheap exact ones first, results remembered), S1-17 and
S1-45 and S5b-7 are three ways of forming pieces from the answer (own places of one slice; shards by ownership;
overlapping reaches merged into hulls), S5b-2 and S8b-10 say that each stage has its own unit of independence and
which work needs the whole. All of this stands on final group 11: without the sets of places written and read
before the round, S1-8's condition is not met.

*The cut.* Borders by a rule come from four fields and fit as one arrangement with different counts behind it:
equal pieces with fixed borders (S5a-1), by length, by counted load or with the border put into a gap between
coupled units (S3b-2, S3b-3, S3b-4), by estimated load corrected from the last imbalance (S7-14), as the shape of
a distributor (S6b-7, whose own condition, identical channels, is broken: places differ and only the form of the
request is alike). S3a-2 adds the bound measured on model sessions: useful width is bounded by the count of
disjoint units, and the cuts measured there were made by a model, not by a program. The blocks exclude one another
at the count and size of pieces: one block per slot (S1-2), 1.845 pieces per slot with a floor of 26 (S3b-1), an
optimum with more pieces than workers (S5a-5), the outermost independent level (S1-7), a split on demand after k
start costs with tokens at most (1 + 1/k) times the one-hand tokens (S1-41, filed in group 7), and the tree
code's law that every overhead falls as the grain grows (S7-15, filed in final group 16): place 12.

*What crosses a border.* Three forms in the record's own field (S5a-2), two more in its code (S3b-6), a border
moved so that nothing spans (S3b-4), a false dependence removed by private copies and a join after the barrier
(S1-5), a forwarding form that keeps the old name alive (S1-47), regions that overlap or hold copies (S7-28, in
final group 24): place 13. On the margin itself two blocks narrow the record. S1-8: a margin cut from the base
text is valid exactly for the reads whose last writer in the round is no one; a read whose last writer is another
piece of the same round is a flow dependence, and the base text is the wrong value for it. S3a-7's measured margin
(about 130 tokens, 98 %) is a description of the neighbour's finished change, which is that second class. S8a-19
(group 9) adds that across a border of the chromatin field's kind the base reads stay standing, so a registered
read across a border does not by itself say that a margin was too narrow.

*Order, release and the limits of width.* Release by inputs with no ring (S2-3), any order that keeps every
dependence forward (S1-6), stubs first and levels with a barrier (S3a-4), no barrier (S2-8), the whole graph
planned in one request (S3a-29), stages joined by queues (S3a-52). The serial share s has a floor and sizes now:
the field's own s was about 0.5 % against about 6 % for the designs that kept their merges, which at four workers
is 3.9 against 3.4 (S5a-1); precise locating does not parallelise and sits in s (S1-14); what stays central grows
with the job (S5a-9); speed-up differs by stage and a short stage gets slower as machines are added (S5b-1); the
best width is a property of the kind of job (S5b-31); below a threshold of work per unit of overhead nothing is
spread (S2-5); a system of helpers spent about 15 times a chat's tokens against 4 for one agent (S5b-36).

*The unit and what stays shared.* The platform's single request sent by a program (S4a-1) is the record's unit;
S2-6, S2-9 and S5a-4 state what it may see and that the same checks pass at any width (the identical result is
broken by the platform). What stays shared is read rarely and in bulk (S5a-7, S5a-8, S2-7, S3b-5), a whole-job
figure is gathered in parts (S5a-3, S3b-12, S5b-6), and S6b-8, S6a-11 and S6a-13 carry the laws of many alike
(the faulty one named from shared measures; random draws and what the rare draw costs).

Opened: S1-3, S1-8, S3a-2, S6b-7, S1-41, S7-15. List: `c:S5a#1`, `c:S3b#1`, `c:S5b#16`, `c:S8a#6`.

### Group 2. Starts prepared ahead and in excess; a reserve that fires by itself (22 blocks)

*The reserve.* Genetics carries the record's law whole with three additions: a unit's spares are held once its
start has fired and under slowing the reserve goes to units in work (S6a-2); starts have unequal weight and an
order fixed before the run (S6a-4); what is held armed must stay valid while held, which for a prefix read by a
model is its cache life (S6a-8). S6a-2's condition says that firing by chance is one of two hypotheses of the
field and that the other was not read. Laboratory scheduling gives the lap as a rule in numbers: a second start
when a place's elapsed time passes c times the median of its kind, only after a share phi of the kind has
finished, with a floor, c = 3 and phi = 0.9 in one system and c = 2 on the mean in another; at phi = 0.9 the rule
acts on the last tenth of a kind only, and a kind with few places has no statistics and falls back to a fixed lap
(S2-11). The archives add what is done to the first attempt at its limit (S3b-47) and that at the tail the last
tasks take the idle capacity (S3b-15). Timer, chance per unit of time, a time-out that replaces instead of adds
(S2-34, group 8) and a slow place predicted and cut finer before the round (S5a-10, group 1) all want one place:
place 37.

*Starting ahead.* The agent papers give the law the record's row 5 lacked: with the next place started on the
guess that its predecessor passes, hits per step tend to q / (1 + q), the share of a chain's time saved is about
that times the check's share of a step, and a miss throws away one written place (S3a-33, with S3a-32 and S3a-35).
It needs the steps to be independent (Q9). It spends spare writes on the next place, where the reserve spends them
on the same place: place 35.

*Excess by growth.* The vessel field makes paths in excess where need passes a threshold and then tests each for
redundancy by two conditions a program can decide (S8a-14); its reason for the excess is that placement is random,
which is absent where a program names the places from the map; excess with weak removal gives a dense and badly
supplied network. S8a-7 states what a block does to everything below it. This excludes the record's "three to
five times over" only for places the map cannot name before the round (place 2).

*Set up once; closure.* State set up once and shared (S2-10, S3b-11 with its lock and its check before reuse, S2-12,
S3b-50); a worker's givens are a snapshot taken at its start (S4b-15); preparation closed while the run lasts
(S6a-3), against a built system that extends its plan after every edit (S1-25) and follow-on work read from a
worker's last output (S3a-27): place 3. S6a-1, S6a-5 and S6a-12 hold the sizes of the excess, the stretch with no
start and the law of any k of n.

Opened: S2-11, S3a-33, S8a-14; S6a-2 (condition only). List: `c:S6a#12`, `c:S6a#13`, `c:S6a#14`, `c:S8a#12`.

### Group 3. Accuracy from independent looks, with a reset between them (55 blocks)

*The count of looks.* Five blocks from four fields each put a condition on the record's n = ln(e/e0)/ln(m); none
excludes another, and all wait on Q9 and Q10. Chemistry: the field's law is a sum over kinds of cause, each kind
multiplied only by the looks that are independent of that cause, so one e0 and one m overstate what the looks give
(S6b-28). Genetics: m to the power n is a floor reached only as the pace goes to nothing, it needs a one-way step
between two looks and looks that act by throwing out (S6a-28); two ways of telling at one exit count as the
stronger alone (S6a-30); driven too fast, the first look is skipped (S6a-29). The immune field: looks that are
overlapping pulls on one pool of faults follow a saturating law, faults left = A(0)/(1 + B), not a power
(S8b-31); and a look has a second strength the record does not hold, the share of sound places it refuses or
spoils, so that a look is worth applying only while e/(1 - e) is above the price times that share over its catch
(S8b-39). The tree code: the part of an error that belongs to the cut falls as M^(-1/2) under cuts drawn anew and
the rest does not (S7-16). Places 38 and 39.

*What a layer is worth.* Its testing (S6b-29: tests more frequent than demands), the ceilings on what may be
claimed and the one figure for partial dependence, 6 in 100,000 against 1 in 100,000, for people (S6b-30), common
cause (S6b-31), a hold that is always being made (S6a-9), the thing itself measured in a form that shows when it
is stuck (S6b-32). The platform's part of this is in final group 15: a gate that fails is open by default.

*A look by a model.* On one side of the record's row 10: a check made of model turns is a soft critic and the
field reports self-critique lowering results (S1-48); in three published codes the critic is the same model on the
same record and mends or overwrites, so that by the record's own conditions none counts as a layer (S3b-35); two
like passes caught none of five faults of a kind neither looked for (S5a-41); a judge that knows the outcome
(S3a-55). On the other: measured agreement of model judges with people (S3a-15), layers of unlike kinds (S5b-21),
the platform's two built-in forms of a model gate with their limits (S4a-29), who may end a run (S3a-14).
Place 10.

*Few tries.* A limit on tries inside a fixed lifetime selects, on a model whose critical assumption (near variants
of a good one are good) is not known for code (S6a-22); a scarce judge with a deadline (S6a-23, S8b-34); the
record of the last test wiped (S6a-21); the count carried on the item and inherited (S8a-25); a cut attempt
dropped, not mended (S5b-23). Against them: counted, removable marks before discard (S6a-36, group 7), ten to
fifteen rounds against a sound critic (S1-48), the platform's loop back to the same worker (S4a-30). The piece's
own check in the worker's hands (S3a-9) stands against a scorer kept out of the writer's sight (S3a-42):
places 4 and 41.

*Order and platform.* The record's order of looks, cheapest first, has no counterpart among several gates on one
event of the platform: all run at once, every time, and the most restrictive answer holds; an order exists only
inside one gate or across events (S4a-23). Errors at the earliest stage a program can see them (S2-13), the gate
before the step that cannot be undone (S6a-6, S6a-7), one small real piece before the width (S4b-29), a coarse
screen over all and the exact method for the few (S6b-35), protection ahead of the part (S6b-45), the cause before
the remedy (S6b-46). Tests: which test sees which place (S1-19), a failing check says where a rule is broken and
not where the change belongs (S1-26), batches with a culprit search (S1-46), tests from checked runs (S2-15,
S2-16), a check that could not run is a third outcome (S3b-54). S8b-2 and S8b-5 carry the law of codes that stand
apart.

Opened: S6b-28, S8b-31, S8b-39, S1-48, S3b-35, S4a-23; S6a-28 (its field and law lines, in part); S6a-22 and
S6a-29 (condition only). List: `c:S6a#5`, `c:S6a#6`, `c:S6b#4`, `c:S7#15`, `c:S5a#18`, `c:S3a#12`, `c:S4a#9`.

### Group 4. Many variants, a target held on display, the winners expanded (34 blocks)

*How many.* The record's M from the pass share is bounded from five sides. In tries the gain of M attempts is
(1 - (1 - q)^M)/q, never above 1/q (S5a-24). Ten candidates of one proposer were worth about 2 to 2.5 independent
tries (S5a-36); 0.30 a try and up to five tries gave 0.53 where independence gives 0.83 (S5b-26). With a vote in
place of a check the gain stops near nine in ten (S5b-20). Selection itself loses: on one benchmark the selector
lost 30 of the 126 cases in which a right variant existed, variants made different by their inputs gave more than
the same number made by sampling, and a check written by a model was right for 44 % (S1-49). Every branch started
is paid whether or not it adds to the chance (S3a-33, group 2). S3a-40, S3a-56 and S6a-27 (a start only on several
independent signals) belong to the same place: place 30.

*Rounds and what they need.* The selection cycle (S6a-18, S6a-19, S6a-20, S6a-25, S8b-38), a deciding process
that picks the next test from all results (S2-17, S2-18, S5a-31, S5b-30), stages of rising cost (S3a-38, S5a-27,
S5a-28), a search made small (S5a-32, S5b-32), tested when made (S8b-37), a shared store of what failed attempts
showed (S5b-27). Several of these need a score with more than two values (S6a-19, S2-18, and S3a-37 in final
group 21); where a place's check only passes or fails they have nothing to grade. S6a-18's condition notes that
the exit not depending on quality is a setting of the field's model. Variants at once or one after another:
place 32.

*One prefix or several.* A variant on a shared prefix is cheap (the record's point 1; the fork, S4a-2; a run
branched by copying its environment, S3b-52) and, by S5b-26 and S7-16, alike: place 31. S5b-25 holds a funnel with
precision before recall in what a worker is given; its condition says the ground for it (a miss can be recovered
by a later search) holds for a worker that loops and is broken for a worker of one request.

*What is kept, and memory.* The first to be ready wins and starves the rest (S8b-35); the order of meeting fixes
the answer (S8b-36); a loser's material moves into the one that stays (S8a-15); divergences are scored where they
occur (S5b-8); a failed member of a map is retried once or dropped (S3b-42). Growth on a hit falls with what is
already held, with a discount time set by how fast the code changes (S8b-33). S6a-24 lists pressures that do not
select. Places 1, 33 and 34.

Opened: S1-49, S8b-33, S5b-25; S6a-18 (condition only). List: `c:S5a#6`, `c:S5a#7`, `c:S5b#7`, `c:S5b#8`.

### Group 5. Control: layers of simple loops, the rate set at the bottleneck, no centre (70 blocks)

*Layers and the late reading.* Three fields agree on the structure and each adds a size. Chemistry: adjacent
layers a factor of four apart, so that with requests of half a minute at most four layers of loops fit between a
request and the five-hour window (S6b-17, S6b-23, S6b-25, S6b-26). Vessels: a fast loop whose sensor resets cannot
hold a level, and the level is held by a slower loop that integrates (S8a-10). The learning bank: a loop on a
reading tau old acts no faster than once per 0.64 tau to 1.9 tau, a runaway that doubles in T can be held only if
tau is under 2.9 T, and the delay goes only if tokens are counted where they are spent (S3a-50, S3a-54). The
back-off is then the reading's bias plus the spend rate times (reading delay plus time to stop), the time to stop
being the longest request in flight since a sent request cannot be called back (S6b-20); the platform's own caps
are in turns and money (S4a-6), and width is the smaller of a count limit and the token rate over what one worker
spends a minute, on two meters, one shared and one per model family (S4b-7). All of it waits on how late the
meter's reading is (section 5).

*Where the rate is set.* The record's bottleneck rule (S6b-21 holds its sizes) meets a second mechanism from the
vessel field: one head held at the root, every area drawing by its own need, the valve one tier above the end
units (S8a-9, S8a-8). S8a-9's condition: by R3 the kit's source is already at or over its sustained rate, where
the total is fixed and what one branch takes another loses (S8a-7). A third: capacities that grow and shrink by a
local rule (S8a-12), which under a fixed total tips into one path unless need is signalled upstream (S8a-13).
Place 54. S6a-35, S6a-37, S6a-38 and S6a-39 carry the cell's overload response and its ceiling.

*What is held constant.* The active limits first, then variables whose constant set point loses little; with five
limits at most 32 regions; the method needs a model good enough to find the active limits, which is not had
(S6b-19, S6b-18, S6b-24). Stocks and their time constants (S6b-13), several steady states and a cliff (S6b-14), a
pool that saturates (S6b-15), the snowball in a loop with recycle (S6b-22), debottlenecking in order of ease
(S6b-27), alarms kept within what can be acted on (S6b-33). Places 9, 55 and 56.

*The centre and the hand-out.* The ceiling of a centre depends on what one decision costs: about 4 a second for a
centre on a database, 10^3 to 10^6 in memory (S2-19, S5a-16, S5b-15); a level of N_k units may hold a place
N_k / T (S8a-1). For any dispatcher that never leaves a slot idle while a place is ready the finish is at most
W/p + S, with nothing known about durations (S1-39), and more slots or shorter tasks can finish later within a
bound (S1-40). Who decides what runs next on the platform: a model turn by turn, a script, a program inside or
outside the session (S4a-9, S4b-26, S4b-27, S4b-28): place 16. Waiting by event (S2-27, S3a-24, S3b-26, S4a-32,
S4b-25): place 60. Admission, back-pressure, pool size, a stock of ready work, order among ready work (S2-20 to
S2-26, S3a-48, S5b-29, S3b-19): places 49 and 52. One pool against partitions (S3a-44, S3a-46, S3a-53): place 53.

Opened: S6b-17, S6b-19, S6b-20, S8a-9, S8a-10, S8a-12, S3a-50, S4b-7, S1-39. List: `c:S2#1`, `c:S4a#14`,
`c:S8a#9`, `c:S6b#7`.

### Group 6. A target computed before any design; the tree of prefixes; a model by strength (31 blocks)

*The two cascades.* S6b-1 restates the condition of the pinch: a quantity can be given such a target only if it is
used up when used and moves one way along a scale of quality. Tokens by tier have that form (R_k = R_(k-1) + S_k
- D_k from the strongest tier down); text already paid for does not, because a cached prefix is not used up by
being read, so for text only a floor carries (the union of the distinct text, each token fresh once), which is a
count and not a cascade. For tiers the cascade holds only if each tier has its own supply; on one meter with
weights there is no pinch. The platform's pages bear on both halves: there are two meters, one shared by all
models and one per model family (S4b-7, group 5), and the cache belongs to the model, so text shared across k
models is written k times (S4b-8, S4a-3, S4a-5). The record's two cascades therefore cross: a tree of prefixes
wants every place of an area on the model that wrote the prefix, a cascade of strength wants each place on the
weakest model that passes it (S4b-16, S2-31, S5b-22, S5b-31): place 50. S6b-2 to S6b-6 carry what follows from
the pinch, the order of design from the core outward and steps joined without isolation.

*The tree of prefixes.* The cache's law: a prefix P read by n requests, none further apart than its life, costs
w P + (n - 1) r P; one request marks at most four cached levels; a read through root and area renews both
(S4b-8). The tree code sizes the tree: all prefixes together go as N and not N log N when a far summary is held
once at the highest level that can use it unopened, and the leaf has a best size where the list part and the near
part balance (S7-10). The vessel field gives the partition at every level and bounds the leaves from below
(S8a-2). The platform holds its own fan-out's later starts until the first response begins, at most 5,000 ms, so
that they read one cached prefix (S5b-38). A shared fact copied into every record is free only where repeats are
stored once (S5a-13, S5b-5); sending the small side to every worker is a serial step (S3b-17); S3b-24 and S2-29
carry the shared opening and the bounded wait for a warm place. The shape of this tree is final group 24.

*Costs, keys, plans.* Tokens counted by kind (S3a-28), thinking as output that is not the answer (S4b-17), the
standing context every worker starts with (S4b-10), a model per role (S3a-22, S3b-46). Reuse by a key made from
content finds exact repeats only (S2-28, S7-30, S8b-7); the rest of reuse is final group 12. Plans on stacked
estimates (S7-24), the plan as an AND-OR tree chosen by cost so far plus estimated cost to come (S5a-33), a target
turned into a price (S3a-49).

Opened: S4b-8, S7-10, S8a-2; S6b-1 (its kit, law and condition lines read in the group file). List: `c:S6b#1`,
`c:S6b#2`, `c:S4b#11`, `c:S4a#8`, `c:S5b#4`.

### Group 7. Conversion per pass: the loop, the size of a piece, the end of a pass (33 blocks)

*How long a pass is.* One trade, seen from three fields, with what a start weighs (Q3) as its unknown. Stages in
series approach the best fast (ten reach 97.6 % of the limit), but positive order is not shown for any model and
every fresh stage pays a start (S6b-9). The best end of a run counts the start-up: (t + t_d) dX/dt = X, which for
first-order progress ends at X = 0.44, 0.68 and 0.88 for start-ups of 0.2, 1 and 5 time constants; a start that
costs nothing has the shortest runs (S6b-12). A held loop pays n w0 + a n(n - 1)/2 of input over n steps, and the
published loops bound n alone (S3b-29); a worker's requests number its batches of tool calls plus one (S4a-10).
S1-41 gives the same trade without any estimate of sizes. Places 58 and 12. S6b-10 and S6b-11 hold the choice of
form by the order of right work and of faults, and production rate against conversion per pass: place 57.

*The loop's load.* The check carries r / (1 - f); that law is conservation of flow and holds whatever the
arrivals, while the queue and time forms need Poisson arrivals, exponential service and routing without memory,
none of which the kit's rounds give (S3a-43, S3a-45). The same law holds at the level of single replies rejected
for form (S3b-30, final group 15).

*After a failure.* The ladders (S2-30, S5a-19, S3b-27, S3a-16), a later attempt on a lighter path (S3b-10), the
valid part kept and only the remainder asked for (S3b-34), mend or mark by a counted and removable tag or give up
(S6a-36), a stuck item undone in part by force (S6a-34), a cheap first tier and a costly second for a tenth
(S6a-32), a named waiting state (S6a-10), a phase ended by its own clock (S6a-26), failures sorted by the part
they implicate, of which retries reach only the worker's own (S5b-28), repair from the error message (S5a-42).
Place 4.

*The hand-back.* "Unsure" has a stated worth and a break-even (0.55 under the field's table: S5b-19, S3b-53); with
the right to refuse one system did 66 % right, handed back 21.9 % and did 11.6 % wrong (S5a-50). S2-32, S1-37,
S3a-30, S4b-30, S3b-40, S3b-48, S5a-21 and S6a-33 hold the size of a batch, the unit redone whole, the loop's two
failures, the brief, where effects live, how an episode ends, a worker that carries on, and a tool for the one
slow step.

Opened: S6b-9, S6b-12, S3a-43, S3b-29, S1-41; S6a-36 (condition only). List: `c:S5b#10`, `c:S5a#17`.

### Group 8. State outside the worker: short runs composed through a kept record (49 blocks)

*Sufficiency.* One field obtains it by the order of writing: the record is written first and the run is made from
it, so the record holds all the worker was given; its weaker case is the kit's, since the code that ran is a
hosted model known by name only (S5b-10, with S5b-11, S5b-18, S2-36, S3b-18, S3b-21, S3b-22, S2-33, S3a-19,
S7-26). The record's "finest at the transitions" gets a second error that pulls the other way: a record too fine
for the data is noisy, and a field of the record filled only a handful of times carries no information (S5a-26).

*What crosses.* Results only, with the prompt rebuilt (input over R rounds R w0 + b R(R - 1)/2: S3b-32); a summary
in fixed sections (S3b-38); keys in place of objects (S3b-44); what a successor is given, state or also the path
(S3a-11); a record built from what the incoming side needs with a cross-check by it, where the field's two-way
exchange is broken because a successor cannot question a worker that has ended (S6b-38, S6b-39); a tree of agents
whose orders and reports cost 15.9 tokens spent per token held (S5a-37); S5a-29, S5a-38, S3a-20, S3a-17, S4b-37,
S5b-37. Place 29.

*The platform's own hand-overs.* Compaction costs r W when warm and loses the early, standing instructions; a
worker of one request never compacts (S4b-14, S4a-13); where a value lives decides how long it lasts (S4a-11);
transcripts, revival and what a stopped process loses (S4b-18, S4b-19); the three classes of where state lives at
a hand-over (S4b-20); what fails without a sign (S4b-36). Place 28.

*Loss and starts.* A lost worker's task returns (S2-34, S5a-18, S5a-20, S5a-22, S3b-20), capacity that can be
taken away (S2-35), lifetimes of what is kept (S2-37), starts as the share of incidents (S6b-37), preconditions
checked by a program before a start (S3b-55, S5a-43), rules of order nobody wrote down (S5a-15), the hold that
belongs to the work (S6a-40), the fast copy kept until the slow store holds the item (S8b-28), many workers
writing through a host that only serves (S7-18), S1-50 and S3a-26.

Opened: S5a-26, S5b-10, S4b-14, S3b-32, S4b-20, S6b-38. List: `c:S5a#19`.

### Group 9. What a worker is given to see (68 blocks, in the record's six sub-groups)

**(a) Summaries and the opening rule** (S7-1 to S7-6, S7-8, S7-9, S7-13, S7-29; S1-27, S1-28; S2-38; S3a-23,
S3a-25, S3a-34; S3b-13, S3b-33, S3b-36, S3b-39, S3b-41, S3b-45; S4a-4, S4a-8, S4a-14 to S4a-17; S4b-11, S4b-12;
S5a-14, S5a-48; S5b-9). The tree code's own rules exclude each other at one place. The fixed rule of size over
distance fails without bound where a large node's used part sits next to the place, and is safe if distance is
measured to the node's nearest member (S7-2); it can be applied before the round. Opening by estimated error needs
per node a number that bounds what its summary leaves out, and a scale, so it cannot be applied before anything
of the round is known (S7-4). One list shared by an area is the tailor-made list times (1 + x) and is the cheaper
when the places per prefix pass w(1 + x)/(1 - r(1 + x)) (S7-6). The record's "about 40 summaries" is 150 to 780
by the field's list per level (S7-3) and 35 or 25 by the tree of scales (S8b-8, final group 24). The other fields
hold other rules for the same place: by reference count (S1-28), by cause (S1-27), a pick told to lean towards
including (S3b-45), scored chunks (S3b-41), a lookup through a slot in the reply (S3b-36), each candidate
summarised by its own request (S5a-48). The platform bounds what a program can put into a window (S4a-14) and
what it can register of a worker's reads, which makes a count of misses a lower bound (S4a-16). Places 17 to 20.

**(b) A fixed store** (S7-20 to S7-23; S8a-23; S8b-25, S8b-30, S8b-32). Three laws fit as interval, count and
share: keeping a prefix alive pays when its next real use comes within T_L times w/r (S7-20); no more than
p T_L / t prefixes can be kept alive by real work (S7-23); the share of a fixed store goes as the need to the
power 1/(1 + alpha) above a cut-off, which for a prefix (a miss is one cold read, bounded) is the cut-off form
(S8b-32). All three wait on Q3 and Q4. S7-21 and S7-22 hold which entry is dropped; S8b-25 that going over the
record is a fixed amount. Place 2.

**(c) Tags, separation, recall** (S8b-9, S8b-11 to S8b-19). The record's "the sparse form is not needed" is kept
for a program's arithmetic; the blocks add a bound on what any such tags can tell apart, the degrees of
separation, that the spread and not the mean decides a top-few choice, the switch between recall and separation
at half the features shared, and the bounded capacity of recall by likeness. Place 48 (the key of reuse).

**(d) The fold** (S8a-17 to S8a-22). Three laws with sizes where the record had "no law carries": contact as a
power of distance, a border made by contact added inside it (reads = base + added; a table summed over runs shows
a border that single runs cross often: S8a-19), reach as speed times stay (S8a-20). Two organisers, nearness and
kind, overlap on the same scales (S8a-22), which a cache by exact prefix admits only nested: place 22.

**(e) A few parts that address a large range** (S8b-1, S8b-3). **(f) Replay and the two learners** (S8b-20 to
S8b-24, S8b-26, S8b-27, S8b-29; S5a-44). Two stores with opposite step sizes, where a store rewritten whole at
each update is a learner with a large step and loses old items (S8b-20); acting by the larger of two confidences,
with the count at which planner and habit cross measured per kind (S8b-27); a measured predictor of what is gone
over again (S8b-21). Places 72 to 75.

Opened: S7-2, S7-4, S7-6, S7-20, S7-23, S8b-32, S8a-19, S8b-20, S8b-27. List: `c:S7#4`, `c:S8b#2`, `c:S8b#3`,
`c:S8b#5`, `c:S8a#2`, `c:S8a#17`, `c:S4a#17`.

### Group 10. Several writers on text that is not independent (24 blocks)

*When a writer's reads are tested.* Before the write, on declared reach: started only if its reach meets no
running piece's, and at full strength of "fail closed" all six measured pairs ran one after another (S3a-6). At
the write, on the versions read: lands if and only if every given text is unchanged, with "mostly disjoint read
sets" a property of the cut (S3a-1). After it: separate copies joined through tests (S3a-5), a reconciling model
(S3a-12), and the fault two sound writes make together, found from pairs whose registered reads reach into each
other's written text both ways (S7-25). S1-18 gives a test of interference without a run and S1-43 the measured
rate at which merges clean as text still fail (about 8 % by that study's own percentages). Place 61.

*Talk, and what the platform adds.* A message counts only if read before the first edit (S3a-10); on the platform
delivered means queued (S4a-19), a message is read between tool calls, and a worker of one request has no gap in
which to read one (S4b-24). A copy of the tree per worker (S4a-18, S4b-22), a tool call answered by a program
(S4a-28), an update lost between a read and a write of one store (S4a-12), one worker per record (S4b-21), a
writer's work kept and landed (S4b-23): place 62.

*Practice at larger width.* Accounts from 16 and from hundreds of writers, not measured in the papers' sense: a
lock shared by 20 gave the throughput of 1 to 3, a gate of full correctness made the work serial, decisions were
recorded with checked references; the same account accepts a steady low error rate inside the run, against the
record's group 3 (S5b-34, S5b-35). Places 45 and 65. S3a-3 (a boundary held only by an instruction is crossed),
S3a-8 (two requirements on one code under each arrangement of two workers), S2-39, S1-44, S3b-37 and S3b-43
complete the group: places 63 and 64.

Opened: S3a-1, S3a-6, S5b-34, S7-25. List: `c:S1#3`, `c:S4a#18`, `c:S4b#13`, `c:S5b#15`.

### Final group 11. Locating: the places a change touches, found before the work (21 blocks)

Two kinds of answer that are not interchangeable (S1-3 says so in its own words). A program's superset: what a
change can affect is forward reachability in a dependence graph, a superset by construction that can be
everything, and coarser on a map with one node per symbol (S1-9); matched calls and summaries (S1-10, S1-13);
coarser analyses stay supersets (S1-11); a rule table from the kind of change, usable beforehand only where the
request fixes the kind (S1-24); where a name cannot be resolved the worst is assumed (S1-15). A ranking: stages by
a model, whose recall is the product of what each stage keeps (0.82, 0.58, about 0.50 on one benchmark) and where
more text per stage lowered recall (S1-23); co-change rules (S1-30); a learned ranker (S1-31); retrieval as tools
with a stop rule (S5a-47, S5a-46, S5a-49). Between them: cuts of the over-report that trade recall (S1-12), what
one run touched (S1-16, an under-report), the measures of an impact set (S1-20, S1-21), the language server
(S4b-13), reachability stored or computed (S5b-14), and the price of having no index (S6a-15, S6a-16). S1-22: from
the request to the first places no program does it alone. Places 14 and 71.

Opened: S1-9, S1-23, S1-24.

### Final group 12. Invalidation and reuse (8 blocks)

The blocks fit as one chain, each needing the one before. A task whose reads can be listed without running it can
be ordered beforehand (S1-32). Redoing follows the reverse closure of what changed and stops where a remade
summary is equal to the old one, so that a landed piece that changed only bodies invalidates nothing downstream;
the cut-off compares summaries and not whole texts because a worker's product is not a function of its inputs
(S1-34). A reusable result's key holds the version of the instruction and the hash of every text read (S1-35,
S3b-28, S5b-13, S5a-23), and for a model reuse stands for passed results only. Work reads an unchanging snapshot
and a change cancels what read the old one (S1-38); an update stops where the change dies (S5a-34). Reuse
excludes variety at one place: place 48.

Opened: S1-34. List: `c:S1#5`, `c:S5b#12`.

### Final group 13. When the plan is made (5 blocks)

Forms between the two sides of the record's rows 3 and 11: by levels, each when the run reaches it (S2-41); a set
of places fixed except at points declared beforehand, each naming the result it waits for and the rule a program
runs again, with an explicit close (S2-42); rounds, each planned from the last one's results (S3a-31); the
harness running the steps in a known order while the model fills in arguments (S3b-31); a closed list of actions
by which a job changes its graph while it runs (S5a-17). Places 3, 11 and 16.

Opened: S2-42.

### Final group 14. A fixed form between the parts (5 blocks)

(a) The job's description apart from its running: nothing in the description names a model, a width or a kind of
worker, and a program adds these at run time from measured quantities (S2-40); a description per kind of job is
tested and released, and each run is made from a released one (S6b-41). (b) One interface between the parts: one
written form, each part tested alone against it, on the condition of no shared state (S5a-12); adapters then
number the kinds of worker plus the kinds of check and not their product, each adapter written by hand, and what
the interface hides the planner cannot use (S5b-17); a place as an environment behind a reset-and-step contract
(S3b-49). Both parts compete with a plan made anew by a model for each job (place 11).

Opened: S2-40, S6b-41, S5a-12, S5b-17, S3b-49.

### Final group 15. Enforcement outside the model (16 blocks)

The blocks answer four questions in turn. Where a rule can be held: an instruction is a request, a hook fires
without the model deciding (S4a-20); the events, of which 17 of 34 can still stop an action (S4a-21); the four
strengths of a rule by who holds it (S4b-32, S4b-31). What a gate sees: its cover, which can be written down
before it is measured (S4a-24), and what the permission rules and the sandbox do not cover, the kit's own
programs among it (S4a-39). Which way it fails: open by default, and at the four finishing events the direction
cannot be set; the share of actions a gate guards is its cover times the share of its runs that reach a decision
(S4a-25). Who can overrule or switch it off (S4a-26, S4a-38, S4a-40, S4a-22). From other fields: a reply checked
by a program against a form and closed lists (S3b-30, S5a-45), every bypass authorised, recorded and returned
(S6b-34), authority that does not travel with text (S4b-33), an unattended worker's prompts become denials
(S4b-34). Places 66 to 68.

Opened: S4a-25, S4b-32, S3b-30.

### Final group 16. Measuring (16 blocks)

(a) The result: where each of the kit's numbers can be read by a program (S4a-7, S4b-38), counters on both sides
of a wrapper and every call counted when made (S3b-9, S3b-56), overhead as a sum of parts with the copied text as
the largest (S7-15), accuracy as a distribution against a reference (S7-17), three measures of a checked process
(S6a-31), the spread of times as a diagnosis (S6b-16), whether the guards are still alive (S6b-36), repeated runs
and held-out sets and what each way of measuring a gain cannot show (S5a-52, S5a-53, S5a-54, S5b-33), tests
ranked by realism (S6b-47). (b) The read table: counts corrected for each place's own visibility before any ratio
is read, a link judged against a base of distance and kind (S8a-24), and the law of even reading as that base
(S6a-17). Part (b) corrects the record's measurement 14.

Opened: S7-15, S8a-24, S6a-17.

### Final groups 17 to 23

**17. How the kit's sizes are computed (1 block).** Where formulas stop and a model that runs takes over; its
sampling rule assumes arrivals the kit does not have (S3a-47). Named second by S3b-14, S6b-5, S6b-18, S6b-27 and
S6b-35. Opened: S3a-47.

**18. The platform's forms of a worker (6 blocks).** One cost law for anything that keeps a conversation (S4b-1),
and five forms under it: a bare completion sent by a program, which costs the shared start, the place and the
output and has no tools (S4b-2); the fork (S4b-3); the fresh subagent (S4b-4); the headless run, whose bare form
does not use the subscription login (S4b-5); whole sessions (S4b-6). Place 25. Opened: S4b-2. List: `c:S4b#7`.

**19. Running unattended (3 blocks).** Questions and permissions answered by a program (S4a-34), a run with no
terminal and its pause at a tool call (S4a-35), telling the owner without the model's tokens (S4a-43). Index only.

**20. Packaging the kit as one unit (2 blocks).** What the unit of installation can and cannot hold (S4a-41) and
what pins it (S4a-42). Opened: S4a-41.

**21. Search over the harness's own design (3 blocks).** An archive of valid variants with parents drawn by score
and by how little they have been built on, which needs a graded score (S3a-37); one diagnosed change a round, with
one change's score spanning 0.055 over repeats (S3a-39); how far a searched design carries (S3a-41). Opened:
S3a-37.

**22. Selection turned into training (2 blocks).** Keep the runs that passed and fit on them (S5b-24); an estimate
learned from solved plans (S5a-35). S5b-24's condition: broken for hosted workers. Opened: S5b-24.

**23. The life of a working part (3 blocks).** Decline classed by speed and by whether it can be undone (S6b-42),
watched against a threshold set ahead (S6b-43), renewed by grades (S6b-44). Place 28. Opened: S6b-42.

### Final group 24. The trees: shape, sizes, upkeep (11 blocks)

(a) The tree over the code: nodes, levels and the capacity of a leaf (S7-7); the balanced index, in which a
prefix is a path and the root is hit most and lapses last (S7-27); items that belong to several regions (S7-28);
the tree of scales, where the summaries read on one way down are least near three children a node and a fixed
cost per level moves the best fan-out up (S8b-8). (b) The supply tree: what the levels hold per leaf follows one
number, n rho, with three cases, of which the record's logarithm is the middle one (S8a-3); the rule at a
branching (S8a-4); which of three shapes costs least (S8a-5); stem and crown as the accounting unit (S8a-6). The
laws of (a) and (b) size the same path differently and do not exclude each other: they count different things
(summaries read against tokens held). (c) Upkeep: build again, update or compute on need (S7-11); held changes
moved down in batches (S7-19); a state kept up by increments drifts, and a biased fault grows as n (S8b-4).
Places 21 and 69.

Opened: S7-7, S7-19, S7-27, S8b-4, S8b-8, S8a-3, S8a-5. List: `c:S8a#8`, `c:S7#6`.

---


## 4. Every place where mechanisms compete

The eleven places of the record's section 5 keep their numbers (1 to 11) and take in the new rows that add to
them. Places 12 to 75 are new: the 159 rows of the thirteen lists (d), with the same place under two or more
wordings joined into one row. Nothing is settled here; the fourth column is what the sessions say would settle
each. The last column names the rows joined (`d:S2#3` is row N3 of S2's list; three rows stand in two places each:
`d:S2#3`, `d:S3a#9`, `d:S5b#7`). The mechanisms' laws and conditions are in the blocks named; this table rests on
the lists, read whole.

| # | the place | the mechanisms that want it, with their blocks | what would settle it | from |
|---|---|---|---|---|
| 1 | which passing attempt is kept, and how several results on one thing are joined | the first to pass, which is the first to be ready (the record; S8b-35) / the best of those present at a deadline, by a scarce second judge or a tournament (the record; S8b-34; pairs at M(M - 1)/2 looks, S5a-30) / grouped, measured cheaply, then dearly (S5a-36) / a fixed share goes round again whatever its quality (S6a-18), or descendants by a graded score (S6a-19) / every valid one in an archive, parents drawn by score and by few children (S3a-37) / for results on one thing: the highest score at a position (S3b-6), a fixed rule per field (S3b-51), a model that merges (S3b-38), a vote (S3b-53), the most frequent among the passing (S1-49) | faults per landed place for first-passing against judged-best, and what the deadline's wait costs; whether a place's checks grade or only pass and fail; whether first-passing attempts are the shorter ones; the looks each form spends; whether the result is a record with fields, a text, or something a check can run on | r5:#1, d:S3a#11, d:S5a#9, d:S6a#5, d:S8b#11, d:S3b#11 |
| 2 | how much is prepared ahead, and which prefixes are kept warm | every place and area three to five times over (the record) / a share by the root of the need, nothing for the rare (the record; S8b-32) / kept alive by idle reads or left to lapse (S4b-8, S4b-9; the interval S7-20, the count S7-23) / the five-minute or the one-hour life (S4b-8) / the prefix with the farthest next queued use dropped, where the queue is known (S7-21) or estimates from the past (S7-21, S7-22) / wait for a warm prefix (S2-29), start cold, or keep it alive (S2-10, S2-22) / the excess in starts a program prepares from the map, or in paths started at random where need passes a threshold and then tested (S8a-14) | what an unused preparation costs: w / r on the plan's meter (Q3), the two write weights, Q4, Q5; the spread of idle gaps per prefix; whether first requests sent together share one write; how much of the round's uses the ledger knows ahead; the share of a job's places the map cannot name before the round | r5:#2, d:S4b#4, d:S4b#5, d:S7#8, d:S2#13, d:S8a#4 |
| 3 | work found while working: a closed set of places or a growing one; once and only once | added at once by the dispatcher (the record; by a closed list of actions, allowed only before a dependent has started, S5a-17; the plan extended after each edit, S1-25) / held for the next round, the set closed (the record; only between cycles, S5a-29; ordered beforehand where reads are static, S1-32) / changed only at points declared beforehand, with an explicit close (S2-42) / every start reads the record first (S3b-20), or leases and generations (v2) | the share of places found during a round, and at how many distinct points, times one round's delay; the share of places whose kind of change is fixed by the request; the discovered set (S1-20); the share of inserts that arrive after a dependent started; whether more than one dispatcher can hold a job at a time | r5:#3, d:S1#5, d:S2#3, d:S5a#4, d:S3b#8 |
| 4 | a place that fails its check | back to its worker for a computed number of passes (the record; the platform's own loop in the same window, S4a-30; many rounds against a sound critic, S1-48) / one or two tries, then discard and make again (the record; S6a-22; one bounded edit at one test, then drop, S8b-37) / a ladder of counted retries with growing waits (S2-30), the class raised at the retry (S2-31), a lighter path by attempt number (S3b-10), a restart only if a handler knows the failure (S3b-27), once more with the failure shown for a fault of form (S3b-42) / a changed strategy chosen by an advisor (S3a-16), a branch from a lower-scoring kept variant (S3a-37), rounds of near variants on copies (S8b-38) / a counted mark, four or more before destruction, each removable (S6a-36) / part undone by force and released (S6a-34), or handed to a second tier (S6a-32) / one of a batch repaired as the template and the repair copied (S5a-42) / no second run where the key or the intermediate state is already known (S5b-13, S5b-27) | failures counted by kind (of form, of a resource, of rightness, passing ones; transport against a failed check): each mechanism answers one kind; faults found later by the number of tries, by class and by the path a place took (Q8); the share of failure marks that are false; the miss share of the check for that kind of place; the cost of a remake against a mend; whether the items of one request fail for one cause | r5:#4, d:S1#10, d:S2#2, d:S3a#5, d:S3b#4, d:S4a#5, d:S5a#6, d:S6a#1, d:S6a#2, d:S8b#10, d:S5b#7 |
| 5 | starting on what is not yet checked | the next round, or the next place on a guess, started early (the record; S3a-32, S3a-33) / do not outrun the first look (the record; S6a-29) | the check's time against the next write's time per kind of place; with S3a-33's law, q and the check's share of a step; whether one place's pass says anything about the next (Q9) | r5:#5, d:S3a#9 |
| 6 | how passed places are joined, and how the fault of a join is found | batches, a failed batch split / a tree of pairwise joins / any order for pieces that do not meet (the record) / a batch, then each failing check rerun per piece (S1-46) / interference told by slices, with no run (S1-18), suspects by slices (S1-19) / every pair joined in the background (S1-43) / a sweep that groups changes whose reaches overlap (S5b-8) | the share of faults that belong to two places; a check's time against the number of pieces, and free check slots; the cost of the ordering pass | r5:#6, d:S1#8, d:S5b#12 |
| 7 | what one request carries | one place (the record; the load held low, one item fed at a time, S6b-10) / a collection of independent places of one area (the record; a cluster sized by the overhead, S2-4; pieces re-cut from measured sizes, S2-32; the prefix's read divided by the batch, S7-19) | how a prefix read weighs against a place's output (Q3); whether the places of one request fail together or spoil each other; the two orders of right work and of faults | r5:#7, d:S2#4, d:S6b#2 |
| 8 | the first move under overload | more capacity at the loaded stage / stop starting (the record; S6a-35, whose source words the halt as "possibly"; S7-23) | whether capacity is free at that moment (the record) | r5:#8 |
| 9 | the dispatcher's sizes | recomputed from rates measured on the job / a few variables held at constant set points (the record; S6b-19) | the loss of the constant set point against the recomputed best, measured | r5:#9 |
| 10 | a look by a model | never a gate (the record; a program only, as a command hook) / a layer, if made independent and proof-tested (the record) / the platform's gate by a model: the single call or the subagent with tools (S4a-29) / a critic of the same model on the same record (S3b-35) | its miss share on planted faults of a kind no program covers, beside that of a look in a clean window; the time each adds per gated action | r5:#10, d:S4a#3, d:S3b#15 |
| 11 | who draws the borders and makes the plan | a planner names boxes and borders (the record; S1-42; a chain of planner models, S3a-21; one planning request for the whole graph, S3a-29; rounds planned from the last one's results, S3a-31; by levels, each when reached, S2-41) / a program cuts by rule and gathers what spans (the record; own places of output slices, S1-17; owner or folder, S1-45; the file and its summary, S1-29) / a model writes the rule that cuts and a program applies it (S2-9) / a released description per kind of job (S6b-41) | the share of a job's changes that span borders and whether a program can find them; the share of places in exactly one slice; the share of edits that are body-only; the share of a job's dependencies that cannot be known before the work; planning time against the slowest piece; how alike jobs of a kind are | r5:#11, d:S1#4, d:S2#10, d:S3a#7, d:S6b#14 |
| 12 | the size of a piece, how many pieces, and where the borders fall | one block per slot (S1-2) / more pieces than slots, cut beforehand (the record): 1.845 a slot with a floor (S3b-1), by the amount of work (S3b-1's commented rule), twice the cores (the record's C1) / the outermost independent level (S1-7) / split on demand after k start costs (S1-41) / a measured order (the record's group 7) / the cut by length (S3b-2), by counted load (S3b-3), by coupled units (S3b-4) / larger areas, since every overhead falls with grain (S7-15), against more and smaller pieces / borders at arbitrary places with the whole covered (S8a-21) or at marked stops (S8a-19) | the start cost of each kind of worker in tokens and seconds (Q3, Q13); the spread of times per piece; the set-up paid per piece (S3b-8); how well a count a program has before the round foretells a place's time; copied tokens per place against items per area; reads across each kind of border | d:S1#1, d:S3b#2, d:S3b#3, d:S7#4, d:S8a#7 |
| 13 | what spans borders: an item, a change, a shared accumulating location | a piece of its own, done first (the record's C1) / sent to both sides, one finding kept per position (S3b-6) / sent as flank, each output trimmed to its own stretch (S3b-6) / the border moved into a gap (S3b-4) / copies in every region touched, or regions that overlap (S7-28) / a forwarding form, so both names hold during the round (S1-47) / for an accumulating location: as a reduction joined last (S1-5) | the share of a job's items that touch two pieces at a given cut, and how often such an item changes; whether two pieces' findings on one item can be compared by a program; whether any piece reads the combined result during the round; whether the code admits a forwarding form, and the cost of the removing step | d:S1#3, d:S1#7, d:S3b#1, d:S7#5 |
| 14 | what kind of answer the locator gives | a proved superset (S1-9, S1-10, S1-11, S1-24) / a ranking by likelihood (S1-12, S1-23, S1-30, S1-31) | the discovered set per job for each, on the same jobs; whether a round may admit discovered places | d:S1#2 |
| 15 | a barrier at the end of a level, a round or a batch, or none | all of a level, then a barrier of gates (S3a-4; the record's closed round; S5b-16, S5b-36) / each unit as soon as its inputs have landed (S3a-4; S2-8) / change only at declared points (S2-42) | the spread of times within a batch (the record's measurement 12); the time pieces stand waiting at the barrier, against the faults the per-level gates catch | d:S2#3, d:S3a#2, d:S5b#9 |
| 16 | who decides what runs next | the harness, in a fixed order (S3b-31) / the model, step by step (S3b-29) / as the centre: a model's conversation (S4b-28), a program inside the session (S4b-26), a program outside (S4b-27) | the share of places whose steps differ from the fixed order when a model is left to choose; the limits on the mods' reference page (not read); the rate at which bare completions are accepted | d:S3b#10, d:S4b#9 |
| 17 | what a worker is given out of what may matter | everything that may matter, an over-report being safe (S1-11; the record's section 9) / a pick told to lean towards including (S3b-45) / scored chunks, the top n (S3b-41) / chosen for precision (S5b-25) / a lookup on demand through a slot in the reply (S3b-36) | whether the worker can search again (a worker that loops) or cannot (one request); reads of what was not given against tokens given and never read, at each setting (the record's measurement 14) | d:S5b#1, d:S3b#13 |
| 18 | who opens what a worker needs, and when | a program's rule before the request (the record's 9 (a); a few fixed patterns, S5a-11) / the worker's own call during a loop (S2-38), its own order of search with a status and a stop rule (S5a-47) | tokens per landed place for workers of one request on a wider prefix against loop workers on a narrow one (Q6, Q7); reads of what was not given per place | d:S2#5, d:S5a#3 |
| 19 | by which rule a worker's view is put together | by global reference count (S1-28) / by distance from its place (S1-12; the record's 9 (a)) / by rank against the request (S1-31) / by cause (S1-27) / opening on fixed attributes, applied before the round (S7-2, S7-14) / opening by estimated error against the place's need (S7-4) / by likeness (the record's 9 (c)) / a walk from the place along the structure, with stops (S8a-20) | reads of what was not given, per rule, on the same places; misses per token of view; whether a scale exists before the round, and the tail of misses under the fixed rule | d:S1#6, d:S8a#6, d:S7#9 |
| 20 | a place's view: shared or its own | one prefix shared by the places of an area (S7-6) / a view made for each place by its own rule (S7-4) | n against w(1 + x)/(1 - r(1 + x)): the places per prefix, the extra length x, and Q3 | d:S7#1 |
| 21 | the shape of the tree of shared text and of work, and its fan-out | levels, each inherited by all below (S7-10) / one list per area without levels (S7-6) / for the hand-out: every leaf under one root (the record's group 5), a branching of areas, or one trunk passing each leaf (S8a-5) / the code's own fan-outs, or about three with levels a program adds (S8b-8) | places in work per area per round, and whether the upper levels stay the same text (Q4, Q5); the two exponents of S8a-4, measured; the fixed cost of a level; the share of ways down that open the wrong child at each fan-out | d:S7#11, d:S8a#5, d:S8b#2 |
| 22 | what a place shares its prefix with | its neighbours along the code (S8a-19, S8a-20) / its kind, wherever it lies (S8a-22) | the read table after balancing (S8a-24): the share of a place's needs explained by distance and by kind; and Q4, since one chain of prefix lets only one be the outer | d:S8a#1 |
| 23 | where what many places need is put | sent whole to all, at the price of a serial step (S3b-17) / a second list cut to the pieces' bounds (S3b-16) / found in a first pass and built into the shared input (S3b-12) / once in the shared prefix, or the needed part in each place's own text (S5a-13, S5a-2) / in the cached start, or injected by a program at an event (S4a-14) | its size against the root of the prefix; how unevenly it is used across pieces; the number of places; r and w (Q3); how often the text changes; its length against the cap of 10,000 characters | d:S3b#6, d:S5a#5, d:S4a#7 |
| 24 | how an item of a large store is addressed | a place-value tree (S8b-8) / independent parts of like size (S8b-1, S8b-10, with the table of S8b-3) / a tag that keeps likeness (S8b-11) | what the reader needs (the exact item, the nearest, or the item in spite of a wrong cue); the measured share of wrong first steps on a way down | d:S8b#1 |
| 25 | what a worker is, and what it starts from | a bare completion (S4b-2; S4a-1) / a fork (S4b-3; S4a-2) / a fresh subagent (S4b-4; S4a-8) / a headless run (S4b-5) / a whole session (S4b-6) / the shared start: the parent's conversation, or a text a program made, with breakpoints | tokens by kind per landed place for each form on the same places, read per request (S4b-38); whether the place has to read while it is written; the share of places whose needed text a program can list beforehand (S4a-16); Q6 and Q7; whether variants are wanted independent | d:S4b#1, d:S4b#2, d:S4a#2 |
| 26 | a chain of steps on one place | a record after every step, so that any worker can go on (S5a-20, S5a-22) / the steps chained on one cached prefix with nothing written between (S5a-8, S5a-21) / one request a step, or one held session (S2-10, S2-33) | the tokens of writing and reading the record per step against the chance of loss per step times the cost of starting over; the weight of a cached read (Q3) against Q6 for coding workers | d:S5a#1, d:S2#14 |
| 27 | several tool calls of one worker | one a message (S3b-29) / several at once under a reader-writer lock (S3b-43) / several written as one piece of code (S3b-29) | requests per landed place under each (Q7) | d:S3b#12 |
| 28 | a worker whose window has filled, worn or gone idle | ended before its auto-compact window, a fresh one from the record (the record's group 7; every request fresh, S6b-42) / run on through compactions steered by a program (S4a-13, S4b-14) / renewed in place by a grade (S6b-44) / an idle one revived, or a fresh one started (S4b-19) | faults per place before and after a compaction; r x W plus the summary against the cost of a fresh start; whether the idle time passed the cache's life; the worth of a worker against the fill of its window | d:S4a#11, d:S4b#6, d:S4b#7, d:S6b#11 |
| 29 | what crosses from one round or worker to the next, and what comes back | results only, the prompt rebuilt (S3b-32) / the whole transcript (S3b-29) / a summary in fixed sections (S3b-38), summaries past a size (S3b-33) / as a return: a summary by the worker, a schema checked by a program, the whole stream (S4b-37) / one model reports on all (S5a-40), or a program collects a record per place (S5a-3) | the record's measurement 13 (short workers through the record against one long worker, at several lengths); faults found later per form of return; the tokens each adds to the reader's window; items missing from a report against the number of places | d:S3b#9, d:S4b#15, d:S5a#7 |
| 30 | how many variants, how they are spread, and whether excess starts at all | from the pass share (the record) / up to what the selector separates (S1-49) / attempts in proportion to one less the pass share (S5b-24), or by the root of frequency (the record's 9 (b)) / excess as the routine, or growth only when independent signals agree (S6a-27) | the cases in which a right variant existed and was not chosen; the pass share by kind, and which loss is counted (a place left failed, or tokens); the chance of a false start against the cost of the growth it sets off | d:S1#11, d:S5b#3, d:S6a#11 |
| 31 | variants and looks on one shared prefix, or on different ones | one shared prefix or setting, so that they run as one batch (S5b-26; the record's group 4, point 1) / different prefixes, so that they fail differently (the record's point 3) / each over a cut drawn anew (S7-16) | how alike variants fail with and without a shared prefix (Q9); what a second prefix weighs (Q3); the share of misses that belongs to the cut | d:S5b#2, d:S7#2 |
| 32 | the variants of a hard place: at once or one after another | each chosen from all results so far (S5b-30; S2-17) / M at once (the record) / a batch first and a sequence after (S5b-26) | the time of one write and check (Q13) against what a later variant gains from an earlier failure | d:S5b#8 |
| 33 | a passing loser, and a kept spare put in later | stopped and dropped (v2) / kept as a spare and swapped in (the record's group 4, point 6) / every consumer run again when what it read has changed (S2-16) / its material moved into the one that stays (S8a-15) | the share of second attempts that change the interface part; whether what the loser holds is usable by the winner without undoing the independence that later looks and spares need (Q9) | d:S2#7, d:S8a#3 |
| 34 | where the pressure of selection comes from | a limit on tries (S6a-22) or a scarce judge with a deadline (S6a-23) / scarce check slots, a budget that runs down, landed results that harden the test (S6a-24) | in the field's model the second set is weak or late; for code, the quality of early against late output under each | d:S6a#6 |
| 35 | what spare capacity is spent on | the next place, started on a guess (S3a-32, S3a-33) / the same place, as a second start (the record's lap rule) / at the tail, more capacity to the tasks still running (S3b-15) / places already in work, areas not started held back (S6a-2), or all armed places alike | q, and the spread of times per kind of place; whether free slots are free tokens (Q3, R3); whether the slow places are those in work or those ahead | d:S3a#9, d:S3b#14, d:S6a#4 |
| 36 | growth of what is used most | winners expanded (the record's group 4) / the same rule tips into one path under a fixed total unless need is signalled (S8a-12, S8a-13) | one run under a binding meter with two parallel areas, with and without the signal of need | d:S8a#8 |
| 37 | the slow place | a second start at a lap (the record; S2-11) / declared dead at a time-out and issued again (S2-34) / a constant chance per unit of time while armed, the spares held once the first start has fired (S6a-2) / found before the round by a count, cut finer and started first (S5a-10) / at its limit the first attempt is failed and run again, kept as it is, forced to one answer, or killed (S3b-47), or paused with its state (S3b-23) | whether a sent request can be stopped and what a stopped one has cost; the spread of times per kind of place; whether a count from the map ranks places by time; the tokens of a second start against those of a finer cut; whether a part of the unit's output is itself valid, and whether it may answer "unsure" | d:S2#1, d:S5a#2, d:S6a#3, d:S3b#5 |
| 38 | how the looks are counted and sized | from one e0 and one m (the record) / a sum by kind of cause (S6b-28) / a saturating law for overlapping looks (S8b-31) / harm against catch at one price (S8b-39) / a flag a planner sets from its reading of risk (S3a-18) / a coarse score for all and the sum for the few (S6b-35), or the sum for every place | miss shares by kind of fault (Q10 by kind); the joint table of what the looks miss (Q9, Q10); the share of sound places each look refuses or spoils, and the price; whether the planner's flag picks the places where later faults fall; the number of places and the spread of the coarse score | d:S3a#6, d:S6b#7, d:S6b#9, d:S8b#8, d:S8b#9 |
| 39 | what a further look is | more looks in a row (S6a-28) / a look that misses less (S6a-29) or tells by speed (S6a-30) / the same look again, voted, against another kind of look (S6b-31) | the miss share per kind of look against its tokens (Q10); the same place looked at twice by one model and once by another: which misses repeat | d:S6a#8, d:S6b#8 |
| 40 | where accuracy is bought | more opening, or thicker summaries (S7-9) / repeated attempts (S7-16; the record's groups 3 and 4) | the kit's own two curves of misses against cost | d:S7#3 |
| 41 | the piece's own check | in the worker's hands while it works (S3a-9) / kept from the writer, so that it stays an independent look (the record's group 3, point 3; S3a-42) | faults found later per landed place, and tokens, under each | d:S3a#3 |
| 42 | one piece first, or the whole width at once | the first item run for real before the rest (S5a-41; S4b-29), an early check before the width is spent (S6b-39) / each layer reads the inputs again (S5a-41) / the whole width at once (the record's closed round) | faults caught per token by each; the share of failures common to workers on one start (Q9); the delay of the check against the cost of a wrong round | d:S5a#10, d:S4b#16, d:S6b#12 |
| 43 | what the whole check reads | one check on the whole job / the distribution over places, with its outliers (S7-17) | whether single large faults pass the whole check: planted faults | d:S7#10 |
| 44 | how looks and picks are handed out | at random, with spares (S6a-12, S6a-14) / by a list (the record's group 1, point 4) | nothing to measure where a program can list; the law gives the price of the first (about 2.6 times at the sizes worked) | d:S6a#7 |
| 45 | accuracy inside the run | a needed accuracy per place before it lands (the record's group 3; S5b-21) / a steady low error rate with a clean-up at the end (S5b-34) | whether a fault landed in one place makes other workers fail or pile onto it; whose tree the run works in | d:S5b#4 |
| 46 | what a remake is given | nothing of the earlier attempt (the record's reset; S3a-56) / the earlier attempts with their test results (S3a-40) / a tree of what was tried and how it scored (S3a-39) / another's path (S3a-11) | pass share and later faults of remakes of the same requirement under each form | d:S3a#4 |
| 47 | a piece that is stale or in conflict | merged by a model (v2) / regenerated (S1-47) / cancelled on a new revision (S1-38) / restarted or suspended (S1-33) | the cost of one piece against the cost of holding or merging | d:S1#9 |
| 48 | reuse of a stored result | a stored answer for an equal key (S2-28), against several unlike attempts at one place (the record's group 4) / the key: exact equality (the record), a separating key of a set degree (S8b-13), a threshold of likeness (S8b-16) / after a failure on the same inputs: no second run (S5b-13, S5b-27), or a second try from a fresh start (the record) | whether the key carries the variant's number; the hit share on real jobs; the share of a job's places that are near-equal and not equal, and wrong reuses against missed reuses at each setting; how often a second try on equal inputs passes where the first failed | d:S2#6, d:S8b#3, d:S5b#7 |
| 49 | order among ready work, and how places are dealt to slots | between the owner's jobs by T to the power alpha, alpha near -1 (S2-24), or first come first served / the oldest first (S5b-29), or by worth, by lap, the slow ones first (S2-24; S5a-10) / blocks by estimated work, corrected by 0.75 of the last imbalance (S7-14), or places pulled by free slots (the record) | whether a job's token total can be estimated before it runs (Q7); the spread of times by kind of place; how well a place's last cost foretells its next | d:S2#8, d:S5b#13, d:S7#12 |
| 50 | which model a place goes to | every place of an area on the model that wrote the prefix (S4a-3, S4b-8) / each place on the weakest model that passes it (S4a-5, S4b-16; the record's 1 (b)) / fixed before the job from estimates, from pass shares measured during the job (S2-25), or weak first and raised (S2-31) / the cheaper tier with several variants and a selector (S5b-22), or the dearer tier once where its fold is above its price ratio (S5b-31) / a cascade per job (S6b-1 to S6b-4), or a route fixed by kind of job (CLAUDE.md rule 5) / for the look that makes summaries and scores: the cheaper model or the strongest (S5a-48) | r and w per model (Q3), and whether tiers have separate supplies; the share of places each model passes, by kind (Q8); the places per prefix; how many places of one kind a job has; whether the place has a check that runs; the accuracy of the opening decision with summaries made by each model | d:S2#9, d:S4a#1, d:S4b#3, d:S5b#11, d:S6b#10, d:S5a#8 |
| 51 | the ledger | a record written at every change of state (S2-36) / a centre fast enough for the starts (S2-19) | timed writes of the ledger against W / Q13 | d:S2#11 |
| 52 | which side holds the buffer | ready work held ahead of the workers (S2-23) / results held ahead of the check, bounded (S2-21) | which stage is the bottleneck of a job | d:S2#12 |
| 53 | slots of one kind | one pool (S3a-45) / a partition per area (S3a-53) | how often one area's runaway holds slots, against the saving given up | d:S3a#8 |
| 54 | where the rate is set | at the bottleneck, starts pulled by its free capacity (the record; S6b-21) / each area draws by its own need against one head held at the root (S8a-9) / capacities that grow and shrink by a local rule (S8a-12) / the valve one tier above the leaves (S8a-8) / when one worker stalls: the others keep their load (S6b-8), or the total is kept and the others take more | whether the meter binds (then local draws take from each other, S8a-7); how many sensitivities the local rule needs set (seven in the field's model) against the loss from constant set points; a place's waiting time by level; the fall of q with load | d:S8a#2, d:S8a#9, d:S6b#4 |
| 55 | the form of the controller | single rules with selectors (S6b-23, S6b-24) / one program deciding all settings together / a slow true measure acting through the set point of a fast proxy (S6b-25), or directly | how many limits move within a job; what a joint failure costs; how closely the proxy follows the measure (Q8, Q10); the ratio of their times | d:S6b#5, d:S6b#6 |
| 56 | what is fixed in the redo loop | a flow inside the loop (S6b-22) / the fresh feed | whether a job has a rate it has to keep | d:S6b#13 |
| 57 | conversion per pass | low, for the pool's throughput (S6b-11) / high, to spare a check that saturates (S6b-15) | the check's time and slots against a worker's | d:S6b#3 |
| 58 | what ends a pass or a phase, and how finely a pass is cut | the holder's own clock (S6a-26) / a gate that waits for every condition (S6a-6, S6a-7) / many fresh stages (S6b-9) / few longer runs, each driven to its best time (S6b-12), with fewer starts (S6b-37) | whether an unfinished item can be told from a finished one cheaply at the clock's end; the spread of times; the order of the kit's work (the record's measurement 11); what a start weighs (Q3); faults by position in a worker's life | d:S6a#9, d:S6b#1 |
| 59 | at the plan's limit | wait and continue into the next window (the platform's default, S4b-7) / give up in order before the limit (the record's group 5, point 6) | the owner's rule on waiting at a limit, which is in the repository's own instructions; the reading error of S4b-38 | d:S4b#13 |
| 60 | how a session or a parent waits | woken when the thing has happened (the record; S4a-32, S4b-25) / an event and a slow poll behind it (S3b-26) / one batched reading per least interval (S3b-24) / looking again by itself at intervals | who waits: a program's poll costs nothing, a session's costs a window each time (R1); whether an event exists for the awaited thing; the forms' conditions (no monitor in a headless run; timers end with a reload) | d:S3b#7, d:S4a#9, d:S4b#8 |
| 61 | when a writer's reads are tested | before the write, on declared reach (S3a-6) / at the write, on the versions read (S3a-1) / after it, by merge and tests (S3a-5) | on the same jobs: the share of work refused at each point, and the tokens spent on work later refused | d:S3a#1 |
| 62 | how a worker's writes are kept off the user's files | the write call answered by a program, its arguments taken as the proposal (S4a-28) / a copy of the tree per worker, merged afterwards (S4a-18, S4b-22), based on the remote default branch or on the local head / writes refused before they run (S4a-20) / no write by the worker at all (v2's proposals) | the cover of shell writes (the share of writes that escape the checks: a planted copy command); the cost of a copy per worker against that of applying proposals; what a worker does after being told a write happened that did not; where the spanning piece is landed before the round | d:S4a#6, d:S4b#11, d:S4b#12 |
| 63 | two coupled changes | one hand / an orchestrating session with a helper for each (S3a-8) / in turn / one-request workers under a program (not measured there) | the fourth form measured on such pairs | d:S3a#10 |
| 64 | what a worker learns of its neighbour, and of a decision several pieces lean on | the neighbour's side as fixed text before the work (the record's group 1; S4a-14) / a message while both run (S4a-19) / every worker sees every other's whole trace (S5b-37) / a recorded decision that pieces point at through a checked reference (S5b-34) | the record's finding on talk stands; tokens per worker for each; whether a program can check such a reference in the repository's language; messages sent, queued and consumed, which a program can count | d:S4a#8, d:S5b#10 |
| 65 | the claim on a task | a lock by file (S5b-35, S5b-38) / no shared claim: tasks handed out from above (S5b-34), or by a dispatcher that is a program (the record's group 5) | how long a claim is held against how often the shared file is touched; with a program handing out, the question does not arise | d:S5b#5 |
| 66 | where a rule sits, and what carries it | words to the model, a tool list, a hook, a hook with a handler; before the action or after it (S4b-31, S4b-32) / the carrier: settings hooks, a process per event (S4a-22), or functions in the host (S4a-38, S4a-40) | a planted failure of each guard; the time per gated action from the debug log; which hosts the kit's workers run in | d:S4b#10, d:S4a#10 |
| 67 | a gate that cannot decide, or is silent | it lets the action through (the platform's default, S4a-25) / it stops the action, which is not available at the four finishing events / a hold that rests closed and is lifted by a report (S6a-9) / a check that is called, and proof-tested with planted faults (the record's group 3, point 6) | how often each gate fails to decide times what a missed refusal costs, against what a stopped pipeline costs; the cost of a report per passage against the cost and rate of proof tests | d:S4a#4, d:S6a#10 |
| 68 | a missing permission | wait for an answer / deny and go on / check before the start (S4b-34; the record's group 8, point 4) | the share of starts that meet one | d:S4b#14 |
| 69 | upkeep of the map and its summaries after a landing | made again at once, or on need by a bit (S7-11) / held as a delta and merged every k landings (S7-19) / updated by increments (the record's 9 (a)), or rebuilt at an interval the drift law gives (S8b-4) | k* = sqrt(2 w P/(r d)); whether a model reads the summary at all; the fault per increment of each updater; what a rebuild costs (nothing in tokens for a program's state, its tokens again for a model's) | d:S7#6, d:S8b#4 |
| 70 | a law the work must keep | kept by construction (S7-10) / left free, so that its breach measures the error (S7-17) | whether anything else measures that error | d:S7#7 |
| 71 | reachability on the map | stored for every pair (S5b-14) / computed at the question (S5b-14's later form; S1-13) | rows per node on the repository's own map; questions asked per edge changed | d:S5b#6 |
| 72 | what is gone over in idle time | priority by counted use (S8b-21) / a mark set by result or by word (S8b-22) / shares by frequency of need (S8b-32) / the surprise signal (S8b-29) | which of the four predicts that a later job uses the entry | d:S8b#5 |
| 73 | how a remembered entry grows | a fixed step with a discount (S8b-33) / a constant factor with a cap / separate exact entries that never merge | the share of kinds that recur, and the faults traced to an old entry applied to changed code | d:S8b#6 |
| 74 | where a finding is written | at once into the standing store when it fits a frame (S8b-23) / into the job's record until like cases have come (S8b-20) | a measure of fit and the share of wrong filings; how long the fast copy has to be kept (S8b-28) | d:S8b#12 |
| 75 | who acts for a kind of place | a planning request / a stored rule applied by a program (S8b-27) | both scored on the same cases per kind; the count of cases at which they cross | d:S8b#7 |

---

## 5. The measurements, cheapest first

The record's section 6 (six platform facts, nine measurements) with the 159 rows of the thirteen lists (e),
duplicates joined: 60 measurements in seven steps of cost. **None was tried. Each is an experiment or a reading
that needs the owner's word first (CLAUDE.md rule 3).** A count from transcripts or a replay is an estimate and
not a test of the kit. The third column names the blocks whose sizes wait on the measurement.

### 5.1 To be read, with no run

| # | what | blocks that wait on it | from |
|---|---|---|---|
| 1 | on the platform's pages: whether output arrives as a stream so that progress shows; whether a sent request can be stopped, and what a stopped one has cost. (Tokens by kind per request are now read as available to a program: S4a-7, S4b-38) | S2-11, S2-26, S2-34, S5a-18 | e:S2#1, e:S5a#4 |
| 2 | the reference page for mods (the default of `maxTokens`, a hook's time limit, sizes of calls) and the API's pages for the minimum cacheable length and the cached and two write rates; none is in any account | S4b-2, S4b-8, S4b-26, S4a-3 | e:S4b#3 |
| 3 | the usage page of sessions already open: the four kinds of token per model and the cache line; a figure of Q6 per session | S4b-1 | e:S4b#1 |
| 4 | the running version of the program against the floors of S4a's list (b): one command; until it is known every mechanism with a floor is conditional | about twenty of S4a's blocks, among them S4a-25, S4a-33, S4a-38 | e:S4a#1 |
| 5 | arithmetic, not a measurement: to tell two designs apart by 10 points near a pass share of 0.8 takes about 120 jobs for each | S5a-52 | e:S5a#13 |

### 5.2 By a program on code, map and history already on disk (no model, no tokens)

| # | what | blocks that wait on it | from |
|---|---|---|---|
| 6 | the share of places that lie in exactly one output's slice, per repository | S1-17 | e:S1#1 |
| 7 | for the places of past multi-file changes: the pairs a ladder of cheap tests proves independent | S1-3, S1-4 | e:S1#2 |
| 8 | the share of call edges, and of changed places, that the map must mark "maybe" (dynamic dispatch, names from strings, files that are not code) | S1-15 | e:S1#3 |
| 9 | the reach of a change on the map: the affected set over the map's size by plain and by matched reachability, the places missed at distance 1, 2, 3; rows of all-pairs reachability per node and the length of chains; the time of the summary stage and of one query | S1-9, S1-10, S1-12, S1-14, S5b-14 | e:S1#4, e:S1#8, e:S5b#1 |
| 10 | what spans borders: from past diffs the share of edits that are body-only against signature, field, class or import, and the candidate, discovered and false-positive sets; the number of disjoint pieces a cut gives and the share whose reach meets another's at widths 2, 4 and 8; the largest set of places whose reaches meet; the sizes of the pieces under the three cuts, the items that touch two pieces, the natural units larger than a piece | S1-20, S1-24, S1-29, S3a-2, S3a-6, S5b-7, S3b-1 to S3b-4, S3b-6, S3b-16 | e:S1#5, e:S3a#1, e:S5b#2, e:S3b#2, r6:#15 |
| 11 | the tree over the map: nodes, levels and fan-outs as it stands, the list at each level for a sample of places, items used from outside per node, items with very many users, the share of items with edges into more than one area; the summaries read on one way down against r/(e ln r) | S7-1, S7-3, S7-13, S7-28, S8b-8 | e:S7#1, e:S8b#1 |
| 12 | reads by last writer in three classes on past multi-file changes; shared accumulating locations per change | S1-8, S1-5 | e:S1#6 |
| 13 | co-change rules on the repository's own history: recall and precision at loose and strict thresholds | S1-30 | e:S1#7 |
| 14 | the shares of the kinds of content (bodies, signatures, comments, tests) in the repository's text, in tokens | S5b-9 | e:S5b#3 |
| 15 | repeats: how often equal request keys come again within and across past jobs; the hit share of content keys on jobs run again; the share of places that are near-equal (above 90 % and above 99 % alike) to a place already done, and not equal | S5b-13, S2-28, S8b-13, S8b-16 | e:S5b#4, e:S2#10, e:S8b#4 |
| 16 | the likeness index's own numbers: the spreads of the exact-edge score and of the likeness score over real candidate lists; the independent features left after decorrelating | S8b-15, S8b-12, S8b-17, S8b-18 | e:S8b#2, e:S8b#3 |
| 17 | timed writes of the ledger by a program: records a second against W / Q13 | S2-19, S2-36 | e:S2#4 |

### 5.3 From transcripts, logs and records already on disk (no new run)

| # | what | blocks that wait on it | from |
|---|---|---|---|
| 18 | tokens by kind per coding session and per finished piece: fresh, written, re-read, output; tokens spent per token held at the end; hand-over events per acting event; requests that repeat an earlier call; tool calls that only read against those that write; wakes of waiting sessions times their windows; the overhead sorted into copies, moves and waiting. The many-request half of the record's measurement 7 | S3a-8, S3a-28, S3a-30, S5a-37, S3b-29, S3b-43, S5b-3, S5b-15, S7-15 | e:S3a#2, e:S5a#1, e:S3b#3, e:S5b#5, e:S7#3, r6:#7 |
| 19 | time and stages from a log that holds every request: each place from start to landing, the use of each stage, the kinds of step with their share of time and of faults; for every unit of a finished job's tree its own tokens and time against the sums below it, the tokens first given at each level, the share of a place's time after its write, the time held at each level | S6b-16, S6b-27, S6b-8, S6a-33, S8a-6, S8a-3, S8a-11, S8a-1, S8a-8 | e:S6b#1, e:S6a#3, e:S8a#1, e:S8a#4 |
| 20 | failures by kind: from transcripts the split of failed requests into transport and failed check, and a job's token total against anything known before it ran; then on real places the counts by kind (of form, of a resource, of rightness, passing ones) and the share whose cause lies in the request, the map or the plan | S2-30, S2-24, S5b-28 | e:S2#5, e:S3b#7, e:S5b#14 |
| 21 | the read table from registered reads over several jobs: balanced; the power of reads against distance along the file tree and along the map; reads inside a border against reads across it after balancing; the share of needs explained by kind; the places no job reads; the overlap of reads between places of one area; reads of what was not given, by distance, and their top 1 %; pairs of places that read each other's written text; workers in flight against a Poisson count. With the shell and `@` routes counted or closed. The record's measurement 14 with the correction added | S8a-24, S8a-17, S8a-19, S8a-22, S8a-23, S7-6, S7-1, S7-4, S7-25, S7-12, S6a-17, S4a-16 | e:S8a#2, e:S8a#3, e:S7#2, e:S6a#1, e:S4a#9, r6:#14 |
| 22 | from records kept: tries per place before its pass, and faults found later by the number of tries | S6a-22 | e:S6a#2 |
| 23 | memory across jobs: how often each record entry was read again during its job and whether a later job used it; the share of a job's places and faults that are of a kind met in an earlier job | S8b-21, S8b-33 | e:S8b#5, e:S8b#6 |
| 24 | a replay of a past job's uses of prefixes through the farthest-next-use rule, plain LRU, LRU-2 and ARC, and against the break-even interval | S7-20 to S7-23 | e:S7#4 |
| 25 | counts in one published agent system's recorded logs: replies rejected for form by model and by position of the turn; how far five grades of one model on one target agree. Shapes for Q8 and Q9 from other models and another task, not sizes | S3b-30 | e:S3b#1 |
| 26 | the share of failures common to workers on one start, from any round's records | S4b-29 | e:S4b#15 |

### 5.4 By a program with planted changes, or code run in a container (no model)

| # | what | blocks that wait on it | from |
|---|---|---|---|
| 27 | places that no test executes; the tests that reach each place | S1-16, S1-19 | e:S1#9 |
| 28 | the fault per increment of each updater of the map and of its summaries: one planted change of each kind and size; which kinds are never registered | S8b-4 | e:S8b#7 |
| 29 | this repository's own gates: how they end and how long they take (the debug run's lines); each gate's cover by planted actions (a shell write to a guarded file, a file named with `@`, a missing script, a hook made to time out) | S4a-22, S4a-24, S4a-25 | e:S4a#6, e:S4a#7 |
| 30 | what a copy of the tree costs to make and remove here, and how many pile up in a job | S4a-18 | e:S4a#12 |

### 5.5 A few requests: the platform's facts

| # | what | blocks that wait on it | from |
|---|---|---|---|
| 31 | **Q3: how each kind of token weighs on the plan's meter**, per model: runs of single requests each almost all of one kind, the plan's reading taken before and after, nothing else running. The record's first; the lists of seven sessions end on it | S2-4, S2-5, S2-10, S2-27, S2-29, S2-31, S5a-7, S5a-8, S5a-13, S5a-27, S5b-5, S5b-22, S5b-31, S7-6, S7-19, S7-20, S7-23, S4b-1, S4b-2, S4b-3, S4b-8, S6b-1 to S6b-4, S6b-12 | r6:#1, e:S2#3, e:S4a#3, e:S4b#7, e:S5a#3, e:S5b#6, e:S7#5 |
| 32 | **Q5 and Q4: whether a request reads a prefix another wrote, and when it lapses**: two single requests with one static start marked for the cache, seconds apart, the usage fields read; again after more than five idle minutes; from a second session, another directory, another model; several first requests at once on one new prefix; two fresh subagents of one definition; a fork from a parent of known window; the minimum cacheable length; which life the main bucket gets on this plan; the later helpers of one workflow fan-out with the hold on and off | S2-10, S2-29, S3b-24, S4a-1, S4a-3, S4b-3, S4b-4, S4b-8, S5b-38, S6b-7 | r6:#2, e:S2#2, e:S3b#4, e:S4a#2, e:S4b#2, e:S4b#5, e:S4b#6, e:S4b#9, e:S4b#10, e:S5b#7 |
| 33 | Q14 and Q1: how many single requests run at once and in a minute before one is refused; whether bare completions count against the 20; whether a burst of starts is refused or slowed | S4b-2, S4b-7, S4b-9, S2-12, S5a-20 | r6:#3, r6:#4, e:S4a#4, e:S4b#12, e:S4b#16 |
| 34 | the instrument: one hook that writes the four counts, the model and the agent id of every request to a file; after it every later run is measured at no further cost. With it, tokens by kind per request of one ordinary coding worker (Q6, Q7) | S4a-7, S4b-38, S4a-4 | e:S4b#4, e:S4a#5, r6:#7 |
| 35 | how late the meter's reading is, and its points per minute at one known load: the kit's own count per answer against the plan's reading through a steady run | S3a-50, S3a-54, S6b-17, S6b-20, S8a-10, S4b-38 | r6:#6, e:S3a#3, e:S4b#11, e:S6b#2 |
| 36 | Q13: the time of one request for a place of each kind, and of one check; the start cost of a worker of one request and of a session, in tokens and seconds; thinking tokens and elapsed time at each effort level; the time to hand out one request and to read one prefix; the first look's time against the time until the next write builds on the product | S1-41, S2-11, S3a-33, S3a-44, S3a-45, S3b-23, S3b-47, S4b-17, S5b-1, S6a-29 | r6:#5, e:S1#10, e:S3a#4, e:S3b#6, e:S4b#8, e:S5b#8, e:S6a#6 |
| 37 | the share of single replies that pass a program's check of form and closed lists, per model, on the kit's own reply form: a few dozen requests each | S3b-30, S5a-45 | e:S3b#5, e:S5a#2 |
| 38 | the tokens of each part of a fresh subagent's start in this repository, with and without the instruction file | S4b-4 | e:S4b#13 |

### 5.6 On real places, with model requests

| # | what | blocks that wait on it | from |
|---|---|---|---|
| 39 | the spread of times per kind of place, and whether a count from the map catches the slowest twentieth | S2-8, S2-11, S2-34, S5a-10, S6a-2, S6a-26 | r6:#12, e:S2#6, e:S6a#13, e:S5a#6 |
| 40 | **Q8: the pass share** by kind of place, by model or tier and by number of tries, with tokens per place; faults found later per landed place among places whose checks passed, for first-passing against later-passing attempts; the pass share at each test in its order; the gap between attempts made on a right and on a wrong understanding | S2-25, S2-30, S2-31, S5b-4, S5b-6, S5b-21, S5b-22, S5b-26, S5b-32, S6a-22, S6b-1 to S6b-4, S6b-25, S8b-35, S8b-37 | r6:#8, e:S2#7, e:S5b#9, e:S6b#5, e:S5b#15, e:S8b#12, e:S6b#10, e:S8b#14, e:S6a#4 |
| 41 | **Q9: how alike attempts fail**: M variants at one place and the table of joint outcomes, once on a shared prefix and once on different ones; the number of independent tries that M are worth; like starts in pools kept apart; whether one place's pass says anything about the next along a chain; M attempts over one cut against M cuts; the ceiling of a vote | S5a-24, S5a-36, S5b-20, S5b-26, S6a-20, S3a-33, S7-16 | r6:#9, e:S5b#10, e:S5a#7, e:S6a#11, e:S3a#8, e:S7#7, e:S5b#11 |
| 42 | **Q10: what each look misses**, by planted faults of each kind: a look by a model in the single-call form and the form with tools; a critic of the same model on the same record beside a look in a clean window; each guard, and how often it goes dead unseen; one place looked at twice by one model and once by another; two criteria in one look against two looks; distinct faults found against the number of looks; the share of sound places each look refuses or spoils; the joint table of several weak looks; a look told the outcome against one not told; the same look with and without the writer's reasoning; the share of failure marks that are false | S1-48, S4a-29, S3b-35, S6b-28, S6b-29, S6b-31, S6a-11, S6a-13, S6a-30, S6a-36, S8b-31, S8b-39, S3a-55, S5a-54 | r6:#10, e:S1#13, e:S4a#8, e:S3b#11, e:S6b#7, e:S6a#7, e:S6a#8, e:S8b#10, e:S8b#11, e:S3a#7, e:S5a#10, e:S6a#5 |
| 43 | the order: faults per decision against the number of decisions asked in one request; whether places written in one request fail together; the share of second attempts that change the interface part | S6b-9, S6b-10, S2-4, S2-16 | r6:#11, e:S6b#6, e:S2#8 |
| 44 | the pass share against load: q and tokens per request at one request at once and at N; the share of places failing against the number in work; the check's throughput against offered load, with and without redo | S6b-7, S6b-14, S6b-15, S6b-22 | e:S6b#3, e:S6b#8, e:S6b#9 |
| 45 | short workers through the record against one long worker, at several lengths; single requests against a subagent on the same places; compaction against a restart from the record at one window size; faults per place by position in a worker's life and after an aborted attempt; a model-written summary after n updates against a rebuild | S3b-32, S4a-1, S4a-8, S4b-14, S6b-12, S6b-37, S6b-43, S8b-4 | r6:#13, e:S3b#12, e:S4a#11, e:S4b#14, e:S6b#4, e:S8b#9 |
| 46 | reads of what was not given, and tokens given and never read, under each rule of giving: two fixed patterns; a pick that leans towards including; the top n of a scored map; a lookup through a slot; a view made by a walk; misses against the size of a summary and against openness; the share of wrong children opened by level and by fan-out; how often the decision to open on a summary is right, by the tier that made the summary | S5a-11, S3b-45, S3b-41, S3b-36, S8a-20, S7-9, S7-17, S8b-8, S8b-9, S5a-48 | e:S5a#12, e:S3b#8, e:S8a#6, e:S7#6, e:S8b#8, e:S5a#11, r6:#14 |
| 47 | remakes and repairs: a remake shown the failed attempt against one shown nothing; an attempt after a partial undoing against a fresh one, per token; a second attempt on a lighter path; the share of places the first tier leaves for a stronger worker | S3a-56, S6a-34, S3b-10, S6a-32 | e:S3a#7, e:S6a#10, e:S3b#9, e:S6a#9 |
| 48 | the hand-back: a worker's "unsure" against its being wrong, per kind of place; with the right to hand back named, the shares done right, handed back and done wrong; items missing from a hand-back written by one model against the number of places | S3b-53, S5b-19, S5a-50, S5a-40 | e:S3b#10, e:S5b#12, e:S5a#8, e:S5a#9 |
| 49 | q with and without the piece's check in the worker's hands, and the faults found later under each | S3a-9 | e:S3a#6 |
| 50 | the share of proposals refused at landing for a stale read, against how many proposals shared that read; faults that belong to two places (what fails joined and not alone, on the same checks) | S3a-1, S3a-7 | e:S3a#9, e:S3a#10 |
| 51 | the share of places found during a round and at how many distinct points; the share of items that have to be considered jointly | S2-42, S2-1 | e:S2#9 |
| 52 | tokens saved and faults added by cutting tool results before the model reads them | S4a-15 | e:S4a#10 |
| 53 | whether a place's checks can be graded, and whether intermediates on the way to a right form score above a low bar | S6a-19, S6a-25 | e:S6a#12 |
| 54 | a model-made starting set on our jobs: its inclusiveness and its share of the code; what selection loses among passing variants; how often a model-written check is right | S1-23, S1-20, S1-49 | e:S1#11, e:S1#12 |
| 55 | wrong reuses against missed reuses at each threshold of likeness | S8b-16 | e:S8b#13 |
| 56 | the tokens of one run of a standing test set | S2-15 | e:S2#11 |
| 57 | the spread of one setting's score over repeats on the kit's own test jobs, before any two settings are compared; the same variants ranked by a small fast test and by a whole job | S3a-38, S3a-39, S5b-33, S6b-47 | e:S3a#5, e:S5b#16, e:S6b#11 |

### 5.7 Whole jobs: several widths, a binding window, many jobs

| # | what | blocks that wait on it | from |
|---|---|---|---|
| 58 | one reduced job at widths 1, 2, 4 and 8, each width repeated: time, tokens, the share of time in the steps all places pass one at a time (s), the share of places whose check outcome changes with width beyond its change between two runs at one width; time against width per kind of place and the check slots per writer where the gain ends | S5a-1, S5a-4, S5a-9, S5b-31 | r6:#15, e:S5a#5, e:S5b#13 |
| 59 | the tree of work under changed capacities and under a window that binds: the two exponents of a unit's cost; the ratio of use between two parallel paths and whether a fall in use comes before a stall; the tokens to write prefixes again after a new cut against what the lapse saves; whether two parallel areas tip into one, with and without a signal of need | S8a-4, S8a-15, S8a-21, S8a-14, S8a-12, S8a-13 | e:S8a#5, e:S8a#7, e:S8a#8, e:S8a#9 |
| 60 | over many jobs: per kind of place the confidence of a stored rule and of a planning request on the same cases, and the count at which they cross; whether a mark set after the event selects as well as one set at the time | S8b-27, S8b-22 | e:S8b#15, e:S8b#16 |

---


## 6. What changed against `TRANSFER.md`

From the thirteen lists (c) (237 rows) and the hand-backs. Line numbers are those of
`research-tree/build/units/kit-redo/TRANSFER.md`, which is not edited. Rows that touch the same lines are joined.
Table 6.1 holds the contradictions and what stands beside them: statements that no longer hold, and figures or
wordings that the sources do not bear out. Table 6.2 holds the sharpenings and the confirmations, in the order of
the record's lines. The cell "the session's word" in 6.1 keeps what the carrying session itself called the change.
Both tables rest on the lists, read whole; the blocks hold the places.

### 6.1 Contradictions, statements that no longer hold, figures and wordings the sources do not bear out

| # | lines | what the record says | what the sources say | blocks | the session's word | from |
|---|---|---|---|---|---|---|
| 1 | 1031 to 1033 | with any k of n pieces enough, all are recovered "in an expected H(n) - H(n - k) reads" | the count is n(H_n - H_(n-k)); opened in two texts, of which the one the older account read prints it without the n; the sum of the waits gives the n | S6a-11 | contradicted in the factor | c:S6a#1 |
| 2 | 889 to 893 | one walk serves every body of a cell; "about a factor of two faster" at fixed accuracy | the guide says shared lists "must be somewhat longer for a given accuracy" and that the factor of two needed "tighter coding" as well; the later form: 20 % more far uses, a few times the near ones, at most about two at equal accuracy, slower for flat systems at large angles | S7-6 | contradicted as to cause | c:S7#1 |
| 3 | 1230 to 1233 | "a parent waits by events, not polling"; a lost worker's task queued again after two missed heartbeats; doubling waits, then a pause | the code waits by event and by a poll every 60 s as a fail-safe; the two missed heartbeats are the broker's rule (the code sets 600 s; 2 s and 6 s in its second broker); 20 s x 2^(N - 1), 5 attempts, 300 s to the pause. Beside it: three times faster than polling on 400 chains; the same system polled in 2015; under polling one internal step moves per interval; the platform's own events are named (a subagent's end, a session going idle, a script's output line, a message; none for the meter) | S3b-26, S3b-19, S3b-23, S2-27, S5b-15, S4a-32, S4b-25 | contradicted in part; sharpened | c:S3b#7, c:S2#8, c:S5b#13, c:S4a#15, c:S4b#14 |
| 4 | 1142 to 1143 | one agent choosing batches over rounds, with a critic (the old account: "A second model, the critic") | the critic is called with the proposer's own model and is off by default; results cross a round and replies do not | S3b-35, S3b-32 | contradicted | c:S3b#9 |
| 5 | 206, 385, 724 (Q4) | the cache "lapses after 5 minutes without a hit for helpers, forks and workflow agents, after an hour for a main conversation; one machine, one directory" | five minutes after its last use; an hour for workers only by a user's setting; a main conversation has the hour only on a subscription inside the plan's included usage and drops to five minutes past it; four breakpoints a request; a minimum length below which nothing is cached and no error returns; one cache per model; "one machine, one directory" is an effect of what the program puts in the prompt | S4a-3, S4b-8 | sharpened and in part contradicted | c:S4a#1, c:S4b#4 |
| 6 | 715 to 729, 759 to 760 | text already paid for, and model strength, each have the pinch's structure; two cascades give two floors | a cached prefix is not used up when read, so for text nothing cascades and only a floor (a count) carries; for model strength the cascade needs a separate supply per tier, and on one meter with weights there is no pinch; the two cascades cross, because each model has its own cache and text shared across k models is written k times | S6b-1, S6b-2, S4b-8, S4b-16, S4a-5 | sharpened (the state file of the round lists it among what does not hold) | c:S6b#1, c:S6b#2, c:S4b#11, c:S4a#8 |
| 7 | 273 to 275 | pieces outnumber workers: "1,552 and 1,261 tasks for 59 or 64 workers" | 1,261 is what a rule left in comments gives by the amount of data (50 x 1.68 x 15 = 1,260); the live rule is 1.845 pieces per slot with a floor of 26 (108 at 59 slots); the first phase's count is the number of 60 MB files | S3b-1, S3b-8 | sharpened; the figure is not the live rule's | c:S3b#1 |
| 8 | 639 to 642 | one scheduler about 10 jobs a second; nested ones "23.5 and 48 times more" | the 10 a second is on a real ensemble, where nesting gains "an order of magnitude"; the 23.5 and 48 are from another test with jobs that exit at once (370 and 760 a second over a base of about 16) | S2-19 | the figure is set against the wrong base | c:S2#1 |
| 9 | 658 to 660, 1226 to 1228 | a manager is hungry "while waiting tasks are fewer than the larger of 10 and twice the workers"; outliers "cut off and retried" | the source gives two tuning values and not how they combine; the cut-off is a multiplier of the average task time, 2 in the example, and it is off by default | S2-23, S2-11 | the wording is the old account's reading | c:S2#2 |
| 10 | 983 | conflicts "fall from 67% to 18% of runs" | the source disagrees with itself: its body prints 67 % to 18 %, its appendix 65 % to 15 % | S3a-10 | figure differs inside the source | c:S3a#4 |
| 11 | 992 to 994, 1002 to 1003 | "Every remedy that was measured to work acts before the write ... None acts after"; two to eight writers | three remedies at or after the write have measured, smaller effects (the version check at the write; sync points over a queue, 16 to 32 at 2.23 times the tokens; a reconciler, 9 to 19); the largest effects remain before the write. Accounts from practice at 16 and at hundreds of writers, not measured in the papers' sense; one of them accepts a steady low error rate inside the run, against lines 464 to 465 | S3a-1, S3a-8, S3a-12, S5b-34, S5b-35 | sharpened; "None" does not stand | c:S3a#6, c:S5b#15 |
| 12 | 999 to 1000 | "a model that resolves the merge passed 16 %"; the merger session as the weak path | the resolver of that study is a model of half a billion parameters; the 16 % does not measure a join made by a session of the working model. Beside it: the field's alternative (regenerate from the present base) with a table for when; the platform's copy per writer is checked by path and command text | S3a-12, S1-47, S1-44, S4b-22 | sharpened | c:S3a#7, c:S1#13, c:S4b#18 |
| 13 | 935 | a border shifts the odds of contact "two- to three-fold" | "around 2-4-fold" in the 2019 review; the two-to-three wording was not found at the lines opened | S8a-19 | wording not found | c:S8a#4 |
| 14 | 1199 to 1200 | references within about 5 seconds count as one; history kept about 200 seconds | the 200 s is twice a ratio of prices that moved five-fold in eight years; the 5 s was not found at the places opened and is not carried | S7-20, S7-21 | figure not found | c:S7#10 |
| 15 | 1245 to 1248 | Parsl: "use up 23.6 % for a 9.9 % longer run" | opened: 68.15 % to 84.28 %, and 301 s (the 331 s is on the account); the guide's inequality signs are lost in the copy; the cache key differs between the paper and the current guide | S2-22, S2-5, S2-28 | figure differs from the account's | c:S2#7 |
| 16 | 903 to 905 | "five levels, about 40 summaries" for 10,000 symbols at fan-out 8; the prefix "grows as the logarithm of the code's size" | the depth agrees (5.2); by the tree code's list per level it is 150 to 780; by the tree of scales 35 at a fan-out of 8 and 25 at 3; the logarithm is the case of equal text at every level, one of three (a power where parents are larger than children, bounded where they are smaller) | S7-3, S8b-8, S8a-3 | sharpened, three ways | c:S7#4, c:S8b#2, c:S8a#8 |
| 17 | 840 to 844, 1294 | row 3 of section 5 lists the cell alone on the side of "held for the next round" | the agent system with the shared world model proposes tasks only between cycles: it stands on that side too | S5a-29 | changes what the row can be taken to say | c:S5a#8 |
| 18 | 63 to 64, 1216 to 1219, 1376 to 1377; 1212; 1200 to 1201, 1211; 1110 to 1111; 1194 | the structure of code has no account and blood vessels have none ("Nothing is carried"); part 2 of the database account is owed and the tree-code account partial; from K10 nothing is carried; none of the tree's fields was opened at its source | no longer so: 340 entries on the structure of code, 322 carried; two vessel accounts, 116 of 144 entries carried; both accounts written since; the deck's two-stage evaluation carried with the order of design; the sources of all five old tree accounts opened at the places the blocks name | S1-1 to S1-50, S8a-1 to S8a-16, S7-19 to S7-30, S6b-5 | no longer so | c:S1#1, c:S8a#1, c:S7#12, c:S6b#16, c:S8b#14 |
| 19 | 942 to 947 and 55 to 56; 939 to 940 | grid cells: "the limit does not bind and nothing is carried"; the fold: "No law carries" | the first holds for the capacity of keys a program makes; four laws of the same field lie outside it and are carried (drift of a state kept up by increments, the tree of scales, the price of reading a code back, what splits and what needs the whole). For the fold three laws are in the accounts with their sizes; each still needs the kit's own measurement | S8b-1, S8b-3, S8b-4, S8b-7, S8b-8, S8b-10, S8a-17, S8a-20, S8a-24 | sharpened, not contradicted | c:S8b#1, c:S8a#2 |
| 20 | 1221 to 1255, 1257 to 1258, 1210 | the field entries of laboratory software, agent systems, the learning bank and the immune repertoire | incomplete: by the map 19 of the 50 laboratory mechanisms were absent or a pointer only; 14 mechanisms of the agents account and 29 of the learning bank had not reached the record; the immune field's law of count and local rule were pointers. All carried now | S2-1 to S2-42, S3a-2 to S3a-8, S3a-38, S3a-43 to S3a-56, S8b-30, S8b-32, S8b-39 | carried now | c:S2#17, c:S3a#14, c:S8b#13 |
| 21 | 782 to 783 | the returning item "cannot wait in the queue for itself" (Zukerman, lines 15054 to 15056) | the words were not found in that copy by the session's search (a line break may hide them); the load law itself was opened at lines 15066 and 15236 | S3a-43 | not found; not contradicted | c:S3a#15 |

### 6.2 Sharpenings and confirmations, by the record's lines

| # | lines | what the record says | what the sources add | blocks | from |
|---|---|---|---|---|---|
| 1 | 53 to 56, 564 to 567 | the field's extreme width is not what the kit needs | the improving stage is narrow in the field too (50 to 200 founders a pool); the width belongs to the standing set | S6a-19, S6a-27 | c:S6a#11 |
| 2 | 203 (Q1) | 20 helpers per session; 16 workflow agents, settable 1 to 256 | confirmed as read; at the limit the spawn fails and the error says not to retry; resumes and forks pass the limit; depth 3 layers; 4,096 items a call and 1,000 agents a run; S4a's pages change nothing in it | S4b-7, S5b-38, S4a-9 | c:S4b#1, c:S5b#5, c:S4a#20 |
| 3 | 204 (Q2) | the meter is not a published size | still not published; two windows (rolling five-hour, weekly) shared by all models and the chat products, model-family limits beside them; at the limit the default is to wait | S4b-7 | c:S4b#2 |
| 4 | 205, 746 to 748 (Q3) | not known; "If a cached read weighs nothing ... if it weighs like a fresh token" | both ends are excluded by the pages' wording (a cached read draws usage, below the input rate); the ratio is still not given; the one-hour life has a dearer write; a weighting in use elsewhere is 1, 1, 0.1, 5 | S4b-1, S4b-8, S3a-28 | c:S4b#3, c:S3a#2 |
| 5 | 207, 1315 to 1316 (Q5) | "assumed yes" | read, with conditions: yes for a mod's own requests, for a fork against its parent, for parallel sessions in one directory; no for a fresh subagent against its parent; four ways it fails without an error; workflow helpers are held until the first response begins, at most 5,000 ms. Not exercised | S4a-2, S4a-3, S4b-3, S4b-4, S4b-8, S5b-38 | c:S4a#2, c:S4b#5, c:S5b#4 |
| 6 | 208 to 209 (Q6, Q7) | 13 and 32 to 39 on reading sessions; for a worker that writes code not known | others' counts on coding runs: 11 to 35 tokens re-read per token taken in; 15.9 spent per token held in another maker's agent tree; 18.4 in the page's own example. The platform hands a program the four counts of every request; the Agent tool's `totalTokens` is not a total across the run | S3a-8, S3a-28, S5a-37, S4b-1, S4a-7 | c:S3a#1, c:S5a#19, c:S4b#6, c:S4a#5 |
| 7 | 211, 437 to 441 (Q9) | how alike attempts fail is not known | a cause and a split: the part of the error that belongs to the cut falls as M^(-1/2) under cuts drawn anew; the rest does not | S7-16 | c:S7#15 |
| 8 | 216, 1317 to 1319 (Q14) | "not known here" | answered in part: a single request with no conversation around it exists, sent by a program inside a session on the session's credentials, with no tools; no slower, cheaper class is named; a bare headless run does not use the subscription login. The pilot pattern says what Q14 decides | S4a-1, S4b-2, S4b-5, S2-12 | c:S4a#3, c:S4b#7, c:S2#11 |
| 9 | 220 to 223 (R1) | a worker of n requests pays the sum of its windows | the form n x w0 + a x n(n - 1)/2; the published loops bound n alone; a meeting's input grows with the square of its turns; the single request's prefix holds nothing the kit did not put there, a worker of the session kind carries its always-loaded set on every request | S3b-29, S3b-56, S4a-1, S4a-4 | c:S3b#11, c:S4a#6 |
| 10 | 230 to 238, 316 to 319 (R3) | width is a rate of tokens | agrees with the platform's page (ten agents in parallel use quota roughly ten times as fast); a vendor's figures: a system of helpers at about 15 times a chat's tokens against 4 for one agent | S4b-7, S5b-36 | c:S4b#8, c:S5b#16 |
| 11 | 263 to 264, 311 to 320 | 13-fold from 8 to 192; s is the designer's to cut | opened: s about 0.5 % against about 6 %, which at p = 4 is 3.9 against 3.4; a floor under s (precise locating does not parallelise); W/S at most 4.8 as jobs were then cut; a wider run is not guaranteed faster; the overhead in four parts, each with a law | S5a-1, S1-14, S1-39, S1-40, S7-15 | c:S5a#1, c:S1#7, c:S7#13 |
| 12 | 266 to 272 | three devices for items at a border | two more forms in code: duplicate to every piece touched and keep the highest score; flank, then trim each output to its own stretch | S3b-6 | c:S3b#3 |
| 13 | 273 to 281, 639 to 640, 1298 | a fixed rule into equal pieces; more pieces than workers; a best piece size; the rule of thumb on concurrency | three cuts in one code and a hand-out heaviest first; pieces per worker 21 to 26 at 92 %, 7 to 15 at 90 %, 3.5 to 7 at 70 %; a second measured case of a short stage that slows; two further rules (the outermost independent level; a split after k start costs); a law on the other side (every overhead falls as the grain grows); the rule of thumb keeps the centre at about a sixth of its ceiling | S3b-2, S3b-3, S3b-4, S5a-5, S5b-1, S1-7, S1-41, S7-15, S5a-16 | c:S3b#2, c:S5a#2, c:S5b#1, c:S1#8, c:S7#14, c:S5a#3 |
| 14 | 282 to 284 | the list read once per job | opened; the arithmetic checks; the kit's thing with the list's latency is the cache entry, not the ledger | S5a-7 | c:S5a#5 |
| 15 | 295 to 296, 325 to 326 | the margin as fixed, read-only text; a registered read across a border measures the margin | valid only for reads whose last writer in the round is no one; the platform registers reads made with its read and search tools only, so a count of misses is a lower bound; reads across a border of the field's kind are expected | S1-8, S4a-16, S8a-19 | c:S1#2, c:S4a#17, c:S8a#6 |
| 16 | 297 to 303, 1302, 1414 to 1427 | the cut by a program; the five questions of section 9 | answered in kind: a superset where names resolve statically; the invisible links named; the size of the over-report in no text, with three numbers that give it computable from the code; D98 a rule with a named condition; the edges and their costs; rings one piece. A third way for row 11: a model writes the rule that cuts and a program applies it | S1-9, S1-10, S1-14, S1-15, S1-24, S1-29, S1-32, S2-9 | c:S1#4, c:S2#13 |
| 17 | 304 to 306, 1297 | pieces whose reach does not meet are landed in any order | clean as text is not clean (about 8 % of such merges failed build or tests in one record of teams); what "do not meet" can mean and prove; a test for it without a run | S1-43, S1-17, S1-6, S1-18 | c:S1#3 |
| 18 | 316 to 317 | a worker writing 2 K in half a minute | output includes thinking, by default up to "tens of thousands of tokens per request", set by effort | S4b-17 | c:S4b#9 |
| 19 | 336 to 338 | none of the measured systems has C1's three devices | two have the first in small (stubs committed before any delegation; coupled files packed into one assignment); B4's description of the finished neighbour is the second device's margin | S3a-2, S3a-4, S3a-7 | c:S3a#8 |
| 20 | 358 to 377, 386 to 389, 557 to 562, 1224 to 1226 | the law of the reserve; an armed switch; state set up once; three to five times over; excess free where the prefix is shared | confirmed at the source; a unit's spares held once its start has fired; starts of unequal weight; what is held armed must stay valid; 32 GB to 6 GB per task with a lock and a check before reuse; in the vessel field the excess exists because placing is random and comes with a test for removal; sharing has conditions the record does not list (one model, one speed, one set of tool definitions, one directory) | S6a-2, S6a-4, S6a-8, S3b-11, S8a-13, S8a-14, S4b-3, S4b-8 | c:S6a#12, c:S6a#14, c:S3b#4, c:S8a#12, c:S4b#10 |
| 21 | 390 to 404 | the lap as a multiple of the measured time; "No figure can be derived" | one system's rule in full (3 times the median, after 0.9 of the kind, with a floor); four things done to the first attempt at its limit; the field's hypothesis is a chance per unit of time, one of two, the other unread | S2-11, S3b-47, S6a-2 | c:S2#3, c:S3b#12, c:S6a#13 |
| 22 | 395 to 396, 1294 | preparation closed during a round | the class for which closure loses nothing; a built system that extends its plan after every edit; a third form (declared points, an explicit close) and a size for what a barrier costs (up to 1.8 times); supported by code (two builders race), with a third way to "once and only once" | S1-32, S1-25, S1-20, S2-42, S2-8, S3b-31, S3b-20 | c:S1#6, c:S2#4, c:S3b#14 |
| 23 | 428 to 434 | exp(-D) and exp(-2D); driven too fast, no accuracy is bought | confirmed with conditions: where the items differ by speed it needs two cycles; every cycle adds time and spend; the floor is reached only at vanishing speed; the control is a rate, not a structure | S6a-28, S6a-29 | c:S6a#3, c:S6a#4 |
| 24 | 439 to 446 | a person at 1 in 10; failure on demand from rate and test interval | confirmed at the source; the claim falls with the time given (0.1 at 10 minutes, 0.01 at 40); two persons not fully independent gave 6 in 100,000 against 1 in 100,000; tests more frequent than demands; a guard's worth differs by kind of fault | S6b-30, S6b-29 | c:S6b#4, c:S6b#5 |
| 25 | 447 to 454, 425 | few tries select; a scarce second judge | confirmed; the numbers of tries behind the waits (about 20, and 2 to 3, against about 100); a model with one critical assumption; the deadline matters as much as the scarcity; with fewer helpers the narrow response does not form at all | S6a-22, S6a-23, S8b-34 | c:S6a#7, c:S6a#8, c:S8b#10 |
| 26 | 457 to 458 | the recurring fault written into every later review | opened; the generator takes this feedback "selectively to avoid over-fitting" | S5a-28 | c:S5a#16 |
| 27 | 463 to 471, 497 to 498 | n at least ln(e/e0)/ln(m); a program's m is its cover | a sum over causes; m^n is a floor, not the value at a real pace; a gate's cover on this platform can be written down before it is measured; a saturating law for overlapping looks and a law with a term for harm | S6b-28, S6a-28, S4a-24, S8b-31, S8b-39 | c:S6b#3, c:S6a#5, c:S4a#12, c:S8b#11 |
| 28 | 472 to 476 | what makes a look independent | in three published codes the critic is the same model on the same record; two like passes caught none of five faults of a kind neither looked for; agreement was about 10 points higher when the reasoning was shown; two ways of telling at one exit count as the stronger alone | S3b-35, S5a-41, S5a-54, S6a-30 | c:S3b#10, c:S5a#18, c:S6a#6 |
| 29 | 477 to 483, 1295 | one or two tries, then discard; the formula | supported (redo whole; regenerate) and opposed under another condition (10 to 15 rounds against a sound critic); built systems allow 3 to 5 tries; one and the same change scored 0.47 to 0.53 over three rounds; the codes keep separate counters (form, passing failure, restarts); the platform bounds only refusals with no tool call between; the tries that can be afforded follow from the gap between the two pass shares; the count sits on the item | S1-37, S1-47, S1-48, S3a-16, S3a-39, S3a-40, S3b-30, S3b-23, S3b-27, S4a-30, S6a-22, S8a-25 | c:S1#10, c:S3a#9, c:S3b#13, c:S4a#10, c:S6a#9, c:S8a#15 |
| 30 | 486 to 490 | a layer that has not fired is taken as dead; the gate is held at each place | by default a gate that fails to decide lets the action through, on several routes without a report; the hold is safe only if it is put on a place when the place is made | S4a-25, S6a-7 | c:S4a#11, c:S6a#15 |
| 31 | 496 to 499, 1301 | a look by a model as a claimable layer | one field denies such a look soundness; a model-written check was right for 44 %; model judges against people (kappa 0.77 and recall 0.77 over failure kinds); the platform has the gate form built in, in two kinds, failing open | S1-48, S1-49, S3a-15, S4a-29 | c:S1#9, c:S3a#12, c:S4a#9 |
| 32 | 506 to 507, 1139 to 1141 | the judge repeats itself 88 % of the time; steps that come out the same are a program | the 88 % is still on the account (its text is one a stopped reader left, and it was not opened); a second system ships the fixed order as one of its kinds of agent | S5a-30, S3b-31 | c:S5a#15, c:S3b#15 |
| 33 | 522 to 529, 583 to 584 | the law of waiting; racing does not give M-fold speed | in tries the gain is (1 - (1 - q)^M)/q, near M only while M q is small, never above 1/q | S5a-24 | c:S5a#6 |
| 34 | 535 to 538 | 0.8 go round again; help sets the divisions | the exit does not depend on quality (a setting of the model); the graded reward is 1 to 6 doublings, the weak not removed | S6a-18, S6a-19 | c:S6a#10 |
| 35 | 542 to 545, 568 to 570, 601 | first choice right 33 to 53 %, one of ten 56 to 85 %; dependence not known | ten candidates of one proposer were worth about 2 to 2.5 independent tries; two unlike tools together solve 70 of 100 against 55 and 62 alone | S5a-36, S5b-33 | c:S5a#7, c:S5b#19 |
| 36 | 546 to 551, 580 to 582, 1292 | the allocation laws; dominance | confirmed at the source; the formula of growth on a hit, the discount time, the local rule; the winners were neither commoner nor faster, so the start time decides; a third allocation (attempts in proportion to one less the pass share); the same form in the vessel field, with its cure (a signal of unmet need) | S8b-32, S8b-33, S8b-35, S5b-24, S8a-12, S8a-13 | c:S8b#8, c:S8b#9, c:S5b#9, c:S8a#14 |
| 37 | 563 to 573 | M from the pass share; agreement where there is no check | a bound from the selector; a cost side (only distinct branches add to the chance and all are paid); 0.30 a try and five tries gave 0.53, not 0.83; a vote's sizes (about 20 points, a ceiling of 0.89 to 0.90) | S1-49, S3a-33, S5b-26, S5b-33, S5b-20 | c:S1#12, c:S3a#10, c:S5b#7, c:S5b#8 |
| 38 | 576 to 579 | passing losers kept and put in one swap at a time | a swap changes what consumers read unless the interface part is equal; a third treatment of a loser: its material moves into the one that stays | S2-16, S8a-15 | c:S2#14, c:S8a#13 |
| 39 | 585 to 587 | the remembered answer holds back the fresh one | three patterns, in one of which memory is what makes any answer possible; how memory holds back the fresh "is not known" | S8b-36 | c:S8b#12 |
| 40 | 603 to 605 | work whose worth is judgment has no selector | a second case: a loop with four people rating did not settle | S5b-30 | c:S5b#17 |
| 41 | 620 to 634, 669 to 671 | an inner loop four times faster; 136 and 147.3 against 174; the back-off; the give-up list | opened: the outer loop's response period at least four times the inner's; the three figures stand on one slide and which structure has which is not legible; where only the average matters the back-off is the bias alone; four of fifteen combinations unhandled | S6b-17, S6b-25, S6b-21, S6b-20, S6b-24 | c:S6b#6, c:S6b#7, c:S6b#8, c:S6b#9 |
| 42 | 635 to 638 | the overload response; circuits that return to base | opened; the text's own words are weaker (the halt "possibly", the loop what findings "suggest"); the feedback form returns only near saturation; an adapted circuit reports a change, not a level | S6a-35, S6a-38 | c:S6a#16, c:S6a#17 |
| 43 | 645 to 651, 673 | one dispatcher program holds; the centre that binds is made of model turns; nesting is not needed | supported in the platform's terms (a script decides what runs next; a timer runs at no tokens; after a person's stop a program's starts are refused and not queued); a model's turn in the hand-out binds at about one start in five minutes; one event-driven engine ends about ten processes a second; when one stage is made faster the order of release becomes a control; a level of N_k units may hold a place N_k / T; the margin shrinks to one order for a ledger written as a database row | S4a-9, S4a-32, S4a-33, S5a-16, S5b-15, S3a-36, S8a-1, S2-19, S2-36 | c:S4a#13, c:S5a#4, c:S5b#14, c:S3a#13, c:S8a#9, c:S2#16 |
| 44 | 652 to 656 | the rate set at the bottleneck; the back-off as a limit read with delay | a second mechanism for the same place (one head at the source, local rates, the valve by share of resistance); a correction of fixed size or in proportion leaves a residue and the level is held by a slower loop that integrates; the platform's caps are in turns and money, and the plan's limit is signalled after it is crossed; the stored reading's delay has a documented bound of 60 minutes; a program inside a session can read the plan's limits | S8a-8, S8a-9, S8a-10, S4a-6, S4b-38, S4b-26 | c:S8a#10, c:S8a#11, c:S4a#14, c:S4b#12 |
| 45 | 661 to 663 | never given up: no worker writes the user's files | a gate on the edit tools does not see shell writes; the permission rules and the sandbox do not cover the kit's own programs; a project-level gate stands inside every installed mod | S4a-24, S4a-39, S4a-26 | c:S4a#19 |
| 46 | 667 to 668, 677 to 678 | a map of control per kind of job; the rules are for steady running | the field's forms (each component alone and then together; overhead as idle time; the observer's own cost); the vessel field's rule of growth is "steady state only" too | S2-26, S8a-12 | c:S2#12, c:S8a#16 |
| 47 | 712, 741 to 743, 1222 to 1223 | reuse keyed on the exact command and inputs | the key has to hold the instruction's version and the hash of every text read; the key's contents for a model step, its three-part condition, equal calls made together all run, a replay is not a reproduction; what is left out of the key and which finished work may serve; the premise fails for a model, so reuse stands for passed results only; a key from content finds exact repeats only | S1-35, S2-28, S3b-28, S5b-13, S5b-27, S7-30 | c:S1#5, c:S2#5, c:S3b#8, c:S5b#12, c:S7#17 |
| 48 | 716 to 724 | every request ordered from the most shared text to the least | the system text comes before the prompt; at most four cached levels; what restarts the cache; a counter-example in code (persona first) and a condition (results in the order of the calls keep the text equal); which summaries stand at which level, and the linear total; two organisers overlap on the same scales and a cache by exact prefix admits them only nested | S4a-3, S3b-37, S3b-26, S3b-43, S7-10, S7-27, S8a-22 | c:S4a#7, c:S3b#19, c:S7#16, c:S8a#17 |
| 49 | 725 to 729, 760 | a stronger model can do a weaker one's work and not the reverse (assumed) | narrowed: with selection a weaker, trained model did the stronger one's single-attempt work on one kind of task at about a hundredth of the price and could not on another; a dearer resource pays only above its price ratio | S5b-22, S5b-31 | c:S5b#6 |
| 50 | 780 to 787, 803 to 804, 1052 to 1056 | a batch's best time; restore, reclaim or discard by reversibility; holders and the cage | confirmed, with the first-order form for three sizes of start-up; the source's deciding quantity is the rate of decline; 61 new entries add thresholds, grades and schemes; now opened, with the sizes of the grip and the tenth | S6b-12, S6b-42, S6b-43, S6b-44, S6a-26, S6a-32 | c:S6b#10, c:S6b#11, c:S6a#18 |
| 51 | 790 to 791, 818 to 821 | a worker hands back what it does not do right; whether a model can tell is not known | one code has the harness do the sorting; a stated worth for "unsure" puts the line at a 0.55 chance of being right, learned there by training; two measured cases (a repair that passed by dropping what was asked; 66 % right, 21.9 % handed back, 11.6 % wrong) | S3b-34, S3b-53, S5b-19, S5a-42, S5a-50 | c:S3b#16, c:S5b#10, c:S5a#17 |
| 52 | 833 to 859, 868 to 869 | the record has to be sufficient; too coarse a record errs one way | a second error pulls the other way, so fineness has an optimum; sufficiency by the order of writing; makers kept apart from orchestrators; the platform's own compaction is a hand-over through a model-written summary that "can lose important details", and each of its stores has a stated end | S5a-26, S5b-10, S5b-11, S4a-13, S4a-11, S4b-14 | c:S5a#9, c:S5b#11, c:S4a#16, c:S4b#20 |
| 53 | 845 to 850, 863, 866 to 867 | any worker may be lost, 2.5-fold; start-ups hold most incidents; no hand-over inside a unit | the figure with its place and its condition (the cost per sample rose at the largest size); the terminations were about 0.5 % of the jobs; the platform's own table of what a hand-over carries, restarts and loses; the start-up figure is a citation of an industry study | S2-35, S5a-20, S4b-20, S6b-37 | c:S2#6, c:S5a#10, c:S4b#17, c:S6b#18 |
| 54 | 889 to 902, 906 to 908 | read only what is needed; the opening rule; one far line can matter wholly | sizes (leaving out 60 % of the bytes gave 1.7); the rule's law and scale and two later forms; distance to the nearest member and three guards; updating pays when under about 1 % is due; from the structure of code three forms and no threshold, with one measured case of summaries first; two forms in code; the field's own fixed rule fails without bound too | S5b-9, S7-4, S7-2, S7-5, S7-14, S7-11, S7-1, S1-12, S1-23, S1-28, S3b-45, S3b-41 | c:S5b#20, c:S7#2, c:S7#3, c:S7#6, c:S7#5, c:S1#11, c:S3b#17 |
| 55 | 910 to 921 | a fixed store, allocated; "20.00 % hits against 9.19 %"; replay is a fixed amount | the interval a thing must be used within is a ratio of costs; the count of prefixes real work can keep alive; where the queue is known the bound itself applies; on the same row a tuned fixed policy reaches 17.88 %; confirmed at the source, and an item's turn falls with each pass | S7-20, S7-21, S7-22, S7-23, S8b-25 | c:S7#7, c:S7#8, c:S8b#7 |
| 56 | 924 to 932 | the tags keep distances; the sparse form is not needed | the lemma has a second term that vanishes only when every input has the same total; the lead "is per active cell, not per operation"; a bound on what any such tags can tell apart | S8b-11, S8b-12 | c:S8b#3, c:S8b#4 |
| 57 | 934 to 940, 1209, 1336 | near along the chain is near in space; the ratio of reads inside to reads across; one mechanism, two regimes | below about 10 Mb, as a power near 1 to 1.2; a raw ratio carries each place's own visibility: the field balances the table first, judges against a base, and a summed table does not say how often within one run; the two regimes with their sizes and the cost of the switch | S8a-17, S8a-19, S8a-24, S8a-21, S8a-22, S8a-23 | c:S8a#3, c:S8a#5, c:S8a#7 |
| 58 | 949 to 956 | "No selection rule in numbers is in the texts" | still no rule; a measured predictor (the count of waking re-runs explains 0.554 of later replay); counter-cases; the arbitration between planner and habit and the surprise signal with its law | S8b-21, S8b-22, S8b-27, S8b-29 | c:S8b#6 |
| 59 | 970 to 972, 981 to 985, 994 to 995 | 82.5 against 63.8 and 66.4; talk does not carry | means per repository (by tests passed 46.2, 24.6, 20.7); part of the gain belongs to one-line intent comments; the cause is timing (21 to 23 % of messages read before the first edit); on the platform a message is "delivered" when queued and the sender's name is not verified; it is read between tool calls, and an idle receiver pays a whole turn for it | S3a-1, S3a-10, S4a-19, S4b-24 | c:S3a#3, c:S3a#5, c:S4a#18, c:S4b#13 |
| 60 | 1019 to 1020, 1034 to 1043, 1067 to 1070 | lines 300 to 601 of the review not read; e^(-c) left uncovered; a product passes by surviving occasions to be thrown out; the copying enzyme | still unread; N H_N picks cover all (519 for 100), the last tenth costs 56 % of them, an index gains a factor k; agrees with a second text; now opened at the course page | S6a-11, S6a-15, S6a-16, S6a-22, S6a-40 | c:S6a#21, c:S6a#2, c:S6a#19, c:S6a#20 |
| 61 | 1084 to 1090 | a faulty worker named from a few shared measures; ten smaller passes reach 98 % | per-request measures cost nothing in the kit, so the limit that few sensors relieve does not bind, and the criterion for choosing measures carries; confirmed at the source (0.9275 against 0.950) | S6b-8, S6b-9 | c:S6b#12, c:S6b#13 |
| 62 | 1094 to 1107, 1116 to 1118 | the waits the harness imposes; the window's back-off; a first check 15 to 20 minutes into a transfer; released before use | confirmed, with guaranteed against theoretical changes and the roll-back; more such waits on the platform (a scheduled prompt fires between turns, shifts of up to 30 minutes, about 10 seconds to move a session); three levels, each gap its own rate times response; 2 to 3 % of a transfer of about 12 hours, with a written agreement and a stop on a missing confirmation; K16 carried whole | S6b-27, S4b-9, S4b-25, S6b-20, S6b-39, S6b-41 | c:S6b#19, c:S4b#15, c:S6b#14, c:S6b#15, c:S6b#17 |
| 63 | 1153 to 1169 | many small instances; a rename as the only exclusion and 300 s; stages data-parallel inside; the shared header; unwritten rules of order | opened (48 hours against 120); at the tail of a phase the same code turns the other way; a second code builds a whole queue on the rename, with 6 s to notice a lost holder, and the platform's figure is about a minute; sending a table of gigabytes to every node is a serial step; the condition of "negligible" is named in the 2015 thesis, and the same system also does the reverse; 5,000 of 180 billion, with the cause | S5a-6, S3b-15, S3b-19, S5a-7, S4b-19, S4b-21, S3b-17, S5b-5, S5a-13, S5a-15, S5b-4 | c:S5a#23, c:S3b#6, c:S3b#18, c:S5a#12, c:S4b#19, c:S3b#5, c:S5b#2, c:S5a#11, c:S5a#22, c:S5b#3 |
| 64 | 1170 to 1187 | two tries, 2 s times 3; stalled after ten intervals; a few fixed ways of reaching the code; best width by program; slow pieces flagged | the multiplying wait and the doubling are in the code, the default values still on the account; the count of retries is cleared after two minutes of running; the later critique carries too; the table whole (the best width runs from 2 to 8 by program); the tail rules only when p > N/k | S5a-19, S5a-18, S5a-11, S5b-31, S5a-10 | c:S5a#13, c:S5a#14, c:S5a#20, c:S5b#18, c:S5a#21 |
| 65 | 1195 to 1198, 1204 to 1207 | plan choice; versions; held changes 16 times cheaper; the dentate gyrus | orderings that need no estimate; write skew and the test for it; the general law with its five conditions, and a read before each write removes the gain; separation by degrees, the two paths, spread and not mean, the switch at half the features, the capacity of recall | S7-24, S7-25, S7-19, S8b-13 to S8b-17 | c:S7#11, c:S7#9, c:S8b#5 |
| 66 | 1241 to 1242, 1253 to 1255, 1261 to 1262 | a place sent without the prefix pays the read; not started in too short a slice; a fixed number of tries is outside the model | the "node" is an exact text that no worker owns, so what remains is the first write and the lapse; the field's rule has two numbers (10 and 35 minutes in its case); the queue forms also need Poisson arrivals and exponential service, the load law needs none of it | S2-29, S2-35, S3a-43 | c:S2#15, c:S2#9, c:S3a#16 |
| 67 | 1293 to 1298 | section 5, rows 2, 3, 5 and 7 | row 2: a break-even interval and a count; row 3: a round as an era with a length; row 5: a law (hits per step q/(1 + q)); row 7: the amortised law with its conditions, and the field's rule that overhead is at most a tenth of the work | S7-20, S7-23, S7-12, S7-19, S3a-33, S2-4 | c:S7#18, c:S3a#11, c:S2#10 |
| 68 | 1317 to 1324 | section 6, items 3, 4 and 6 | item 3's reading is done for these pages; item 4: the outside process's commands are named; item 6: a call returns the context window's use and the plan's limits | S4b-5, S4b-27, S4b-38, S4a-7 | c:S4b#16, c:S4a#4 |

### 6.3 What opening showed in the accounts and the texts themselves

These are not statements of the record; they bear on blocks. From the hand-backs.

- The conflict study's sentence on 33 % of 399 merges does not agree with its own percentages, by which about 8 %
  of merges clean as text failed build or tests (S1-43). CodePlan's body says 437 matched blocks where its table
  says 337 (S1-26). Two of the three ratios given for Graham's bound were not seen in the source (S1-39, S1-40).
- In the archives: one system's wait at a time limit takes the clock's time for the time elapsed, so a program
  that has not exited when its output ends is destroyed and counted as a success (S3b-47); a stop "after two
  corrections" does not fire on the harness's own corrections (S3b-30); a counter in the cut by load is raised in
  one branch only (S3b-3, S3b-10).
- The platform's guide and its reference both list 34 events where an account gave 33; an agent hook's default
  timeout is stated two ways (S4a's hand-back). `ACC-O7d-agents.md` has a damaged head; its 94 entries are whole
  (S4b's hand-back).
- The words "caused by a sort order invariant" were not found by S5b in one copy and stand in another at lines 392
  to 393 (S5a-15, S5b-4). One text prints a saving as "almost two orders of magnitude" and as "a factor of 25"
  (S5b-12); a cost formula has max in the formula and "min" in the sentence after it (S5b-8). The two statements
  of the link-following step belong to two values of its fraction (S5a-49).
- The pinch text swaps its two targets at its line 611; the catalyst review calls poisoning usually reversible in
  its table and irreversible in its conclusions; the old account's "18 against 90" is a rejoining of damaged lines
  (S6b's hand-back).

---

## 7. What was never read, and what rests on an account only

### 7.1 What rests on an account only

Of the 558 blocks, 386 have at least one source place opened by the carrying session and 172 are "account only"
(the index's eighth column). The counts per group file are in the table of section 2.2. By session, from the
hand-backs: S1 19 of 50, S2 22 of 42, S3a 30 of 56, S3b 27 of 56, S4a 7 of 43, S4b 7 of 38, S5a 16 of 54, S5b 13
of 38, S6a 1 of 40, S6b none of 47, S7 8 of 30, S8a 9 of 25, S8b 13 of 39. The final groups with half or more of
their blocks on an account only: 13 (4 of 5), 14 (4 of 5), 17 (its one block), 20 (2 of 2) and 21 (3 of 3); of the
numbered groups, group 8 has the most (22 of 49), then group 1 (30 of 70).

Inside the "opened" blocks single statements still rest on an account. The hand-backs name them; the largest sets:
- S2: 26 of the 50 old mechanisms carried on the account alone (A7-002, A7-006 to A7-012, A7-016 to A7-018,
  A7-021 to A7-023, A7-025, A7-031, A7-037, A7-038, A7-041, A7-042, A7-045, A7-046, A7-049 to A7-052); the Work
  Queue manual, one system's wording of the time request, two figures of nesting and one table were searched for
  and not found.
- S3a: nine old rows (A8-003, A8-004, A8-005, A8-010, A8-017, A8-019, A8-029, A8-061, A8-064) and the equations of
  A8-001; rule 3 was met by sentence, not by section.
- S3b: every block that rests on `ACC-AR4` and `ACC-AR5` (S3b-37, S3b-39, S3b-42 to S3b-44, S3b-48 to S3b-54,
  S3b-56 wholly), whose archives the brief said not to open.
- S5a: S5a-12, S5a-14 and S5a-30 from the old account without their place opened, and the figures named in its
  hand-back, point 2 (among them the accuracy ranges behind S5a-36).
- S6b, S7, S8a, S8b: the statements each hand-back lists under "what could not be done"; S8a's round-2 figures and
  S7's "about 5 s" are not carried as sizes.
- Every size for the kit, in every block, is the session's own arithmetic on a field's law, marked [mine]; where
  it uses numbers for the platform's weights it is an illustration, since Q3 is not measured.

Not carried at all: 496 entries, each in `LISTS-a.md` with its reason (S1 18, S2 67, S3a 27, S3b 8, S4a 15, S4b
37, S5a 40, S5b 64, S6a 18, S6b 64, S7 34, S8a 38, S8b 66). Most are an old account's own notes of what was not
read, quantities of a field with no counterpart in the kit, and 55 leads of `ACC-P12` that are not readings.

### 7.2 What was never read

**Stopped by the platform's safety check** (nine readers of step 2; by the round's limit the parts stopped and
were not retried or reworded). Eight left a partial account, which was carried as written and no further:

| reader | texts | what exists |
|---|---|---|
| P01 | genetics and chemistry: X-016, X-005, X-037 | `ACC-P01-genetics.md`, partial (carried by S6a) |
| P07 | two AI systems for chemistry: X-066, X-065 | `ACC-P07-published.md`, partial (S5a) |
| P11 | two AI systems for biology: X-069, X-064 | `ACC-P11-published.md`, partial (S5a) |
| P32 | the immune repertoire: X-164, X-167, X-175, X-166, X-174 | `ACC-P32-immune.md`, one text of five (S8b) |
| P33 | the immune repertoire: X-171, X-173, X-176, X-172, X-170; the mushroom body: X-180 | `ACC-P33-immune.md`, one text of five (S8b) |
| AR4 | the archives X-098, X-099, X-103 | `ACC-AR4-published.md`, partial (S3b) |
| AR5 | the archives X-101, X-102, X-104 | `ACC-AR5-published.md`, partial (S3b) |
| O4 | X-058, X-061, X-060 | `ACC-O4-published.md`, partial (S5a) |
| O4b | X-059, X-062 | no account |

**Carried by nobody**, because no account holds them: the archives of aizynthfinder, chemcrow and robin; how the
virtual-lab system's meetings are composed into a run; eight of the ten immune texts; the later part of the
research-system text behind `ACC-O4` and the unread parts of the tree-search planner; two agent systems of S5a's
partial accounts that have no entry; the two texts of O4b; and one text the safety check had stopped a reader on,
which S5a did not open on purpose (the 88 % of S5a-30 rests on the old account).

**Archives read in part** (an archive was read where its architecture lives): adam (18 of 721 members), aiida-core
(24 members), Biomni (the members its account lists).

**Left at a window line in step 2 and read since**: X-273 lines 1895 to 2913 (read whole by S3a) and X-288 lines
3417 to 4452 (read whole by S4a, as fifteen items O7a-T1 to O7a-T15).

**Parts of texts that the sessions name as still unread by anyone**: `courtot2018-dormant-origins` lines 300 to
602, where the second hypothesis for the firing of the reserve is; lines 300 to 590 of the germinal-centre review;
the second assembly course page; about two thirds of `dekker-mirny-2024`; lines 4909 to 5303 of the Darwin Godel
Machine text; Claim Plane's section 9; how a tree is updated in place, GADGET-2's other sections and control by
page-fault frequency (S7); the composite curves and worked network of the pinch text and the other ranges S6b's
hand-back lists; the 1,451-line architecture file behind lead P12-55; the parts of partly read texts that step 2
classed as reference lists (17 texts) or as outside what the text was fetched for (12 texts, mostly four books).

**Pages of the platform that no account read**: on workflows (their width and limits), on agent teams, on prompt
caching outside its lines 60 to 344, the reference page for mods, the API's pages on the minimum cacheable length
and the rates, and the pages on headless runs and permission hosts, the precedence among rules, hooks and mods,
the built-in guard, the Agent SDK's callback hooks and the token and cost counters. S5b opened a few lines of
three of them for one block (S5b-38). Measurement 2 of section 5 is this reading.

**Could not be read as fetched, or not had**: X-277 (a PDF cut short); X-244 (a saved "page not found"); the 15
texts the price file leaves out (scans with no text, doubles, rows with no path); the 1980 working-set paper (a
scan without text); 28 leads of `ACC-P12` with no source on disk; supplements the texts point to; the 66 texts not
had, which were not fetched, among them by the hand-backs: the fidelity of copying with its sizes per layer, the
founding papers of proofreading and the graduate cell-biology texts (a sign-in notice and two bot checks: they
need the owner), the design textbook, a scanned chapter and one lecture of chemistry, the 1986 tree-code paper and
Salmon and Warren 1994, Murray's 1926 paper (a stub of 1,817 bytes; the law is carried through two later texts).
The sizes owed for the earlier round's F1 to F16 are in no text opened.

**Lost in the plain copies**: the displayed equations of two vessel papers are images (S8a-3's sum over the levels
is that session's reconstruction, which gives back the papers' stated cases); symbols of the grid-cell
supplement, of two immune papers, of several formulas of the Salmon thesis and of the pinch text; tables that no
reader could read (S1's hand-back lists four); no figure of any text came through.

**Listed as not read in the record's own section 8 and still so**: the earlier field files of lanes A and B and
of the session tree (`context-tree-2/FIELD-*.md`; S7 notes that the round-2 field files are not among its
accounts), the two decision records, section 2.1 of the designers' notes, the library's records behind the
board's table. Lane C's file was read for `ACC-C50`, whose 24 entries are second-hand.

### 7.3 Limits of this file

- One head, of the same model as the thirteen carrying sessions and the readers of the accounts. Nothing here has
  been checked by a run.
- Of the 558 blocks, 88 were opened here, and of those only three lines each, cut at 450, 280 and 220 characters.
  Every other statement about a block rests on the index's row or on its session's list. The paragraphs of section
  3 say where mechanisms meet; they are not a reading of the blocks, and a decision takes the group files.
- The joining of rows in sections 4, 5 and 6 (159 rows into 64 new places and eleven old ones; 159 rows and the
  record's 15 into 60 measurements; 237 rows into 89) is this head's. Another head would join differently; every
  joined row names its parts, so each can be read apart in the lists.
- The final groups 14, 16 and 24 set neighbours under one number. The group files are untouched, and the parts are
  named in the table of section 2.2.
- A program checked that every block id cited here exists in the index, that all 29 group files are in the table
  of section 2.2, and that every row of the three lists is named by at least one row here. Its counts are in
  `TRANSFER-FINAL-HANDBACK.md`.
