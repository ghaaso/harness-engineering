# Step 1 of the kit's final-design round: the map (joined by J1, 10 December 2026)

A map, not a judgment. Built by scripts in `step1/join/` from the nineteen readers' row files. Machine-readable rows: `STEP1-MAP.jsonl` (1,009 rows, one per mechanism row of the accounts), `STEP1-V3-PLACES.jsonl`, `STEP1-TEXTS.jsonl`. The texts and the price: `STEP1-READING-LIST.md`, `STEP1-PRICE.md`.

## Normal form: the rules used

- `field`: from the account file the row came from (15 fields; the structure of code has one row, a NOT READ row).
- `has_law`, `has_condition`, `has_size`: false where the reader wrote `none stated`, `none`, `n/a` or `not given`; true otherwise.
- `how_known`: the first words of the reader's cell, brought to four classes. A9's 26 rows beginning "round 2 figures …" are counted `from another account or a summary`; its 2 rows beginning "read here for …" are counted `text read in part`; 5 rows of A2/A3 beginning "from another account: 'partly …'" are counted `from another account or a summary`.
- `transfer`: `absent` where the reader wrote absent; `pointer only` where the reader's transfer cell or note says the record names the entry by label, label range, member list, "kept as a motif name" or "kept as an arrow", with no statement of the mechanism; `content` otherwise. Each keeps the reader's line numbers.
- `v3`: the reader's decision ids and lines where v3 traces the mechanism to this field or source. Three rows that name a decision but whose reader says there is no trace are set to `resembles` (A2-033, A2-076, A9-114: A2-033 law cell "dropped: no trace"; A2-076 note "resembles D110, no trace"; A9-114, A9's hand-back: "marked as no trace"). An absent row whose note says "resembles <decision>" or "same ruling as <decision>" is `resembles <decision>`; else `absent`.
- `v3_law`, `v3_condition`, `v3_size`: the first word of the reader's cell (carried, changed, dropped, n/a; a cell reading `absent` is n/a). Where `v3` is absent or resembles, all three are `n/a`: "dropped" is a statement about what a carrying decision lost, and there is no carrying decision. 98 cells on such rows read "dropped" (A2 and A3 wrote "dropped" where the account states a law, condition or size and v3 has no trace; A7 wrote "n/a: v3 absent"); all are n/a here.

## (a) Per field

Mechanisms = rows that are not `NOT READ`. Transfer: in the transfer record with content / as a pointer only / absent. v3 traced = a decision of v3 traces it to this field or text; law, condition and size are counted over the traced rows: carried / changed / dropped (n/a not shown). Likeness = v3 states a like rule with no trace.

| field | mechanisms | transfer: content | pointer only | absent | v3 traced | law c/ch/d | condition c/ch/d | size c/ch/d | likeness, no trace | absent from v3 (no trace) | NOT READ rows |
|---|---|---|---|---|---|---|---|---|---|---|---|
| genetics | 111 | 69 | 3 | 39 | 14 | 13/1/0 | 4/7/2 | 3/3/2 | 25 | 97 | 11 |
| chemistry | 184 | 91 | 2 | 91 | 33 | 16/14/0 | 9/9/9 | 0/4/5 | 42 | 151 | 30 |
| published systems | 251 | 111 | 8 | 132 | 35 | 21/7/4 | 8/7/14 | 16/0/11 | 86 | 216 | 37 |
| laboratory scheduling | 50 | 31 | 1 | 18 | 0 | 0/0/0 | 0/0/0 | 0/0/0 | 33 | 50 | 2 |
| agent systems | 27 | 13 | 1 | 13 | 10 | 7/0/2 | 5/0/4 | 3/2/4 | 6 | 17 | 5 |
| structure of code | 0 | 0 | 0 | 0 | 0 | 0/0/0 | 0/0/0 | 0/0/0 | 0 | 0 | 1 |
| learning bank | 44 | 15 | 25 | 4 | 6 | 4/0/2 | 1/0/5 | 0/0/0 | 10 | 38 | 7 |
| tree: database | 44 | 13 | 3 | 28 | 0 | 0/0/0 | 0/0/0 | 0/0/0 | 10 | 44 | 5 |
| tree: Barnes-Hut | 22 | 14 | 0 | 8 | 5 | 3/2/0 | 3/2/0 | 0/1/1 | 7 | 17 | 4 |
| tree: chromatin | 26 | 11 | 4 | 11 | 0 | 0/0/0 | 0/0/0 | 0/0/0 | 1 | 26 | 4 |
| tree: immune | 38 | 15 | 6 | 17 | 0 | 0/0/0 | 0/0/0 | 0/0/0 | 10 | 38 | 4 |
| tree: dentate gyrus and CA3 | 14 | 4 | 5 | 5 | 0 | 0/0/0 | 0/0/0 | 0/0/0 | 0 | 14 | 4 |
| tree: grid cells | 19 | 6 | 3 | 10 | 0 | 0/0/0 | 0/0/0 | 0/0/0 | 0 | 19 | 9 |
| tree: hippocampus and cortex | 31 | 7 | 1 | 23 | 0 | 0/0/0 | 0/0/0 | 0/0/0 | 3 | 31 | 6 |
| tree: mushroom body | 15 | 4 | 3 | 8 | 0 | 0/0/0 | 0/0/0 | 0/0/0 | 0 | 15 | 4 |
| **all** | 876 | 404 | 65 | 407 | 103 | 64/24/8 | 30/25/34 | 22/10/23 | 233 | 773 | 133 |

"Absent from v3" counts likeness rows too (they carry no trace). The split of an account section into rows is each reader's (A9 and A10 say another reader may split differently; A10's round-2 table rows repeat sizes of its entries), so counts compare fields only roughly.

## (b) Per decision

Mechanism rows traced into each decision, by field, with the state of law / condition / size (carried, changed, dropped, n/a). Then how v3 knows what the decision rests on, from the V rows (`V-V1`): opened the text itself, rests on an account or the record, or not said (assumptions, the library, the bank).

### D110

Traced mechanism rows: 7. V rows: 2 (opened 1, mixed 0, account 0, not said 1).

| field | rows | law c/ch/d/na | condition c/ch/d/na | size c/ch/d/na | ids |
|---|---|---|---|---|---|
| genetics | 1 | 1/0/0/0 | 0/1/0/0 | 0/0/0/1 | A1-081 |
| chemistry | 3 | 3/0/0/0 | 1/0/1/1 | 0/1/0/2 | A2-080, A2-092, A2-093 |
| learning bank | 3 | 1/0/2/0 | 0/0/3/0 | 0/0/0/3 | A8-012, A8-013, A8-014 |

| V row | lines | what v3 rests on (field named) | opened |
|---|---|---|---|
| V1-001 | 212-250 (rule 228-235; why 236-243) | plant-wide control (chemical process control course) | yes: control course part 5, lines 353 to 368 (line 239) |
| V1-002 | 244-247 | none named | not said |

### D111

Traced mechanism rows: 9. V rows: 4 (opened 3, mixed 0, account 0, not said 1).

| field | rows | law c/ch/d/na | condition c/ch/d/na | size c/ch/d/na | ids |
|---|---|---|---|---|---|
| genetics | 1 | 1/0/0/0 | 0/0/0/1 | 0/0/0/1 | A1-113 |
| chemistry | 1 | 0/1/0/0 | 0/0/1/0 | 0/0/0/1 | A2-055 |
| published systems | 6 | 4/0/1/1 | 1/2/3/0 | 3/0/2/1 | A4-049, A4-054, A4-056, A4-062, A4-063, A4-065 |
| agent systems | 1 | 1/0/0/0 | 1/0/0/0 | 0/0/1/0 | A8-060 |

| V row | lines | what v3 rests on (field named) | opened |
|---|---|---|---|
| V1-003 | 251-290 (why 271-274) | massively parallel screening (billion-task virtual screen, VirtualFlo… | yes: the billion-task screen, lines 18, 41 (line 274) |
| V1-004 | 274-276 | genomics map-reduce (Halvade) | yes: map-reduce, line 52 (line 276) |
| V1-005 | 276-279 | build engine (Skyframe) | yes: the build engine, lines 47 to 51 (line 278) |
| V1-006 | 286-288 | none named | not said |

### D112

Traced mechanism rows: 7. V rows: 4 (opened 3, mixed 0, account 0, not said 1).

| field | rows | law c/ch/d/na | condition c/ch/d/na | size c/ch/d/na | ids |
|---|---|---|---|---|---|
| genetics | 1 | 1/0/0/0 | 0/1/0/0 | 0/0/0/1 | A1-003 |
| chemistry | 1 | 0/1/0/0 | 0/0/1/0 | 0/0/0/1 | A2-004 |
| tree: Barnes-Hut | 5 | 3/2/0/0 | 3/2/0/0 | 0/1/1/3 | A9-050, A9-052, A9-064, A9-066, A9-067 |

| V row | lines | what v3 rests on (field named) | opened |
|---|---|---|---|
| V1-007 | 292-328 (why 310-321) | N-body tree code (Barnes-Hut) | yes: the guide, lines 51 to 85 (line 312) |
| V1-008 | 312-314 | N-body tree code (a course note) | yes: a course note (line 314) |
| V1-009 | 319-321 | none named (platform pages) | yes for the platform page and the one run, as marked at lines 125-126; here: 'seen once' … |
| V1-010 | 325-326 | none named | not said |

### D113

Traced mechanism rows: 20; NOT READ rows pointing here: A8-072, A8-083. V rows: 7 (opened 5, mixed 1, account 0, not said 1).

| field | rows | law c/ch/d/na | condition c/ch/d/na | size c/ch/d/na | ids |
|---|---|---|---|---|---|
| published systems | 12 | 7/3/2/0 | 3/0/6/3 | 7/0/3/2 | A4-031, A4-032, A4-033, A4-034, A4-035, A4-036, A4-039, A4-042, A4-046, A4-063, A4-064, A4-066 |
| agent systems | 8 | 6/0/2/0 | 4/0/4/0 | 3/1/3/1 | A8-045, A8-046, A8-048, A8-050, A8-051, A8-066, A8-070, A8-071 |

| V row | lines | what v3 rests on (field named) | opened |
|---|---|---|---|
| V1-011 | 330-387 (choice 347-355) | genomics pipeline with merge points removed (balanced regions, Church… | yes: balanced regions, lines named (lines 356-362) |
| V1-012 | 362-363 | software engineering at scale (large-scale-change chapter) | yes: the large-scale-change chapter, line 200 (line 363) |
| V1-013 | 363-367 | multi-agent coding systems (ParallACT; a patch-interaction paper; STO… | yes: ParallACT lines 334, 2791; the 130-token paper line 161; STORM line 570 (lines 364-3… |
| V1-014 | 367-372 | structure of code (program slicing, reachability, impact analysis) | yes for the reachability paper, slicing survey and impact lecture at the lines named; [ac… |
| V1-015 | 382-385 | practitioner report on multi-agent building | yes: line 66 of that report (line 384) |
| V1-016 | 340-346 | multi-agent coding systems (ParallACT; STORM) | yes: ParallACT lines 334, 2790; STORM line 569 (lines 341-343) |
| V1-017 | 382-383 | none named | not said |

### D114

Traced mechanism rows: 3. V rows: 3 (opened 1, mixed 0, account 1, not said 1).

| field | rows | law c/ch/d/na | condition c/ch/d/na | size c/ch/d/na | ids |
|---|---|---|---|---|---|
| genetics | 3 | 3/0/0/0 | 1/2/0/0 | 1/0/0/2 | A1-001, A1-002, A1-003 |

| V row | lines | what v3 rests on (field named) | opened |
|---|---|---|---|
| V1-018 | 389-426 (choice 402-406; why 408-418) | DNA replication (dormant origins) | yes: the review, lines 22 to 23, 259 to 260; squeezed text 237 to 242 (lines 410-411) |
| V1-019 | 413-416 | structure of code | no; [account] (lines 413-416) |
| V1-020 | 422-424 | none named | not said |

### D115

Traced mechanism rows: 5; NOT READ rows pointing here: A1-014. V rows: 4 (opened 2, mixed 0, account 1, not said 1).

| field | rows | law c/ch/d/na | condition c/ch/d/na | size c/ch/d/na | ids |
|---|---|---|---|---|---|
| genetics | 5 | 5/0/0/0 | 1/4/0/0 | 1/0/2/2 | A1-003, A1-007, A1-008, A1-012, A1-081 |

| V row | lines | what v3 rests on (field named) | opened |
|---|---|---|---|
| V1-021 | 428-458 (choice 438-440; why 442-452) | DNA replication (dormant origins, spare starts) | yes: squeezed text 251 to 268, 298 to 304 (line 445) |
| V1-022 | 446-448 | DNA replication | yes: lines 316 to 319 ('read by nobody before'), 280 to 286 (lines 446-448) |
| V1-023 | 448-450 | parallel model-call systems | no; [account] (line 449) |
| V1-024 | 456 | none named | not said |

### D116

Traced mechanism rows: 16; NOT READ rows pointing here: A1-118, A2-041. V rows: 8 (opened 5, mixed 0, account 1, not said 2).

| field | rows | law c/ch/d/na | condition c/ch/d/na | size c/ch/d/na | ids |
|---|---|---|---|---|---|
| genetics | 5 | 4/1/0/0 | 2/1/2/0 | 0/3/0/2 | A1-092, A1-098, A1-103, A1-105, A1-106 |
| chemistry | 10 | 5/5/0/0 | 5/3/1/1 | 0/1/3/6 | A2-035, A2-036, A2-038, A2-039, A3-008, A3-009, A3-018, A3-020, A3-078, A3-080 |
| published systems | 1 | 1/0/0/0 | 0/0/1/0 | 1/0/0/0 | A4-006 |

| V row | lines | what v3 rests on (field named) | opened |
|---|---|---|---|
| V1-025 | 460-512 (choice 473-483; why 484-503) | biochemical proofreading (kinetic proofreading) | yes: the course text, lines 152 to 165; the proofreading paper, lines 261 to 267; squeeze… |
| V1-026 | 489-491 | process safety (layers of protection) | yes: lines 3494 to 3497 (line 490) |
| V1-027 | 490-492 | process safety (proof testing) | yes: lines 93 to 116 (line 491) |
| V1-028 | 492-494 | immune affinity selection (a model) | yes: squeezed text 431 to 440 (line 494) |
| V1-029 | 494-495 | multi-agent hypothesis system (AI co-scientist) | yes: the hypothesis system, lines 996 to 1001 (line 495) |
| V1-030 | 496-499 | structure of code | no; [account] (line 498) |
| V1-031 | 509-510 | none named | not said |
| V1-032 | 469-471 | none named (record-book entries; designers' bank) | not said (marked [library], [bank], lines 22-24) |

### D117

Traced mechanism rows: 5; NOT READ rows pointing here: A3-107. V rows: 4 (opened 3, mixed 0, account 0, not said 1).

| field | rows | law c/ch/d/na | condition c/ch/d/na | size c/ch/d/na | ids |
|---|---|---|---|---|---|
| genetics | 1 | 1/0/0/0 | 0/1/0/0 | 1/0/0/0 | A1-016 |
| published systems | 4 | 3/1/0/0 | 1/2/1/0 | 1/0/2/1 | A4-005, A5-040, A5-041, A5-043 |

| V row | lines | what v3 rests on (field named) | opened |
|---|---|---|---|
| V1-033 | 514-551 (choice 526-531; why 533-544) | distributed molecular simulation (Folding@home / Genome@home) | yes: lines 256 to 282, 300 to 304 (line 536) |
| V1-034 | 536-537 | multi-agent hypothesis system (AI co-scientist) | yes: lines 987 to 989 (line 537) |
| V1-035 | 537-539 | immune / cell biology (help-dependent divisions) | yes: lines 158 to 163 (line 538) |
| V1-036 | 544-545 | none named (designers' bank P61) | not said |

### D118

Traced mechanism rows: 5; NOT READ rows pointing here: A8-083. V rows: 4 (opened 2, mixed 0, account 1, not said 1).

| field | rows | law c/ch/d/na | condition c/ch/d/na | size c/ch/d/na | ids |
|---|---|---|---|---|---|
| published systems | 1 | 0/1/0/0 | 0/0/1/0 | 1/0/0/0 | A4-038 |
| agent systems | 4 | 2/0/1/1 | 3/0/0/1 | 1/1/1/1 | A8-050, A8-060, A8-067, A8-070 |

| V row | lines | what v3 rests on (field named) | opened |
|---|---|---|---|
| V1-037 | 553-591 (choice 566-571; why 573-584) | genomics pipeline (balanced regions) | yes: balanced regions lines 38, 49; the chapter lines 125 to 133, 272 (lines 574-577) |
| V1-038 | 577-580 | structure of code (merge conflicts) | no; [account] (lines 578-580) |
| V1-039 | 561-563 | multi-agent coding systems (ParallACT; CAID) | yes: ParallACT line 2790; CAID line 461 (lines 561-563) |
| V1-040 | 588-589 | none named | not said |

### D119

Traced mechanism rows: 4; NOT READ rows pointing here: A3-110. V rows: 3 (opened 1, mixed 1, account 0, not said 1).

| field | rows | law c/ch/d/na | condition c/ch/d/na | size c/ch/d/na | ids |
|---|---|---|---|---|---|
| chemistry | 1 | 0/1/0/0 | 0/0/1/0 | 0/0/0/1 | A2-055 |
| published systems | 3 | 3/0/0/0 | 1/0/2/0 | 2/0/1/0 | A4-048, A4-051, A4-064 |

| V row | lines | what v3 rests on (field named) | opened |
|---|---|---|---|
| V1-041 | 593-622 (choice 603-607; why 609-616) | chemical process (reactor, separator, recycle) | yes for map-reduce lines 54, 82 (line 613); no, [account] for the recycle mechanism (line… |
| V1-042 | 611-614 | genomics map-reduce (Halvade) | yes: map-reduce, lines 54, 82 (line 613) |
| V1-043 | 619-620 | none named | not said |

### D120

Traced mechanism rows: 14. V rows: 5 (opened 4, mixed 0, account 0, not said 1).

| field | rows | law c/ch/d/na | condition c/ch/d/na | size c/ch/d/na | ids |
|---|---|---|---|---|---|
| chemistry | 12 | 5/5/0/2 | 1/2/6/3 | 0/1/2/9 | A2-013, A2-014, A2-016, A2-074, A2-075, A2-078, A2-079, A2-080, A2-088, A2-090, A2-099, A3-001 |
| published systems | 2 | 0/1/0/1 | 1/0/0/1 | 1/0/0/1 | A6-051, A6-059 |

| V row | lines | what v3 rests on (field named) | opened |
|---|---|---|---|
| V1-044 | 624-659 (choice 637-642; why 643-652) | process control (hierarchy of simple loops; plant-wide control) | yes: lines 162 to 173, 377 to 380 (lines 644-646) |
| V1-045 | 646-648 | chemical engineering (numbering-up of parallel channels) | yes: lines 282 to 291 (line 647) |
| V1-046 | 647-650 | none named (designers' bank P28) | not said (marked [bank], line 22) |
| V1-047 | 633-636 | workflow system (distributed workflow engine) | yes: the workflow system, lines 685 to 687 (line 635) |
| V1-048 | 651-652 | none named (platform page) | read and not exercised (line 651) |

### D121

Traced mechanism rows: 8. V rows: 3 (opened 3, mixed 0, account 0, not said 0).

| field | rows | law c/ch/d/na | condition c/ch/d/na | size c/ch/d/na | ids |
|---|---|---|---|---|---|
| genetics | 1 | 1/0/0/0 | 0/0/0/1 | 0/0/0/1 | A1-113 |
| published systems | 7 | 5/1/0/1 | 1/3/1/2 | 1/0/2/4 | A4-009, A5-056, A5-057, A5-058, A5-060, A5-062, A5-066 |

| V row | lines | what v3 rests on (field named) | opened |
|---|---|---|---|
| V1-049 | 661-694 (choice 674-679; why 681-687) | molecular dynamics (Markov state models) | yes: lines 84, 104, 117 (line 684) |
| V1-050 | 684-685 | multi-agent system (shared structured model) | yes: lines 85 to 92 (line 685) |
| V1-051 | 670-672, 690-692 | none named (shipped design's own words) | yes for the shipped words (line 671, marked [opened]) |

### D122

Traced mechanism rows: 8. V rows: 2 (opened 2, mixed 0, account 0, not said 0).

| field | rows | law c/ch/d/na | condition c/ch/d/na | size c/ch/d/na | ids |
|---|---|---|---|---|---|
| chemistry | 8 | 4/3/0/1 | 2/4/1/1 | 0/1/0/7 | A2-001, A2-002, A2-003, A2-004, A2-007, A2-010, A3-068, A3-071 |

| V row | lines | what v3 rests on (field named) | opened |
|---|---|---|---|
| V1-052 | 696-726 (choice 706-708; why 710-720) | process integration (pinch analysis, problem table) | yes: lines 208 to 248, 273 to 283 (line 713) |
| V1-053 | 718-720, 723-724 | practitioner report on multi-agent building | yes: line 54 of that report (line 719-720) |

### D123

Traced mechanism rows: 1. V rows: 1 (opened 1, mixed 0, account 0, not said 0).

| field | rows | law c/ch/d/na | condition c/ch/d/na | size c/ch/d/na | ids |
|---|---|---|---|---|---|
| chemistry | 1 | 0/1/0/0 | 0/1/0/0 | 0/0/0/1 | A2-010 |

| V row | lines | what v3 rests on (field named) | opened |
|---|---|---|---|
| V1-054 | 728-746 | none named (limit's price; shipped design's order) | yes for the shipped design's rule, marked [opened] (line 741) |

### D124

Traced mechanism rows: 2. V rows: 2 (opened 2, mixed 0, account 0, not said 0).

| field | rows | law c/ch/d/na | condition c/ch/d/na | size c/ch/d/na | ids |
|---|---|---|---|---|---|
| published systems | 2 | 1/0/1/0 | 2/0/0/0 | 1/0/1/0 | A4-051, A5-019 |

| V row | lines | what v3 rests on (field named) | opened |
|---|---|---|---|
| V1-055 | 748-772 | genomics map-reduce (Halvade); fields' own limits | yes: map-reduce, line 82 (line 755) |
| V1-056 | 761-764 | practitioner report on multi-agent building | yes: line 82 of that report (line 762) |

## (c) Item D of the state file, piece by piece

Each piece named in item D (state file lines 56 to 69), with the mechanism rows that state it (picked by the joiner from the map; ids open the rows), where the transfer record carries it, and v3.

| part | piece | mechanism rows: transfer / v3 | transfer statements (T rows): lines, v3 |
|---|---|---|---|
| group 9 | a fixed store that is allocated: the database's working set and its recency rule | A9-031: content 1200 (4.4 'DB-G ... -> 9 (b… / absent; A9-023: content 1199-1200 (4.4 'DB-E ... ->… / absent; A9-025: absent / absent; A9-027: content 1200; 913-914 (4.4 'DB-F ->… / absent; A9-030: content 913-914 / absent | T3-054 (1195-1201): absent |
| group 9 | a fixed store that is allocated: the immune repertoire | A9-120: content 546-549; 910-913; 1210 (gro… / resembles D117; A9-122: content 910-913; 920 (9 (b): 'kept … / absent; A9-124: pointer 1210 (4.4 member list… / resembles D120; A9-125: content 585-587; 546-549 (group 4: … / resembles D121; A9-128: content 920 (9 (b): 'A near-copy of… / absent | T2-030 (958-962): D112 lines 305-318 in part; T1-031 (580-582): absent |
| group 9 | replay (as a fixed amount) | A10-047: pointer 949-956 (group 9 (f),… / absent; A10-048: absent / absent; A10-049: content 949-950 (group 9 (f)) / absent; A10-050: content 949-950, 956 (group 9 (f)) / absent; A10-051: content 910-921 (group 9 (b), the q… / resembles D112 | T2-029 (953-956): absent |
| group 9 | tags that keep likeness: the fly's circuit | A10-084: content 923-932 (group 9 (c)); 1208… / absent; A10-085: pointer 923-932 (label range … / absent; A10-086: pointer 923-932 (label range … / absent; A10-087: pointer 923-932 (label range … / absent; A10-094: content 923-932 (group 9 (c)) / absent | T2-026 (928-932): absent |
| group 9 | tags that keep likeness: dentate gyrus and CA3 | A10-001: pointer 923-932 (group 9 (c),… / absent; A10-002: content 1204-1207 (4.4 Dentate gyru… / absent; A10-003: pointer 923-932 (label only, … / absent; A10-004: pointer 923-932 (label only, … / absent; A10-005: content 1204-1207 (4.4 Dentate gyru… / absent; A10-006: pointer 923-932 (label only, … / absent | T2-026 (928-932): absent; T3-056 (1204-1207): absent |
| group 9 | a read-out of novelty | A10-088: content 923-932 (group 9 (c)); 1208 / absent; A10-096: content 923-932 (group 9 (c)) / absent | T2-026 (928-932): absent |
| group 9 | the fold (chromatin) | A9-076: pointer 1209 (4.4 'Chromatin … / absent; A9-077: content 936-937 (9 (d): 'a motor th… / absent; A9-078: content 935-936 (9 (d): 'a border s… / absent; A9-079: content 936-937 (9 (d): 'a motor th… / resembles D114; A9-080: content 937 (9 (d): 'is needed for … / absent; A9-082: pointer 1209 / absent; A9-083: content 1209 ('One mechanism has tw… / absent; A9-084: content 934-935 (9 (d): 'What is ne… / absent | T2-027 (938-940): absent |
| group 9 | a few modules that address a large range (grid cells) | A10-019: content 942-947 (group 9 (e) A few … / absent; A10-020: content 942-947 (group 9 (e)); 1202 / absent; A10-023: content 942-947 (group 9 (e)); 1202 / absent; A10-029: content 942-947 (same range quantit… / absent; A10-032: content 942-947 (same quantities un… / absent | T2-028 (945-947): absent; T2-025 (918-922): D112 lines 306-307 only |
| group 9 | replay and the two learners (hippocampus and cortex) | A10-053: absent / absent; A10-054: absent / absent; A10-060: absent / absent; A10-061: absent / absent | T3-055 (1202-1203): absent |
| laboratory scheduling | waiting by events and never by polling | A7-011: content lines 1229 (section 4.5 "A2… / resembles D120; A7-013: content lines 1230-1233 (section 4.… / resembles D120; A7-028: content lines 1243-1244 (section 4.… / absent | T3-064 (1230-1233): absent |
| laboratory scheduling | a place not started in a slice of the window too short for it | A7-047: content lines 1253-1255 (section 4.… / resembles D120 | T3-069 (1253-1255): absent |
| laboratory scheduling | lost work queued again after missed heartbeats | A7-014: content lines 1230-1233 (section 4.… / absent | T3-064 (1230-1233): absent |
| laboratory scheduling | a crash limit | A7-005: content lines 1226-1228 (section 4.… / resembles D115; A7-010: absent / resembles D115; A7-048: content line 1254 (section 4.5 "A3"… / resembles D116 | none found |
| laboratory scheduling | a manager kept hungry | A7-005: content lines 1226-1228 (section 4.… / resembles D115 | T3-062 (1224-1228): absent; T1-040 (657-660, 627-629): D120 lines 630-631, 640-641 |
| laboratory scheduling | schedulers nested in schedulers | A7-043: content lines 1249-1252 (section 4.… / resembles D120; A7-018: content lines 1234-1235 (section 4.… / resembles D114; A7-019: content lines 1235-1236 (section 4.… / resembles D120 | T3-068 (1249-1252): absent; T1-036 (645-649, 639-642): D120 lines 628-635, 637-641 |
| learning bank | the hedging point (a stock of ready work held ahead of free slots) | A8-011: pointer 1265-1266 (section 4.… / absent; A8-007: pointer 1263-1264 ('a hard li… / absent; A8-008: pointer 1264 ('room goes wher… / absent | T3-072 (1263-1268): D110 lines 222-225, 241 |
| learning bank | variety against scale | A8-023: content 1273-1275 ('variety set aga… / resembles D117 | T3-075 (1273-1275): absent |
| learning bank | the bulkhead | A8-042: pointer 1279-1281 ('Bulkheads… / absent | T3-077 (1279-1282): absent |
| learning bank | use, queue and errors read for every resource (the USE method) | A8-044: content 1279-1282 ('USE method (for… / absent | T3-077 (1279-1282): absent |

Group 9 as a whole in the T rows (the record's section 3, lines 895 to 962 as T2 rows it):

| T row | lines | label | statement | v3 |
|---|---|---|---|---|
| T2-024 | 889-908 | Group 9(a): tree of summaries… | A tree over the code with a summary at every node made by a program; a rule opens a node to full text when th… | D112 lines 292-328; D114 lines 402-406 |
| T2-025 | 918-922 | Group 9(b): a fixed store, al… | Which prefixes are kept loaded and which entries a record keeps is the spending of a fixed budget; rare areas… | D112 lines 306-307 only |
| T2-026 | 928-932 | Group 9(c): tags that keep li… | A tag per place and per earlier job, made by a program, to find like cases and to say whether a join is of a … | absent |
| T2-027 | 938-940 | Group 9(d): the fold | A box's border is odds, not a wall. The ratio of reads inside to reads across is to be measured (v2's registe… | absent |
| T2-028 | 945-947 | Group 9(e): a few modules tha… | v2's four guards on every commit are a code of four independent parts; the field's law sizes the number of pa… | absent |
| T2-029 | 953-956 | Group 9(f): replay and the tw… | What a codebase's memory turns into a rule applied by a program (a habit) and what stays planned is set by me… | absent |
| T2-030 | 958-962 | Group 9, what it would change… | Strengthens part 1 (a tree of summaries and a likeness index), part 3 (an opening rule, an allocation with a … | D112 lines 305-318 in part |
| T3-014 | 1031-1038 | 4.1 B4 -> group 4, group 9 (b) | Many copies read at random: with any k of n pieces enough, all are recovered in an expected H(n) - H(n - k) r… | absent |

### The eleven places where two mechanisms compete (TC, the record's section 5)

| TC row | lines | place | mechanism a | mechanism b | the record's ruling | v3 |
|---|---|---|---|---|---|---|
| T3-C01 | 1292 | 5 row 1: which passing attempt is kept | the first to pass (v2 part 7; the field's own name is dominance: the … | the best of those present at a deadline, chosen by a scarce second ju… | left open; decided by faults per landed place for first-passing again… | D117 lines 528-529 and D115 lines 435-436: among variant passers a fixed rule chooses (fewest lines changed),… |
| T3-C02 | 1293 | 5 row 2: how much is prepared ahead | every place and area three to five times over (B1; v2 D93) | a share by the square root of the need, nothing for the rare (IR-F; g… | left open; record says the first holds for what a program prepares an… | D112 lines 301-304, 306-307 and D114 lines 402-406, 412-414: licences in excess for what programs prepare, no… |
| T3-C03 | 1294 | 5 row 3: work found while working | added at once by the dispatcher (v2 section 6; C12 detours; A13, A7) | held for the next round, the set of places closed while a round runs … | left open; decided by the share of places found during a round times … | D113 lines 337-338, 349-351 and sentence 10 lines 163-166: the template cannot change while a round runs; a n… |
| T3-C04 | 1295 | 5 row 4: a place that fails its check | back to its worker for a computed number of passes (v2 rule 9; recycl… | one or two tries, then discard and make again (B10; K8) | left open; decided by whether faults found later rise with the number… | D116 lines 481-482, 597-601 (D119): discard whole, made again once with the failing output in its tail, a sec… |
| T3-C05 | 1296 | 5 row 5: starting on what is not yet checked | the next round started before this one ends (E15; v2 D95) | do not outrun the first look (B11; E15's 'pushed faster ... makes err… | left open; early start only where the look returns before the next wr… | D113 lines 337-338, 153-154 (sentence 5) and D118 lines 563-564: all places of a generation written at once o… |
| T3-C06 | 1297 | 5 row 6: how passed places are joined | in batches, a failed batch split (v2 part 8; pooled testing) | a tree of pairwise joins, each level at once (F3); a third: in any or… | left open; decided by the share of faults belonging to two places and… | D118 lines 558-559, 566-569: any order, the whole check once, a failure traced by splitting; where each place… |
| T3-C07 | 1298 | 5 row 7: what one request carries | one place (v2 rule 7; selection and discard per place) | a collection of independent places of one area (C3; group 1 point 4) | left open; decided by how a prefix read weighs against a place's outp… | D111 lines 266-269: one place per request with its exact text last. Settled for the first; a collection per r… |
| T3-C08 | 1299 | 5 row 8: the first move under overload | more capacity at the loaded stage (v2 part 9) | stop starting (B9) | left open; on a machine at its limit only stopping acts at once, wher… | D115 lines 438-440 and D110 lines 232-233: when a limit is active no new area is opened, second starts still … |
| T3-C09 | 1300 | 5 row 9: the dispatcher's sizes | recomputed from rates measured on the job (v2 section 6) | a few variables held at constant set points (K11) | left open; field's rule is constants where the loss is acceptable, to… | D120 lines 631-640, 651-652: 'a few values held constant', a set point computed as the line less the reading'… |
| T3-C10 | 1301 | 5 row 10: a look by a model | never a gate (v2 part 10) | a layer, if made independent and proof-tested (K13) | left open; decided by its measured miss share on planted faults of a … | D116 lines 476-480, 497-498 and section 12 lines 893-894: a model look counted only with a measured miss shar… |
| T3-C11 | 1302 | 5 row 11: who draws the borders | a planner names all boxes and borders (v2 D94) | a program cuts by rule and gathers what spans into one piece (C1) | left open; decided by the share of changes that span borders and whet… | D113 lines 336-339, 344-346: a program cuts by a fixed rule, one head writes the spanning piece; planners kep… |

Every one of the 11 places has a v3 decision line that the reader T3 sets against it (11 of 11; `not settled in v3`: 0). In 1 of them (T3-C07) the reader's cell says a part of the competition is not named or not settled in v3; read the cell.

### The record's measurements and quantities (TM) against v3's section 11 (VM)

| TM row | lines | what | order | in v3 section 11 | elsewhere in v3 |
|---|---|---|---|---|---|
| T3-M01 | 203 | Q1 sessions and helpers at once: 20 helpers per session by default, settable; 16 workflow… | section 2.1, row 1 of 14 | 865 (item 4: how many one-request workers start a… | 127 (16 workflow agents, 1 to 256, warning above … |
| T3-M02 | 204 | Q2 the plan's token meter (five-hour window and week): five-hour meter rose 27 points for… | section 2.1, row 2 of 14 | 863-864 (item 3: the five-hour meter, one known w… | 124 (weekly meter weights, 132 timed readings); 6… |
| T3-M03 | 205 | Q3 how each kind of token weighs on the meter (fresh input, cache write, cache read, outp… | section 2.1, row 3 of 14; sec… | 863-864 (item 3: what output weighs against input… | 124 (measured once: Fable 1.48, Opus 0.43, Sonnet… |
| T3-M04 | 206 | Q4 the cache: by exact prefix; lapses after 5 minutes without a hit for helpers, forks an… | section 2.1, row 4 of 14 | 860-862 (item 1: whether workers read a shared li… | 126 (five minutes; 296 helper cache lapses cost 4… |
| T3-M05 | 207 | Q5 whether a request can read a cached prefix that another request wrote: assumed yes | section 2.1, row 5 of 14; sec… | 860-862 (item 1) | 125 (yes for a fork and workflow agents, platform… |
| T3-M06 | 208 | Q6 tokens spent per token taken into the window: about 13 on Fable, 32 to 39 on Opus for … | section 2.1, row 6 of 14; sec… | 869-870 (item 6: the charge per landed place of o… | 112 (97 % re-read; 13 and 32 to 39); 279-280 |
| T3-M07 | 209 | Q7 requests per landed place; tokens per landed place by kind: not known | section 2.1, row 7 of 14; sec… | 869-870 (item 6) | 835-840 (count per landed place as an illustratio… |
| T3-M08 | 210 | Q8 the share of first attempts at a place that pass its checks (q), per model and kind; t… | section 2.1, row 8 of 14; sec… | 869-870 (item 6: the pass share per kind and mode… | 130 (q and e0 not known); 926-927 (weakest point … |
| T3-M09 | 211 | Q9 how alike two attempts fail (their dependence): not known | section 2.1, row 9 of 14; sec… | 872 (item 8: the joint table of several attempts) | 131; 543-544 (gains capped by likeness, bank P61)… |
| T3-M10 | 212 | Q10 what each check misses, by kind of fault (m), and what two checks miss together: not … | section 2.1, row 10 of 14; se… | 872 (item 8: miss shares by planted faults, per l… | 131; 501-503; 479-481 (planted at two to five tim… |
| T3-M11 | 213 | Q11 the machine: Ryzen 9 7900X, 31 GB, one RTX 5070; four heavy runs at once ran at 3.67 … | section 2.1, row 11 of 14 | absent | 129 (four heavy runs at once ran at 3.67 of a per… |
| T3-M12 | 214 | Q12 the share of a job's work on its longest chain of dependent decisions (s): 'nobody ha… | section 2.1, row 12 of 14; se… | 873 (item 9: the template on real jobs: generatio… | 133 (s and the depth not known); 114; 373-377 |
| T3-M13 | 215 | Q13 the shortest time in which one correct place can be made (writing speed times length,… | section 2.1, row 13 of 14; se… | 869-870 (item 6: request times and their spread) | 132 (time of one request for one place; its sprea… |
| T3-M14 | 216 | Q14 whether work can be sent as single requests with no session around them, at what rate… | section 2.1, row 14 of 14; se… | 860-862 (item 1 names 'a run started by a program… | 125, 127 (platform pages on forks, workflow agent… |
| T3-M15 | 220-223 | R1 what a worker costs: a worker of n requests with windows w1 to wn spends about w1 + ..… | section 2.2, relation 1 | absent | 279-280 (the same arithmetic, marked [mine]); 835… |
| T3-M16 | 224-229 | R2 throughput follows tokens per job: work per window is the window's tokens over the tok… | section 2.2, relation 2 | absent | 115 (throughput across jobs follows the window ov… |
| T3-M17 | 230-238 | R3 the platform's width is a rate of tokens: at most 1.8 points of the five-hour meter pe… | section 2.2, relation 3 | absent | 524 (width here is tokens, not slots); 637-640 |
| T3-M18 | 1312-1314 | Platform fact 1: how each kind of token weighs on the plan's meter (Q3): four small runs,… | section 6, platform fact 1 of… | 863-864 (item 3, third in v3's order) | 124 (v3 holds a one-week fit already) |
| T3-M19 | 1315-1317 | Platform fact 2: whether a request reads a prefix another request wrote, and when the ent… | section 6, platform fact 2 of… | 860-862 (item 1, first in v3's order) | 125-126; 320-321 |
| T3-M20 | 1317-1319 | Platform fact 3: whether work can be sent as single requests with no session around them,… | section 6, platform fact 3 of… | 860-862 (item 1, in part: 'a run started by a pro… | 125, 127 |
| T3-M21 | 1320-1321 | Platform fact 4: how many one-request workers the platform starts at once from an outside… | section 6, platform fact 4 of… | 865 (item 4) | 127 |
| T3-M22 | 1322-1323 | Platform fact 5: the shortest time for one correct place (Q13); timed single requests on … | section 6, platform fact 5 of… | 869-870 (item 6: request times and their spread) | 132; 438-439 (lap a multiple of the measured time) |
| T3-M23 | 1324 | Platform fact 6: how late the meter's reading is and whether a program can read it; sizes… | section 6, platform fact 6 of… | 866 (item 5: whether a program can read the meter… | 242; 638-640, 656 |
| T3-M24 | 1327-1328 | Measurement 7: requests and tokens per landed place, by kind of token, for a worker of ma… | section 6, measurement 7 of 1… | 869-870 (item 6) | 835-840 |
| T3-M25 | 1329-1330 | Measurement 8: the pass share of first attempts per kind of place and per model, and faul… | section 6, measurement 8 of 15 | 869-870 (item 6, pass share); 874 (item 10, fault… | 130; 926-927 |
| T3-M26 | 1331 | Measurement 9: how alike attempts fail: M attempts at one place, the joint table (Q9); gr… | section 6, measurement 9 of 15 | 872 (item 8: the joint table of several attempts) | 131; 550-551; 933 |
| T3-M27 | 1332 | Measurement 10: what each check misses, by planted faults of each kind (Q10); group 3 | section 6, measurement 10 of … | 872 (item 8: miss shares by planted faults, per l… | 479-481; 511-512 |
| T3-M28 | 1333 | Measurement 11: faults per decision against the number of decisions asked in one request … | section 6, measurement 11 of … | absent | 604-607 (D119: measure per kind and model how the… |
| T3-M29 | 1334 | Measurement 12: the spread of times per kind of place; group 2's reserve | section 6, measurement 12 of … | 869-870 (item 6: request times and their spread) | 132; 451-452; 457-458 |
| T3-M30 | 1335 | Measurement 13: short workers through the record against one long worker, at several leng… | section 6, measurement 13 of … | absent as a measurement of several lengths; item … | 675-677 (D121 test: the same work by one-request … |
| T3-M31 | 1336 | Measurement 14: reads inside a border against reads across it; reads of what was not give… | section 6, measurement 14 of … | 871 (item 7: needs per place after the scan and a… | 417-418 (scan's miss share); 376-377 |
| T3-M32 | 1337-1338 | Measurement 15: the share of a job's elapsed time in steps every piece passes one at a ti… | section 6, measurement 15 of … | 873 (item 9: s); the share of changes that span b… | 376-377 (missing: s); 386-387 and 587-588 (share … |

Of 32 TM rows: kept in v3's section 11 26; not in section 11 but named elsewhere in v3 6; in neither 0.

v3's section 11 itself (VM rows):

| VM row | lines | what | order | decisions |
|---|---|---|---|---|
| VM1-01 | 860-862 | Platform fact: whether workers of one kind read a shared list from the cache at their first request… | platform facts, 1 | D112 (stated at lines 876-877: after 1 … |
| VM1-02 | 862 | Platform fact: the fixed load per request of the leanest worker (no tools). | platform facts, 2 | D112 (lines 876-877); D111 (missing ite… |
| VM1-03 | 863-865 | Platform fact: what output weighs against input on the meter, and the five-hour meter: one known wo… | platform facts, 3 | D122 (missing item, line 720); D110 (ai… |
| VM1-04 | 865 | Platform fact: how many one-request workers start at once, and what refuses them. | platform facts, 4 | D120 (platform facts, lines 651-652; re… |
| VM1-05 | 866 | Platform fact: whether a program can read the meter, and how late the reading is. | platform facts, 5 | D120 and D110 (missing item, lines 242-… |
| VM1-06 | 869-871 | Real places, on copies: the unit, the pass share and the charge per landed place of one request aga… | real places and job… | D111 (end condition line 878); D115 (re… |
| VM1-07 | 871-872 | Needs per place after the scan and after one widening; the share that names the template. | real places and job… | D113, D114 (lines 377, 418, 386; end co… |
| VM1-08 | 872-873 | Miss shares by planted faults, per look; the joint table of several attempts. | real places and job… | D116, D117 (lines 501-503, 543-544, 550) |
| VM1-09 | 873-874 | The template on real jobs: generations to settle; s. | real places and job… | D113 (missing item, line 376-377) |
| VM1-10 | 874-875 | Paired whole jobs against the vendor's session, each at least twice, also on codebases that are not… | real places and job… | D110 (quality target, lines 229-230); w… |
| VM1-11 | 876-877 | End condition: after 1 and 2, no shared read, or a load that cannot be made small: D112 falls and t… | end conditions, aft… | D112 |
| VM1-12 | 877-878 | End condition: after 6, the unit does not pay: the worker becomes the shipped design's short sessio… | end conditions, aft… | D111 |
| VM1-13 | 878-879 | End condition: after 7 and 9, most places send the template back or generations do not settle withi… | end conditions, aft… | D113 (also D114 for item 7) |
| VM1-14 | 879-880 | End condition: after 8, model looks miss nearly everything programs do not test: only codebases wit… | end conditions, aft… | D116 |
| VM1-15 | 880-881 | End condition: after 9, s above a half on most jobs: at most twice as fast, which does not pay for … | end conditions, aft… | D113 (s defined at lines 373-376) |
| VM1-16 | 881 | End condition: after 10, more faults after the hand-back than the vendor's session. | end conditions, aft… | D110 (quality target), whole design |

## (d) Item C: opened or resting on an account

Transfer statements (T rows, 167) counted by `opened` per field named in the `fields` cell of the row (a row naming several fields counts in each; "mixed" = the row says part opened, part account). Then v3's rests-on (V rows, 56) the same way, by the field v3 names in the `field` cell.

| field | opened | mixed | account | not said |
|---|---|---|---|---|
| genetics | 21 | 6 | 18 | 13 |
| chemistry | 12 | 3 | 23 | 12 |
| published systems | 22 | 4 | 16 | 16 |
| laboratory scheduling | 4 | 2 | 13 | 1 |
| agent systems | 2 | 0 | 4 | 1 |
| structure of code | 1 | 0 | 2 | 0 |
| learning bank | 2 | 1 | 6 | 1 |
| tree: database | 5 | 1 | 2 | 1 |
| tree: Barnes-Hut | 1 | 0 | 1 | 0 |
| tree: chromatin | 0 | 0 | 2 | 0 |
| tree: immune | 2 | 1 | 4 | 0 |
| tree: dentate gyrus and CA3 | 1 | 0 | 1 | 0 |
| tree: grid cells | 1 | 0 | 2 | 0 |
| tree: hippocampus and cortex | 1 | 0 | 2 | 0 |
| tree: mushroom body | 2 | 0 | 1 | 0 |
| no field (the kit's side, v2 parts, method) | 1 | 0 | 0 | 13 |
| **all T rows, each once** | 47 | 9 | 74 | 37 |

| v3: field named | opened | mixed | account | not said |
|---|---|---|---|---|
| agent systems | 9 | 0 | 0 | 0 |
| chemistry | 6 | 1 | 0 | 0 |
| genetics + chemistry | 1 | 0 | 0 | 0 |
| genetics | 3 | 0 | 0 | 0 |
| learning bank | 0 | 0 | 0 | 3 |
| none named | 4 | 0 | 0 | 9 |
| other | 1 | 0 | 1 | 0 |
| published systems | 8 | 0 | 0 | 0 |
| structure of code | 2 | 1 | 3 | 0 |
| tree: Barnes-Hut | 2 | 0 | 0 | 0 |
| tree: immune | 2 | 0 | 0 | 0 |
| **all V rows** | 38 | 2 | 4 | 12 |

"Not said" in V is mostly a decision's own assumption line, the library or the designers' bank (V1 marks them). The field of a T or V row is assigned by keywords in its `fields`/`field` and `rests_on` cells; a few rows name a field only by an entry code and may be missed.

## (e) The places v3 quotes or cites

`STEP1-V3-PLACES.jsonl`: 54 rows, one per text place named in a V row that v3 marks opened (a V row naming three texts gives three rows). Each carries the decision, the text, the place, v3's own lines, and v3's law, condition and size at that decision as V1 copied them. 16 V rows are not places (assumptions, the library, the bank, accounts); the accounts v3 rests on at those rows are in (b). Where v3 does not name the text a line belongs to (V1-008, V1-015, V1-029, V1-035, V1-050, V1-053, V1-056), the row says so in `text`.

## (f) What the readers could not do, and the disagreements they flagged

- No M or T reader opened a fetched text (the brief limits them to the account, the transfer record and v3). Every `source`, page and line in M rows is the account's own; A6 notes the account's line numbers for `text.txt` files were not checked.
- A1: account B6 lines 364-366 hold passages "read, not recorded": no row. The "On disk and not read" table (lines 261-271) is one row (A1-118), because lines 754-760 say five of its entries were read later.
- A2: the "added" entries of K1, K2, K5, K7 lie outside lines 1-534; statements resting on them appear in `transfer_note` only (A3 rows them). Two K11 source ranges are given without a file.
- A3: the sizes-owed table (lines 1077-1100) is nine NOT READ rows; its closing paragraph is not rowed; "what it cannot do" items are folded into other rows.
- A4: could not tell from its part which entries C4 to C12 rest on the seven texts sought and not had.
- A6, A7, A4: rows were generated by scripts holding hand-typed content (a difference in method from the brief's Write tool). U1, U2, U4 did the same.
- A7: `LOST-INVENTORY-KIT.md` section A and `FETCH-KIT-STATE.md`, named by the account as holding owed items, were not in its part.
- A8: `FIELD-KIT-codestruct.md` holds no mechanism: one NOT READ row. The account and the transfer record differ on which sections of Crilly and Cardoso were read (account lines 162-163: whole to the references; transfer lines 81-84: sections 1, 2.7, 2.8 not read): A8-076.
- A9: entries holding several mechanisms were split by its reading. The Barnes-Hut account cites G2 entries 5, 7, 8 while its header (lines 7-8) says G2 was read only in sections 3, 3.1-3.1.3, 4.2 and lines 82-83 list sections 5 and 7 unread: not resolved (A9-054, A9-062, A9-074). Its v3 search was one grep plus the full read.
- A10: `SOURCES-INDEX-TREE.md` was not in its part, so how_known for the dentate and mushroom-body rows is `not said` for the extent of reading of OM, KH, SH, DS, CT.
- T1, T2: the field-law bullets of each group are folded into the law, condition and size of the kit-side rows, not rows of their own. T2-025: v3 cells hold "absent" where n/a was meant.
- T3: sections 1.2 to 1.4 (method) are not rows; v3 line citations "may be off by a line"; the record predates v3, so TN `bears_on` is `not said`.
- V1: one sentence of v3 (a direction to a fresh reader, lines 949-950) is named by its lines, not copied. Where v3 does not name the text a line belongs to, the V row says so.
- U1: `SOURCES-INDEX.md` and `SOURCES-INDEX-GENETICS-B.md` differ on six genetics texts (14.5, 8.1, qbio-0611046, the two MDPI reviews, 2111.01189); `SOURCES-INDEX.md` has "not read" rows replaced by 8 December rows for fireworks-2015, gatk-2010, gatk-spark-2018, parabricks-bmc-2023, adshcspark-2019. Chemistry rows carry no per-text link (links are in `_found-A..D.md`, not in its part). Two sizes for published-systems texts (index bytes against manifest bytes). The four "sought and not got" tables are four group rows, not one row per item.
- U2: index line 22 says "89 folders"; Part 1 lists 81: not reconciled in the index. Line 1 of `SOURCES-INDEX-TREE.md` carries a stray repeated fragment. Five titles come from the inventory because Part 3 omits them. The round-2 database set: index line 156 says passages or none, the inventory says whole by the first refuter (X-192).
- U3: its files say nothing about reading state for 75 texts (all covered by U2 rows; merged here). Index B and the manifest differ on the year of mirny-dekker-2021 (2021 against 2022).
- U4: `KIT-V3-BUILD-STATE.md` has no list under "structure of code"; the 24 texts were taken from the hand-over files it points to. `SOURCES-INDEX-KIT.md` line 22 says the Work Queue factory page was not read, line 32 says read whole; B2 and B5 are listed both as read and as still to be read; the inventory's "state now" says "read" for A10 to A12, A16 to A22, B6 to B9, B14, B15 that the index lists as still to be read; `TRANSFER.md` line 1401 (8 December) says nothing of C8 to C10 was read, the hand-over (10 December) says C8 and C9b were read at stated lines; the figure texts of C11 are assigned to different courses (index line 63, inventory line 87); the GPTSwarm PDF is 634,960 bytes by the index and 626,688 by stat. Line ranges for t3-skyframe, t4-impact, t4-swegoogle are given as "around".
- D1: `pdfinfo` is not installed, so no page counts; sizes are characters. `tree/vessels/murray1926-I/orig.pdf` (1,817 bytes) gave no text: a challenge page, not a text (INDEX-CHECK line 77).

Cases where two files give different reading states for one text, as settled in `STEP1-TEXTS.jsonl` (the rule: the reader's own settlement where one reader saw both files, which in every case here is the later file; between U2 and U3 the file that states a value, since U3's files are silent on 75 of the 81 shared texts and no shared text has two different stated values):

- courtot2018-dormant-origins: U1-001 state_from: SOURCES-INDEX.md line 46 (lines 1 to 300); SOURCES-INDEX-GENETICS-B.md line 18 (lines 300 to 601 not read); taken: U1-001 (as the reader settled it: read in part: lines 1 to 300 of 601 (references fr)
- libretexts-14-5-steady-state: U1-010 state_from: SOURCES-INDEX-GENETICS-B.md line 13 (all content, lines 112 to 315); SOURCES-INDEX.md line 53 says "not read"; INDEX-CHECK-2026-12-08.md lines 69 to 71 take the B file as the later word; taken: U1-010 (as the reader settled it: read in full)
- libretexts-dalton-young-8-01-checkpoints: U1-011 state_from: SOURCES-INDEX-GENETICS-B.md line 12 (all content, lines 109 to 266; lines 239 to 266 read, not recorded); SOURCES-INDEX.md line 54 says "not read"; taken: U1-011 (as the reader settled it: read in full)
- arxiv-qbio-0611046-gc-selection: U1-012 state_from: SOURCES-INDEX-GENETICS-B.md line 16 (lines 1 to 745); SOURCES-INDEX.md line 55 says "not read"; taken: U1-012 (as the reader settled it: read in full)
- mdpi-2025-catalyzing-protein-folding: U1-013 state_from: SOURCES-INDEX-GENETICS-B.md line 14 (lines 1 to 458); SOURCES-INDEX.md line 56 says "not read"; taken: U1-013 (as the reader settled it: read in full)
- mdpi-2024-heat-shock-response: U1-014 state_from: SOURCES-INDEX-GENETICS-B.md line 15 (lines 1 to 1031; many lines between 115 and 840 double-printed and part-legible); SOURCES-INDEX.md line 56 says "not read"; taken: U1-014 (as the reader settled it: read in full)
- arxiv-2111.01189-proofreading-energy-error: U1-015 state_from: SOURCES-INDEX-GENETICS-B.md line 17 (lines 1 to 658; two-column text interleaved); SOURCES-INDEX.md line 57 says "not read"; taken: U1-015 (as the reader settled it: read in full)
- assembly page (G5): U1-017 state_from: LOST-INVENTORY.md line 26 (read by nobody at that date); no later line of this part says it was read; taken: U1-017 (as the reader settled it: not said)
- gatk-2010: U1-076 state_from: SOURCES-INDEX.md line 102 (the paper is lines 103 to 168; not the reference list); line 81 says "not read" (replaced); taken: U1-076 (as the reader settled it: read in full)
- gatk-spark-2018: U1-077 state_from: SOURCES-INDEX.md line 103 (lines 1 to 495; not the reference list); line 81 says "not read" (replaced); taken: U1-077 (as the reader settled it: read in full)
- parabricks-bmc-2023: U1-079 state_from: SOURCES-INDEX.md line 104 (lines 1 to 698; not the reference list); line 83 says "not read" (replaced); taken: U1-079 (as the reader settled it: read in full)
- adshcspark-2019: U1-081 state_from: SOURCES-INDEX.md line 106 (the paper is lines 73 to 489; not the reference list); line 83 says "not read" (replaced); taken: U1-081 (as the reader settled it: read in full)
- fireworks-2015: U1-086 state_from: SOURCES-INDEX.md line 110 (lines 1 to 1158; not the reference list); line 88 says "not read" (replaced); taken: U1-086 (as the reader settled it: read in full)
- krotov-hopfield-2016: U2-039 state_from: SOURCES-INDEX-TREE.md line 85 (Part 1: "whole but references (f63f1085)"); SOURCES-INDEX-TREE.md line 485 (Part 2 entry), Read line 491; taken: U2-039 (as the reader settled it: read in part: whole except the reference list; for)
- cmu15445-*, ostep-*, deepdive-*, tinykv-* (g…: U2-082 state_from: SOURCES-INDEX-TREE.md line 156-160; LOST-INVENTORY-TREE.md line 26; taken: U2-082 (as the reader settled it: read in part: "Read at passages only or not at all)
- A2: U4-002 state_from: SOURCES-INDEX-KIT.md line 22 ("whole; factory man page not read"); SOURCES-INDEX-KIT.md line 32 (factory man page whole, row "A2 (rest)"); taken: U4-002 (as the reader settled it: read in full)
- A3: U4-004 state_from: SOURCES-INDEX-KIT.md line 31 ("all 15 whole"); SOURCES-INDEX-KIT.md line 100 ("none read yet"); taken: U4-004 (as the reader settled it: read in full)
- A10: U4-011 state_from: SOURCES-INDEX-KIT.md line 61 (still to be read, 108,641); LOST-INVENTORY-KIT.md line 29 (U, never read whole); taken: U4-011 (as the reader settled it: read in part: S line 61 lists it among "still to b)
- A11: U4-012 state_from: SOURCES-INDEX-KIT.md line 61 (still to be read, 71,919); LOST-INVENTORY-KIT.md line 30 (U, one line; "read" in state-now column); taken: U4-012 (as the reader settled it: unread)
- A12: U4-013 state_from: SOURCES-INDEX-KIT.md line 61 (still to be read, 63,165); LOST-INVENTORY-KIT.md line 31; taken: U4-013 (as the reader settled it: unread)
- B2: U4-044 state_from: SOURCES-INDEX-KIT.md line 46; SOURCES-INDEX-KIT.md line 55 (also listed under still to be read); taken: U4-044 (as the reader settled it: read in part: body whole to the references; append)
- B18 (PASTE): U4-083 state_from: SOURCES-INDEX-KIT.md line 113; manifests/kit-B-agents-MANIFEST.md line 19; taken: U4-083 (as the reader settled it: unread)
- C8: U4-091 state_from: handover/kit-v3-build-2026-12-10/01-reading-sources.md lines 29, 38; TRANSFER.md line 1401 ("nothing of it was read by any session of this round", 8 December); manifests/kit-C-codestruct-MANIFEST.md line 1 ("Not read for; taken: U4-091 (as the reader settled it: read in part: lines 360 to 372, 849 to 872, 1353 t)
- C11 / t2-cmu210: U4-098 state_from: LOST-INVENTORY-KIT.md line 87; SOURCES-INDEX-KIT.md line 63; handover/kit-v3-build-2026-12-10/01-reading-sources.md lines 32, 44; taken: U4-098 (as the reader settled it: read in part: text read; figures (pp. 2 to 3 per S)
- LANE-C.md: U4-111 state_from: TRANSFER.md lines 1402-1404 ("nothing of it was read by any session of this round"); handover/kit-v3-build-2026-12-10/01-reading-sources.md lines 17-18, 28; taken: U4-111 (as the reader settled it: read in part: section A whole read by the design s)

The readers' flagged words: A1, A2, A5, A7, A8, T1 and others replaced the four words the brief bars from rows by paraphrase in quotations; those cells are not verbatim (each hand-back names them).
