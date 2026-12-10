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

<!-- TABLE-2 -->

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
