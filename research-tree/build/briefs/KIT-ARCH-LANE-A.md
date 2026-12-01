# Brief A: workflow engines of genetics and chemistry, and the systems behind them (kit architecture round)

One session, kind analyse, Opus. Read `research-tree/build/briefs/KIT-ARCH-COMMON.md` first; it holds the owner's
words, which outrank this brief, and the rules of reading.

token limit 20 M (expected about 18 M, basis hc1-0110)

Deliverable: `research-tree/build/units/kit-speed/arch/LANE-A.md`

## Why this field

The owner named it twice and corrected the earlier session for reading it as something else: "don't read genetic as
agentic ... I wanted you to look into both of them". Genetics and chemistry have run very large jobs made of many
steps for twenty years, and their engines are built as pipelines of different parts. Two things are wanted: the
mechanisms themselves, and how these systems are composed so that one part covers another's weakness.

## Where to start (find more; these are leads, not a list to tick)

- **Genetics and bioinformatics engines**: Nextflow (the dataflow model: channels and processes, tasks created as data
  arrives, executors, the resume cache), Snakemake (the graph built backwards from targets, checkpoints where the graph
  is re-evaluated after a step, grouping), Cromwell and WDL (scatter and gather, sub-workflows, call caching), CWL and
  Toil, Galaxy, Pegasus (the planner that turns an abstract workflow into an executable one: clustering, data reuse,
  hierarchical workflows).
- **Chemistry and materials engines**: FireWorks (a step may add or change the steps after it), AiiDA (work chains,
  the provenance graph), and the ensemble tools where a learned model steers the runs (Colmena, DeepDriveMD,
  RADICAL's ensemble toolkit): pipelines in which a learning node directs simulation nodes.
- **The layers under them**: pilot jobs and late binding (RADICAL-Pilot), task servers with warm workers (TaskVine,
  Work Queue, HyperQueue, Parsl), nested schedulers (Flux), dynamic task graphs with work stealing and lineage (Dask,
  Ray), speculation and lineage in data systems (Spark; the MapReduce, LATE, Mantri and Dolly texts are held in
  `docs/program/evidence/round3-2026-11-18/papers/budget/`).
- **Teaching and overview material first**: the engines' own architecture and concept documentation; workflow
  community surveys and summit reports; a characterisation of workflow management systems.
- **Learning inside the engine**: prediction of a task's run time and resources before it runs; learned scheduling of
  jobs that are graphs (reinforcement learning over a graph network); what these need and where they fail.

## What to bring back beyond the common form

- **Shapes of work these engines handle that a flat "lead hands out pieces" does not**: a graph not known at the start
  that grows as results arrive; scatter over data found mid-run; steps that rewrite what follows; nesting; reuse of a
  finished step by its inputs; a step restarted alone after failure. For each: the mechanism, what it must know, what
  a coding job's equivalent would be, and whether a model session can supply what the mechanism needs.
- **What they do about the serial start** (planning before anything runs) and about one long step that everything
  waits for.
- **How they decide granularity** (when to merge small steps, when to split a large one) and from what information.
- **The planner and the executor as separate nodes**, and what each is not trusted with.
