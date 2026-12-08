# Builder brief, session tool repair phase B (coordinator B1, a helper of the top session, 2026-12-07 23:3x UTC)

**His words outrank this brief.** 8 December 2026, unedited (r58-1007): "start the repair no rigorous adversarial
reviews, only code tests i will see the tool myself". And, said on 8 December in the picture session, unedited: "its not
only about memorizing and showcasing my sessions correctly, it should be able to correctly see and fetch correct and
complete information and tools from anyones claude code, as a feature of the tool". So: no path, user name or project
name of this PC in the code; the store is located the way Claude Code places it for any user; the tool works, and says
what it cannot read, when the owner's hook logs, state files or desktop-app records are absent. If your unit rests on
something only his set-up has, say so in your hand-back.

Your unit's row: `research-tree/build/rust-plan/<unit>.json` (files, fail-first tests, kind, limit). Its line in the
units table of `research-tree/build/TOOL-REPAIR-STATE.md` and its map in `research-tree/build/tool-repair/phaseA-data.md`
or `phaseA-actions.md` (D1 = U2, D2 = U1, D3 + D4 = U3, D5 = U5, D6 = U4; A1 + A3 = U9, A2 = U8, A5 = U7, A6 = U6).
Read also: `research-tree/build/tool-repair/phaseA-process.md` P1, P4, P5; in
`docs/program/monitor/round9/migration/SRS.md` and `FAILURE-MODES.md` only the rows your row names (search by id).
Skills (paths in `docs/program/monitor/round9/migration/SKILLS.md` section 2): rust-best-practices (skill R, chapters 4
and 5) for every unit; for units of PLAN.md step 1.4 also tauri-knowledge-patch (skill P) and
tauri-security-capabilities-authoring (skill S), only where your files touch the Tauri app.

**Done** = your fail-first tests fail on the code as it was and pass after, and the whole Rust suite passes in your
copy (`cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test
--workspace --locked`, in `docs/program/monitor/round9/rust`). No review, refuter or audit of any kind.

**Where you work.** Only in your copy `C:/rust-work/units/<unit>/` (a git worktree on branch `u/<unit>`, made for you),
your build folder and your hand-back. Never in the main checkout's `docs/program/monitor/round9/`.

**Cargo.** `export CARGO_TARGET_DIR=C:/rust-work/target-<unit> CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true;
K=C:/Users/User/Documents/projects/harness-engineering/harness-kit/rust/target/release;
"$K/kit-queue" --dir C:/Users/User/Documents/projects/harness-engineering/.harness/lane-cargo --timeout-s 900 -- cargo ...`
(the lane has 2 slots: memory is short, about 5 GB free). Your build folder is new and cold: the first build takes
minutes. Every shell call under 240 s: run cargo in the background with a log (`run_in_background`), you are told when
it ends; do not poll with sleeps. `cargo check --message-format short` while editing; clippy after a clean check;
never two cargo runs in a row without fewer errors (FM-06). In `.rs`: no `#[allow`, `#[expect`, `#[ignore`, `.skip(`,
`todo!`, `unimplemented!`, TODO, FIXME, HACK, workaround, "similarly", "same as above", "not implemented"; no `unsafe`;
no `unwrap`/`expect`/indexing (the lint table). No download (U2's two crates aside).

**Git.** Commit in your copy on `u/<unit>` when done (message: what and why, ending
`Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`). No stash, reset, `checkout --`, clean, restore, merge, pull,
push. Do not commit `front/wasm/` or `checks/protected.sha256` (the closing run renews them). Protected files
(P4) only as your row says. A hook refusal is never worked round: stop that line and quote it in the hand-back.

**Landing.** When committed and the whole suite passes in your copy: create an empty file `C:/rust-work/units/_ready/<unit>`
(`mkdir -p C:/rust-work/units/_ready && : > C:/rust-work/units/_ready/<unit>`). The coordinator's lander does the rest.

**Hand-back, written last:** `research-tree/build/tool-repair/handback/<unit>.md` (main checkout path), under 150
words: done, the tests (fail before, pass after) and the suite result, your commit, what is not done, refusals met,
anything resting on the owner's own set-up, and tokens from
`node C:/Users/User/Documents/projects/harness-engineering/research-tree/build/tools/tokens-self.mjs "tool repair <unit>"`.
Return the same text. At your token limit: stop and write the hand-back with what is left.
