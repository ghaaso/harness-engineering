# The session tree, next step: point by point, then one pipeline (brief, 2026-12-02)

The owner's words below outrank this brief. Where they disagree with it, follow his words and say so in your output file.
State file of this step: `research-tree/build/CONTEXT-TREE-PIPELINE-STATE.md` (cap 15 M tokens, agreed by the owner).

## His words, unedited

Today, to the top session:

> Take the session-tree work forward from the round-two state file; my words on building are its last log entry.
>
> 1. Have a fresh session read the second design in full and tell me, point by point, how it answers: the write side, delivery at every step, context bloat, the fixed start, and the lookup. For each: which decision answers it, from which field, and what stays open until tested.
> 2. If nothing there blocks it, put it together as one pipeline: this design as the window part of harness kit v2, the knowledge store as its store (say where that track falls short for this use and how it is tuned), and a trained ranker as a slot that must beat the untrained path on repositories it never saw. One architecture document and one picture.
> 3. How the pieces cooperate is a later, separate question: list the open points, do not solve them now.
> 4. Nothing is built before my pass. Ask me for the cap first.

> Also, from now here on forwards, I need you to be very careful and be very enforcing about the fact that we have to use the orchestration document we prepared and set up, because that we are using very bigger models where bigger models and smaller models would give the same output, and very higher effort levels where lower effort would be better than the higher effort, like all of that nuance. So setting up and following that orchestration document would be so much more token efficient and faster. And don't give birth to a new orchestration document that you guess on your own. There's already established rules and documentation on this. Go look at that, okay, before doing anything.

His answer to the cap: "Yes, 15 M (Recommended)".

Earlier today, to session C (also the last two entries of the Log in `research-tree/build/CONTEXT-TREE-ROUND2-STATE.md`):

> doesnt the knowledge store work the model treaning etc we're doing fix the lookup problem?

> V2's rule of no trained part may have its own reasons, but wouldn't a trained part actually boost and provide us breakthroughs? If it would, then we should consider a trained part. Okay. And secondly, my point was not that whether it mentions knowledge store or not, the knowledge store could work as a fix for the limitations of this architecture or design. And where the knowledge store is lacking and not focused, we could tune and implement the knowledge store accordingly so that it works for here as well, and we can use it as one piece in the entire whole pipeline. That is my point. Understood? So if there are other bottlenecks left, let me know.

> I thought this whole research we did on the genetics and all of, I don't know, all of those fields, astronomy, rocket science or whatever, fixed that context bloating stuff and the delivery at each tab, the right side. Like these are not big issues. Like these aren't like proper big issues that we would be like, oh, so this is too hard, this can't be fixed, etc. Which is a bit weird for me. And I want this. If these can be resolved, and want to build this. If the design is like actually possibly could give us a breakthrough, we'll make this the harness v2 kit, all of the other pieces, and then uh, plug all of them together as a part of a one full whole pipeline. And once that's done, we'll start fixing on how they cooperate or not. That's a separate issue in itself.

His purpose for the tree (first given 2026-11-13; ruling r58-0063): every session's context window is kept in its best range by itself, modelled on the whole of database B-tree engineering, plugged into kit v2. His words for it: `research-tree/build/briefs/CONTEXT-TREE-BRIEF-2026-12-02.md`, section 2.

## Settled

- The second design is the window part: `docs/program/hypotheses/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md`, its notes `docs/program/hypotheses/CONTEXT-TREE-2-2026-12-02.notes.md`, its picture `docs/program/hypotheses/context-tree-2/context-tree-2.png`.
- His five points, as session C read them: **the write side** (he said "the right side": how entries are written into the store and come to be trusted); **delivery at every step** ("at each tab": what reaches a session at the moment it acts); **context bloat** (what may enter a running window, and what keeps it in range); **the fixed start** (what every fresh session carries before its first piece of work); **the lookup** (how a session finds what it needs).
- A trained part is used where it would lift the result. Kit v2's "no trained part" is a test to pass, not a ban: the part must beat the untrained path on repositories it never saw.
- The knowledge store is one piece of the pipeline. Where it falls short for this use, it is tuned.
- How the pieces cooperate is a later question. List its open points; do not solve them.
- Nothing is built, installed, downloaded, run or measured. No question goes to the owner.
- No helpers and no child sessions. Each session reads its own material (CLAUDE.md rule 9). Models and efforts follow `harness-kit/ORCHESTRATION.md` and `.claude/hooks/tier-routes.json`.
- Every claim is marked measured, observed, quoted or hypothesis (r57-0010). Plain words; no catchy titles.
- Do not name an output `report.md`. Keep each shell call under 240 s.
- At the window line, write a checkpoint into the state file's Log and stop.

## Session 1: the point-by-point reading (kind read; Sonnet, medium effort)

Read in full: the hypothesis and its notes. Look at the picture.

For each of the five points, write:
- which decision or decisions answer it, by the design's own number, name and section;
- the field each comes from, with the teaching source it cites;
- what it does, in two or three plain sentences;
- what stays open until tested: the design's own conditions that would refute it, and its untested parts;
- **blocks** or **does not block**. A block is a point that no decision answers, or two decisions that contradict each other. A part that is not yet tested is not a block.

Output: `docs/program/hypotheses/context-tree-pipeline/FIVE-POINTS-2026-12-02.md`. Its last line, written last: `DONE <UTC time>`.
Return in under 300 words: one line per point (which decision answers it, block or not), and the path.
token limit 2 M (expected about 1 M, basis r58-0102)

## Session 2: the architecture (kind analyse; Opus, high effort)

Starts only if session 1 finds nothing that blocks.

Deliver one architecture document of the pipeline as one whole:
- the second design as the window part of harness kit v2;
- the knowledge store as its store: where that track falls short for this use, and how it is tuned;
- a trained ranker as a slot that must beat the untrained path on repositories it never saw, and what happens when it does not;
- at the end, the open points on how the pieces cooperate, listed but not solved.

For each decision that joins two pieces, use the hypothesis form of rule 9: the alternatives, their strengths and weaknesses for our use, why the choice follows, and what would refute it.

Read in full yourself. Session 1's file is a map, never the basis of a choice.
- The second design and its notes.
- `harness-kit-v2/ARCHITECTURE.md`, `harness-kit-v2/README.md`, `research-tree/build/KIT-ARCH-CURRENT.md`.
- `docs/program/KNOWLEDGE-STORE-DESIGN-2026-11.md`: section 0 and sections 3 to 7 in full, the rest where needed. It is 300 K characters; section 12 is the record of critiques.
- `docs/program/hypotheses/one-model/ONE-MODEL-HYPOTHESIS-2026-11-30.md` and `PIPELINE-DETAIL-2026-12-01.md` in the same folder: the trained ranker and the untrained path.
- Session 1's file.

Output: `docs/program/hypotheses/CONTEXT-TREE-PIPELINE-2026-12-02.md`. Its last section, **Picture**, gives the picture's content:
- one lane per piece;
- the steps in each lane, in order;
- the lines between the pieces;
- every label a few plain words.

Its last line, written last: `DONE <UTC time>`.
Return in under 2 K tokens.
token limit 9 M (expected about 6 M, basis hc1-0110 and the Opus design sessions of this work, 2.51 to 4.24 M counted in `research-tree/build/CONTEXT-TREE-STATE.md`)

## Session 3: the picture (kind build; Sonnet, medium effort)

Draw one picture from the **Picture** section of the architecture document. Adapt `docs/program/hypotheses/context-tree-2/build-diagram.mjs` or `harness-kit-v2/diagram/build-diagram.mjs`.

His rules for pictures:
- each piece is a pipeline that connects to the next;
- small parts are folded under named steps;
- the processes show at first glance;
- nothing is cut;
- plain words;
- top-down layout;
- light background, readable at about 1870 px wide.

Open the rendered PNG at full size and fix what does not read before you finish.

Output in `docs/program/hypotheses/context-tree-pipeline/`: `build-diagram.mjs`, `context-tree-pipeline.drawio`, `context-tree-pipeline.png`, `context-tree-pipeline.svg`. Last, add one line to the state file's Log: `<UTC time>, session 3: DONE`.
Return in under 300 words.
token limit 2 M (expected about 1 M, basis r57-0173)

## Session 4: the build plan (kind analyse; Opus, high effort)

**His words after the architecture, unedited.** His pass: "Yes, it passes". His answer to the planning cap: "Yes, 7 M (Recommended)". The question he answered said:

> Planning the build of the session tree pipeline. One Opus session at high effort writes the build plan by our orchestration guide. The plan puts the pieces in the order the design wants them tested: first a count over past sessions of how often exact names would have found what was needed, then the hook on one session, then the write path, then routing. For each piece it gives the model, the effort, the limit and the hand-over point, and it states the cap the build needs. It adds no rule of its own, and nothing is built or run until you agree the plan and its cap.

**What to deliver.** The build plan of the passed pipeline, in the form of the earlier build plans (`research-tree/build/RUST-ORCH.md` is one). It applies `harness-kit/ORCHESTRATION.md` and `.claude/hooks/tier-routes.json` and answers what r57-0034 asks:
- the pieces of the build;
- for each session: its role, model and effort;
- its limit, with the expected figure and the basis record;
- its window and its hand-over point;
- how tokens spread over the token windows and the context windows;
- when a new session starts;
- the cap the build needs, priced piece by piece.

**Where every number comes from.** The plan adds no orchestration rule of its own (r58-0077):
- every model and effort comes from the routes;
- every limit comes from the guide's role table or a counted record;
- every number is marked measured, observed, quoted or hypothesis.

**Order.** Follow the architecture's own order of tests:
1. First, the counts over past sessions. They ask whether exact names would have found what was needed, and they include the other first counts that decide the lookup.
2. Then the hook on one session, with a hand-made store and one map.
3. Then the write path.
4. Then routing.

Each later piece starts only if the count before it does not refute its part. Say which result of each count changes the plan, and how.

**For each piece, also say:**
- what is built;
- what is run (an experiment needs his word, CLAUDE.md rule 3; name each one with its source and size);
- what it rests on in kit v2 that is not built yet;
- where the tuned knowledge store and the ranker slot come in.

The ranker's training is a build of its own (the file-finding model): say how this plan meets it, not how it is trained.

**Read:**
- the architecture, `docs/program/hypotheses/CONTEXT-TREE-PIPELINE-2026-12-02.md`, in full;
- `harness-kit/ORCHESTRATION.md` and `.claude/hooks/tier-routes.json`, in full;
- `research-tree/build/RUST-ORCH.md`, for the form;
- `harness-kit-v2/ARCHITECTURE.md` and `research-tree/build/KIT-ARCH-CURRENT.md`, for what kit v2 is;
- the second design's sections on its order of tests;
- section 10 of `docs/program/KNOWLEDGE-STORE-DESIGN-2026-11.md` (the store's phases), where they meet this build;
- `research-tree/build/MODEL-BUILD-ORCH.md`, for the ranker.

Find out what of kit v2 exists today from the repository (`harness-kit/`, `harness-kit-v2/`), not from memory.

**Output.** `research-tree/build/CONTEXT-TREE-BUILD-PLAN.md`. Its last line, `DONE <UTC time>` from the clock, is written last.
- Return in under 2 K tokens.
- No helpers, no questions to the owner; build and run nothing.
- At the window line, write a checkpoint into the Log of `research-tree/build/CONTEXT-TREE-BUILD-PLAN-STATE.md` and stop.

token limit 5 M (expected about 3.5 M, basis r58-0200)
