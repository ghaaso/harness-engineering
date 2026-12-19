# Library fix, session F: L03's call from the journal tool, the L09 and L08 records (2026-12-04)

Commit on `bilal/build` by explicit paths, not pushed (its id is the commit that adds this file: `git log -1 -- research-tree/build/library-fix/F.md`).

**Result.** The journal tool now rebuilds the board after every append, and `--check` reports a stale board. All 21 of
L09 and all 27 of L08 are settled by new records; nothing old was edited. The regenerated lists have 0 open entries.
`node tools/journal.test.mjs`: 51 passed, 0 failed. `node tools/journal.mjs --check`: exit 0 (journal clean, board
current, 215 lines of 220).

## L03: the journal tool runs the board

`tools/journal.mjs`:

- After a successful `--append`, it calls `updateBoard` from `tools/board.mjs` (beside the tool).
  - The call comes after the staging loop and outside the lock. A board build takes about 0.1 s.
  - It prints `board: wrote library/INDEX.md and library/JOURNAL-FILES.md (INDEX.md n lines, cap 220; not staged)`
    or `board: nothing to change`.
- A failure never undoes the append and never changes the exit code. Each case prints a warning to stderr with
  `run: node tools/board.mjs`:
  - `board.mjs` is missing or does not load;
  - `updateBoard` returns `ok:false` (for example `INDEX.md` without its markers);
  - the board is over its cap.
- A checkout with no `library/INDEX.md` is skipped silently on append. This is the case in the test's throwaway
  repositories.
- The board files are not staged, because `INDEX.md` may hold another session's hand-written lines. The writer commits
  them with its files.
- `--check` also runs `checkBoard`:
  - A stale generated part, a stale `JOURNAL-FILES.md` or a board over its cap prints lines starting `BOARD` and makes
    the exit code 1. One of those lines says nothing in the journal is wrong and names `node tools/board.mjs`.
  - Journal faults still print `NOT CLEAN`.
  - Where no board exists, it prints `board: not checked (...)`.

`tools/journal.test.mjs`: 7 new cases on a throwaway repository holding `board.mjs` and a marked `INDEX.md`:

```
pass  L03: after --append the board is rebuilt: the new record is in its generated block, JOURNAL-FILES.md written
pass  L03: --check after the append: journal clean, board current, exit 0
pass  L03: a dry run does not touch the board
pass  L03: with tools/board.mjs missing the record is added all the same, exit 0, a warning
pass  L03: --check reports the stale generated part (exit 1) and the journal as clean
pass  L03: after node tools/board.mjs, --check passes
pass  L03: a board that cannot be built (no markers): record added, exit 0, the error passed on
51 passed, 0 failed
```

`node .claude/hooks/journal-watch.test.mjs`: 12 passed, 0 failed.

The board call also ran on this session's two real appends. Both printed `board: wrote ...`; `INDEX.md` stayed at 215
lines.

## L09: the 21 replacements (records `lf-0800` to `lf-0805`)

| Record | What it settles | Supersedes |
|---|---|---|
| lf-0800 | The weekly meter's stop line of 2026-11-25 rose 88 → 91 → 95 → 97 → 99 % (r58-0016, r58-0026, r58-0028, r58-0029; each says it replaces the one before) | r58-0015, r58-0016, r58-0026, r58-0028 |
| lf-0801 | r58-0022's 840 M cap replaces r58-0003's 650 M | r58-0003 |
| lf-0802 | r58-0019's 95 M cap replaces r58-0018's 60 M (r58-0018 says so itself) | r58-0018 |
| lf-0803 | Part only: r58-0107 ends r58-0106's stated limit; r58-0112 changes only r58-0108's command names and JavaScript files; r58-0113 changes only the four cards in r58-0017 | none (the rest stands) |
| lf-0804 | What r57-0049, t7-0123, r57-0083, r58-0056 and r58-0079 replace lives in a file, not a record (the 45 M stop at `TOP-STATE.md` line 342; sheet S14; the checks' floors; the migration runner's counting; the 0.21 points an hour line at `MODEL-BUILD-STATE.md` line 90) | none |
| lf-0805 | "instead of" (r57-0617, r57-0062, r57-0066, r58-0006, r58-0017, r58-0027) and "overrides" (wk1-0001) describe the record's own content | none |

Six records stopped being current: r58-0015, r58-0016, r58-0026, r58-0028, r58-0003 and r58-0018.

How each was found:

- I read every one of the 21 in full.
- I searched the journal for the replaced figure (45 M, S14, 0.21 points, four cards, 12 px).
- I confirmed the file places with grep.

Nothing was guessed. No entry is left that the files could not settle.

## L08: the 27 rulings (records `lf-0100` to `lf-0110`, `lf-0806`, `lf-0807`)

Eleven rulings held a result of the work. Each result is now a `fact` naming the ruling in `see`, with "Moved out of
the ruling ..." in `note`:

| Fact | Ruling | What it holds |
|---|---|---|
| lf-0100 | r57-0083 | today's tool fails three of its own floors (11.9 px; 17 ms only when idle; timings vary against themselves) |
| lf-0101 | r57-0088 | about 17 M tokens per meter point on Rust level 1, against the 62 M the line assumed |
| lf-0102 | r58-0026 | the meter went 90 → 92 % while the data hypothesis was reached; the top session's large window moved it |
| lf-0103 | r58-0036 | Rust level 1: 129.9 M spent; helpers 0.83 of plan, coordinators 6.4 times |
| lf-0104 | fp1-0017 | first page failed the live audit on 12 breaking points; 13 checks fell |
| lf-0105 | fp1-0019 | repair helpers ran 2 to 3 times their limits (four measured pairs) |
| lf-0106 | fp1-0024 | first-page build: 747.5 M spent; 15.5 M a repair row; 5.6 M the closing level-2 run |
| lf-0107 | r58-0076 | model build: repairs 6.67 and 11.01 M; 26 to 27 M a meter point |
| lf-0108 | r58-0086 | the first page's midnight rule: cause, change, what the tests covered |
| lf-0109 | r58-0087 | the empty page from the Start menu: cause and change |
| lf-0110 | r58-0088 | the drag: cause (a glide, not slow frames), change, measured 0 px and 4.2 ms |

The facts went through `docs/program/library-coverage-2026-12-04/check-numbers.mjs` before the dry run.

- The first run: 9 passed, 2 failed.
  - "37.7 M" (a coordinator of fp1-0024) and "640 frames" (r58-0088) stand at no file in this repository, only in the
    rulings.
  - I dropped both from the claims; lf-0106's note says where the first one is.
- The second run: 11 of 11 passed.

Sixteen hold no result, and two adjudications say why. Their notes also name the ten rulings that carry his words
inside the claim with no `quote` field; those lines cannot be edited.

- lf-0806: r57-0092, r58-0016, r58-0022, r58-0028, r58-0029, fp1-0009 and r58-0072. The figures are the situation the
  question was put in: a reading of the card, the meter or the tokens spent, and estimates.
- lf-0807: r57-0072, r58-0017, r58-0021, r58-0024, r58-0027, r58-0030, r58-0037, r58-0039 and r58-0045. They hold his
  words and what he ordered or approved, and nothing built or measured beyond that.
  - r58-0037's measurement is already r57-0128.
  - r58-0045's 1004 px is the value he approved.
  - r58-0021's figures are a compiled summary (README rule 5).

## The regenerated lists

`node docs/program/library-coverage-2026-12-04/lists-after.mjs` (new, read-only on the journal) writes
`unmarked-replacements-after.txt` and `rulings-holding-results-after.txt` beside the audit's lists.

- An entry is settled when a record carrying the search word `audit L09` (or `audit L08`) names it in `see`.
- Now: L09 0 of 21 open, L08 0 of 27 open. Each line names the record that settles it.
- The L09 file has a second section: current records since 2026-11-21 that the tool's warning pattern flags (A's
  `REPLACES_RE`), outside the audit's 21. There are **33**, labelled "not adjudicated (outside the audit's 21; the top
  session's to judge)". My task was the 21.
  - From their claims:
    - r57-0099, r58-0001, r58-0010 and r58-0064 look like real replacements (a cap or line raised or withdrawn). The
      replaced record was not looked up.
    - r57-0074, r58-0007 and r58-0025 were not read.
    - The other 26 are session E's backfill (lc1 to lc6), where "withdrawn" or "replacing" mostly describes a
      document's state. Not checked.
  - The three such records that were real (r58-0015, r58-0003, r58-0018) were settled here, because they are the
    records the 21 replace.
- **The audit's own files in that folder are untracked.** These are `unmarked-replacements.txt`,
  `rulings-holding-results.txt`, `before.json`, `before-missing.txt`, `check-numbers.mjs`, `batches/` and
  `library/AUDIT-2026-12-04.md`. `lists-after.mjs` reads the two lists, so they need committing with it. They are not
  my files, so I did not commit them (coordinator or G).

## Failure mode recorded

The owner asked here for this failure mode to be recorded:

- My first edit of `tools/journal.mjs` was a `node -` script in a Bash heredoc. Its `\\n` search strings arrived as
  `\n`. The script's own "missing" check threw before writing, so nothing was damaged.
- This is the third recorded case (t7-0607, lc3-0601). It recurred although the library and the session's memory named
  the quirk.
- Recorded as **lf-0600** (mistake). The memory note `reference-bash-tool-limits` gained a line.
- The remedy: an edit whose text holds a backslash goes through the Edit tool or a file written with the Write tool.
- Not built: a hook warning on a heredoc that holds a double backslash.

## Not covered

- The 33 further flagged records (above).
- Superseding the meter chain leaves r58-0029 (99 %, the week ending 2026-11-30) current. Whether later lines replaced
  it was not looked into.
- r58-0108 stays current with its old set-up commands. lf-0803 tells a reader to take them from r58-0112.
- The board call has not run while two sessions append at once. `updateBoard` rereads `INDEX.md` before it writes, and
  the second run finds nothing to change (B's design). It is untested here.
- The linked-sessions note showed lib-fix-g as done while no `G.md` exists in this folder. I did not look into it; my
  README notes below are for G or the coordinator.
- Tokens: not counted by this session (the coordinator counts from transcripts).

## README notes (for session G)

1. **"How to add records"**, after "commit them with your work, by path", add: "Then it rebuilds the board's generated
   parts (`tools/board.mjs`); a failure there is a warning and never undoes the append. It does not stage the board:
   commit `library/INDEX.md` and `library/JOURNAL-FILES.md` with your files when their diff is only the generated
   block."
2. **Same paragraph**, replace "`node tools/journal.mjs --check` reports whether every journal file is in a state the
   tool wrote." with "`node tools/journal.mjs --check` reports whether every journal file is in a state the tool wrote,
   and whether the board's generated parts are stale or the board is over its cap (lines starting `BOARD`; fix with
   `node tools/board.mjs`); either makes it exit 1."
3. **"The board"**: B's note 2 said "at each append once F has wired it". It is wired: say "rebuilt by the journal tool
   after every append".
4. **"Where things are"**, the row of `docs/program/library-coverage-2026-12-04/`, add: "`lists-after.mjs` regenerates
   the L08 and L09 lists (`*-after.txt`); an entry is settled by a record carrying the search word `audit L08` or
   `audit L09` that names it in `see`".
5. **Rule 3**, optional: the top session may hand its adjudications to a session it names. Session F wrote lf-0800 to
   lf-0807 so, delegated by the coordinator, each with "for the top session" in its note.

done
