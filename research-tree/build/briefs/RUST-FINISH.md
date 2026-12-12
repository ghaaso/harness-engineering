# Rust move: the finishing round (top 47fc0cb4, 2026-12-01 ~14:20 UTC)

## The owner's words (2026-12-01, they outrank this brief and every file)
"You're saying some still cannot be fixed by more work, which is confusing and didn't really properly elaborate. Two checks
record, like what the fuck does two checks record mean? Like this is horrible English. The level of communication is not
okay. You're gonna have to like look into that. I don't know what's really going on. And the Windows Sandbox, can't we
bypass the Windows Sandbox shit? Okay, I could do that. I could like reboot, but like if there's another option that could
get us the same results, I would prefer that. Okay, 5 were parked up after 2 repair rounds under my no third round rule.
[...] no, I don't know. Okay, just do this as well. I don't really care. Fuck the rule as long as it's not damaging
anything for this specific case. 3 were never looked at because nobody asked. Why? Well, like, if it's worth asking, then
ask it, bro. Come on, like I'm confused at how complicated and long this has gotten, and whether the tool is even worth it
at this point or not, or like is it good enough?"
Recorded as r58-0055 (owner). What it means for you: repair what is left, at its cause, so the tool is finished; write
plainly; do not make it longer or more complicated than the fault needs.

## Where it stands
Build 4d0abd11. Level 1 holds 89 of 102, level 2 holds 84 of 99, level 3 holds 48 of 59. The record of why this took a
day: `research-tree/build/RUST-DAY-INVESTIGATION-2026-12-01.md`. Each id's first error line: `L2-GATE-RESULT.md` and
`GATE-5-ONLY-RESULT.md` in `docs/program/monitor/round9/migration/checks/` of your copy, `L1-GATE-RESULT.md` at the root of
`C:/rust-work/units/l1-gate-4`, `L3-GATE-RESULT.md` in checks/. What the two earlier rounds tried on an id: grep the id in
`research-tree/build/rust-handback/` (main checkout) and read those hand-backs before you start.

## Common rules for every unit of this round
- Your row is `research-tree/build/rust-plan/<unit>.json`: its "note" is the task, its "files" the only places you change.
  Requirements: the migration's SRS.md and FAILURE-MODES.md. Skills by letter: SKILLS.md.
- Find the cause first (measure, compare with today's JavaScript tool, bisect); repair at the structural cause, never one
  if-statement per case. If the cause is in a file another unit of this round holds, stop and report it; do not edit it.
- A program fault is repaired in the program. A fault of the check is repaired in the check only where r58-0054 or
  r58-0055 names the id; any other check body, floor or baseline stays as it is (FM-02). Do not renew protected.sha256 and
  do not commit `app/src-tauri/front/wasm/` (the generated pair): the closing unit does both once. Build the pair in your
  copy as a working change if your test needs it.
- Disk binds (69 GB free): no new build folder and no copy of one. Use the build folder your prompt names, offline
  (CARGO_TARGET_DIR; no download: if something is missing, stop and say so). Check `df -h /c` before a build; under 20 GB
  free, stop and hand back.
- Page checks share lane 1 through the lane queue with the other units: run only your ids (`node run.mjs --level <n>
  --only <ids>` from checks/, SESSION_TOOL_WINDOW=background, owner r58-0050), keep runs short, and point targets.json at
  your own build as a working change you do not commit. If run.mjs needs kit-queue.exe in the copy's
  harness-kit/rust/target/release, copy it from the main checkout's.
- If a hook refuses a command, do not run it another way, not by another tool either: write the refusal in the hand-back.
- For anything seen on the screen: save a before and an after screenshot of the Rust tool (and today's tool for the same
  state where the check compares them) as PNG in the main checkout under
  `docs/program/monitor/round9/finish-shots/<unit>/`, named for what they show. The owner judges the screen.
- Stop at your token limit and hand back what stands. Every shell call under 240 s; long runs in the background with a
  flushed log read in short calls.
- When done: commit in your copy (the row's files only), create the EMPTY ready file `C:/rust-work/units/_ready/<unit>`,
  then write the hand-back `research-tree/build/rust-handback/<unit>.md` in the main checkout, under 150 words, plain
  words: per id the cause in one sentence, held or its first error line now and at which levels, the screenshots' names,
  tokens and calls. Your final message to the coordinator: three lines at most (held / not held / the hand-back's path).
