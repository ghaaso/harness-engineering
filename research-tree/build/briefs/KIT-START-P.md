# Brief P: published work on running many agents or jobs in parallel (kit start round, 1 December 2026)

**Brief of a finished round; some of its premises were later withdrawn; see `research-tree/build/KIT-ARCH-CURRENT.md`, section 3.**

Three helpers, kind collect, Sonnet, of the designer session 470516f5. Each takes one part (P1, P2 or P3) named in its
start message and writes `research-tree/build/units/kit-speed/prior/<part>.md`.

token limit 3.5 M each (expected about 3.2 M, basis hc1-0110)

Deliverable: `research-tree/build/units/kit-speed/prior/P1.md`, `P2.md`, `P3.md`.

## The owner's words (verbatim; they outrank this brief)

"I was also thinking that from I previously researched that this harness kit parallelization maximization parallel
performance engineering has been already done and published for genetic engineering. So uh, we could research, find
them, download their repos, and actually compare their work with ours and see where theirs is better than ours, and
actually adopt the better ideas from there." Asked which field he meant, agentic engineering (AI coding agents run in
parallel) or genetics pipelines, he answered: "both of them".

## What we build (so you know what is relevant; never put any of this into a search or a request)

A method that makes an AI coding session finish a job sooner by handing pieces of it to helper sessions that run side
by side. What limits it today: a helper takes minutes and many model turns before its first file write; most pieces are
shorter than that; helpers of one job are slow together; work that fails its test is redone; one final test run.

## The parts

- **P1, papers**: published methods that make language-model agents faster by running steps in parallel or ahead of
  time: planning that hands tasks out as a graph, parallel tool calls, speculative or ahead-of-time execution of agent
  steps, starting work before a plan is finished, asynchronous tool use, sharing or reusing a model's cached prefix
  between parallel agents, several coding agents on one repository.
- **P2, tools in use**: open-source tools and vendor engineering write-ups that run several AI coding agents side by
  side on one codebase (separate work trees, teams or swarms of agents, planner and workers, background agents), and
  the vendors' own documentation of how their coding agents start and run helper agents.
- **P3, genetics workflow engines**: the workflow engines of genetics and bioinformatics and the scientific workflow
  systems behind them: how they schedule many tasks, and above all what they do when a task is shorter than the cost of
  starting it (grouping or clustering of small tasks, job arrays, warm workers or pilot jobs, containers kept running),
  when tasks of one run are slow together, and how they reuse finished work.

## Rules

- **Privacy (hard)**: no project name, file path, identifier, code or person's name from this repository goes into any
  search or fetch. Search in general terms only.
- **No download.** Web search and reading pages only; no clone, no file saved, no install. The fetch tool returns a
  short summary of a page, not the page: mark every entry "from a summary" unless you quote the source's own words.
- For each work or tool, one entry: name, year, authors or maker; where it is (paper link; repository link); the
  **mechanism** in two or three lines (what it does, step by step); what it **can and cannot do**, with the case where
  it fails if the source gives one; what it assumes that may not hold for coding sessions; for a repository: licence,
  size if the page states it, when it last changed. **No leaderboard tables, no "X beat Y", no headline gains**: a
  published gain is not a reason to adopt anything here (the owner's rule).
- Aim for the 8 to 12 entries that bear most on the limits named above, most relevant first, then a short list of
  others by name with one line each. End with "Not found" for what you looked for and did not find.
- Edit no other file. Do not commit, stash, reset or switch branches. Hand back under eight lines: the entries by name
  with one clause each, and which repositories you judge most worth reading in full.
