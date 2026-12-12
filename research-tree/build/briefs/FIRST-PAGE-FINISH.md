# Brief: finishing a built first-page unit (coordinator a746bbe8, 2026-12-01 about 23:50)

Skills table: fp1-0003
Design case: build

## His words outrank this brief and every file
Read first, in full: `research-tree/build/FIRST-PAGE-BUILD-STATE.md` section "His words";
`docs/program/monitor/round9/first-page-poc/OWNER-WORDS-2026-12-01-EVENING.md`;
`research-tree/build/briefs/TOOL-REVIEW-2026-12-01.md` (point 10, truth, outranks the rest).

## What you are
Your unit was built and tested in its copy by an earlier helper, which handed back without landing because the units it
lands after had not landed. You finish it: you do not redo or widen its work. Read, and only these:
1. Your unit's hand-back `research-tree/build/rust-handback/<unit>.md` and your row `research-tree/build/rust-plan/<unit>.json`.
2. `research-tree/build/briefs/FIRST-PAGE-WAVE-B.md` (the rules of a cut unit: copy, cargo through the lane, bans, writes,
   landing order) and `research-tree/build/briefs/RUST-PHASE-A.md` section "Common".
3. Your skill files by letter, as "Common" gives their paths, only if a merge conflict or a failing test needs them.
4. The notes your prompt gives (from the coordinator's state file), and the hand-backs of the units your prompt names.

## Steps
1. Wait until every unit your prompt says you land after is in `C:/rust-work/units/_landed/` (one call:
   `for i in $(seq 1 20); do [ -e C:/rust-work/units/_landed/<u> ] && break; sleep 10; done`, under 240 s; repeat). While you
   wait, you may already do step 2 with what has landed, so the last merge is short.
2. `git -C C:/rust-work/units/<unit> merge --no-edit build` (allowed only for this: build into your copy's own branch). A
   conflict: resolve it inside your row's files only; a conflict in a file not yours: stop and say so in the hand-back.
3. Rerun your row's `tests` (cargo through the lane, offline, `CARGO_BUILD_JOBS=4`, your row's `target` folder, never a
   new one), then `cargo clippy` with `-D warnings` on the crates you changed. Fix only what the merge broke, inside your
   row's files. The remade baselines (fp-B2, fp-B3) are the oracle now: fp-B3 says expected status comes from
   fp-input.json facts, not the drawn state, and that views, camera, query, layers, wrapped rows and the Hooks block were
   not remade (no JavaScript makes them): a test against those keeps its old case.
4. For screen work, one look: headless Edge screenshots at 1870 x 1050 and 800 x 600 (a profile of your own) of the
   page your unit changes, compared with `docs/program/monitor/round9/first-page-poc/first-page-v3-approved.png`, only
   if your row's tests drive the page; otherwise skip.
5. Commit in your copy. Write the ready file `C:/rust-work/units/_ready/<unit>`: EMPTY for a Rust unit (no text at all);
   for a check unit, test file paths one a line and nothing else. A sentence in it fails the landing (exit 64).
6. Rewrite the hand-back `research-tree/build/rust-handback/<unit>.md`: keep the earlier text, add a section "Finish"
   (under 100 words: merged at <commit>, tests and result, what is still open for other units, tokens from
   `node research-tree/build/tools/tokens-self.mjs "<your description>"`). Return the Finish section's text.

No git commit outside your copy; no stash, reset or merge on `build`; no download; a hook refusal is never worked round:
stop that line and quote it in the hand-back. Every shell call under 240 s; a long run goes to the background with a log
you poll. At your token limit: stop and write the hand-back with what is left.
