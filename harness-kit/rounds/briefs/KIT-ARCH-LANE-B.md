# Brief B: AI agent systems as they are built (kit architecture round)

One session, kind analyse, Opus. Read `research-tree/build/briefs/KIT-ARCH-COMMON.md` first; it holds the owner's
words, which outrank this brief, and the rules of reading.

token limit 20 M (expected about 18 M, basis hc1-0110)

Deliverable: `research-tree/build/units/kit-speed/arch/LANE-B.md`

## Why this field

The earlier session told the owner the kit was "in mechanism the same as Claude Code or Cursor". He answered: "I don't
see this level of implementation in Claude Code or Cursor ... you have certain assumptions that you're treating as
facts". That statement came from summaries of pages. This session settles, from the sources themselves, what the
shipped and published systems actually do, what each leaves to the model's judgement, and where each stops; and it
asks his question of the whole field: is anything out there better than what the kit could be, and in what.

## Where to start (find more; leads, not a list to tick)

- **The product the kit sits on, in full**: Claude Code's documentation of subagents, agent teams, workflows, the agent
  view and work trees, forks, hooks, headless and scripted use, cost and limits. For each: what is fixed by the product
  and what is decided by the model each time. (A recorded observation here: at most 20 helpers at once in a session.)
- **Vendor accounts of many agents on one codebase**: Cursor's write-ups on scaling long-running agents and on swarm
  economics; Anthropic's on the multi-agent research system, on building a compiler with parallel sessions, and on
  building effective agents; Cognition's argument against multi-agents and its later writing; OpenAI's and Google's
  documentation of sub-agents. Read the pages themselves.
- **Open systems, where the architecture lives in code or design documents**: OpenHands, SWE-agent, Aider (its
  architect and editor split, its repository map), MetaGPT and ChatDev (fixed pipelines of roles), AutoGen, LangGraph,
  and the orchestrators found in `prior/P2.md`.
- **Papers on several agents writing one repository**: CAID, STORM, the claim and conflict papers and the others in
  `prior/P1.md` section 11; studies of why multi-agent systems fail; studies of how agent systems scale with the number
  of agents (the library holds one: `bash library/lookup.sh hierarchy`).
- **Agent pipelines treated as graphs that are searched or learned**: systems that design or tune the pipeline itself
  (search over agent workflows, optimisation of an agent graph's edges, evolutionary improvement of an agent's own
  code). The owner asked about "AI, LLMs, or graphs, or deep learning" in the kit: say what these methods optimise,
  what they need (a score, many runs), and what they cannot.
- **Speed methods inside one agent**: the plan as a graph with tasks sent out as soon as they are named, speculative
  execution, the separate fast searcher (leads in `prior/S1.md`, `S2.md`).

## What to bring back beyond the common form

- **A table of decisions**: for each system, who decides whether to split, into what, when to hand out, how many at
  once, what happens to a slow or failed part, when work is taken in, how it is checked: fixed by the system, left to
  the model, or absent. This is the direct answer to the owner's objection.
- **Pipelines of different nodes in this field** (planner and worker; architect and editor; searcher and main agent;
  writer and reviewer; integrator): what each node is weak at and what covers it, from the sources.
- **What failed and why**, in the builders' own words (locks, a central integrator, flat teams, perfect commits,
  conflicting implicit decisions), each as a mechanism with its counterexample.
- **His question, answered from readings only**: what the best published system does that the present kit design does
  not, and what none of them does.
