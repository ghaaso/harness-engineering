# The migration hook

Built 2026-11-24 by helper RHOOK (build-invariant, Opus) from `briefs/HOOK.md`. His words there outrank this file.
The hook is `.claude/hooks/migration-gate.mjs`; its header says in full what it refuses and what it cannot see. Its row is
in `research-tree/build/ENFORCEMENT-TABLE.md` ("migration" and "0082").

## What it refuses from now on
- A helper or child session for the migration whose prompt, or a brief file it names, does not name `SRS.md`,
  `FAILURE-MODES.md` and the skills `PLAN.md` gives its step; a build start at the Rust workspace that names no step; a
  migration start on Fable (r57-0082) or with a kind its step does not have.
- A change to `SRS.md`, `CHECKS.md`, `FAILURE-MODES.md`, `SKILLS.md` (or an existing `checks/baseline.json`) without a
  line "owner: r57-NNNN" naming an owner record of 2026-11-24 or later. Active now.
- A change to `checks/**/*.mjs` by a helper that is not build-invariant, or one that drops a listed check id: active once
  the checks builder's tokens line is in `checks/README.md` (so its own work is not refused) or `rust/Cargo.toml` exists.
- Migration helpers: git stash, reset --hard, checkout --, clean, restore ., cargo clean (FM-05); cargo after two runs
  without fewer errors (FM-06); `.rs` edits after an environment error until the preflight passes (FM-07); added `.rs`
  lines with switched-off lints or stubs (FM-02, FM-03); edits of the hooks, settings and commit hook.
- Once `rust/Cargo.toml` exists: a commit touching `round9/rust` or `round9/migration` while `checks/run.mjs --level <n>`
  fails (pre-commit runs it; a pass is kept for the same files), or while those folders hold unstaged changes; in a
  session also `--no-verify`, git pull, and a merge whose incoming migration files never passed.

To run the floor gate by hand before a commit (stage everything under rust/ and migration/ first):
`node .claude/hooks/migration-gate.mjs --gate --level 1`. What a migration helper is given: `--context`.

## Which event can add context to a helper
PreToolUse can: its context is recorded in helper transcripts here (Bash, Write, Edit). SubagentStart is wired too, but no
hook here had emitted context there before, so it is not yet seen; the hook gives the floors at a helper's first gated
call when they are not already in its transcript, and logs which event gave them ("ctx" in
`.claude/logs/migration-gate.jsonl`). SessionStart has no prompt to tell a migration session by; it is used after a
compaction only.

## Checks run
`node .claude/hooks/migration-gate.test.mjs`: 83 passed, 0 failed. `node .claude/hooks/selftest.mjs`: 245 passed, 0
failed. Live: after registration this helper's own `git stash list` was refused (FM-05).

## Tokens of this helper
`node research-tree/build/tools/tokens-self.mjs "RHOOK"` before this file was written:
build-invariant: RHOOK migration gate hook | calls 41 | tokens 5.52 M | context now 222.1 K
