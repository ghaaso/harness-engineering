Session 9842d848
Cap 50 M tokens (the owner's answer to the "cap:" question, 2026-12-19: "Yes, cap 50 M"; the figure counts the 31 M this session had used since 17 December)

# Repository clean-up and folder layout: state (written 2026-12-19 for a fresh session)

The two lines above are what the fan-out gate reads. They belong to the sort of 19 December, which is finished; about
41 M of that cap is used. **A new piece of work gets its own state file with its own session line and a new cap from
the owner. Do not add a session line to this file.**

Read this file, then `docs/repo-layout-2026-12-17/PROPOSAL.md` sections 8 (the log, with the owner's words for each
step) and 9 (where things stand). Sections 3 and 7 of that file are the proposal as first written; 8 and 9 are the
later word.

## Is the folder organisation finished? No.

The owner asked on 2026-12-19: "folder organization is fully optimized? if yes update state doc so i can clearr the
convo". The answer given: no. This file was brought up to date anyway so that he can clear the conversation.

**Done:**

- The root: 12 loose files down to 7 (`CLAUDE.md`, `README.md`, `AGENTS.md`, `OWNERS.json`, `NOTES.md`, two git
  files); the stray folders `shots/`, `_cut/` and the kit's `harness-kit-v2/`, `harness-kit-v3/` are gone.
- The entry documents: a new `README.md` (the five parts and where each one's state is written) and a new `CLAUDE.md`
  with a ten-line map in place of the lists of November documents. Both read and approved by him.
- `docs/MOVED.tsv`: every deleted path, with the command that reads it from the tag.
- A proposed layout, one folder per part (`PROPOSAL.md` section 4), and the reasons for each change (section 5).

**Not done: the layout itself.** Every file is where it was. The four problems the proposal named still stand:
`research-tree/build/` holds the work of four parts (about 8,000 files, 80 state files side by side); the session
tool's source is under `docs/program/monitor/round9/`; the kit is in five places; live documents and archive are
mixed under `docs/program/`.

## The open decision (the owner's; asked 2026-12-19, not answered)

Recommended to him: leave the folders until the next build round starts from this PC. Reasons (`PROPOSAL.md`
section 9): 26 of the 38 hook files name `research-tree/build`, 8 name the session tool's folder, and a hook is
invariant-sensitive code with tests; the hand-over of 13 December, which the teammate works from, names 617 paths
under `research-tree/build/units`; no build round runs from this PC now. Estimated, not measured: 40 to 70 M tokens.

**Do not start the move on this file's word. It needs his word for it, and a cap.** If he says go, the order is:

1. No hook changes. `harness-kit-final/` into the kit as `harness-kit/design/` (5 files; about 27 documents name the
   old path: rows in `docs/MOVED.tsv`, and the map lines in `CLAUDE.md` and `README.md`). Root `NOTES.md` (a fetch
   record of the model build) to the model build's folder.
2. With hook changes, by an Opus builder (kind build-invariant, the tier routes), each hook's tests run before and
   after: `research-tree/build/` split into `rounds/` (a round in flight) and each part's own results folder;
   `docs/program/hypotheses/` and `learning/` to their parts (2 hook files each). With it: the hand-over's
   `make-records.mjs` and index, and a row in `docs/MOVED.tsv` for every moved path (journal lines are never edited).
3. Blocked until its own check passes: the session tool out of `docs/`. Its gate refuses any commit that touches its
   Rust or migration folders while its level check fails; that folder has uncommitted changes of other sessions; and
   its repair of 7 to 10 December (135 commits) is on the local line `build`, saved under the tag
   `archive/session-tool-repair-2026-12-10`, not in `bilal/build`.

Checks for any step: the 22 test files (`.claude/hooks/selftest.mjs`, `.claude/hooks/*.test.mjs`, `tools/*.test.mjs`,
`harness-kit/tokens.test.mjs`), compared before and after. Four were failing before this work began and still are:
selftest (243 passed, 2 failed), count-gate (1 failed), migration-gate (112 passed, 1 failed), journal (69 passed, 1
failed). Nobody has looked into them.

## The clean-up by deletion: finished

- Deleted and pushed: 601 pictures, logs and root strays (47.4 MB); the 9 files of the kit's v2 and v3 design folders
  (copies; the same bytes are kept elsewhere). Kit v1, `harness-kit/`, is the working set-up and stays.
- Put back: 820 data files the first deletion took. Some were raw experiment data.
- Sorted by reading on 19 December, nothing deleted: the 2,330 files left on the lists. Data of results 1,040,
  reports of results 369, code 438, process papers 481, unsure 2; 149 copies whose twin is in use; the protocol
  model's 5,531 result files are data of a result. `docs/repo-layout-2026-12-17/sort/SORTED.tsv` (a row a file),
  `sort/GROUPS.tsv` (by area and kind). The letters rest on names and first lines: good enough to keep on, not to
  delete on.
- Recommended to him: stop deleting. The 481 process papers are under 1 % of the size and some are an experiment's
  own method.
- The archive (9,196 files, 431.9 MB) is untouched and stays: rule 1, and sessions open it when a record cites it.

Save points, on GitHub: `archive/before-tidy-2026-12-17` (the state before any deletion),
`archive/session-tool-repair-2026-12-10`.

## Rules this work taught (records r58-1020, r58-0609, r58-0303, r58-0125)

- His ruling of 18 December: "keep the useful info and the experiments and their results cuz they're valuable
  research work".
- "Nothing names this path" clears only pictures and logs. A data file or a document is read before it is called
  stale: raw data is read through its folder, so nothing names it.
- Before calling output re-creatable, read what writes it, what a run costs and whether the files hold clock fields.
- Two files with the same bytes are not one to delete: find which side is in use (119 of the 149 copies are model
  source that the session tree's tester also holds as test material).
- No deletion or move without his yes for that step, said after he was told plainly what it does.

## Small things still open

- 246 local branches besides `bilal/build` and `main`. `build` is under a tag; `u/fp-F1a` (2 commits) and `u/tr-U6`
  (1) are in no pushed line and under no tag: tag them before any branch is deleted.
- `AGENTS.md` (says what rules 1 and 2 say; left because other agent tools read a file of that name) and
  `research-tree/START-HERE.md` (last changed 19 November).
- `work/tree.json`, committed from this PC on 13 December into the teammate's folder. Left; he was told.
- Two files the readers could not place: `research-tree/build/apply/WEEKEND.md`, `research-tree/build/page/top8-enforcement.html`.

## Told to the owner, his to decide, nothing done

- The replays' data files hold task titles and session ids taken from the session logs of his other projects, and by
  one reader's report copies of clinic report text. In this public repository since November.
- The data release `recovery-2026-11-15` (8 files, about 3.2 GB) is public because the repository is.

## How the sort was run (for anyone repeating it)

Scripts in `docs/repo-layout-2026-12-17/`: `count-pointers.mjs`, `classify.mjs`, `who-points.mjs` (the first lists);
`recheck-step1.mjs`; `make-sort-batches.mjs`, `make-sort-digests.mjs`, `join-sort.mjs` (the sort); briefs in its
`briefs/`. Twelve readers (kind read, Sonnet, the lean helper type) in two foreground waves, the meter read in the
message before each wave. Their cost, counted once per message id: 0.11 to 0.27 M tokens each, 2.15 M in all.

Tripwires met: a shell command that writes anything and names a hypothesis document or the gated model root is
refused by the hypothesis gate; a shell command that names the journal and writes through a variable path is refused
by the record guard; the owner-report check can be run dry on a page, a closing box or a last message by piping a
hook input to `.claude/hooks/owner-report.mjs`.
