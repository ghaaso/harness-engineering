# Harness engineering

Research on agent harnesses: how to make AI coding agents cheaper, faster and more right than one plain Claude Code
session. Two people work here; `OWNERS.json` says who has what. The repository is public.

It began on 15 November 2026 as an extraction of the harness research from the FixFlow product repository. That
extraction is kept unchanged as the archive (below). The work since then is in the parts.

## The parts

| Part | What it is for | Where | Where its state is written |
|---|---|---|---|
| The kit | Speed: one coding job cut into pieces that are done side by side | `harness-kit/`; the final design, not built, in `harness-kit/design/final/` | `harness-kit/RESULTS.md`, `harness-kit/CURRENT-FACTS.md` |
| The session tree | Quality: keeping a session's output good as its window fills | `session-tree/` (`tester/` is its tester) | `handover/research-handover-2026-12-13/` |
| The session tool | Shows the owner his running sessions | `session-tool/` (`rust/`, `tool/`, `migration/`) | the same hand-over |
| The file-prediction model, graphs and embeddings | Which files a task will need | `file-model/` (`model2/`, `design/`) | `handover/model-build-2026-12-02/` |
| The research tree | A tree of research sessions run under a protocol | `research-tree/` (`tcb/`, `model/`, `tools/`) | `research-tree/PROTOCOL.md` |

Every part has the same three folders beside its code: `design/` (its hypotheses and designs), `results/` (a folder
for each unit or experiment) and `rounds/` (the state files, plans and briefs of its finished rounds). The record
book's own repair and audits are under `library/` in the same way.

The newest account of what was tried and what was found, for the kit, the session tree and the session tool:
`handover/research-handover-2026-12-13/README.md`. Read it before citing a result. It was written on 13 December and
names the paths of that day; `node tools/moved.mjs <path>` gives a path's place today.

Shared: `rounds/` (the round in flight, whatever the part: its state file, briefs and units; the hooks read it there),
`library/` (the record book), `tools/`, `handover/`, and `docs/` (the method rules, the research direction, what was
learnt in `docs/learning/`, the table of what enforces each rule). This layout was carried out on 19 December 2026;
how, and what it moved: `docs/repo-layout-2026-12-17/`.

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
- **A file that is gone or moved.** `node tools/moved.mjs <path>` gives its place today, or the command that reads a
  deleted file from a tag. It reads `docs/MOVED.tsv`, the list of every path deleted or moved in December 2026.
- **Rules for sessions.** `CLAUDE.md`.
