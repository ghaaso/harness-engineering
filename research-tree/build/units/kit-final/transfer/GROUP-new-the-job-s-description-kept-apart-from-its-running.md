# Group new: the job's description kept apart from its running

2 blocks, from: S2 S6b

### S2-40. What is to be done is written with no word about where or how it runs; a program maps one onto the other
- From: ACC-P37: P37-1, P37-2, P37-14; ACC-C37: P37-27, P37-32, P37-33, C37-28, C37-49, C37-50; ACC-P38: P38-22,
  P38-25, P38-30, P38-31, P38-37, P38-42, P38-45; ACC-P39: P39-2, P39-3, P39-34, P39-60, P39-62, P39-63, P39-64,
  P39-65, P39-71; ACC-P41: P41-23, P41-24, P41-38, P41-40, P41-54; ACC-O2: O2-22; ACC-O2b: O2b-15;
  FIELD-KIT-labsched: A7-021, A7-022, A7-023, A7-046.
- In the field: Pegasus: the workflow is "abstract in that it uses logical names for transformations (tasks) and for
  files", "devoid of resources information"; a mapper with three catalogues (sites, programs, data) makes the
  executable form through fixed steps of refinement: reuse, site choice, clustering, replica choice, transfers,
  cleanup, engine, code; deciding which files move when is kept apart from how they are moved (X-253 453-557; X-254
  79-137). The survey's three levels: abstract; concrete, by planning; physical, by scheduling (X-250 L23).
  Nextflow: the process says what and the executor how (X-245 ov:77). Snakemake: "Scaling a workflow to a specific
  platform should only entail the modification of command line parameters. The workflow itself can remain
  untouched", with one platform to a run (X-247 432-434). CWL: two standards, one for a tool and one for a
  workflow, for "a separation of concerns between the description and execution"; the join between components is
  the command line, "an array of string arguments"; the runtime is explicit, so that "no changes to the CWL
  tool-description are needed" for distributed execution (X-256 L95-98, L290-322). Requirements against hints: a
  requirement is met or the engine "explicitly declare[s] [its] inability to execute"; a hint may be ignored (X-256
  L367-383); "A task execution never fails due to the inability of the execution engine to recognize or satisfy a
  hint"; "A hint must never be required for successful task execution"; defaults "directly defined by the WDL
  specification to encourage portability"; values given at run time "always supersede values supplied directly in
  the WDL"; inputs and outputs in one standard form under fully qualified names; a call's input may be set from
  outside only where the workflow allows it (X-257 5713-5717, 6317, 6561-6568, 7301-7305, 12468-12565). Settings
  resolve by a stated precedence, the nearest winning (X-261 176-181, 5240-5246; X-246 220-226; X-243 92-94).
  Layers: workflow, workload, task run-time, access to resources, each with its own entity; systems not designed for
  each other were joined through the one entity they share, the task, with "no refactoring" inside them (account).
  Systems with the same model at the same layers "can be interchanged", and with distinct models "are likely not
  exchangeable" (X-252 line 19); "separation of orchestration of the workflow graph from its execution" (143);
  handing a whole graph from one system to another "has proven to be less successful in practice" (X-251 line 212);
  common functions as building blocks with one service interface (224); back ends for provisioning, scheduling and
  files behind three interfaces (X-258 381-393); without a common layer "porting m workflows to n environments
  amounts to an m x n effort" (Flux, account). Sizes: the same descriptions kept "over the past 20 years" of
  machines; 23,405 workflows of 60,000 tasks each moved to other sites "all without LIGO having to change its
  workflows"; 1.5 million workflows and 1.2 billion jobs since 2013 (X-254 109-116, 305-353). A stated cost: "the
  workflow being executed looks different to the user than the workflow the user submitted", hence monitoring that
  joins the two (X-253 69-76). CWL: descriptions "contain enough information for advanced optimization without
  additional input from workflow authors" (X-256 L59-61).
- In the kit: the job's description (its places, their inputs and margins, the joins, the checks, what done means)
  against its running (which model, one request or a session, how many places to a request, the width, the number
  of attempts).
- Law carried: nothing in the description names a model, a width or a kind of worker; a mapper program adds these at
  run time from measured quantities; each item of the description is a requirement (met, or the job is refused) or
  a hint (may be ignored, never needed for success); a setting is taken from the nearest level that gives one
  (place, kind, area, job, default).
- Condition carried: a description complete enough to run anywhere. For code this is the cut with its margins and
  checks (group 1), and how far a program can write it is the question of group S1's field. The field's portability
  is across machines; the kit's counterpart is across widths, models and versions of the kit on one job, so that
  one description could be run by each.
- Size carried: none carries.
- Group: new: the job's description kept apart from its running.
- Competes with, depends on: a planner that settles borders and workers in one turn (section 5 row 11). Depends on
  S2-13, S2-28.
- Opened: account only.

### S6b-41. The recipe knows the process and the equipment knows itself: a released master, one run from one instance, parameters at three scopes
- From: FIELD-CHEMISTRY: A3-086, A3-087, A3-088, A3-089, A3-090, A3-091, A3-092, A3-093, A3-094 (K16; copadata lines
  62 to 120, 170 to 198, 245 to 346, 368 to 451, 538 to 544).
- In the field (a vendor's account of a standard): "A principal element ... is to separate the process control
  from the equipment control"; equipment loops "know how to control their own hardware" and "are not linked
  together into a process"; the recipe's phases "link to each equipment loop" and are joined "with a defined
  start sequence, process logic, and process parameters" (copadata 63 to 74). Loops are "designed to run at the
  equipment designed maximum", so "the recipe can define any process configuration, within the maximum design
  limits"; a change of process "requires no change to the equipment design. Only the recipe needs to be
  validated" (75 to 81). Phases group into operations and recipes (84 to 86). "Once the Master Recipe has been
  tested, it can be released"; "A Control Recipe is generated from a released Master Recipe. Each Control recipe
  can be executed only once, so that each production batch is traceable to this unique instance" (92 to 95), with
  "a specific execution recording" (432 to 433) and an outside identifier for the job (444 to 448). The two stay
  in step by a state model: "The states ending in 'ING' are transient states ... which request a state change";
  the equipment "carries out the necessary equipment logic" and then reports the settled state, in which the
  engine "waits ... until requested" (103 to 110). Who decides "done" can sit on either side (170 to 175).
  Parameters at three scopes: fixed at engineering; "Changeable in the Master Recipe"; "Changeable in the
  Control Recipe", for what is known only when the batch is made (186 to 198). A unit is reserved for one recipe
  while a phase of it is active, or by explicit allocation and release (335 to 346). Allowed flow elements,
  events with reactions, and manual steps stored inside the record are [account]. Sizes: none. It gives no
  account of what goes wrong when the two controls disagree [account].
- In the kit: the description of a job (which places, in what order, with what parameters) against the workers'
  own conduct (how a worker of one form does one place inside its limits). Rules it could follow: a change of
  job changes the description only, and only the description is tested again; a description per kind of job is
  tested and released, and a run is made from a released one only, once, with its own record; parameters at
  three scopes (with the worker's form; per kind of job; per run); a request for a change of state is not taken
  as the change: the dispatcher waits for the settled state to be reported; a thing two runs need is reserved
  and released by name.
- Law carried: none numeric; a structure.
- Condition carried: worker forms that hold for any job inside their limits: an assumption until a form's
  limits are measured (the pass share by kind of place, Q8).
- Size carried: none.
- Group: new: the job's description kept apart from its running (touches 2, released before use, and 8).
- Competes with, depends on: competes with a plan made anew by a model for each job (`TRANSFER.md` section 5,
  row 11, the planner's side); a neighbour of S2's block of the same group.
- Opened: copadata 62 to 120, 170 to 198, 329 to 346, 425 to 451.

