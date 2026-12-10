# A8 hand-back (table form M)

Files written: `M-A8.part1.jsonl` (A8-001 to 024), `M-A8.part2.jsonl` (A8-025 to 044), `M-A8.part3.jsonl` (A8-045 to 071),
`M-A8.part4.jsonl` (A8-072 to 084). All 84 lines parse, all 17 keys present, all values strings.

## What was read

- The brief `research-tree/build/briefs/KIT-FINAL-STEP1-MAP.md`, whole.
- `research-tree/build/KIT-FINAL-DESIGN-STATE.md`, section "His words" (lines 7 to 46 read; lines 7 to 21 are his words).
- `FIELD-KIT-learning.md` lines 1 to 597 (whole), `FIELD-KIT-agents.md` lines 1 to 338 (whole), `FIELD-KIT-codestruct.md`
  lines 1 to 10 (whole).
- `TRANSFER.md` lines 1 to 1427 (whole).
- `docs/program/hypotheses/KIT-REDESIGN-HYPOTHESIS-2026-12-08.md` lines 1 to 956 (whole).

## Rows per file

| file | mechanism rows | NOT READ rows | total |
|---|---|---|---|
| FIELD-KIT-learning.md | 44 (A8-001 to 044) | 7 (A8-073 to 079) | 51 |
| FIELD-KIT-agents.md | 27 (A8-045 to 071) | 5 (A8-080 to 084) | 32 |
| FIELD-KIT-codestruct.md | 0 (no entry in the account) | 1 (A8-072) | 1 |

By entry (mechanism rows): D1/D2 5, D4 3, D5 3, D10 3, D9 4, D7 3, D8 3, D6 2, D15 (a) 6, D15 (b) 6, D17 6; B1 5, B4 4,
B3 5, B2 6, B5 7.

## Choices made in the rows

- Where v3 states the same rule as the transfer record but traces it to a different source than this field (for example the
  1/(1 - f) load of D119, traced to the earlier chemistry file, not to D1 and D2), the row says `absent` and the note says
  `resembles ... no trace`, per rule 4 of the brief.
- Where the transfer record names an entry only in a member list or in one line of its section 4.5 with no statement of the
  mechanism, `transfer` gives the lines and `transfer_note` says it is a pointer or member list only.
- v3 line numbers for D110 "price zero" are lines 223 to 225 (not the 225 to 227 first estimated); corrected in the rows.
- Words "should", "better", "weak", "good" are absent from all rows (checked by grep); three quotations that contained them
  were reworded and are no longer verbatim (D4 "weaker machine", D7 "better than even", D17 "shouldn't", B2 "better one").

## What could not be done

- No source text was opened (the brief limits the reading to the account part, the transfer record and the decision record),
  so every `source` and `how_known` is the account's own statement.
- The account FIELD-KIT-codestruct.md holds no mechanism, so it yields one NOT READ row only.
- The account and the transfer record differ on which sections of Crilly and Cardoso were read (account: whole to the
  references, lines 162 to 163; transfer: sections 1, 2.7, 2.8 not read, lines 81 to 84); recorded in A8-076.
- The account does not give line numbers of its own text for the texts' pages; `lines` are lines of the account file.

DONE A8 rows=84
