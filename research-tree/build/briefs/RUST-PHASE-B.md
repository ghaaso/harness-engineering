# Brief: phase B units of the Rust move (every unit)

Written 2026-11-30 ~18:50 UTC by the top coordinator 12a7542f (RUST-RUN.md sections 3 and 4). His words in
`research-tree/build/briefs/RUST-ALL-LEVELS.md` section 1 outrank this brief; you need not read them unless your row is
unclear. You are one builder of one unit; the unit's row file is your task.

## What to read (only this)
1. Your row: `research-tree/build/rust-plan/<unit>.json` (in the main checkout,
   `C:/Users/User/Documents/projects/harness-engineering`). Its `files`, `tests`, `oracle`, `note` are your task.
2. In `docs/program/monitor/round9/migration/`: the rows of `PLAN.md` your row names; in `SRS.md` and `FAILURE-MODES.md`
   only the ids your row names (search by id).
3. Your skill files by letter, as `SKILLS.md` section 2 gives their paths: R = rust-best-practices (SKILL.md, chapters 4
   and 5; 1 and 2 only when needed), M = the Microsoft rust-guidelines excerpt, N = the Wasm note
   (`skills/vendor/wasm-note.md`), P = tauri-knowledge-patch. Nothing else: no other briefs, state files or rows.
4. Plan view units only: the spec named in your row's `note` (`C:/planview-poc/v2/` and the two PLANVIEW briefs).

## Where you work
- Your copy `C:/rust-work/units/<unit>/` (a git worktree on branch `u/<unit>`, made from `build` with the base landed).
  All edits there. Paths in your row are relative to the copy's root.
- Cargo, always through the lane, in your own build folder (it starts empty; build only your crate with `-p`):
  `K=C:/Users/User/Documents/projects/harness-engineering/harness-kit/rust/target/release;
  CARGO_TARGET_DIR=C:/rust-work/target-<unit> CARGO_BUILD_JOBS=4 CARGO_NET_OFFLINE=true "$K/kit-queue" --dir
  C:/Users/User/Documents/projects/harness-engineering/.harness/lane-cargo --capacity 6 --timeout-s 900 -- cargo ... --locked`.
  The first build compiles dependencies (a few minutes): run it in the background with a log and poll it; every shell
  call under 240 s.
- Clippy after a clean check (`-D warnings`), never two runs in a row without fewer errors (FM-06.loop). In `.rs`: no
  `#[allow`, `#[expect`, `todo!`, `unimplemented!`, `TODO`, `FIXME`, `.skip(` (FM-02, FM-03). `cargo fmt` on your files.
- Do not change `Cargo.lock`, a workspace `Cargo.toml` or another unit's files unless your row names them. No download.
- No page runs (ports 7419, 9341 and the page lanes are the level gates'). Node checks your row names are fine.

## Level-specific
- **Level 3:** FM-26 holds (decided by the top from the floor's rule line): std, serde, serde_json, thiserror and nothing
  async. Do not use `harness_hooks::regex`; match with std (`str` methods, small hand matchers) and keep every case the
  JavaScript hook's regex covers: the oracle compares you with the JavaScript hook. `l3-tier-hook` also removes
  `pub use regex;` and its doc lines from `crates/hooks/src/lib.rs` and the `regex` line from `crates/hooks/Cargo.toml`,
  and lets cargo drop it from `Cargo.lock` (one cargo check without `--locked`, offline).
- **l2-logic-jump:** the skeleton left one clippy error in `logic/jump.rs`; it is yours.
- **Picture units (l2-logic-*, l2-layout-*, pv-view-*):** the workspace lints include `arithmetic_side_effects`,
  `indexing_slicing` and `cast_possible_truncation`: write for them from the start (checked arithmetic, `.get()`,
  `try_from`). Read clippy's output for your own files only; errors in other units' files are not yours and do not count
  toward FM-06 (added 2026-12-01 by top b4e7d1cc, after three builders were stopped on counts that held others' errors).
- **A unit with both Rust and `.test.mjs` tests** writes an EMPTY ready file, so the lander runs its full check.

## How a unit ends (in this order)
1. Your row's `tests` pass in your copy; your oracle test failed on the skeleton's empty bodies before your code (say so).
2. Commit in your copy only (`git -C C:/rust-work/units/<unit> add <your files>` then `commit -m "<unit>: ..."`); never on
   `build`, never a merge, reset, rebase or push. The landing is not yours: the lander lands your branch.
3. Write `C:/rust-work/units/_ready/<unit>`: empty for a Rust unit; for a unit whose tests are `.test.mjs` files, those
   files one a line (relative to the copy's root).
4. Hand-back, written last: `research-tree/build/rust-handback/<unit>.md` (main checkout), under 150 words: done, tests
   and their result, not done, any hook refusal word for word, tokens from
   `node C:/Users/User/Documents/projects/harness-engineering/research-tree/build/tools/tokens-self.mjs "<your description>"`.
   Return the same text.
- A hook refusal is never worked round (no rebuilding a path from pieces, no other tool for the same write): stop that
  line of work and put the refusal in the hand-back. At your token limit: stop, commit what passes, hand back what is left.
