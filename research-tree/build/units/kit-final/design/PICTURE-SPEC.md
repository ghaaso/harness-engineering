# The picture of the final pipeline: what to draw

For a builder who draws one diagram file (an editable diagram with boxes and lines, and a picture exported from it)
without reading the design. Everything to be drawn is on this page. Every label is given in the words to use: plain
words, no file names, no ids, no codes.

**The one line that must stand at the top of the picture:** "A design. Nothing here has been built or run."

## 1. What the picture shows

One coding job passing through the pipeline from left to right: what each step does, what passes from step to step,
where work goes round again, and where work waits. A reader should see three things at a glance: programs do the
deciding and the checking; a model is asked only in small single requests; the person's files change once, at the
end.

## 2. The lanes (horizontal bands, top to bottom)

| lane | its title on the picture | what lives in it |
|---|---|---|
| 1 | The person | the request, the codebase, the hand-back |
| 2 | Programs that prepare | set-up, the way chosen, the cut, the plan, putting requests together |
| 3 | Model requests: one request each, no tools | naming, the head, the workers, the looks |
| 4 | Programs that check and join | every check, the putting together, the landing |
| 5 | The controller and the meter | who may start, and the token count |
| 6 | The record (a strip under all lanes) | one long bar: "The record: written first, every request is made from it" |

Lane 3 is the only lane where a model works. Give it its own colour and use that colour nowhere else. Draw many
small boxes side by side inside the worker step, to show the width.

## 3. The steps, in the order a job passes through them

Number them on the picture as here. "From" is a small grey caption under the box saying where the idea comes from.

| # | lane | label on the box | small line under the label | from |
|---|---|---|---|---|
| 1 | 1 | The request and the codebase | the person's words; the code at one fixed version | |
| 2 | 2 | Check the set-up and prove the guards | plant one fault per guard; a guard that does not refuse stops the job | process safety |
| 3 | 2 | Choose the way | wide, or one of the side roads (see 7) | workflow engines |
| 4 | 3 | Name the places the request touches | in stages, on outlines a program made | software maintenance |
| 5 | 3 | The head writes what places must agree on | names, shapes, contracts, the order: the agreed text | genome pipelines; compilers |
| 6 | 4 | Check the agreed text | every name resolves; no ring; it builds as stubs; one writer per text | build systems |
| 7 | 2 | Cut the job into places | prove which places are independent; what cannot be proved stays in one hand | compilers |
| 8 | 2 | Plan the job | floors for this job, model and effort per kind, the looks each kind needs, the budget | plant control; process safety |
| 9 | 2 | Put each request together | shared text first (kept in the cache), the place's own text last | the tree code |
| 10 | 5 | Admit starts | the least of the limits decides; redoing comes before new places | plant control |
| 11 | 3 | Workers write one place each | many at once; each returns a proposed change, or says what it lacks | the cell; genome pipelines |
| 12 | 4 | Check the form of each answer | it parses; every name exists; nothing outside its own text | |
| 13 | 4 | Build and tests that reach the place | in a check slot | |
| 14 | 3 | A model looks at the change | only where no program can test; told nothing of the writer | process safety |
| 15 | 4 | Accept | four tests: current, not stale, inside its own text, the agreed text kept | databases; build systems |
| 16 | 4 | Put all accepted changes on one copy | any order | genome pipelines |
| 17 | 4 | The codebase's whole check | once per round; it reports test by test | large-scale code changes |
| 18 | 4 | Land once | only when the whole check has passed on exactly this result | the cell: a hold that rests closed |
| 19 | 1 | The change is handed back, with a report | every measure set against this job's floor | |
| 20 | 5 | Count tokens at every answer | three levels under each line of the plan: shed, stop, trip | process safety; plant control |

Steps 10 and 20 sit in lane 5 under the worker step. Step 20 is fed by every box of lane 3.

## 4. What flows between the steps (arrows, each with its label)

| from | to | label on the arrow |
|---|---|---|
| 1 | 2 | the request, the base |
| 2 | 3 | the set-up holds |
| 3 | 4 | a wide job |
| 4 | 5 | the start set, with the kind of each change |
| 5 | 6 | the agreed text |
| 6 | 7 | the agreed text, checked; more places that must adapt |
| 7 | 8 | places, pieces, the width the job can have |
| 8 | 9 | the plan and the budget |
| 9 | 10 | ready requests |
| 10 | 11 | starts |
| 11 | 12 | proposed changes |
| 12 | 13 | changes in form |
| 13 | 14 | changes that pass the programs (only where a look is needed) |
| 13 or 14 | 15 | changes that passed their looks |
| 15 | 16 | accepted changes |
| 16 | 17 | the whole change on one copy |
| 17 | 18 | "the whole check passed" |
| 18 | 19 | the person's files, changed once |
| every box of lane 3 | 20 | four token counts per request |
| 20 | 10 | room left under the budget and the plan's lines |
| every step | the record strip | a thin line down, unlabelled; one label at the strip: "every change of state, one line" |

## 5. The loops (draw each as a curved arrow going back; a different line style from the forward arrows)

| # | from | back to | label | how fast |
|---|---|---|---|---|
| A | 12 or 13 or 14 | 11 | "thrown away, made again (few tries)" | seconds to a minute |
| B | 11 | 9 | "the worker lacks text: add it once, send again" | one more pass |
| C | 10 | 11 | "a second start for a slow one" (a short loop on the worker step) | seconds |
| D | 15 | 5 | "the agreed text is wrong or silent: held to the end of the round, the head amends" | a round; three at most |
| E | 17 | 16 | "the whole check failed: find the place, swap in a spare or make it again" | a check |
| F | 20 | 10 | "the meter slows the starts" | every answer |
| G | 19 | 8 | "counted results set the next job's plan" (a long thin arrow along the bottom) | from job to job |

Loop D is the slow loop and the one to draw most clearly: it is what a round is. Write beside it: "only what was
given a changed text runs again".

## 6. Where work waits (a small queue mark, three short bars, with its label)

| at | label |
|---|---|
| before step 5 | "waits for the naming" |
| before step 11 | "waits for the agreed text and its checks" |
| before step 13 | "answers wait for a check slot (kept short)": mark this one as the first queue to form |
| beside step 15 | "places on a contested agreement wait for the end of the round" |
| before step 17 | "everything waits for the last places, then for the whole check" |
| under step 10, in lane 5 | "the whole job waits at the plan's line, and goes on at the reset" |

## 7. The side roads (a narrow band between lanes 2 and 3, leaving step 3 and rejoining at step 15)

Title: "Work that cannot be cut". Five small boxes in a row, each with an arrow from step 3:
"one request (a small job)"; "one hand (places that depend on each other)"; "a pattern (one change at many sites,
applied by a program)"; "a search (no clue where to start)"; "with the person (work no check can judge)".
The second, fourth and fifth are sessions: mark them with a small sign "a session with tools, in a copy". One arrow
from the band to step 15: "proposals, checked like any other". One arrow from loop D to the band: "not settled in
three rounds: one hand takes over".

## 8. Three limits (a strip above lane 1)

Three short labels side by side under the heading "Never traded": "the person's files change once, after the whole
check"; "the job's budget and the plan's lines"; "one writer per text".

## 9. What sets the pace (a small note box, right of lane 5)

"Whichever limit is tightest: first the head, then the check slots or the meter, then the whole check. The record
keeps its name."

## 10. Legend and style

- Forward arrows solid; loops dashed and curved; lines to the record strip thin and grey.
- One colour for lane 3 (model requests); programs in a neutral colour; the person in a third.
- Queue marks in one accent colour, used for nothing else.
- Light background, text readable at a width of about 1,870 points; nothing smaller than the "from" captions.
- Nothing is left out to make it fit: if it does not fit on one row, lanes 2 to 4 may run in two rows with the
  round (steps 9 to 17) as the second.

## 11. What the builder checks before handing it over

20 numbered steps; 6 lane titles; 21 forward arrows or arrow groups, each with its label; 7 loops (A to G); 6 queue
marks; 5 side-road boxes; 3 limits; the line at the top. No file name, id or code anywhere on the picture.
