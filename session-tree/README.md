# The session tree

Its purpose: keep a session's output good as its context window fills, at the same cost as regular sessions.

| Folder | What is in it | Where it was before 19 December 2026 |
|---|---|---|
| `tester/` | the tester: runner, judge, jobs and their analysis | `research-tree/build/ctree-tester/` |
| `design/` | the hypotheses and their working folders (`CONTEXT-TREE-*`, `TREE-IN-HARNESS-*`) | `docs/program/hypotheses/` |
| `results/` | a folder for each unit: the second design round, the pipeline, the audit of its build and testing | `research-tree/build/units/` |
| `rounds/` | the state files and plans of its finished rounds; `briefs/` | `research-tree/build/`, `research-tree/build/briefs/` |

Start with the newest account, `handover/research-handover-2026-12-13/README.md`, and the audit,
`results/ctree-audit/`. The build bundle of 2 December is `handover/context-tree-build-2026-12-02/`.

The papers here name the paths of their day. `node tools/moved.mjs <old path>` gives a path's place today.
