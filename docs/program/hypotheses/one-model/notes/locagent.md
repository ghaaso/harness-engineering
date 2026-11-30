# Chen, Tang, Deng et al., "LocAgent: Graph-Guided LLM Agents for Code Localization" (arXiv 2503.09089, version 2 of April 2025)

**What was read.** All of it: sections 1 to 6, the limitations, appendices A to D, from the arXiv HTML. Figures 3, 4 and 5
came through as captions only (the per-hop and per-category curves); the prompt of appendix D is a picture and was not
read. The reference list was skimmed only to identify the cited forms. Why: the brief names it; it is the published
form in which code links (imports, calls, inheritance) are given to a model, and the rival in which a small tuned agent
replaces a ranker.

## The mechanism

- **The graph.** A directed graph with four kinds of node (directory, file, class, function) and four kinds of edge
  (contain, import, invoke, inherit), built from the syntax tree of each Python file; "a few seconds per codebase"
  (section 1, 3.1). Python only.
- **The sparse index over the graph.** Four layers looked up top to bottom: the entity's full name
  (`path:Class.function`), a dictionary from short name to every entity of that name, BM25 over the entity names, BM25
  over code chunks mapped back to entities (section 3.1).
- **Three tools** for a language model: SearchEntity (keywords to entities, with code shown folded, as a skeleton, or in
  full by how many match), TraverseGraph (a breadth-first walk from given entities, with direction, number of hops,
  node kinds and edge kinds chosen by the model), RetrieveEntity (full code). The walk's output is written as an
  indented tree with full names and edge kinds (section 3.2, appendix A).
- **The agent** follows a fixed chain of steps: extract keywords from the issue; link them to entities; trace "the logic
  flow from fault to failure" by walking and reading; rank the suspects. It runs twice at temperature 1 and the two
  rankings are merged by reciprocal rank (section 3.2, appendix A.2).
- **Tuning.** 433 successful trajectories of a large commercial model on SWE-Bench training tasks plus 335 of the
  once-tuned 32 B model, 768 in all; LoRA, five epochs, contexts up to 128 K tokens; the 7 B model is distilled from
  the same set (section 3.3, appendix C.1.3).
- **Loc-Bench.** 560 issues; the bug reports created after October 2024, past most models' training cut-off; patches
  over five Python files or ten functions excluded; documentation, import lines and comments removed from the targets
  (section 4.2, appendix B).

## What it can do

- **Use exact names cheaply, and this is most of its strength at file level.** The ablation (table 6, the tuned 7 B
  model): removing SearchEntity takes file Acc@5 from 88.32 to 68.98, removing the BM25 layers to 75.18; removing the
  graph walk takes it only to 86.13, and limiting the walk to one hop to 86.86. At function level the walk matters
  more (71.53 to 66.06 without it). Read as mechanism: at the granularity we want (files), the exact and lexical
  channels carry the signal; the graph helps chiefly in choosing the function inside a file and in multi-hop cases.
- **Reach a target the issue does not name, by walking from what it does name.** The paper measures difficulty as
  the code-graph distance between functions named in the issue and the patched functions (appendix C.1.2) and reports
  that all methods fall as the distance grows, agents less steeply (section 5.3, figure 3). The mechanism is a second
  hop: start where the words point, follow calls and imports to the cause.
- **Run a tuned 7 B agent locally at a few rounds per issue.** Table 5: six rounds per issue for the 7 B model, nine
  for the 32 B. The paper gives prices, not tokens; at its stated $0.14 per million input tokens the 7 B model's $0.05
  per example implies on the order of a few hundred thousand tokens per issue (my arithmetic from the footnote of
  section 5.5, not a figure of the paper; it assumes most cost is input).
- **Keep the index fresh for free.** Rebuilt from source in seconds; nothing learned per repository. That is our R3
  (no identities) met by construction.

## What it cannot do, with the counterexample

1. **Be cheap in the sense we need.** A few hundred thousand model tokens and several model calls per question is the
   cost of the agent we want to save, not a saving on it (section 5.5, my estimate above). Counterexample: an issue that
   names the file outright ("crash in `parsers/csv.py` line 40"): the agent still extracts keywords, searches, walks and
   ranks, twice.
2. **Rank many files.** Agentless-style and agent methods emit a short list; the paper itself notes Agentless
   "identifies only a limited number of locations" (section 5.3). An agent's answer is a handful of suspects, not a
   ranking of every file; recall past the handful is not defined.
3. **Use history.** Nothing about which files change together. Counterexample: a change to a schema file that, by the
   repository's habit, always comes with a migration and a fixture file: no call or import joins them, so the walk
   cannot reach them and the words of the issue need not name them.
4. **Separate learned skill from recall of public code.** On SWE-Bench-Lite (public, pre-cutoff) the plain code
   embedder reached file Acc@5 84.67 (table 4); on Loc-Bench's newer issues its file Acc@5 is 74.29 and Acc@10 80.89
   (table 7). Every method drops on the newer set. The paper reads this as contamination of the older benchmark plus a
   wider mix of categories; the two causes are not separated. For us it is a warning that a test on public, old issues
   overstates any model built on pretrained weights.
5. **Transfer its graph beyond Python** (section 3.1, limitations): the syntax-tree parser and the edge kinds are per
   language.
6. **Learn from failures.** Only successful trajectories were kept (section 3.3), the same selection as SweRank's
   consistency filter seen from the other side: what the teacher could not find, the student never sees.

## What it means for the decisions

- **Exact names first.** The cheapest channel (the issue or trace names a path, a class or a function; resolve it
  through a name dictionary) carries most of the file-level signal. Our first stage must have it as a channel of its
  own, not only as words inside a dense vector (SweRank's retriever has no such channel).
- **The graph's role is the second hop, not a model.** What the walk supplies is "start at what the question names,
  go one or two links out". That can be done without an agent: take the first stage's top files and the files named in
  the question, add their import and call neighbours to the shortlist, and let the reader score them. It is the cheap
  form of TraverseGraph; LocAgent's own ablation says one hop keeps most of the file-level effect (86.86 against
  88.32).
- **Post-cutoff testing is mandatory.** Any design that starts from pretrained weights must be tested on issues
  created after the weights' cut-off, in repositories outside the training set, or its score is partly recall.
- **A tuned small agent is a rival only where the ranker is unsure.** Its cost is tens to hundreds of times a ranker's.
  It belongs, if anywhere, behind the ranker as an escalation for the hard cases, which the coding agent itself already
  is.
