# J1 hand-back: the join of step 1 (10 December 2026)

## Read

- The brief `research-tree/build/briefs/KIT-FINAL-STEP1-MAP.md`, whole; `KIT-FINAL-DESIGN-STATE.md` lines 1-90 (his words, "What is left" A to F, the plan).
- The eighteen reader hand-backs and `DISK-SUMMARY.md`, whole (the brief says nineteen hand-backs; eighteen exist plus D1's summary, which ends `DONE D1`).
- `KIT-REDO-STATE.md` lines 157-449 (the log, for the price); `INDEX-CHECK-2026-12-08.md` lines 1-40 and lines 69-77 by search; `TRANSFER.md` lines 1368-1378 and v3 lines 948-956 (the "about 150").
- Row files loaded by script only (`step1/join/load.mjs`), never Read whole: M 1,009, T 167, TC 11, TM 32, TN 36, V 56, VM 16, VN 35, U 446, DISK 595 (2,403 rows, all parse). Single rows printed where a value was unclear.
- Earlier rounds' folders named by U rows: existence and byte sizes by `stat` (no file opened).

## Written (in `research-tree/build/units/kit-final/`)

- `STEP1-MAP.jsonl` 1,009 rows; `STEP1-MAP.md` (a) to (f); `STEP1-V3-PLACES.jsonl` 54 rows; `STEP1-TEXTS.jsonl` 365 rows; `STEP1-READING-LIST.md`; `STEP1-PRICE.md`.
- Scripts in `step1/join/`: `load.mjs`, `norm.mjs` (the normal form), `disk.mjs`, `umatch.mjs`, `earlier.mjs`, `texts.mjs`, `price.mjs`, `pieces.mjs`, `report-map.mjs`, `report-texts.mjs`; `fix*.cjs` are the patches applied to them; `price.json`, `texts-meta.json`, `perfield.json` hold intermediate figures.

## Results

- Mechanisms 876 (plus 133 NOT READ rows). In the transfer record with content 404, pointer only 65, absent 407. Traced into v3: 103; absent from v3: 773, of which 233 resemble a decision with no trace.
- Texts: 365 rows after merging 81 U2/U3 doubles. On disk 299 (texts root 203, earlier rounds' folders 86, named with no single path 10); read in full 73, read in part 95, unread 131; not had 66. Root only: 54 / 45 / 104; partly read counted unread gives 149, the one count that comes to "about 150".
- Price of step 2: low 85.4 M, high 248.8 M tokens; 41 packets in the low figure, 60 in the high, plus 16 archives and 4 texts without extracted text priced per text.

## Choices and limits

- Normal-form rules are stated at the head of `STEP1-MAP.md`. 98 "dropped" cells on rows with no v3 trace were set to n/a. Three rows that name a decision were set to "resembles" because their reader says "no trace" (A2-033, A2-076, A9-114).
- `transfer` "pointer only" is decided from the reader's words (label, label range, member list, motif name, arrow) by a pattern. A row the reader described differently stays "content".
- In (c) the rows for each piece of item D were picked by the joiner from keyword searches of the map (`pieces.mjs`). Another reader might pick other rows of the same entries. In (d) the field of a T or V row is assigned by keywords, so a row that names a field only by an entry code may be missed.
- In the texts, the decisions a text bears on are traced only through map rows that cite it or through its account entry. No unread text has an entry, so every unread text shows `none traced`. What it was fetched for is the pointer.
- The price uses a rate of 29 to 39 tokens spent per token taken in. The rate rests on an assumed start window of about 100 K from log lines 231-232, not a measurement per reader. Partly read texts count whole in the high figure, because no file measures their unread share.
- The 4 texts with no extracted text (B9, D8, D18, the Rolls textbook) and the 16 archives have no token size here.

My own spend was not counted. The window stayed under the 300 K line.

DONE J1
