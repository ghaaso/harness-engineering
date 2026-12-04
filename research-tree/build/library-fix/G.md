# Library fix, session G: L12, L13, the README notes of A to F, the measure after (2026-12-04)

Commits on `bilal/build` by explicit paths, not pushed: `a12f56b4` (README, glossary, footprint check, recall test 5) and the
commit that adds this file (`git log -1 -- research-tree/build/library-fix/G.md`).

**Result.** The README describes the library as fixes A to F leave it (every session's README notes applied). The glossary has the
words used since 2026-11-20. A footprint check and a recall test exist. The measure after, run once F ended "done":

| | Before (`before.json`) | After (`after.json`) |
|---|---|---|
| Work documents named by a current record | 87 of 218 (39.9 %) | 225 of 228 (98.7 %) |
| Since 2026-11-25 | 53 of 155 (34.2 %) | 162 of 165 (98.2 %) |
| Commits linked to a record | 200 of 530 (37.7 %) | 267 of 540 (49.4 %) |
| Since 2026-11-25 | 114 of 370 (30.8 %) | 151 of 380 (39.7 %) |
| Session records on the board | 838 of 1,100 (76.2 %) | 1,403 of 1,434 (97.8 %) |
| Since 2026-11-25 | 5 of 177 (2.8 %) | 406 of 406 (100 %) |

- The 3 documents still unnamed (`after-missing.txt`): `HOOK-EVAL-PLAN-2026-12-04.md` (written today by another session) and the two
  coordinators' state files. The 31 session records not on the board are proposed corrections that adjudications closed (README rule 3).
- **The commit share is still under half, and the fixes were not aimed at it.** Of the 229 unlinked commits since 2026-11-25, 114 are
  model-build units (`mb-*`), 48 first-page units (`fp-*`) and 46 Rust-move units (`l1-`, `l2-`, `l3-`): code that no record names by file;
  their results are held by records of the unit reports. The commit check (L02) looks at added documents, not code. Not repaired.
- The measure's rule is the audit's: "named" is an upper bound (a record that only mentions a file counts). `tools/library-coverage.mjs`
  now reads ids of four digits or more (numbering version 2). Its output was otherwise left as it was.

## What I did

- `library/README.md`: rewritten from the notes of A (ids version 2, warnings, staging), B (board, `JOURNAL-FILES.md`, start hook,
  `board.mjs`), C (lookup, catalogue), D (the commit check), E (backfill tools, reader cost), F (board after each append, `--check`,
  the lists after, rule 3). It says the new start hook is **staged and not installed** (the old version 0 is what runs).
- `library/GLOSSARY.md`: about 40 new entries from the commonest `handles` since 2026-11-20 (kit and its versions, session tool, first
  page, Rust move, context tree, B+ tree, model build, file-finding pipeline, improvement round, card and rented-card words, caps and
  meters, the gates, the library's own words). Each names the record or document that says it. Kit speed is marked withdrawn (lc3-0702).
- L13: `tools/library-coverage.mjs` kept (committed by D; I changed its id pattern); new `tools/footprint-check.mjs` (read-only, 0.5 s):
  198 session records have a footprint, 102 are doubtful (a footprint file changed on a later day), 94 because a named file changed;
  after F's records 195 and 99. It is "doubtful, not wrong", by day. `--evidence` found the audit's 3 evidence paths and no others.
- Recall test: `library/tests/recall-test-5.md` and `.mjs`: ten questions on work since 2026-11-25, **9 of 10** answered from the first
  ten lines of the lookup. The miss (question 7): the owner's ruling of 2026-11-25 on Rust-only hooks is below the default limit of 15
  for the words "kit Rust JavaScript", because 18 newer records match. It is a property of ranking by date alone and C's file; I did not
  change it. A rule such as "a ruling before a fact at equal match" is a change for the lookup's owner.
- The owner's page: `docs/program/library-coverage-2026-12-04/OWNER-PAGE-2026-12-04.html` (plain words, no paths, five figures).
- Committed with it, because F and D said nobody had: the audit file and the measure's files (`before.json`, `before-missing.txt`,
  `check-numbers.mjs`, `batches/`, the two lists, F's `lists-after.mjs` and its outputs, `after.json`, `after-missing.txt`).

## Not done

- The three evidence paths of L13 (`harness-kit/setup.mjs` in r58-0013 and r58-0019, `harness-kit/tokens.mjs` in r58-0110) name files
  deleted on 2026-11-26 by the Rust-only round (commit 19d85582). The fix is a pointer record saying so; I did not add it: F was
  appending through `tools/journal.mjs` beside me and my token limit was near. The README lists it under "Not done yet".
- The start hook (B) is still not installed; the README says so.
- The five readers that match ids of exactly four digits (A's list) are unchanged.
- Not run: the recall test with a stranger's wording; the board call with two simultaneous appends (F).
- Tokens: not counted here; I estimate the limit of 4 M was reached or just passed (about 60 messages in a window that grew to about
  120 K); the coordinator counts from transcripts.

## README notes

None: this session's own changes are in `library/README.md` already. The coordinator's next step in the state file (a Fable max
audit) can start; its brief should name `tools/footprint-check.mjs` and `library/tests/recall-test-5.mjs` as measures it can run.

done
