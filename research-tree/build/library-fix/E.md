# Library fix E: audit L01, records for the 131 documents (2026-12-04)

The owner's words, in full, which outrank this file, are in `research-tree/build/LIBRARY-FIX-STATE.md`.

## Result

- All 131 work documents of `docs/program/library-coverage-2026-12-04/batches/B1.txt` to `B6.txt` are now named by
  current records. `node tools/library-coverage.mjs` after the append: work documents recorded 219 of 227 (96.5 %),
  against 87 of 218 (39.9 %) in `before.json`. None of the 131 is on the missing list.
- The 8 documents still unnamed all appeared after the audit and are not among the 131: the six readers' hand-backs
  `records/B1.done.md` to `B6.done.md` (named by the pointer record `lce-0700`, added after the measure), and
  `research-tree/build/LIBRARY-COVERAGE-STATE.md` and `LIBRARY-FIX-STATE.md` (the coordinators' state files, not mine).
- 317 records were added through `node tools/journal.mjs` (dry run, then `--append`), one prefix per batch:
  `library/journal/2026-12-04/lc1.jsonl` to `lc6.jsonl` (48, 79, 55, 40, 48, 47). By kind: fact 117, hypothesis 72,
  open 40, result 31, mistake 29, pointer 18, ruling 10. Then three records of this session under `lce`.
- `node tools/journal.mjs --check` passes. Every record passed `check-numbers.mjs` (317 of 317) before the append.
- Numbering: A's version 2 was in force (A.md ends "done"); no writer here came near the end of a range.

## How

- Read the meter before the readers: five hours 39 %, week 21 %.
- The 29 draft lines from the stopped readers (`records/B2.jsonl`, `B4.jsonl`, `B6.jsonl`) all passed the number check
  and were kept. They cover 12 documents (B2: the model hypothesis; B4: the three gate results and units PA2, PC2, PT,
  S0.5 and W7; B6: the second context-tree hypothesis, the data hypothesis of 2026-11-25 and its draft).
- One lean Sonnet reader per batch, as the brief says, with `records/READER-ADDENDUM.md` added: work in groups (parallel
  reads, one lookup call, one append per group), the retraction file read first, the 12 documents above skipped, the
  handover copies diffed against their home copies before reading.
- The coordinator's corrections before the append:
  - The B6 line holding the kit system design's predicted gains (now `lc6-0408`) (2.7 and 0.98 against one session and
    stock Claude Code, and so on) was rewritten as withdrawn. RETRACTED-2026-12-02.md does not name that document, but
    `research-tree/build/KIT-ARCH-CURRENT.md` section 3 item 4 withdraws every ceiling and speed figure of that kind of
    arithmetic. Its evidence now names both files.
  - The note on the knowledge-store record (`lc5-0505`) said "whether this track belongs here is for the owner"; that
    is not in the document, so the note now states only what the document is.
  - The 10 rulings (all B2) were checked against the journal: none of their quotes is already recorded.
- Withdrawn statements: the readers marked as withdrawn, with the retraction file in the evidence, every gain or
  ceiling figure on the withdrawn list (2.39, 3.08, the ladder, "3.6 to 4.8", the 208 s start-up reading); a scan of
  all 317 lines for those figures found none recorded as current.

## Doubts the readers left (details in each `B<n>.done.md`)

- B1: the handover `MODEL-BUILD-STATE.md` is the first part of the home copy (one line differs); only that part was
  read; the home copy is named by records already.
- B3: `WHAT-IS-LEFT-2026-12-01.md` treats the 24 November pilot as next while the tree-in-harness hypothesis replaces
  its coordinator and cap; the big-run reports give 20 and 21 unit worktrees.
- B4: the replay-L38 `judge-*.md` files are the judges' input packets (57 pairs), not their verdicts; facts from them
  are `observed`.
- B6: the U2 hand-back cites r57-0080 for a 20,000-pair cap, but r57-0080 is a driver ruling; the wording was kept.
  Whether the faults T8-REFUTE and PB2 name were repaired later is not said; the records say so.

## Tokens

Counted from the transcripts, once per message id, input + cache creation + cache read + output (as the fan-out gate
counts):

| Who | Messages | Tokens |
|---|---|---|
| Reader B1 | 23 | 4.16 M |
| Reader B2 | 23 | 4.33 M |
| Reader B3 | 19 | 3.23 M |
| Reader B4 | 17 | 2.35 M |
| Reader B5 | 15 | 2.72 M |
| Reader B6 | 17 | 2.29 M |
| Readers | 114 | 19.09 M |
| This session, to the measure | 35 | 5.21 M |
| In all | | 24.30 M |

**Over the limit.** The limit was 16 M; about 24.6 M were spent with the commit and this file, 8.6 M over. The cause:
the audit expected 3.5 M a batch (21 M for six), above the 16 M limit. I estimated that working in groups would bring a
reader to about 1.6 M, applying r58-0102's 45 K a message, which was measured on readers with little in their window.
These readers held up to about 390 KB of documents: about 100 K to 190 K a message, 3.18 M a batch on average,
close to the audit's figure. I did not read their spend while they ran, so nothing stopped at the limit. The 60 M cap
for the library work therefore has about 8.6 M less for F and G than the state file planned. Recorded as `lce-0100`
(the measurement) and `lce-0600` (the mistake).

## Files

- New journal files: `library/journal/2026-12-04/lc1.jsonl` to `lc6.jsonl`, `lce.jsonl`.
- `docs/program/library-coverage-2026-12-04/records/`: `B1.jsonl` to `B6.jsonl`, their `.checked.jsonl`, `B1.done.md` to
  `B6.done.md`, `READER-ADDENDUM.md`.
- Committed by explicit paths: the journal files, the records folder and this file. Nothing else was touched.

## README notes

For session G, in `library/README.md`:

1. "A new writer", after "How to add records": "Records written from documents by helpers (a backfill) go through
   `node docs/program/library-coverage-2026-12-04/check-numbers.mjs <file>` before the dry run: it drops a record whose
   claim holds a number that does not stand at the place its evidence cites."
2. "Where things are": "`docs/program/library-coverage-2026-12-04/`: the coverage measure of 2026-12-04, its batches,
   the backfill's records and the readers' hand-backs (prefixes lc1 to lc6)."
3. Under the board's token rows or wherever helper limits are discussed: "A reader that holds about 390 KB of documents
   costs about 100 K to 190 K tokens a message (2.3 to 4.3 M a batch, 2026-12-04, lce-0100); r58-0102's 45 K a message is
   for readers with little in their window."

done
