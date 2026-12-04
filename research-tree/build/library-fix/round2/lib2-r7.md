# lib2-r7: depth of the records (round 2, R7; audit 2, M01 and the measures' part of M10)

Session 17b7cb36 (Opus), 2026-12-04, with 14 lean Sonnet helpers. Shared brief: `BRIEF-COMMON.md`. Working folder:
`docs/program/library-coverage-2026-12-04/round2-r7/` (`F` below).

## Result

| Measure | Before the backfill | After |
|---|---|---|
| Work documents named by a current record | 706 of 832 (84.9 %) | 812 of 846 (96 %) |
| Depth: figures of the named documents held by a naming record | 1,746 of 12,823 (13.6 %) | 2,269 of 14,770 (15.4 %) |
| Median share per document (5 figures or more) | 13.3 % over 340 | 15.4 % over 407 |
| Sections against naming records | 2,723 against 1,973 | 3,154 against 2,488 |
| Blind sample, 12 documents, 76 conclusions: held / partly / not | 16 / 34 / 26 (held 21.1 %, held or partly 65.8 %) | not run (see What is left) |

The same 12 documents by the figure proxy: 24 of 226 figures held (10.6 %). So the figure share understates what the
records hold: about twice as many conclusions are held in full (21.1 %) as figures, and two in three are held at least
in part; "partly" is mostly a record that states the conclusion without its figure or condition.

## What changed and why

- **`tools/library-coverage.mjs`** prints two new parts. 4, depth (M01): figures held by a naming record against all
  figures of the named documents (the audit's count: a number with a unit, distinct per document), the median per
  document, sections against naming records, documents with more sections than records, and the live streams
  (folders changed in the last seven days, `--live`) lowest depth first, over all their work documents named or not;
  `--depth rows.tsv` writes one row per document. 5, gaps: the two lists of `tools/record-gaps.mjs` (R1's note), and
  `--list` adds them. `sameName` takes every markdown name and the `KIND` import is gone (R1's note). The board share
  and the depth's "named only by readers" read `library/reader-prefixes.txt` (M10). Run time about 16 s.
- **`tools/footprint-check.mjs`** reads `library/reader-prefixes.txt` instead of `x<digits>` (M10), and takes a
  `supersedes` written as a string.
- **The blind sample** (`F/draw-sample.mjs`, seed "lib2-r7 blind sample 2026-12-04", sha256 order over the 832 work
  documents): two listers that had not seen the records wrote 76 conclusions (`F/SAMPLE-conclusions.jsonl`; decision
  20, result 36, open 18, refuted 2); a matcher answered each against the journal (`F/SAMPLE-match-before.jsonl`);
  `F/tally-sample.mjs` counts an answer only when an id it gives is a current record. Briefs: `F/BRIEF-SAMPLE-LIST.md`,
  `F/BRIEF-SAMPLE-MATCH.md`.
- **The backfill**: R2's 110 unread result documents (its ten lists, 1,432 KB), read in full by ten readers from
  `F/BRIEF-READERS.md` (R2's brief with deeper records: about one per 5 KB, one per section holding a conclusion, the
  new 564-byte claim limit, required handles, a grep of the records that already name a document). 460 records, every
  number found in the cited file by `check-numbers.mjs`, appended through `node tools/journal.mjs` under ld1 to ld8
  (`library/journal/2026-12-04/ld1.jsonl` to `ld8.jsonl`): fact 239, hypothesis 96, open 59, mistake 38, pointer 28;
  status reasoned 140, observed 148, measured 49, designed-only 45, quoted 28, open 24, summary 18, owner 8. Two records
  that quote the owner were set to status owner at the merge (`F/merge.mjs`); `summary` was kept where a figure is
  compiled from another document. Three records of ld9 hold this hand-back's own results.

## Commits

One commit on `bilal/build`: the two tools, `ld1` to `ld9`, the folder `F`, this file (hash in
`git log -1 -- research-tree/build/library-fix/round2/lib2-r7.md`).

## Checks

- The audit's check for M01: the measure prints the depth share (above); the sample's share before is 21.1 % held; the
  share after was not measured (tokens).
- `node tools/footprint-check.mjs`: 183 current session records have a footprint, 95 doubtful (reader records left
  out by the prefixes file); `--all` counts 312.
- Dry runs of ld1 to ld8: no refusal; appends accepted. No test file exists for either tool.

## Tokens

Counted with `count-tokens.mjs "Your name: lib2-r7."`: 20.67 M before this file (limit 22 M; the 90 % line, 19.8 M, was
passed while the readers and the matcher ran, which is why the after match and the second backfill were not started).
Helpers: 2 listers, 10 readers, 1 matcher, all lean Sonnet.

## README notes (for R9)

- `node tools/library-coverage.mjs` prints depth (4) and gaps (5); `--depth`, `--live`, `--streams`. The depth share is
  a proxy: on the blind sample of 2026-12-04 the records held 21.1 % of the conclusions in full and 65.8 % at least in
  part where the figure share was 10.6 %.
- `tools/footprint-check.mjs` leaves out every record of the reader prefixes (`library/reader-prefixes.txt`) unless
  `--all`.

## Notes for others

- **R6** (board): your function for the third share (records whose words are on the board) did not exist when this
  ran. Section 3 of `tools/library-coverage.mjs` still counts ids on `library/INDEX.md`; once the function exists,
  replace `onBoard.has(x.r.id)` there with it. After this session's append, the journal tool rebuilt the board and the
  id count fell from 1,118 to 129 of 1,149 session records: the board no longer lists ids in runs, so the id count is
  no longer the measure.
- **R2 / top session** (`library/working-folders.txt`): add `docs/program/library-coverage-2026-12-04/round2-r7` (and
  `round2-r2` if not listed): its briefs and done files count as work documents now (the measure shows the folder as a
  stream with 0 of 50 figures held).
- **R8** (M13): the after match is ready to run: a fresh Sonnet helper on `F/BRIEF-SAMPLE-MATCH.md` with output
  `F/SAMPLE-match-after.jsonl`, then `node F/tally-sample.mjs F/SAMPLE-match-after.jsonl --before F/SAMPLE-match-before.jsonl`.
  Two of the 12 sampled documents gained records here (`units/kit-algorithm/HANDOVER.md`, `refute/W7.md`, both on R2's
  unread lists). The matcher noted its grep cut lines at 1,200 characters, so some "partly" answers may be "held".

## What is left

| What | Size | Tokens (at R2's 6.0 M per MB read) |
|---|---|---|
| The sample's after match | 76 conclusions | about 1.0 M (one matcher) |
| Live streams lowest in depth: `research-tree/build/units/kit-speed` (1.6 %) | 54 KB | 0.3 M |
| `docs/program/monitor/round9/migration` (2.4 %) | 207 KB | 1.2 M |
| `harness-kit` (4.3 %) | 79 KB | 0.5 M |
| `research-tree/build/model-build/reviews` (6.4 %) | 80 KB | 0.5 M |
| `research-tree/build/model-handback` (7 %) | 272 KB | 1.6 M |
| `research-tree/build/model-build/facts` (9.2 %) | 110 KB | 0.7 M |
| `research-tree/build/rust-handback` (3.9 %, roll-ups only) | 218 KB | 1.3 M |
| `research-tree/build/units/kit-speed/arch` (13.8 %) | 377 KB | 2.3 M |
| `research-tree/build` state files (12.1 %) | 2,130 KB | 12.8 M |
| `docs/program/hypotheses` (16.1 %) | 954 KB | 5.7 M |

The full table per document is `F/DEPTH-after.tsv` (path, KB, sections, records, records by readers, figures, held,
last change); `F/DEPTH-before.tsv` is the same before the backfill.

stopped: past 90 % of the 22 M limit (20.67 M counted); the after match and the second backfill are listed above
