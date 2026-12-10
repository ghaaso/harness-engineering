# Group new: when the plan is made

5 blocks, from: S2 S3a S3b S5a

### S2-41. A plan made by levels, each level when the run reaches it
- From: ACC-P37: P37-6, P37-7; ACC-C37: P37-31; ACC-P38: P38-11, P38-12, P38-14, P38-23, P38-38, P38-43; ACC-P39:
  P39-4, P39-26, P39-27, P39-28, P39-29, P39-30; ACC-O2: O2-8; ACC-O2b: O2b-7, O2b-8.
- In the field: a large job is a job of jobs, and an inner job is planned only when the outer run reaches it.
  Pegasus: "many of the optimizations that Pegasus applies requires the whole graph in memory", so for large
  workflows the mapper "can be inefficient and consumed large amounts of memory"; "The higher-level DAX has a
  smaller workflow to map. The lower-level DAX is managed by another instance of Pegasus at runtime" (X-253
  126-143). The inner plan is made "only when the sub workflow nodes are executed", because "by the time a component
  finishes execution, the data locations may have changed as well as the availability of the resources. Choices made
  ahead of time even if still feasible may be poor" (758-797); partitions are mapped and run "in order of their
  dependencies" (X-254 228-253). Expansion "ends when a DAX with only compute jobs is encountered"; "The majority of
  workflows we see, use a single level of expansion"; each level costs one more engine process and depth is "limited
  by the system resources consumed" (X-243 1194-1200). Between levels the child is told where the parent's outputs
  of this run are and prefers them "over all other locations" (1020-1048). Sizes: a description of about 1 GB with
  about 830,000 tasks (X-253 132-134); a study of 1,144 top-level workflows and about 470 million tasks whose
  second phase was "split up into multiple workflows, to reduce the memory requirements of planning" (977-1045); 336
  workflows over 38 days (X-254 324-327); 900 tiles from 18 million files (369-375). The interface of an inner job:
  a called workflow with no output section "must not have outputs", so that callers "find out exactly what outputs
  the call is creating" and a name is not "liable to change if the underlying implementation ... changes" (X-257
  7278-7282); in Nextflow a workflow is called at most once under one name and each call gets a qualified name
  (X-245 wf:551-664); a pipeline included in another shares "same session, same DAG, same work dir" and hands each
  item on "as soon as it is emitted", where one run after another means "Each pipeline must complete before the next
  pipeline can start"; the included one's own settings are not loaded, and a parameter the caller overrides is
  "ignored without any notice to the user" (pc:40-60, 129-176, 243-249, 381-443). Wrapping chains expose "all inputs
  of the lower-level workflows or only a few" (X-237 117); modules are used with named overrides and rule sets are
  included by name (X-247 402-404).
- In the kit: the shipped planners by levels, and the moment at which each level's plan is made.
- Law carried: the plan of level k+1 is made when level k's run reaches it, from the facts as they then are;
  planning ends at a level that holds only places; an inner job shows the outer one a declared set of outputs and
  nothing else; the child is given the list of what the parent has landed.
- Condition carried: the field's first reason is the planner's memory (a description of 1 GB). For a planner that is
  a model the counterpart is its window, which binds far sooner (hundreds of K tokens against 830,000 tasks)
  [mine]; for a planner that is a program it does not bind at the kit's sizes (S2-3: about 12 KB a job). The second
  reason (facts change during the run) holds for code: the base text of a later piece is what earlier pieces
  landed.
- Size carried: one level in most of the field's use. The levels a job of N places needs, if one planning turn holds
  b places, are about log_b N [mine]; b is not measured.
- Group: new: when the plan is made.
- Competes with, depends on: `TRANSFER.md` group 2 point 5 (preparation closed during a round) and section 5 row 3;
  group 1 point 2 (one cut by a program before the work); group 6 point 5 (estimates stacked over levels). Depends
  on S2-40.
- Opened: account only.

### S2-42. Structure that changes only at points declared beforehand
- From: ACC-P37: P37-20; ACC-P38: P38-12, P38-39; ACC-P39: P39-6, P39-69, P39-73; ACC-P41: P41-26, P41-53; ACC-O2:
  O2-9, O2-20, O2-44; ACC-O2b: O2b-19, O2b-20, O2b-21; FIELD-KIT-labsched: A7-034, A7-051.
- In the field: between a graph fixed before the run and a graph that any task may grow there is a middle form: the
  graph may change only at points named beforehand. Snakemake fixes "the entire DAG of jobs upfront"; a rule
  declared a checkpoint is the exception: the input function of its dependants "is re-evaluated after the checkpoint
  has been executed (and its output files are present)" (X-247 1131). An input fed from a queue stays open until a
  sentinel: "It is required to define a finish sentinel"; then "all remaining dependent jobs" finish (X-246
  2200-2232). CWL lets a step be skipped on a condition, which "allows workflow engines to calculate data
  dependencies before the workflow starts, and thus retains the predictability of the data flow paradigm"; it rules
  out "dynamically adding or removing new steps during workflow execution" and cycles (X-256 L409-415, L434-466).
  WDL: a name from a branch not taken is None; optionals go one level deep only (X-257 8059-8249). Loops carry a
  bound, a count or a condition, and need "matching inputs and outputs" (X-245 wf:724-763); an iteration count can
  be a wildcard (X-247 1127). Functions are evaluated for each job once its values are known, nested at most 10 deep
  (X-246 96-97; X-247 1126). A job may write the description of a sub-job that is planned when reached: 1,001 of
  them after a discovery step of 45 minutes (X-243 849-915; X-253 788-837). At the open end: tasks that make tasks,
  where "the execution of tasks may start as soon as the first task is identified" (Parsl, account); "jobs can
  define further jobs during execution" (X-258 364-379); an open job that takes tasks "as long as it is open" and
  is complete only "when all tasks have been completed and the job is closed" (HyperQueue, account). The stated
  price of the fixed form: it sacrifices "the flexibility needed to dynamically change the execution path taken
  depending on the intermediate results (or errors) encountered" (X-237 20-48). Of the open form: "we must make
  scheduling decisions without full knowledge of the computation graph" (Ray, account). Of work driven by learning:
  "the workflow execution graph can potentially evolve based on internal metrics" (X-252 112-125).
- In the kit: work found while working (`TRANSFER.md` section 5 row 3), where the record has two forms: added at
  once, or held for the next round.
- Law carried: the set of places is fixed except at declared points; each point names the result it waits for and
  the rule a program runs again when that result exists; an open set has an explicit close, and complete = all done
  ∧ closed; a loop carries a bound.
- Condition carried: the points can be named before the run: yes where a job's later shape hangs on an earlier
  result that can be named (the spanning piece's result; a discovery step); no where any place may find work (the
  problem's, as `TRANSFER.md` says). With declared points the width of S2-2 and the floors of group 6 are computable
  for each segment, not for the job.
- Size carried: no text measures the difference between the three forms. To be measured: the share of places found
  during a round and at how many distinct points (`TRANSFER.md`'s test step 3).
- Group: new: when the plan is made.
- Competes with, depends on: both sides of section 5 row 3; `TRANSFER.md` group 2 point 5; S2-41; S2-8. Depends on
  S2-3.
- Opened: account only.

---

### S3a-31. Planning in rounds: plan what can be planned, end with a join, plan again with the results
- From: `ACC-O3` O3-20 (LLMCompiler l.432-439, 1014-1019, 1053-1092).
- In the field: where later tasks cannot be planned before earlier results exist, the planner plans one iteration
  and ends it with the join, which is called "(a) if the answer can be determined by gathering the outputs from
  tasks ... (b) if the answer cannot be determined in the planning phase before you execute the plans"; it is then
  called again with the results. "The Planner is limited to planning only within one iteration at a time"; "solving
  this problem with a single static graph is not feasible". Sizes: a number game run as a tree search (per round 5
  proposers, 5 evaluators, a top-5 selection, the join): 75.33 % in 83.6 s against 74.00 % in 241.2 s for the same
  search done in sequence (2.89x).
- In the kit: the round of `TRANSFER.md` group 2, point 5: the set of places is fixed when a round starts and what
  is found waits for the next.
- Law carried: a round is one plan, its pieces at once, one join; the number of rounds is the depth of what cannot
  be known beforehand.
- Condition carried: the later work truly depends on earlier results. Where it does not, S3a-29's one plan holds.
- Size carried: 2.89x at equal success, one case.
- Group: new: when the plan is made
- Competes with, depends on: S3a-16 (a plan changed during the run by a replanner, on failure); `TRANSFER.md`
  section 5, row 3.
- Opened: account only.

### S3b-31. Where the order of steps is known, the harness runs them in that order and the model only fills in arguments
- From: `ACC-AR5` AR5-1 (X-101 `src/paperqa/agents/main.py` 91 to 152; `agents/env.py` 274 to 290), AR5-2
  (`agents/main.py` 186 to 260); `ACC-AR3` AR3-15 (X-097 `tools.py` 716 to 839; `get_lit_review.py` 121 to 226).
- In the field: one system offers three kinds of agent over the same environment; the first is "No agent, just
  invoke tools in deterministic order": the model is asked for search queries, the harness runs one search per
  query, then one gathering of evidence with the original question, then one answer, and the model fills in only
  the closing call. The step cap "is not applicable" to it. The index is built once before any agent starts, "and
  then all tools won't need to rebuild it"; a reset deliberately does not build it, "as sometimes we asyncio.gather
  over this method, and our current design ... could hit race conditions because index building does not use file
  locks". In another system two kinds of outside lookup are run by the loop itself on fixed rounds, not chosen by
  the model: in the first rounds the model writes a one-line query, a few sources are fetched and each is summarised,
  and the summaries, growing over the rounds, go into every later prompt; from the second round a second lookup is
  run on the successes so far. Conditions: the fixed order allows "no revision of the search after seeing results";
  a run that produced no successful answer is marked unsure. Sizes: 3 proposed searches; 4 sources a query; the
  first lookup in rounds 0 to 4 only [all account].
- In the kit: the steps of a place whose order does not depend on what is found (gather the place's text, its
  margins and its checks; write; check) are run by the harness. A rule the kit could follow: a model request supplies
  only what a program cannot (a query, the change), and what all workers need is prepared once before any starts
  and not again during the round.
- Law carried: [mine, by R1] a fixed sequence of k steps costs at most k requests, each on a small window of its
  own, and none where a step is a program's; a loop pays its growing window at every step (S3b-29). The record reads
  another system the same way from the other side: where a model's steps come out the same every time they are a
  program (lines 1139 to 1141).
- Condition carried: met where the order is fixed. Broken where what is found changes what is done next: the
  field's own limit. The closing of preparation during a run is the record's group 2, point 5, and the field's
  reason for it is the same (two builders at once).
- Size carried: none.
- Group: new: when the plan is made. Also 2 (point 5) and 5 (point 2: the centre made of model turns is taken off
  the default path).
- Competes with, depends on: S3b-29; S2-25 (a plan fixed before the run, a greedy queue, or assignment that follows
  the run); S2-9; S3a-29. Depends on S3b-50 (the index).
- Opened: account only.

### S5a-17. A job changes the graph while it runs: a closed list of actions, the detour, the continuation
- From: C5: A5-026; C12: A6-053, A6-061; C12 added (code): A6-066 (toil-2017 lines 247 to 249; fireworks-2015
  lines 326 to 390, 726 to 937; `firework.py` `FWAction`, `apply_action`, `append_wf`).
- In the field: workflows may be "declared statically, or generated dynamically, so that jobs can define further
  jobs during execution and therefore as needed" (toil-2017 lines 247 to 249) [opened]. In the other system a task
  returns an action from a closed list: pass data to the children; change their inputs; cancel them; skip the rest
  of this job; store data; add workflows; or a detour, which inserts workflows before the original children "to
  handle an exception and implement a 'self-healing' workflow"; the authors' reason against fixed graphs: they
  "constrain the user to workflows that can be fully defined at the time of creation" (A6-053) [account].
  **Condition, in the code:** a detour may be added only while every child of the job is still waiting ("else the
  DETOUR is not well defined"); the inserted jobs inherit the job's children at their leaves (A6-066) [account].
  In production: one step adds 24 runs by its action; a fit waits for all 24; those that fail a check are submitted
  again with other parameters by rule; a known fault is repaired by a detour where by hand it was impossible "with
  tens or hundreds of thousands of molecules that involve thousands of such failures"; the store's error statistics
  "prioritize the most egregious failures"; a run longer than the wall time checkpoints and adds its own
  continuation, in place of 7 hours of a person per system (A6-061) [account]. The codes run fail about 10 % of the
  time (A6-054) [account].
- In the kit: work found while working (the record's row 3). As a rule the kit could follow: a worker returns, with
  its result, one action of a fixed list (pass a fact on, add places, insert a repair before its dependents, cancel
  them, continue itself); a program applies it, and refuses an insert once a dependent has started.
- Law carried: none in numbers. The field's condition is the law: a change to the plan is well defined only before
  anything that depends on the changed point has started.
- Condition carried: this is the side of the record's row 3 that adds at once; it gives up the cell's closure
  during a round and guards "once and only once" by states and one lock (S5a-16). Whether inserts arrive before
  dependents start depends on how early a worker knows: not known.
- Size carried: the field's failure share of about 10 % is what made repair by rule worth building there. In the
  kit the counterpart is the share of places that fail their check (the record's f).
- Group: new: when the plan is made; also 2 and 7.
- Competes with, depends on: the record's row 3; S5a-29 (a system of agents that plans only between cycles).
- Opened: toil-2017 `squeezed.txt` lines 241 to 249. The other entries rest on the account.

