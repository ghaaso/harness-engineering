# Library round 2: what every session reads and keeps (top session e3838c4f, 2026-12-04)

The owner's words, which outrank this brief and your own: `research-tree/build/LIBRARY-FIX-STATE.md` lines 3 to 7, and
`library/AUDIT-2-2026-12-04.md` lines 3 to 7 ("after the fixes are done have a fable max auditor audit the library").
His approval of this round and its cap of 115 M tokens: the same state file, the end of section "Round 2".

## Read first

1. `research-tree/build/LIBRARY-FIX-STATE.md`, section "Round 2": your row (name, issues, files you own, model, limit),
   and the fixed forms every brief shares (the `closes` field, the reader prefixes, `library/working-folders.txt`).
2. `library/AUDIT-2-2026-12-04.md`: "The measurement", "What holds", "The issues at a glance", and your issues'
   sections in full. The audit's scripts are in `docs/program/library-coverage-2026-12-04/audit-2/` (read-only; run
   from the repository root with `node`).
3. `library/README.md`, then the files you own.

## Rules

- You work in the shared checkout on `bilal/build`, side by side with other sessions. Edit only the files your row
  owns. A change you need in a file someone else owns goes into your hand-back under "Notes for others", with the
  file and the exact change. README changes go under "README notes" (R9 applies them; `library/README.md` is R9's).
- Records only through `node tools/journal.mjs` (dry run first, then `--append`); never write under `library/journal/`
  any other way. Archived evidence is never edited. Rulings and adjudications are the top session's: draft them.
- Commit only your own files, by explicit paths: `git commit -F <message file> -- <paths>`. Never push, never reset,
  never switch branches. Author Muhammad Bilal; end each message with
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. The commit check wants a record id in the message, or a
  line `No record: <reason>`.
- Tests: run the tests of the files you change, and the audit's "Check" line for your issues once. No review rounds,
  no second opinion, no page for the owner.
- No question to the owner. If a decision blocks you, take the form the audit's "Fixed looks like" gives; if it gives
  none, write the block in the hand-back and stop.
- Tokens: count yourself after every step with
  `node research-tree/build/library-fix/count-tokens.mjs "Your name: <your name>."` (the exact line of your prompt,
  in quotes; a bare name also matches other sessions that list it). At 90 % of your
  limit write the hand-back and stop, the work unfinished listed in it. Helpers you start count inside your total; a
  helper's prompt states its own line `token limit N M (expected about E M, basis <record id>)`.

## Hand-back

`research-tree/build/library-fix/round2/<your name>.md`: what changed and why, the commits, each check with its
result, the counted tokens, "README notes", "Notes for others", what is left. Last line `done`, or `stopped: <why>`.
