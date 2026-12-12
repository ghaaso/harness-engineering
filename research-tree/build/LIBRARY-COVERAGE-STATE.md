# Library coverage: state

Session 00e5d8b2, kind orchestrate, Opus, a child of the coordinator session of 2026-12-04 (local_efa8f11d). Task: the
owner's words, which outrank this file: "measurement shows the lookup library encompasses only 10 percent of the work
we've done, investigate and fix the library, have a helper session help you out".
Deliverable: docs/program/library-coverage-2026-12-04/ (the measure before and after, the records, the owner's page) and
the repair in tools/ and library/.

Meter, read 2026-12-04 09:26 UTC before any helper: 5-hour 32 %, all models 20 %, Fable 36 %, reset 2026-12-10 06:00 UTC.
This session's own spend before the fan-out: 5.21 M tokens (34 messages, once per message id).

## The measurement (none was found in the files or transcripts; measured here)

`node tools/library-coverage.mjs` (read-only), before the repair, 2026-12-04, since 2026-11-18:
- work documents (state, report, hand-back, result, hypothesis, design, plan, verdict files; briefs, notes, folder guides
  and byte-identical copies not counted) named by a current record: 87 of 218 (39.9 %); from 2026-11-25: 53 of 155 (34.2 %)
- commits linked to a record (id in the message, adds records, or a file named by a record dated on or after it):
  200 of 530 (37.7 %); from 2026-11-25: 114 of 370 (30.8 %)
- session records on the board: 838 of 1,100 (76.2 %); from 2026-11-25: 5 of 177 (2.8 %)
Files: docs/program/library-coverage-2026-12-04/before.json, before-missing.txt.

## Causes found
1. Nothing turns finished work into records. Since 2026-11-24, 133 of the 177 new records are the owner's rulings; the
   streams' results (kit design and speed, context tree, model build, GPU training, the session tool's rounds and Rust
   move, the replays' judges, the build units) were written as state files and reports only. ORCHESTRATION.md's
   hand-back rule and the start hook's text say nothing about writing records.
2. The board is rebuilt only by hand by a top session; the last rebuild was 2026-11-24. 172 of the 177 records since
   then are not on it, and its directory of journal files lacks nine files (t7, t8, t9, r58, fp1, fp1g, kd1, cf, wk1).
3. Three days of journal files (2026-11-30, 2026-12-01, most of 2026-12-02) were never committed, so a session in another
   worktree does not see them.
`library/lookup.sh` finds what is recorded; it is not a cause.

## Plan
- Six Sonnet readers (lean-read, kind read) write records for the 131 unrecorded documents, batches in
  docs/program/library-coverage-2026-12-04/batches/, brief research-tree/build/briefs/LIBRARY-BACKFILL-BRIEF.md,
  output records/B<n>.jsonl, appended by this session through tools/journal.mjs under prefixes lc1 to lc6 after a
  dry run and a script check of every number against its cited place.
- One Opus builder (lean-build, kind build-invariant), brief research-tree/build/briefs/LIBRARY-REPAIR-BUILD-BRIEF.md:
  board.mjs (the generated part of the board), the journal tool stages what it appends and rebuilds that part, a commit
  check for new result documents no record names, one line each in the start hook's text and ORCHESTRATION.md.
- Then the same measure again, and the owner's page.

Limits: readers 5 M each (expected about 3.5 M), builder 12 M (expected about 8 M), this session about 12 M more.
Cap 60 M tokens for this session and all it starts (the owner, 2026-12-04: "Yes, 60 M (Recommended)", his answer to "cap: 60 M tokens for the library repair?").

## Log
- 09:26 meter read; before measured; causes found; batches written.
- 09:35 cap 60 M agreed; meter re-read (20 %); six readers (lean-read, Sonnet) and one builder (lean-build, Opus,
  build-invariant) started in the background. Check of their records: docs/program/library-coverage-2026-12-04/check-numbers.mjs.
- About 09:50 the coordinator relayed the owner's narrowing: investigation only, no repair; findings as separate tasks in
  library/AUDIT-2026-12-04.md. All seven helpers stopped at once; the builder had changed no file; three readers left 29
  unchecked draft lines in records/B2, B4, B6. The plan below is withdrawn.
- Done: library/AUDIT-2026-12-04.md, 13 issues (L01 to L13) with evidence, cause, files, fixed state, check, dependencies.
  Tokens: this session 10.60 M, seven helpers 7.22 M, total 17.82 M of the 60 M cap. Nothing committed, no record added.
- (Withdrawn) Next: per reader, check-numbers then `node tools/journal.mjs records/B<n>.checked.jsonl --prefix lc<n>` (dry run, then
  --append) once the builder's journal.mjs change is in; then board.mjs, the after reading, the owner's page.
