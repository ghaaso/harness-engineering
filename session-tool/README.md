# The session tool

Its purpose: show the owner his running sessions. Work on it stopped on 13 December 2026 and was handed over
(`handover/research-handover-2026-12-13/README.md`); the owner's review of 7 December found it not useful as built.

| Folder | What is in it | Where it was before 19 December 2026 |
|---|---|---|
| `rust/` | the Rust workspace (the program, its crates, the app) | `docs/program/monitor/round9/rust/` |
| `tool/` | the JavaScript tool the Rust one was moved from | `docs/program/monitor/round9/tool/` |
| `migration/` | the move to Rust: its plan, requirements, failure modes and `checks/` | `docs/program/monitor/round9/migration/` |
| `src/`, `first-page-poc/`, `finish-shots/`, the files beside this one | round 9's approved picture (`index.html`, `level*.html`), its briefs and the owner's feedback | `docs/program/monitor/round9/` |
| `results/` | hand-backs and unit results: the Rust move, the screens, the repair of 7 to 10 December, the first page | `research-tree/build/rust-handback/`, `tool-screens/`, `tool-repair/`, `units/first-page/` |
| `rounds/` | the state files and plans of its rounds, the plan rows (`rust-plan/`); `briefs/` | `research-tree/build/` |
| `review/` | the reviews of 7 and 8 December: trial, language, picture, the owner's findings, an assistant inside the tool | `docs/program/session-tool-*/` |
| `earlier-rounds/` | rounds 1 to 8 of the monitor and the session map of November | `docs/program/monitor/`, `docs/program/agent-session-map/` |

Three things to know before working here:

- **The files still name the old folder.** The Rust sources, the checks and the JavaScript tool name
  `docs/program/monitor/round9` in about 95 files (their own place, as tests and checks spell it). They were moved,
  not edited: the checks were failing before the move and were not run after it. They have to be pointed at
  `session-tool/` before the checks can run from here.
- **The newest code is not on this line.** The repair of 7 to 10 December (135 commits) is on the local line `build`,
  saved under the tag `archive/session-tool-repair-2026-12-10`, with the old layout. Folding it in is a merge across
  this move; point the paths once, after that merge.
- **The commit gate does not see this folder.** `.claude/hooks/migration-gate.mjs` reads the old folder. It holds a
  merge from a line with the old layout; it does not hold a commit made here (`docs/ENFORCEMENT-TABLE.md`, the note
  at its top). The Rust build folders outside the repository were not touched.
