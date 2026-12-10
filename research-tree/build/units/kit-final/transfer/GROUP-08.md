# Group 8

49 blocks, from: S1 S2 S3a S3b S4a S4b S5a S5b S6a S6b S7 S8b

### S1-50. A request carries all it needs; a result comes with the list of what failed; one failure stays inside its request
- From: P52-67, P52-74, P52-75 (rust-analyzer, `t3-rustanalyzer/architecture.md` 227-251, 451-495).
- In the field: "the server is stateless, a-la HTTP ... the second request should include enough info to re-create
  the context from scratch"; analyses return "(T, Vec<Error>)" because broken code "is not an error condition"; "Each
  LSP-request is protected by a catch_unwind" so that "a panic in an isolated feature should not bring down the whole
  process"; the loop accepts "an enum of possible events (closed)", so that "It's easy to see all the things that
  trigger ... processing, together with their performance"; a profiler logs what takes longer than a set time.
  Sizes: none that carry. [account]
- In the kit: three rules of form for a worker of one request, each already in the record without this source: the
  request is sufficient by itself (group 8); the product comes with what was not done, named (group 7, point 1); a
  crash is contained (group 8, point 5). And one for the dispatcher: a closed list of events (group 5, point 9).
- Law carried: none beyond the rules.
- Condition carried: met by a worker that is one request on a prefix.
- Size carried: none.
- Group: 8, 7 and 5.
- Competes with, depends on: none wants its place.
- Opened: account only.

---

### S2-33. State saved at every step boundary, in one declared context; anything else is lost
- From: ACC-P37: P37-9; ACC-P38: P38-28; ACC-P41: P41-54, P41-56; ACC-C37: C37-29, C37-36, C37-38; ACC-O2: O2-7,
  O2-10; FIELD-KIT-labsched: A7-012, A7-027.
- In the field: a long job is a chain of steps, and between steps its state is written where any worker can read
  it. AiiDA: data passes between steps only through a context "persisted between step transitions"; "in between
  each step of a work chain, the engine automatically saves the progress to allow a restart from the last
  checkpoint"; a plain function "cannot be saved ... all the work it performed up to that point will be lost"; it
  depends on "all step-to-step data put in ctx (anything else is lost at a restart)" and on "steps short enough
  that a lost step is cheap" (account; X-237 113-116); each runner has a persister that writes the process to the
  database (370-374). Ray rebuilds lost objects by running their lineage again, and an actor by replaying its calls
  from its last checkpoint: "checkpointing enables only 500 methods to be re-executed, versus 10k re-executions
  without checkpointing" (`ray\text.txt` line 511 [opened]); 400 of 2,000 actors were rebuilt in about 70 s
  (account). Pegasus keeps a rescue log inside the allocation and a rescue DAG outside (X-253 328-337, 815-820;
  X-254 208-222). Toil's job store holds intermediate files and checkpoints, and "workflows can be resumed after any
  combination of leader and worker failures" (X-258 381-410). After a crash of HyperQueue's server "the last few
  seconds of progress may be lost" (account). Spark keeps at least 100 batches recoverable, writes received data to
  a log ahead of use, and checkpoints every so many iterations "to avoid stackOverflowError due to long lineage
  chains" (X-261 5038, 5447-5455, 5570-5576). Parsl saves "whenever a task completes" and nothing inside a task
  (account).
- In the kit: `TRANSFER.md` group 8 point 1 (the record must be sufficient), and the shipped rule that the state of
  the work is kept with the work.
- Law carried: the work lost at a failure ≤ the step under way; without a checkpoint the replay is every step since
  the start (the field: 20 to 1). What a successor may use = the recorded context and nothing else: the field holds
  sufficiency as a rule of the engine.
- Condition carried: for a worker of one request the step is the request, and nothing inside it is saved (Parsl's
  case): the loss is one request. For a chain held in one session the steps are the session's requests, and the
  rule needs the session to write its context at each boundary, which a program outside the session cannot force.
  Steps "short enough that a lost step is cheap" is a choice (S2-32).
- Size carried: 500 against 10,000. In the kit one loss costs one request's tokens: its prefix read at the cached
  weight and its output so far.
- Group: 8.
- Competes with, depends on: S2-10 (the resident worker); `TRANSFER.md` group 7 point 3 (the end of a pass). Depends
  on S2-36.
- Opened: `ray\text.txt` line 511.

### S2-34. A lost worker's task returns to the queue and any worker takes it
- From: ACC-P38: P38-49, P38-62, P38-79; ACC-O2: O2-10, O2-11; FIELD-KIT-labsched: A7-014, A7-048.
- In the field: a task stays in a queue outside every worker until a worker says it is finished; a worker that
  falls silent loses it to another. AiiDA: "each task is only sent to exactly one runner at a time and will
  eventually be executed. A task is kept in the queue until it is explicitly acknowledged as completed by the runner
  that received it" (X-237 377-379); heartbeats, "to which the worker must respond in a timely manner, otherwise,
  upon missing two consecutive responses, RabbitMQ assumes the worker to be dead and triggers the rescheduling
  mechanism. It is for this reason that kiwiPy runs a separate thread so that, even when AiiDA processes are under a
  heavy and blocking workload, it is able to respond" (`aiida-engine\text.txt` lines 912-914 [opened]); the interval
  is not given. The worker that takes the task continues "from the last clean state"; the step under way is run
  again (account). HyperQueue: the task "will begin executing from the beginning" on another worker, under an
  instance id that rises with each execution so that the program can tell a restart from a first run (account).
  Spark: a heartbeat every 10 s against a time-out of 120 s, the first to be "significantly less than" the second
  (X-261 2184-2199); a client connection is pinged after 60 s idle and is dead with no answer in 20 s (3250-3409).
  TaskVine: keep-alive every 300 s, time-out 30 s (account). The centre itself is restarted: a daemon relaunches
  crashed runners; a driver is restarted on a non-zero exit (X-237 370-374; X-261 482-498).
- In the kit: the shipped claims, leases and generations, and group 8.
- Law carried: time to notice a dead worker = k × the interval (k = 2; or a time-out of 12 intervals); a task issued
  again carries a rising attempt number; only an acknowledged result closes a task.
- Condition carried: a heartbeat needs a worker that can answer while it works. A request does not answer; what the
  centre sees is whether it has returned (and, if the platform streams, tokens arriving: not stated in any text
  read here). So the kit's rule for a dead worker is a time-out per kind of place, a multiple of Q13: the lap of
  S2-11 with another consequence. "Exactly one runner at a time" breaks at the time-out, since the silent worker
  may still return (S2-39's dilemma).
- Size carried: k = 2; 10 s against 120 s; 300 s and 30 s. For the kit a multiple of Q13, which is not known.
- Group: 8.
- Competes with, depends on: S2-11 (replace against add); S2-39. Depends on S2-33, Q13.
- Opened: `aiida-engine\text.txt` lines 912-914.

### S2-35. Capacity that can be taken away: a task starts only where it fits what is left
- From: ACC-C37: P37-29, P37-33; ACC-P38: P38-50, P38-53; ACC-P41: P41-56, P41-60; ACC-O2: O2-33;
  FIELD-KIT-labsched: A7-047.
- In the field: HyperQueue's workers "are designed to be volatile": each knows its remaining lifetime; a task's time
  request is "the minimal remaining lifetime that a worker must have in order to start executing the task"; a
  separate time limit ends it as failed and "has no impact on scheduling". Its worked case: most tasks take 10
  minutes and some up to 30, which ones unknown: limit 35, request 10, since a start on a worker that ends sooner
  "would only cause unnecessary lost computational resources"; a worker in a one-hour allocation starts with "59m
  58s", so a request of one hour never fits (account; the wording was searched for at the source and not found
  within the search's limit). A drained worker finishes what runs and returns what has not started (account). WDL
  tells a task its `end_time`: 0, no limit; None, unknown; a positive value is "a guarantee that the task will be
  preempted at the specified time, but is *not* a guarantee that the task won't be preempted earlier" (X-257
  6715-6732); a `short_task` may be put on "preemptible" machines (6434-6436). Toil: such machines "lowered the cost
  of our RNA-seq compute job 2.5-fold, despite encountering over 2,000 premature terminations" (X-258 408-410; this
  is the C5 of `TRANSFER.md`, there on the account only); the cost per sample rose slightly at 32,000 cores because
  provisioning "directly affected the spot price" (425-428). Snakemake counts restarts of a machine per rule (X-246
  780-791). What makes it safe: outputs kept outside the worker ("any shuffle state written by an executor may
  continue to be served beyond the executor's lifetime", X-262 153-182) or moved off before it goes; with nowhere to
  move them "shuffle blocks will be lost" (X-261 2287-2339, 1153-1196).
- In the kit: `TRANSFER.md` 4.5, the particular of A3 ("a place is not started in a slice of the token window too
  short for it"), and group 8 point 5.
- Law carried: start(place) iff what is left of the window, in budget and in time, ≥ the place's request; the
  request is the usual need of its kind, and a separate cap ends the rare long one. The window's end is the known
  `end_time`; the meter's late reading makes it "may be preempted earlier".
- Condition carried: the task can be run again from its start (S2-6: met); results live outside the worker (met). A
  cheaper class of capacity that can be withdrawn: Q14, not known.
- Size carried: the request at the usual time and the cap at 3.5 times it (10 and 35 minutes). The 2.5-fold and
  18-fold are prices of machines and do not carry.
- Group: 8 (point 5) and 5.
- Competes with, depends on: `TRANSFER.md` group 5 point 4 (the back-off from the window's limit: the same margin by
  another rule). Depends on S2-20, Q2, Q14.
- Opened: account only.

### S2-36. The record: ids made from content, links that never point forward, one creator for each item, explicit states
- From: ACC-P39: P39-7, P39-20, P39-21, P39-22, P39-23, P39-24, P39-25, P39-76, P39-82; ACC-P41: P41-12, P41-29,
  P41-44; ACC-O2: O2-1, O2-2, O2-3, O2-4, O2-5; ACC-O2b: O2b-14, O2b-45; FIELD-KIT-labsched: A7-017, A7-021, A7-025.
- In the field: everything run and everything made is a record with an identity, a state and links. AiiDA:
  calculations "create new data"; "workflows are not allowed to generate new data, but can only return existing
  data"; "a data node can be created by at most one calculation"; the graph of data and calculations is acyclic
  "because of the causality principle", while the graph of who called whom is not; attributes and files "are
  immutable once the node is stored, since ... allowing them to be changed would invalidate the provenance of
  descendants"; "a posteriori reconstruction of provenance has become an intractable task. Instead ... a priori
  provenance should be effortlessly enforced" (X-237 lines 14, 103, 267-273). Nextflow's lineage: ids "are unique
  and content-addressable"; a run's id is its task hash; "the identity of a run is determined only by the code and
  inputs, not the outputs", so outputs are records apart and "an upstream record cannot depend on a downstream
  record"; an observer writes at four events; `check` tells "whether an output file has been modified since it was
  produced"; `diff` of two records explains a cache miss; records name files by path, so "If the work directory
  were moved, the corresponding lineage records would be invalidated"; labels are per run or per output, "not
  per-sample or per-file", and an index file is the fine form, "more robust than encoding this information into
  file paths" (X-245 lin:47-192; wf:234-290). Building blocks: each entity has "a set of states, events and
  errors"; "The order of the state is guaranteed by the implementation ... while events are unordered but always
  contained within two defined states. Errors are always associated to an entity, state and event"; coordination
  "cannot be assumed to happen implicitly but has to be codified on the base of an explicit model of the entities'
  states" (account). AiiDA's process is a state machine of six states with declared exit codes (account). Ray holds
  all control state in one store so that every other component is stateless and restarts by reading it; the store's
  memory "grows linearly with the number of tasks tracked" and stalled at 50 million without flushing (account). A
  Dask future has five states, one of them "lost" (X-241 2359-2369). "all data manipulations are performed via tools
  (as opposed to ad-hoc scripts or manual editing)", which is what makes the record whole (X-260 line 108); a
  report is built from what was tracked for each job (X-247 425-427). A tag on an input is carried through every
  step (X-259 L324). For large runs: "collect provenance at a coarse level initially, but capture more detailed
  information when problems are observed" (X-249 700-711); capture "automated and embedded", so that a run is
  recorded "by default" (X-252 77-111). Sizes: a database of 7,318,371 nodes; stored reachability for one million
  nodes took 226 million rows and 200 GB and was replaced by computing it on demand, about twice as slow per query
  on shallow graphs (X-237 489-531).
- In the kit: the ledger of `TRANSFER.md` group 8.
- Law carried: a record's id = a hash of what was asked and from what; a result is a record apart, made by exactly
  one attempt; links run only from later to earlier; a stored record is never changed, and a new fact is a new
  record; states come in a fixed order and an error is tied to a state; only programs write the record, and every
  change to the work goes through a program that writes it.
- Condition carried: "workflows ... can only return existing data" is CLAUDE.md rule 5's "the coordinating session
  only coordinates" [record] in the field's words; it is met where workers propose and a program applies.
  Immutability: met by a file that is only added to. Detail coarse at first and fine after a fault differs from
  `TRANSFER.md`'s "finest at the borders" in when detail is taken, not in where.
- Size carried [mine]: one record for each change of state: at about one decision a second (S2-19), under 100,000 a
  day, far below the field's millions.
- Group: 8.
- Competes with, depends on: S2-19 (a transaction for each record is the centre's ceiling); S2-7. Depends on S2-39.
- Opened: account only.

### S2-37. Lifetimes declared for what is kept; removal when the last consumer is done
- From: ACC-P37: P37-11; ACC-P38: P38-36, P38-57, P38-60; ACC-C37: C37-1, C37-14, C37-37, C37-47; ACC-O2b: O2b-17,
  O2b-40; FIELD-KIT-labsched: A7-002, A7-028.
- In the field: Pegasus: staged inputs "can be safely deleted once the jobs that require this data have successfully
  completed", outputs once they are staged back; cleaning only at the end fails where "the peak storage used during
  the workflow may exceed the space available". Its first version gave each compute job a cleanup job, and so "the
  number of jobs that needed to be executed doubled"; cleanup jobs are now grouped, 2 for each level (X-253
  658-713). Sizes: the peak footprint of one workflow from 3 TB to 1.8 TB (X-254 350-352); a scratch space of 15 TB
  against a peak of about 50 TB (X-253 705-711). TaskVine gives each file a lifetime: task, workflow (the default),
  worker, or forever ("use with care") (account). Dask: "Dask will only compute and hold onto results for which
  there are active futures ... When a future is garbage collected by your local Python session, Dask will feel free
  to delete that data or stop ongoing computations" (`dask-futures\text.txt` lines 121-125 [opened]). Snakemake:
  temporary files are deleted once no rule needs them (X-247 593). Spark: cleanup tied to garbage collection "may
  happen very occasionally or not at all", hence a forced collection every 30 minutes (X-261 2090-2130); kept
  history is bounded by counts (1,000 jobs; 100 batches; 200 sessions) (1576-1598, 5150-5160, 5494-5499); caches
  have a size and a time to live (4189-4193, 5341-5345); received data is dropped from memory by default
  (5457-5474). Removing early has a price: "this cleanup may cause stage retries and regenerate shuffle files if the
  same dataframe reference is executed again" (3709-3713). Small data kept on the centre for a task is "cleaned up
  when the task is forgotten" (X-241 2005-2032).
- In the kit: what the kit holds while a job runs: copies of the work on disk, kept variants (`TRANSFER.md` group 4
  point 6), results that wait for the whole check, entries of the record; and warm prefixes, whose lifetime the
  platform sets (Q4).
- Law carried: removable(x) = every consumer of x has finished and been accepted. Removed earlier, x may have to be
  made again (tokens). Removed later, the peak of what is held is higher. Housekeeping done for each item doubles
  the number of steps; done for each level it does not.
- Condition carried: the consumers are known from the graph (S2-3: met for a fixed graph; for a kept spare the
  consumer is the whole check at that place). The peak binds on this machine as in the field's case: its disk stood
  at 13 GB free during this round [record, a commit message of this repository, e3b27eaa].
- Size carried: a peak 40 % lower in the field's case. The kit's peak = copies × the size of the work + the kept
  variants of each open place: not counted.
- Group: 8 (and 9 b).
- Competes with, depends on: `TRANSFER.md` group 4 point 6 (spares kept) and group 9 (b). Depends on S2-3, S2-36.
- Opened: `dask-futures\text.txt` lines 121-125.

### S3a-11. What a successor is given: the state, or also how it was reached; what crosses a hand-over
- From: `FIELD-KIT-agents.md` A8-069 (B5 hand-offs); `ACC-O3` O3-41 (parallact l.901-969); `ACC-P48` P48-24
  (LangChain subagents l.701-736), P48-25 (l.738-773), P48-30 (handoffs l.375-419), P48-31 (l.421-427). And X-273
  l.2902-2906 (listing 6).
- In the field: two hand-over forms: "You are picking up the current state of the files as they left it. Continue
  from that state", or the same plus "their edit history is available in the git log" (l.2904-2906). Measures
  (O3-41): survival, the share of the first agent's added lines in the final state; overwrite, a hand-over where
  the receiver removes at least half of the lines its predecessor added; redo, at least three lines removed by the
  other and restored on the next turn; they "measure textual persistence rather than semantic preservation". Sizes:
  contradictory: 79 % of the first agent's lines survive and 23 % of hand-overs are overwrites (complementary 95 %
  and 5 %); with an overwrite the first requirement passes in 37 % of runs against 73 %, both in 26 % against 55 %;
  "with history, overwrites rise from 15% to 30% of handoffs and redos from 15% to 39% of reentrant runs (both
  p < 0.001)" [opened l.330]; agents "compare attributed edits with their own requirement and replace them as
  incorrect attempts", and restore by checkout or revert "in 31% of redos with history, compared with 7% without"
  [opened l.333]. In-turn with history against files only: 50 against 54, p = 0.727 on Opus; open-weight 53 against
  60, significant in 2 of 6 (tables 20, 21). The LangChain pages, which state no measured size: a helper is given
  "only the task description" and "re-derives everything the parent already did", or the parent's history, "at the
  cost of a larger prompt and less isolation" (P48-24); only its last message returns, and "a common failure mode
  is that the sub-agent performs tool calls or reasoning but doesn't include results in its final message"
  (P48-25); at a hand-over pass the call and its acknowledgement, "only these two messages, not the full subagent
  history", since the receiver "may become confused by irrelevant internal reasoning, and token costs increase
  unnecessarily"; a summary goes in the acknowledgement if more is needed (P48-30); what to filter is left to the
  builder (P48-31).
- In the kit: `TRANSFER.md` group 8, point 1: what a successor does depends on the recorded state only, "not on how
  that state was reached". Here one measured consequence of giving the path as well.
- Law carried: none in closed form. The statement with its size: adding the attributed path to the state doubled
  overwriting where the successor had a requirement of its own.
- Condition carried: a successor with a different requirement. A successor that takes up the same requirement (the
  kit's remake of a failed place) was not measured; the pages name the forked form for that case, without a size.
- Size carried: overwrites 15 to 30 % of hand-overs; survival 79 %; a hand-over of two messages.
- Group: 8
- Competes with, depends on: S3a-39 and S3a-40 (earlier attempts shown to the next one, on purpose);
  `TRANSFER.md` group 3 (the record of the last test destroyed before the next). List (d).
- Opened: parallact l.330, 333, 2902-2906, tables 20 and 21. The P48 entries: account only.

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

### S3b-18. Submitting writes the first checkpoint and then sends only an id; the worker rebuilds the work from the record
- From: `ACC-AR2` AR2-1 (X-095 `engine/daemon/worker.py` 24 to 88; `engine/runners.py` 63 to 98), AR2-2
  (`engine/runners.py` 176 to 215; `engine/processes/process.py` 284 to 308).
- In the field: to submit, the runner makes the process (which stores its record), saves a checkpoint, closes the
  instance in memory and sends `continue_process(pid, nowait=False, no_reply=True)`; the worker that receives the
  task rebuilds the process from the checkpoint. Law: none in numbers; an order of acts. The first checkpoint is the
  only one whose failure is fatal, since "The daemon loads a submitted process from that checkpoint". Conditions:
  what cannot be sent is refused before its record is stored, "so a rejected submit must fail beforehand"; a runner
  that submits through the broker has to have a persister (`assert not (broker_submit and persister is None)`). A
  worker is one runner on one event loop; on a stop signal it cancels every task on the loop. Sizes: one worker by
  default; a recursion limit of 3,000 set in each worker [all account].
- In the kit: a work order is an id; everything a worker needs is in the record before the order is sent. A rule the
  kit could follow: store the place's row, write its first state, and only then put its id on the queue; an order
  that will be refused is refused before anything is stored.
- Law carried: record, then first checkpoint (fatal if it fails), then the id. What becomes what: the process node,
  the ledger's row of a place; the checkpoint, the place's stored state. No counterpart at one border: a model cannot
  load by id, so between the worker process and the model the text itself travels; "only the id" holds between the
  dispatcher and the worker process [mine].
- Condition carried: met by v2's D92 (the worker holds nothing). Not known: nothing here.
- Size carried: none.
- Group: 8.
- Competes with, depends on: S2-7 (the central channel carries references, not values); S5b-10 (the record is written
  first); S3a-19. S3b-19 and S3b-20 depend on it.
- Opened: account only.

### S3b-20. Continuing a task is made safe to repeat: the record is read first
- From: `ACC-AR2` AR2-4 (X-095 `engine/processes/launcher.py` 23 to 142), AR2-21 (`engine/processes/control.py` 67 to
  104).
- In the field: before a worker rebuilds a process it loads its record. (a) If the record is already terminal the
  process is not run; the result is rebuilt from the record and returned ("not continuing process ... which is
  already terminated") [opened]; the case arises when the work was "already completed by another worker that however
  failed to send the acknowledgment" [account]. (b) If the record is gone, the task is acknowledged and not rejected,
  since rejecting "would cause the task to be resent and start to ping-pong between RabbitMQ and the daemon workers"
  [opened]. (c) If this worker already holds the process, the second task is acknowledged and dropped, on the
  assumption that "the process is still being run by this worker"; "this will only occur when the tasks is resent to
  the *same* daemon worker. If another worker were to receive it, no exception would be raised as the check is client
  and not server based" [opened]. (d) If the rebuild fails the record is marked excepted and sealed by hand, so that
  it is not left in its first state for ever [account]. A lost task can be made again by hand, which "can lead to
  multiple instances of the task being executed and should thus be used with caution", "only as a last resort"
  [account]. Sizes: none.
- In the kit: every start of a place first reads the ledger. A rule the kit could follow: a place already landed is
  not run and its result is returned from the record; an order for a place the ledger does not know is dropped and
  not sent back; a second order for a place this dispatcher already holds is dropped.
- Law carried: delivery at least once, plus a start that reads the terminal state first, gives at most one effect for
  work that finished. The hole stays: two live holders on two workers are not seen.
- Condition carried: met with one dispatcher on one machine, where the hole has no counterpart. With two dispatchers
  on one job (two sessions) the field's hole is the kit's. Not known: nothing here.
- Size carried: none.
- Group: 8. Also 10, and the record's group 2, point 5 ("once and only once").
- Competes with, depends on: the record's group 2, point 5 (a set of places closed during a round gives once-only
  with no lock) and its section 5, row 3; S2-16 (attempts compared by a checksum). Depends on S3b-21 (the terminal
  state has to be in the record before anyone is told).
- Opened: `engine/processes/launcher.py` 60 to 125.

### S3b-21. A checkpoint on every entry into a state, announced only after it is written; a store whose write order can leave garbage and never a dangling reference
- From: `ACC-AR2` AR2-7 (X-095 `engine/processes/process.py` 284 to 308, 554 to 659;
  `engine/processes/workchains/workchain.py` 91 to 124, 310 to 323), AR2-8 (`engine/persistence.py` 32 to 174).
- In the field: on entering a state the engine attaches outputs and sets the state on the record, then saves the
  checkpoint, then the time stamp, and only then broadcasts the change, because "parent processes may start running
  again before the state change is completed. It is possible that they will read the old process state and outputs
  that they check may not yet have been attached" [opened]. No checkpoint is written in a terminal state; there it is
  deleted and the record sealed [opened]. A failed checkpoint after the first is only logged: "you will not be able
  to restart in case of a crash until the next successful checkpoint" [account]. The store: the payload's reference
  on the record is a prefix plus its digest; "The bytes go in first, so the attribute never refers to a file that was
  not written"; the old file is discarded "Only now, since until the attribute refers to the new file the old one is
  what revives it"; deletion runs the other way, "Attribute first, matching the write: a kill leaves an unreferenced
  file, never a dangling reference"; an unchanged reference is still read back, since "mere existence cannot prove
  readability or digest integrity" [opened]. Conditions: differently from the 2020 paper as S5b's account has it (a
  text form stored on the record itself), this snapshot stores a binary payload as a file and the record holds only
  the reference; loading a checkpoint can run code, "Only load from trusted profiles" [account]. Sizes: a digest of
  64 hex characters.
- In the kit: the ledger's writes. Two rules the kit could follow: the record is written before the event that tells
  of it; a stored state is written content first, pointer second, old content last, and deleted pointer first.
- Law carried: write = (content, pointer, discard old); delete = (pointer, content); tell = after write. A crash
  between any two acts leaves at worst a file nothing points to. What becomes what: the parent that "may start
  running again", the dispatcher or a waiting step that reads a place's row on the event.
- Condition carried: met in full; all of it is a program's work and none of it hangs on the platform. What is
  checkpointed in the field is the whole state of a step function (a context of named values): the record's group 8
  asks that the kit's record be sufficient in the same sense, and this entry says nothing on whether it can be.
- Size carried: none.
- Group: 8.
- Competes with, depends on: S2-33, S3a-19, S5b-16 (state saved at every step boundary); S5b-12. S3b-20, S3b-22 and
  S3b-26 depend on it.
- Opened: `engine/processes/process.py` 554 to 600; `engine/persistence.py` 60 to 100, 157 to 168.

### S3b-22. A job as stages, each a state entry, each first reading the stored stage and skipping what is done
- From: `ACC-AR2` AR2-10 (X-095 `engine/processes/calcjobs/tasks.py` 57 to 413, 496 to 772;
  `engine/processes/calcjobs/calcjob.py` 620 to 653).
- In the field: a remote job is one waiting state entered again and again, with one command per stage: "UPLOAD ->
  SUBMIT -> UPDATE -> STASH -> RETRIEVE". Each stage is a state entry, so a checkpoint follows each (S3b-21). "The
  advantage of this design, is that the sequence is interruptable, meaning, the process can potentially come back
  and start from where it left off." Each stage's task first reads the job's stored state and skips work already
  done: the submit returns the stored job id if the job is already with the scheduler; the update returns done if
  retrieval has begun; the retrieval re-attaches an output that exists. Conditions: an error code from the
  submission itself ends the job at once, as "a non-transient problem"; a kill during the job retrieves what exists.
  Sizes: five stages [all account].
- In the kit: a place's life in stages (prepared, written, checked, landed), each a row state. A rule the kit could
  follow: each stage begins by reading the ledger and returns the stored result where its work is already there.
- Law carried: stage k runs only if the stored stage is below k; else it returns what is stored. What becomes what:
  the remote operation saved on resume, the request saved on resume (a written stage costs tokens, so skipping it
  saves them).
- Condition carried: met: the record's group 8, point 3 asks that no hand-over fall inside a unit; here hand-overs
  fall only at stage borders, where the state is stored. Not known: nothing here.
- Size carried: none.
- Group: 8 (point 3).
- Competes with, depends on: S5b-16; S2-33; S3b-20. Depends on S3b-21.
- Opened: account only.

### S3b-32. Rounds whose only state is a file that grows by one batch; the prompt is rebuilt whole from the results and no earlier reply is carried
- From: `ACC-AR3` AR3-9 (X-097 `tools.py` 628 to 697, 922 to 926; `research_assistant.py` 133 to 168), AR3-10
  (`tools.py` 683 to 808; `research_assistant.py` 34 to 45), AR3-6 (X-100 `optimization/Suzuki/prior_information.csv`,
  message 0).
- In the field: each round the agent proposes a batch from a fixed pool; each item's result is read from a stored
  table. Between rounds the only state is one file per round that holds every item tested so far: the next round
  loads it (`np.load(log_dir + '/sampled_genes_'+str(curr_step)+'.npy')`), looks the results up and counts the
  successes; the round ends by saving the file of the next round as the old content plus the batch [opened]. Each
  round's prompt is built anew: `prompt = 'Step {}\n '.format(curr_step)`, the fixed opening, then "All tested
  genes and their measured log fold change are", then the successes with their count, then the round's instruction
  [opened]. The model's earlier replies (its reflection, its plan, its choices) are not put back; the code that
  would have appended them "sits inside a string literal and does not run" [account]. In the other system one
  variant of the recorded runs puts earlier results into the first message as a table [account]. Sizes: 6 rounds and
  32 items a round by default, 5 and 128 in the documented runs, from a pool of 18,939; the plan section "at most 5
  sentences"; the table of the other system 10 rows, in 228 runs against 235 without [account].
- In the kit: a round's request is built by a program from the ledger, with nothing of the earlier worker's words in
  it; the state between rounds is a file that only grows. A rule the kit could follow: results cross a round, replies
  do not.
- Law carried: file(r + 1) = file(r) + batch(r). [mine] The window of round r is the fixed opening plus the results
  of the rounds before it, so input over R rounds is R x w0 + b x R(R - 1) / 2 with b the tokens of one round's
  results: the form of S3b-29's law, with b in place of a, where a also holds every prompt and reply.
- Condition carried: met: v2's "the worker holds nothing" (D92). The field does it where a result is a number in a
  table; whether what a coding job has to pass on can be put as results alone is the question of the record's group
  8 (a sufficient record), and this entry does not answer it. What the field gives up is plain: the earlier
  reasoning.
- Size carried: [mine] at 128 items a round the table holds 640 rows before the last of 5 rounds, under the 1,500 of
  S3b-33.
- Group: 8. Also 4 (rounds) and 3 (point 3: the writer's history is not shown).
- Competes with, depends on: S3b-29; S3b-38 (a summary as the hand-off); S3a-11 (what a successor is given); S5b-18
  (the worker as a function).
- Opened: X-097 `tools.py` 689 to 707, 762 to 774, 922 to 926.

### S3b-38. What passes from one run to the next: a summary with fixed sections, saved once at the end; several runs merged by one more call; the result taken from the record by a second call
- From: `ACC-AR4` AR4-4 (X-098 `src/virtual_lab/prompts.py` 27, 54 to 84, 138 to 156; `utils.py` 299 to 320), AR4-5
  (`prompts.py` 29, 34 to 51), AR4-10 (`utils.py` 323 to 340; `run_meeting.py` 259 to 270); `ACC-AR3` AR3-31 (X-096
  `biomni/agent/a1.py` 1942 to 1960).
- In the field: a meeting's output is its last message. The lead's closing prompt fixes its sections: the agenda
  restated; the members' input ("This is to ensure that key details are preserved for future meetings"); one
  recommendation, which "can conflict with the input of some team members as long as it is well justified"; an
  answer and a justification per question; next steps. A later meeting receives earlier ones only as such summaries,
  each wrapped in begin and end marks and placed before the agenda; "A new `run_meeting` starts with an empty
  `messages` list". The transcript is saved once, after the last turn: "A meeting that fails part-way saves
  nothing". A merge prompt asks for "a single answer that merges the best components of each individual answer" out
  of the summaries of "multiple separate meetings about the same agenda", with each component traced to its source;
  how many such meetings are run, and how, is in a notebook the account's reader did not finish. In another system
  the result in its required form is not parsed from the reply: one more call reads the whole log and answers in a
  given structure. Sizes: none; no limit on a summary's length or on the number passed in [all account].
- In the kit: what crosses from one worker or round to the next. The entries give three forms: a summary in fixed
  sections written by the last speaker; a merge of parallel runs by one unchecked model call; an extraction by a
  further call over the whole record.
- Law carried: none in numbers. The forms, with the agenda and the rules repeated in the closing prompt.
- Condition carried: the record's group 8 asks for a sufficient record made of facts from programs (its point 6:
  statements a model derives from several workers' outputs were right 57.9 % of the time, lines 842 to 844). Here
  the record is a model's summary, and the merge is a model's statement over several summaries: the weakest kind by
  that point. Saving only at the end loses the whole run at a crash; S3b-21 is the opposite arrangement.
- Size carried: none. [mine] The extraction by a second call re-reads the whole log once more (S3b-29).
- Group: 8. Also 4 (variants in parallel, then merged).
- Competes with, depends on: S3b-32 (results only); S3b-21; S3a-11; S3a-12 (joining after the fact: concatenate,
  merge, a model that reconciles); S3a-23; the record's group 4, point 6 (losers kept as spares, where the merge
  blends them).
- Opened: account only.

### S3b-44. Results stay in the environment under short keys and the model passes keys; every return carries a status line a program computed
- From: `ACC-AR5` AR5-26 (X-102 `src/aviary/tools/argref.py` 14 to 289), AR5-6 (X-101 `src/paperqa/agents/tools.py`
  27 to 92; `agents/env.py` 247 to 290, 309 to 312), AR5-7 (`agents/tools.py` 109 to 210).
- In the field: a tool's arguments can be "a string key into a refs dict instead of the full object. This can
  prevent LLM-powered tool selections from getting confused by full objects". A result is stored in the state under
  a new short identifier and the model receives only "<key> (<type>): <value>"; a list is stored as one key per
  item; a key that is not in the store is reported back. One state is shared by all tools, and every tool's return
  ends with a computed line: "Status: Paper Count={total} | Relevant Papers={relevant} | Current Evidence={evidence}
  | Current Cost=${cost:.4f}". A repeated search is continued by the environment: per query it keeps how far it has
  paged (`self.previous_searches[search_key] += self.settings.agent.search_count`), and the model is told to repeat
  "a maximum of twice". Law: relevant evidence = contexts with a score above zero. Sizes: an identifier of 8 hex
  characters; a page of 8 [all account].
- In the kit: a worker handles the ids of places, proposals and findings, not their content; the harness keeps the
  content and the cursor; each reply to a worker ends with a status a program computed from the ledger. A rule the
  kit could follow: nothing a program can hold or compute is asked of the worker's window.
- Law carried: [mine, by R1] an object costs the window its key and a short form, not its length, at every later
  request. Status = a function of the state, computed at each return. cursor(query) = cursor(query) + page.
- Condition carried: met by v2's state on the work. Not known: nothing here.
- Size carried: 8 characters a key.
- Group: 8. Also 9 (what a worker is given to see).
- Competes with, depends on: S2-38 (large results passed as a handle); S2-7; S5b-38 (results kept outside the
  window); S3b-18.
- Opened: account only.

### S3b-55. Preconditions checked by a program before any start
- From: `ACC-AR1` AR1-17 (X-094 `S/tools/QualityEncoding.java` 18 to 52; `S/utils/SAMRecordIterator.java` 47 to 98);
  `ACC-AR4` AR4-11 (X-098 `src/virtual_lab/run_meeting.py` 70 to 86); `ACC-AR5` AR5-30 (X-102
  `packages/labbench/src/aviary/envs/labbench/env.py` 81 to 128).
- In the field: (a) Before any call a meeting's shape is checked (a lead, at least one member, no duplicates, the
  lead not a member) and anything else raises; "these are the only checks the meeting engine makes. Outputs are not
  checked". (b) A task that names its sources is checked against the index's list of files before the run, and a
  task whose sources are missing raises with the question named; an empty list only warns. (c) Each piece's task
  guesses the encoding of its input from its first record (a value above 60 means the old encoding and every record
  is shifted by 31) and stops hard on a value that falls below zero; the guess rests on one record per piece, and
  an exception raised later in the piece "is logged and ends the iteration". In the blocks above: required files
  are checked before the job and the run stops with the list of those missing (S3b-11); a job refuses to start on
  an existing output (S3b-12); what cannot be submitted is refused before its record is stored (S3b-18). Sizes: 60
  and 31 [all account].
- In the kit: the record's group 8, point 4: every start is a start-up, and a program checks every precondition
  before it. The entries add cases and one weak form.
- Law carried: every input of a unit is checked before its first request, so a failed precondition costs no tokens.
  The weak form: a property guessed from the first item, with a hard stop only on an impossible value; what it
  cannot see is a wrong guess that never produces an impossible value.
- Condition carried: met: the preconditions of a place (its text exists at the version read, its checks exist, its
  prefix is live) are facts a program holds.
- Size carried: none.
- Group: 8 (point 4). Also new: enforcement outside the model.
- Competes with, depends on: S2-13 (errors raised at the earliest stage a program can see them); S3b-50; S3b-20.
- Opened: account only.

### S4a-11. Where a value lives decides how long it lasts
- From: `ACC-P43`: P43-37 (`E\plugins_mods_interface.md`:1249-1266), P43-38 (:1268-1370), P43-10
  (`E\plugins_mods_create.md`:34-51, 218-262), P43-12 (:53-58). `ACC-P42`: P42-46 (`E\plugins_components.md`:606-639),
  P42-70 (`E\plugins_manifest-reference.md`:551-608), P42-18 (`E\hooks-guide.md`:367-422), P42-31 (:948-963).
  `ACC-O7a`: O7a-30 (H:1395-1445), O7a-66 (H:3189-3222), O7a-11 (H:610-679), O7a-T6 (H:3757-3800).
- In the field: "Where a mod keeps a value decides how long the value lasts": a module variable, until "The module
  reloads"; `$.state`, until "The session ends, or the user runs `/clear`, `/resume`, or `/branch`"; `$.store`, until
  the mod deletes it "or no session reads or writes the store for `cleanupPeriodDays`", a JSON file per plugin under
  `~/.claude/plugins/store/`, and in a hosted cloud session on that session's own machine (interface:1253-1266)
  [opened]. A reload reruns `register` and resets module variables (P43-10). After `/clear`, `/resume`, `/branch`
  every `$.state` value is at its default and `session.start` does not fire again; unless the stored value is copied
  back, "a callback that saves the `$.state` value writes the default over what you stored" (P43-38). A plugin's
  install folder changes with each version ("Don't write state there"); its data folder "survives updates" (P42-46,
  P42-70, O7a-11). `CLAUDE_ENV_FILE` keeps exported variables "for the shell commands Claude runs later", until the
  next change of directory clears them; PowerShell commands get them only when every line is a plain assignment
  (O7a-30, O7a-66, P42-18). A mod a model wrote is deleted with its session's folder after `cleanupPeriodDays`
  (P43-12) [account]. What runs at a session's end has 1.5 seconds for all hooks together unless raised, to at most
  60 (H:3789-3791) [opened].
- In the kit: group 8 (D92: "The state of the work is kept with the work"). Each store of the platform, with what
  ends it, so that the place of the record can be read off.
- Law carried: a value outlasts exactly the events its store outlasts: a reload ends module variables; a clear, a
  resume or a branch ends session state; idleness of `cleanupPeriodDays` and a change of machine end the store;
  a file in the work folder is ended by none of these [the last mine]. A record a later worker needs cannot sit
  in a store that ends before the job does. What is written only at a session's end has 1.5 seconds.
- Condition carried: the store is per machine and shared by all local sessions (S4a-12).
- Size carried: 1.5 seconds, up to 60; the store 4 MiB in all; `cleanupPeriodDays` 30 days by default (H:2215
  [opened]).
- Group: 8.
- Competes with, depends on: S4a-12; S4a-13 (the window itself as the place of state).
- Opened: `E\plugins_mods_interface.md`:1249-1266; H:3757-3800.

### S4a-13. Compaction: the platform's own summary of a worker's window, and what a program can do around it
- From: `ACC-P42`: P42-16 (`E\hooks-guide.md`:313-337). `ACC-O7a`: O7a-26 (H:1167-1206), O7a-32 (H:1486-1521), O7a-58
  (H:2737-2777), O7a-T2 (H:3485-3519), O7a-T3 (H:3521-3547).
- In the field: "When Claude's context window fills up, compaction summarizes the conversation to free space. This
  can lose important details"; a `SessionStart` hook with matcher `compact` puts chosen text back "after every
  compaction" (P42-16) [account]. Before it, a hook can block: a compaction started ahead of the limit is skipped
  "and the conversation continues uncompacted"; one started "to recover from a context-limit error" fails the
  request. A hook's stdout becomes "instructions for the compaction summary", up to 10,000 characters (H:3496-3519).
  After it, a hook receives `compact_summary` (H:3534) [opened]. Instruction files load again with the reason
  `compact` (O7a-32); a subagent's start text is injected again once auto-compaction has dropped it (O7a-58); "a
  later compaction replaced the cached conversation" (H:1330) [opened].
- In the kit: group 8, point 1 (a record that is too coarse loses "the slow things") and group 7, point 3 (a pass
  that ends before the window is full).
- Law carried: a compaction is a hand-over from a worker to itself through a summary a model wrote, and it gives up
  the cached conversation (the next request writes the new one at w) [mine]. What a program holds outside the
  window comes back exactly, up to 10,000 characters a string; what was only in the window comes back as
  summarised. The summary is given to a program afterwards, so what a compaction dropped can be compared with what
  later work needed: the record's test for coarseness (group 8, point 2) has its input here [mine].
- Condition carried: a worker that ends before its auto-compact window never meets this (a choice: `maxTurns`,
  `autoCompactWindow`, the end of a pass).
- Size carried: 10,000 characters for the steering text and for each re-injected string.
- Group: 8.
- Competes with, depends on: group 7, point 3, and the lot-sizing point of the record (a worker ended early) against
  a worker that runs on through compactions: list (d), 11.
- Opened: H:3485-3547, 1324-1331.

### S4b-14. The window summarised when it fills: what the summary loses, what it costs, when it stops
- From: `ACC-O7c`: O7c-9 (`how-claude-code-works.md` lines 115 to 138), O7c-28 (`claude-projects.md` lines 234 to
  241), O7c-82 (`sub-agents.md` lines 1207 to 1247).
- In the field: near the window's limit Claude Code "compacts the conversation into a summary. The summary keeps
  your requests and key code snippets, but detailed instructions from early in the conversation may be lost"; the
  remedy given: "Put persistent rules in CLAUDE.md" (O7c-9). **The stop:** "If a single file or tool output is so
  large that context refills immediately after each summary, Claude Code stops auto-compacting after a few
  attempts and shows an error instead of looping" (O7c-9). In a subagent the window that triggers it is the lowest
  of its own setting (at least 100,000 tokens), the model's window and the environment's value (O7c-82). In a
  project "Threads compact automatically, and the conversation works from recent messages, recent threads, and
  project memory rather than its full history" (O7c-28). All [account]. **Its cost:** "To produce the summary,
  Claude Code sends a separate request. The request repeats your conversation's system prompt, tools, and the
  history being summarized ... While the cache is warm, that request reads your prefix from the cache"; after a
  break longer than the cache's life it "reprocesses that history as uncached input"; afterwards "the next request
  has a new, shorter history that doesn't share a prefix with the old one" (`prompt-caching.md` lines 179 to 186)
  [opened]; "`/clear` costs nothing" (`costs.md` line 396) [opened].
- In the kit: group 8's law of the record ("a record that is too coarse errs in one direction. The slow things
  are lost"). The platform names the same direction for its own summary: what was said early and holds throughout
  is what goes. And group 9 (b)'s admission and thrashing (Denning): the stop after a few attempts.
- Law carried: compaction at a window W costs r x W when warm, about W fresh when cold, plus the summary's output,
  then a write of the shorter history. Ending the worker and starting another from the record costs the new start
  S. Compaction is the dearer wherever r x W + the summary's output is more than S [mine]. What is lost is not
  random: the early, standing instructions.
- Condition carried: a worker of one request never compacts. A chain kept in one hand does.
- Size carried: the floor of a settable window, 100,000 tokens; one logged event at 167,189 tokens (O7c-82). "a
  few attempts": no number.
- Group: 8.
- Competes with, depends on: group 7, point 3 (a pass ends at its best point, before the window fills): list (d),
  6.
- Opened: `prompt-caching.md` lines 177 to 192; `costs.md` line 396.

### S4b-18. The record on disk: transcripts, the same id on resuming, a copy, a memory per kind of worker
- From: `ACC-O7c`: O7c-6 (`how-claude-code-works.md` lines 93 to 97), O7c-8 (lines 107 to 113), O7c-66
  (`sub-agents.md` lines 668 to 711), O7c-80 (lines 1151 to 1187), O7c-81 (lines 1189 to 1205). `ACC-O7d`: O7d-56
  (`headless.md` lines 400 to 422).
- In the field: "Each message, tool use, and result is written to a plaintext JSONL file"; "Sessions are
  independent. Each new session starts with a fresh context window, without the conversation history from previous
  sessions" (O7c-6). Resuming "reopens it under the same session ID and appends new messages"; a fork "copies the
  history into a new session ID, leaving the original unchanged" (O7c-8). Subagents' transcripts are separate
  files, "unaffected" when the main conversation compacts, kept "30 days by default" (O7c-81). A session is found
  "by its ID in any project on this machine" (O7d-56). A subagent's `memory` directory "survives across
  conversations"; the first 200 lines or 25 KB of its index load at its start "with instructions to curate
  `MEMORY.md` if it exceeds that limit" (O7c-66). All [account]. "Each subagent invocation creates a new instance
  rather than continuing an earlier one"; "Resumed subagents retain their full conversation history, including all
  previous tool calls, results, and reasoning"; "Resuming starts a new run of the agent under the same ID"
  (`sub-agents.md` lines 1153 to 1181) [opened].
- In the kit: group 8, state outside the worker. The platform keeps two records: the whole transcript (complete,
  large, readable by a program) and a curated memory (small, written by the model).
- Law carried: a worker revived from its transcript pays its whole history again (S4b-19); a worker started from a
  record pays the record. The transcript holds everything that happened and is a history, not a state.
- Condition carried: group 8's requirement (what a successor does depends on the recorded state only, not on how
  it was reached) is met by neither record as the platform gives them: the transcript is the path, and the memory
  is what a model chose to keep.
- Size carried: 30 days; 200 lines or 25 KB.
- Group: 8.
- Competes with, depends on: group 4, point 9 (what is remembered grows less the more of its kind is held): the
  platform's rule is a cut at a fixed size with "curate".
- Opened: `sub-agents.md` lines 1151 to 1187.

### S4b-19. A worker's process may stop at any time: what returns by itself, and what is done again
- From: `ACC-O7b`: O7b-15 (`scheduled-tasks.md` lines 18, 245 to 246), O7b-21 (`agent-view.md` lines 158 to 162),
  O7b-45 (lines 749 to 757), O7b-49 (lines 839 to 871), O7b-52 (lines 926 to 937), O7b-54 (lines 948 to 973).
  `ACC-O7c`: O7c-43 (`claude-projects.md` lines 544 to 551), O7c-74 (`sub-agents.md` lines 1003 to 1018).
- In the field: "Each session is its own Claude Code process under the supervisor"; a session finished or waiting
  and "unattached for about an hour: the supervisor stops the process to free resources ... The conversation stays
  on disk, and the next time you attach or reply, the session resumes where it left off"; after an unexpected exit
  "the supervisor can restart the process"; "When a session's process stops or restarts, the background shell
  commands and background subagents Claude started in it carry over to its next process ... Running monitors and
  shell commands a subagent started stop with the process" (`agent-view.md` lines 849 to 857) [opened]. Through
  sleep, processes "resume on wake and the supervisor reconnects to them"; a shutdown stops them (O7b-21). After a
  shutdown a session whose last progress was within 48 hours shows as failed and restarts from its saved
  conversation on a reply; an older one shows as stopped and asks first (O7b-52). Model, effort, mode and name
  persist across a restart; pasted content in a stash does not (O7b-45). "Claude Code never restarts a row running
  a shell command ... because that would run the command again" (O7b-54). Under low memory the supervisor "stops
  idle sessions to free resources on its own, and stops idle pinned sessions too if stopping the others freed
  nothing"; its low-memory note "is a hypothesis, not a confirmed cause" (O7b-54). Scheduled tasks come back on a
  resume unless expired, and do not fire for what they missed (O7b-15). In the cloud: "If the sandbox can't be
  resumed, the thread continues from a fresh clone, so uncommitted changes can be lost. On long tasks, ask Claude
  to commit and push work in progress" (O7c-43). On an API error a foreground subagent that had produced text
  returns "that partial output with a note"; with a fallback chain it "keeps working" on "the first model in the
  chain that accepts the request" (O7c-74). All [account] but the first. **The price of coming back:** "The idle
  thread re-reads its whole conversation when a follow-up reaches it, so a fresh thread can use less"
  (`claude-projects.md` line 519) [opened].
- In the kit: group 8, point 5 ("any worker may be lost at any time and the work goes on": C5, C6) and group 2's
  worker that stays (A1).
- Law carried: what a loss costs, by where the state was. A conversation: nothing of the record, and one full
  window W on revival, written again if idle past T_L. A command with no record of having started: it runs twice
  or not at all (the platform's rule is never to run it again). Uncommitted files in a sandbox: lost. A workflow's
  running agents: started over (S4b-20). A kept worker against a fresh one: reviving costs the old W, starting
  costs S; "a fresh thread can use less" wherever the old W is more than S [mine].
- Condition carried: C6's checkpoint inside the unit is, here, a commit and a push. For a worker of one request
  the unit is the request: a lost request is made again at the cost of one request.
- Size carried: about an hour idle before a process is stopped; about a minute without a supervisor (macOS and
  Linux); 48 hours.
- Group: 8.
- Competes with, depends on: group 2 (workers kept ready) against the supervisor's stop of idle processes: list
  (d), 7.
- Opened: `agent-view.md` lines 839 to 859; `claude-projects.md` lines 515 to 521.

### S4b-20. A hand-over in the middle of work: what carries, what restarts, what is lost
- From: `ACC-O7b`: O7b-26 (`agent-view.md` lines 262 to 303), O7b-32 (lines 441 to 484), O7b-34 (lines 486 to
  506), O7b-35 (lines 508 to 512), O7b-51 (lines 894 to 924).
- In the field: when a session is moved to the background, "each kind of in-flight background work either carries
  over to the background session, continues only when Claude relaunches it there, or stops". Carries: background
  shell commands, backgrounded subagents, `/loop` tasks; "A subagent moves together with everything it started, so
  it carries over only when all of that work can move too". Relaunch: a dynamic workflow, and "any of its
  subagents that were still running when you backgrounded the session start over and spend their tokens again".
  Stops: "work that can't move to the background session, such as a running monitor"; "A backgrounded subagent
  that owns a monitor stops along with the monitor" (`agent-view.md` lines 488 to 512) [opened]. A shell command
  running in the foreground is stopped at the move, and "Claude has no record that the command started, so Claude
  may run the command again"; the move waits for a running tool for about ten seconds and then goes, with listed
  exceptions (O7b-26). A dialog says first what would stop and how many would start over (O7b-51). A running
  response continues in the moved session (O7b-32). The last three [account].
- In the kit: K7 (a hand-over's risk is two pictures of one state; "plan maintenance work to be completed within
  one shift") and group 8, point 3 ("the unit is sized so that no hand-over falls inside it").
- Law carried: what is lost at a hand-over is the work whose state is held only in the process that hands over.
  The platform's three classes are a table of where state lives: in a separate process with its own record
  (carries); in a script that can be entered again (relaunch, with rework); in the handing process alone (stops).
- Condition carried: a unit of one request holds no state across a hand-over. A unit that is a workflow of many
  agents does: its rework on relaunch is every running agent's tokens so far.
- Size carried: about ten seconds of waiting; rework = the sum of the running agents' tokens.
- Group: 8.
- Competes with, depends on: S4b-19.
- Opened: `agent-view.md` lines 486 to 512.

### S4b-36. What fails without a sign
- From: `ACC-O7c`: O7c-54, O7c-55 (`sub-agents.md` lines 329 to 345), O7c-60. `ACC-O7d`: O7d-1 (`api.md` line
  39), O7d-4, O7d-41 (`headless.md` lines 94 to 98), O7d-42 (lines 100 to 105), O7d-44 (lines 118 to 120), O7d-50
  (lines 268 to 275), O7d-51 (lines 277 to 299).
- In the field: places where the platform goes on and the outcome reads as success. A field it does not know in a
  worker's definition is ignored "without reporting an error" (O7c-54); a definition file without a name is taken
  for documentation and skipped (O7c-55); tools removed from a background subagent: "The removal reports no error
  unless it leaves the `tools` list resolving to nothing" (O7c-60); a hook at session start that throws: the rest
  of it does not run (O7d-1); a backgrounded MCP call's "result is lost" (O7d-42); a server entry that fails
  validation is skipped and "The run continues and exits cleanly, so check these fields" (O7d-51); with the working
  directory deleted "the session keeps running" (O7d-44). All [account]. A start too short for the cache is not
  cached "and it returns no error"; a gateway can remove the cache field "and still return success" (`api.md`
  lines 173 to 175) [opened]. "a `claude -p` run can exit with code 0 before the command finishes" (`headless.md`
  line 96) [opened]. The remedy each page gives is a field to read: the first event's lists of load errors and of
  capabilities (O7d-50, O7d-51), the cache counters (O7d-4), the debug log.
- In the kit: group 8, point 4 (every precondition checked by a program before a start: "What many small workers
  multiply is the incident share per start") and K6.
- Law carried: for each precondition of a worker a named field says whether it held; the exit status and "it
  answered" do not.
- Condition carried: the fields exist for the cases listed. For a bare completion the only ones are `isAnswered`,
  `reason` and the usage counters (S4b-2).
- Size carried: ten cases; no rates.
- Group: 8.
- Competes with, depends on: S4b-32 (a guard skipped on failure is one more of these).
- Opened: `api.md` lines 165 to 176; `headless.md` lines 94 to 98.

### S4b-37. What a worker gives back: a summary, a schema, a stream
- From: `ACC-O7b`: O7b-39. `ACC-O7c`: O7c-13, O7c-76 (`sub-agents.md` lines 1033 to 1065). `ACC-O7d`: O7d-35,
  O7d-46 (`headless.md` lines 160 to 201), O7d-47 (lines 203 to 222), O7d-48 (lines 224 to 249).
- In the field: a subagent's "tool calls stay out of your context, and Claude gets back a summary" (O7c-13);
  "Running many subagents that each return detailed results can consume significant context" (O7c-76); a session
  ends "with a report saying what it did and where the work is" (O7b-39). A headless run can return output against
  a JSON Schema; "If a run ends without valid structured output ... the response has no `structured_output`
  field" (O7d-46). In a stream "a message such as a task notification can follow a result and start another turn"
  (O7d-47); each subagent message carries the id of the call that started it, "so you can rebuild the full nesting
  tree by following those IDs" (O7d-48). [account]
- In the kit: what crosses from a worker to the record (group 8) and what the centre's window pays for it.
- Law carried: a return of size s to a parent that makes n more requests costs s x (1 + r x n); N workers
  returning s each add N x s to that window [mine]. A schema makes the return checkable by a program; a summary
  does not.
- Condition carried: the summary is written by the worker about its own work: a self-report (S4b-32).
- Size carried: none in the pages.
- Group: 8.
- Competes with, depends on: list (d), 15. S4b-28.
- Opened: account only.

### S5a-15. Rules of order that tools rely on and nobody writes down
- From: C4: A5-006, A5-015, A5-024; C4 added: A6-030, A6-046 (nothaft-sigmod-2015 lines 71 to 80, 153 to 161, 341
  to 348, 381 to 395; adam-2013 lines 840 to 844; nothaft-thesis-2017 lines 1064 to 1118, 2250 to 2290, 3406 to
  3462).
- In the field: "there is a common tendency to engage in 'stack smashing' ... processing pipelines impose
  invariants on the layout of data on disk to improve performance, such as requiring data to be stored in a
  coordinate-sorted order. These invariants are rarely made explicit, which can lead to functional errors when
  composing multiple tools into a pipeline and necessitate slow sorting stages" (nothaft-sigmod-2015 lines 71 to
  80) [opened]. Found by rebuilding without the rule and comparing: "only 5000 of the 180B bases (< 0.0001%) ...
  differ ... this is an error in the GATK caused by a sort order invariant. Specifically, paired-end reads are
  mishandled if the two reads in the pair overlap" (lines 388 to 395) [opened]. (Session S5b's hand-back says it
  did not find the words "caused by a sort order invariant" at the place it opened in `text.txt`; in
  `squeezed.txt` they stand at lines 392 to 393.) The order of stages is itself such a rule: "reversing the order of
  realignment and base quality score recalibration ... will change the inferred quality score distribution" (lines
  158 to 161) [opened]. In 2013 two of the four rebuilt stages were not yet validated for correctness (A5-024);
  planned, not built: sorted and unsorted data as separate types, so that a fast path is offered only where the
  order is known (A6-046) [account].
- In the kit: a convention the code relies on that no file states (an order of calls, a set-up that must come
  first, a naming) is carried today by the long session's window; the cut into places removes that carrier. As a
  rule: such a rule is written into the shared text before the cut, or has a check; and a fault of this kind is
  found only by a second making of the same place by another route, compared with the first.
- Law carried: none in numbers. The direction is the record's group 8 law: what holds across many places is what a
  coarse record loses.
- Condition carried: the rules cannot be listed by a program from the code: the problem's. Types that carry "this
  is ordered" have a counterpart only where the code's own types state it.
- Size carried: the field's: 5,000 in 180 billion, about 3 in 100 million [mine]: silent in every run, in a tool in
  wide use. It says what share such a fault can have and still be real.
- Group: 8; also 3.
- Competes with, depends on: S5a-36 (agreement between unlike makers); the record's group 3, point 3.
- Opened: nothaft-sigmod-2015 `squeezed.txt` lines 71 to 80, 153 to 161, 381 to 395. A5-024, A6-030's other cases
  and A6-046 not opened.

---

### S5a-18. Failure is found by kind, each kind with its own clock
- From: C3: A4-060; C6: A5-055; C12: A6-054; C12 added (code): A6-067; C5 added (code): A6-079, A6-080, A6-081,
  A6-084; C3 added (code): A6-089, A6-090, A6-091; C6 added (code): A6-095, A6-098, A6-100 (fireworks-2015 lines
  286 to 326; `fw_config.py` lines 52 to 61; toil `leader.py`; VFVS `all.ctrl`, `one-queue.sh`,
  `template1.slurm.sh`; fah `Unit.cpp`; virtualflow-2020 line 23).
- In the field: the system "is built on the premise that jobs will fail for myriad reasons" (lines 293 to 294).
  Three kinds, three detectors: an error the task raises (the job is marked failed with its trace stored, to be
  searched, fixed and rerun with what depends on it); a death without warning, found by "a separate thread to send
  a heartbeat", a job whose heartbeat stops being a "lost run"; and a job lost in a queue, resubmitted when "stuck
  in a queue for longer than a set period (e.g., several weeks)" (lines 299 to 324) [opened]. The clocks, opened by
  search: `PING_TIME_SECS = 3600`, `RUN_EXPIRATION_SECS = PING_TIME_SECS * 4`, `RESERVATION_EXPIRATION_SECS = 60 *
  60 * 24 * 14` (`fw_config.py` lines 52, 53, 57). The same pass finds a result written but the graph not advanced;
  nothing runs the checker by itself (A6-067) [account]. In the engine's code [account; its defaults not opened]:
  the leader waits up to 30 s to see the worker's result in the store, else the job is failed; a job the batch
  system no longer lists is counted once a check and killed and reissued at the third; the check runs only in a
  pass in which nothing else happened; services that alone remain running are a deadlock, raised after 60 s (A6-079
  to A6-081); a loss is found late and a stale read reports a finished job as unfinished (A6-084). In the screening
  platform: no new collection is started with less than `minimum_time_remaining=10` minutes left (`all.ctrl` line
  127); the default `error_response=fail` (line 181) [opened by search]; each item is marked in work, succeeded or
  failed with its reason and its time, and one item's failure does not stop the collection; a job submits its own
  successor while work remains (A6-089 to A6-091) [account]; the stated requirement: "run robustly (e.g., skip
  incorrectly encoded ligands, resist temporary I/O problems, and resume following unexpected termination)"
  (virtualflow-2020 line 23) [opened]. In the volunteer client [account; `isStalled` is at `Unit.cpp` line 561, its
  body not opened]: a unit is stalled when no progress came for ten times its reporting interval, bounded below by
  10 minutes and above by 1 hour, with the machine's sleep taken out; a unit past its deadline is deleted whatever
  its progress, the deadline counted from the time of the request (A6-095, A6-098, A6-100). Machines are "somewhat
  unreliable even when running at factory specifications", and some errors go unnoticed (A5-055) [account].
- In the kit: how a lost, stuck or silent worker is told from a slow one, and when the dispatcher acts (the
  record's groups 8 and 2). As a rule: each kind of failure has its own detector and clock: a returned error (at
  once, the trace kept); silence (a multiple of the expected time); waiting to start (its own long clock); a result
  written without the ledger advanced (a pass that looks for exactly that).
- Law carried: time to detect a silent loss = k times the reporting interval; k is 4 in one system and 10 in the
  other, with a floor and a ceiling. A larger k gives fewer false alarms and more time lost. In the kit a worker of
  one request reports once, at its end: the interval is the request, and the clock is the record's lap, a multiple
  of the measured time of that kind of place (Q13).
- Condition carried: telling stalled from slow needs progress reported during the work. Whether a program can see a
  request's progress before it ends is a fact of the platform not read here.
- Size carried: k = 4 and k = 10 are the field's two sizes for the multiple. For a place of 30 s they would give
  laps of 2 and 5 minutes [mine, for illustration]; the record's group 2 wants the measured spread of times first
  (measurement 12).
- Group: 8; also 2.
- Competes with, depends on: the record's group 2, point 4 (the lap rule); S5a-19.
- Opened: fireworks-2015 lines 286 to 326; `fw_config.py` lines 52 to 61, `all.ctrl` lines 127, 181 by search;
  virtualflow-2020 line 23. The engine's and the client's code entries rest on the account.

### S5a-20. A leader, a job store that outlives every machine, and capacity that can be taken away
- From: C5: A5-028, A5-030, A5-031, A5-032, A5-033, A5-034, A5-035, A5-036, A5-037; C5 added (code): A6-074,
  A6-076, A6-083 (toil-2017 lines 265 to 287, 297 to 302, 323 to 352; toil `leader.py`, `fileJobStore.py`).
- In the field: intermediate files and checkpoints live in a "job store" outside the workers; "the leader delegates
  jobs to workers" (lines 265 to 273). **Law:** "Toil is robust to job failure because workflows can be resumed
  after any combination of leader and worker failures. This robustness enables workflows to use low-cost machines
  that can be terminated by the provider at short notice"; these "lowered the cost of our RNA-seq compute job
  2.5-fold, despite encountering over 2,000 premature terminations" (lines 280 to 285) [opened]. Each job states
  its cores, memory and storage "for scheduling efficiency" (lines 285 to 287) [opened]. Sizes: about 32,000
  cores, 90 hours, 368,000 jobs, 1,325,936 core hours, $1.30 a sample, "an estimated 30-fold reduction in cost"
  against the earlier workflow, 98 % agreement with it (lines 323 to 327) [opened]; twice "all worker nodes were
  terminated and subsequently restarted"; the cost per sample rose at 32,000 cores because "aggressive instance
  provisioning directly affected the spot price" (lines 297 to 302) [opened]. The 30-fold has two causes that the
  letter does not separate, the algorithms and the engine (A5-036); the data were placed in the machines' region
  (A5-035) [account]. In the code [account]: the leader alone decides, learns of an end from the batch system and
  then reads the job again from the store; a job with several predecessors runs when all have finished; the job's
  record is written beside the old one and renamed over it (A6-074, A6-076, A6-083). Cannot: the letter gives no
  account of the leader's own limit; workflows of this kind "are I/O bound" (line 276) [opened].
- In the kit: the record's group 8, point 5: since no worker holds state, capacity that may be withdrawn or delayed
  can be used. Whether the plan has such a class is Q14.
- Law carried: saving = the price ratio of the capacity that can be taken away, less the work lost at each taking.
  There: 2.5, with terminations on about 0.5 % of the jobs (2,000 over 368,000) [mine]. In the kit the work lost at
  a taking is one request when the state is on the work.
- Condition carried: met by the record's D92 (the worker holds nothing). Not known: Q14. A second condition is in
  the field's own figures: its demand moved the price; the kit's own burst moves the meter (R3).
- Size carried: none for the kit before Q14 is read.
- Group: 8; also 5.
- Competes with, depends on: S5a-22 (a checkpoint inside the unit); the cost pages carried by session S4b.
- Opened: toil-2017 `squeezed.txt` lines 241 to 287, 297 to 302, 323 to 327. The code entries rest on the account.

### S5a-22. A checkpoint inside the unit
- From: C6: A5-047; C12 added (code): A6-068 (foldingathome-beberg-2009 lines 128 to 139; fireworks `rocket.py`).
- In the field: "a volunteer's PC may crash or be turned off at any time. Since work units can run for days,
  checkpointing reduces the amount of work that is lost to several minutes"; adding it "is the most significant
  part of making code that is designed to run on a single system run in a distributed system" (lines 129 to 139)
  [opened]. In the workflow system the number of the task in hand and the data gathered so far are written with the
  heartbeat before each task, and a rerun starts from that task (A6-068) [account].
- In the kit: what is lost when a worker is lost. For a worker of one request the unit is the request and nothing
  lies inside it to save; for a chain kept in one hand the record written after each request is the checkpoint
  (S5a-8's trade).
- Law carried: the loss per failure is bounded by the stretch between two checkpoints; the field took it from days
  to minutes. A checkpoint is worth its cost where (length of the unit) times (chance of loss) times (cost of the
  unit) exceeds the cost of writing it [mine].
- Condition carried: the saved state has to be complete ("the exact state"); the field notes that most programs
  save "without the complete state needed". In the kit that is the record's sufficiency (group 8, point 1).
- Size carried: for a place of tens of seconds the bound is already the request; the device sizes only chains.
- Group: 8.
- Competes with, depends on: S5a-8; S5a-26.
- Opened: foldingathome-beberg-2009 `squeezed.txt` lines 128 to 139.

### S5a-26. Many short runs joined through a table of step probabilities
- From: C7: A5-056, A5-057, A5-058, A5-059, A5-060, A5-061, A5-062, A5-063, A5-064, A5-065, A5-066, A5-067, A5-068
  (msm-chodera-noe-2014 lines 76 to 121, 150 to 151; msm-schwantes-2014 lines 44 to 49, 88 to 184, 208 to 243, 294
  to 303).
- In the field: **Law:** the matrix "only contains conditional transition probabilities (which can be computed from
  short trajectories of length ~ τ, usually orders of magnitude shorter than the longest relaxation timescales)",
  yet "the global stationary distribution π can still be computed from P. The MSM correctly recovers the
  equilibrium thermodynamic and kinetic properties of the system, even if the short trajectories used to construct
  it were not initiated from equilibrium"; the slow times are "t_i = − τ /ln| λ_i(τ)|"; the step matters: "larger
  τ providing models of higher fidelity but coarser temporal resolution" (chodera lines 80, 84, 88) [opened].
  **Two errors, pulling opposite ways:** the estimated slow times "are always underestimated except when linear
  combinations of the true eigenfunctions ... are used" (line 104); "while a fine partitioning will minimize
  approximation error, the limited quantity of trajectory data means that fine partitionings will increase
  statistical error" (line 107) [opened]; the first error falls as one over the step (A5-058) [account]. **Where
  fineness is needed:** "particularly in the regions where the dominant eigenfunctions ... change rapidly, such as
  transition regions or energy barriers. Unfortunately, these barrier regions are precisely the areas that are most
  poorly sampled" (schwantes lines 122 to 127) [opened]. **The aim changed** "from maximizing lifetimes to
  minimizing approximation error": partitions added near the transition state "will reduce the discrete state
  lifetimes but actually increase the approximation accuracy" (chodera lines 97 to 98) [opened]. **Merging
  afterwards:** "lumping of states will degrade the approximation quality ..., and potentially lead to vastly
  underestimated timescales" (line 117); it "can be dangerous, and we discourage its use", since the fine model
  "is purposely estimated subject to large statistical errors"; "a more direct solution is to construct accurate
  and interpretable models from the start", by reducing first to the slowest-changing coordinates (schwantes lines
  128 to 139, 172 to 184) [opened]. **Waves:** "The starting conformations for the second and third wave were
  selected by uniformly sampling states from an MSM built on the previous waves", a way of "efficiently covering
  all of phase space with many, relatively short simulations" (lines 236 to 243) [opened]. Sizes: "over 2 ms" from
  "tens of thousands of individual MD trajectories, each with a mean length of 10 ns", where "no individual MD
  trajectory traversed the full activation pathway", and "collecting many short trajectories is substantially
  easier than generating a few long trajectories" (lines 224 to 234); 100 processors give 10 microseconds a day and
  "a millisecond ... in three months" (lines 297 to 303) [opened]. Counts are pooled over all runs and the model is
  made only over the largest connected set of states (A5-063) [account]. Depends on: dynamics that forget their past
  within the step once the state is known; runs that between them connect the states (A5-066). Cannot: "the
  definition of the state space remains a substantial hurdle" (lines 226 to 228) [opened]; steering the sampling
  without supervision "remains elusive" (A5-068) [account].
- In the kit: the record's group 8 whole: short workers composed through a record that has to be sufficient. The
  opening adds three things to what the record carries. (i) The second error: a record cut too fine for the amount
  of work behind it is noisy, so the record's fineness has an optimum and not only a floor. (ii) Not merging
  afterwards: a coarse view made by summarising many fine records is worse than one made from the start in the
  right terms; the slow things (what holds across many places) are named first and recorded as such. (iii) Waves:
  the next round's starts are spread evenly over the states the record holds, the rarely visited ones included, and
  not put where most workers already are.
- Law carried: the record's prediction (faults per place fall as about one over the length of the worker when the
  record is too coarse) is the first error. The second gives a further one [mine]: with the work fixed, a field of
  the record that has been filled only a handful of times carries no information, and the count of fillings per
  field is its measure.
- Condition carried: "forgets its past within the step once the state is known" is the record's sufficiency: not
  known for any job; tested by the record's measurement 13.
- Size carried: none carries; the field's ratio of the whole to one run (2 ms over 10 ns) is its own.
- Group: 8; also 4 (the waves).
- Competes with, depends on: S5a-29 (a shared model updated between cycles); S5a-38.
- Opened: msm-chodera-noe-2014 `squeezed.txt` lines 79, 80, 84 to 88, 96 to 98, 104 to 107, 117 to 119;
  msm-schwantes-2014 lines 109 to 145, 172 to 184, 221 to 243, 294 to 303.

### S5a-29. Parallel agents per cycle that share only a structured world model
- From: A2: A4-008, A4-009, A4-010, A4-011, A4-012 (ai-kosmos lines 15 to 24, 54 to 189, 960 to 1018).
- In the field: "The core advancement ... is the use of a structured world model to manage the output of a large
  number of agents running in parallel"; "In each cycle, Kosmos executes up to ten literature search and analysis
  tasks, and subsequently updates the world model with summaries of the task outputs. Kosmos then queries the
  world model to propose literature search and data analysis tasks to be completed in the next cycle. This context
  management strategy allows Kosmos to explore many different research avenues simultaneously, and run for eight
  times as many iterations than existing systems" (lines 85 to 92) [opened]. Each statement of a report cites a
  notebook or a publication (lines 93 to 95) [opened]. Sizes: per run 166 analysis and 36 literature runs of an
  agent, 42,000 lines of code, 1,500 papers, "a 9.8x increase in code generation" over the predecessor (lines 71 to
  73) [opened]. **Accuracy by kind of statement:** 79.4 % overall; "85.5% of the data analysis-based statements
  were reproducible, 82.1% of literature review-based statements were validated with primary sources, and 57.9% of
  synthesis statements were accurate" (lines 156 to 159) [opened]. **Output against length:** expert-equivalent
  time "roughly doubling from cycle 5 to cycle 20" (lines 169 to 170), while the abstract has valuable findings
  scaling "linearly with Kosmos cycles (tested up to 20 cycles)" (lines 23 to 24) [opened]. Limits: "only 57%
  accurate in statements that required interpretation of results"; "there exists no automated method to reliably
  evaluate if a claim is accurate, novel, and significant"; a report holds 3 to 4 narratives of 25 claims each on 8
  to 9 trajectories; "multiple independent runs may not consistently converge on the same discoveries"; directions
  "sensitive to the phrasing"; no steering between cycles (lines 993 to 1011) [opened].
- In the kit: the record's group 8. The opening adds two things. The tasks of a cycle are fixed when the cycle
  starts and new ones are proposed only between cycles: an agent system on the "held for the next round" side of
  the record's row 3. And the width of a round is small: at most ten.
- Law carried: what passes between workers is what the record holds and nothing else. By kind: a statement that
  comes from one task is right 82 % to 86 % of the time, one made by combining tasks 57.9 %.
- Condition carried: tasks independent within a cycle; outputs that can be summarised into the shared model. The
  summary is made by a model, which the record's group 8, point 6 sets apart from facts made by programs.
- Size carried: the two measures of output disagree: four times the cycles gave about twice the expert-equivalent
  time by one, a linear count of findings by the other [mine]. Nothing is computed for the kit.
- Group: 8; also new: when the plan is made.
- Competes with, depends on: S5a-17 (plans changed while running); S5a-26; S5a-38.
- Opened: ai-kosmos `squeezed.txt` lines 15 to 24, 58 to 96, 156 to 175, 980 to 1012.

### S5a-37. A tree of agents: orders down, summaries up; what it costs in talk and in tokens
- From: `ACC-P05`: P05-1, P05-3, P05-4, P05-13, P05-15, P05-16, P05-17, P05-18, P05-20; `ACC-P06`: P06-1
  (ai-el-agente lines 137 to 215, 456 to 505, 659 to 668, 1849 to 2522, 2584 to 5503, 5584 to 11005).
- In the field: "higher-level agents only handle broad strategic planning, directing low-level agents to manage
  execution details, who respond with summarized feedback" (lines 194 to 195) [account]; "Instead of requiring a
  single agent to reason and complete the task within its context window, our underlying architecture decomposes
  the complex task into smaller, manageable subtasks, each assigned to specialized agents. This assignment happens
  recursively until it reaches the bottom layer"; "the maximum depth ... is six" (lines 469 to 473) [opened]. Each
  agent is a node with a role text, its own stored rules, a set of callable modules (tools, or other agents called
  as tools with one free-text message) and an allowed set of actions; agents are grouped like departments, and a
  tool the model does not know gets an agent of its own (P05-3, P05-4, P06-1). The hierarchy was made by hand "to
  address early multi-agent coordination failures" (P05-1). **Sizes:** one session "spends 3.2 million total
  tokens and 112 actions. By the end of the session, the final context length summed across all agents reached
  204,789 tokens, which exceeds [the model's] 200K window for a single agent ... the computational chemist, our
  highest level agent, only consumes 19,855 tokens during the entire task" (lines 477 to 481); the table's row for
  that session: 9.805 USD, 3,250,167 tokens, 2878.35 s (line 2409) [opened]. "The six benchmark exercises involved
  an average of 64.5 actions and 103.9 agent interactions (commanding and reporting) per exercise" (lines 457 to
  458) [opened]. One agent "has a forgetting mechanism where its context is deleted every time it finishes a
  subtask" (lines 2493 to 2494) [opened]. Over 120 runs "total interactions and total tokens are uncorrelated with
  success rate (r = 0.05, -0.08)" (lines 2338 to 2339) [opened]. Per run, by the account's reading of a table
  extracted out of line: 198,597 to 9,638,387 tokens, 521 to 6,500 s (P05-17); 23 agents and 18 tools, 9 agents on
  one model and 14 on another, chosen "guided by empirical performance" (P05-13, P05-15). In the transcripts the
  top agent states a numbered plan, hands each phase down with every parameter spelt out, sends a whole batch of
  independent items in one order, then makes its reports one item at a time, three calls an item; once it switched
  to a script "for the remaining 15 molecules" and then went back (P05-20). Between versions a mediating agent was
  taken out (P06-1). Cannot: "loss of details during message passing" (P05-1).
- In the kit: the lead with helpers, measured by its own makers. What it gives: the top's window stays at a tenth
  of its limit while the job's text passes one window. The agent that forgets after each sub-task is the worker of
  one request.
- Law carried: the record's R1 holds agent by agent: the hierarchy bounds each window, not their sum.
- Condition carried: orders and reports are free text written by a model; the system's own named failure is what
  they lose (S5a-38).
- Size carried: [mine, from the opened figures] tokens spent per token held at the end, 3,250,167 / 204,789 = 15.9:
  the same order as the record's Q6 (13 to 39), on another maker's system that writes and runs code. Tokens per
  action: about 29,000. Events that move work between agents per event that acts: 103.9 / 64.5 = 1.6; 62 % of all
  events are orders and reports. These are the sizes of the form the record's R1 sets a one-request worker against.
- Group: 8; also 9 and new: the platform's forms of a worker.
- Competes with, depends on: S5a-6; S5a-29 (workers that share only a record); the record's group 1, point 2.
- Opened: ai-el-agente `text.txt` lines 455 to 460, 469 to 481, 2336 to 2339, 2409, 2491 to 2498. The tables'
  other figures rest on the account, which says they are extracted out of line.

### S5a-38. A shared log written by tool, against what message passing loses
- From: `ACC-P05`: P05-2; `ACC-P06`: P06-3 (ai-el-agente lines 143 to 169, 669 to 675; ten writes between lines
  5528 and 10658).
- In the field: [account] a "session-specific shared file storing contents accessible to all agents", whose content
  is "dynamically generated and edited by agents"; "This mechanism mitigates potential information loss in message
  passing during long-horizon, multi-agent workflows". It is written by a tool with one free-text argument: by the
  top agent before any work (the task's requirements), and by lower agents when a sub-task ends, with what was
  changed against the request. Ten writes in half the text; no read of the log is shown in that half. The policy
  for building it "required further tuning". The system's record of past sessions is kept and not used as memory.
- In the kit: the record through which workers are composed (the record's group 8). This system writes it at the
  two moments the record's group 8 names, the start and each hand-over, and writes it by a model in free text.
- Law carried: none stated.
- Condition carried: the record's group 8, point 6 has the record's facts come from programs; here a model writes
  them. Whether such a log is read back, and by whom, the account could not see.
- Size carried: none.
- Group: 8.
- Competes with, depends on: S5a-3 (a table merged by a program); S5a-42 (a change against the request that was
  logged below and not named at the top).
- Opened: account only.

### S5a-43. Preconditions checked before a start; assumptions made silently where information is missing
- From: `ACC-P05`: P05-11, P05-12; `ACC-P06`: P06-2, P06-19 (ai-el-agente lines 525 to 557, 5570 to 5903, 5589 to
  6933).
- In the field: [account] with lighter models, "without specifying explicit constraints, the geometry optimization
  agent might proceed in the absence of a valid initial geometry"; the paper concludes "the need for robust
  orchestration strategies, such as internal validation and pre-condition checks, to ensure reliable behaviour
  across models with varying capabilities", "critical for scaling under resource constraints" (P05-12). "the
  model's tendency to make unverified assumptions if the provided information is incomplete": after a missing
  calculation a value was put in by rule of thumb "instead of resubmitting"; the trace lets a user catch such a
  step, and the system is not said to catch it (P05-11). The top agent plans first and acts; whether it stops for a
  yes is set by the wording of the query (P06-2). A result out of the expected order is kept in the report with a
  cause named for it, while the summary says the results "confirm the expected pattern" (P06-19).
- In the kit: the record's group 8, point 4: a program checks every precondition before a start; the worker does
  not find them out.
- Law carried: none stated.
- Condition carried: the weaker the model, the more of this has to sit outside it (the paper's own statement). A
  worker that lacks an input fills it in unless it has another way out: the right to hand the place back (S5a-50).
- Size carried: none.
- Group: 8; also 3 and new: enforcement outside the model.
- Competes with, depends on: S5a-50; S5a-45.
- Opened: account only.

### S5b-10. The record is written first and the run is made from it; every change of data is a recorded step
- From: `ACC-P12` P12-14 (X-087 lines 68 to 100, 121 to 155, 738 to 740, 983 to 986), P12-18 (lines 175 to 183, 404 to
  457); `ACC-P08` P08-26 (X-088 lines 47 to 67, 96 to 101, 179 to 183), P08-40 (lines 418 to 428).
- In the field: "Full reproducibility of calculations requires a tight coupling of automation and storage. Decoupling
  these two aspects leaves the researcher with the error-prone task of manually uploading calculation inputs and
  outputs ..., with the additional risk of providing incomplete information. Instead, if the repository is populated
  first by the user with all the information needed to run the simulation, the process of creating the input files and
  running the calculation can be automated and easily repeated. The resulting repositories are therefore necessarily
  consistent" (2015). Five years on: "a posteriori reconstruction of provenance has become an intractable task"; the
  engine "automatically stores all data and actions in the provenance graph" as the work runs. Every change is a step:
  "Direct links between Data nodes are not allowed: any operation (even a simple copy) converting data objects to other
  data objects is a function and must thus be represented by an intermediate Calculation node". Law: "The graph is
  acyclic because links represent a causal connection, and therefore a loop is not allowed." Limit: the graph "is in
  principle fully reproducible. This of course depends on all relevant inputs being stored as well as the code that was
  ran"; the source is stored for function-shaped steps only, and for the rest "the code is referenced indirectly by
  storing both the version of AiiDA and of the relevant plugin". Sizes: "thousands of simulations or more" as the scale
  at which keeping by hand fails; graphs "containing millions of nodes or more are easily generated". [account]
- In the kit: the record of a place (the ids of its base text, prefix, margins and checks; the model and effort) and
  the request built from it. A rule the kit could follow: a program writes the place's record first and builds the
  request from the record alone; what comes back is attached to that record by the program; nothing is rebuilt
  afterwards from a session's transcript; a text derived from another (a summary, a merged variant) has a recorded
  step as its maker.
- Law carried: sufficiency by construction. If the request is a function of the record, the record holds all the
  worker was given; this is the record's group 8, point 1, obtained by the order of writing and not by care. The graph
  of makers has no ring: a product is never among its own inputs. What becomes what: calculation, one request; data
  node, a text with an id; code node, the model's name, the effort and the tools' versions. No counterpart: the same
  output on a second run; a model's output differs from run to run (the record, lines 344 to 345), so "reproducible"
  carries as "can be made again from the same inputs", not as "identical".
- Condition carried: met: v2 keeps state with the work (D92) and has programs make the places (D94). Broken: the code
  that ran is a hosted model known by name only, which is the field's own weaker case ("referenced indirectly"). Not
  known: whether all a worker uses is in what it was given; a worker that reads elsewhere through a tool adds inputs
  the record did not hold unless reads are registered (D98, S1-36).
- Size carried: field: no measured gain. Kit: none computable.
- Group: 8.
- Competes with, depends on: S2-36 (ids made from content, links that never point forward, one creator, explicit
  states); S2-6 (the unit sees only declared, unchanging inputs); S1-35; S5b-18 (the worker as a function).
- Opened: account only.

### S5b-11. Makers and orchestrators kept apart: one kind of step creates, the other only calls and returns what exists
- From: `ACC-P08` P08-31 (X-088 lines 152 to 179), P08-37 (lines 293 to 403), P08-38 (lines 405 to 437, 382 to 391).
- In the field: "calculations are defined as processes that create new data as output"; "workflows in AiiDA are solely
  tasked with the orchestration of subprocesses ... Consequently, workflows are not allowed to generate new data, but
  can only return existing data". "This distinction is critical in the design of the provenance model": it separates
  "exactly how data was generated (the data provenance) from the logical provenance that captures the why". Links are
  typed, with rules: "a data node can be created by at most one calculation, while it can be returned by multiple
  workflows; a process can be called by at most one workflow, while a workflow can call an arbitrary number of
  subprocesses"; the labels of one process's inputs are unique. Two layers follow. Data and calculations form a graph
  without rings, "because of the causality principle". The logical layer "is not acyclic": "a workflow selecting one of
  its inputs based on some criteria will have a return link to that input, which introduces a cycle". Law: the
  cardinalities (0..1 and 0..* at each link end). Sizes: none stated. [account]
- In the kit: requests that write are the makers; the dispatcher, the sorter and the selector are orchestrators: they
  call, choose and pass references. A rule the kit could follow: only a request, or a named step of a program, creates
  a text; an orchestrating step returns texts that exist and writes none; each text has at most one maker; a selection
  is recorded as "returned", not as "made".
- Law carried: the cardinalities as invariants a program checks on the ledger: made-by at most one; called-by at most
  one; input labels unique within a request. The graph of makers has no ring and is the one that says what is to be
  done again (S5b-13); the graph of orchestration may have rings and is not used for that.
- Condition carried: met: v2's "never two writers on one text"; workers propose. Broken where an orchestrator is a
  model session that also writes (a coordinator that rewrites a plan, a session that mends a merge: v2's part 8): it
  is then of both kinds and the split is gone.
- Size carried: none on either side.
- Group: 8; also 10 (one maker for each text).
- Competes with, depends on: S2-36, S2-39 (one writer for each item, settled before the run); the record's group 10,
  point 3; S5b-34 ("a planner never implements ... a worker never plans").
- Opened: account only.

### S5b-12. Content cannot change once stored and tags are kept apart; what is asked for sits in the index and what is bulky in files; the form of the store was reversed after five years
- From: `ACC-P08` P08-39 (X-088 lines 393 to 416), P08-44 (lines 772 to 886); `ACC-P12` P12-19 (X-087 lines 459 to
  600, 1255 to 1337), P12-20 (lines 567 to 578, 706 to 716), P12-22 (lines 160 to 173, 651 to 677, 749 to 784).
- In the field: "Attributes and the files in the repository are immutable once the node is stored, since together they
  define the 'content' of the node and allowing them to be changed would invalidate the provenance of descendants";
  tags that may change ("extras") are kept apart (2020; the same rule in 2015). Before storing, a node can be built and
  tried "by keeping the files in a temporary sandbox folder, and the attributes in memory"; "Only after the
  node.store() call ... no further modifications are allowed". Where things go: facts in the database buy query speed
  "at the price of disk space ... and of efficiency in regular operations"; "For large matrices, therefore, a threshold
  exists above which the advantages of faster query speed are not justified anymore" (its value is not stated); bulk
  goes to files, with name and size as queryable facts; a remote folder is a placeholder holding its path only;
  intermediate files may be deleted while their existence stays recorded. The reversal: in 2015 each fact was one row
  of a typed table ("in exchange of a few bytes of extra information for each attribute, queries become efficient"),
  and a list kept as one JSON string was rejected because a search inside it is "a task with O(n) complexity and,
  moreover, with a quite large prefactor" [account]. In 2020 that table was replaced by a native JSON column: "a
  decrease in storage space of almost two orders of magnitude" in the text, and in the figure's caption "a factor of
  1.5 compared to the raw file size and a factor of 25 compared to the EAV-based schema" [opened]; one query's total
  time "75 times smaller", its database time "roughly 6.5 times smaller" [opened]; for one kind of fact 15,352,241 rows
  (4412 MB) against 19,667 (201 MB); measured on 7,318,371 nodes with cold caches [account]. "The increased final
  speedup at the Python level is due to ... the overhead of serialising the attributes" [account].
- In the kit: the ledger's entries. A rule the kit could follow: what defines an entry (its text, the ids of its
  inputs) cannot change after it is stored; marks that change (state, tags, who looked) are kept apart from it; small
  facts a program asks for sit in the indexed store and bulk (texts, transcripts) in files named from it; a thing is
  tried in a scratch place before it is stored.
- Law carried: immutability is what gives a content key (S5b-13) and a descendant's standing their meaning: a change
  of content after storing would silently unmake all that was made from it. For the form of the store: one row per
  fact costs the number of facts per entry in rows; [mine, from the table] 13, 27 and 780 rows per entry for the three
  kinds of fact measured.
- Condition carried: met: the store is a program's, no model is in it. The ratios are for one database engine and one
  kind of data. By method part 5 of the record (the price of a limit): a job of 100 to 1,000 places makes thousands of
  entries, far below the millions at which the field's cost showed, so this limit does not bind for one job [mine]; it
  could for a ledger kept over many jobs.
- Size carried: field: 25 times in storage (the text's "almost two orders" and the caption's 25 differ as printed), 75
  times in one query's total time, 6.5 in its database time. Kit: none needed at one job's size.
- Group: 8.
- Competes with, depends on: S2-36; S2-37 (lifetimes declared for what is kept); S7-26 (recovery from a log); the
  record's group 9 (b).
- Opened: `P\aiida-2020\text.txt` lines 831 to 851 and 870 to 892 (the two statements of the saving).

### S5b-16. Steps declared in an outline, the state saved between them by the engine; a function-shaped unit is atomic and loses everything; the path is decided while running
- From: `ACC-P08` P08-25 (X-088 lines 68 to 101, 284 to 291), P08-32 (lines 186 to 230), P08-33 (lines 231 to 282,
  1259 to 1391), P08-35 (lines 198 to 208, 1204 to 1211); `ACC-P12` P12-23 (X-087 lines 219 to 232, 824 to 889),
  P12-24 (lines 859 to 873), P12-25 (lines 148 to 155, 1077 to 1080, 864 to 866, 891 to 896).
- In the field: a static description in a markup language keeps "the workflow syntax simple" and comes "at the cost of
  sacrificing the flexibility needed to dynamically change the execution path taken depending on the intermediate
  results (or errors) encountered"; here the logic is written in the general language itself. 2015: a workflow's tree
  of dependence "may not be defined at the start, but depend on intermediate results (e.g., an iterative convergence
  with an unpredictable number of iterations)"; steps run one after another, the calculations of one step "are
  considered to be independent and are launched in parallel", and the next step "is delayed until all calculations
  associated to the parent have completed"; "a step can define itself as the next step", which gives loops; a workflow
  is used whole inside a step of another, three deep in the example. 2020: a function-shaped unit is recorded by one
  marker, but "its execution is atomic and blocking ... intermediate progress within the function body cannot be
  persisted ... if the process is interrupted ... all progress is lost". A work chain declares its steps as an outline
  (with while and if and else) in a specification; the engine "gets back control between steps, executing the next one
  only when all subprocesses have finished. Most importantly, between steps the engine persists the workflow state"; a
  context "is persisted between the logical steps and can be used to transfer information between them"; the declared
  inputs and outputs can be read by a program. Lower chains hold "error handling, restarting or automatic tuning of
  parameters"; higher ones wrap them and show few inputs. Faults: passing ones are retried "through an
  exponential-backoff mechanism"; "If the task fails multiple times consecutively ..., the process is automatically
  paused" for a person; in 2015 a restart workflow relaunches "any calculation that crashed using different numerical
  parameters". Law: the barrier rule; for the back-off no base, cap or count is given. Sizes: workflows "that can last
  for days"; none else. [account]
- In the kit: a worker of several requests (a chain in one hand) against a worker of one request; the outline is the
  list of a place's states; the context is the place's record. A rule the kit could follow: what a failure loses is
  one step; the state between steps is saved by the dispatcher, not by the worker; what a later step needs goes
  through the declared context; a retry after a crash is made in a changed form.
- Law carried: the loss at an interruption is at most the largest unit between two saves: all of a function-shaped
  unit, one step of a chain. A single request cannot be resumed, so in the kit the request is the step and the largest
  loss is one request's tokens. The barrier makes a step as slow as its slowest member (its time is the maximum over
  them). What becomes what: step, request; context, the record; outline, the place's list of states. The last rung,
  a pause for a person, has the hand-back gate as its nearest counterpart.
- Condition carried: met: one-request workers; v2's ledger saves state. The barrier rule taken as it stands is against
  the record's group 1, point 3, and S2-8 (no barrier between waves). Not known: how often the kit's path depends on
  intermediate results (the share of places found while working, the record's competition 3).
- Size carried: none in the field; none computable.
- Group: 8 (point 3: no hand-over inside the unit); also new: when the plan is made (S2's group).
- Competes with, depends on: S2-33 (state saved at every step boundary, in one declared context); S2-30 (the retry
  ladder); S2-41 and S2-42 (a plan made by levels; structure that changes only at declared points); S2-8; S1-25 (the
  plan grows with the work); the record's competition 3 and group 3, point 4.
- Opened: account only.

### S5b-18. The worker as a function: its state is passed in and out as data
- From: `ACC-P12` P12-1 (X-068 lines 146 to 186), P12-2 (lines 188 to 228, 239 to 265, 59 to 63).
- In the field: a task that needs "cycles of actions and observations" is a decision process over strings, the tuple
  "(V, S, A, O, T, Z, R, gamma)", and the agent is a policy from an observation to an action. Reasoning and the
  fetching of memories are not actions; they are inside the policy ("allowing our parameter set theta to subsume
  optimizable procedures that are internal to the language agent"). The state holds all that makes the next step
  depend on it alone ("the file system, the versions of packages, any environment variables, the hardware, etc."); the
  observation is only "the output message of the executed code". The agent is a graph of computations, some
  deterministic (a function of their parents) and some sampled given their parents. Known forms are such graphs: the
  model alone; a look-up and then a sample; several samples into one deterministic choice, "a_t = argmax q(o_t,
  a^i_t)"; a reasoning sample and then an action sample. The agent's state is data: tau_t = [o_0, a_0, ..., o_{t-1},
  a_{t-1}], a_t ~ p_LM(.|tau_t), and the graph gives back (a_t, tau_{t+1}). "Separating the state enables batching of
  agent states and observations, as well as keeping the SCG as a true function. Memories, if desired, are considered
  part of the agent state". Limits: only the model node is trained; the shape of the graph is not optimised. Sizes:
  none stated. [account]
- In the kit: a worker is one call of a function from (prefix, the place's record) to (proposal, the new record); the
  dispatcher holds every state. A rule the kit could follow: the state a worker needs is passed in whole and what it
  changes comes back as data; many pairs of state and observation go through the same function at once.
- Law carried: equation 3 in the kit's quantities is R1. The window at step t is the length of tau_t, which grows by
  one observation and one action a step; a worker of n steps reads the sum of those windows, about n x base +
  (n squared / 2) x one step [mine]. Batching becomes one prefix with many place records (the record's group 4,
  point 1); the choosing node becomes the selector over M variants. No counterpart: the reward and its discount
  (S5b-24).
- Condition carried: met: v2's D92 (the worker holds nothing afterwards). In the field's environments "a state s
  uniquely defines an observation"; in the kit a worker sees what it is given and not the repository's state, which is
  group 9's subject.
- Size carried: none in the field. Kit [mine]: a worker of 10 steps on a 20 K base with 2 K a step reads 290 K; ten
  one-step calls on the same base read 200 K, of which the base is a cached read after the first (Q3, Q5).
- Group: 8.
- Competes with, depends on: the record's R1 and group 8, point 1; S1-50; S5b-10; S2-10 (the task against the actor).
- Opened: account only.

### S5b-37. Actions carry decisions nobody stated; two workers given the same task text still decide differently
- From: the lead `ACC-P12` P12-52, from its source opened here: `B\cognition-dont-build\dont-build-multi-agents.txt`
  (121 lines; lines 32 to 37 and 62 to 67), by search. A vendor's essay with no measurement.
- In the field: [opened] "Principle 1: Share context, and share full agent traces, not just individual messages";
  "The actions subagent 1 took and the actions subagent 2 took were based on conflicting assumptions not prescribed
  upfront"; among its principles, "Actions carry implicit decisions". (The lead adds that copying the original task to
  each helper does not mend it, and that the alternative offered is one agent in a line with a second model
  compressing its history; those lines were not opened.) Law: none. Sizes: none.
- In the kit: the record's group 8, point 1: the slow things that hold across many places ("a naming, a convention, an
  approach once taken"), v2's failure mode A2. A rule the kit could follow: a decision that more than one place leans
  on is taken once, before those places are written, and stands as text in their shared prefix.
- Law carried: none. The essay's own remedy, every worker seeing every other's whole trace, is the reverse of the
  record's one-request worker; in the kit's quantities k workers each reading k traces is k squared reads (R1) [mine].
- Condition carried: the essay's case is parts of one whole written at the same time; it does not speak of places
  whose reaches do not meet (group 1). Not known: how many of a job's decisions are of the shared kind.
- Size carried: none.
- Group: 8 (what the record has to hold at the borders); also 10.
- Competes with, depends on: the record's group 10, point 2 (talk between running workers does not carry): whole
  traces are more than talk and are not what those papers measured. S5b-34's recorded decisions with checked
  references, a third way beside traces and messages. S5b-4; the margins as fixed text of the record's group 1.
- Opened: the file at lines 32 to 37 and 62 to 67, by search.

### S6a-40. The hold belongs to the work; a loader makes the change of worker; a mark on the hold calls a specialist
- From: `FIELD-GENETICS.md`, "Details that were in the earlier round's texts", bullets 1, 2 and 4 (A1-112,
  A1-113, A1-115); under `research-runs\kit-arch-2026-12-01\E\`: `jak-replication\text.txt` lines 41 to 42, 63,
  216; `jak-repair\text.txt` line 198; `bionumbers-copytime\text.txt` line 17.
- In the field [opened]: the first enzyme lays a short start and "is displaced ... after about 10 nucleotides
  have been added" (replication page, line 41); copying "must be 'handed off' to another polymerase to continue
  synthesis. The polymerase switching requires clamp loaders" (line 216). The loader brings the clamp to the
  work, "after which" the copying enzyme's parts "bind the clamp"; so held, the enzyme "can add ~1000 Nt/s and
  over 150 kb without falling off" (line 63). When the machine stalls at damage a mark is put on the clamp:
  "Monoubiquitination of PCNA enables recruitment of translesion DNA polymerases and bypass of damaged lesions";
  those specialists are error-prone and "tightly regulated to avoid the rampant introduction of mutations"
  (repair page, line 198). The commonest machine holds three copying enzymes and not two; the third "can
  sometimes be engaged in the lagging strand replication ... or in other cases ... be awaiting engagement"
  (copy-time page, line 17). That the two enzymes overlap on the clamp during the hand-over is the audit's
  reading of a figure (the page's Figure 7, line 42) that is not in the text layer [account]. Law: none as a
  formula. Sizes: about 10 units before the first hand-over; about 1,000 units a second; over 150,000 units on
  one hold; three enzymes a machine.
- In the kit: the state of the work is on the work (the record's group 8; D92); the change of worker is made by
  a program that sets the hold for the next worker; a stall puts a mark on the place that calls a specialist; a
  spare worker stands at the site.
- Law carried [mine]: the hand-over is made by the part that loads the hold, not by two workers agreeing. The
  first worker's stint is short and fixed (about 10 units) and the second's lasts as long as the hold (over
  150,000 units): 15,000 to 1. The specialist called by the mark is worse at the ordinary work, so the mark is
  put on only at a stall and the specialist's stint ends once the damage is passed. In the kit's quantities: the
  stint of a starter (a program that prepares the place) against that of the worker that writes it; the mark is a
  field of the place's record.
- Condition carried: a hold that stays on the work between workers: met by choice. In the record's counterpart
  of the clamp (its 4.1: the cached prefix of the site) the hold lapses five minutes after its last hit; the
  clamp does not lapse.
- Size carried: one spare worker for every two at work at a site (three against two); a starter's stint of
  about 10 units. For the kit nothing can be computed.
- Group: 8 (points 1 and 3).
- Competes with, depends on: a hand-over by message between workers (the record's group 10: talk between running
  workers does not carry); S6a-32.
- Opened: the five places named.

---

### S6b-37. Starts and stops: a small share of running time, most of the incidents
- From: FIELD-CHEMISTRY: A2-042, A2-043, A2-044, A2-045, A2-046, A2-048, A2-049, A2-050 (K6; csb lines 5 to 37, 47 to
  55, 76 to 123, 144 to 148; lore lines 6 to 49, 66 to 98).
- In the field: "A startup is a planned series of steps to take a process from an idle, at rest, state to normal
  operation" (csb 9 to 10); such periods "involve many non-routine procedures" (6 to 8). Sizes, as the digest
  cites them: "a majority of process safety incidents occur during a plant startup, even though it represents
  only a small portion of the operating life"; incidents "occur five times more often during startup than during
  normal operations"; "50 percent" in refining come in start-ups, shut-downs "and other events that infrequently
  occur" (5 to 6, 14 to 20). Why: rapid changes strain the equipment, and "the lack of routine, competency and
  inadequate training" (lore 9 to 12). Cases: twelve hours after an aborted start, "an unusually large amount of
  partially reacted material" left in a catch vessel went on reacting and blocked its vent (csb 25 to 34); a
  column "thought to be isolated" [account]; a shift leader "convinced that the valves were closed", who, when
  "the display in the control room showed that the valves were open ... insisted that the reading was wrong"
  (lore 36 to 39), with no log entry and a procedure "used sometimes as a check list but no signature" (46 to
  48); leaks at every start that "became the new 'normal'" (27 to 28). Rules drawn: procedures "in checklist
  format and signed off at each step" (75 to 76); every critical device verified in position before the start
  (77 to 78); a pre-start-up review, completed (csb 83 to 84); a stop that sends the decision upward "when safe
  opening conditions ... cannot be verified" (108 to 111); no reliance on "a single block valve", and "For
  equipment placed in 'standby mode' continue to monitor critical parameters" (116 to 122); anomalies
  investigated "instead of normalizing" (lore 69 to 70); status logged and checked at shift change (80 to 81).
  No sequencing method is given.
- In the kit: every start of a worker is a start-up, and one-request workers have a start per request
  (`TRANSFER.md` group 8, point 4). Rules a program could follow before each start: a signed list of
  preconditions (the prefix present and byte-identical, the base version, the claim); leftovers of an aborted
  attempt cleared (half-made copies, stale claims); a worker or claim left "on standby" either released or
  watched; a reading by a program stands against a model's statement until it is checked; an oddity at a start
  is looked into, not retried until it passes.
- Law carried: incidents = starts x the share of incidents per start + running time x the rate while running;
  the field puts the first rate at five times the second. For the kit both are unknown; what the law predicts is
  that cutting work into more starts raises faults unless the share per start is driven down by the list.
- Condition carried: the field's causes are thermal strain and people out of practice; neither holds for a
  request. What holds: state left by an earlier attempt, and a belief not checked against a reading.
- Size carried: the 5 and the 50 % are citations in a digest. For the kit: faults per place by position in a
  worker's life (first request against later ones) and after an aborted attempt, to be counted.
- Group: 8 (point 4).
- Competes with, depends on: competes with S6b-9 and group 1 (more, smaller starts); S6b-34 supplies the review.
- Opened: csb 1 to 40, 76 to 123, 144 to 148; lore 1 to 49, 66 to 98.

### S6b-38. Hand-over: the risk is two pictures of one state; a record built from what the incoming side needs, and a cross-check by it
- From: FIELD-CHEMISTRY: A2-052, A2-053, A2-054, A2-055 (K7; common3 lines 16 to 74), A3-030, A3-033 (K7 added, items
  4 and 7; report lines 1997 to 2064; page lines 45 to 83).
- In the field: "Miscommunications and misunderstandings are most likely to occur when the parties
  communicating have a different understanding of the current state of the process. More time will be needed
  ... when such differing 'mental pictures' exist" (common3 30 to 32). What goes wrong: missing, unnecessary,
  inaccurate or variable information, "Failing to carry forward information over successive shifts" (24 to 29).
  Highest risk: maintenance that "continues over a shift change"; "safety systems ... over-ridden"; deviations
  from normal working; "a lengthy absence"; between experienced and inexperienced staff (50 to 54). Effective:
  face to face, "Two-way - with both participants taking joint responsibility ... via verbal and written means,
  based on a pre-determined analysis of the information needs of incoming staff" (64 to 67); key information
  specified, the unnecessary cut, repeated in two media (35 to 40). Three elements: "a period of preparation by
  out-going personnel"; the exchange; "cross-checking of information by in-coming personnel as they assume
  responsibility" (page 49 to 51). "Many accidents have occurred because of failure of communication at shift
  handover, the majority of these involved planned maintenance work" (52); the structural remedy: "plan
  maintenance work to be completed within one shift, thereby eliminating the risk" (common3 61 to 62). Sites that
  "relied on event-type logs or unstructured logs" did not specify what had to be told (report 2010 to 2011); the
  standard specifies it by position: movements under way and planned, "control systems bypassed", equipment out
  of use, "isolations in force", "trips defeated", alarms and actions taken, modifications (2020 to 2032), and
  what must "be carried forward across successive shifts" (2035 to 2036). With control moved to a central room
  "operators can lose their previous (hands-on) overview" (page 83). Sizes: none.
- In the kit: the record that passes between workers. Rules it could follow, beyond the record's "no hand-over
  inside a unit" (`TRANSFER.md` group 8, point 3): (i) its fields are fixed per kind of worker and come from what
  the successor's first decision depends on; a log of events in order is the weak form; (ii) it has the field's
  fixed entries: work under way and planned, guards bypassed, what is out of use, claims in force, alarms and
  what was done, changes; (iii) the incoming side cross-checks before it acts, by a program (the base version,
  the files changed, the state of the tests, set against the record); (iv) entries that last over several
  hand-overs are carried forward by rule.
- Law carried: none numeric. The field's list of highest risks carries as where a hand-over is to be avoided or
  double-checked: work that runs across it, a guard overridden, a deviation, a long absence (a session taken up
  again after an idle time or a compaction), strong to weak.
- Condition carried: two-way exchange: broken; a successor cannot question a worker that has ended. The
  cross-check against the work stands in for it.
- Size carried: none in either text.
- Group: 8 (points 1 and 3).
- Competes with, depends on: competes with a free-text summary as the hand-over; S6b-39 is the same exchange
  between two parties that both stay.
- Opened: common3 16 to 74; page 45 to 83; report 1997 to 2064.

### S6b-39. A transfer between two parties: the receiver holds the stop, agrees in writing first, checks early, and silence stops the sender
- From: FIELD-CHEMISTRY: A3-027, A3-028, A3-029 (K7 added, items 1 to 3; report lines 733 to 735, 1173 to 1177, 1206
  to 1266, 1317 to 1319, 1343 to 1371).
- In the field: "Shut down of product flow ... should not depend solely upon systems or operators at a remote
  location. The receiving site must have ultimate control" (report 733 to 735); the receiver "positively
  confirm[s]" that it can receive and that it can "initiate emergency shutdown" (1174 to 1177). Three stages: a
  shared written description (batch number, grade "in agreed terms", "the amount to be transferred, stating
  units", expected rates, start and end times, abnormal conditions, the named sender and receiver, "the
  arrangements for receiving terminal to stop the flow", the target tanks), signed and returned by the receiver;
  a spoken confirmation of the key details with the receiver's permission to start; a procedure for significant
  change, "recorded in writing by both parties" (1216 to 1266). During the transfer: "initial verification that
  the fuel movement phase is as expected ... after around 15-20 minutes", confirmed to the sender; "If 'No' it
  should be treated as an abnormal situation" (1345 to 1350); then "continuous verification at set periods
  (within defined tolerances)", "necessary to check that the 'mental model' is correct or if there has been an
  unexpected change (eg ... a measurement error due to a stuck instrument)" (1353 to 1357). The transfer stops
  when "no confirmation of tank changeover is received when expected" (1317 to 1318). It applies wherever one
  party controls the supply and another the receiving end, inside one business too (1206 to 1208). Sizes: the
  first check at 15 to 20 minutes of a transfer of about 12 hours (3137 to 3420 [account for the 12 hours]),
  about 2 to 3 % of its length [mine]; in the worked site levels are cross-checked "at the start of a transfer,
  again after 15 minutes, then subsequently every hour" (3265 to 3266).
- In the kit: the sender is whatever hands out and proposes (the dispatcher and its workers), the receiver is
  the landing side. Rules it could follow: the landing side holds the stop (the record has it); before a round a
  short record says what will be sent (pieces, their sizes with units, the expected rate and end) and the
  landing side confirms it can take it and can stop it; a first check, after the first few results and before
  the width is spent, that results are as expected; then checks at set periods against stated tolerances; the
  sender stops when an expected confirmation does not come.
- Law carried: the stop on absence of a confirmation (not on the presence of an alarm). The first check at 2 to
  3 % of the expected length.
- Condition carried: two parties with separate views: met where the dispatcher and the landing are separate
  programs; where one program does both the field asks "an equivalent standard of control" (1209 to 1210).
- Size carried: 2 to 3 %; the periods after it are set from rates and capacity, which the kit has to measure.
- Group: 8 (touches 5 and 10).
- Competes with, depends on: competes with spending the whole width at once (group 1) by the delay of the
  first check; S6b-20's levels are the receiver's margins.
- Opened: report 728 to 735, 1173 to 1177, 1206 to 1266, 1317 to 1319, 1343 to 1371, 3252 to 3389.

### S7-18. Many workers writing into one record through a host that only serves
- From: `ACC-P15`: P15-31, P15-32, P15-33, P15-34.
- In the field (all [account]; Salmon's appendix F): where a host program controls the parallel machine, a change
  "often requires separate but coordinated changes to both the node program and the host program. The necessary
  coordination is a rich source of minor bugs". Turned round: the parallel program asks, and the host "does
  nothing more than read requests from the cube, act on them and return appropriate responses", "unchanged from
  one application to the next". **Rules:** a call made by all is made "with identical arguments"; data that
  differ go through calls of their own, delivered "in order of increasing processor number"; in the form without
  lock-step each node keeps its own offset into a file, so that "the order of the data in output files does not
  depend on tiny variations in processor speed"; in append mode nothing is lost and "each record in the file must
  usually be tagged to indicate its originator". **Limits:** about twenty files open at once; the host can be
  swamped "if every node were to simultaneously request the same resource". **Cost:** "increased code size in
  node programs", about 6 kbytes a node for one library routine: "it is not any slower to perform inherently
  sequential tasks simultaneously in many processors, [but] a copy of the code must reside in each processor".
- In the kit: the dispatcher and the record as a fixed service, and the workers' entries in it.
- Law carried: no law. The rules: what every worker says alike is said once; an entry is placed by the place it
  belongs to and not by when it arrived; an appended entry carries its origin.
- Condition carried: met in the shipped design (one program; workers propose). The cost carries: common
  instructions stand in every worker's prefix and are read at every request; this is the "code copies" term of
  S7-15's memory split.
- Size carried: the field's: 6 kbytes of 512 a node, about 1 %, for one routine [mine]. In the kit: (the common
  part of a prefix) x (requests) x r.
- Group: 8; also 5 (its point 1).
- Competes with, depends on: depends on S7-15 for the count of the copies.
- Opened: account only.

---

### S7-26. Recovery from a log, and saved states that never wait
- From: `ACC-P19`: P19-8.
- In the field ([account]): the structure has no log of its own: the insert records already logged "are a logical
  base" from which the part in memory is rebuilt. A checkpoint writes the part in memory to a known place, then
  the roots and the positions of the merges; merges write "to a new free area on disk", so nothing a checkpoint
  points at is written over before a later one. Checkpoints are taken "only ... frequently enough to keep
  recovery time from growing beyond a few minutes". Cost: "a possibly large pause", made less by writing the part
  in memory first.
- In the kit: group 8: the ledger rebuilt from the appended record; the interval between saved states set by the
  replay one accepts.
- Law carried: time to recover is about the work since the last saved state. No size beyond "a few minutes".
- Condition carried: met in the shipped design (entries appended; proposals applied in copies).
- Size carried: none for the kit.
- Group: 8.
- Competes with, depends on: none found.
- Opened: account only.

### S8b-28. The fast copy has to be kept until the slow store holds the item
- From: A10-076 (HC17), P29-27 (`squire-2015-memory-consolidation` lines 108 to 123), P29-31 (lines 257 to 322),
  P29-32 (lines 307 to 322).
- In the field: damage to the fast store loses what was learned lately and spares what is old. **Sizes:** in
  people with damage limited to the hippocampus the loss reaches back "just a few years"; with wider damage,
  decades (P29-27). In animals: fear of a setting learned 28 days before the lesion kept, 1 day before lost;
  problems learned 12 weeks before remembered better than those just before; "remote memory can be better than
  recent memory after a lesion" is the accepted sign (P29-31). Switching the fast store off for 7 days after
  learning, with learning and recall untouched, caused loss in one study and not in another (P29-32). With a
  frame in place the period is two days (S8b-23). **Cannot:** the gradient is not always found, in particular not
  for finding one's way; "there is presently uncertainty about both the time course of the gradients and the
  factors that mediate them" (P29-31) [all account].
- In the kit: how long a job's record (and anything else that exists once: a worker's proposal, a cached read)
  is kept. As a rule: it is kept until what it holds has been moved into the standing store or marked as not
  wanted; a record deleted, or a cache entry lapsed, before that loses exactly the newest findings.
- Law carried: retention time of the fast copy >= the time the slow store takes for that item; that time is
  short for an item that fits a frame and long for one that does not (S8b-23).
- Condition carried: a slow store that can say what it already holds: a choice of the kit (a key per moved
  entry).
- Size carried: the field's periods (two days with a frame; weeks in animals, years in people without). In the
  kit the two given lives are the cache's five minutes and one hour (Q4): anything a later job needs from a
  model-read prefix is lost at that line unless it was written down by a program first [mine].
- Group: 8 (touches 9 (f) and *invalidation and reuse*)
- Competes with, depends on: S8b-25 (drop from the fast store what has been moved); S8b-23.
- Opened: account only.

