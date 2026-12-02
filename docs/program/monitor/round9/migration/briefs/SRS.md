# Brief: the requirements with floors (SRS) and the floor checks list (analyse, Opus, helper RSRS)

token limit 14 M (expected about 9 M, basis r57-0173)

## His words (in full in the files below; they outrank this brief and every other file)
`docs/program/monitor/round9/FEEDBACK-3.md` (all of it: (c) and (d) set this document), `FEEDBACK.md`, `FEEDBACK-2.md`,
`docs/program/monitor/round9/MIGRATION-BRIEF.md` sections 0, 1, 2.1, 2.2 and 2a. In short, his (d):
> it should enforce it to not fall below the benchmarks, but allow it to go as high above and as good as possible as it can.

## Read (all of it, from the files, never from memory)
- `docs/program/monitor/round9/FEEDBACK.md`, `FEEDBACK-2.md`, `FEEDBACK-3.md`, `MIGRATION-BRIEF.md`, `MAPPING.md`
- `docs/program/monitor/round8/clickable/final/FEEDBACK.md`
- `docs/program/monitor/NEXT-ROUND-8.md` sections 1 and 3 (his words on round 7; the goals and the stranger test)
- `docs/program/monitor/round9/tool/NOTES.md` (every rule and number found while building), `tool/data/README.md`,
  `tool/live/NOTES.md`; `tool/src/shoot.mjs` (the behaviour checks: clicks, wheel, drag, panel; the numbers it measures);
  `tool/server.mjs` and `tool/live/convert.mjs` (what today's reader yields from the session files). Open `tool/src/app.js`
  and `draw.js` only to settle a fact the notes leave open.
- His notes on pages in `C:/Users/User/.claude/projects/C--Users-User-Documents-projects-harness-engineering/memory/`:
  `feedback-glance-not-tables.md`, `feedback-plain-wording.md`, `feedback-readable-without-removing.md`,
  `user-prefers-visuals.md`, `feedback-no-procedural-creep.md`, `feedback-proof-of-concept-before-build.md`.

## Write
1. `docs/program/monitor/round9/migration/SRS.md`, in the standard structure (ISO/IEC/IEEE 29148): purpose, scope (the
   three levels of MIGRATION-BRIEF section 1, the plugin as a thin launcher, live answer and stop reaching the real
   sessions; History set aside by him), terms, functional requirements, non-functional requirements (speed, memory,
   size, start-up, protection of the code, install in one step, Windows 11), what must never come back (lanes, ticks,
   hook rows, week strips, a mesh of lines, cards on empty grey, tables; anything else his words reject), and the
   failure modes (one line: every entry of `migration/FAILURE-MODES.md` is a requirement whose check must pass; that
   file is written by another helper at the same time; do not write it).
   Each requirement: id (R-nnn), the statement in plain words, its source (file, and his words quoted where they set it),
   a **floor** (the measure, the least it must reach, and today's value where measured, with where it was measured),
   and how it is checked (a check id of CHECKS.md, or "by a person" with the stranger-test question).
   **Floors, not copies:** never require today's pixels or today's code; state the floor so that doing better passes.
   A requirement with no measured value today says so and names the measurement that would give one; do not invent one.
2. `docs/program/monitor/round9/migration/CHECKS.md`: every floor check. For each: id (C-nnn), the requirement ids it
   covers, the level(s) it applies to, what it runs (an existing script and its check name, or what must be built),
   the pass condition (the floor as a number or a yes/no), and whether it exists today. Include: the behaviour checks of
   `shoot.mjs`, the numbers (slowest frame, label overlaps, arrows at once, who waits), the data check for level 1 (the
   Rust reader yields at least every fact today's reader yields from the same session files; more is allowed), and the
   stranger test's questions (a person's check). Screenshots of today's tool are kept for a person to compare, never as
   pixel targets.
   All checks run through one command that a later helper builds:
   `node docs/program/monitor/round9/migration/checks/run.mjs --level <1|2|3>` (exit 0 when every floor of that level
   holds; otherwise exit 1 and one line per failed check: its id, the floor, the value found). Write CHECKS.md so that
   builder can build it from CHECKS.md alone.

## Rules
- Plain words, short sentences (his note "Plain wording"). No design questions to him (CLAUDE.md rule 7): where the files
  leave a fact open, write it under "Open facts" with how it is measured.
- Write only those two files. Call budget about 60 tool calls; read with offsets rather than whole large files twice.
- Last, run `node research-tree/build/tools/tokens-self.mjs "RSRS"` and put the output at the end of CHECKS.md.
- Final reply under 150 words: the two paths, how many requirements and checks, how many floors have a measured value
  today, your token figure.
