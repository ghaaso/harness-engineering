# Brief: the plan view, proof of concept (design, Fable, high)

Written 2026-11-30 by the top coordinator 5fad4d6f. **The owner's words outrank this brief**: read them in full in
`research-tree/build/briefs/RUST-ALL-LEVELS.md` section 1 (his message of 2026-11-30 and the reading he approved).
Approved: r58-0033 (Fable for this picture; the design is helped by the installed skills that help understanding and
visualization, not only looks).

Deliverable: C:/planview-poc/

## What to make
One still picture, from real transcripts on this PC, of the session tool's new plan view at its three zoom levels:
1. **Group view.** Several sessions picked (a branch of the tree), each one simple lane in a familiar form (a progress
   track with stations): what it is doing now, what it has finished, what is next. No logs, no counts.
2. **One session: plan against reality.** The session's plan drawn as defined (its steps in order), each step marked by
   what happened: done, in progress, skipped, done out of order, not reached; work the plan never named shown as extras
   beside the line. The plan's shape is drawn so gaps show.
3. **One step up close.** The files changed and how, commands and checks run, helpers started, time and tokens.
"The plan" is the session's task list (the app's plan tool, `mcp__ccd_turn__update_plan`, recorded in the transcript with
every change: `items`, `advance`, `done`, `start`) plus the step list of its brief when it has one. A step's work is matched
by time: the tool calls between the step going in progress and done.

## Data
Transcripts: `C:/Users/User/.claude/projects/C--Users-User-Documents-projects-harness-engineering/<session id>.jsonl`,
helpers in `<session id>/subagents/`. Rich in plan changes: `cf4dea8a-fd0e-4909-acda-48a0de1b26f2`; also `c448ee79-...`
and the current top `5fad4d6f-...`; pick the group from sessions of one piece of work. Check what really is in the data
(plan calls, their order, steps marked done without going in progress, work with no step) before drawing; draw what is
there, and say what is missing.

## Read before designing (r58-0033; for understanding and visualization, not only looks)
- `C:/Users/User/.claude/skills/ux-designer/SKILL.md` and the references it points to for dashboards, navigation and
  showing progress.
- `C:/Users/User/.claude/skills/ui-ux-pro-max/SKILL.md` (its chart and information-hierarchy guidance; use its data and
  scripts as it directs).
- The `dataviz` skill (load it with the Skill tool) for choosing the encodings.
- Today's picture, so the view speaks its language: `docs/program/monitor/round9/tool/index.html`, `src/draw.js` (skim),
  `NOTES.md`.
- His standing wishes (memory files in `C:/Users/User/.claude/projects/C--Users-User-Documents-projects-harness-engineering/memory/`):
  `feedback-glance-not-tables.md`, `feedback-big-picture-not-figures.md`, `feedback-readable-without-removing.md`,
  `feedback-plain-wording.md`, `feedback-proof-of-concept-before-build.md`; for screenshots
  `reference-local-page-build-and-preview.md` (headless Edge and its traps).

## How
- Everything in `C:/planview-poc/` (outside every repository: the data is private): `extract.mjs` (transcripts to
  `data.json`), `poc.html` (static, light, readable at 1870 x 1050), three screenshots `shot-1-group.png`,
  `shot-2-session.png`, `shot-3-step.png` taken with headless Edge **without** a debugging port (ports 9341 and 9342 belong
  to other work). Look at every screenshot yourself and fix what reads badly before you hand back.
- Nothing is built for the real tool, nothing goes into the repository, no install, no download.
- token limit 11 M (expected about 8 M, basis hc1-0110). Call budget: 90 tool calls. Keep each shell call under 240 s.
- At the end run `node research-tree/build/tools/tokens-self.mjs "design: plan view"` (from the repository folder).
- Write `C:/planview-poc/HANDBACK.md` last (paths; what each picture shows and from which sessions; which skill guidance
  shaped which choice, one line each; what the data lacked or left ambiguous; the tokens line). Return under 300 words.
