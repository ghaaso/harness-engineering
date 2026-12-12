# Brief: repair the record library at its causes (builder)

The owner's words, which outrank this brief: "measurement shows the lookup library encompasses only 10 percent of the
work we've done, investigate and fix the library, have a helper session help you out".

Deliverable: tools/board.mjs, tools/check-records.mjs, tools/git-hooks/commit-msg, tools/library-rules.mjs, the changes
below to tools/journal.mjs, tools/library-coverage.mjs, .claude/hooks/library-start.mjs, harness-kit/ORCHESTRATION.md,
library/README.md and library/INDEX.md, each with tests that pass; then BUILD-DONE.md in
docs/program/library-coverage-2026-12-04/, whose last line is `DONE build`.
token limit 12 M (expected about 8 M, basis r57-0173)

## What was measured and why (read research-tree/build/LIBRARY-COVERAGE-STATE.md, sections "The measurement" and "Causes")
1. Nothing turns finished work into records: work since 2026-11-24 ended in state files and reports, and the records
   written were nearly all the owner's rulings.
2. The board `library/INDEX.md` is rebuilt only by hand; nobody did it after 2026-11-24, so 172 of 177 newer records
   are not on it and nine journal files are missing from its directory.
3. Three days of journal files were never committed; sessions in other worktrees cannot see them.
Read also: `library/README.md` (all), `tools/journal.mjs` and `tools/journal-rules.mjs` (how records are added and
checked), `tools/library-coverage.mjs` (the measure), `tools/git-hooks/pre-commit`, `.claude/hooks/library-start.mjs`,
the "Journal files" section of `library/INDEX.md`.

## Build
1. `tools/library-rules.mjs`: move into it, unchanged, what decides that a file is a work-result document (`OUT`,
   `KIND`, `NOT_RESULT`) and the test "a current record names this path" (`recorded`: full path, folder and name, or a
   name no other file in the repository has; superseded records excluded; `R:` and `E:` written out). Make
   `tools/library-coverage.mjs` import them. Its output must not change: run it before and after the move and compare
   the three lines (they read 87 of 218, 200 of 530, 838 of 1100 before any record is added; if the journal has
   changed meanwhile, compare with the same journal).
2. `tools/board.mjs` (ordinary Node, no packages): rewrites only the part of `library/INDEX.md` between the lines
   `<!-- board.mjs: generated from the journal at each append; do not edit by hand -->` and
   `<!-- end of the generated part -->`, which you place just before `## Known gaps`. That part lists every current
   (not superseded) record whose id does not begin with `x` and that the hand-written part does not name (alone or in a
   run `a-0001 to a-0009` or `a-0001 to 0009`), grouped by journal file and kind, one line per group:
   `` - `<date>/<file>` <kind>: <first id> to <last id> (<n> records; <statuses>). Search: <up to 10 most frequent handles> ``
   then a short table of the journal files the hand-written directory does not list (file, records, first and last
   date, kinds). At most 60 generated lines (merge the smallest groups of a file into one line past that). Idempotent;
   prints what changed; `--check` exits 1 when the generated part is stale. The hand-written part is never changed.
3. `tools/journal.mjs`: after a successful `--append`, stage the journal file(s) it wrote (`git add <file>`) and run
   `tools/board.mjs`; a failure of either is reported and never fails or undoes the append. Add tests to
   `tools/journal.test.mjs`; run the whole file.
4. `tools/check-records.mjs` and `tools/git-hooks/commit-msg` (beside the existing pre-commit, same style, absolute
   hooks path as that file explains): refuse a commit that adds a work-result document (by `library-rules.mjs`) which no
   current record names, counting records staged in the same commit, unless the message has a line
   `No record: <reason>`. It passes at once: merge commits, commits made in a worktree other than the main checkout
   (the Rust move's landing scripts commit there and must not be disturbed), commits adding no such document. The
   refusal names each document and says how to add a record (`node tools/journal.mjs <file> --prefix <p>`, dry run
   then `--append`) or how to opt out. Tests in `tools/check-records.test.mjs`. Note in its header what it cannot see
   (`--no-verify`, a result written into an existing file, whether a record holds the conclusion and not only the name).
5. `.claude/hooks/library-start.mjs`: one more line in the start text: when work ends, its results go into records
   through `node tools/journal.mjs`; a commit adding a result document no record names is refused unless the message
   says `No record: <reason>`. Run its test file if it has one and `node .claude/hooks/selftest.mjs`.
6. `harness-kit/ORCHESTRATION.md`: after "Helpers hand back through a file whose done line is written last", the same
   rule in one line. `library/README.md`: "The board" (hand-written part by the top session, generated part by
   board.mjs at each append), "What enforces these rules" (the new check), "Not done yet" (the script now exists).
   `library/INDEX.md`: insert the markers and run board.mjs once; change nothing else in it.

## Rules
- Do not edit journal lines or archived evidence (the hooks refuse it). Add no records. No commits, no pushes.
- Do not touch `docs/program/monitor/round9/` or `C:/rust-work`: another session's work.
- One targeted check per part (its tests); no review round. Hand back in BUILD-DONE.md: what was built, test counts,
  what each part cannot see. Your final message: five lines at most.
