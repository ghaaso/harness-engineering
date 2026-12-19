Session 9842d848
Cap 50 M tokens (the owner's answer to the "cap:" question, 2026-12-19: "Yes, cap 50 M"; the figure counts the 31 M this session had used since 17 December)

# Repository clean-up and layout: state

The record is `docs/repo-layout-2026-12-17/PROPOSAL.md`. Section 8 is the log of what was done, step by step, with the
owner's words for each; section 9 is where things stand and what is recommended. Read those two first. This file
holds what the gates read (the two lines above) and the short state.

Deliverable: docs/repo-layout-2026-12-17/sort/SORTED.tsv

## Where it stands (2026-12-19)

- Deleted: 601 pictures, logs and root strays; the kit's v2 and v3 design folders (copies). `docs/MOVED.tsv` lists
  each with the command that reads it from the tag `archive/before-tidy-2026-12-17`.
- Put back: 820 data files the first deletion took (some were raw experiment data).
- Live: the new `README.md` and `CLAUDE.md`.
- Sorted by reading, nothing deleted: the 2,330 files left on the lists. Data of results 1,040, reports of results
  369, code 438, process papers 481, unsure 2; 149 copies in use. `sort/SORTED.tsv`, `sort/GROUPS.tsv`.
- Recommended and put to the owner: stop deleting; leave the folder moves until the next build round.

## How the sort was run

Scripts in `docs/repo-layout-2026-12-17/`: `make-sort-batches.mjs` (copies by hash, what is left to read),
`make-sort-digests.mjs` (sets and one digest per area), `join-sort.mjs` (coverage, the joined list; with `--extract`
the input of the second reading). Briefs in its `briefs/`. Twelve readers (kind read, Sonnet, the lean helper type),
all started in the foreground in two waves of eight and four, the meter read before each wave (10 % of the week
both times).

Tokens, counted once per message id as the fan-out gate counts: the twelve readers 2.15 M (0.11 to 0.27 M each); the
session and its helpers 36.5 M when the join ran.
