# Brief: the hook that holds the migration's builders to the requirements (build-invariant, Opus, helper RHOOK)

token limit 20 M (expected about 14 M, basis r57-0173)

## His words (they outrank this brief)
> creating a hook to so that these skills, information, and failure modes are enforced and avoided by the developer
> helpers, and then start the session for developments.

> make a hook that enforces the migration builders, the migration doers, into following those things that we have
> learned throughout our development. So we are determined to end up with the same thing after the migration as we have
> right now, and possibly have an even better product compared to right now.

(`docs/program/monitor/round9/FEEDBACK-3.md` (c), (d); `MIGRATION-BRIEF.md` sections 0 and 2.3.) No Fable in this
migration: record r57-0082 (`bash library/lookup.sh -f r57-0082`).

## Read
`docs/program/monitor/round9/migration/PLAN.md` (steps, levels, kinds, models, skills per step, where the Rust workspace
lives), `SRS.md`, `CHECKS.md`, `FAILURE-MODES.md`, `SKILLS.md`, `checks/README.md` once it exists (another helper builds
`checks/run.mjs` at the same time; its interface: `node docs/program/monitor/round9/migration/checks/run.mjs --level <n>`
exits 0 only when every floor of level n holds, `--list` lists check ids).
How the hooks here are built, registered and tested: `.claude/hooks/creep-gate.mjs` and its test, `tier-hook.mjs`,
`record-guard.mjs`, `selftest.mjs`, `.claude/settings.json`, `tools/git-hooks/pre-commit`, `tools/check-commit.mjs`,
`research-tree/build/ENFORCEMENT-TABLE.md` (what a hook is told, what it cannot see).

## What it must enforce (each with a test that fails without it)
1. **Context:** every migration builder starts with the requirements in front of it. A migration helper or child
   session (identify it the way PLAN.md names its steps, or by the Rust workspace or migration files it is pointed at)
   is refused unless its prompt names `SRS.md`, `FAILURE-MODES.md` and the skills PLAN.md gives its step; and, where the
   app allows it (SessionStart, SubagentStart), the hook adds the floors and the failure-mode rules to its context.
   Find out from the app's behaviour which of these can add context to a helper, and say so.
2. **Floors cannot be weakened by builders:** a change to `SRS.md`, `CHECKS.md`, `FAILURE-MODES.md` or `SKILLS.md`
   (through Write, Edit or a shell write) is refused unless it names a journal record with status owner approving it
   (the form the creep gate uses: a line "owner: r57-NNNN"). A change to `checks/run.mjs` is refused when it drops a
   check id that CHECKS.md or FAILURE-MODES.md lists (run its `--list` on the new version, or parse it), and from any
   helper whose kind is not build-invariant.
3. **Nothing counts as done while a floor fails:** a commit or merge that touches the Rust workspace or the migration
   files is refused while `checks/run.mjs --level <the level PLAN.md gives>` fails (PreToolUse on Bash and PowerShell
   for git commit and merge, and the repository's pre-commit hook for commits made outside a session).
4. **Routes:** a migration helper on Fable is refused (r57-0082); kinds and models otherwise as the tier routes and
   PLAN.md give them.
5. **Failure modes:** the checks FAILURE-MODES.md names run inside run.mjs; the hook needs no second copy. Where a failure
   mode is caught only at write time (a banned pattern in a Rust file, for example), the hook may refuse the write; keep
   that list short and taken from FAILURE-MODES.md.

## Rules
- Kind build-invariant. Fail closed for migration starts and floor files; never block a session doing unrelated work
  (the plan gate's pattern). An error inside the hook on an unrelated call lets it through and logs it.
- Write `.claude/hooks/migration-gate.mjs` and `.claude/hooks/migration-gate.test.mjs`; register it in
  `.claude/settings.json` (keep every existing hook as it is); add its rows to
  `research-tree/build/ENFORCEMENT-TABLE.md` (what it enforces, what it cannot see). Change `tools/git-hooks/pre-commit`
  only to call the floor check for commits touching the migration. Nothing else.
- This preparation session must still be able to finish: SRS.md, CHECKS.md, FAILURE-MODES.md, SKILLS.md and PLAN.md are
  written before you start; the checks builder may still be writing `checks/` while you work, so do not register a rule
  that would refuse its writes until its files exist; say in your report what the hook refuses from now on.
- Run the test once and `node .claude/hooks/selftest.mjs` once (the existing hooks must still pass). Plain words.
- Call budget about 80 tool calls. Last, run `node research-tree/build/tools/tokens-self.mjs "RHOOK"` and put it at the
  end of the hook file's header comment or a short `migration/HOOK.md`. Final reply under 150 words: what it refuses,
  the test result, what it cannot see, tokens.
