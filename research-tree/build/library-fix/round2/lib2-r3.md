# Library round 2, R3 (lib2-r3, Opus): the journal tool, hand-back

Issues: M06 (the `closes` field and the pass over the 93 open tasks), M11, M14 (the file-name test), M13 (the commit
check's speed). Files changed: `tools/journal-rules.mjs`, `tools/journal.mjs` (not the board lines, R6's),
`tools/check-commit.mjs`, `tools/journal.test.mjs`; records `lg-0100` to `lg-0107`. Commit: 9441e2ad.

## What changed and why

**M06, an open task can close.** The audit's borrowed form, the issue tracker's "closes #n".
- New field `closes` (a list of ids), placed after `supersedes` in the field order; no old record carries it, so every
  old line keeps a valid order.
- The rule, once, in `tools/journal-rules.mjs` (`taskState`): a record of kind `open` is closed by a current record
  (one nothing supersedes) that names it in `closes`, by any record that supersedes it, and, for a proposed correction,
  by a current adjudication that names it in `see` (rule 3, as the board already did). A closing record that is later
  superseded no longer closes: `supersedes` replaces the whole record, so a correction that still closes the task
  names it again. Eight old records hold a list field as a string; `asList` reads them as one-item lists.
- The tool and the commit check refuse `closes` that names no record, something that is not an id, the record itself,
  a record not of kind `open`, or a proposed correction from any kind but `adjudication` (rule 3). Any writer may close
  any other open task.
- The tool warns when `see` names a task still open that the record does not close, and when `closes` names a task
  another record already closed. Records of one input may close each other (`{#n}`).

**M11, records short and searchable.** Refusals of a new record, in the tool only (the commit check validates added
lines by the old rules, so records other sessions appended before this change still commit):
- no `handles`, or an empty list;
- a claim over **564 bytes** (UTF-8, as lookup prints it). Computed from what one lookup line costs: lookup shows at
  most 15 session records, 5 extractor records and 8 documents, sized by fix C at 12,404 bytes (about 3 K tokens).
  Measured today on six broad words, the other parts take at most 1,568 (extractor lines) + 1,297 (documents) + 455
  (header and "N more" lines) = 3,320 bytes; 9,084 bytes are left for 15 lines, 605 a line, less 41 for
  `id | kind | status | ` and the line end. So a broad lookup stays at its planned size even when every record shown
  is at the bound. The same six words printed 6,465 to 13,685 bytes of session lines today (431 to 912 a line). Of the
  171 records of sessions since 2026-11-25 (fixing sessions left out), 69 are over 564 (median 479).
- The warning at 869 characters is gone (the refusal replaces it); the 1,500-character line warning and the
  replacement warning stay.

**M14, the file name.** `journal-rules.mjs` line 114 compared with "starts with"; now an id belongs in a file named
exactly for its prefix, or the prefix plus a declared suffix (`FILE_SUFFIXES`: only `r57` + `b`, for the 44 lines of
`2026-11-18/r57b.jsonl` written before the tool; scanned: no other file holds another prefix). `lc1-…` in `lc10.jsonl`
and `r5-…` in `r57.jsonl` are refused; prefixes `lc10` and up are safe now.

**M13, the commit check's speed.** `tools/check-commit.mjs` read every journal file with its own `git show` (90 files)
on every commit. Now it reads the journal only when the commit stages a journal file, and then the index's journal
blobs and HEAD's blobs of the changed files in one `git cat-file --batch`, as `tools/check-record.mjs` does; one
`rev-parse` call fewer.

## The pass over the 93 open tasks

Evidence gathered per task by script: later records naming it in `see`, and commit messages naming it. Closed, each by
a record of `lg` citing the evidence: c1-0515 (lg-0100, adjudication r57-0840), r57-0515 (lg-0101, r57-0153),
r57-0517 (lg-0102, r57-0163, commit 372d5b97), r57-0520 (lg-0103, commit 95856686), r57-0531 (lg-0104, answered by
r57-0057, r57-0062, r57-0064), r57-0532 (lg-0105, t8-0700, commit 92b49ab3), r57-0533 (lg-0106, r57-0064, r57-0062),
hc1-0503 (lg-0107, r57-0163, r57-0164; reasoned: no record checks its seven items one by one).

The 85 left, by what is known:
- **Still open** (a later record shows it not done, or it waits on a date or the owner's word): r57-0519 and lc3-0506
  (the pilot had not started on 2026-12-01), lc3-0500 (the pilot's brief predates rule 9), lc1-0504 (stage 0 of the
  context tree starts at the reset of 2026-12-07), r57-0528 (never approved; r57-0064 chose another plan), t7-0500 and
  t7-0501 (items of r57-0531 he did not approve), r57-0514 and a1-0503 (answered only in part: r57-0175 measured how
  cached input weighs on the weekly meter, not the five-hour window), a1-0504 (the weekly reset time is known from
  later records, whether an unspent part is lost is not).
- **Not known** (no later record or commit says done or not; reading each source again would be the next step):
  o2-0502, r57-0505, r57-0506, a1-0500, a1-0501, a1-0502, a1-0505 to a1-0510, hc1-0502, r57-0516, r57-0518, t1-0500 to
  t1-0506, t1-0510, w1-0500 to w1-0508, r57-0521, r57-0522, r57-0527 (a fact filed as an open task: "a top-session
  fact to read"), t8-0500, t8-0501, r58-0500, lc1-0500 to lc1-0503, lc1-0505 to lc1-0508, lc2-0500 to lc2-0506,
  lc3-0501 to lc3-0505, lc3-0507, lc4-0500 to lc4-0502, lc5-0500 to lc5-0505, lc6-0500 to lc6-0506.

## Checks

| Check | Result |
|---|---|
| `node tools/journal.test.mjs` | 69 passed, 0 failed (new: 5 for M11, 13 for M06 with `taskState`, 2 for M14) |
| `node --test tools/check-record.test.mjs` | 16 passed |
| `node research-tree/build/units/P0/check-commit.test.mjs` | 18 passed, 2 failed: its two appends through the tool carry no `handles`; with `handles` added (copy in the scratchpad) 20 passed (see Notes for others) |
| `node .claude/hooks/journal-watch.test.mjs` | 10 passed, 2 failed for the same reason; with `handles` added, 12 passed |
| M13: `node tools/check-commit.mjs` with nothing staged (a temporary index of HEAD) | 3.3 s before (3 runs), 0.18 s after (5 runs, 175 to 233 ms); 0.34 s with one journal file staged, the probe line still refused |
| M06 audit check: current open tasks | 93 before, 85 after (by `taskState`); 9 of the 85 known still open, 76 not known, so the count equals the tasks still open only as far as is known |
| M06 audit check: lookup marks a closed task | yes (R4's lookup): `c1-0515 | open | open | [CLOSED by lg-0100] …` |
| `node tools/journal.mjs --check` | every journal file clean; board current (INDEX.md 215 lines, cap 220) |
| M11 audit check | the tests; the week-later measure (median claim, share with handles) is R8's |

Tokens: counted with `count-tokens.mjs lib2-r3`: 11.0 M at this hand-back, of the 14 M limit (expected 11 M). The
pointer record `lg-0700` names this file (the record check of R1 refused it unnamed).

## README notes (for R9)

1. "A record", the field table: a new row after `supersedes`: "`closes` | Ids of open tasks this record finishes
   (the issue tracker's "closes #n"). Any writer may close any open task; a proposed correction only the adjudication
   closes (rule 3). A task is open while no current record names it in `closes`, nothing supersedes it, and, for a
   proposed correction, no adjudication names it in `see` (`taskState` in `tools/journal-rules.mjs`)."
2. The `claim` row: replace "A claim over 869 characters is warned about when it is added" by "A claim over 564 bytes
   is refused when it is added: what one lookup line may cost, so that a broad lookup stays at about 3 K tokens even
   when every record shown is at the bound (`CLAIM_MAX`, with its computation, in `tools/journal-rules.mjs`); the
   detail goes in `note`."
3. The `handles` row: add "Required on every new record."
4. The `kind` row, after the list: "A measurement made here is a `fact` with status `measured` (or `observed` for one
   run seen once); `result` is a published result read in a source (status `quoted` or `summary`); how far a method or
   document was ever tested is a `status`." (Audit 2 M11: 32 measurements made here were filed as `result`.)
5. "How to add records": replace "It warns, without refusing, when a claim is over 869 characters, a record over 1,500,
   or a claim says it replaces or withdraws something and names no `supersedes`" by "It refuses a record without
   `handles` or with a claim over 564 bytes. It warns, without refusing, when a record is over 1,500 characters, a
   claim says it replaces or withdraws something and names no `supersedes`, or `see` names an open task the record
   does not close."
6. Rule 3, at the end: "A task (kind `open`) is closed by a later record that names it in `closes`; any writer may
   close any task except a proposed correction, which only the adjudication closes."
7. "A new writer", File: add "The file's name is the prefix exactly: the commit check refuses an id in a file named
   for another prefix (`lc1-…` in `lc10.jsonl`); `2026-11-18/r57b.jsonl` is the one declared exception."
8. "What enforces these rules", the commit check: add "`closes` naming a record that is not an open task (or a
   proposed correction, from anything but an adjudication)"; and "It reads the journal only when a journal file is
   staged, in one `git cat-file --batch` (0.18 s a commit with nothing staged, 3.3 s before; audit 2 M13)."

## Notes for others

- **The top session** (or whoever owns them): two tests append through the tool without `handles` and now fail.
  `.claude/hooks/journal-watch.test.mjs` line 27: `input: JSON.stringify(recs)` becomes
  `input: JSON.stringify((Array.isArray(recs) ? recs : [recs]).map((o) => ({ handles: ['test'], ...o })))`.
  `research-tree/build/units/P0/check-commit.test.mjs` lines 33, 76 and 89: `claim: 'test record' }` becomes
  `claim: 'test record', handles: ['test'] }`. Both checked on copies: 12 of 12 and 20 of 20.
- **The top session, appending R5's drafts, and R2, R7 (backfills):** the tool now refuses a record without `handles`
  or with a claim over 564 bytes; move detail to `note`. A note saying so is in the shared notes folder.
- **R6 (board):** the open list can import `taskState` and `asList` from `tools/journal-rules.mjs` so it reads `closes`
  exactly as the tool does. The board files the append rewrote (`library/INDEX.md`, `library/JOURNAL-FILES.md`, only
  the generated parts) are left unstaged and uncommitted: not R3's files.
- **R4 (lookup):** lookup already marks `c1-0515` closed by `lg-0100`. The rule it should match: a closing record that
  is itself superseded no longer closes; a superseded open task is closed by the record that supersedes it.

## What is left

- 76 open tasks whose state is not known (listed above); each needs its source read again, beyond this round's pass.
- The two failing tests in files R3 does not own (Notes for others).

done
