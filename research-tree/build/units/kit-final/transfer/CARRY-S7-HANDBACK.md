# Hand-back of session S7 (step 3 of the kit's final-design round): the Barnes-Hut tree code and database engines

10 December 2026, Fable. Brief: `research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`. Nothing was run, built,
fetched or tried. Nothing is designed, chosen or judged.

## What was written

- `research-tree/build/units/kit-final/transfer/CARRY-S7.md`: the whole (1,330 lines). It is the five parts joined
  in order, byte for byte: `CARRY-S7.part1.md` to `CARRY-S7.part5.md` in the same folder. A reader takes the whole
  or the parts, not both.
- This file.

## The three counts (checked by a program over the file: every entry id found once, in a "From" line or in list (a))

| | entries |
|---|---|
| in the group's accounts | 375 |
| carried (in the "From" line of a mechanism) | 341 |
| not carried (list (a), six groups, each with its reason) | 34 |

By account: the old accounts by the rows of `STEP1-MAP.jsonl`, 75 (database A9-001 to A9-049, tree code A9-050 to
A9-075), of which 66 carried and 9 not (the 9 are notes of what had not been read, not mechanisms); `ACC-P14` 43
(38 and 5); `ACC-P15` 34 (34 and 0); `ACC-P16` 48 (47 and 1); `ACC-P17` 88 (75 and 13); `ACC-O6` 14 (13 and 1);
`ACC-P19` 73 (68 and 5).

Thirty mechanisms: S7-1 to S7-18 the tree code, S7-19 to S7-30 database engines. All 39 old-account rows that the
record of the round before had dropped (the rows the brief's command prints) are among the carried.

## By group of `TRANSFER.md` section 3

| group | mechanisms |
|---|---|
| 9 (a) what a worker is given to see: the tree's summaries | S7-1, S7-2, S7-3, S7-4, S7-5, S7-6, S7-8, S7-9, S7-13, S7-29 (and S7-10, S7-14 in part) |
| 9 (b) a fixed store | S7-20, S7-21, S7-22, S7-23 |
| 6 a target and the tree of prefixes | S7-10, S7-24, S7-30 |
| 1 the cut and the margin | S7-14 |
| 5 control | S7-12 |
| 3 and 4 independent looks, variants | S7-16 |
| 8 state outside the worker | S7-18, S7-26 |
| 10 several writers | S7-25 |
| new: the tree's own shape and upkeep | S7-7, S7-11, S7-27, S7-28 |
| new: batched work through levels | S7-19 |
| new: measuring the result | S7-15, S7-17 |

## The new groups, and why each was named

1. **The tree's own shape and upkeep.** The record's 9 (a) takes a tree over the code as given. The accounts hold
   how such a tree is built, how large and deep it comes out, when a node is too small for a summary, how
   summaries are composed from below, how items that belong to several regions are housed, and when summaries are
   made again.
2. **Batched work through levels.** The buffer tree, the B-epsilon tree and the LSM tree share one law (the fixed
   cost of a transfer divided by the batch, with five conditions). The record had one sentence of it.
3. **Measuring the result.** The field's ways of measuring: overhead as a sum of four parts with a law for each,
   and accuracy as a whole distribution against a reference, with paired runs. The record has no group for how a
   result is measured.

## What the map's finding comes to

The map showed the last design carrying the tree code's shared list and angle rule with their sizes cut to "about
2", and nothing of the database field. In `CARRY-S7.md`:
- the shared list is S7-6 with its sizes (groups of about 64 with a broad minimum; 0.28 of the group size sharing
  a list; 20 % more far uses and a few times the near ones; a cap of 20,000; at most about two at equal accuracy;
  slower for flat systems at large angles), and with the guide's own statement, opened, that the factor of two
  needed "tighter coding" as well: list (c), row 1, marks this as contradicting the record's lines 889 to 893;
- the angle rule is S7-2 (its law of failure, the safe forms and what they cost), S7-3 (the list per level, which
  puts the record's "about 40 summaries" at 150 to 780 if code behaves like space, by my arithmetic) and S7-4
  (opening by estimated error);
- the database field is S7-19 to S7-30, twelve mechanisms.

## What rests on what

- **Opened by me** (the plain copy at the lines named in each "Opened" line): the guide and its `treeload.c`;
  GADGET-2 at eight places; the Salmon thesis at eight places; Barnes 2026, appendix A; the block-step paper at
  two places; Dehnen 2002 at two lines; and for the database field Bender, LRU-K, ARC, Denning and the three
  course notes at the places of every law and size carried from the old account.
- **On the account only:** S7-16, S7-17, S7-18 and S7-26 to S7-30 whole; in the other mechanisms every statement
  marked [account], among them both Dehnen criteria (S7-4), the fast multipole counts (S7-10), the LSM and
  buffer-tree laws (S7-19) and all of Comer, Guttman and the slide sets (S7-27, S7-28). None of those entries
  marks its law as doubtful, except the garbled formulas named in the text, whose readings are said to be
  readings.
- **Every size for the kit is my arithmetic** on a field's law, marked [mine], and where it uses numbers for the
  platform's weights it says "for illustration": Q3 is not measured.

## What could not be done

1. **Not opened, though an old-account entry is carried from it:** the round-2 figure "14 of 114 s" (the round-2
   field file); the guide's sentence on quadrupoles; GADGET-2's count of 200 to 4,000 uses a particle and its
   step hierarchy; the course note's stopping rules and its counter-example of ten makes and a hundred models.
   Each is marked in the text as not opened; none carries a size into the kit.
2. **Looked for and not found:** LRU-K's "about 5 s" for the correlated period. It is not carried.
3. **Still unread by anyone** (list (a), group 1): how a tree is updated in place; GADGET-2's other sections;
   control by page-fault frequency; the 1980 working-set paper (a scan without text); the sizes of the round-2
   database set. Not had: the 1986 paper and Salmon and Warren 1994.
4. **The round-2 field files themselves** (`context-tree-2/FIELD-BARNES-HUT.md`, `FIELD-DATABASE.md`: BH1 to BH7,
   DB0 to DB8) are not among this group's accounts; they are carried only through the rows the old accounts give
   them.
5. **Damaged formulas:** several of the Salmon thesis (the safe angles' own equations, the exponent of the
   imbalance law, eq. 8.45) and of the short course (the operation counts) are garbled in the plain copies; where
   one is carried the text says how the reading was fixed.
6. One head, of the same model as the readers of the accounts. Nothing here has been checked by a run.

## Tokens

An estimate, not counted from the transcript: about 4 M of the 9 M limit (fifteen messages, each re-reading a
window that grew from about 250 K to about 330 K). The platform's safety check stopped nothing.

DONE S7 carried=341 not_carried=34
