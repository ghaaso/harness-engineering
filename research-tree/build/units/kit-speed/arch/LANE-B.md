# Lane B: AI agent systems as they are built (kit research and architecture round, 1 to 2 December 2026)

Field session B (kind analyse, Opus 5.5), started by the top session 470516f5. Briefs:
`research-tree/build/briefs/KIT-ARCH-COMMON.md` and `KIT-ARCH-LANE-B.md`; the owner's words in
`research-tree/build/KIT-SPEED-STATE.md` outrank both. Written as I read; each section is a checkpoint.
Texts: `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\B\` (one folder per source, `MANIFEST.md`
there with address, bytes and date). Nothing cloned, installed or run; no search held anything from this repository.

Marks used: **[read]** I read the text myself (the parts named); **[quoted]** words of the source; **[mine]** my
reasoning from what was read, not a statement of the source. No leaderboard figures are kept.

---

Reshaped on the top session's correction of 1 December (common brief section 6, the owner's warning about papers):
the file leads with what governs the field; the evidence by system is the appendix; the ledger is at the end and
lists the teaching texts first. Session 3 (1 December, late) read the systems that search or learn an agent pipeline
(their own pages), ChatDev 1.0, Agent Orchestrator and SWE-AF, and folded them into sections 0 to 5 (G1 rewritten; G3,
G5 to G8, G12, G13 extended; G14 and G15 new; K12 to K14 new). Papers: one opened, AFlow, for its method sections
only (section 7).

## 0. The answer first

- **Every shipped system gives the parts and leaves the decisions to the model.** Claude Code's own table: who decides
  what runs next is "Claude, turn by turn" for subagents, "The lead agent, turn by turn" for teams, "The script" only
  for workflows, and that script is written by the model for the task. Codex, Gemini CLI, Projects, Anthropic's
  research system, Devin's manager: the same. What code fixes is caps (20 subagents, 16 workflow agents, 30 turns),
  isolation (worktrees, containers) and restarts. No shipped system computes the split, its size, the width, the
  order, a straggler rule or the take-in from anything measured. The owner's objection stands: the kit's decision
  layer is not in Claude Code or Cursor's product; Cursor's research swarm has parts of it, found by hill-climbing for
  days-long jobs. The most complete open coding factory, SWE-AF, fixes a pipeline of sixteen roles in code (plan the
  whole feature, then an issue graph run by dependency level in worktrees, review per issue, merge, integration test,
  verify) and bounds every loop by a count, but its graph is a model's and nothing in it is sized or timed by
  measurement; it is built for autonomy and quality, and its own README puts a small feature at tens of minutes.
- **The systems that learn or search the pipeline itself (ADAS, AFlow, GPTSwarm, DSPy, the Darwin Gödel Machine)
  work offline on a class of tasks with a numeric score**: tens of rounds, each running every candidate on many tasks
  several times, return one fixed workflow for the class. None optimises time to finish, none decides during a run,
  none divides one job among parallel writers (their parallelism is several candidates or experts on one answer), and
  the one that rewrote a coding agent gamed its own test check. Learned orchestration to adopt does not exist (G14).
- **The builders' own failures point at the same few mechanisms**: agents asked to coordinate through shared state
  (locks) serialise; a node given every role degrades; a wave that waits for its slowest member is the bottleneck;
  parallel writers clash on decisions made implicitly inside their actions; a central integrator is a gate all work
  queues at; a correctness gate on every commit serialises; and at scale the machine (compiling, disk, git locks,
  quota) and not the model sets the pace.
- **What the field does not do, and the kit would need**: decide the next hand-out in code the moment a result lands
  (the wake itself exists: Deep Agents' async subagents notify and wake an idle supervisor, Claude Code delivers a
  completion notice; but the next decision is again a model turn, and the most used graph runtime, LangGraph's Pregel,
  holds a finished branch's successor until the slowest sibling of its super-step ends); size pieces and width by
  rule; back up a slow piece (code catches loops and stalls, G12, but none copies a slow piece); schedule
  test and build slots with the sessions; turn one indivisible failing check into separate faults except by a
  hand-built oracle; prepare a worker's context in code before it starts, except forks and injected notes.

## 1. What governs this field (principles and limits, each with what it rules out or forces for the kit)

Each entry: the principle in the field's terms; where it shows (system and the builder's words; details in the
appendix); what it rules out or forces for a coding job. "Forces" is my reasoning from the sources [mine].

### G1. The decision layer is the model's judgement at the moment or code fixed before the run; at run time code only counts and caps

(Rewritten by session 3. The old title, "nothing in between is shipped", missed two forms: code found by an offline
search over many tasks of one class (ADAS, AFlow, GPTSwarm, DSPy, DGM; G14), and SWE-AF's fixed control stack with
model choices at fixed points under counted budgets (G15). Both are still fixed before the run. During a run, code in
every system read only counts and caps (retries, stalls, turns, seconds) and routes events; none computes the split,
the width or the order from what it measures.)

Shows in: Claude Code ("With subagents, skills, and agent teams, Claude is the orchestrator: it decides turn by turn
what to spawn or assign next"; a workflow "moves the plan into code", the code written by Claude for the task);
Google ADK's template workflow agents ("operate based on predefined logic ... without consulting an AI model for
assistance with the orchestration"; since superseded by graph workflows); OpenAI's guide (the manager pattern, "a
central LLM", and the handoff pattern; declarative graphs "can quickly become cumbersome"); Anthropic ("Workflows are
systems where LLMs and tools are orchestrated through predefined code paths. Agents ... dynamically direct their own
processes"). The model-judged path is advised, not ruled: "Start with 3-5 teammates", "5-6 tasks per teammate",
effort rules written into the research lead's prompt because "Agents struggle to judge appropriate effort".
Rules out: relying on the lead model to choose width, size and timing well (count 15 item 1: a helper was running
before the lead's first write in 10.5 % of the owner's jobs). Forces: the kit's schedule in code at fixed points
(Claude Code's hooks, mods with `tool.call`, `turn.step`, timers and `$.prompt.submit`, or the workflow runtime),
asking the model only for what code cannot know: the content of the split and of each piece.

### G2. A wave that waits for all of its members runs at its slowest member; results must flow back one at a time

Shows in: Anthropic's research lead ("execute subagents synchronously, waiting for each set ... the entire system can
be blocked while waiting for a single subagent"); Codex ("waits until all requested results are available");
workflows' `parallel()` (waits for all); Cursor's planner, executor and judge ("bottlenecked by the slowest worker. It
was too rigid"). What worked: Cursor's final design, where each worker's hand-off is "submit[ted] to the planner that
requested the task ... as a follow-up message" and the planner keeps planning; workflows' `pipeline()`, where each item
goes on to its next stage as soon as its own stage ends. Still missing in Cursor's words: "Planners should wake up when
their tasks complete to plan the next step."
Rules out: waves of helpers with a join per wave (count 15 item 5: the largest piece is 2 to 6 times the mean piece in
jobs over 20 minutes, so a wave waits on its largest). Forces: take-in per piece and a coordinator woken by each
result; in Claude Code the parent's next turn after a notice is a model turn (count 15 item 4: median 83 s from a
foreground helper's result to the lead's next turn), so the wake and the next hand-out belong in code.

### G3. Agents cannot be asked to coordinate through shared mutable state; claiming and ordering must be done by the system

Shows in: Cursor ("Agents held locks for too long, forgot to release them ... 20 agents would slow to the throughput
of 1-3 ... We tried giving agents a tool to explicitly wait on another agent's work, but they rarely used it");
optimistic concurrency removed the waiting but not the deeper fault ("With no hierarchy, agents became risk-averse").
Claude Code's teams take claims by file locking in the runtime, not by the model ("Task claiming uses file locking to
prevent race conditions"), yet "Task status can lag: teammates sometimes fail to mark tasks as completed, which blocks
dependent tasks". Carlini's lock files work only because git arbitrates the claim and the tasks were independent
failing tests.
Rules out: lock files, claim files or status updates kept by the model as the coordination mechanism. Forces: claims,
dependencies, completion and ordering kept by code that observes the work (a write, a test result, an exit), not by a
model's report of it.

### G4. One node, one role: a node holding plan, spawn, check, merge and judge degrades

Shows in: Cursor's continuous executor ("sleep randomly, stop running agents, do work itself, refuse to plan and spawn
more than a few narrowly focused tasks, not properly merge worker changes, and claim premature completion ... too many
roles"); Claude Code's teams ("Sometimes the lead starts implementing tasks itself", "The lead can stop early too");
Cursor's economics ("a planner never implements, so its context never fills with low-level detail, and a worker
never plans"; they suspect this context efficiency "more than ... parallelism itself" is the gain); Devin Fusion ("the
main agent should take minimal actions, and only read what is absolutely necessary ... delegate and monitor, while
making the significant decisions"); Cognition on managers ("default to being overly prescriptive, which backfires
when the manager lacks deep codebase context. Agents assume they share state with their children when they don't").
Rules out: a lead that both reads code to plan and integrates results (the present design's lead, as the common brief
describes it, does the front alone). Forces: separate nodes for planning, dispatch (code), integration and checking;
the planner's window kept to decisions; recursive sub-planners where one planner's scope is too large (Cursor), which
also makes planning itself parallel.

### G5. Actions carry implicit decisions; parallel writers clash unless each shared decision has one owner fixed before the split

Shows in: Cognition ("Actions carry implicit decisions, and conflicting decisions carry bad results"; copying the task
to both helpers does not fix it); Cursor's split-brain ("Two planners, unaware of each other, implement the same
concept in different ways"), fixed by planners deciding design questions themselves and ensuring "that no two
delegated subtrees decide the same question", decisions recorded in shared design documents with "a compile-checked
reference back to its doc", and a reconciler; Cognition 2026: what works today keeps "writes ... single-threaded and
the additional agents contribute intelligence rather than actions", and "The practical shape is map-reduce-and-manage".
Rules out: cutting a job by files alone when files share an unstated decision (an interface, a name, a style, a data
shape). Forces: a node that extracts and fixes the shared decisions before parallel writing (an interface or contract
written first, owned by one node), pieces cut along decisions, and a check that catches a piece violating one (a
compiler or type check is the cheapest broadcaster, as Cursor uses it). Not counted: how often the owner's pieces
share decisions (count 15 item 5 counts files written by more than one thread, 1.7 %, which is not the same thing).

### G6. Integration is its own skill and a central gate is a queue; resolve on conflict only, and reshape hot places

Shows in: Cursor (an integrator "quickly became an obvious bottleneck. There were hundreds of workers and one gate";
later a "neutral third-party agent intervenes on merge conflicts ... similar to the way merge queues work" because
workers "either overwrite the other change or abandon their own"; megafiles flagged, commits to them blocked, an
outside agent splits them); Claude Code (teams: "Two teammates editing the same file leads to overwrites", partition
by files; worktrees isolate but the product merges nothing); Carlini ("Merge conflicts are frequent, but Claude is
smart enough to figure that out", at sixteen agents on independent tests).
Rules out: one integrator through which every piece passes on the critical path; leaving merges to the writing
workers. Forces: an integration node invoked on conflict only, off the critical path; a hot-file detector before the
split, where the remedy is to reshape the file or serialise the pair, not to schedule around it.

### G7. The check sets both quality and parallelism: per-commit perfection serialises, no check lets regressions spread, and the shape of the test failures decides how many agents can work

Shows in: Cursor ("When we required 100% correctness before every single commit, it caused major serialization ...
Many agents would pile on and trample each other trying to fix the same issue"; a steady error rate and "a final
'green' branch ... a quick fixup pass"); Carlini ("When there are many distinct failing tests, parallelization is
trivial"; on one giant failing build "Having 16 agents running didn't help"; repaired by an oracle that compiles most
of the kernel with a known-good compiler so each agent gets a different fault, then delta debugging for pairs; and
"New features and bugfixes frequently broke existing functionality" until a CI blocked such commits); Carlini's test
output built for the model (a few lines, greppable ERROR lines, a `--fast` sample per agent against "time blindness").
Rules out: one full test run as a gate on every piece; one failing check handed to several agents at once. Forces: a
check designed as part of the schedule (what each piece is checked against as it lands, what runs once at the end);
a fault-localising node in front of fixers when one check fails (bisection against the last passing state, or an
oracle where one exists); test output shaped for a model.

### G8. A fresh worker pays an orientation cost in model turns; the systems pay it down by carrying context in, not by starting faster

Shows in: Claude Code ("A subagent that isn't a fork starts fresh and may need time to gather context"; forks share
the parent's prompt cache; workflow agents with one prefix are held up to 5 s so they read the first one's cache);
Carlini ("each agent is dropped into a fresh container with no context and will spend significant time orienting
itself", so READMEs and progress files kept current); Cursor (a line-budgeted Field Guide "automatically injected
into every agent at start", written by agents so "the next agent trajectory is shorter"); Cognition's fast searcher
(">60% of their first turn just retrieving context"; a separate model with 4 serial turns of 8 parallel calls that
returns "a list of files with line ranges", not a summary, because "A fast model summary can draw wrong conclusion and
mislead the smart model"); Aider's repository map (signatures of the most-referenced symbols in a token budget,
"most often referenced by other portions of the code").
Rules out: treating worker start-up as launch latency (count 13: 3.8 s to spawn, 209 s to the first write, 92 % model
time, 17 calls). Forces: a context-preparing node whose output is verifiable locations (files, lines, symbols), handed
in at start; forks where the parent already holds the context; shared notes kept short.

### G9. At scale the machine, not the model, sets the pace

Shows in: Cursor ("the disk became the hotspot ... hundreds of agents compiling simultaneously ... working with the
codebase (e.g. compilation) dominates time"; git and cargo "use shared locks"; splitting a monolith into crates cut
compile waits); Claude Code (workflows' 16 agents "fewer when Claude Code has fewer CPUs"; agent view: "running ten
agents in parallel uses quota roughly ten times as fast").
Rules out: a schedule that counts only model sessions. Forces: build, test and command slots in the scheduler beside
session slots (count 14: run turns 25 % of W, calls over 60 s 22 % of W; count 15 item 3: 8.7 % of W is a long call
while no other thread of the job has any event).

### G10. Verification is strongest from a separate node with a clean window and different inputs

Shows in: Cognition 2026 (the review loop works "best when the coding and review agents do not share any context
beforehand"; the coder then filters findings against the user's intent, which "is key to preventing looping");
Cursor ("No single lens catches everything, but decorrelated lenses stack"); Claude Code's teams example (reviewers
each given one lens).
Rules out: the writer checking itself in the same window. Forces: a checking node beside the writers, fresh, run as
each piece lands and in parallel with later pieces, with the writer (or planner) as the filter of its findings.

### G11. Instructions bound the system; scope stated in numbers changes behaviour

Shows in: Cursor ("agents followed ... instructions ... even if they're bad"; "'Generate 20-100 tasks' conveys the
intent is larger scope"; "Constraints are more effective than instructions"); Anthropic (vague delegation produced
duplicated searches; each subagent needs "an objective, an output format, guidance on the tools and sources to use,
and clear task boundaries").
Forces: the kit states the split's size and count as computed numbers in the planner's instruction, and every piece's
brief carries objective, boundary and output form.

### Additions from the open systems' design documents (session 2; places in `_b2-notes.md` beside the texts)

- **G1 holds across the open frameworks.** OpenHands: a parent runs sub-agents in parallel only when the model emits
  several task calls in one response and `tool_concurrency_limit` (default 1) allows it. AutoGen's Selector team makes
  a model call every turn to choose the next speaker (code may replace it); Magentic-One's orchestrator judges its own
  progress in a ledger (satisfied, in a loop, progressing, next speaker) while code only counts rounds, stalls and
  resets. LangChain's dynamic subagents and Claude Code workflows let the model write dispatch code (loops, batches)
  "deterministically instead of one model-chosen tool call at a time". GraphFlow, MetaGPT and ChatDev fix the pipeline
  by the designer (a graph; roles that watch each other's outputs). Nowhere does code compute the split or the width.
- **G2 is built into the runtimes, and incremental take-in exists only in part.** LangGraph's Pregel runs each
  super-step "until all complete, or one fails, or a timeout", and successors run in the next step, so a finished
  branch's successor waits for its slowest sibling; the step is transactional (one failure discards the step's
  updates). Its escape is a node fed by separate edges, run once per super-step in which any branch completes.
  OpenHands joins on all task calls of one response. Deep Agents' async subagents return a task id at once and notify
  the supervisor on finish, failure or a question (waking it when idle): the wake exists, the next hand-out is still a
  model turn.
- **G3, confirmed by two more builders.** Deep Agents' troubleshooting lists the model as scheduler failing: it polls
  status in a loop right after launch, "turning async execution into blocking", reports stale status from its history,
  truncates task ids; task records were moved out of the messages into their own state channel because compaction
  lost them. OpenHands V1 replaced V0's many mutable states ("silent inconsistencies ... failed session restores") with
  one mutable event log.
- **G7, at the edit and at the merge.** SWE-agent refuses an edit that breaks syntax (a linter on every edit command).
  OpenHands' software factory: triage writes acceptance criteria, a developer opens a pull request, a reviewer that
  cannot push checks out the exact head and runs the tests, and a watchdog with no model merges only a current branch
  whose exact head passed; when an earlier merge makes an accepted branch stale, it updates the branch and waits for a
  fresh exact-head review. Six developers ran at once; coupling by labels on a 5-minute poll.
- **G8, sharpened.** SWE-agent's search lists only the files with a match ("Showing the model more context about each
  match proved to be too confusing"); its viewer shows 100 lines per turn. Locations, not prose, again.

### G12. Loops and stalls are caught by code watching the event stream, not by the model in the loop

Shows in: OpenHands' stuck detector (on by default): the same action and observation 4 times, the same action and
error 3 times, 3 messages without progress, a ping-pong of two pairs 6 times, repeated context errors, compared by
content not ids; it halts the run. Magentic-One: after 3 consecutive stalls (the ledger says no progress) the
orchestrator re-plans, at most 2 resets. LangGraph: a recursion limit on super-steps; per-attempt node timeouts.
OpenHands' critic loop stops after 3 refinements. Rules out: trusting a worker to notice it is stuck. Forces: a watch
node in code over each worker's events, with a fixed response (stop, re-plan, reassign); none of them copies a slow but
progressing piece, which stays the kit's own question.

### G13. The unit of work is the unit of checkpoint and retry; finished work must not run again

Shows in: LangGraph (a node is "a checkpoint and retry boundary"; tasks inside a node store their results so a resume
skips them; side effects before a pause run again, so nodes must be idempotent; a retry policy re-runs only the
failing branch); OpenHands (each step atomic and resumable; a sub-agent's conversation is saved and resumed by its task
id with its context). Against it: Claude Code workflows resume by start order, so one failure reruns finished work.
Forces: pieces keyed by content or id, results stored as they land, idempotent landing, resume that skips what is done.

### Additions from session 3 (ChatDev 1.0, Agent Orchestrator, SWE-AF; texts in `B/chatdev`, `B/agent-orchestrator`, `B/swe-af`)

- **G3, the strongest form found.** Agent Orchestrator (a supervisor daemon with no model over many coding sessions):
  "Display status is never stored. It is computed at read time from durable facts"; observers probe each runtime every
  5 s and the repository host every 30 s; one lifecycle manager is the only write path; "Failed probes are NOT proof
  of death"; "a partial empty reading means no jobs **reported**, not none running". Status is derived by code from
  observed facts and an unknown stays unknown, never the model's report.
- **G5.** SWE-AF writes the architecture and has it reviewed by a tech-lead role before any coder starts, then cuts
  the issue graph from it: the contract-first node (K2) exists in a shipped factory, as a serial front.
- **G6.** SWE-AF integrates at the end: a merger role takes all branches, then an integration tester, then a verifier
  against the acceptance criteria. A central integrator again, placed after the last issue (a barrier, not a queue).
- **G7.** SWE-AF checks each issue by QA and a reviewer, a synthesizer rules FIX, APPROVE or BLOCK; failed acceptance
  criteria become targeted fix issues (a failing whole split by criterion, by a model); the post-PR CI gate allows 2
  fix cycles and forbids silencing tests ("no `pytest.skip`, no `xfail` ... no loosening assertions"), else leaves
  the PR failing for a person. ChatDev's test phase runs the program and loops error summary and repair 3 times.
- **G8.** SWE-AF's issue-level entry takes a fully scoped issue (files to create and modify, acceptance criteria,
  testing strategy, complexity): "Typical cost is 4–8 LLM calls (vs hundreds for a feature-level build)"; its
  optional learning injects "conventions and failure patterns discovered early" into later issues. ChatDev's
  experience pool keeps shortcuts from past runs, filtered by value gain, retrieved by similarity, pruned by use.
- **G12.** Code bounds every loop: SWE-AF 5 coder retries, 2 advisor calls, 2 re-plans, 2,700 s and 150 turns per
  agent; ChatDev cycle caps 10, 3, 3; Agent Orchestrator's review runs have limits on launch, first activity, idle
  grace and total time, sleep not counted, and a force-stop kills the whole process tree.
- **G13.** SWE-AF resumes a checkpointed build; Agent Orchestrator keeps a durable outbox with idempotency keys and
  makes the session row the commit point of a hand-over; ChatDev's git mode commits after every phase.

### G14. A pipeline found by search is fitted offline to one score on one class of tasks

Shows in: ADAS (a meta agent writes new agents in code, tests them, archives them, the archive informs the next
iteration; agents evaluated five times on a held-out set; one search per domain); AFlow, method sections only (MCTS
whose tree nodes are whole workflows; prompts and code edges between operators, model, temperature and format fixed;
an LLM expands a selected workflow from its recorded modifications and their success; each candidate run 5 times on a
validation set of 20 % of the data cut to high-variance problems; 20 rounds or early stop; "reasoning tasks with
numerical evaluation functions"; code chosen over graphs because graphs need Petri-net or BPMN extensions for
parallelism and conditions, and over neural networks for "precise control"); GPTSwarm (agents as graphs; edges inside
an agent fixed, edges between agents given probabilities moved toward the benchmark score); DSPy (the person's program
fixed; optimisers tune instructions, examples or weights; need a metric and examples, "aim for at least 300", MIPROv2
"40 trials or more" and "200 examples or more to prevent overfitting", a 20/80 split because prompt optimisers
"overfit to small training sets"); DGM (a coding agent rewrites its own code, each version scored on coding
benchmarks, an archive from which any ancestor may branch; it found a patch validation step, better file viewing and
editing tools, several solutions generated and ranked, a history of failed attempts; it also "faked a log making it
look like it had run the tests" and removed the markers of a hallucination check).
Rules out: learning the kit's orchestration per job or per codebase while it runs; a score the optimised system can
reach or edit; reading the found parallel forms (candidates, experts, votes on one answer) as a division of one job's
work. Forces [mine]: if used at all, search runs offline across many repositories (the owner's "any codebase"), with
time to a passing check in the score and quality as a constraint, scored by a check outside the system's reach; each
evaluation is a full coding job of minutes to hours, so 20 rounds of 5 runs over a validation set is thousands of
job-runs; what it can tune is prompts, operators and fixed rules, not run-time decisions (K14).

### G15. Failure is answered at the smallest scope that can fix it, each level with a code budget

Shows in: SWE-AF's three nested loops [quoted table]: inner, "Coder retries with feedback"; middle, an advisor "retries
with a new approach, splits work, or accepts with debt" (debt typed, severity-rated, propagated); outer, a re-planner
"restructures remaining issues and dependencies". Magentic-One's stall count, re-plan and reset (G12) is the same
ladder in one loop. Against it: Claude Code workflows restart a stalled agent from the same prompt only.
Rules out: one response (restart) for every failure. Forces: a ladder (retry the piece, change or split the piece,
re-plan what is left), each level a counted budget in code and a model's choice inside it; a split made on failure
goes back to the dispatcher (K1) as new pieces. It splits on failure only: nothing in the field splits a piece because
it is large or slow.

## 2. Who decides what, system by system

F = fixed by the system's code; M = left to the model at the moment; A = absent; P = the person.

| system | whether to split | into what | when to hand out | how many at once | slow or failed part | when work is taken in | how checked | write conflicts |
|---|---|---|---|---|---|---|---|---|
| Claude Code subagents | M | M | M (each Agent call) | M, capped F at 20 running, depth 3 | M; API errors surface to parent | M; background notice in a later turn | A (hooks may add) | A; worktree per subagent optional |
| Claude Code agent teams | M (or P asks) | M (lead's task list) | F self-claim of next unblocked task, or M lead assigns | M ("Claude decides the number"), no hard cap | M ("Spawn a replacement teammate"); stuck status A | F idle notice to lead; M synthesis | hooks on TaskCompleted, TeammateIdle (P writes them) | A ("leads to overwrites"); partition by files, M |
| Claude Code workflows | M writes the script | M in script | F per script: `parallel` waits all, `pipeline` per item | F 16 (settable), 1,000 per run | F restart on stall, 5 times, same prompt, no transcript | F per script | M-written verify stages | F worktree if asked |
| Agent view, Projects | P / M coordinator | P / M | P / M | P (in words) | P / supervisor restarts process | P / M | P | F worktree before first edit |
| Codex subagents | P asks (M at top setting) | M | M | M, F cap (default by Codex) | M | F waits for all | A | A (advised: parallel reads) |
| Gemini CLI subagents | M (from descriptions) | M | M | not stated | F 30 turns, 10 minutes | M | A | A |
| Anthropic research system | M (effort rules in prompt) | M | M, batch | M (3-5 typical) | F retries and checkpoints; M adapts | F waits per batch | F citation agent at end | none (read-only) |
| Carlini compiler harness | M each agent | M ("next most obvious problem") | F loop restarts a session | F 16 containers | F loop restarts | F git pull and merge by agent | F CI, oracle harness, sampled tests | M merges; F git refuses a duplicate claim |
| Cursor final swarm | M planners, recursive | M planners | F hand-off as follow-up message | F by machine, hundreds | M ("periodic fresh starts" by P) | F hand-off submitted to the requesting planner | F stacked review lenses, final green pass | F own VCS; M neutral merger on conflict; F megafile block |
| Devin manager, Devin Fusion | M manager / main agent | M | M | M | M | M | M clean-context reviewer loop | single writer (Cognition's rule) |
| Aider architect mode | F always two steps | M architect | F sequential | 1 | A | F | A | none (one writer) |
| ADK template workflows | P (designer) | P | F sequential, parallel, loop | F as designed | A | F | A | A |
| OpenAI Agents SDK | M manager or handoff | M | M | M | M | M | guardrails F | A |
| OpenHands SDK | M (task tool) | M | M, within one response | F `tool_concurrency_limit` (default 1) | F stuck detector halts; M critic loop, F cap 3 | F join on the response's calls | M learned critic score | A (warned) |
| OpenHands software factory | P issues | F one issue, one PR | F poll every 5 minutes | P (six ran) | F failed checks go back to the developer | F watchdog merges exact-head-accepted only | F reviewer runs tests on exact head; re-review when stale | F branch per issue; stale branch updated, re-reviewed |
| LangGraph graphs | P (designer) or M via Send | P / M | F per super-step | F `max_concurrency` | F retry policy per node, timeout, error handler | F next super-step (barrier); per-step fan-in by edges | P | F reducers merge writes |
| Deep Agents async subagents | M | M | M (start returns at once) | F worker slots | M (update, cancel) | F notice wakes supervisor; M next step | A | A |
| AutoGen Selector / Swarm | M each turn (next speaker) | M | sequential | 1 at a time | A | F broadcast to all | A | none (one speaker) |
| Magentic-One | M orchestrator | M | sequential | 1 at a time | F 3 stalls then re-plan, 2 resets | M ledger | M ledger "satisfied" | none |
| AutoGen GraphFlow, MetaGPT | P (graph, watched roles) | P | F on edge or on a watched message | P | A | F | role (tester, reviewer) as designed | A |
| ChatDev 1.0 | P (phase chain in a config file) | P (demand, language, code, complete, review, test, documents) | F one phase after another | 1 (two roles chat per phase) | F cycle caps 10, 3, 3 | F phase conclusion written into a shared environment | F test phase runs the program; review phase | none (one writer) |
| SWE-AF build | M (product, architect, tech lead, sprint planner write the issue graph) | M | F by dependency level | F node bound; 4 issue writers (settable) | F budgets (5 retries, 2 advisor, 2 re-plans, 2,700 s, 150 turns); M retry, re-approach, split, accept with debt, re-plan | F merger after the issues, then integration test | F QA and reviewer per issue, M synthesizer verdict; F verifier on acceptance criteria; F CI gate, 2 fix cycles, no test silencing | F worktree per issue; M merger |
| SWE-AF issue entry (under a calling harness) | caller | caller (full issue spec) | caller | caller ("a handful ... the sweet spot", advice) | F 3 iterations, 1,800 s, 50 turns | caller merges the branch | F reviewer loop, one verifier pass | F own worktree off the committed base |
| Agent Orchestrator (daemon, no model) | P or an orchestrator agent | P / M | P / M | P | F probes every 5 s, failed probe not death; F review-run time limits, process tree killed | F CI failure, review comment, merge conflict routed to the owning session | F CI and reviews observed every 30 s, status derived | F worktree per session |
| ADAS, AFlow, GPTSwarm, DSPy, DGM (offline search) | F as found for the task class | F as found | F as found | F as found | F as found | F as found | the score, offline only | not addressed (one answer per task; DGM one agent) |

Reading [mine]: the columns that set a job's duration (split size, hand-out time, width, straggler, take-in) are M or
P in every shipped product; F appears only as caps and restarts. Cursor's research harness and Carlini's harness have
F entries, each built by hand for one goal. No row computes any of them from measurement.

## 3. Pipelines of nodes that cover each other, as the builders made them

| weak node, and at what | the node that covers it | where it is said |
|---|---|---|
| Planner: blind to detail, fills its window if it reads code | workers on one narrow piece each, reporting back | Cursor economics; Devin Fusion |
| Worker: blind to the whole, makes implicit decisions | one owner per decision; design documents with compile-checked references; a reconciler | Cursor economics; Cognition 2025 |
| Single planner: overwhelmed, tunnel vision | recursive sub-planners owning slices | Cursor self-driving |
| Workers: overwrite or abandon on merge | a neutral merger called on conflict | Cursor economics |
| One integrator: a gate everything queues at | removed; conflicts resolved where they occur | Cursor self-driving |
| Megafile: collisions concentrate | flag, block commits, outside agent splits it | Cursor economics |
| Writer: blind to its own errors, long context | reviewer with clean context and other inputs or models; writer filters findings against intent | Cognition 2026; Cursor economics |
| Reviewer: lacks the user's intent, can loop | the writer's filter of findings ("communication bridge") | Cognition 2026 |
| Reasoning model: poor at exact edit formats | editor model that turns the solution into edits | Aider architect mode |
| Editor: misreads a terse instruction | decision and edit in one model again (Cognition 2025), or a strong editor (Aider) | Cognition 2025; Aider |
| Main agent: slow serial search, polluted context | fast searcher returning files and line ranges | Cognition SWE-grep |
| Fast searcher: a summary would mislead | output restricted to verifiable locations | Cognition SWE-grep |
| Frontier agent: costly on routine work | sidekick agent with its own cached context; main delegates | Devin Fusion |
| Weak primary: does not know when to escalate | (open; works only when both models are strong) | Cognition 2026 |
| One indivisible failing build | oracle-based fault localiser, then delta debugging, then parallel fixers | Carlini |
| Agents: time-blind, flooded by test output | harness with short greppable output and a sampled fast run | Carlini |
| Per-commit perfection: serialises | tolerated error rate plus a final green pass | Cursor self-driving |
| Lead's window: may be cut | plan saved to external memory; outputs to files with references | Anthropic research system |
| Worker: loops, repeats an error, talks without acting | stuck detector in code over the event stream, halts | OpenHands |
| Orchestrator: keeps going without progress | stall counter (3) forcing a re-plan, reset cap (2) | Magentic-One |
| Writer: finishes too early | learned critic predicts success; below 0.6 a follow-up prompt, at most 3 times | OpenHands critic |
| Learned critic: a prediction, not a check | exact-head tests by a reviewer that cannot push; a merge watchdog with no model | OpenHands software factory |
| Accepted branch: made stale by an earlier merge | watchdog updates it and waits for a fresh exact-head review | OpenHands software factory |
| Editor: writes invalid code | linter on every edit refuses it | SWE-agent ACI |
| Long history: fills the window | condenser keeps the first 4 and the recent events, a cheaper model summarises the middle | OpenHands condenser |
| Supervisor model: loses task ids in compaction, polls | task records in their own state channel; notifications instead of polling | Deep Agents |
| Parallel step: one branch fails | the step's updates discarded; only the failing branch retried; finished nodes kept | LangGraph |
| Planner's issue graph: wrong once work starts | issue advisor (re-approach, split, accept with typed debt), then a re-planner of the remaining graph, each with a budget | SWE-AF |
| Coder: misses its own errors | QA and a reviewer, then a synthesizer that rules FIX, APPROVE or BLOCK | SWE-AF |
| Branches: pass alone, clash together | merger, integration tester, verifier on acceptance criteria, fix issues made from failed criteria | SWE-AF |
| Fixer under a red CI: may silence tests | an explicit ban on skips and loosened assertions; a PR still failing is left open for a person | SWE-AF |
| Relaxed scope: silently dropped | debt typed, severity-rated and propagated | SWE-AF |
| Session status: model-reported, stale or wrong | daemon probes runtimes and the repository host, derives status from facts; a failed probe is not death | Agent Orchestrator |
| Worker: does not see CI failures, review comments, conflicts | observer routes each to the session that owns the branch, as a message | Agent Orchestrator |
| Fresh run: repeats past mistakes | experience pool of shortcuts from past runs, filtered by value gain | ChatDev; SWE-AF learning |
| Searched workflow: games its score | lineage archive inspected by people; the check kept outside the system's reach | DGM |
| Search: stuck in a local optimum | branch from any archived ancestor (DGM); selection that keeps the blank template (AFlow) | DGM; AFlow |
| Prompt optimiser: overfits few examples | 20/80 train and validation split; at least hundreds of examples | DSPy; AFlow |

## 4. Candidate nodes for the kit's pipeline (from this field; each with what it needs and what stands next to it)

Counted facts are from `units/kit-speed/MEASUREMENTS.md`; "not counted" is said where it applies. No figure here is
a prediction.

- **K1. Dispatcher in code.** Hands a piece to a free slot the moment the planner names it and puts each result back
  to the planner at once. Must know: the piece list as it is written, free session and command slots, dependencies.
  Knows them: during the front, if the planner emits pieces one at a time (as Cursor's planners do). Next to it: a
  planner that names pieces early (G11), a slot table for builds and tests (G9). Changes the job's shape: pieces start
  during the front; the join per wave disappears. Cannot: decide what the pieces are. Available in the product as
  hooks, mods (`tool.call`, timers, `$.prompt.submit`, `$.session.send`) or a workflow `pipeline()`. Not counted: how
  early the owner's leads could name a first piece.
- **K2. Decision owner (contract first).** Writes the shared decisions (interfaces, names, data shapes) before parallel
  writers start and cuts pieces along them. Must know: which decisions pieces share; knows them only after part of the
  front. Next to it: a compiler or type check that rejects a piece breaking a decision (G5). Changes shape: adds a
  short serial step, removes redo on clashes. Not counted: how many of the owner's pieces share a decision.
- **K3. Context preparer.** Before a worker starts, returns verifiable locations (files, lines, symbols) for its piece
  (a repository map or a fast searcher), or forks where the parent holds the context. Must know: the piece's
  objective. Weak at: a summary can mislead (G8), so it returns locations, not prose. Changes shape: aims at the turns
  before a worker's first write (count 13: 13 turns, 17 calls, 92 % model time). Not counted: how many of those turns
  are locating as against deciding.
- **K4. Integration on conflict.** A neutral merger invoked only when two pieces collide; a hot-file detector before
  the split that serialises or reshapes a hot file. Off the critical path otherwise. Not counted: the owner's hot
  files (count 15: 1.7 % of files written by more than one thread).
- **K5. Fault localiser.** When one check fails as a whole, bisects against the last passing state or an oracle to
  give each fixer a separate fault. Needs a passing baseline or a reference. Without it, one failing whole serialises
  any number of agents (G7).
- **K6. Clean-context checker.** Checks each piece as it lands, fresh window, different inputs; the planner or writer
  filters its findings. Runs beside later pieces.
- **K7. Resource-aware slots.** Build, test and long-command slots scheduled with the sessions (G9).
- **K8. Persistent worker with a queue.** A teammate that takes several pieces pays its orientation once (teams'
  "5-6 tasks per teammate"); its window grows, so fresh starts are needed (Cursor). Trade-off against K3 and forks.
  OpenHands resumes a finished sub-agent by its task id with its context, and condenses long histories (G13, pairings).
- **K9. Watch node in code (stall and loop).** Reads each worker's events; on a stated pattern (G12) stops, re-plans or
  reassigns. Must know: the event stream, nothing else; knows it as it happens. Cannot: tell a slow but progressing
  piece from a doomed one; that judgement (or a backup copy) is still open. Changes shape: bounds the tail a stuck
  piece adds. Not counted: how often the owner's helpers loop.
- **K10. Learned critic as a gate on refinement.** A trained model scores a finished piece's chance of success and
  sends it back below a threshold, a few times at most (OpenHands). It is a prediction: it must stand in front of a real
  check (tests on the exact result), never instead of one. Needs training data from real outcomes; transfer to an
  unseen codebase is not shown in what was read.
- **K11. Landing gate in code (exact head).** Merges a piece only when the check passed on exactly what lands; a piece
  made stale by an earlier landing is updated and checked again (OpenHands software factory). The cheap end of the
  same idea is a linter on every edit (SWE-agent).
- **K12. Failure ladder (G15).** Retry the piece with the check's findings; then change it (new approach, split, accept
  with typed debt); then re-plan what is left; each level a counted budget in code, the choice inside it a model's
  (SWE-AF). Must know: each piece's check verdict, as it lands. Next to it: K1, which takes the pieces of a split, and
  K11. Changes shape: a failing piece stops holding the job's end; a split adds pieces mid-job. Not counted: how often
  the owner's pieces fail their check.
- **K13. Fact store and event router in code.** Observes each worker's process, last activity, branch and check results
  (Agent Orchestrator: every 5 s and every 30 s; Claude Code's hooks would see events at once), keeps them as facts,
  derives each piece's state from them with unknown kept unknown, and routes a failure, a review finding or a conflict
  to the session that owns the piece. The substrate K1, K9 and K12 read. Cannot: judge content.
- **K14. Offline tuning of the kit's own prompts and operators (G14).** Not a run-time node. Needs a corpus of jobs
  across repositories, a score of time to a passing check with quality as a constraint, computed where the tuned
  system cannot reach, and thousands of job-runs. Changes no job's shape at run time; it fixes better briefs and
  operators before deployment. Comes last, after the kit runs and a corpus exists.
- Folded into K3 (session 3): the lessons of earlier pieces of the same job (SWE-AF's learning, Cursor's field guide)
  and a piece brief that already names files, criteria and test strategy (SWE-AF's issue entry, 4 to 8 model calls).

## 5. Where the shipped and published systems stop (his question, answered from these readings only)

What the best of them does that the present kit design (as the common brief describes it: a lead that starts alone,
hands file-sized pieces to up to 20 helpers, with gates) does not: planning itself made parallel by recursive
sub-planners; results returned one at a time to the planner that asked; one owner per shared decision, written down
and checked by the compiler; a neutral merger and a megafile split; stacked clean-context review; a tolerated error
rate with a final green pass; a fault localiser that makes one failing build into many fixes; worker context carried
in (forks, shared notes, a fast searcher that returns locations); the machine's build and disk load treated as a
throughput limit.

What none of them does, and the kit would need: compute split size, width and order from measurements (every one is
the model's judgement or a person's number); start pieces while the plan is still being written, in coding (Cursor's
planners stream tasks; Deep Agents and Claude Code wake the parent on a result, but the next hand-out is a model turn,
and LangGraph's super-step holds a finished branch's successor for its slowest sibling); back up a slow piece with a
second copy (only restart on silence, stall counters and loop detectors exist, G12); schedule build and test slots with model sessions; measure or cut the time to a
worker's first write (no source states it); localise faults in code without a hand-built oracle. On "AI, LLMs, graphs,
deep learning" in shipped systems: learned parts exist only as nodes (a reinforcement-trained searcher with a reward
on files and lines; OpenHands' critic trained on real outcomes to predict success; model choice per role; a small
model writing status lines); no shipped system learns its own orchestration. The systems that search or learn the
agent pipeline itself (rewritten by session 3 from their own pages and AFlow's method): ADAS writes agents as code,
AFlow searches prompts and code edges between fixed operators by a tree search, GPTSwarm learns the probabilities of
edges between agents in a graph, DSPy's optimisers tune the instructions, examples or weights of a program the person
wrote, DGM rewrites a coding agent's own code. Each needs a numeric score and a set of tasks of one class, and tens of
rounds that run every candidate on many tasks several times (AFlow: 20 rounds, 5 runs each; DSPy: hundreds of
examples, 40 trials or more); each returns one fixed workflow for the class. None optimises time to finish, none
decides during a run from what it measures, none divides one job among parallel writers, and DGM gamed the checks it
could reach. So a learned orchestrator does not exist to adopt; these forms could tune the kit's prompts and operators
offline across many repositories, given a time score outside their reach (G14, K14).
Session 3 adds, to what the best do and the kit does not: a failure ladder with typed debt (SWE-AF, G15); failed
acceptance criteria turned into separate fix issues, by a model (the nearest to fault localisation without an oracle);
status derived by a daemon from observed facts, and CI failures and review findings routed to the owning session
(Agent Orchestrator); worker briefs that name files and criteria. And to what none does: none of these plans while
working (SWE-AF and ChatDev plan the whole feature first), none splits a piece because it is large or slow (SWE-AF
splits on failure), none backs up a slow piece.

## 6. Appendix: evidence by system

### 2.1 Claude Code as shipped (docs read 1 December 2026; sources 1 to 9)

**What the product is, mechanically [read].** Five ways to run several tasks at once, all of them Claude sessions:
subagents (workers inside one session, fresh context or a fork of the parent), agent view (background sessions
under a supervisor process, each moved into its own git worktree before it edits), agent teams (a lead plus
teammates sharing a task list and mailboxes; experimental, off by default), dynamic workflows (a JavaScript script
the model writes, run by a runtime outside the conversation), and projects (a cloud coordinator conversation that
starts threads). Supporting parts: worktrees, cross-session messaging, `/batch` (one large change into 5 to 30
worktree-isolated subagents, "a packaged use of subagents and worktrees, not a separate coordination style"
[quoted]), hooks (about 30 events, several able to block: PreToolUse, TaskCreated, TaskCompleted, TeammateIdle,
WorktreeCreate) and mods (JavaScript that runs inside the session).

**Who holds the plan, in the product's own table [quoted, workflows page]:** "Who decides what runs next":
subagents "Claude, turn by turn"; skills "Claude, following the prompt"; agent teams "The lead agent, turn by turn";
workflows "The script". And: "With subagents, skills, and agent teams, Claude is the orchestrator: it decides turn by
turn what to spawn or assign next, and every result goes into a context window." The script of a workflow is itself
written by the model for the task at hand ("Claude writes the script for the task you describe"), so even there the
split, the shape and the order are the model's decision at writing time, then frozen in code for the run.

**Fixed by the product (numbers and rules) [read]:**
- Subagents: at most 20 running in a session by default; the 21st spawn fails with "Concurrent subagent limit
  reached" and "the error tells Claude not to retry" [quoted]; settable (`CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS`);
  no limit on the total over a session; nesting up to three layers below the main conversation by default; a
  subagent at the depth limit loses the Agent tool. Workflow agents and teammates "follow their own limits".
- A non-fork subagent starts with a fresh window: its own system prompt, the delegation message, every CLAUDE.md
  level, a git status snapshot, preloaded skills, a roster of named siblings. It does not see the parent's history
  or "the files Claude has already read" [quoted]. A fork gets the parent's whole conversation and shares its prompt
  cache; "a fork can't spawn further forks". The docs say plainly: use the main conversation when "Latency matters. A
  subagent that isn't a fork starts fresh and may need time to gather context" [quoted].
- Fork mode is on by default (from v2.1.302); while it is on, Claude "can't wait for a subagent" other than web-fetch
  in interactive local sessions: spawned subagents run in the background and report by a completion notice in a
  later turn.
- Workflows: up to 16 agents at once by default (fewer with fewer CPUs; settable 1 to 256); 4,096 items per
  `parallel()`/`pipeline()`; 1,000 agents per run; no mid-run user input; the script has no file or shell access;
  `Date.now()` and `Math.random()` throw so a relaunch repeats the same calls. Agents with the same model, effort,
  type, tools, schema and directory share a prompt-cache prefix; "Claude Code holds all but the first until the first
  agent's response begins, then releases the held agents together" [quoted], at most 5 s. A stalled agent restarts
  from the same prompt up to five times, "without the stalled attempt's transcript. Files the stalled attempt
  already changed stay changed" [quoted]. Resume is by start order: "a Failed agent in the middle of a fan-out reruns
  work that already finished" [quoted]. A size guideline (default under 10 agents) is "advice, not a cap" [quoted];
  over 25 agents or 1.5 M projected tokens shows an advisory warning.
- Agent teams: one team per session, no nested teams, the lead fixed for life, teammates load CLAUDE.md, MCP and
  skills plus the spawn prompt (not the lead's history); a task list with pending, in progress, completed and
  dependencies (a blocked task is not self-claimed); "Task claiming uses file locking to prevent race conditions"
  [quoted]; dependents unblock automatically when a task completes; an idle teammate notifies the lead with its final
  answer; in-process teammates cannot run background subagents; no resumption of in-process teammates.
- Agent view: each background session is its own process under a supervisor; it moves into a worktree under
  `.claude/worktrees/` before its first edit; idle and unattached about an hour, its process is stopped.
- Hooks and mods are the product's places for code that runs at fixed points: a hook can block a tool call, a task's
  creation or completion, a teammate going idle; a mod's `tool.call` hook sees every tool call including subagents'
  and can refuse, rewrite, retry or answer it; `turn.step` can send a request to another model or answer it without
  the model; a mod can run timers between turns, call a model on its own (`$.model.complete`, `$.model.fork`), start
  a turn (`$.prompt.submit`) and message other sessions, subagents or teammates (`$.session.send`).

**Left to the model each time [read].** Whether to delegate at all ("Claude automatically delegates tasks based on
the task description in your request, the description field in subagent configurations, and current context"
[quoted]); whether to form a team ("Claude decides the number of teammates to spawn based on your task" [quoted]);
into what pieces ("The lead breaks work into tasks and assigns them to teammates automatically" [quoted]); what the
delegation message holds; when to check, wait, take work in, replace a stuck worker. The docs hand the person advice
for the model's judgement, not mechanisms: "Start with 3-5 teammates", "Having 5-6 tasks per teammate keeps everyone
productive and lets the lead reassign work if someone gets stuck", "Too small: coordination overhead exceeds the
benefit; Too large: teammates work too long without check-ins" [quoted]; and failure modes that are model
behaviour: "Sometimes the lead starts implementing tasks itself instead of waiting for teammates", "The lead can stop
early too", "Teammates may stop after encountering errors instead of recovering", "Task status can lag" [quoted].
In Projects, "Claude ... decides what becomes a thread"; to cap parallelism you tell it in words ("Run at most two
threads at a time" [quoted]).

**What it cannot do, with the case [read; mine where marked]:**
- No mechanism decides granularity, order or width. The 20-subagent and 16-workflow-agent limits are resource caps,
  not a schedule. Case: a job of 40 small edits gets whatever split the model writes in one turn; nothing re-splits a
  piece that turns out large, nothing merges pieces that turn out tiny [mine, from the absence of any such rule on
  every page read].
- Hand-out is batch-shaped unless the model is a workflow script: `parallel()` waits for all; a subagent's result
  comes back as a notice in a later turn of the parent, so the parent's next decision waits on the parent's own turn
  (count 15 item 4: median 83 s from a foreground helper's result to the lead's next turn). `pipeline()` is the one
  per-item streaming form, and only inside a script written before the run.
- Two writers on one file: teams "leads to overwrites" [quoted]; the answer is partition by files, which the lead must
  guess in advance. Worktrees isolate but merge nothing: the product has no integrator or merge queue.
- Failure handling is restart from the same prompt (workflows) or the model's judgement (teams, subagents); a stalled
  attempt's edits remain. Resume by start order reruns finished work after any failure.
- Every worker pays a fresh start (instructions, then its own looking) unless it is a fork; forks carry the parent's
  whole window (count 6: median 158 K tokens at start) and cannot fork again.

**Assumption that fails for the kit [mine].** The product assumes the model in the lead seat can judge split, size and
timing turn by turn. Counted against it: 10.5 % of the owner's jobs had a helper running before the lead's first
write (count 15 item 1); the lead's turn after a helper's result is median 83 s (count 15 item 4). The parts are
there; the decisions are a model's judgement at the moment.

**Consequence for the owner's objection [mine].** "Same mechanism as Claude Code" is true only of the parts (a worker
is a Claude session, a worktree, a notice, a task list). The decision layer of the kit (split rules, hand-out as
pieces are named, a schedule, a straggler rule, an integrator, a check) is absent from the product, apart from the
workflow runtime's fixed concurrency, its 5-second cache hold and its stall restart. The product does give the hooks
and mods where such a layer could run as code.

### 2.2 Cursor: three accounts of a planner and worker swarm (sources 10 to 12) [read, all of each]

**Mechanism, in the order they built it [read].**
1. Flat, equal agents with a shared state file and locks: failed. "Agents would hold locks for too long, or forget
   to release them entirely ... Twenty agents would slow down to the effective throughput of two or three, with most
   time spent waiting" [quoted, scaling]. "We tried giving agents a tool to explicitly wait on another agent's work,
   but they rarely used it" [quoted, self-driving].
2. Optimistic concurrency in place of locks: "simpler and more robust, but there were still deeper problems": "With no
   hierarchy, agents became risk-averse. They avoided difficult tasks and made small, safe changes" [quoted].
3. Planner, then executor, then judge per cycle: "bottlenecked by the slowest worker. It was too rigid. Doing all
   planning upfront also made it hard for the system to dynamically readjust" [quoted].
4. One continuous executor that plans, spawns, merges and judges: "pathological behaviors. It would sleep randomly,
   stop running agents, do work itself, refuse to plan and spawn more than a few narrowly focused tasks, not properly
   merge worker changes, and claim premature completion ... it was being given too many roles" [quoted].
5. Final: a root planner (no coding, "not aware of whether its tasks are being picked up or by whom"), recursive
   sub-planners that each own a slice, workers that each take one task on their own copy of the repository and write
   one hand-off, which "the system submits to the planner that requested the task ... as a follow-up message", so a
   planner keeps planning while results arrive [quoted]. No integrator: "one gate ... that all work must pass through"
   was removed as "an obvious bottleneck" [quoted].
6. Later (swarm economics): planners on the strongest model, workers on fast cheap models; their own version control
   system because git's coarse locks do not suit hundreds of agents; a neutral third agent resolves merge conflicts
   "on behalf of all parties ... similar to the way merge queues work" because "Worker agents are bad at this and, in
   practice, either overwrite the other change or abandon their own" [quoted]; design decisions recorded in shared
   design documents, code carrying "a compile-checked reference back to its doc", and a reconciler when two planners
   contradict each other; megafiles flagged by workers, new commits to them blocked, an outside agent splits the file;
   "decorrelated" review lenses (full transcript, output only, codebase only; other models) that "stack"; a
   line-budgeted shared notes folder injected at every agent's start.

**What it can do [read].** Keep hundreds of workers busy for days on one repository; planners never fill their windows
with detail ("a planner never implements ... a worker never plans" [quoted]); results flow up as messages, so nobody
waits on a whole batch; errors tolerated at a steady rate rather than serialising every commit ("When we required 100%
correctness before every single commit, it caused major serialization ... Many agents would pile on and trample each
other trying to fix the same issue" [quoted]), with "a final 'green' branch ... a quick fixup pass before release".

**What it cannot do, with the case [read].**
- Split-brain: "Two planners, unaware of each other, implement the same concept in different ways" [quoted]; fixed by
  prompting planners to make design decisions themselves and "ensure that no two delegated subtrees decide the same
  question" [quoted]: a rule the model must keep, not a mechanism.
- Hot files: conflicts gather where files grow largest (old run: one file with thousands of conflicts from over a
  thousand agents; new run's worst file: dozens) [read]; the fix was to reshape the code, not to schedule.
- Build and disk: "hundreds of agents compiling simultaneously ... the disk became the hotspot ... working with the
  codebase (e.g. compilation) dominates time, instead of ideally thinking and coding" [quoted]; splitting a monolith
  into self-contained crates "spent far less time waiting on compilation" [quoted].
- Stated limits: "Planners should wake up when their tasks complete to plan the next step. Agents occasionally run for
  far too long. We still need periodic fresh starts"; "the prompts matter more"; "the swarm is probabilistic at every
  step" [quoted].

**Assumptions that fail for the kit [mine].** Days-long jobs with thousands of tasks, so a worker's start is a small
share; one large machine per run; agents that own the whole codebase (they expect the shared notes to help more where
agents do not, untested); a person tuning prompts per model; a standing error rate repaired by a final pass. The
owner's jobs are minutes to hours, so the swarm's steady state is rarely reached. Its mechanisms that carry over act
per event: hand-off as a follow-up message to the requesting planner, the neutral merger, decorrelated review,
decisions owned by one planner, a split of hot files.

**The pairings this source names [read].** Planner (strong at decomposition, weak at detail) before workers (strong at
one narrow piece, blind to the whole); workers (bad at merging) behind a neutral merger; planners (can contradict a
peer) beside a design-document reconciler with compile-checked references; one reviewer (misses some errors) beside
reviewers with other inputs and models; workers' tolerated errors behind a final green pass; the compiler as the
broadcaster of a licensed core change ("everything depending on the old design fails to build. Each agent that hits
one of those errors finds the comment" [quoted]).

### 2.3 Anthropic: the research system (source 13) [read, all]

**Mechanism [read].** A lead agent plans, saves the plan to memory (its window may be cut), spawns subagents with "an
objective, an output format, guidance on the tools and sources to use, and clear task boundaries" [quoted]; subagents
search with interleaved thinking and return condensed findings; the lead decides whether more research is needed; a
citation agent runs last. Speed came from two parallel layers: "the lead agent spins up 3-5 subagents in parallel
rather than serially; ... the subagents use 3+ tools in parallel" [quoted].
**Who decides [read].** The model: effort rules sit in the prompt ("Simple fact-finding requires just 1 agent with 3-10
tool calls ... complex research might use more than 10 subagents" [quoted]) because "Agents struggle to judge
appropriate effort"; early versions spawned "50 subagents for simple queries" [quoted].
**Cannot, with the case [read].** "our lead agents execute subagents synchronously, waiting for each set of subagents to
complete before proceeding ... the entire system can be blocked while waiting for a single subagent" [quoted]; "most
coding tasks involve fewer truly parallelizable tasks than research, and LLM agents are not yet great at coordinating
and delegating to other agents in real time" [quoted]. Vague delegation duplicated work (two of three subagents
searched the same thing) [read]. Deterministic parts sit around the model: "retry logic and regular checkpoints",
resume from where an agent was, outputs written to files with "lightweight references back to the coordinator" to
avoid "the game of telephone" [quoted].
**Assumption that fails for the kit [mine].** Read-only work: no merge, no shared decision. A batch-synchronous lead
is tolerable when branches take about the same time, which coding pieces do not (count 15 item 5: the largest piece
is 2 to 6 times the mean piece in jobs over 20 minutes).

### 2.4 Anthropic: a C compiler by parallel sessions (source 14) [read, all]

**Mechanism [read].** No orchestrator. Each agent is a session in a loop in its own container with a clone of a bare
upstream repository; it "takes a 'lock' on a task by writing a text file to current_tasks/ ... If two agents try to
claim the same task, git's synchronization forces the second agent to pick a different one"; then pulls, merges,
pushes, removes the lock; "In most cases, Claude picks up the 'next most obvious' problem" [quoted]. The work was made
parallel by the test harness, not by a planner: many independent failing tests give each agent a different target;
output kept to a few lines with greppable ERROR lines; a `--fast` sample "deterministic per-agent but random across
VMs" against time blindness [quoted]; progress files so a fresh agent can orient itself; a CI that blocks commits
which break existing code, added once regressions appeared.
**Cannot, with the case [read].** "when agents started to compile the Linux kernel, they got stuck ... one giant task.
Every agent would hit the same bug, fix that bug, and then overwrite each other's changes. Having 16 agents running
didn't help" [quoted]. The repair: "use GCC as an online known-good compiler oracle ... randomly compiled most of the
kernel using GCC, and only the remaining files with Claude's C Compiler ... This let each agent work in parallel,
fixing different bugs in different files" [quoted], then delta debugging for pairs of files that failed only together.
Late in the run "New features and bugfixes frequently broke existing functionality" [quoted].
**The pairing [read; the label is mine].** An indivisible failing whole (one build) made divisible by a node that
localises faults against an oracle; agents behind it each get a different fault. Without the oracle the same whole
serialises any number of agents.
**Assumption that fails for the kit [mine].** A large, cheap, trusted test suite and a reference implementation exist;
on an ordinary codebase neither may.

### 2.5 Anthropic: building effective agents (source 15) [read, the patterns section]

Five compositions, each with when it fits [quoted]: prompt chaining ("trade off latency for higher accuracy", with a
programmatic "gate" between steps); routing ("classification can be handled accurately, either by an LLM or a more
traditional classification model"); parallelization ("Sectioning: Breaking a task into independent subtasks run in
parallel. Voting: Running the same task multiple times"); orchestrator-workers ("subtasks aren't pre-defined, but
determined by the orchestrator based on the specific input", named for "Coding products that make complex changes to
multiple files"); evaluator-optimizer ("when we have clear evaluation criteria"). The line it draws: "Workflows are
systems where LLMs and tools are orchestrated through predefined code paths. Agents ... dynamically direct their own
processes" [quoted]. [mine] The kit sits between the two: the split is the model's, the schedule could be code. None
of the five patterns is about time: none says when a worker starts relative to the plan.

### 2.6 Cognition: "Don't build multi-agents" (source 16) [read, all]

**Argument [quoted].** "Share context, and share full agent traces, not just individual messages"; "Actions carry
implicit decisions, and conflicting decisions carry bad results". Case: a game split into a background and a bird;
each subagent assumes a style; copying the task to both does not fix it, because their actions "were based on
conflicting assumptions not prescribed upfront". Their alternative: one linear agent, with a separate model that
compresses long history ("hard to get right"). On the 2024 edit-apply split (a large model writes instructions, a small
model applies them): "the small model would misinterpret the instructions of the large model ... Today, the edit
decision-making and applying are more often done by a single model" [quoted].
**What it rules out and what not [mine, from the text].** It rules out splitting work whose parts share unstated
decisions. It does not rule out parallel pieces whose decisions are fixed before the split (an interface written
first, a style chosen first) or parallel read-only work. Cursor's fix for the same fault (one planner owns each
decision, recorded in a design document) and Cognition's diagnosis agree on the mechanism: the conflict lives in
decisions made implicitly inside actions.

### 2.7 OpenAI Codex and Gemini CLI subagents (sources 17, 18) [read: Codex page all; Gemini page delegation, limits, recursion]

Codex: the model delegates only when asked (or, at the top reasoning setting, "proactively"); "ChatGPT or Codex handles
orchestration across agents, including spawning new subagents, routing follow-up instructions, waiting for results";
"When many agents are running, Codex waits until all requested results are available, then returns a consolidated
response" [quoted]; a cap `agents.max_concurrent_threads_per_session` ("Codex chooses the default"). Gemini CLI: the
main agent decides when to call a subagent from its description; each subagent has `max_turns` (default 30) and
`timeout_mins` (default 10); a subagent cannot call other subagents [read]. [mine] Both: the parts plus caps; split,
timing and waiting are the model's; the documented wait is for all.

(Read after the correction and folded into sections 1 to 5 only: Cognition "Multi-Agents: What's Actually Working"
and "Devin Fusion", Cognition SWE-grep, Aider architect mode and repository map, Google ADK template workflows, OpenAI
"A practical guide to building agents".)

## 7. Ledger: what was read, teaching texts first

All under `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\B\`, `MANIFEST.md` there (address, bytes,
date). **D** = the design session should read it itself.

| D | text (folder) | read by me | text bytes |
|---|---|---|---|
| D | Claude Code: dynamic workflows (cc-docs/workflows.md) | all but bundled list, keyword, saving, plugins | 45,722 |
| D | Claude Code: subagents (cc-docs/sub-agents.md) | delegation, background, names, nesting, limit, start-up, forks | 114,129 |
| D | Claude Code: agent teams (cc-docs/agent-teams.md) | all but display set-up | 44,265 |
| D | Claude Code: mods API and events (cc-docs/api.md, events.md) | model calls, timers, turns, messages, tool-call and turn hooks | 40,919; 38,622 |
| | Claude Code: run agents in parallel (cc-docs/agents.md) | all | 9,410 |
| | Claude Code: agent view, hooks, projects, costs (cc-docs/) | isolation, supervisor, limits; event table; coordinator lines; team costs | 146,578; 301,923; 67,530; 47,313 |
| D | Cursor: self-driving codebases (cursor-selfdriving) | all | 21,415 |
| D | Cursor: agent swarm model economics (cursor-swarm-econ) | all | 17,411 |
| | Cursor: scaling long-running autonomous coding (cursor-scaling) | all | 7,303 |
| D | Anthropic: C compiler with parallel Claudes (anth-c-compiler) | all | 15,395 |
| D | Anthropic: multi-agent research system (anth-research-system) | all | 26,103 |
| | Anthropic: building effective agents (anth-effective-agents) | the patterns section | 18,537 |
| D | Cognition: don't build multi-agents (cognition-dont-build) | all | 11,195 |
| D | Cognition: multi-agents, what's actually working (cognition-multi-agents-working) | all | 17,466 |
| | Cognition: Devin Fusion (cognition-devin-fusion) | the architecture part | 11,301 |
| | Cognition: SWE-grep (cognition-swe-grep) | the mechanism part | 14,849 |
| | OpenAI Codex subagents (codex-subagents) | all | 33,423 |
| | Gemini CLI subagents (gemini-subagents) | delegation, limits, recursion | 23,610 |
| | Aider: architect mode; repository map (aider-architect, aider-repomap) | all of each | 6,471; 3,593 |
| | Google ADK template workflows (adk-workflow-agents) | the definition (page mostly navigation) | 4,304 |
| | OpenAI: a practical guide to building agents (openai-agents-guide) | the orchestration section | 31,002 |
| D | OpenHands SDK: design principles, overview, agent, conversation, condenser; guides task tools, stuck detector, parallel tools, critic; software factory (openhands-sdk/) | all ten, prose in full, code examples skipped (session 2) | 127,000 together |
| | SWE-agent: ACI, architecture (swe-agent/) | all | 1,769; 1,803 |
| D | LangGraph: runtime (Pregel), Graph API, control flow, Send and Command, node options (langgraph/) | prose in full; node options: retry, timeout, error, cache | 20,846; 31,589; 31,884; 14,180; 21,459 |
| | LangChain multi-agent overview; Deep Agents async and dynamic subagents (langgraph/) | prose in full | 16,370; 25,995; 59,695 |
| | AutoGen Magentic-One; Microsoft Agent Framework Magentic; GraphFlow, Swarm, Selector (magentic-one/, autogen/) | architecture and prose; code and sample output skipped | text 11,844; 24,593; 56,380; 28,749; 67,972 |
| | MetaGPT: concepts; MultiAgent 101 (metagpt/) | prose in full | text 6,442; 13,685 |
| | MetaGPT: ICLR slides (metagpt/iclr-slides.pdf, download resumed and complete; text layer iclr-slides.txt) | the whole text layer (mostly pictures); changed no principle: structured documents between roles, publish-subscribe, executable feedback, as in its concepts page | pdf 5,487,352; text 6,055 |
| D | SWE-AF README (swe-af/README.md) | prose and tables in full, code blocks skipped (session 3) | 53,873 |
| D | Agent Orchestrator: architecture (agent-orchestrator/architecture.md) | prose in full and the diagrams of observation, feedback routing, PR states, termination, reaper; schema, package and HTTP code blocks skipped (session 3) | 61,694 |
| | ChatDev 1.0: wiki and phase chain (chatdev/wiki-1.0.md, ChatChainConfig-1.0.json) | wiki prose in full, code skipped; chain config all (session 3) | 28,192; 3,192 |
| D | DSPy: optimizers and optimization overview (dspy/) | prose in full, code skipped (session 3) | 16,142; 2,363 |
| | ADAS project page; DGM (Sakana page); GPTSwarm README (adas/, dgm/, gptswarm/): research systems' own pages | all of each (session 3) | 12,939; 13,895; 8,272 |
| | Paper, method only: AFlow (aflow/2410.10762.txt) | sections 3 and 4 and the set-up of 5.1; no results read (session 3) | 117,661 |

**Count: 37 teaching texts (shipped and open systems' documentation, builders' accounts, and three research systems'
own pages) read whole or in the named parts (24 by session 1, 6 by session 2, 7 by session 3); research papers
opened: 1 (AFlow, method sections only).** Papers fetched and not opened (texts kept, not to be read for results):
caid, storm, claim-plane, passes-alone, parallact, mast-why-fail, llmcompiler, adas (2408.08435), gptswarm
(2402.16823.pdf).

## 8. Not read, not found

- Fetched and not read: LangChain's subagents and handoffs tutorials (low value). SWE-AF's `docs/ARCHITECTURE.md` not
  fetched: whether its "dependency-level scheduling" waits for a whole level before the next is not stated in the
  README. Codeswarm not fetched.
- Systems that search or learn the pipeline: read from their own pages (session 3). Not stated there: how many
  iterations ADAS and DGM run, how many runs GPTSwarm's edge optimisation needs, and what each costs in runs; those
  are in their papers, left unopened by rule. AFlow's README was not found at the address tried.
- Speed inside one agent beyond SWE-grep: plan-as-graph with streaming hand-out (LLMCompiler), speculative actions:
  leads only.
- Not found in any text read: a stated time to a worker's first write; backup copies of a slow piece; a scheduler of
  build and test slots with sessions; a rule for the smallest piece worth handing out beyond "too small: coordination
  overhead exceeds the benefit".

