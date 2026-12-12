# Brief: the plan view, proof of concept, second drawing (design, Fable, high)

Written 2026-11-30 ~17:50 UTC by the top coordinator dfb5b020 after he looked at the first drawing
(`C:/planview-poc/shot-1-group.png`, `shot-2-session.png`, `shot-3-step.png`; its hand-back `C:/planview-poc/HANDBACK.md`).
**His words below outrank this brief, `PLANVIEW-POC.md` and every file they point at.**

Deliverable: C:/planview-poc/v2/

## His words, in full (2026-11-30, on the first drawing)

> "Image number 3 is good, I like that, but overall I was also hoping to see like instead of dots, we could have boxes that
> contain a brief summary of that section of the plan, and then a line linking it to the next step, where we do have the
> differentiation between like the categories and the statuses, okay, which I do see that you have done in the images here,
> so that it's easier. Like instead of having all the information on one page, we have one abstraction, and we could take
> off that layer of abstraction by going into some section, some part. It's like traversing a tree. Okay, like that design
> technique of having a tree such that the owner picks an option to see something and goes into that, and the rest is
> hidden from him. And we could also have an option to see the entire bird view from a bird's eye view as well. But that
> would be have to be taken carefully and in from with better visual representations than you did with these three
> pictures. Okay. So as I said before, since we're computer science people, familiar visual representations would help in
> understanding and getting through stuff faster. So take that into consideration. Once you've done, like, we can move
> forward."

## What it asks for (the top's reading; where it differs from his words, his words hold)
- **Boxes, not dots.** Each step of a plan is a box holding a short summary of that part of the plan, joined by a line (an
  arrow) to the next step: a flowchart, the way a programmer draws a procedure. Status and category stay as in the first
  drawing (it kept done, ticked without starting, dropped unfinished, left in progress, not reached apart: keep that
  distinction, carried by shape and label as well as colour).
- **One level of abstraction at a time, entered like a tree.** The top level shows few boxes. He picks one and goes into
  it: its children replace the view and everything else is hidden, with a way back up (a breadcrumb or path, as in a file
  tree or a debugger's call stack). Going down: group of sessions -> one session's plan -> one part of the plan -> one
  step's detail. **Drawing 3 (one step up close) he likes: keep it as the bottom level.**
- **A bird's-eye view as well**, on demand: the whole tree at once. He says this must be drawn carefully and better than
  the first three pictures. Use a representation a computer scientist reads at once (for example a tree or call graph laid
  out top-down with folded subtrees, a control-flow graph, a minimap); choose it from the design skills and say why.
- "Familiar visual representations": data structures and diagrams a CS person already knows (trees, flowcharts / control
  flow graphs, call stacks, state machines, Gantt bars where time matters). No new visual language to learn.
- Where a plan has many steps, group them into parts (the plan's own sections, or the steps between two of its rewrites, or
  the brief's step list); say which grouping you used and why it follows from the data.

## Carry over from the first drawing
Read `PLANVIEW-POC.md` (the data, what a step is, how work is matched to it by time) and `C:/planview-poc/HANDBACK.md` (what
the data has and lacks). Reuse `C:/planview-poc/extract.mjs` and `data.json`; write new files under `C:/planview-poc/v2/`
only. Same sessions unless a better example of a long plan is in the data.

## His standing preferences (owner's memory files, read them: `C:/Users/User/.claude/projects/C--Users-User-Documents-projects-harness-engineering/memory/`)
`feedback-diagrams-pipelines-not-flat-boxes.md`, `feedback-tree-is-nodes-and-lines.md`, `feedback-glance-not-tables.md`,
`feedback-plain-wording.md`, `feedback-readable-without-removing.md`, `feedback-big-picture-not-figures.md`,
`user-prefers-visuals.md`. Plain titles, no catchy headings; readable at about 1870 px wide, light theme.

## Read before designing (r58-0033: the installed skills that help understanding and visualization)
The same skill files the first drawing used (ux-designer, ui-ux-pro-max, dataviz under `C:/Users/User/.claude/skills/`);
look up in them tree navigation / drill-down / progressive disclosure, flowcharts and node-link layout.

## Hand-back
Screenshots, real ones of the running page, one per level plus the bird's-eye view: `C:/planview-poc/v2/shot-*.png`, each
looked at before handing back. `C:/planview-poc/v2/HANDBACK.md` under 150 words, written last: what each shot shows, which
familiar form each level uses and why, what the data could not fill. Then also write
`research-tree/build/rust-handback/A-picture-2.md` with one line pointing at it.
Limits: token limit 6.5 M (expected about 5 M: the first drawing took 4.17 M and this one reuses its extractor); about 80
tool calls; shell calls under 240 s.

## His second message (2026-11-30, ~17:55 UTC), in full; it outranks the reading above

> "Also, you just assume that it's the whole tree at once, drawn in a form a computer scientist, etc., etc. Like, it's not.
> Is it really necessary? Have you looked into the fact that will it always take the form of a tree, or can it also take
> the form of the graph? There has to be flexibility in it so that we don't misrepresent things and confuse me, and I end
> up making bad decisions. You have to take into consideration that the visualizations are accurate shapes that properly
> represent what's going on behind it. We cannot misrepresent. That would bring forth big issues."

What it changes (the top's reading):
- **The shape comes from the data, never assumed.** Before drawing, measure the real structure at each level and write it
  in the hand-back: which links exist (session started session, step to next step, helper started by step, a step's work
  feeding a later step, a unit needing another, a plan rewrite replacing steps, a step redone or gone back to, a helper or
  file shared by two steps, two parents for one node). A level is drawn as a tree only where every node has one parent and
  there are no cross-links or cycles; a DAG where some node has two parents; a graph with its cycles shown where work went
  back. Order in time and order in the plan are kept apart, not merged into one line.
- **Collapsing must not lie.** A folded box that hides children must not hide a link that leaves it (a cross-link or back
  edge from inside to outside stays drawn, to the box's edge); a summary must not claim done where a child is not done.
- **The bird's-eye view is not assumed necessary.** Decide from the data and the design skills whether it earns a place;
  if it does, its form is whatever the measured structure is (tree, DAG, graph), not a tree by default; if not, say why.
- In the hand-back: per level, the structure measured (counts of nodes, of nodes with more than one parent, of cycles), the
  form drawn, and anything the drawing simplifies, said plainly.
