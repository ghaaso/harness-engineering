# lib2-r1: the record check (round 2, R1; audit 2, M02 rule, M03, M14 substring test)

Session b8073405 (Opus), 2026-12-04, after the 13:52 UTC wait. Shared brief: `BRIEF-COMMON.md`.

## What changed and why

- **M02, the rule by place and role** (`tools/check-record.mjs`). A work-result document is now every markdown file the
  work adds, except in the places the code already left out (`OUT`: library, archives, evidence, teaching, `old/`,
  `target/`; `NOT_RESULT`: briefs, `.notes.md`, README) and under a folder listed in `library/working-folders.txt`
  (missing file = none; one folder a line from the root; `#` comment, whole line or after a space; case-insensitive;
  whole segments). `node_modules/` is now out at any depth, not only at the root. A hand-back folder (a folder whose
  name ends in `handback`, `hand-back` or `handbacks`) counts whole: a working-folders line cannot take it or a part of
  it out, nor can the `.notes.md` name; only its README is out. New exports: `makeIsWorkResult(folders)`,
  `parseWorkingFolders`, `readWorkingFolders(root)`, `isHandback`, `HANDBACK_DIR`, `WORKING_FOLDERS`. `isWorkResult`
  keeps its name and reads this repository's list once. `KIND` is kept only because `tools/library-coverage.mjs`
  imports it; it decides nothing now. The commit check reads the list from the checkout's top folder, and its refusal
  text now names the roll-up record and the working-folders file.
- **M14, whole segments** (`holdsName`, used by `recordIndex`). A name counts in a record only when the character
  before it is not a file-name character (a slash is allowed, so a longer or absolute path ending in it names it) and
  the character after neither continues the name nor opens a folder (`X.md.bak`, `X.mdx`, `X.md/` do not name `X.md`;
  `X.md.`, `X.md#L4`, `(X.md)` do). Over the tree, 14 documents the old substring test counted lose the mark, each a
  match inside a longer name (`DIGEST.md` in `track-digest.md`, `FINISH.md` in `rust-finish.md`, `status.md` in
  `harness-v2-status.md`, `arch/DESIGN-STATE.md`, the audit's case); none was gained.
- **Roll-up records** (`recordIndex`): for a hand-back only, a record holding a path glob such as
  `research-tree/build/rust-handback/l2-*.md` (a folder, then a last segment with `*`) names every hand-back of that
  folder whose name fits: one roll-up record per stream and level counts. `recordIndex` also returns `whoNames(path)`
  and `newest(path)` (the date of the newest current record naming it).
- **M03, the check at the landing** (`tools/record-gaps.mjs`, new; `research-tree/tools/land.mjs`).
  `node tools/record-gaps.mjs landing <unit> [--merge C] [--json]` lists the unit's hand-backs (in a hand-back folder,
  `<unit>.md` or `<unit>-*.md`; the markdown of `units/<unit>/`; with `--merge`, the work results the merge adds) and
  those no current record names, reading the journal on disk (committed or not) and the merge's tree. `land.mjs` runs
  it after a unit lands: the line gets `handbacks` and `unrecorded`, stderr names each gap; a report only, never a
  change to the landing (skipped when `MAIN/tools/record-gaps.mjs` is missing; a fault gives `record_check:
  no-result`). Without arguments it prints the two lists: commits that used `No record:` with their reasons, and work
  results changed after their newest naming record. Exports for the measure: `landingGaps`, `noRecordCommits`,
  `changedAfterRecord`, `journalOf`, `repoNames`, `handbacksOf`.

## Commits

One commit on `bilal/build`, paths `tools/check-record.mjs`, `tools/check-record.test.mjs`, `tools/record-gaps.mjs`,
`research-tree/tools/land.mjs`, this file (hash in `git log -1 -- research-tree/build/library-fix/round2/lib2-r1.md`).

## Checks

- `node --test tools/check-record.test.mjs`: 16 pass, 0 fail (5 new: the rule, working folders, whole segments,
  roll-up, record-gaps landing and lists; one new end-to-end refusal of a subject-named document and a pass under a
  working folder). The landing test is the audit's: a unit landed without a record is reported; then a record on
  disk, and a roll-up record, clear it.
- `node --test research-tree/tools/land.test.mjs`: 7 pass, 0 fail (43 s; its throwaway main checkouts have no
  `tools/record-gaps.mjs`, so the new call is skipped there).
- The audit's check for M02: `node tools/library-coverage.mjs` now prints the wider share: work documents recorded
  328 of 1,125 (29.2 %; the audit counted 323, 28.7 %; the difference is records written since). `bash library/lookup.sh
  mb-GMODEL` returning a record is R2's (records), not checked here.
- On this repository: `record-gaps.mjs landing fp-B6` and `landing mb-GMODEL` each report their hand-back as named by
  no record (0.5 s); `landing PA2 --merge 2662bb99` and `landing fp-F8` report none missing. The two lists: 1 commit
  with `No record:` (3f8ceada, library fix A), 79 documents changed after their newest naming record (5.5 s).

## Tokens

Counted with `count-tokens.mjs lib2-r1`: this session (b8073405) about 7.0 M at the hand-back, of the 8 M limit
(the counter also lists two other transcripts that mention the name: 45f892d5, 63508e8c; they are not this session).
No helper.

## README notes (for R9)

- What a work-result document is: every markdown file the work adds, except the library, archives, evidence,
  teaching material, build output (`target/`, `node_modules/`), briefs, `.notes.md`, READMEs, and folders listed in
  `library/working-folders.txt`; a hand-back folder counts whole. Not decided by the file's name any more.
- "A record names it" compares whole path segments. A unit's hand-back is also named by a roll-up record holding a
  path glob for its level (`<hand-back folder>/<level>-*.md`).
- `node tools/record-gaps.mjs` (the two lists) and `node tools/record-gaps.mjs landing <unit>` (run by `land.mjs`).

## Notes for others

- **R7** (`tools/library-coverage.mjs`): (1) `sameName` (line 63) finds byte-identical copies by `KIND.test(b)`; under
  the new rule take every markdown name (`isWorkResult(g)` or `.md`), then drop the `KIND` import (the counts stay one
  per content through the hash map, so this changes only which copy can lend its record). (2) The two lists of M03
  are in `tools/record-gaps.mjs`: import `noRecordCommits(top, since)` and `changedAfterRecord(top, since, idx,
  names)` (it builds its own index when `idx` and `names` are left out), or call `node tools/record-gaps.mjs --json`.
  (3) `recordIndex(...).newest(path)` gives the newest naming record's date.
- **R2** (`library/working-folders.txt`): parsed as above; a hand-back folder cannot be listed out. A roll-up record
  for a stream and level names its hand-backs when its text holds the folder path and a glob, e.g.
  `research-tree/build/rust-handback/fp-*.md`, `research-tree/build/model-handback/mb-*.md`.
- **Top session**, the kit-unit landers (the Rust move's and the model build's units landed through them, not through
  `land.mjs`; neither is in R1's row): in `research-tree/build/tools/lander.mjs` line 76, and at the same place in
  `research-tree/build/model-build/tools/mb-lander.mjs`'s `loop()`, before `fs.rmSync(mk); emit({ ev: 'land', ... })`:
  `const gaps = r.code === 0 ? (() => { const x = sh(process.execPath, [`${ROOT}/tools/record-gaps.mjs`, 'landing', unit, '--repo', ROOT, '--json'], { cwd: ROOT, timeout: 120000 }); try { const o = JSON.parse(x.stdout); return { handbacks: o.handbacks, unrecorded: o.unrecorded }; } catch { return { record_check: 'no-result' }; } })() : {};`
  and add `...gaps` to the emitted object. In the model build's sparse clone `ROOT` is the main checkout too
  (`path.resolve(HERE, '../../../..')`), so the journal read is the main one.

## What is left

- The kit-unit landers' call (above), for the top session.
- The commit check still looks only at added files and passes commits made outside the main checkout (M03's other
  half is the landing report and list 2, not a refusal).
- No record was written by this session: the records of round 2 are the top session's, and `bash library/lookup.sh
  mb-GMODEL` waits on R2.

done
