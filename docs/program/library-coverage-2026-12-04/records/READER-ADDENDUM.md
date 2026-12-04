# Addendum to LIBRARY-BACKFILL-BRIEF.md for readers B1 to B6 (session E, 2026-12-04)

Where this file and the brief differ, this file holds. The owner's words in the brief outrank both.

## Tokens: work in groups

token limit 2 M a reader (expected about 1.6 M). Why: every message re-reads your whole window, so the cost is set by
the number of messages times the window (basis r58-0102: about 45 K a message for a lean Sonnet reader with little in its
window; a batch adds up to about 100 K). One message per document step would cost 5 M or more; groups cost about a third.

- Work in groups of documents of about 60 to 100 KB, in your batch's order.
- One message reads every document of the group: several Read calls side by side in the same message; a large document
  in parts of about 1,500 lines, the parts side by side too. Never read a document twice.
- One Bash call does all the group's lookups: several `bash library/lookup.sh <word> | cut -c1-200 | head -15` in one call.
- One call appends all the group's records to your records file (`cat >> <file> <<'EOF'` with the quoted EOF).
- Then the next group. Read the brief's "Read first" files and this file in one message at the start.

## Withdrawn statements

Read `research-tree/build/RETRACTED-2026-12-02.md` with your first message. A statement it withdraws is never written as
current: if a document's conclusion was withdrawn, the record says it was withdrawn and its evidence names the retraction
file as well.

## Already done: skip these documents

The 29 draft lines at the top of `records/B2.jsonl`, `B4.jsonl` and `B6.jsonl` passed the number check and are kept. Leave
them as they are and append your records below them. They cover:

- B2: `docs/program/hypotheses/MODEL-HYPOTHESIS-2026-11-26.md`.
- B4: `L1-GATE-RESULT.md`, `L2-GATE-RESULT.md`, `L3-GATE-RESULT.md`, `research-tree/build/units/PA2/report.md`,
  `PC2/report.md`, `PT/report.md`, `S0.5/result.md`, `W7/result.md`.
- B6: `docs/program/hypotheses/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md`, `docs/program/hypotheses/DATA-HYPOTHESIS-2026-11-25.md`,
  `research-tree/build/improve/DATA-HYPOTHESIS-DRAFT-D1-D6.md`.

## Copies under handover/

A document under `handover/` often has a home copy elsewhere (same file name). `diff` the two before reading.
- Identical, and the home copy is named by records: one `pointer` record naming both paths and those records.
- Different: read the difference; record only what the copy holds that the recorded home copy does not, plus the pointer.
- Known: `handover/.../04-knowledge-store/KNOWLEDGE-STORE-DESIGN-2026-11.md` (B5) is byte-identical to
  `docs/program/KNOWLEDGE-STORE-DESIGN-2026-11.md` (2026-11-15), and no record names either: read it and record it.
  `handover/.../05-ranker/MODEL-BUILD-STATE.md` (B1) differs from `research-tree/build/MODEL-BUILD-STATE.md`, which
  records name, by about 1,000 diff lines.
- Evidence names the path as your batch lists it first; the home path may follow as a second entry.

## Large judge files (B4)

`research-tree/build/replays/replay-L38/judge-*.md` are judges' outputs of a replay; records t7-0125 to t7-0127 and
t7-0606 use that replay. Look them up first; record what the judges concluded that those records do not hold.

## At the end

- Run `node docs/program/library-coverage-2026-12-04/check-numbers.mjs docs/program/library-coverage-2026-12-04/records/B<n>.jsonl`
  and correct your own lines it fails (you may rewrite your own lines in your file; never the draft lines).
- Then the brief's dry run. Session A is changing `tools/journal.mjs` today: if the tool itself fails (not a refusal of
  a record), say so in `B<n>.done.md` and do not retry more than once.
- `B<n>.done.md` also gives your own estimate of the tokens you spent. Final message: five lines at most.
