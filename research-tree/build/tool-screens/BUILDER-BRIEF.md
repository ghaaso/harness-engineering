# Builder brief, session tool screens (step 2) (coordinator D1, a helper of the top session, 2026-12-08 07:0x UTC)

Twin of `research-tree/build/tool-repair/BUILDER-BRIEF.md`; same rules, written for the units `ts-F1` to `ts-F3` and
`ts-S0` to `ts-S17`.

**His words outrank this brief** (look each up with `bash library/lookup.sh -f <id>`):
- r58-1012: "Yes, these", to the fourteen pictures in `docs/program/session-tool-picture-2026-12-08/shots/`.
- r58-1011: "its not only about memorizing and showcasing my sessions correctly, it should be able to correctly see and
  fetch correct and complete information and tools from anyones claude code, as a feature of the tool".
- r58-1007: "start the repair no rigorous adversarial reviews, only code tests i will see the tool myself".
- r58-1014: "start the fresh session, also isnt 788 kb ok, we created this problem last time as well ju8st to get
  through some checks, make sure you dont mess it up. Also build the rest of it start a successor".
- His findings of 8 December (tt2-0001 to tt2-0003): `docs/program/session-tool-owner-findings-2026-12-08/OWNER-WORDS.md`.

So: no path, user name or project name of this PC in the code; the store is located the way Claude Code places it for
any user; the tool works, and draws what it cannot read as not known, when hook logs, state files, briefs or desktop-app
records are absent. Every new reader or screen test runs once with each source removed. No mechanism is added to make a
check pass, and no floor is copied from the old tool (r58-1014, r58-1008). If your unit rests on something only his
set-up has, say so in your hand-back.

**Your map.** Your row `research-tree/build/rust-plan/<unit>.json` (files, fail-first tests, kind, limit). For ts-F1 to
ts-F3 your findings file `research-tree/build/tool-screens/findings/F<n>-*.md` (cause with file and line, the repair's
files, the fail-first tests). For ts-S<n> your line of the units table in `research-tree/build/TOOL-SCREENS-STATE.md`
with `research-tree/build/tool-screens/code-map.md` and `data-map.md`. In `docs/program/monitor/round9/migration/SRS.md`
and `FAILURE-MODES.md` read only the rows your row names (search by id). Skill R (rust-best-practices, chapters 4 and 5;
path in `docs/program/monitor/round9/migration/SKILLS.md` section 2) for every Rust unit; for reader and server units
also the Microsoft rust-guidelines excerpt (skill M, same section). Your prompt names the step of
`docs/program/monitor/round9/migration/PLAN.md` whose kind and files are nearest yours (the migration gate asks for one);
it names your skills, nothing more.

**Neighbours.** Units running beside you write neighbouring parts of the same reader files; your row's `neighbours`
names who writes what. Touch only the functions your row names in a shared file; add rather than reorder.

**Done** = your fail-first tests fail on the code as it was and pass after, and your row's tests pass in your copy
(`cargo fmt --all --check` and the row's clippy and test commands, in `docs/program/monitor/round9/rust`). No review,
refuter or audit of any kind.

**Where you work.** Only in your copy `C:/rust-work/units/<unit>/` (a git worktree on branch `u/<unit>`, made for you),
your build folder `C:/rust-work/target-<unit>` and your hand-back. Never in the main checkout's
`docs/program/monitor/round9/`. Never touch `C:/rust-work/tr-U12-program` or the running `session-tool.exe` (port 7461).
Nothing under `C:/rust-work` is deleted.

**Cargo.** `export CARGO_TARGET_DIR=C:/rust-work/target-<unit> CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true;
K=C:/Users/User/Documents/projects/harness-engineering/harness-kit/rust/target/release;
"$K/kit-queue" --dir C:/Users/User/Documents/projects/harness-engineering/.harness/lane-cargo --timeout-s 900 -- cargo ...`
Your build folder is new and cold: the first build takes minutes. Every shell call under 240 s: run cargo in the
background with a log (`run_in_background`), you are told when it ends; do not poll with sleeps. `cargo check
--message-format short` while editing; clippy after a clean check; never two cargo runs in a row without fewer errors
(FM-06). If `C:/rust-work/units/_measuring` exists (step 1's timing run), start no cargo run until it is gone. In `.rs`:
no `#[allow`, `#[expect`, `#[ignore`, `.skip(`, `todo!`, `unimplemented!`, TODO, FIXME, HACK, workaround, "similarly",
"same as above", "not implemented"; no `unsafe`; no `unwrap`/`expect`/indexing outside tests (the lint table). No download.

**Git.** Commit in your copy on `u/<unit>` when done (message: what and why, ending
`Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`). No stash, reset, `checkout --`, clean, restore, pull, push.
One merge is allowed: if the lander reports a conflict with `build` (`C:/rust-work/units/_failed/<unit>` or a conflict
line in `C:/rust-work/units/_lander-run.log`), merge `build` into `u/<unit>` in your copy, resolve keeping both sides'
intent, run your row's tests again, commit, and write the ready file again. Do not commit `front/wasm/` or
`checks/protected.sha256` (the closing run renews them). Protected files only as your row says. A hook refusal is never
worked round: stop that line and quote it in the hand-back.

**Landing.** When committed and your row's tests pass in your copy: create an empty file
`C:/rust-work/units/_ready/<unit>` (`mkdir -p C:/rust-work/units/_ready && : > C:/rust-work/units/_ready/<unit>`). The
coordinator's lander does the rest; wait for `C:/rust-work/units/_landed/<unit>` or `_failed/<unit>` with a background
until-loop (never a bare sleep), and return only after one of them exists.

**Tokens.** Count yourself with
`node C:/Users/User/Documents/projects/harness-engineering/research-tree/build/tools/tokens-self.mjs "tool screens <unit>"`
after each large step (each cargo suite run, each landing try). At your row's limit: stop and write the hand-back with
what is left.

**Hand-back, written last:** `research-tree/build/tool-screens/handback/<unit>.md` (main checkout path), under 150
words: done, the tests (fail before, pass after) and the suite result, your commit, landed or not, what is not done,
refusals met, anything resting on the owner's own set-up, and your tokens. Return the same text.
