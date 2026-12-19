# A9 hand-back (table form M)

**Read, whole, each in one call:** FIELD-TREE-database.md (141 lines), FIELD-TREE-barnes-hut.md (84), FIELD-TREE-chromatin.md (119), FIELD-TREE-immune.md (145); TRANSFER.md lines 1-1427; KIT-REDESIGN-HYPOTHESIS-2026-12-08.md lines 1-956; KIT-FINAL-DESIGN-STATE.md lines 7-17 ("His words") and the brief. One grep of the v3 record for field terms.

**Rows written** (all lines parse, 17 keys each, checked by node):
- M-A9.part1.jsonl: database, 49 rows (A9-001 to A9-049): DB-A to DB-G 36 rows, section 2 table 9 rows, NOT READ 4 rows.
- M-A9.part2.jsonl: barnes-hut, 26 rows (A9-050 to A9-075): BT-A to BT-G 14 rows, section 2 table 8 rows, NOT READ 4 rows.
- M-A9.part3.jsonl: chromatin, 30 rows (A9-076 to A9-105): CR-A to CR-G 12 rows, CH1 to CH14 14 rows, NOT READ 4 rows.
- M-A9.part4.jsonl: immune, 42 rows (A9-106 to A9-147): IR-A to IR-H 23 rows, IM1 to IM15 15 rows, NOT READ 4 rows.

Total 147.

**What was not done or is uncertain**
- Entries holding several mechanisms were split by my reading (for example DB-B into five rows, IR-H into four); another reader may split differently.
- Chromatin section 3 ("What changed against the round-2 file", lines 95-106) and immune section 3 first three bullets (lines 124-128) restate entries already rowed; no separate rows.
- Account entry references such as "G2 7", "G2 5", "G2 8" cite entry numbers, yet the Barnes-Hut header (lines 7-8) says G2 was read only in sections 3, 3.1-3.1.3 and 4.2, and line 82-83 lists sections 5 and 7 unread. I recorded this in `how_known` and `note` of A9-054, A9-062, A9-074 and did not resolve it.
- `how_known` in the section 2 table rows of chromatin and immune begins "round 2 figures ..." and in several immune rows "read here ..." rather than one of the four fixed starting phrases, because the account itself splits the knowledge in two kinds in those rows.
- v3 is "absent" for every row except BT-B, BH1, BH3, BH4, BT-A (D112 lines 310-321) and the dominance row (D117 lines 518-519, 528-529, marked as no trace). Likenesses without trace are in `note` as "resembles ...". I used a single grep plus my full read; I did not search the v3 record for synonyms beyond that.
- The transfer record's group 3 and group 5 member lists name IR-C, DB-F and DB-G without using their content in the group bodies; rows say "member list only".

DONE A9 rows=147
