# Library fix, session B: L03 (the board script), L04, the start-hook lines of L02 and L10 (2026-12-04)

Commit `774d4c2e` on `bilal/build` (eight files, by explicit paths, not pushed).

**Result.** The board is built from the journal and is within its cap. `tools/board.mjs` (new, 11 tests) writes a marked block of `library/INDEX.md` and a new file `library/JOURNAL-FILES.md`; `INDEX.md` is 215 lines (cap 220) and 100 % of the session records since 2026-11-25 are on it. **One part is not installed:** the app refuses this session's edits under the shared folder's `.claude/`, so the new start hook and its test are staged in `research-tree/build/library-fix/B-hook/` and wait for two `cp` commands by the folder's own session (below). Until then the old hook still cuts the NEXT task and `node .claude/hooks/selftest.mjs` still shows its 2 failures (the start-hook cases).

## What changed

| File | Change |
|---|---|
| `tools/board.mjs` (new) | `node tools/board.mjs` rewrites the generated parts (only a part that changed is written, atomically); `--check` is read-only and exits 1 if a part is stale or `INDEX.md` is over its cap; `--print`, `--root <dir>`, `--cap <n>`. Also importable: `updateBoard(root)` returns `{ ok, wrote, lines }` or `{ ok:false, error }` and never throws; `checkBoard`, `buildBoard`. Reads only `library/journal/*/*.jsonl` and the hand-written part of `INDEX.md`; writes no journal file. |
| `tools/board.test.mjs` (new) | 11 tests on made-up repositories: runs, named ids (runs, five-digit ids), supersession, extractor records, closed proposals, one line per kind with 30 writers, idempotence, stale after an append, the cap, no markers, CRLF kept, the command line. |
| `library/INDEX.md` | The generated block (between two `board:generated` comment lines) under "Journal files, and the records no other line names". The old hand-written directory (37 rows, 43 lines) is gone: `JOURNAL-FILES.md` replaces it, generated (its old rows are in git: `git show HEAD:library/INDEX.md`). The hard-wrapped x-file paragraph joined into one line; header lines say what is hand-written and what is generated; version 1.5. **The other session's uncommitted edits are kept** (the "Start a helper" row and the new "B+ tree" row of the look-up table); this commit therefore carries them. Nothing else of the hand-written part was shortened or removed. |
| `library/JOURNAL-FILES.md` (new, generated) | "Records of sessions that no line of the board names": by writer, journal file (date) and kind, as id runs with words to search for. "Every journal file": a row for each of the 82+ files (records, current records, kinds, dates, the evidence its records cite most, words to search it for). |
| `library/INDEX-draft.md` | Marked at the top as an old draft that is not the board. Not moved: 15 files in the repository name it (recall test 4, round 3 documents, a script). |
| `research-tree/build/library-fix/B-hook/` (new) | `library-start.mjs` (version 1) and `library-start.test.mjs` (8 tests), the files to put in `.claude/hooks/`. |

How the generated block is made (one rule set, in `tools/board.mjs`'s header): the current records (no record names them in `supersedes`) of sessions that the hand-written part names on no line; "names" is the test of `tools/library-coverage.mjs` (an id, or an id inside a run `a-0001 to 0009` / `a-0001 to a-0009`). Left out: extractor records (writer prefix `x<digits>`; their files are rows of `JOURNAL-FILES.md`) and a proposed correction that an adjudication already closes (README rule 3). The block in `INDEX.md` has **one line per kind, nine at most, however many writers there are** (the first design, one line per writer, would have grown by a line for every new writer; session E's six new writers `lc1` to `lc6` added 317 records and no line). Words: the records' `handles`, commonest first (numbers and ids dropped); where a record has none, the commonest words of its claim. Ids are `<prefix>-<digits>`, four digits or more, so session A's wider numbering is read.

## L04: the start text and the board

- **Board within its cap:** 243 lines, 64.9 KB before; 215 lines, 61.9 KB now (with the 548 records of the moment listed). The cap is checked now (`--check`). The bytes fell only 5 %: what is left is hand-written lines of the research rounds, rulings, facts and gaps, and cutting those is a content decision I did not take (each line is a summary a session may rest on). About 15 K tokens are still read at each start by a session that follows "read the board".
- **Start hook version 1 (staged):** the whole look-up table and the NEXT task always arrive. When the text would pass 9,000 characters, only the "In short" cell of each row is shortened (at a word, with "…") to the longest length that fits, with a visible note; the first two columns are never shortened; the NEXT task has its own 900-character room and comes after the table (the order the self-test expects). On the real board: 8,997 characters, cells shortened to 131, all 41 rows, the NEXT line present, no "(cut" line. If a table could not fit even with empty cells, the last rows go, never the NEXT task (tested with 300 rows). The log line `.claude/logs/library-start.jsonl` gains `cap`.
- **INDEX-draft.md:** marked, see above.
- **L02 (start-hook line):** "When you finish work, add its results as records (`node tools/journal.mjs`, library/README.md rule 4) before you hand back or end: a state file, report or hypothesis that no record names cannot be found through the library."
- **L10 (start-hook line):** names the journal files git does not track (`git ls-files --others --exclude-standard -- library/journal`, 3 s limit, silent if git fails; six names at most, then "and N more"). Untracked only, not modified-and-uncommitted files.

## Install (by the session that owns this folder; the app refused mine)

```powershell
Copy-Item research-tree/build/library-fix/B-hook/library-start.mjs .claude/hooks/library-start.mjs
Copy-Item research-tree/build/library-fix/B-hook/library-start.test.mjs .claude/hooks/library-start.test.mjs
node --test .claude/hooks/library-start.test.mjs
node .claude/hooks/selftest.mjs
```

The self-test file needs no change: the new hook's output matches its two start-hook patterns (checked by running both patterns on the staged hook's output for `startup` and `compact`; I could not run the file itself against it). Commit the two files by explicit paths.

## Check output (2026-12-04, run before the commit)

- `node tools/board.mjs --check` → `board: current (INDEX.md 215 lines, cap 220).` (after `node tools/board.mjs` regenerated it; it goes stale at every append, which is the point of the check).
- `node --test tools/board.test.mjs` → 11 of 11 pass. `node --test research-tree/build/library-fix/B-hook/library-start.test.mjs` → 8 of 8 pass.
- `node tools/library-coverage.mjs`: board line from 2026-11-25: **391 of 391 (100 %)** (was 5 of 177); since 2026-11-18: 1,386 of 1,417 (97.8 %). The 31 left are the proposed corrections that adjudications closed (README rule 3 does not put them on the board). Audit's check for L03 (95 %): passes.
- Staged hook run in a copy of the repository with the real board: 8,997 characters, `cut? false`, NEXT line present (L04's check: passes for the staged hook). The installed old hook: unchanged, 8,945 characters, NEXT missing.
- `node .claude/hooks/selftest.mjs` → 243 passed, 2 failed: the two start-hook cases, which fail on the installed old hook because the table grew with the other session's two uncommitted rows (the committed board gives 8,921 characters with the NEXT line; the working one 9,089 without). They are not caused by this work and pass once the staged hook is installed (see above; not run).

## Not done, not tested

- The staged hook has not run as the app's SessionStart (only as `node` on a copy); the 3 s `git` call on this PC's "blocked program start" condition is untested.
- The NEXT task on the board is of 2026-11-24 (`r57-0533`, "Nothing of it has run"). The hook now carries it, but whether it is still the next task is the top session's to rewrite.
- Nothing calls `board.mjs` yet: session F wires it after each append (below). Until then the block is as of the last run; `--check` says so.
- `tools/library-coverage.mjs` still reads ids as exactly four digits (`\d{4}`); with session A's numbering past 9999 it must follow (G).

## For session F (the call from `journal.mjs`)

After a successful `--append`, run `node tools/board.mjs` (or `import { updateBoard } from './board.mjs'`, which returns `{ ok, wrote, lines }` and never throws): a failure must not undo the append. It rewrites `library/INDEX.md` and `library/JOURNAL-FILES.md` in the checkout (atomic rename, rereads `INDEX.md` before writing, retries four times if it changed under it). It prints `board: wrote ...` or `board: nothing to change`, and exits 1 with a line if `INDEX.md` is over 220 lines: pass that line on to the writer. Two sessions appending at once may both run it; the second finds nothing to change.

## README notes (for G; `library/README.md` is not touched here)

1. **"Where things are":** add `JOURNAL-FILES.md` (generated: every journal file, and the records no line of the board names, by file and kind with search words) and `tools/board.mjs` (builds the generated parts; `--check`). The `INDEX.md` row: the board is a hand-written part plus a generated block.
2. **"The board":** rewrite the paragraph. The board's lines are hand-written (look-up table, rulings, facts, results, hypotheses, open tasks, mistakes, gaps) except the block between the `board:generated` markers, which `node tools/board.mjs` writes from the journal (at each append once F has wired it): one line per kind (at most nine), the current records of sessions that no hand-written line names, as id runs. The directory "Journal files" is `JOURNAL-FILES.md`, generated. The top session no longer rebuilds the board "by hand when it ends a session": it writes the hand-written lines it wants (and may then drop them: the generated block takes whatever it does not name).
3. **"The board", the check:** replace "Check after a rebuild: every id ... is on the board" with `node tools/board.mjs --check` (stale parts, and the length against the cap). A proposed correction closed by an adjudication is still exempt.
4. **The cap:** 220 lines stays; `--check` enforces it. The generated block is bounded (nine lines), so only the hand-written part can make the board too long; a new hand-written line may need an old one to go.
5. **"What enforces these rules":** the start hook, version 1: the table is whole (its "In short" cells are shortened to fit 9,000 characters), the NEXT task is carried, one line says "add your results as records", and the journal files git does not track are named.
6. **"Not done yet":** delete "No script builds the board". Keep "Nothing compares a `footprint` with the files".
7. **"Id ranges by kind" / ids:** `board.mjs` and the start hook read `<prefix>-<digits>` of four digits or more; follow A's numbering text.
8. **A new writer:** nothing to do for the board: the writer's records appear in the generated block at the next run.

done
