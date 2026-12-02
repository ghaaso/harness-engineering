# Brief: the vetted skills, the failure modes with their checks, and the migration plan (analyse, Opus, helper RPLAN)

token limit 8 M (expected about 4 M, basis r57-0188)

## His words (they outrank this brief)
`docs/program/monitor/round9/FEEDBACK-3.md` (all), `docs/program/monitor/round9/MIGRATION-BRIEF.md` sections 0, 1 and 2a.
His order: skills, plan, failure modes, save it all with floors, a hook that enforces it on the developer helpers, then
development. Records r57-0081 (his cap for this preparation) and r57-0082 (no Fable in this migration):
`bash library/lookup.sh -f r57-0082`.

## Read
- The three independent skill searches: `docs/program/monitor/round9/migration/skills/RSK1.md`, `RSK2.md`, `RSK3.md`.
- The two failure-mode collections: `docs/program/monitor/round9/migration/failure-modes/RFM1.md`, `RFM2.md`.
- `docs/program/monitor/round9/MIGRATION-BRIEF.md`, `round9/tool/NOTES.md` (to place the work), `.claude/hooks/tier-routes.json`.
- Records for pricing: `bash library/lookup.sh -f r57-0173` and `-f r57-0188` (measured helper spends).
Another helper writes `SRS.md` and `CHECKS.md` at the same time; do not write them. Its checks all run through
`node docs/program/monitor/round9/migration/checks/run.mjs --level <n>` (exit 0 when every floor holds).

## Write
1. `docs/program/monitor/round9/migration/SKILLS.md`: the vetted list. For each candidate any search found: how many of
   the three searches found it on their own and what each concluded; the verdict (recommend, with changes, reject) and
   why; for each recommended one the exact source (URL and commit or release), its size in bytes, its licence, and which
   builder kind and level uses it. Where no skill is good enough for an area, say so and name the official guide the
   builders read instead. Then "Installs for his approve": every skill and every toolchain part (RSK3's section) with
   source, download size and disk size, and the total. Nothing is installed here.
2. `docs/program/monitor/round9/migration/FAILURE-MODES.md`: one list from RFM1 and RFM2, duplicates merged, ranked by
   cost to this build. Each entry: id (FM-nn), what goes wrong (plain), the source quoted with URL, level(s), the rule
   that avoids it, and **the check that catches it**, written as the exact command, lint name or measurement with its
   pass condition, so the checks builder can add it to `checks/run.mjs` and the hook can require it. Entries that no
   check can catch go last, with the rule a reviewer reads.
3. `docs/program/monitor/round9/migration/PLAN.md`: the levels of MIGRATION-BRIEF section 1 as steps, in order. For each
   step: what is built, the files or folder, the builder kind and model by the tier routes (Sonnet for plain code, Opus
   for invariant-sensitive code, checks and hooks; no Fable, r57-0082), the skills it loads, the failure-mode checks it
   must pass, its exit gate (`checks/run.mjs --level <n>` passes; nothing counts as done before), and its expected tokens
   with the basis record. Include: where the Rust workspace lives and where its build output goes (keep multi-GB build
   output out of the repository); the first job as a trial (Sonnet builds the Rust reader, the data check compares it
   with today's reader) and what result settles whether Sonnet is enough for plain Rust; the facts to measure before a
   level depends on them (what an outside program can use to answer or stop a live session in the app; what the hooks
   cost per tool call today, before level 3); the plugin as a thin launcher with the logic in the compiled program; the
   development cap per level, computed from the records with the expected figure and a limit above it.
   Keep it short: steps, not prose. No design questions to him (CLAUDE.md rule 7): decide from the files and records,
   and list as "Open facts" what must be measured.

## Rules
- Plain words. Write only those three files. Call budget about 45 tool calls.
- Last, run `node research-tree/build/tools/tokens-self.mjs "RPLAN"` and put the output at the end of PLAN.md.
- Final reply under 150 words: the three paths, the recommended skills, the install total, the development cap per
  level, your token figure.
