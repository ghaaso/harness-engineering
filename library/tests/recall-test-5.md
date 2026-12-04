# Recall test 5

Date: 2026-12-04, after fixes A to E of `AUDIT-2026-12-04.md` (the backfill of L01, ranked lookup of L05, the catalogue of L06).
Run it again with `node library/tests/recall-test-5.mjs` (it runs `bash library/lookup.sh` for each question and reads the first
ten lines). Ten questions on work done since 2026-11-25, chosen from the commit subjects and the work documents (not from the
records), each put as the 1 to 5 words a new session would type. A question passes when a record that holds the answer is in the
first ten lines of the output, the counts line included.

What it measures: that the library finds the answer fast. It does not measure that the answer is true. The numbers of every record
the backfill wrote from a document were checked at their cited place (`docs/program/library-coverage-2026-12-04/check-numbers.mjs`).
Ten questions, one query each, no retry: a small sample from one day's work, and the words were mine, not a stranger's.

| # | Question | Look-up words | Holds the answer | Line | Result |
|---|---|---|---|---|---|
| 1 | What is kit v2's architecture, and has any of it been built? | kit v2 architecture | lc2-0407, lc2-0700 | 8 | pass |
| 2 | How many tokens did the model build's smoke test use, against what limit? | smoke test tokens | lc4-0112 | 2 | pass |
| 3 | Why did the owner see three sessions on the session tool's first page that he had not started? | first page sessions started | r58-0086 | 2 | pass |
| 4 | Did running the Rust move's level 2 checks on four lanes make them faster? | four lanes | lc5-0304 | 3 | pass |
| 5 | Does context tree 2 claim any gain? | context tree gain | lc6-0402, lc3-0404 | 3 | pass |
| 6 | What did the owner say about gates that are too strict? | gates too strict | r58-0083 | 2 | pass |
| 7 | Why does the kit's set-up wire only Rust programs? | kit Rust JavaScript | r58-0019 | none | **fail** |
| 8 | What share of right files does the untrained shortlist hold at 64 files? | shortlist 64 files | r58-0301, lc2-0702 | 2 | pass |
| 9 | What is not known until the first 20 minutes on the rented cards? | rented cards unknown | lc2-0502 | 2 | pass |
| 10 | Was the data hypothesis reached by a graph of thoughts? | data hypothesis graph of thoughts | lc4-0600, r58-0027 | 2 | pass |

**9 of 10.** For each question the answer's text is in the claim shown in the first ten lines; the answers are in the runner's file.

The failure (question 7): the owner's ruling is dated 2026-11-25 and the words "kit", "Rust" and "JavaScript" match 18 newer
records (measured facts of the Rust-only round, 2026-11-25 and 26, and the kit v2 design), so the default limit of 15 newest-first
cuts it off; it shows with `-n 0`, or with the words "JavaScript fallback" (the ruling says "no fallbacks needed"). The first
ten lines do say what happened (the JavaScript was removed) and not why. This is a property of ranking by date alone: an older
owner's ruling loses to newer facts for a broad query. It is not repaired here: lookup is session C's file, and ranking a
ruling above a fact of the same match score is a change to its rule.

What the backfill added: questions 1, 2, 4, 5 and 9 are answered only by records of the backfill (prefixes lc1 to lc6, written
2026-12-04), so they could not have passed before; questions 3, 6, 7, 8 and 10 have an older record (r58-0086, r58-0083, r58-0019,
r58-0301, r58-0027) that the lookup now finds in the first ten lines, except question 7. Before the fixes the board named 5 of 177
session records of the work since 2026-11-25 and 87 of 218 work documents were named by a record.
