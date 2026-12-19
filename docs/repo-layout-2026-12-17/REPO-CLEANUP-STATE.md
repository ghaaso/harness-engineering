# Repository clean-up and folder layout: state (2026-12-19, after the layout was carried out)

This file was `research-tree/build/REPO-CLEANUP-STATE.md`. Its first two lines named the session and the cap of the
sort of 19 December for the fan-out gate; that work is finished and the lines are gone (the earlier text of this file:
`git show archive/before-layout-2026-12-19:research-tree/build/REPO-CLEANUP-STATE.md`).

## Is the folder organisation finished? Yes, with the three things listed under "Left as they were".

The owner's words, 2026-12-19, to the open question of this file (leave the folders until the next build round,
because the hooks and the teammate's hand-over name those paths):

> ok so the teammate will be working on it  but we dont care i want the folder organization to be optimized the wider
> harness will have to be deactivated idc

Carried out the same day, by one session and no helpers.

## What is where now

One folder a part; in each, its code, `design/`, `results/`, `rounds/`. The map is in `CLAUDE.md` ("Where things
are") and `README.md`; each new part folder has a `README.md` that says where its content was before.

| Before | Now |
|---|---|
| `research-tree/build/` (8,151 files: every round's papers) | gone; each unit, brief, state file and work folder is in its part: `harness-kit/`, `session-tree/`, `session-tool/`, `file-model/`, `research-tree/`, `library/`, each under `results/` or `rounds/` |
| `docs/program/monitor/round9/` (the session tool's source) | `session-tool/` (`rust/`, `tool/`, `migration/` side by side as before) |
| `docs/program/monitor/` (rounds 1 to 8), `docs/program/session-tool-*/` | `session-tool/earlier-rounds/`, `session-tool/review/` |
| `docs/program/hypotheses/` | each part's `design/` |
| `docs/program/learning/` | `docs/learning/` |
| `harness-kit-final/`, the kit's current-facts file | `harness-kit/design/final/`, `harness-kit/CURRENT-FACTS.md` |
| the method rules, the research direction, the what-is-left list, the enforcement table | `docs/` |
| the protocol of the research tree | `research-tree/PROTOCOL.md` (version 1: `PROTOCOL-v1.md`) |
| the round in flight | `rounds/` (today only `WIDTHS.md`) |

`docs/program/` holds only files rule 1 protects. Root folders: the five parts, `library/`, `tools/`, `rounds/`,
`handover/`, `docs/`, the archive (`recovered/`, `case-studies/`, `ops/`, `references/`, `migration/`), `work/`.

## How it was done, and how to check it

- The rules, as a script: `move/make-move-map.mjs`. It gave every file on disk under the old folders its new path and
  refused to go on if a protected file, a journal file or a file of the teammate's would move, if a file had no rule,
  or if two files landed on one path. Lists: `move/MOVE-MAP.tsv` (9,669 rows, a row a file), `move/PLAN.tsv` and
  `move/APPLIED.tsv` (503 operations on tracked files: whole folders where every file below went to one place).
- `move/apply-moves.mjs` carried the plan out with `git mv`. The commit of the moves holds renames only: 9,669
  files, every one with the same bytes, and three ignore patterns.
- Files git does not track went with their folders and are still untracked: the teaching material (now
  `docs/learning/teaching/`), the downloaded papers, the workers' skill copies, the private measurement files named
  in the local exclude file (its lines were repeated for the new paths before anything else was done), and the
  uncommitted papers of the kit's split round of 14 and 15 December (`harness-kit/rounds/KIT-SPLIT-STATE.md`, its
  brief, `harness-kit/results/kit-split/`). Other sessions' uncommitted changes (the kit's facts file, 12 files of
  the session tool's checks) are at the new paths, still uncommitted.
- A path a record cites: `node tools/moved.mjs <path>` (it reads `docs/MOVED.tsv`, which has a row for each of the
  503 operations beside the 610 deleted files). Journal lines, hand-overs and the papers of finished rounds were not
  edited; only the entry documents, the kit's guides, the record book's guide, glossary and board, the method rules,
  the working-folders list, the Mac build workflow and the launch setting were pointed at the new paths
  (`move/repoint.mjs`).
- Save point: the local tag `archive/before-layout-2026-12-19` (the tip before the moves; not pushed).

## The checks (the owner expected them switched off; most were kept working)

The full account is the note at the top of `docs/ENFORCEMENT-TABLE.md`. In short:

- Pointed at the new folders, with each test file giving the same result as before the move: the count gate, the
  fan-out gate, the design gate, the creep gate, the window ceiling, the owner-report check and the plan gate (they
  read `rounds/`), and the hypothesis gate (the parts' `design/` folders, `docs/learning/`).
- Untouched and unaffected: the tier hook, the record guard, the owner guard, the commit check, the record check.
- Left reading the old folders, so not acting here: the session tool's commit gate (it still holds a merge from a
  line with the old layout), the unit gate and the floor gate with `builds.json` (their two builds stopped on 13
  December), and the kit's compiled hook programs (not wired on this PC).
- The 22 test files: the same four fail as before this work began, with the same counts (selftest 243 passed and 2
  failed, count gate 1 failed, migration gate 112 passed and 1 failed, journal 69 passed and 1 failed). The landing
  script's test: 7 of 7 before and after.

## Left as they were

1. **The session tool's own files name its old folder** (about 95 files of its Rust sources, checks and JavaScript
   tool). Not edited: its checks were failing before the move and were not run; its newest code is on the local line
   `build` (tag `archive/session-tool-repair-2026-12-10`), which has the old layout. `session-tool/README.md` says
   what to do first.
2. **The hand-over of 13 December** names 617 paths under the old folders, and its index and `make-records.mjs` with
   them. Not edited (the owner's word above). `node tools/moved.mjs` answers each path.
3. **Papers of finished rounds** (state files, briefs, unit results, hypotheses) name the paths of their day. Not
   edited: a passed hypothesis is void if a byte of it changes.

## Still open from the clean-up (unchanged by the layout)

- 246 local branches besides `bilal/build` and `main`; `u/fp-F1a` (2 commits) and `u/tr-U6` (1) are in no pushed line
  and under no tag: tag them before any branch is deleted.
- `AGENTS.md` and `research-tree/START-HERE.md` (last changed 19 November) are as they were.
- `work/tree.json`, committed from this PC on 13 December into the teammate's folder. Left; the owner was told.
- Told to the owner, his to decide, nothing done: the replays' data files (now under `research-tree/results/replays/`)
  hold task titles and session ids taken from the session logs of his other projects; the data release
  `recovery-2026-11-15` is public because the repository is.
- The four failing test files: nobody has looked into them.

## Rules this work taught (records r58-1020, r58-0609, r58-0303, r58-0125)

- "Nothing names this path" clears only pictures and logs. A data file or a document is read before it is called
  stale.
- Before calling output re-creatable, read what writes it, what a run costs and whether the files hold clock fields.
- Two files with the same bytes are not one to delete: find which side is in use.
- A check that reads a folder is part of that folder's interface: before a move, find every reader (hooks, tests that
  copy real files, the form check that wants every cited record to exist), and keep the old place readable wherever a
  line or a clone still has the old layout.
