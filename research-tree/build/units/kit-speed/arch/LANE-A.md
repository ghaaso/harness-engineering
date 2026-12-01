# Lane A: workflow engines of genetics and chemistry, and the scheduling theory under them

Field session A of the kit's research and architecture round (Opus, analyse; started by the top session 470516f5,
2026-12-01). Brief: `research-tree/build/briefs/KIT-ARCH-COMMON.md` (section 6 governs) and `KIT-ARCH-LANE-A.md`.
Written as the reading goes; this file is the checkpoint. Everything here is read from the texts named in the ledger;
nothing was run, built or simulated. Figures from our own transcripts are the counts in
`units/kit-speed/MEASUREMENTS.md` (counts 13 to 15) and are estimates of past jobs, not tests.

## 0. Teaching texts the design session must read itself (kept in `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\A\`)

Marked READ-ME: read end to end by this session and the ones the design rests on. Paths are folders under the root above;
`text.txt` is the extracted text, `src.*` the fetched original. Bytes are of the extracted text.

| # | text | folder | bytes | read |
|---|---|---|---|---|
| T1 | CMU 15-210, "Parallel scheduling" lecture deck (work, span, pebble game, greedy within 2, Brent) | `cmu15210-scheduling` | 8,346 | all; READ-ME |
| T2 | MIT 6.886, "Analysis of work-stealing scheduler" deck | `mit6886-workstealing` | 5,734 | all |
| T3 | Stony Brook CSE 613 lecture 4, "Greedy scheduling" (Graham 68, Brent 74; optimality corollaries) | `sbu613-lec4` | 5,146 | all |
| T6 | Dask, "Scheduling policies" (critical path, depth first, the queue of initial tasks, worker choice) | `dask-policies` | 15,190 | all; READ-ME |
| T6b | Dask, "Work stealing" (cost test, transactional stealing) | `dask-stealing` | 5,793 | all; READ-ME |
| T4, T5 | Dask best practices; Dask delayed best practices (grain, sync points) | `dask-best`, `dask-delayed-best` | 13,531; 7,296 | all |
| T7 | Ray patterns and anti-patterns (four pages) and object fault tolerance | `ray-*` | 2,557 to 5,266 each | all |
| T8 | Nextflow overview and caching and resuming | `nextflow-docs` | 5,161; 12,546 | all |
| T15 | Nextflow design record "Agent Primitive" (2026-08-01): an agent as a task node inside a workflow engine | `nextflow-docs/adr-20260801-agent-primitive.md` | 21,862 | all; READ-ME |
| T9 | Pegasus introduction and "Optimizing workflows" (clustering, hierarchical workflows) | `pegasus-intro`, `pegasus-optim` | 14,039; 65,109 | intro all; 12.1 to 12.3; READ-ME for 12.1 to 12.3 |
| T11 | Snakemake checkpoints (data-dependent re-evaluation of the graph) | `smk-rules`, lines 1837 to 1990 | the section | READ-ME |
| T12, T13 | FireWorks: the FWAction list; the dynamic workflows tutorial | `fw-firetasks`, `fw-dynamic` | 18,624; 17,352 | READ-ME for the FWAction list |
| T14 | Colmena design (Thinker and Doer over queues) | `colmena-design` | 6,296 | all; READ-ME |
| T10 | Snakemake job grouping | `smk-grouping` | 2,699 | all |

The ledger (section 7) has the two papers opened for method and what was not read.

## 1. What governs the field (principles and limits, each with what it forces or rules out for a coding job)

### 1.1 Work, span and the greedy bound: the only two numbers that bound any schedule (T1, T3)

The computation is a DAG: a node is a piece of work, an edge says one must finish before the other starts. Work W is
the sum of all node costs (the time on one worker); span S is the cost of the longest chain of dependent nodes (the
time with unlimited workers). Two laws bound every schedule on P workers from below: T_P >= W/P and T_P >= S. Graham
(1968) and Brent (1974): any greedy scheduler, one that never leaves a worker idle while a node is ready, finishes in
T_P <= W/P + S, so within a factor 2 of the best possible schedule, and near W/P (linear speed-up) when the
parallelism W/S is much larger than P (T3 corollaries 1 and 2; T1 slides 23 to 28). Adding workers stops paying when
W/P falls to about S: "This is why we strive to reduce SPAN!" (T1 slide 28).
- **Can:** the bound needs no knowledge of the graph in advance. A greedy scheduler is online: it looks only at the
  set of ready nodes at each moment (T3 slide 2 separates an online scheduler, which maps tasks at run time, from an
  offline one, which prepares the schedule before). So a graph that is discovered while it runs is scheduled within
  a factor 2 of the optimum, provided every ready node is exposed as soon as it is ready.
- **Cannot:** nothing a scheduler does can beat S. The only ways down are to shorten the longest chain (cut a node on
  it, split a node on it into parallel parts, start a node on it earlier by removing an edge that was not a real
  dependence) or to make the nodes on it faster. The factor 2 is also the gap a clever offline plan can win over a
  greedy online one at most; the counterexample for greedy is the graph where a greedy choice starts short side
  nodes first and the long chain late (T1 slide 19 asks for it). Priority to the node with the longest remaining
  chain (critical path first) is the standard repair of that case.
- **The unit-cost assumption.** The decks prove it for unit nodes in lockstep rounds; T2 slide 12 lists why the
  literal greedy scheduler is impractical: lockstep, context-switch overhead, and "different operations have very
  different costs". List scheduling keeps a bound of the same form (2 - 1/P) with arbitrary node times, which is what
  makes it the textbook basis for task graphs of uneven tasks.
- **For a coding job (what it forces):** the earlier designer's ceiling (3.08, `start/ceiling.txt`) is a span
  statement about one model of a job: a lead's front F in series, then pieces, the largest piece in series after F.
  The theory says the ceiling of any scheduler is S of the job's real graph, and the levers are only those that cut S:
  (a) remove edges that are not real dependences (F before every piece is an edge the earlier model put in; count 15
  item 1 shows F is 12 % of W pooled and 51 % in jobs under 7 minutes); (b) split the node that holds S (count 15
  item 5: the largest piece is 28 % of W after F in median, 2.1 times the mean piece); (c) speed up the nodes on S
  (the model turns of that one session). More helpers beyond W/S buy nothing. What is not counted: the real
  dependence graph of a past job (which edges were needed); the counts give the earlier model's nodes, not S.

### 1.2 Work stealing: decentralised greedy, and what it costs (T2)

Each worker keeps a double-ended queue. When a worker forks it continues one branch and pushes the other on its own
queue; when it runs dry it picks a victim at random and steals from the far end of the victim's queue (the oldest,
usually largest, piece). Expected time T_P = W/P + O(S); the number of steals is O(P S) with high probability, and
each steal costs a reload of the stolen piece's working set ("cache reload", T2 last slides).
- **Can:** no central queue and no central decision; idle workers find work themselves; the largest pending piece is
  what moves, so few moves are needed.
- **Cannot:** a steal moves a piece whose context is warm in the victim and cold in the thief: the bound counts
  steals, and each one pays the reload. Pieces that cannot be split further (no fork inside) cannot be stolen in part.
- **For a coding job:** the reload is the expensive part for model sessions: a session that takes over a piece must
  read what the piece needs (count 13: a helper spends a median 17 calls and 209 s, 65 % of its active life, before
  its first write). So stealing pays only for pieces whose reload is small against their remaining work, and the
  piece to steal is the oldest and largest, never a small one. Steal-half (split the remaining work of a running
  piece) needs a piece that can be split while it runs, which a model session's piece cannot be without its own
  cooperation.

### 1.3 Granularity: a task must be long against its own overhead, and the system will not split a task for you (T4, T5, T7, T9)

Every engine of the field states the same rule in its own words, with its own number for the overhead:
- Dask: "Every task comes with some overhead. This is somewhere between 200us and 1ms"; millions of tasks put the
  overhead "in the 10 minutes to hours range" and "overwhelm the scheduler" (T4, "Avoid very large graphs"); and
  "Dask will not look inside a function decorated with @dask.delayed and parallelize that code internally. To
  accomplish that, it needs your help to find good places to break up a computation" (T5, "Break up computations").
- Ray: "if you parallelize a function that executes very quickly, the overhead could take longer than the actual
  function call"; the repair is batching (T7, too fine-grained tasks); the nested-task page gives the rule of thumb
  "the duration of an individual task should be at least 1 second" and shows the distributed sort slower than the
  serial one on the small input and faster only on the large one (T7, nested tasks).
- Pegasus: "The overhead of running any job on the grid is usually 60 seconds or more"; "We generally recommend that
  your jobs should run at least 10 minutes, to make the various delays worthwhile" (T9, 12.1).
- Dask's scheduler queue: when task run time is "the same order of magnitude as your network latency", round trips
  dominate; "task runtime should be significantly larger than network latency" (T6, avoid over-saturating workers).
So the minimum useful grain is set by the overhead per task, measured in the system's own units, and the grain
is the user's (or planner's) decision, never the executor's: no engine splits a task that was given to it whole.
- **Can:** merging tasks (batching, clustering, fusing) is cheap and safe: it only lengthens tasks. Pegasus merges by
  level and type (horizontal), by a run-time cap per merged job (runtime clustering, filled from a heap so the
  clusters come out even), or by user labels; Snakemake by groups that attach "short-running downstream jobs to long
  running upstream jobs" (T10). Merging moves the system up the grain axis without the program's help.
- **Cannot:** splitting a task needs the program's (the author's) knowledge of where the task can be cut. No
  executor can do it. And merging has its own failure: a merged job is as slow as its members summed (Pegasus runs a
  cluster "sequentially on a single node" unless it uses the MPI master and workers), and runtime clustering needs
  each job's run time in advance ("we assume all jobs referring to transformation B run for 100 seconds").
- **For a coding job (what it forces):** the overhead of one more model session is not a scheduler round trip; it
  is the session's own reading before it can write (count 13: median 209 s and 17 calls before the first write;
  spawn latency alone 3.8 s), plus a lead's turn to brief it and a turn to take its result in (count 15 item 4: the
  lead's next message after a foreground helper's result comes at a median 83 s). By the field's rule, a piece is
  worth a separate session only when its own work is several times that overhead. Count 15 item 5: the median piece
  (a thread's time between two first-writes of new files) is 43 s, far below it. So most "pieces" of past jobs are
  below the grain at which a separate session pays, unless the reading overhead is removed (section 1.6). What
  splitting a coding task needs is the knowledge of where it can be cut, which only a session that has read the code
  has; the scheduler cannot supply it.

### 1.4 Dataflow: an edge is a value, and a node fires when its inputs arrive (T8, T11)

Nextflow: "A Nextflow pipeline consists of processes connected by dataflow logic"; "The data dependencies between
these processes implicitly determine the flow of execution"; "Each process executes a task and emits a value for each
input that it receives" (T8, overview). There is no global plan: a task is created when a value arrives on its input
channel, so a run starts the first task as soon as its first input exists and the graph is unrolled as values flow.
Ray and Dask futures do the same at the level of function calls: a call returns a reference at once, and any later
call may take the reference as input; the engine starts the later call when the value exists (T7, "Calling ray.get
in a loop": "first schedule all remote calls ... then request all the results at once").
- **Can:** no serial planning phase: the first task starts as soon as its own inputs exist, which removes the
  "plan the whole job before any piece starts" edge. Fan-out over data found mid-run is free (a process emits as
  many values as it finds; one task is created per value). Pipelining is automatic: a downstream task on item 1 runs
  while the upstream task works on item 2.
- **Cannot:** it needs every dependence to be a declared value. A side effect (a file written in place, a global
  variable) is invisible to it: Nextflow's own troubleshooting lists "Race condition on a global variable" and
  "Non-deterministic process inputs" as the causes of wrong caching, and "If a process modifies its input files, it
  cannot be resumed ... this is considered an anti-pattern" (T8, cache and resume). And the blocking anti-pattern
  shows the cost of one wrongly placed wait: a get inside the loop that submits turns the whole job serial (T7).
- **For a coding job:** the inputs of a piece of coding work are files and facts in a shared repository, which every
  piece may also write: the declared-value assumption fails at the root. What survives: (a) start a piece the moment
  the facts it needs exist, not when a plan is complete; (b) never put a "wait for the result" between handing out
  two independent pieces (the get-in-a-loop error is exactly a lead that briefs one helper, waits, briefs the next);
  (c) make the facts a piece needs into explicit values (a written brief, a list of the files and interfaces it may
  rely on) so a dependence is visible to whoever schedules.

### 1.5 The graph that is not known at the start: three mechanisms, each with its price (T10, T11, T12, T13)

The field has three ways to let the work found by one step change the steps that follow.
1. **Re-evaluate the plan at a checkpoint (Snakemake).** "By default, Snakemake determines the entire DAG of jobs
   upfront, before the first job is executed" (paper, 3.x, conditional execution), built backwards from the targets.
   A rule declared a checkpoint marks the place where the plan is incomplete: a later rule's input function calls
   the checkpoint's output; if the checkpoint has not run, Snakemake "will record somestep as a direct dependency"
   and, once it has run, "the input function will automatically be re-evaluated" (T11). An unknown number of outputs
   is declared as a directory and enumerated after the checkpoint. Price: the rest of the plan below the checkpoint
   is unknown until it finishes, so nothing below it can be scheduled early; the planner runs again.
2. **A step returns an edit to the graph (FireWorks).** A task returns an action: `update_spec` and `mod_spec` (pass
   values to the children), `additions` (new children), `detours` (new steps inserted before the existing
   children, which inherit them), `append_wfs` (new steps with extra parents), `defuse_children` and
   `defuse_workflow` (cancel what follows), `exit` (skip the rest of this step) (T12, the FWAction list). The
   tutorial builds a Fibonacci workflow of unknown length in which each step creates its own successor (T13). Price:
   the graph is only as visible as the last edit; nothing can be planned or prioritised ahead of the step that adds
   it, and a step that adds work must hold the knowledge to describe that work.
3. **Plan a sub-workflow late (Pegasus).** A sub-workflow is a node whose own planning (a `pegasus-plan` call) runs
   as the node's pre-script, when the node is about to run; so a compute job earlier in the outer workflow can write
   the abstract workflow the later sub-workflow node plans and runs, and recursion ends "when a workflow with only
   compute jobs is encountered" (T9, 12.3 and 12.3.4). Price: planning is paid again at each level; Pegasus offers
   hierarchy chiefly against the cost of planning very large graphs at once ("some of the graph transforms can be
   slow depending on how large the graph is").
- **For a coding job (what it forces):** a coding job's graph is mostly not known at the start: which files a change
  touches, how many callers need updating, which tests fail, is found by reading and running. All three mechanisms
  carry over: a "find" step whose result decides the next steps (checkpoint); a piece that, on finding more work,
  returns new pieces or a detour (an edit the scheduler applies); a sub-job planned only when it is reached. What none
  of them removes: the steps below an unresolved discovery cannot start; the discovery step is on the span. So the
  shortest span comes from resolving discoveries early and in parallel (several finders at once), not from planning
  more before starting.

### 1.6 Reuse of finished work: content-addressed caching (T8, T10)

Nextflow computes for every task, before it runs, a hash of the session, task name, container, environment,
inputs, script, referenced global variables and bundled scripts; on resume a task whose hash is in the cache and whose
outputs are still in its work directory is not run again (T8). Input files enter the hash by path, modified time and
size (or, in lenient mode, path and size). Snakemake's cache between workflows hashes a job's code, parameters, raw
input files and software environment, and recursively the hashes of the jobs it depends on, "everything that affects
the content of the output files" (paper 2.5.2), so a job can be served from another workflow's run. Ray's lineage
reconstruction re-runs the task that produced a lost value and "Tasks are assumed to be deterministic and
idempotent" (T7, object fault tolerance).
- **Can:** a step restarted after a failure runs alone; everything upstream is served from the cache; a change to
  one step reruns that step and what depends on it, nothing else.
- **Cannot:** the key must cover everything the output depends on. Every failure mode in the troubleshooting list is
  an input that was not in the key or was not stable (modified input files, timestamps on shared file systems,
  races, non-deterministic merges). A non-deterministic task (Ray: "objects created by actor tasks are not
  reconstructable" by default) cannot be rebuilt by re-running; its result must be kept.
- **For a coding job:** a model session is non-deterministic and reads repository state that is not in any key, so
  "re-run to rebuild" does not apply; what applies is keep-the-result: a piece's result (its diff, its notes) is kept
  and a later failure reruns only the piece that failed, with the others' results as given inputs. The Nextflow
  agent design (section 2.3) makes exactly this move: the agent's invocation is cached by a key over its runner,
  model, instruction, prompt, schema, skills and tools, and "a replay is served only for that exact configuration".

### 1.7 Which ready task runs next: the policies, and that they conflict (T6, T6b, T10b)

Dask's scheduler names five aims and says plainly that "Accomplishing all of these objectives simultaneously is
impossible": first come first served, "Run tasks that are part of the critical path in an effort to reduce total
running time and minimize straggler workloads", release memory, finish related work, use existing work before
creating new work (T6, choosing tasks). What it does: when a worker finishes a task, that task's dependents go first
("depth-first graph traversal", last in first out); ties are broken by a graph scan done once at submission that
approximates the number of descendants, which "helps us to prioritize nodes with longer critical paths and nodes with
many children"; initial tasks are not all released at once: only as many as there are worker threads (times 1.1),
the rest wait in a priority queue on the scheduler, "This ensures we finish existing streams of work before starting
on new work". Worker choice: start soonest, counting the estimated run time of what is queued on the worker plus
the transfer time of inputs it lacks; "the queue-wait-time ... usually dominates". Run times come from "an
exponentially weighted moving average" per function (T6b).
Work stealing in Dask (T6b): steal only when compute time is long against moving the inputs (ratio bins from 8 down
to 1/256, never steal below), or when the victim's backlog is long and many workers idle; steal from the most
loaded; and steal transactionally: "If the task is not yet running, then the worker cancels the task ... If the task is
already running or complete then the worker tells the scheduler that it should not replicate the task elsewhere",
which "avoids redundant work, and also the duplication of side effects".
Snakemake's scheduler (T10b, method 2.5.1 and 3.4) solves an integer program at each completion over the ready jobs:
author priority first, then cores used, then deleting temporary files; it does not find the critical path itself:
"It may also be beneficial to initially identify bottleneck jobs in the graph and prioritize them automatically
instead of relying on the workflow author to prioritize them" is listed as future work.
- **Can:** cheap online rules (dependents first, longest remaining chain first, a bounded number of new starts) keep
  the span short and the working set small without solving anything hard.
- **Cannot:** every rule needs an estimate of task length; without one, "critical path" is a count of descendants,
  which ranks a long single task below many short ones. Moving a running task is refused by design (transactional
  stealing): the engines do not migrate work in flight, because a task's side effects and state would be duplicated.
- **For a coding job:** (a) the next piece to start is the one with the longest chain of work behind it, not the
  next in the lead's list; (b) bound how many new pieces start at once so that started work finishes before more is
  opened (the queue's reason is memory; ours is the repository's working state and the merge load); (c) never copy or
  take over a piece that is already running in another session (a session's side effects are file writes), only one
  that has not started; (d) a learned or measured estimate of a piece's length is what every one of these rules
  consumes; without it they fall back to counts.

### 1.8 The planner and the executor are separate parts, and each is trusted with different things (T8, T9, T14, T15)

Pegasus: the input is an abstract workflow (jobs, files, dependencies, no machines); the planner (`pegasus-plan`)
maps it onto resources, adds data stage-in, stage-out and clean-up jobs, clusters, and writes an executable workflow
that HTCondor's DAGMan runs; retries, rescue workflows "containing a description of only the work that remains to be
done", and provenance capture through a launcher (kickstart) belong to the execution side (T9, introduction). The
planner is not trusted with run-time facts (it uses catalogues and declared run times); the executor is not trusted
with structure (it runs the DAG it is given, in topological order, and retries). Nextflow: "While a process defines
what task is executed, the executor determines how that task is executed in the target environment" (T8). Colmena:
the "Thinker" decides which computations to run and adapts to results; the "Doer" task server accepts task requests
and runs them on a workflow engine (Parsl); they "run as separate Python processes that interact over queues", and
"Results are returned in the order they are completed" (T14). Snakemake with a cluster: it keeps the choice of which
ready jobs to release and passes resources to the cluster middleware, which places them (T10b, 2.5.1).
- **Can:** each side is replaceable alone (a new executor, a new strategy); the deciding side sees results as they
  complete, not in order of submission; the running side can retry and restart without consulting the planner.
- **Cannot:** the planner's choices are only as good as its estimates (Pegasus clusters with declared run times); the
  executor cannot repair a wrong plan (it can only retry the same job, or hand back a rescue workflow).
- **For a coding job:** the planning part (what pieces, in what order, with what each may rely on) and the running
  part (start sessions, watch them, retry, take results in as they complete) are different jobs with different
  failure modes; Claude Code as shipped gives the model in the lead both at once, at every turn. The field's
  separation suggests the running part be a mechanical layer (no model turns for "start, wait, collect, retry"), and
  the deciding part a model that sees completed results as they arrive.

### 1.9 Learning inside the engine: what it needs, and where it stops (T6b, P1)

The field's light form is a run-time estimate per kind of task (Dask's moving average per function, T6b; Pegasus's
declared run times, T9); its heavy form is a learned scheduler. Decima (P1, read for its method, sections 2, 4, 5.1,
5.3, 8; results not kept): a graph network turns each job DAG into per-node embeddings ("aggregated work along the
critical path starting from the node"), per-job and global embeddings; a policy network picks, at each scheduling
event, which stage runs next and how many executors each job holds; it is trained by reinforcement learning on
simulated runs with a reward of minus the job count times the elapsed time. The inputs it needs are each stage's
remaining tasks and expected task duration, and the DAG. Its own discussion of limits: robustness to "more drastic
workload changes" is open; online adaptation runs into "the large sample complexity of model-free RL"; it "never
preempts running tasks" (that keeps the decision problem tractable).
- **Can:** pick the sweet spot of parallelism per job (more workers stop paying past a point that differs per job)
  and the order of stages, from the graph's shape and size attributes, without hand-made rules.
- **Cannot:** work without the DAG and per-stage durations at decision time, or without thousands of simulated
  episodes from a simulator faithful to the system; it learns one workload's policy.
- **For a coding job:** the graph and the durations are exactly what a coding job does not have at its start (1.5);
  and a simulator of model sessions on a codebase does not exist. What carries over is the light form: an estimate
  of a piece's length and of its reading overhead, learned from past sessions, is the input every rule of 1.7 and the
  grain rule of 1.3 needs. A learned policy would sit on top of that only after the estimates exist.

## 2. How the field composes systems: the pipelines, and which part covers which weakness

### 2.1 The layered stack every mature engine is built as

Read across T8 to T15, the systems are all built as the same four layers, each covering a weakness of the one above:

| layer | example | weak at | covered by |
|---|---|---|---|
| description (what, not where) | Pegasus abstract workflow; Snakemake rules from targets; Nextflow processes and channels; FireWorks spec | knows nothing of machines, run times or failures | the planner below adds them |
| planner / mapper | `pegasus-plan`; Snakemake's DAG builder and its scheduler program; Colmena's Thinker | works from estimates; cannot see run-time facts; a big graph is slow to plan (Pegasus 12.3) | late planning (sub-workflows planned when reached; checkpoints re-planned); results streamed back as they complete (Colmena) |
| engine / DAG manager | DAGMan; Nextflow's dataflow runtime; Dask scheduler; FireWorks LaunchPad | overhead per task (60 s on a grid, about 1 ms in Dask); cannot split a task | clustering, grouping, fusing applied by the planner above it; pilots below it |
| execution / workers | HTCondor, Slurm, cloud batch; Parsl workers; Ray workers | failures, slow nodes, lost outputs | retries and rescue workflows (Pegasus), lineage re-execution (Ray), cache and resume (Nextflow, Snakemake), work stealing (Dask) |

### 2.2 The pairings, each with its place

1. **Merge before the executor, because the executor's overhead is per task.** Pegasus clusters short jobs at
   planning time against an overhead of "60 seconds or more" per job (T9, 12.1); Snakemake groups attach short jobs
   to long ones (T10); Dask fuses linear chains and inlines cheap tasks so they "run on the same worker" (T6c, the
   optimisation guide: cull, inline, fuse). The planner covers the engine's fixed cost.
2. **Re-plan after discovery, because the planner cannot see what a step will find.** Snakemake checkpoints,
   FireWorks actions, Pegasus late-planned sub-workflows (1.5). The running step covers the planner's blindness.
3. **Cache below, because the executor will fail.** Every engine keeps finished outputs by a key, so a failure
   reruns one step (1.6); Pegasus adds a rescue workflow of only the remaining work (T9). The store covers the
   executor's failures.
4. **A queue between the deciding part and the doing part, because decisions and runs proceed at different speeds.**
   Colmena's Thinker and Doer over two queues, with results returned in order of completion (T14); Ray's ray.wait
   pattern for backpressure (T7); Dask's scheduler queue that releases initial tasks only as threads free up (T6).
5. **Steal at run time, because placement decided up front is wrong when run times are uneven.** Dask's stealing
   with its cost test and its transactional rule (T6b); work stealing in the theory (T2).
6. **Put the reasoning node inside the graph, deterministic nodes around it.** The Nextflow agent design (T15) makes
   an agent "a task-shaped primitive whose body is an agentic tool-calling loop", one invocation per input record,
   so "parallelism, caching, resume, retry, lineage and reporting are inherited rather than rebuilt", and states the
   pattern the field settled on: "plan, shard deterministically, map agents in parallel over bounded shards, then
   reduce", with the rule "Put agents where reasoning is required ... Everything else is deterministic." Its tools
   are the engine's own modules, so a tool call is itself a dataflow node with containers, retry and cache; its
   non-goals for version 1 are long-lived agents with memory, agents that subscribe to channels mid-loop, and
   agent-to-agent calls.
7. **A learning node steers simulation nodes through the task server, never directly.** Colmena's agents decide
   which simulations to run next from results as they arrive; the task server and its engine run them (T14). The
   learner covers the plan's blindness to results; the engine covers the learner's ignorance of resources.

## 3. Shapes of work these engines handle that a flat "lead hands out pieces" does not

| shape | mechanism (source) | what it must know | a coding job's equivalent | can a model session supply it? |
|---|---|---|---|---|
| graph that grows as results arrive | FireWorks `additions`, `detours` (T12); Colmena agents (T14) | the step that finds work must describe it | a piece finds three more callers to change | yes: the session that found them can write their briefs; the scheduler must accept new pieces from any session, not only from the lead |
| scatter over data found mid-run | Nextflow one task per channel value (T8); Snakemake checkpoint with a directory output (T11) | the set of items, once found | the list of files a search returns | yes, if the search's output is a list the scheduler reads, not prose in a lead's window |
| steps that rewrite what follows | FireWorks `mod_spec`, `defuse_children` (T12); Snakemake checkpoint changes the inputs of later rules (T11) | which later steps are affected | a test result that changes which fix is needed | partly: a session can say "cancel these, add these"; the effect on pieces already running in other sessions cannot be undone |
| nesting | Pegasus sub-workflows planned when reached, recursion (T9, 12.3); Ray nested tasks (T7) | the sub-job's plan, made late | a piece large enough to be its own job | yes; the price is a planning pass per level and the reading overhead per new session |
| reuse of a finished step by its inputs | Nextflow and Snakemake hash keys (T8, T10b) | every input of the step, stable | a piece already done in an earlier attempt | only as keep-the-result, not re-run (1.6) |
| a step restarted alone after failure | Pegasus retry and rescue workflow (T9); Ray lineage (T7) | which outputs are lost; deterministic steps | one helper's piece failed its test | yes: rerun that piece with the others' results given; the session is not deterministic, so its first result is kept, not rebuilt |
| short steps merged | Pegasus clustering, Snakemake groups, Dask fuse (T9, T10, T6c) | each step's run time | many one-line edits | yes, and cheaply: one session takes a batch |

**The serial start.** The engines that plan first (Snakemake builds the whole DAG before the first job; Pegasus plans
before it submits) pay the planning on the span; Nextflow pays none, because a task starts as soon as its input value
exists. What they do about it: plan a part and defer the rest (checkpoints, sub-workflows planned late). For a coding
job the counted front (count 15 item 1: 12 % of time pooled, half of it in jobs under 7 minutes, 84 % model time,
3 turns) is the lead planning before anything else starts; the dataflow answer is to start the first independent
reads and finds while planning, and to plan only to the first discovery.

**One long step everything waits for.** No engine shortens a long task itself; they (a) start it first (critical path
priority, T6), (b) attach the short work to it so its wait is used (Snakemake groups, T10), (c) split it only if the
author can (1.3). The counts say the largest piece is 2.1 times the mean piece and 28 % of the time after the front
(count 15 item 5); in jobs over 98 minutes, a thread waiting on one long command holds a quarter of the time (count 15
item 3). For those, the field's answer is to start the long command first and fill its wait with the rest.

**Granularity: from what information.** Pegasus: declared run times and a cap per cluster, or a fixed count per level;
Dask: a fixed overhead per task, measured run times per function, and automatic fusing of linear chains; Ray: a rule
of thumb of one second; Snakemake: the user's groups. None infers a split; all merge.

## 4. Candidate nodes for the kit's pipeline (from this field; not a design of the kit)

Each: what it must know and when; trade-offs; what must stand next to it; how it changes the shape of a job. "Counted"
means counts 13 to 15; everything else is not counted.

1. **Dataflow start (no planning gate).** A piece starts when the facts it needs exist; the lead does not finish a
   plan first. Knows: for each piece, what it needs (files, an interface, a finding). When: at the piece's creation.
   Trade-off: removes the front from the span where the front is planning (counted: 12 % of time pooled, 51 % in jobs
   under 7 minutes), but only for pieces whose needs are known early; a piece whose needs are a discovery still waits.
   Next to it: node 2, and a written record of each piece's needs (1.4 (c)). Shape: pieces run during the front.
2. **Discovery steps as checkpoints.** The job's first steps are finds (which files, which callers, which tests
   fail), several at once; each returns a list, and the scheduler expands the list into pieces (one per item, or
   batches by node 4). Knows: the list. When: when the find ends. Trade-off: the find is on the span; parallel finds
   shorten it; a find that returns prose instead of a list cannot be expanded mechanically. Next to it: node 3.
   Shape: the graph grows from the finds' outputs, not from the lead's reading.
3. **Graph edits from any running piece.** A piece may return "add these pieces", "insert this step before my
   dependents", "cancel these" (FireWorks' actions as the model). Knows: what it found. When: at its end, or mid-way
   by a message. Trade-off: the graph is visible only as far as the last edit; pieces already running elsewhere cannot
   be undone by a cancel. Next to it: node 6 (who decides whether an edit is accepted), node 7 (the record of edits).
4. **Grain controller (merge, never split blindly).** Decides whether a piece gets its own session or is batched with
   others or kept by the session that already holds the context, by comparing the piece's expected work with the
   overhead of a new session (counted: 209 s median and 17 calls to a helper's first write; 3.8 s spawn; 83 s median
   from a helper's result to the lead's next message) and with a warm session's cost of the next file (counted: 44 s
   in a helper, 60 s in a main thread, from one write to the first write of a new file). Knows: an estimate of each
   piece's work (not counted per piece before it runs) and of the reading it shares with other pieces. Trade-off: a
   wrong estimate merges a long piece into a batch (as slow as its sum) or splits a short one (overhead dominates).
   Next to it: node 8 (estimates). Shape: fewer, longer pieces where reading is shared; separate sessions only where
   work is long against reading.
5. **Critical-path-first release with a bound on starts.** Of the ready pieces, start those with the longest chain
   behind them; open new pieces only as running ones finish (Dask's queue), and start the longest command or piece
   first so that the rest fills its wait. Knows: the graph's chains and estimated lengths. Trade-off: without
   estimates it ranks by descendants; a bound on starts trades some parallelism for less half-done work. Shape: the
   longest piece is never started late.
6. **Planner and runner as separate parts.** A mechanical runner (start a session, watch it, collect its result,
   retry it, apply a graph edit) with no model turns; a model planner that receives results in order of completion
   and decides only what to add, cancel or merge (Colmena's Thinker and Doer). Knows: runner, the session states;
   planner, results. Trade-off: the planner sees only what results say; the runner cannot repair a plan. Shape: the
   lead's per-result turns (counted: 3.9 s model time, but 83 s to the next message) leave the span when the runner
   collects and the planner is woken only for decisions.
7. **Keep-the-result store and a rescue list.** Every finished piece's result (diff, notes, test outcome) is kept
   under a key of what it was given; a failed piece reruns alone with the others' results as inputs; an interrupted
   job resumes from the list of unfinished pieces (Pegasus's rescue workflow). Knows: each piece's inputs. Trade-off:
   the key cannot cover repository state the piece read but was not told about (1.6), so a kept result can be stale
   after another piece's write. Next to it: the check that a piece's inputs did not change before its result is used.
8. **Estimator (the light learned part).** Predicts a piece's work and its reading overhead from its description and
   past sessions (Dask's moving average per kind of task as the minimal form). Knows: past sessions' measured times
   by kind of piece (counted in aggregate; not per kind of piece). Trade-off: needed by nodes 4 and 5; wrong on a new
   kind of piece; a learned scheduler on top (Decima) needs a simulator and a DAG that a coding job does not have at
   its start, so it stands last, not first.
9. **The agent as a node inside the graph.** Model sessions are the reasoning nodes; finds, test runs, formatting,
   merging and collection are deterministic nodes around them (Nextflow's agent design). Trade-off: deterministic
   nodes are fast and cacheable, so every step that can be a script should be one; a model node is not replayable.
   Shape: the long `run` share (counted: 25 % of time, of which commands running 12.4 points) is held by
   deterministic nodes that the planner starts early and in parallel, not by a session waiting in the foreground
   (counted: 15.8 % of time is a thread alone waiting on one long command).

What none of these removes: the session that holds the longest chain of dependent reasoning is still the span. The
field's levers on it are only: cut false edges, split where the content allows, start it first.

## 5. Where the published systems of this field stop (what none of them does that the kit would need)

- **None splits a task.** All merge; splitting is the author's. For the kit, the knowledge of where a coding piece can
  be cut is in a session that has read the code, so splitting must be a node that reasons (a model), not a scheduler.
- **None has a worker whose start is mostly its own reading.** Their overhead per task is a queue wait, a launch or a
  transfer; ours is a session's model turns before its first write (counted: 92 % model time in median). Pilots and
  warm workers (not read here; see section 6) remove launch cost, not reading cost.
- **None lets a task's inputs be the whole shared state that other tasks write.** Their key assumption is declared
  inputs and outputs (files or values); a coding piece reads and writes one repository. Nextflow's troubleshooting
  names the failure ("If a process modifies its input files, it cannot be resumed").
- **None migrates work in flight.** Dask refuses to steal a running task by design; Decima never preempts. A slow
  session cannot be taken over mid-piece; only unstarted work can move.
- **The agent-in-the-engine design (Nextflow, 2026-08) is the closest, and it stops at one invocation per record:**
  no long-lived agents with memory, no agent that subscribes to channels mid-loop, no agent calling agents (its stated
  non-goals); its scheduling is the engine's ordinary one; it has no grain control for model sessions and no estimate
  of a session's length.
- **None learns from the work itself what the graph is.** Learned schedulers take the DAG as given.

## 6. Not read, not found

Fetched and not read (texts kept in the folder; a successor or session D may open them; I judge none of them would
change a principle above, except where marked):
- Pilot jobs, late binding and warm workers: RADICAL-Pilot paper (`radical-pilot`), the building-blocks paper
  (`rp-blocks`), Parsl paper (`parsl`), Flux paper (`flux`). Marked: a pilot that holds a loaded worker and is handed
  tasks (late binding) is the field's answer to start cost; whether a "warm session that already read the shared
  context" is the kit's form of it is the one question from this field left open. Teaching source for it not found
  yet (TaskVine's and Parsl's own docs are the place to look).
- AiiDA (`aiida-engine`, `aiida-1.0`): work chains with persisted checkpoints and a provenance graph; not read.
- Colmena paper (`colmena`) and DeepDriveMD (`deepdrivemd`): the design page (T14) was read instead.
- Ray paper (`ray`): the docs pages (T7) were read instead.
- Surveys (`wms-characterization`, `bux-leser-survey`, `common-components`, `community-roadmap`): not read.
- Docs fetched, not read: Cromwell call caching (`cromwell-cache`), Toil architecture (`toil-arch`), Dask futures
  (`dask-futures`), the Snakemake rules page beyond the checkpoint section (`smk-rules`), Nextflow's `workflow.mdx`,
  `executor.mdx`, `agent.mdx` and two other design records (`nextflow-docs`).
- Not fetched: Galaxy, CWL and Toil papers, WDL scatter, TaskVine and Work Queue docs, HyperQueue, Spark speculation;
  the straggler papers (MapReduce, LATE, Mantri, Dolly) are held in `docs/program/evidence/round3-2026-11-18/papers/budget/`
  and were read in an earlier round (the board's c1 and a1 records); not re-read.
- Failed: Pegasus's 2015 overview paper (OSTI served a page, the NSF copy came damaged twice) and the FireWorks paper
  (damaged copy); their own documentation was read instead.

## 7. Reading ledger

Root: `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\A\` (each source in its own folder;
`text.txt` extracted text; `src.*` original; `MANIFEST.md` lists address, bytes, date).

Teaching sources read end to end (T) against papers opened (P):

| # | source | kind | folder | read |
|---|---|---|---|---|
| T1 | CMU 15-210 lecture, parallel scheduling | course deck | `cmu15210-scheduling` | all |
| T2 | MIT 6.886 lecture, work-stealing analysis | course deck | `mit6886-workstealing` | all |
| T3 | Stony Brook CSE 613 lecture 4, greedy scheduling | course deck | `sbu613-lec4` | all |
| T4 | Dask best practices | system guide | `dask-best` | all |
| T5 | Dask delayed best practices | system guide | `dask-delayed-best` | all |
| T6 | Dask scheduling policies | system design doc | `dask-policies` | all |
| T6b | Dask work stealing | system design doc | `dask-stealing` | all |
| T6c | Dask graph optimisation (cull, inline, fuse) | system guide | `dask-optimize` | all prose; API listing skimmed |
| T7 | Ray patterns: too fine-grained tasks, nested tasks, get in a loop, limit pending tasks; object fault tolerance (lineage) | system guide | `ray-finegrained`, `ray-nested`, `ray-getloop`, `ray-limit-pending`, `ray-lineage` | all five pages |
| T8 | Nextflow overview; caching and resuming | system concepts guide | `nextflow-docs/overview.mdx`, `cache-and-resume.mdx` | all |
| T9 | Pegasus introduction; optimising workflows (12.1 short jobs, 12.2 clustering, 12.3 hierarchical workflows) | system guide | `pegasus-intro`, `pegasus-optim` | introduction all; 12.1 to 12.3 prose (catalogue code skipped); 12.4 to 12.7 not read |
| T10 | Snakemake job grouping | system guide | `smk-grouping` | all |
| T11 | Snakemake data-dependent conditional execution (checkpoints) | system guide | `smk-rules` lines 1837 to 1990 | the section |
| T12 | FireWorks guide to writing Firetasks (the FWAction list) | system guide | `fw-firetasks` | the FWAction part |
| T13 | FireWorks dynamic workflows tutorial | system tutorial | `fw-dynamic` | all prose |
| T14 | Colmena design | system design doc | `colmena-design` | all |
| T15 | Nextflow design record "Agent Primitive" (accepted 2026-08-01) | builders' design record | `nextflow-docs/adr-20260801-agent-primitive.md` | all |
| P1 | Decima, learning scheduling algorithms for data processing clusters (arXiv 1810.01963) | paper, for method | `decima` | sections 2, 4, 5.1, start of 5.3, 8; results not kept |
| P2 (T10b) | Snakemake method article (F1000Research 10:33, v2) | builders' method article | `snakemake` | 2.5.1 to 2.5.3, 3.4, the conditional-execution example; rest not read |

Count: 17 teaching sources read end to end or by whole section (T1 to T15 with T6b, T6c), against 2 papers opened for
a method (P1, P2). Teaching leads.

Shared-notes folder: nothing from other sessions was there when this session started.

