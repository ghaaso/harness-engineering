# U2 hand-back (table form U)

Read in full, each in one pass: `KR\SOURCES-INDEX-TREE.md` (1490 lines; Part 1 lines 15-162, Part 2 entry heads and "Read" lines, Part 3 lines 1383-1490) and `KR\LOST-INVENTORY-TREE.md` (183 lines). Part 2 entry bodies (the mechanism text) were not read beyond each entry's opening and its Read line, since only the state of each text was mapped. Also read: the owner's words, `KIT-FINAL-DESIGN-STATE.md` lines 7-21.

Output: `U-U2.part1.jsonl`, 116 rows (one file; written by a node script, not the Write tool, from the index's own tables).
- 81 folder rows from Part 1 (index line 22 says "89 folders"; Part 1 lists 81; the two numbers are not reconciled in the index)
- 9 rows for round-2 texts named in Part 1b or the inventory (DB-1 set, DB-6 note 07, DB-2 slides, field-text group, Rolls ch. 9, Wei, Litwin-Kumar, Altan-Bonnet, Kumaran, Warren-Salmon)
- 26 rows for texts named in the inventory that are not on disk (murray1926 folder is among the 81: it holds only a challenge page; counted not had)

States among rows with a text on disk: read in full 8 folders; read in part 10 folders + 7 round-2 rows; unread 58 (incl. two scans with no text); not said 7 (five immune/chromatin texts that Part 3 line 1391 leaves to SOURCES-INDEX-TREE-B.md, U3's file; the DB-6 note; the round-2 field-text group).

Limits: `v3_bears_on` is `not clear` on every row, because every "fetched for" names a session-tree item (DB-, BH-, GC- ...) and none names a kit decision. `account_entry` is `none` except olafsdottir-2018 (Part 1 line 104). Line 1 of SOURCES-INDEX-TREE.md carries a stray fragment ("whole (reader 4); account `FIELD-TREE-database.md`" repeated seven times) before the title; it names no text and was not turned into a row. Titles of frank2002-book, mayer2015-arxiv, mayer2019-pnas, mirny-dekker-2021, dekker-mirny-2024 come from the inventory, since Part 3 omits them.

DONE U2 rows=116
