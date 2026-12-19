# A6 hand-back (table form M)

## What was read
- Brief: `research-tree/build/briefs/KIT-FINAL-STEP1-MAP.md` whole.
- Owner's words: `research-tree/build/KIT-FINAL-DESIGN-STATE.md` lines 7 to 21 (section "His words") only.
- Account part: `research-tree/build/units/kit-redo/FIELD-PUBLISHED-SYSTEMS.md` lines 767 to 1375, whole.
- `research-tree/build/units/kit-redo/TRANSFER.md` lines 1 to 1427, whole.
- `docs/program/hypotheses/KIT-REDESIGN-HYPOTHESIS-2026-12-08.md` lines 1 to 957, whole.
- v3 was also searched with Grep for names from my entries (heartbeat, GATK, ADAM, VFVS, Toil, bastet, fireworks, straggler, back-off, checkpoint, duplicate, C3 to C12): the only trace of an entry of my part is D120 lines 633-636 (workflow system, lines 685 to 687).

## Rows written (101), by file
| file | rows | entries |
|---|---|---|
| M-A6.part1.jsonl | 27 | C8 (9), C9 (4), C10 (7 incl. 1 NOT READ), C11 (7) |
| M-A6.part2.jsonl | 22 | C4 added (22, incl. 1 NOT READ) |
| M-A6.part3.jsonl | 24 | C12 paper (13), C12 code (11, incl. 1 NOT READ) |
| M-A6.part4.jsonl | 28 | C5 code (12, incl. 1 NOT READ), C3 code (9, incl. 1 NOT READ), C6 code (7, incl. 1 NOT READ) |

All lines parse (checked with the brief's command). The words should, better, weak, good were searched for in the files: none remain.

## How the rows were made
- Rows were produced by a small JavaScript builder kept in the scratchpad (`a6lib.js`, `a6p1.js` to `a6p4.js`, `a6build.js`) which wrote the four part files; the brief names the Write tool for the files, so this is a difference in method. The content is typed by hand from the account.
- The account's numbered items "what it depends on" and "what it cannot do" (C8 items 6 and 7 partly, C9 item 5, C10 item 5, C11 item 8, C4 item 14, C12 items 10 to 12, C12 code items 10 and 12, C5 items 11 and 12, C3 items 8 and 9, C6 items 6 and 7) were set into the `condition` field of the mechanism they bear on. Where an item stated a mechanism of its own (C8 item 7, C12 item 11, C4 item 14) it also has a row, or a combined row (`items 11-12`, `items 8-9`, `items 6-7`).
- The account's "Place" items (C8 item 8, C9 item 6, C10 item 7, C11 item 9, C12 item 12) are not mechanisms; they are quoted in `how_known`.
- C12 code item 10 (constants) is in the `size` of the heartbeat row.

## Result of the set-against
- Of the 101 rows, 6 are NOT READ rows; the others are mechanisms or measurements.
- v3 names one thing from my part: the C12 paper's throughput ceiling (5 to 6.5 starts a second, text lines 685 to 687) at D120 lines 633-636 (size carried; the store-and-pull form itself ruled out there, law row marked `changed`).
- The transfer record carries, by name, from my part: C8 (1178-1180), C9 and C10 (1181-1183), C11 (1184-1187), the C4 reversal and hidden-order rules (1161-1169), C12 (1188-1190), C5 (1170-1172), C3 code (1156-1160), C6 code (1173-1176), plus the C12 lines used at TRANSFER.md 280-281 and 639-642, 741-742. It drops most sizes and conditions (rows give the line and what is kept in `transfer_note`).
- Every `absent` in `v3` with a likeness is marked in `note` as `resembles <decision> lines <n>, no trace`.

## What could not be done
- No source text was opened (the brief limits reading to the account, transfer record and decision record); `how_known` states the account's own words on how each entry was read. For the code entries (C12 code, C5, C3, C6) the account says only the named files were read.
- Account line numbers inside quoted text refer to each source's own `text.txt`; they were not checked against those files.
- The transfer record's account marks ([account] and [opened]) are given as the record words them.


DONE A6 rows=101
