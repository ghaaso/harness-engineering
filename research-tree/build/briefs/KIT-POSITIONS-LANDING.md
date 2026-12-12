# Brief: land the positions solution's files (kind run, model Sonnet)

Deliverable: `docs/program/learning/MECHANISMS-CODE-POSITIONS.md`

token limit 2.5 M (expected about 1.4 M, basis hc1-0110)

The owner's word, 10 December 2026, in answer to "Start a fresh session to land the notes, the picture and the
page?": "Start it". His words on the work itself are in `research-tree/build/KIT-SANDBOX-PLAN.md` (the blocks headed
"His words"); they outrank this brief. Read `CLAUDE.md` and `research-tree/build/KIT-POSITIONS-STATE.md` first.

## What this is

Session 098f62e2 read the material and wrote the solution for giving code positions. It reached its window line
before the last steps. They are mechanical: you need none of the reading, and you change no reasoning.

## Steps

1. Read the plan's meter first and add the reading to the state file's meter table.
2. Copy `research-tree/build/units/kit-positions/handover/MECHANISMS-CODE-POSITIONS.md` to
   `docs/program/learning/MECHANISMS-CODE-POSITIONS.md`, same bytes.
3. `node tools/check-hypothesis.mjs docs/program/hypotheses/KIT-POSITIONS-HYPOTHESIS-2026-12-10.md` must print ok.
   Mend form faults only (a label, a reference); its last line stays `DONE`. Do not rewrite any decision.
4. `node research-tree/build/units/kit-positions/handover/build-picture.mjs` writes `positions.drawio`,
   `positions.svg`, `shot.html` and `page.html` beside itself. Take `positions.png` from `shot.html` with headless
   Edge (window 1500 by 760; give it its own profile folder named `checks-edge-positions` in your scratchpad and
   close what it leaves behind by that folder). Look at the PNG: where labels collide or an arrow crosses a box,
   mend the coordinates in the script and build again. At most two rounds of mending.
5. Publish `page.html` privately as an Artifact (the tool's quickstart first). The page must hold no file path,
   record id or unit code; it was written without any. Run the owner-report rules over it before publishing.
6. If `research-tree/build/units/kit-positions/COUNT.md` exists: in your report set its main figures beside section 8
   of the hypothesis (what waits for the count). Do not edit the decisions.
7. Update the table "Where it stands" in the state file as each step lands.

## Limits

No commit, no branch change (other sessions share this folder). No helper, no review round. You write only: the
learning notes' copy, the picture's files in the handover folder, form mends in the hypothesis, the state file.
Keep each shell call under 240 s. If a gate refuses a call, do not work round it: note it and go on.

## Done

The notes are in place, the form check prints ok, the PNG exists and reads cleanly, the page is published. Report
to the owner in plain words, the answer first, short: what landed, the page's link, anything that did not land. No
file paths or record ids in chat.
