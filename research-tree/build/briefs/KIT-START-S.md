# Brief S: published ways to cut a coding agent's turns and the time of each (kit start round, 1 December 2026)

**Brief of a finished round; some of its premises were later withdrawn; see `research-tree/build/KIT-ARCH-CURRENT.md`, section 3.**

Two helpers, kind collect, Sonnet, of the designer session 470516f5. Each takes one part (S1 or S2) named in its start
message and writes `research-tree/build/units/kit-speed/prior/<part>.md`.

token limit 3.5 M each (expected about 3.2 M, basis hc1-0110)

Deliverable: `research-tree/build/units/kit-speed/prior/S1.md`, `S2.md`.

## The owner's words (verbatim; they outrank this brief)

"I think we should ignore the token cost, do proper performance engineering here, maximizing as much throughput and
speed as possible, and using various methods, algorithms". Then, shown three scheduling ideas from a first search
(keep a helper for several pieces, group short pieces, start pieces before the plan is finished): "okok but these three
arent a good enough breakthrough search more or see whether getting the repos and the implementation would give give a
breakthrough in our results and reducing complexity". And, as this round started: "not just that aim for breakthroughs".

So the aim is mechanisms that change the result by a large factor, not small gains: collect first what removes whole
classes of model turns or runs many model outputs at once, and say for each how large a share of an agent's turns it
can remove in principle and what stops it.

## What the first round found (so you do not repeat it; never put our own details into a search or a request)

Measured on past jobs of an AI coding agent: starting a helper takes seconds; what takes minutes is the model's turns
before the first file write, a typical 13 turns with one tool call each, four fifths of the time inside the model, and
the turn that writes a file takes half a minute by itself. So the limit is the number of model turns and the time of
each, in the lead session and in helpers alike. The first round (files `prior/P1.md`, `P2.md`, `P3.md`: read their
entry names only) already covers: running helpers side by side, work trees, task queues, backup copies, grouping short
tasks, speculative tool execution, prefix-cache serving. Do not collect those again.

## The parts

- **S1, fewer turns**: published methods and tools that cut the number of model round trips a coding agent needs to
  find what to change: sending many look-ups in one turn (parallel or batched tool calls, and agents or models built
  for it); the model writing one program that makes many tool calls without a round trip for each (code as action,
  programmatic tool calling, code execution with tools); a map or index of the repository given up front (repository
  maps, symbol graphs, ranked context); retrieval or prediction of the files and places to edit before the agent
  starts; pipelines that localise, edit and check with no agent loop at all; a fast separate searcher that returns the
  context to the main agent; the whole repository, or a large ranked part of it, loaded into a long cached context so no
  look-up turns are needed (and where long context fails); a plan or skeleton written once and then filled in by many
  model calls at once (skeleton first, parallel fill; for code: interfaces first, files in parallel); copies of one
  agent that share its whole context through a cached prefix and each write a different part. For each: what it
  removes, what it needs built beforehand, where it fails.
- **S2, faster turns and faster writes**: published methods and vendor engineering write-ups that cut the time of a
  turn or of writing a file: applying an edit from a sketch with a small fast model, speculative edits and predicted
  outputs (reusing the unchanged text of a file), patch formats against whole-file rewrites; a model per step chosen
  for speed (routing, a small model for mechanical steps); faster output modes and what they trade; what sets the time
  to the first token with a long cached prompt; thinking effort against speed; vendor accounts of why a fast
  coding agent is fast, with what they changed; and any published account of a coding agent's end-to-end time cut by a
  large factor: keep the mechanism that produced it and its conditions, not the figure.

## Rules

- **Privacy (hard)**: no project name, file path, identifier, code or person's name from this repository goes into any
  search or fetch. Search in general terms only.
- **No download.** Web search and reading pages only; no clone, no file saved, no install. The fetch tool returns a
  short summary of a page, not the page: mark every entry "from a summary" unless you quote the source's own words.
- For each work or tool, one entry: name, year, authors or maker; where it is (paper link; repository link); the
  **mechanism** step by step in a few lines; what it **can and cannot do**, with the case where it fails if the source
  gives one; what it needs (training, an index built beforehand, control of the model server, a particular vendor);
  whether it can be used from outside the agent (by instructions, hooks, tools or settings of a shipped coding agent)
  or only by whoever builds the agent or serves the model; for a repository: licence, size if stated, last change.
  **No leaderboard tables, no "X beat Y", no headline gains**: a published gain is not a reason to adopt anything here
  (the owner's rule). A stated speed of a mechanism (tokens a second, calls a turn) is a property and may be kept.
- Aim for the 8 to 12 entries that bear most on the limit named above, most relevant first, then others by name with
  one line each. End with "Not found", and with "Where the code would matter": the entries, if any, whose method cannot
  be understood or reused without reading its implementation, and why.
- Edit no other file. Do not commit, stash, reset or switch branches. Hand back under eight lines: the entries by name
  with one clause each, and your "where the code would matter" list.
