# Library fix, session D: L02, the record check (2026-12-04)

The structural cause of the gap (audit L02) now has a check: a commit in the main checkout that adds a work-result
document no current record names is refused, unless its message has a line `No record: <reason>`. Built and tested;
whether it raises coverage is not yet measured (the audit's check for that: `node tools/library-coverage.mjs --since
2026-12-04` later, at least 9 in 10 new documents named).

## What changed

- `tools/check-record.mjs` (new). Two parts.
  - The shared rule, exported: `OUT`, `KIND`, `NOT_RESULT`, `isWorkResult(path)` (what a work-result document is),
    `docRecorded` (a byte-identical copy is one document), `expand`, `journalLines`, `recordIndex(lines, names)` (the
    current records and `recorded(path, after)`: a current record names the path, its folder and name, or its name when
    the name is unique in the repository). Moved here unchanged from `tools/library-coverage.mjs`.
  - The check, run with the commit message file. Merge commit (MERGE_HEAD) or a linked worktree (git dir differs from
    the common git dir): passes at once, without reading anything. Otherwise it takes the added files of the index being
    committed (`git diff --cached --diff-filter=A`), keeps the work-result documents, reads the journal files from that
    same index (HEAD's records plus staged ones; one `git cat-file --batch`), and refuses with the list of unnamed
    documents unless the message has a `No record: <reason>` line (not empty, not in a `#` comment line). An index with
    no journal file passes (no library to name anything).
- `tools/git-hooks/commit-msg` (new, beside `pre-commit`, same absolute-hooks-path wiring): runs the check on `$1`.
- `tools/check-record.test.mjs` (new): the check's tests, real `git commit` through the real hook in a throwaway
  repository. Not in the file list I was given; a test file beside the script, which no other session owns.
- `tools/library-coverage.mjs`: imports the rule from `check-record.mjs` instead of holding its own copy (44 lines
  replaced by an import and one call). First commit of this file (it was untracked).
- `harness-kit/ORCHESTRATION.md`, section 5: one line after the hand-back rule, saying the finishing session records its
  results and what the commit check refuses.

## Test output

`node --test tools/check-record.test.mjs`:

```
✔ the shared rule: which paths are work-result documents
✔ the opt-out line: "No record: <reason>" on a line of its own, not in a comment, not empty
✔ refused: an added report that no record names
✔ refused: an empty opt-out, or one inside a comment line
✔ passes: the same commit with a "No record: <reason>" line
✔ passes: an added report a committed record names; refused: one named only by a superseded record
✔ a record counts only when it is staged in the same commit (or committed before)
✔ passes: files that are not work results
✔ passes: a merge commit, though it brings in a report no record names
✔ passes: a commit outside the main checkout (a linked worktree runs the same hook)
ℹ tests 10  pass 10  fail 0  duration_ms 5048
```

The merge test covers both a conflicted merge finished with `git commit` and one `git merge --no-ff` finishes by
itself; the worktree test commits in a `git worktree add` folder. Both assert the check's own line ("a merge commit:
passes", "outside the main checkout: passes", printed when `CHECK_RECORD_SAY=1`), so they prove the hook ran and took
that branch, not only that the commit went through.

On this repository, with a scratch copy of the index (`GIT_INDEX_FILE`; the shared index was not touched): staging
`research-tree/build/LIBRARY-FIX-STATE.md` was refused in 0.65 s, naming that file; the same with a `No record:` line
passed. With nothing added the check takes 0.15 s.

The measure's output: the version before my edit (copied aside) and after it, run back to back on the same state, three
times (the last after my final edit): stdout byte-identical, the `--list` file byte-identical, the `--json` file
identical once its `measured` time is removed. Against `docs/program/library-coverage-2026-12-04/before.json` itself the
output cannot be byte-identical, because that file carries the time it was measured and the repository has changed
since: comparing every row, the only differences are two documents written after it (`LIBRARY-COVERAGE-STATE.md`,
`LIBRARY-FIX-STATE.md`, both unrecorded) and the commit 5c1ddc15 (linked); the record counts are the same.

## What the check cannot see

- `git commit --no-verify`.
- A result written into an existing file (a state file updated in place): only added files are looked at.
- Whether a record holds what the document concluded or only names it (the same upper bound as the measure).
- Documents an amended commit had added before the amend (the check compares the index with HEAD, which is then the
  commit being amended).
- Commits git makes without the commit-msg hook: rebase, cherry-pick and revert when no editor opens.
- A document moved to a new path (git sees a rename, not an addition; the measure's `git log` does the same).
- A copy rule narrower than the measure's: the check counts byte-identical copies in the index; the measure also counts
  untracked copies on disk.
- `KIND` matches inside words: 9 of the 222 documents the measure counts match only inside a word; the clearly unwanted
  ones are names with "research" (matched by ARCH, for example `docs/program/monitor/UX-RESEARCH.md`) and "planview"
  (matched by PLAN, `research-tree/build/rust-handback/l2-fix-planview-*.md`). Such a document asks for a record or a
  `No record:` line it should not need. Tightening `KIND` changes the measure's output, so I left it; it is now one place
  to change for both.

## For the coordinator

- The check is live in the shared checkout since the hook file was written (core.hooksPath points at the folder), not
  only after my commit. A note for the sibling sessions is in the shared notes folder (`D-record-check-is-live.md`).
- Your two state files above are named by no record: a commit adding them needs a record that names them, staged with
  them, or a `No record:` line.
- Tokens: not metered by me; an estimate from the window is about 1.5 M of the 5 M limit.

## README notes

For session G to put into `library/README.md`:

- Rule 4 ("A record is written when the thing becomes true, by whoever found it") is now enforced for documents: a commit
  in the main checkout that adds a work-result document no current record names is refused unless its message has a line
  `No record: <reason>`. Records staged in the same commit count. Merge commits and commits in other worktrees pass.
  What enforces it: `tools/git-hooks/commit-msg` running `tools/check-record.mjs`; tests: `node --test
  tools/check-record.test.mjs`.
- What a work-result document is: a `.md` whose name holds one of STATE, REPORT, HANDBACK, RESULT(S), DONE, VERDICT, PLAN,
  DESIGN, HYPOTHESIS, JUDGE, SUMMARY, FINDINGS, CONCLUSION, DECISION, ARCH, RETRACTED, OWNER, PROPOSAL, NEXT,
  WHAT-IS-LEFT, START-HERE, ORCHESTRATION; not under `library/`, `recovered/`, `migration/`, `docs/program/evidence/`, a
  `teaching/`, `old/` or `target/` folder; not a brief, a `.notes.md` or a README. "Named" means a current record's line
  holds its path, its folder and name, or its name when no other file has that name, as `lookup.sh` searches. The rule
  lives once, in `tools/check-record.mjs`, and `tools/library-coverage.mjs` imports it.
- For "What enforces these rules": the blind spots listed above (`--no-verify`, edits to existing files, amend, rebase
  and cherry-pick, renames, whether the record holds the conclusion).

done
