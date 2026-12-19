
## Failures, checks and loops in systems of several agents (groups 3, 7 and 8)

### S3a-13. Where runs of several agents fail: fourteen kinds, their shares, which are fatal
- From: `ACC-P45` P45-4 (MAST l.15-46, 279-296, 483-506), P45-5 (l.283-286), P45-8 (l.353-355, 509-569), P45-9
  (l.355, 805-811), P45-12 (l.581-664), P45-13 (l.1196-1209), P45-14 (l.1213-1245), P45-15 (l.565, 1386-1562).
- In the field: 14 failure kinds in three categories, placed by the stage where the cause arises. Shares over 1,642
  labelled traces: system design 44.2 %, misalignment between agents 32.3 %, task verification 23.5 %; the largest
  kinds: step repetition 15.7 %, mismatch of reasoning and action 13.2 %, unaware of the end condition 12.4 %, not
  keeping to the task's statement 11.8 %, wrong verification 9.1 %, no or partial verification 8.2 %, derailment
  7.4 %, not asking for clarification 6.8 %, ending too early 6.2 %; loss of history 2.8 %, conversation reset
  2.2 %, ignoring the other's input 1.9 %, not keeping to the role 1.5 %, withholding 0.8 %. Whole systems failed
  on 41 % to 86.7 % of their tasks. Which kinds are fatal (table 7): "Successful runs are not failure-free";
  unawareness of the end condition and withholding "appear almost exclusively in failed runs" (0 % of successful
  runs; 10 to 11 % and 5 to 5.6 % of failed ones); the verification kinds "appear frequently even in successful
  runs" (wrong verification in 20.0 and 16.7 % of successes, 25.0 and 27.8 % of failures). The profile follows the
  build: a system with procedures written into its prompts has "60-68% less failure" in the first two categories
  and "1.56x more" verification failure than one with explicit test phases; a star with no fixed workflow ends
  early; within one system one model shows 39 % fewer design failures than another (P45-8, P45-9). A harder
  benchmark gives more failures per trace (0.53 / 1.33 / 0.37 against 1.19 / 1.21 / 0.67 by category; the text and
  the table disagree on one cell, P45-14). Categories correlate 0.17 to 0.32, kinds up to 0.63 (P45-12). Verifiers
  "perform only superficial checks, despite being prompted to perform thorough verification"; cases: an executor's
  "The above output is just an example" taken as passed tests, an editor reporting an edit that was not made
  (P45-15). Better role statements alone: +9.4 % success with the same model (P45-5). Conditions: the shares differ
  with the set of traces (1,642, 150, 210); "we do not claim MAST is exhaustive"; systems were not run on the same
  tasks; the causes given for a build are "potentially".
- In the kit: `TRANSFER.md` group 3, points 6 and 7: the kinds of fault to plant and to write into later looks,
  here with their frequencies in the field.
- Law carried: none. A mapping [mine]: a worker of one request whose state a program holds has no turns, so four
  kinds cannot arise in it (step repetition, loss of history, conversation reset, unawareness of the end): 33.1 %
  of the labelled failures. Three kinds need a second agent in conversation (not asking, withholding, ignoring):
  9.5 %. What stays for any single request: not keeping to the task's statement 11.8 %, mismatch of reasoning and
  action 13.2 %, the three verification kinds 23.5 %.
- Condition carried: the shares are of labelled failures in conversation systems, not rates per job. They order the
  kinds for the kit's planted set and do not predict how often the kit shows them.
- Size carried: the mapping above; no rate for the kit.
- Group: 3
- Competes with, depends on: S3a-15 (how the kinds are made), S3a-14.
- Opened: account only.

### S3a-14. Who may end a run; checks at more than one level
- From: `ACC-P45` P45-7 (MAST l.293-296, 360, 819), P45-10 (l.848-852, 1261-1352), P45-11 (l.854-884, 1356-1383).
- In the field: "sole reliance on final-stage, low-level checks is inadequate"; named forms: outside knowledge,
  "collecting testing output throughout generation", and "multi-level checks for both low-level correctness and
  high-level objectives". Sizes: one added check of the task's high-level objective: +15.6 % success on a set of
  programming tasks, same model. Two reworked systems: (mathematics) three roles in which "only the Verifier can
  terminate the conversation", may not decide before both solutions are in and may not use "assumed values": 84.25
  to 88.83 with one model (p = 0.03), 84.75 to 85.50 with another (p = 0.4); a verification section in the prompt
  alone: 89.00 and 89.75. (software) only a superior may end a conversation; then the graph is made cyclic and
  "terminates only when the CTO agent confirms that all reviews are properly satisfied, with a maximum iteration
  cutoff": 25.0 (as built), 34.4 (prompts), 40.6 (topology) on 32 tasks; "topology-based changes are more effective
  than prompt-based changes for both systems". Conditions: "the presence of a verifier is not a silver bullet";
  the changes "do not constitute substantial improvements"; the effect varies with the model; the cap is not given.
- In the kit: the gate held at each place and the job's gate (`TRANSFER.md` group 3, point 8): the end of work is
  decided by the check, not by the worker.
- Law carried: a run ends if and only if the verifying part confirms, or a cap is reached.
- Condition carried: where a program holds the end, the first half is met by construction. The check of the
  objective ("does this meet what was asked") is a look by a model wherever no program can make it: the record's
  section 5, row 10.
- Size carried: +15.6 points for one look at the objective; +6 points (34.4 to 40.6) for moving the end from the
  prompt into the structure, on 32 tasks.
- Group: 3
- Competes with, depends on: `TRANSFER.md` section 5, row 10; S3a-16 (caps).
- Opened: account only.

### S3a-15. Kinds of fault made from traces; a model as judge, and how far it agrees with people
- From: `ACC-P45` P45-1 (MAST l.50, 166-223, 281), P45-2 (l.224-252, 273), P45-3 (l.253-274, 1247-1258); `ACC-O3`
  O3-15 (AFlow l.987-1314).
- In the field: kinds are built from traces with no hypothesis set beforehand, "until we reach theoretical
  saturation, where further data analysis does not yield new failure mode insights": 150 traces "each averaging
  over 15,000 lines", six annotators, over 20 hours each. Definitions are settled by rounds: three annotators label
  five traces apart, disagreements are resolved, definitions changed; three rounds, about 10 hours of resolving,
  kappa 0.88; unchanged on two new systems and two new benchmarks: 0.79. A model judge given the definitions and
  examples: accuracy 0.89 and kappa 0.58 without examples; with them accuracy 0.94, recall 0.77, precision 0.833,
  kappa 0.77; then 1,642 traces at $1.8 a trace on average. Cannot: kinds with like symptoms (correlation up to
  0.63) may be conflated; a system that gives no full trace cannot be labelled. A judge in place of a scorer
  (AFlow, O3-15): four scales of 1 to 5 summed to 20; over eight rounds judge and three people move together, and
  in one round the judge gives 17.6 where the people give 9.7 (read by order from a flattened table). A third
  judge, blind to the outcome: 90 % agreement, kappa 0.67, on 30 conversations (S3a-10).
- In the kit: `TRANSFER.md` group 3: the table of kinds behind the planted faults, and what may be claimed for a
  look by a model.
- Law carried: add kinds until new traces add none; take a judge only at a measured agreement with labels made
  apart by people.
- Condition carried: full traces: met if the kit's record keeps every request and answer. The kinds have to be made
  from the kit's own traces: the field's are of conversation systems (S3a-13).
- Size carried: [mine] a judge with recall 0.77 misses 23 % of the failures people labelled: m of about 0.23 for
  that look on those kinds, against the record's ceiling for a model's look, "no better than the operator's 1 in
  10". The kit's m: Q10.
- Group: 3
- Competes with, depends on: S3a-55 (a judge that knows the outcome); `TRANSFER.md` section 5, row 10.
- Opened: account only.

### S3a-16. Nested loops with bounded tries and a wider reach at each level
- From: `ACC-P48` P48-1 (SWE-AF l.3, 26-59), P48-3 (l.73), P48-7 (l.116-153), P48-8 (l.108-112, 155-165), P48-9
  (l.167-176), P48-13 (l.243-259).
- In the field: "concentric control loops with increasing blast radius and decreasing frequency", set against "flat
  retry logic — the same agent retries the same task with no change in strategy, context, or scope". Inner loop,
  coder and reviewer: "up to max_coding_iterations (default: 5) per issue"; a block is "reserved for security, crash
  and data-loss concerns"; it escalates "when the same blocking finding survives the stuck window (three fix
  iterations) or the iteration budget is exhausted". Middle loop, an advisor, "max_advisor_invocations (default:
  2)", with five actions: retry with relaxed criteria ("Dropped criteria become technical debt"), retry with
  another strategy, split, accept with debt, escalate; on its last call the prompt says so. Outer loop, a replanner
  that sees the whole state: continue (skipping what depends on the failed, with failure notes), restructure the
  remaining graph, reduce scope, abort; "if the replanner agent itself fails ... the system defaults to CONTINUE,
  not ABORT". A changed plan is applied in five steps and the levels computed again, completed work counting as
  satisfied; kept: "no cycles, no orphaned dependencies, no lost state". Review of the architecture: "up to
  max_review_iterations + 1 rounds ... If the loop exhausts, the last revision is auto-approved"; "a revision that
  cannot finish costs the revision, not the whole plan". The verify and fix loop: "up to max_verify_fix_cycles + 1
  times". Sizes: "a typical build orchestrates 400-500+ agent invocations across 22 specialized roles". The text is
  an architecture document; it reports no measured outcome.
- In the kit: `TRANSFER.md` group 7 (the way back and the way out) and group 3, point 4 (few tries).
- Law carried: every loop has a cap and an exit upward to a loop of wider reach; when the deciding step itself
  fails, the default is to go on. [mine] the most requests one flagged issue can take before the outer loop:
  (1 + 2) coding loops x 5 iterations x 4 calls = 60.
- Condition carried: none of it is measured; the caps are the makers' defaults. Whether a model can choose among
  the five actions better than a fixed rule is not shown.
- Size carried: the defaults 5, 3 and 2, and 2 or 4 calls an iteration (S3a-18).
- Group: 7
- Competes with, depends on: `TRANSFER.md` section 5, row 4 (back for a computed number of passes, or one or two
  tries and discard): a third form here, a change of strategy or scope before the next try. Row 3: sub-issues and a
  changed plan enter at the level's barrier. List (d).
- Opened: account only.

### S3a-17. Accepted incompleteness written down as typed debt and passed on
- From: `ACC-P48` P48-12 (SWE-AF l.217-239).
- In the field: a relaxed criterion or an accepted gap becomes an item {type: dropped_acceptance_criterion,
  missing_functionality or unmet_acceptance_criterion; the criterion; the issue; severity high, medium or low; a
  justification}; issues that depend on it "receive debt_notes" at the start of every iteration; after a failure
  they receive notes "explaining what was expected vs. what was delivered"; the debt "surfaces in the final PR
  body". No sizes.
- In the kit: `TRANSFER.md` group 7, point 1 (a worker hands back, untouched and named, what it does not do) and
  group 8 (what the record must hold for a successor).
- Law carried: none; a schema of three types and three severities.
- Condition carried: in the field a model decides what is accepted; by what rule the kit would is not given.
- Size carried: none.
- Group: 8
- Competes with, depends on: S3a-16 (two of its five actions make debt); `TRANSFER.md` group 3 (a required
  accuracy per place leaves no room for an accepted gap unless the hand-back names it).
- Opened: account only.

### S3a-18. Checking in proportion to risk, set when the work is planned
- From: `ACC-P48` P48-4 (SWE-AF l.75-88), P48-15 (l.283-295).
- In the field: the planner attaches to each issue a block with estimated_scope (trivial, small, medium, large),
  touches_interfaces, needs_new_tests, review_focus, risk_rationale and needs_deeper_qa. "Default path (2 LLM
  calls): Coder → Reviewer"; "Flagged path (4 LLM calls): Coder → QA + Reviewer (parallel) → Synthesizer", for work
  "touching interfaces, large scope, unfamiliar territory"; the QA role "writes and runs tests independently".
  Decided once, at planning. No measured outcome.
- In the kit: `TRANSFER.md` group 3, points 1 and 2: how many looks a kind of place gets.
- Law carried: none from the text. The record's law, n at least ln(e/e0) / ln(m), is what would size the count;
  here n is one or two, by a planner's flag.
- Condition carried: the flag is a model's judgment of risk. The record's count needs e0 and m per kind of place
  (Q8, Q10): not measured.
- Size carried: 2 against 4 requests per iteration.
- Group: 3
- Competes with, depends on: a count computed from measured shares against a flag set by a planner (list (d)).
- Opened: account only.

### S3a-19. The whole state saved at every boundary; resume; a chain of who made what
- From: `ACC-P48` P48-14 (SWE-AF l.263-279), P48-17 (l.321-372), P48-34 (Codeswarm l.163-175), P48-35 (l.262-326).
- In the field: the full state of the graph is written "at every significant boundary" (after set-up, before and
  after each level, after a split, after a replan, at the end); resume "skips already-completed levels"; the
  reason given: as workflows grow "the probability of some interruption approaches 1", and "a build that takes 30
  minutes and fails at minute 25 must not restart from minute 0". Codeswarm: resume "reconciles router project
  state against durable task branches"; assigned tasks are recovered or reset, workers may be replaced; workers
  write line-by-line mailbox files; and "active-worker recovery now requires a fresh per-worker heartbeat rather
  than weak PID-only evidence", which "prevents dead local swarms from being resurfaced as running after restart".
  Provenance: every call between agents is signed with the caller's and the target's identity, hashes of input and
  output, and a time; the chain lets any output be traced "all the way back to the original goal". No sizes.
- In the kit: `TRANSFER.md` group 8 (state outside the worker); v2's ledger.
- Law carried: after a loss, work resumes from the last boundary: the loss is at most what lies between two
  boundaries (a level there). [mine] where a worker is one request and each landed place is a boundary, the loss is
  at most one place.
- Condition carried: a worker counts as alive by a fresh heartbeat, not by a process still existing.
- Size carried: none in the texts.
- Group: 8
- Competes with, depends on: S3a-4 (levels), `TRANSFER.md` group 8, point 5.
- Opened: account only.

### S3a-20. A small shared store, written at fixed points of the work
- From: `ACC-P48` P48-16 (SWE-AF l.299-317).
- In the field: five keys: conventions of the code (written by the first successful coder, read by all later
  ones); failure patterns ("Last 10 failure patterns with issue context"); bug patterns ("Last 20 common bug types
  with frequency and affected modules"); interfaces per issue (written on completion, read by the issues that
  depend on it: exported interfaces, created files, test status); build health. It is "not a vector database or
  retrieval system — it's a simple key-value store with structured schemas, updated synchronously at known
  lifecycle points", and it is "injected into every coding iteration". Optional; no measured effect.
- In the kit: `TRANSFER.md` group 8, point 1: the slow things a coarse record loses (a naming, a convention) are
  here one key, written once. The interfaces key is a margin made from finished work (S3a-7). The two caps are a
  fixed store (group 9 (b)).
- Law carried: none.
- Condition carried: the entries are written by models; the record wants its facts from programs (group 8, point 6).
- Size carried: caps of 10 and 20. [mine, by R1] text put into every request is paid at every request unless it
  stands in the shared prefix.
- Group: 8
- Competes with, depends on: `TRANSFER.md` group 4, point 9 (what is remembered grows less the more is held).
- Opened: account only.

### S3a-21. A chain of planners that ends in a graph of self-contained work items
- From: `ACC-P48` P48-2 (SWE-AF l.63-98).
- In the field: five agents in a row (requirements, architecture, its review, a sprint planner, issue writers)
  turn a goal into "a dependency graph of work items, not agents. Agents are execution machinery; the DAG is the
  plan". Each item carries acceptance criteria, its dependencies, the files to create and to modify, and guidance;
  the issue writers "fan out in parallel across all issues, writing self-contained issue specs with full context so
  each coder agent can work independently". No sizes.
- In the kit: the cut of `TRANSFER.md` group 1 with models on the default path (v2's part 4); the self-contained
  item is a place's request with its margins.
- Law carried: none.
- Condition carried: every step is a model's; the file lists are a planner's forecast, not a program's finding.
- Size carried: five model stages before any work starts.
- Group: 1
- Competes with, depends on: `TRANSFER.md` section 5, row 11 (who draws the borders); S3a-29 (one planning request).
- Opened: account only.

## What a worker is, what it is given and how it is called (groups 5, 6, 8 and 9)

### S3a-22. Roles with fixed tools and typed outputs; a model per role
- From: `ACC-P48` P48-18 (SWE-AF l.376-419), P48-19 (l.421-466), P48-39 (Codeswarm l.203-238); `ACC-P46` P46-8
  (ADAS l.2165-2167).
- In the field: "22 specialized agents ... Each agent is a reasoner endpoint with typed input/output schemas and a
  defined tool set": planners read only; the reviewer reads and runs but does not write; coder and tester have all
  tools; the synthesiser has none. The model is resolved in order: "runtime defaults → models.default →
  models.<role>"; one runtime's base is a middle model and its synthesiser a small one. Codeswarm resolves a
  worker's runtime and model by five steps, and with a value missing the "launch fails rather than silently running
  with incomplete auth". ADAS: a strong model designs, a cheaper one runs what was designed, "to reduce compute
  cost"; the runs are "the primary expense" ($300 to $500 a search; no token counts).
- In the kit: `TRANSFER.md` group 6, point 1 (b): the least strong-model tokens; CLAUDE.md rule 5's routes [record].
- Law carried: none in the texts; the record's cascade is the law that would size it.
- Condition carried: the role's model comes from a table, not from a measured pass share per kind of place (Q8).
- Size carried: none.
- Group: 6
- Competes with, depends on: S3a-34 (a fast model acting under a slow one).
- Opened: account only.

### S3a-23. A helper called as a tool, in a clean window, returning its last message
- From: `ACC-P48` P48-20 (LangChain subagents l.5-73), P48-22 (l.177-319), P48-26 (l.775-783).
- In the field: a main agent "coordinates subagents by calling them as tools"; by default they are stateless, so
  "each subagent invocation works in a clean context window, preventing context bloat in the main conversation";
  "the main agent can invoke multiple subagents in a single turn"; what returns is the helper's last message. Either
  one tool per helper, or "a single parameterized tool" that takes the task as its message; where the helper has
  the main agent's own abilities, "invoking a sub-agent is really about context isolation ... returns only a
  concise summary". State: fresh at each call, which "runs safely in parallel", or a history kept across calls; a
  helper called from inside a tool cannot have its state read from outside. "For simpler cases with just a few
  tools, use a single agent." Product pages; no measured size.
- In the kit: `TRANSFER.md` group 9 (what a worker is given) and R1: a clean window per call.
- Law carried: none.
- Condition carried: nothing measured. The main agent keeps the whole conversation: it is the long window of R1.
- Size carried: [mine, by R1] a helper spends the sum of its own windows; the caller's window grows by the summary.
- Group: 9
- Competes with, depends on: S3a-11 (what the helper is given and returns); S3a-8 (the orchestrator form measured).
- Opened: account only.

### S3a-24. Waiting on a helper: blocking, or a background job with three tools
- From: `ACC-P48` P48-21 (LangChain subagents l.87-175).
- In the field: a call blocks when "tasks have order dependencies" or a helper's failure is to stop the answer;
  else a background job with three tools: start (returns an id), check status (pending, running, completed,
  failed), get result. The background form has no completion signal of its own: the caller polls or the
  application notifies. No sizes.
- In the kit: `TRANSFER.md` group 5 and its section 4.5 (waiting is by event, not by polling).
- Law carried: none.
- Condition carried: an event needs something outside the model to raise it; the pages leave that to the builder.
- Size carried: [mine, by R1] each poll made by a session costs one more read of its window.
- Group: 5
- Competes with, depends on: S3a-27 (a program routes on completion).
- Opened: account only.

### S3a-25. How a caller learns which helpers exist
- From: `ACC-P48` P48-23 (LangChain subagents l.333-699).
- In the field: names and descriptions are "the primary way the main agent knows which subagents to invoke". The
  list is put in the system prompt, or in the tool's parameter type, for "small, static agent lists (< 10 agents)";
  for "many agents (> 10) or a growing registry" a separate list or search tool is called on demand: "progressive
  disclosure", to "reduce prompt size and token usage". A stated rule of thumb; no measurement.
- In the kit: `TRANSFER.md` group 9 (a): a summary stands for what is far and is opened by a rule.
- Law carried: none; the threshold of ten is the page's.
- Condition carried: a lookup is one more request; whether it saves tokens depends on how prefix reads weigh (Q3).
- Size carried: none.
- Group: 9
- Competes with, depends on: `TRANSFER.md` group 9 (a) (the opening rule).
- Opened: account only.

### S3a-26. Abilities unlocked by a state that a tool writes; one agent set up anew at each step
- From: `ACC-P48` P48-27 (LangChain handoffs l.5-78), P48-28 (l.84-185), P48-29 (l.187-373).
- In the field: "tools update a state variable ... that persists across turns, and the system reads this variable
  to adjust behavior—either applying different configuration (system prompt, tools) or routing to a different
  agent"; its use: "to enforce sequential constraints (unlock capabilities only after preconditions are met)". A
  layer "intercepts each model call and dynamically adjusts the system prompt and available tools", so a step has
  only its own tools. "Use single agent with middleware for most handoffs use cases"; separate agents only for
  special builds, and then "you must explicitly decide what messages pass between agents. Get this wrong and agents
  receive malformed conversation history or bloated context." No sizes.
- In the kit: `TRANSFER.md` group 8, point 4 (a program checks every precondition before a start): what a worker
  can do at a stage is set by a program from the recorded state.
- Law carried: none.
- Condition carried: the state is written by the model's own tool call; in the kit a program writes it.
- Size carried: none.
- Group: 8
- Competes with, depends on: S3a-3 (a limit set by what tools exist, not by an instruction).
- Opened: account only.

### S3a-27. Follow-on work read by a program from a worker's last output and sent to an idle worker
- From: `ACC-P48` P48-36 (Codeswarm l.328-341), P48-37 (l.371-381).
- In the field: prompts are routed by selectors (all, named nodes, the first idle, idle with a reply); routes to
  idle workers "use the router queue and dispatch to the first target node with no outstanding work". The backend
  "inspects task_complete final assistant output and auto-submits any line that matches cross-swarm syntax", which
  "enables self-sustaining multi-swarm workflows where one swarm emits follow-on work for another". No bound on
  such chains is given; no sizes.
- In the kit: work found while working, added at once (`TRANSFER.md` section 5, row 3), here by a fixed syntax in
  the worker's last output.
- Law carried: none.
- Condition carried: only lines in that syntax, only in the final output: a program can read it without a model.
- Size carried: none.
- Group: 2
- Competes with, depends on: `TRANSFER.md` group 2, point 5 (the set of places closed while a round runs).
- Opened: account only.

### S3a-28. Tokens counted by kind, by model, at three levels
- From: `ACC-P48` P48-40 (Codeswarm l.240-258). And X-273 l.2811-2815 (appendix N), read here.
- In the field: usage is "model-aware"; each model has prices per million for input, cached input, output and
  reasoning output; totals stand at swarm, task and project; totals over several models are labelled "mixed".
  ParallACT's one number: effective tokens = input + cache-write + 0.1 x cache-read + 5 x output, weights that
  "approximate Claude Opus 4.8's per-token rates" (S3a-8); across harnesses the cache-write term is left out, being
  "not reported for every model", and one harness "reports no cache reads, so all of its input counts as fresh"
  (l.2811-2815).
- In the kit: `TRANSFER.md` group 6, point 2 (a run reported against its target) and Q3.
- Law carried: effective = the sum over kinds of weight x tokens. A price list's weights (1, 1, 0.1, 5) are a first
  guess for Q3; how the plan's meter weighs each kind stays unknown [record].
- Condition carried: the counts depend on what the harness reports; two harnesses were not comparable there.
- Size carried: [mine] under those weights the one-agent run of S3a-8 (197.6 K effective) is 43 % re-reads of the
  cache (0.1 x 854.8 = 85.5), 37 % output (5 x 14.6 = 73.0), 19 % cache writes (37.7), under 1 % fresh input (1.4).
- Group: 6
- Competes with, depends on: `TRANSFER.md` section 6, item 1 (the four small runs that measure Q3).
- Opened: parallact l.185, 2811-2815, table 18 (l.2223-2344). P48-40: account only.
