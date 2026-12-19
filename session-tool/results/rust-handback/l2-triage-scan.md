# l2-triage-scan: level 2 gate, source scans and lint (step 2.4)

From `C:/rust-work/units/l2-gate/.../checks/L2-GATE-RESULT.md` and `runs/last-level2.json` (gate copy 728e877a), diagnosed
at build's tip `C:/rust-work/units/_landing` (e43b8827, read only). Counts re-made with the check's own rules (git diff from
the base plus untracked files; grep of every `.rs` under the workspace) give the gate's figures exactly (17, 13, 5); FM-09 has
250 at the tip against 225 at the gate (level 3 landed since).

**Answer first.** Of the eight, two are code faults (FM-04.grep, part of FM-base.fmt), one row: `l2-fix-planview-lint`.
The other six are not faults of the code: the checks count files and words outside what their FAILURE-MODES rows name, from
a base before the workspace existed, and the two lists or limits involved are the top's to set. No check was edited.

## Per id

| Id | Gate value | Cause at the tip | Verdict |
|---|---|---|---|
| FM-base.fmt | exit 1 | rustfmt reformats `glue/tests/planview.rs` at 89 and 97 (pv-view-4's, landed; the gate's first error line is from its context), and `crates/picture/src/logic/jump.rs` (14), `logic/mod.rs` (1), `crates/server/src/settings.rs` (3). `app/src-tauri/src/main.rs` is clean now. | planview.rs: row `l2-fix-planview-lint`; the rest is `l1-fix-base-lint` (running) |
| FM-04.grep | 1 match | `crates/picture/src/planview/draw.rs:1336 let lh = (size * 1.3).round();`: f64::round outside `js.rs`. Breaks the row as written; no value changes (size is positive). | row `l2-fix-planview-lint` |
| FM-02.allow | 17 added lines | 0 attributes added: no `#[allow(`, `#[expect(` or `#[ignore` in any `.rs`. The 17: 7 in `crates/hooks/src/hooks/migration_gate/rules/words.txt` (level 3: the hook's list of the words it refuses), 7 in `crates/reader/oracle/plan/fixture/*.jsonl` (frozen transcripts, oracle data), 3 iterator or method `.skip(` in Rust (`picture/src/logic/views.rs:276 .split(':').skip(1)`, `reader/src/lines.rs:164 diag.skip(...)`, `reader/src/main.rs:30 args().skip(1)`). | scope: for the top |
| FM-03.grep | 13 added lines | 0 in any `.rs`. 10 in `words.txt` (same list), 3 in the fixture transcripts. | scope: for the top |
| FM-25.grep | 5 added lines | No `unsafe` code (`unsafe_code = "forbid"` holds, FM-base.clippy and .lints pass). The 5: `crates/server/src/app.rs:37-39`, the content policy and its doc comment, which must hold `'wasm-unsafe-eval'` for FM-20.csp; `glue/js/glue.js:6` (a comment about it); one fixture transcript line. | scope: for the top |
| FM-09.grep | 225 (250 at tip) | 197 in `crates/hooks` (level 3), 33 picture, 11 reader, 3 server, 6 glue. Almost all are names of `.mjs` files in comments, test data, the hooks' guarded paths and the reader's import-extension list (`reader/src/measure.rs:364`, needed to measure a repository). Two start node: `crates/hooks/src/hooks/migration_gate/shell/git.rs:481` (the Rust migration hook runs `checks/run.mjs` at commit, as the hook's own rule requires) and `glue/tests/planview.rs:241` (a cargo test running the JavaScript judge `pv-plan.mjs`, FM-01's "expected values from JavaScript"). Neither is the program doing its work in JavaScript. | scope: for the top |
| FM-16.allow | 1 unlisted (wasm-bindgen); build exit 0 | `glue/Cargo.toml:21 wasm-bindgen = "=0.2.130"`, the crate PLAN row 2.3 builds on and FM-17.wbg pins to the installed CLI (SKILLS.md item 9). `checks/crates-allow.txt` never got its line. | list: for the top (FM-16 rule: the coordinator adds the line with the version and the date its docs.rs page was read) |
| FM-26.size | page 1,570,169 bytes | The check writes the sizes to `budgets.json` itself; it fails on the 500,000-byte cap. The gate measured the tool page `build.rs` wrote (395,487); the committed glue page is 300,361 (247,629 of it the embedded replay data), so the tip's front is 300,361 + 15,967 + 1,158,715 = 1,475,043. The Wasm alone is over the cap: 1,158,715 at the default opt-level; l2-glue-2 measured 675,832 at opt-level z without wasm-opt. A builder cannot reach 500,000: `[profile.*]` is protected (FM-02) and wasm-opt is an install. | scope and limit: for the top |

## For the top

1. **FM-02.allow, FM-03.grep, FM-25.grep scan every file, not `RW/**/*.rs`.** FAILURE-MODES.md FM-02 and FM-03 say
   "added lines in `RW/**/*.rs`"; `fm.mjs` `addedIn` (lines 33-38) diffs `-- rel(RW)` and reads every untracked file with no
   `.rs` filter. With a `.rs` filter, FM-03 is 0 and FM-25 is 3 (app.rs). 
2. **Which base.** `targets.json` `"base": "11288a0c"` (PA2 and PC2, the pilot pin) holds no file under `rust/`
   (`git ls-tree` gives 0), so the whole workspace counts as added: phase A, level 1, level 2 and level 3's landings
   (`words.txt` is level 3's). FAILURE-MODES.md: "BASE = the commit the step started from". Since levels 2 and 3 land on the
   same `build`, any later base still counts level 3 lines landed after it; only a path or level scope separates them.
3. **What the allow list is for.** `checks/allow-list.txt` does not exist. FM-02's row names it as the place for a line
   that matches but is not a weakening (protected, CK/**: the plan's, never a builder's). Lines it would need: the three
   Rust `.skip(` lines, `'wasm-unsafe-eval'` (FM-20 requires the word FM-25 forbids), and the hooks' `words.txt` if non-`.rs`
   files stay in scope.
4. **FM-09.grep's scope.** As FAILURE-MODES.md writes it (levels all, `RW/**/*.rs`, no path split by level), `crates/hooks`
   is in level 2's scope: the check matches the row. Out of scope it would still fail (53 matches outside hooks). The row's
   pattern `\.mjs\b` counts names, not calls; the two `Command::new("node")` are the hook running the floor check and a test
   running FM-01's JavaScript judge. Only a change of the row or the allow list clears it; renaming comments to dodge it
   would hide, not repair.
5. **FM-26.size's cap.** SRS R-047 sets 500,000 bytes for "any page file meant for the app's own browser pane"; facts
   F1-F3.md finds no source for the figure and no size limit for the pane. FM-26.size sums the window's whole `front/`
   folder; C-045 (same floor, held) checks only the installed size and no pane page. The program's page shows in its own
   window, not the pane. Whether the window's page is a pane page, and so whether 500,000 applies, is the top's (SRS and
   FAILURE-MODES are owner records). If it applies, the levers are the protected profile (opt-level z) and wasm-opt (an
   install); `wasm-bindgen --remove-name-section` (also C-047 e) belongs to `front/wasm/`, held by l2-fix-glue-page.
6. **FM-16.allow:** a line `wasm-bindgen  glue: the Wasm boundary (=0.2.130, pinned to the CLI, FM-17.wbg)` in
   `crates-allow.txt`, written by the coordinator.

## Rows written

- `research-tree/build/rust-plan/l2-fix-planview-lint.json`: build, Sonnet; needs base, l2-gate; 0.8 M expected, limit
  1.04 M (hc1-0110); files `crates/picture/src/planview/draw.rs`, `glue/tests/planview.rs` (no overlap with l1-fix-base-lint,
  l1-fix-window-net-2, l2-fix-glue-page, build.rs or front/).
