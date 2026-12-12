# Brief: the session tool's first page, from the approved picture to the built tool (2026-12-01)

Kind orchestrate. You are the top of this round: you coordinate, helpers do the work, by the tier routes
(`.claude/hooks/tier-routes.json`). Read `library/INDEX.md`, `CLAUDE.md` (rules 5 to 8) and `harness-kit/ORCHESTRATION.md` first.

## His words outrank this brief
Read both in full before anything else; quote them unedited in every brief you write:
- `docs/program/monitor/round9/first-page-poc/OWNER-WORDS-2026-12-01-EVENING.md` (the rejection, the skills, his yes, and the
  instruction this round carries out: "Record and enforce the skills table, then start the build, also even though i
  approveds it that doesnt mean not to run the skills against iot").
- `research-tree/build/briefs/TOOL-REVIEW-2026-12-01.md` (his ten points on the tool, the gravest: never show unknown as fact).

## What stands
- The approved picture: `docs/program/monitor/round9/first-page-poc/first-page.png` (version 3), its page `page.html`, the
  script `draw.mjs`, the facts `facts.json`, the measurement `measure.mjs` and rules `build.mjs`. `README.md` there says what
  is recorded about who started a session (two records, the fields), the status and take-over rules (hypotheses from one
  day), what each version was, and what was not done.
- Skills used so far on the picture: `ux-designer` core rules; Impeccable's critique rubric, distill and quality floor, in
  one context. Not run: Impeccable's detector and its two reviewers, the `ui-ux-pro-max` look-up, `web-design-guidelines`,
  `ux-audit`, `design-review`.

## The three steps, in his order

**1. Record and enforce the skills table.**
The decision on which design skill serves which case is written only in `docs/program/monitor/NEXT-ROUND-8.md` (about lines
88 to 116, with his words on Impeccable). The record book holds one later ruling that names two of the skills (r58-0033).
No hook checks any of it, and the same notes say the skills were "not followed properly" in round 8.
- Record: the full table and today's words as records, only through `node tools/journal.mjs` (dry run, then `--append`).
- Enforce: a check that refuses, not a reminder. A design task must not show the owner a picture or page before the
  skills the table assigns to that case were loaded, and a brief for design work must name the table. Borrow the form of
  the existing gates in `.claude/hooks/`; test it with planted cases; wire it in `.claude/settings.json`; add its row, with
  what it cannot see, to `research-tree/build/ENFORCEMENT-TABLE.md`. Impeccable is set to run only when he calls it by
  name: the check must ask for his call, never fake it.

**2. Run the skills against the approved picture** (his words: approval does not mean the skills are skipped).
Target: `page.html` and `first-page.png`. By the table: the `ui-ux-pro-max` look-up of guidelines (its search needs
Python: a container with the network off, or read its reference files), `web-design-guidelines` as the checklist,
Impeccable's critique with its detector (ask him to call it in your session), `ux-audit` then `design-review` once.
Anything a skill would download is named to him with source and size first (CLAUDE.md rule 3). One review per deliverable
(rule 8): repair breaking findings in `draw.mjs`, list the rest; show him the picture again only if it changed.

**3. Then the build.** The tool's first page is rebuilt to the approved picture, in the Rust tool
(`docs/program/monitor/round9/rust/`, checks in `docs/program/monitor/round9/migration/`). It carries his ten points: truth
as a type (recorded, worked out, not known; a check with planted cases fails if any is drawn as fact), the starter read
from both records, second files of one session merged, the five status words by named rules, layers (one box per session
he started, opened one level at a time), the one view control, the hooks block, boxes that can be dragged with placement
kept, his place kept when the view changes, History with the same boxes. Baselines that freeze today's layout are remade.
Write the round's orchestration document, compute its limit, put it to him as "cap:", and start units only on his word.
After the build, once: `ux-audit`, then `design-review`.

## Limits and rules
- Token limit for steps 1 and 2 and the build's plan: the figure the owner gave when this session was started (see the
  starting message). Count with `node research-tree/build/tools/count-session.mjs <your id>`, never estimate; read the meter
  before any fan-out; give every helper its kind, model and a limit line.
- No design questions to him (rule 7). Show him results as a picture first, in plain words, with no record ids or paths.
- A first screen is a few small boxes with one word each; proof and detail come on demand. Never an overloaded page.
- Work on `bilal/build`; commit only your own files; never touch the teammate's files or branches (`OWNERS.json`).
- Keep your state in `research-tree/build/FIRST-PAGE-STATE.md` so a successor can carry on from files.
