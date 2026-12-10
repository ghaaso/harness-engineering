# Hand-back, run A: the picture and the page of the final design

## Built

In `docs/program/hypotheses/kit-final/`:

- `steps-data.mjs`: the twenty steps, flows, loops, queues, side roads, limits and the page's seven stages, in the specification's words.
- `build-diagram.mjs`: one layout written twice. Produces `kit-final.svg` and `kit-final.drawio`. `kit-final.png` is a headless Edge screenshot of the SVG at its own size (2340 by 2971). Copies of the three are in `harness-kit-final/diagram/` (folder made).
- `build-page.mjs`: produces `kit-final-design.html` (content only, title "Kit Final Design", 83 KB, everything inline, the SVG inline) and `preview-kit-final-design.html`.
- `shots/`: `desktop-1870-0..4.png` (page at 1870 px, light, cut at 1350 px), `first-screen-controller-open.png`, `phone-400.png` (a 400 px iframe, the "Check the answers" stage open).

The picture: 20 numbered steps, 6 lane titles, side-road band with 5 boxes (3 marked as sessions), 3 limits, the top line, loops A to G (dashed, purple), 6 queue marks (one accent colour, used for nothing else), the record strip, pace note, legend. Model colour (amber) is used only for model steps and worker boxes.

The page: name, the one sentence, the standing (design and hypothesis, nothing built, run or tested, not yet passed), a row of 7 stage buttons (first stage open at load) with a quiet band under it for the controller and the record; then the answer first, what the design is, what each field gave, what changed, what is expected, weakest points, not read, what needs your word, the whole picture (scrolls sideways, with a fit-to-width button). Four statement kinds look different: design, derived on paper, not known, measured (none).

## Skills loaded, and one thing each changed

- ux-designer (with 04, 05, 18): overview first, detail on demand; the stage row opens one panel; type scale kept to five sizes.
- ui-ux-pro-max csv (guidelines, charts): process-map and flow rows: label every node and path, never rely on colour alone; loops differ by line style, queues by shape, kinds also by number and text.
- web-design-guidelines: real buttons, visible focus, reduced motion, `min-width: 0`, balanced headings.
- Impeccable rubric, distill, craft floor: on my screenshots I took the "counted at step 20" notes out from under the boxes (they collided with queue labels) and into the boxes; fixed the legend; put the text sections in two columns instead of a narrow strip with an empty right half; no side bars, no eyebrows, no nested cards.

## Where the two given files disagree, or I adapted

- No real conflict between the specification and the words. Two small wording changes: step 3's "(see 7)" is written "(the band below)"; "(v3)" in the words is written "(the third version)" (no internal labels on a page).
- The picture runs in three rows (steps 1 to 8; 9 to 14 with 10 and 20; 15 to 19) instead of two, so arrow labels fit. Lane titles repeat per row. Loop G runs along the right margin, not the bottom. "From" captions read "from ...".
- The page's stage names, the takes and gives lines per step (from the arrow labels) and "no field named for this step" are mine, drawn from the specification.

## Not shown as drawn

- Step 20 "fed by every box of lane 3": a real line is drawn only from the eight worker boxes (step 11). Steps 4, 5 and 14 carry the note "counted at step 20" inside the box, without an arrow.
- The side-road sign is short ("a session in a copy"); the legend gives the full words.

## Still weak in my last screenshots

- The picture is 2340 px wide: at 1870 px it needs sideways scrolling to be read; "fit" makes the text about 9 px.
- The thin record lines run the full height and read a little like grid lines; rows 1 and 2 have wide empty stretches; several arrows cross on the right margin (four vertical lines there).
- The draw.io file was checked as text only (well-formed values, 235 cells), not opened in draw.io; text sizes may differ there. Edges carry their waypoints but are not glued to the boxes.
- The phone shot was looked at in its first piece only.

DONE A
