# Brief: the first-page build, the cut units (wave B on), 2026-12-01 night

Skills table: fp1-0003
Design case: build

## His words outrank this brief and every file
Read first, in full: `research-tree/build/FIRST-PAGE-BUILD-STATE.md` section "His words" (follow the orchestration
document, enforced; no Opus where Opus and Sonnet operate the same; maximum parallelism, 2 to 3 hours; "without damaging
anything"); `docs/program/monitor/round9/first-page-poc/OWNER-WORDS-2026-12-01-EVENING.md`;
`research-tree/build/briefs/TOOL-REVIEW-2026-12-01.md` (his ten points; point 10, truth, outranks the rest).

## You are one cut unit
Your prompt names your unit `fp-<letter><n>`. Read, and only these:
1. Your row: `research-tree/build/rust-plan/<unit>.json` (files you may write, tests, oracle, needs, SRS and FM rows,
   skills, lane). Write only the files your row lists, plus your hand-back.
2. The cut's table, for where you sit: `C:/rust-work/units/fp-F0/_cut/README.md` (reader, picture, controls, History
   units) or `C:/rust-work/units/fp-F1a/_cut/README.md` (baselines and page-check units).
3. In `research-tree/build/FIRST-PAGE-ORCH.md`: section (a), the lines about your files only; section (c), your parent
   unit's row (F1b, F2, F3, F4 or F5).
4. The PLAN.md step your row's `plan_rows` names (`docs/program/monitor/round9/migration/PLAN.md`), and the rows of
   `SRS.md` and `FAILURE-MODES.md` (same folder) your row names, searched by id.
5. Your skill files by letter, paths as `RUST-PHASE-A.md` "Common" gives them.
6. For screen work (picture, controls, History): the approved picture `docs/program/monitor/round9/first-page-poc/
   first-page-v3-approved.png` and its `page.html`; build with real screenshots (headless Edge, 1870 x 1050 and
   800 x 600, a profile of your own) and look at them before you hand back.

Everything else is as `research-tree/build/briefs/FIRST-PAGE-WAVE-A.md`, its paragraphs "The orchestration document"
and "Your copy" (with `RUST-PHASE-A.md` "Common"): your copy `C:/rust-work/units/<unit>` made with
`harness-kit/rust/target/release/kit-unit.exe start <unit>` if absent; cargo through the lane, offline,
`CARGO_BUILD_JOBS=4`; clippy after a clean check, from the first compile; the bans in `.rs`; no git commit outside your
copy, no stash, reset, merge; no download; a hook refusal is never worked round (stop that line, quote it in the
hand-back). Target folder: the one your row names in `target`, else the one the cut's README gives your unit; never a
new one (the disk is near full). End with your work committed in your copy, your own tests passing there, the file
`C:/rust-work/units/_ready/<unit>`, then the hand-back `research-tree/build/rust-handback/<unit>.md` (under 150 words,
tokens from `node research-tree/build/tools/tokens-self.mjs "<your description>"`), and return its text. At your token
limit: stop and write the hand-back with what is left.

## Landing order (the lander lands in the order ready files appear; the coordinator keeps this order through you)
The cut's README says some units land after others: P2, P3, P4 after P1; every picture, control and History unit (P, C,
H) after fp-B2 and fp-B3 (the remade baselines and oracle files); C1b after R6b; and your row's `oracle` may name more
("Lands after ..."). Build and test what you can on the skeleton first. Before you write your ready file, each unit you
land after must be in `C:/rust-work/units/_landed/` (wait in calls under 240 s, `sleep 30` steps). Then take them into
your copy with `git -C C:/rust-work/units/<unit> merge --no-edit build` (allowed here only for this: into your copy's own
branch, never into `build`), rerun your tests, commit, and write the ready file. If you wait more than 40 minutes, write
the hand-back with what is done and say what you wait on.

## Notes for single units
- fp-B1, fp-B2: freezing the oracle and the new l2-sets.json in `C:/rust-work/oracle/` is not yours (U3): write the
  `oracle.sha256` lines in your copy and put the one freezing command in your hand-back; the coordinator runs it.
  fp-B2 changes `baseline.json`: its changes carry "owner: fp1-0011".
- fp-B4: also register C-090 (`check` from `checks/truth.mjs`, landed by fp-F1a) in `checks/run.mjs`.
- fp-B1: the first-page fixture is `C:/rust-work/fixtures/20261201T1802Z-fp` (made by fp-F1a).
