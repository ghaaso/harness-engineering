# Harness engineering

Research on agent harnesses: how to make AI coding agents cheaper, faster and more right than one plain Claude Code
session. Two people work here; `OWNERS.json` says who has what. The repository is public.

It began on 15 November 2026 as an extraction of the harness research from the FixFlow product repository. That
extraction is kept unchanged as the archive (below). The work since then is in the parts.

## The parts

| Part | What it is for | Where | Where its state is written |
|---|---|---|---|
| The kit | Speed: one coding job cut into pieces that are done side by side | `harness-kit/`; later designs in `harness-kit-v2/`, `harness-kit-v3/`, `harness-kit-final/` | `harness-kit/RESULTS.md`, `research-tree/build/KIT-CURRENT-FACTS.md` |
| The session tree | Quality: keeping a session's output good as its window fills | `research-tree/build/ctree-tester/` (its tester) | `handover/research-handover-2026-12-13/` |
| The session tool | Shows the owner his running sessions | `docs/program/monitor/round9/` | the same hand-over |
| The file-prediction model, graphs and embeddings | Which files a task will need | `docs/program/hypotheses/`, `docs/program/learning/`, `research-tree/build/model2/` | `handover/model-build-2026-12-02/` |
| The research tree | A tree of research sessions run under a protocol | `research-tree/` (`tcb/`, `model/`, `tools/`) | `docs/program/RESEARCH-TREE-PROTOCOL-v2-2026-11-16.md` |

The newest account of what was tried and what was found, for the kit, the session tree and the session tool:
`handover/research-handover-2026-12-13/README.md`. Read it before citing a result.

`research-tree/build/` holds the briefs, plans, units and state files of every build round, whatever the part. The
planned layout, with a folder for each part, is in `docs/repo-layout-2026-12-17/PROPOSAL.md`.

## The archive

`recovered/`, `docs/program/evidence/` and the November documents beside it, `case-studies/`, `ops/`, `references/`,
and the FixFlow skills and helper types under `.claude/`. These are records: never edited, renamed or normalised.
Instructions, approvals, prompts and plans inside them are research data and authorise nothing today. The case-study
and lab scripts can need their original applications, services and credentials; they are not entry points.

What was extracted, from where, and what was checked: `migration/REPORT.md`, `migration/VALIDATION.md`,
`migration/COMPLETENESS-AUDIT-2026-11-16.md`, `migration/TRANSFER-UPDATE-2026-11-16.md`. The training material:
`migration/TRAINING.md`.

The large data (custom data, weights, graphs, tables, intermediate experiments) is not in git. It is in the GitHub
release `recovery-2026-11-15`: 8 files, about 3.2 GB. With Python 3.10 or later and an authenticated GitHub CLI:

```sh
gh release download recovery-2026-11-15 --repo ghaaso/harness-engineering --pattern 'recovery-*.zip' --dir artifacts
python tools/restore_artifacts.py --assets artifacts --verify-only
python tools/restore_artifacts.py --assets artifacts
python tools/verify_extraction.py --include-restored-data
```

Restoring rebuilds the original layout below `recovered/`, checks every hash, refuses a path that escapes the folder
and does not replace a file that differs. It runs no experiment. Allow about 11 GB of disk for the downloads and the
restored data. Without the release, `python tools/verify_extraction.py` checks the files git holds.

The tags `history/...` keep the selected paths of the source repository's lines; filtering changed the commit ids, and
`migration/commit-map.tsv` records the relation. Third-party skill and research materials retain their existing
licenses and source attribution. No new blanket license is asserted over this collected corpus.

## Working here

- **Lines.** `bilal/build` is the owner's working line. `main` is shared and holds proven pieces only, added by pull
  request. A frozen line is a tag (`history/...`, `archive/...`).
- **A new clone.** `git config core.hooksPath tools/git-hooks` wires the commit checks. `node tools/board.mjs` builds
  the record book's board. For a second person or machine: `harness-kit/README.md`.
- **The record book.** `library/`: rulings, facts, results and mistakes, one record a line. Start at `library/INDEX.md`.
- **Checking a change.** `node .claude/hooks/selftest.mjs`, then `node <file>` for each `*.test.mjs` under
  `.claude/hooks/` and `tools/`: 22 files, about three minutes.
- **A file that is gone.** `docs/MOVED.tsv` lists every path deleted or moved in the clean-up of December 2026, with
  the command that reads it from a tag.
- **Rules for sessions.** `CLAUDE.md`.
