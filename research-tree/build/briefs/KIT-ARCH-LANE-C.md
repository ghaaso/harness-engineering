# Brief C: the structure of code and of work: graphs, learned models, planning (kit architecture round)

One session, kind analyse, Opus. Read `research-tree/build/briefs/KIT-ARCH-COMMON.md` first; it holds the owner's
words, which outrank this brief, and the rules of reading.

token limit 20 M (expected about 18 M, basis hc1-0110)

Deliverable: `research-tree/build/units/kit-speed/arch/LANE-C.md`

## Why this field

The owner: "we had discussed the involvement of AI, LLMs, or graphs, or deep learning ... I'm not sure if you looked
into that properly". The earlier rounds did not. The estimates say the present design is capped by two things: the
lead works alone before anything is handed out, and a piece is one written file. Both are about knowing the
structure of a job before or while it is done: which parts are independent, how large each is, what each will read and
write. That knowledge is what code graphs, program analysis, build systems and learned models exist to supply. This
session finds what each can and cannot supply, and what stands next to it in a pipeline.

## Read first (held here, in full)

- `docs/program/learning/MECHANISMS-NEURAL.md`, `MECHANISMS-DATA.md`, `MECHANISMS-REASONING.md` and
  `COMPARISON-WITH-OUR-WORK-2026-11-25.md`: the owner's learning material; rule 9 requires it before judging any model.
- The owner's own track on predicting the files a task touches: `docs/program/hypotheses/PRIOR-WORK-2026-11-30.md`,
  `GRAPH-TRANSFORMER-HYBRID-2026-11-30.md`, and `bash library/lookup.sh r58-0011` (his scope for that work, the
  generalisation to repositories never seen).
- The scheduling texts already read for the kit: `C:\Users\User\Documents\projects\research-runs\kit-algorithm-2026-12-01\text\`
  (the greedy bound, list scheduling, heartbeat scheduling) for the work and span model of a job as a graph.

## Where to start outside (find more; leads, not a list to tick)

- **When two pieces of work are independent**: the classical conditions on read and write sets; dependence analysis in
  parallelising compilers; what makes a loop or a task graph parallel; where analysis must give up (aliasing, dynamic
  dispatch, generated code). Teaching material first.
- **Build systems as the solved case of "do only what changed, in parallel"**: the framework that describes a build
  system as a scheduler plus a rebuilder; fine-grained action graphs with a shared cache; early cut-off; incremental
  and self-adjusting computation. What a build system knows that a coding job's plan does not.
- **Graphs of code given to language models**: repository maps, code graphs with search and traversal tools,
  localisation without an agent loop, retrieval and reranking of the places to edit; change coupling mined from
  history (files that change together). Leads in `prior/S1.md`.
- **Predicting the shape of a job**: models that predict which files and functions a task will touch, which changes
  will conflict, how long a task will take; what features carry it; how each behaves on a repository it never saw.
- **Language models as planners**: hierarchical task networks, plan first then execute, a plan as a graph, an outline
  filled in parallel, interfaces fixed before the parts are written; where plans made before the work are wrong, and
  what repairs them (replanning, a plan that grows).
- **Splitting below the file**: structured merge, claims on regions, versioned writes (the library's lane on several
  writers: `bash library/lookup.sh structured merge`, `bash library/lookup.sh granule`).

## What to bring back beyond the common form

- **For each kind of knowledge a pipeline needs** (the pieces; their dependencies; their read and write sets; their
  sizes; the largest indivisible part): which node can supply it (static analysis, a graph, history, a learned model,
  the language model itself), when (before the work, in its first turn, as it goes), how wrong it is and in which
  direction, and which node behind it catches the error. This is the owner's pipeline principle applied to the kit's
  hardest question.
- **What cannot be known before the work**, with the reason, and what the solved fields do instead.
- **A learned node, if one is justified**: what it predicts, from what, why it should hold on a repository it never
  saw, what it replaces, and what would refute it. No model is designed or run here; this is the case for or against.
