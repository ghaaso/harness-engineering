# Library fix, session A: L07 in full; the tool parts of L08, L09, L10 (2026-12-04)

Commit `bf752e5e` on `bilal/build` (four files, by explicit paths, not pushed): `tools/journal-rules.mjs`,
`tools/journal.mjs`, `tools/check-commit.mjs`, `tools/journal.test.mjs`. The journal tool works at that commit; session
E may append through it now.

## The new numbering (version 2)

- An id is still `<prefix>-<number>`. The number is written with four digits (`0001` to `9999`) and, from `10000` on, with
  as many digits as it needs and no leading zero, so each number has one spelling (`r59-10000`, never `r59-010000`).
- A record takes the next number of its kind's range (rulings 0001 to 0099, facts 0100 to 0199, and so on, unchanged)
  while that range has room for the writer.
- Once the range is used up, the writer goes on with its next number from 1000: one above the highest number from 1000
  on that the prefix has in any journal file, git's index or HEAD, or the seal's issued list. This is one sequence for
  every kind and it does not end.
- A number below 1000 still tells the kind. A number from 1000 on does not: read the `kind` field, which every record
  has. Numbers 0900 to 0999 belong to no kind and are not assigned.
- Every existing id stays valid and keeps its meaning. Measured over the 4,568 records of 2026-12-04, every id has four
  digits and none lies outside its kind's range.
- Why this form, not "the kind out of the number" for every new record, or wider ranges:
  - Wider ranges would mean five-digit ids at once. Six readers outside my files match ids with exactly four digits (see
    "Not covered") and would stop seeing them on the first new record.
  - Always starting at 1000 would make even short-lived writers drop the kind from the number. It would also break the
    journal watch's test (not my file), which expects the tool to give `r57-0104`.
  - The form chosen changes nothing for a writer whose range has room. Only a long-lived writer moves into the
    sequence, and those ids stay four digits until 9999.
- Real journal, dry run (nothing written): r57's next ruling is now `r57-1000` (the old tool refused it: "has used every
  number of the ruling range 1-99; take a new prefix"); r58's next ruling is `r58-0090`, its next fact `r58-0114`.

## What changed

- `tools/journal-rules.mjs`
  - `ID_RE` accepts `\d{4}` or `[1-9]\d{4,}`.
  - New: `SEQ_FROM = 1000`, `formatId`, `nextNumber(kind, numbers)` (the rule above, in one place), and `warnRecord`
    with `CLAIM_WARN`, `LINE_WARN` and `REPLACES_RE`.
  - `validateRecord` (the commit check's and the tool's shared rule) has a new id message. It also refuses a number
    below 1000 outside its kind's range, which keeps "a number below 1000 tells the kind" true. 0 existing records break
    this.
- `tools/journal.mjs`
  - Takes ids from `nextNumber`. The "take a new prefix" refusal is gone.
  - Its git grep of the index and HEAD reads ids of four or more digits.
  - It prints warnings to stderr on the dry run and on `--append`, and never refuses for them.
  - After `--append` it runs `git add -- <file>` on each file it wrote and sealed. It does this after releasing its lock
    (the lock's stale age assumes a short hold) and retries for about 3 s while another git run holds `index.lock`. A
    file it cannot stage is still written and sealed: it prints a warning with the `git add` line, and the exit code
    does not change. It prints `staged: <file> (commit it with your files)`.
- `tools/check-commit.mjs`: header only (version 4). The rule comes from `journal-rules.mjs`, so the tool and the check
  accept and refuse the same ids.
- The warnings:
  - L08, claim: over 869 characters, the 95th percentile of the 970 session records' claims dated before 2026-11-25.
    The median then was 322; from 2026-11-25 it was 484, and 35 of 190 claims pass 869.
  - L08, line: over 1,500 characters, the README's own bound.
  - L09: the claim says replace, withdraw, override, overrule, overturn, supersede, retract, revoke, rescind,
    "instead of" or "no longer", and the record names no `supersedes`. An `open` record whose claim begins "proposed
    correction of" is exempt (README rule 3: it may not supersede). The pattern matches all 21 records of
    `docs/program/library-coverage-2026-12-04/unmarked-replacements.txt`, and 31 of the 305 session records since
    2026-11-21 that have no `supersedes`. Most of the other 10 replace only one figure of a record on purpose ("Only the
    figure of r57-0099 is replaced"), which the warning asks the writer to say.

## Test output

`node tools/journal.test.mjs`: 44 passed, 0 failed (23 old, 21 new). The new ones:

```
pass  L07: a writer past 99 rulings gets r58-1000, not a refusal
pass  L07: a batch: rulings go on in one sequence (1001, 1002), other kinds keep their ranges (0151, 0600)
pass  L07: the commit check accepts ids from 1000
pass  L07: past 9999 the number grows to five digits (r59-10000)
pass  L07: the next one is r59-10001 (the scan reads five-digit ids)
pass  L07: the commit check accepts five-digit ids
pass  L07: the commit check refuses a reused five-digit id
pass  L07: the commit check refuses a second spelling of a number (r59-010001)
pass  L07: the commit check refuses a number below 1000 outside its kind's range
pass  L08: a claim of 870 characters is warned about, not refused
pass  L08: a claim of 868 characters is not warned about
pass  L08: a line over 1,500 characters is warned about
pass  L09: a claim that says it replaces, with no supersedes, is warned about
pass  L09: "instead of" is warned about
pass  L09: the same claim naming supersedes is not warned about
pass  L09: an open "proposed correction of" (README rule 3: it may not supersede) is not warned about
pass  L09: a warned record is still added
pass  L10: after --append the file is staged (git status "A ")
pass  L10: a dry run stages nothing
pass  L10 check: git status --short library/journal is empty after the append and the commit
pass  L10: an append to a committed file is staged as modified (git status "M ")
44 passed, 0 failed
```

`node .claude/hooks/journal-watch.test.mjs` (it runs copies of my two files): 12 passed, 0 failed.

The audit's Check lines for L07 pass: the journal tests run a writer past 99 rulings, and the commit check accepts the
new ids and refuses a reused one.

## Not covered, and what is left to others

- Six readers outside my files match ids with exactly four digits (`-\d{4}\b`):
  - `.claude/hooks/fanout-gate.mjs:61`
  - `.claude/hooks/migration-gate.mjs:176`
  - `.claude/hooks/owner-report.mjs:92`
  - `harness-kit/basis.build.mjs:21`
  - `docs/program/monitor/build/snapshot.mjs:288`
  - `library/lookup.sh` (session C)

  They see every id until a writer passes 9999, then miss the five-digit ones. At r58's rate (about 19 records a day)
  that is more than a year away; at r57's busiest day (134) about two months of such days. They need `\d{4,}` before
  then. `.claude/hooks/creep-gate.mjs:220` matches `r57-\d{4}` only, which is unaffected.
- L08 and L09 here are the warnings only. The 27 rulings that hold results and the 21 replacements need new records
  (session F and the top session).
- L10: the commit check does not name untracked journal files; the start hook's line is session B's. Staging was tested
  in throwaway repositories, not in this shared checkout. Here, a session that commits with `git commit` and no paths
  also commits a journal file another session's tool staged. That file holds only lines the tool wrote, so the commit
  check passes it.
- For session F: the call from `journal.mjs` to `board.mjs` fits after the staging loop at the end of the file, outside
  the lock, like the staging.
- Tokens: not counted by this session. The coordinator's meter holds the figure.

## README notes (for session G)

1. "Id ranges by kind": replace the paragraph with:
   "Ids (numbering version 2, 2026-12-04). The number is four digits (0001 to 9999), and from 10000 on as many digits
   as it needs with no leading zero. A record takes the next number of its kind's range: rulings 0001 to 0099, facts
   0100 to 0199, statuses 0200 to 0299, results 0300 to 0399, hypotheses 0400 to 0499, open tasks 0500 to 0599,
   mistakes 0600 to 0699, pointers 0700 to 0799, adjudications 0800 to 0899. Once a writer has used up its range, it
   goes on from 1000 with one sequence for every kind, without end. A number below 1000 tells the kind; from 1000 on,
   read the `kind` field. A writer keeps one prefix; it never needs a new one because a range is full."
2. "A record", the `id` row: "Writer prefix and a number, for example `r57-0103` or `r57-1000`. Never reused (see 'Ids'
   below the table)".
3. "How to add records":
   - Replace "The tool gives each record the next free number in its kind's range for that prefix, across every date
     folder and every id it ever issued" with "The tool gives each record the next number of its kind's range for that
     prefix (from 1000 once the range is used up), across every date folder and every id it ever issued".
   - After "refuses the whole input if one record breaks a rule", add: "It warns, without refusing, when a claim is over
     869 characters, a record over 1,500, or a claim says it replaces or withdraws something and names no
     `supersedes`. After `--append` it stages the files it wrote (`git add`); commit them with your work, by path."
4. "A new writer: prefix, file, number": no change needed beyond item 1. The old advice to take a new prefix when a
   range is full is not in the README; it was only in the tool's message, which is gone.

done
