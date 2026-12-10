# Group new: one narrow interface between the parts

3 blocks, from: S3b S5a S5b

### S3b-49. Each task is a fresh environment behind a reset-and-step contract; a failure stays inside its environment; idle ones are closed
- From: `ACC-AR5` AR5-21 (X-102 `src/aviary/env.py` 45 to 159, 358 to 412), AR5-24 (`env.py` 417 to 540), AR5-25
  (`src/aviary/dataset_server.py` 35 to 277; `env_client.py` 33 to 126), AR5-31 (`src/aviary/functional.py` 13 to 85).
- In the field: "An environment is a stateful place where agents use tools and make observations. Tools are housed
  in the environment because they can interact with the environment." A reset returns the first observations and
  the tools; a step takes one action and returns "new observations, instantaneous reward for this action, a flag
  symbolizing if the episode is done, and a flag symbolizing if the episode was truncated". An environment can be
  made from a start function and a list of tools that set reward and done in the state. A dataset hands out a new
  environment per task, in batches of a set size, by split. Served over a network, each environment is kept under
  a fresh identifier with the time of its last use; an exception inside one becomes an error reply with the trace:
  "If an environment fails, we don't want to tear down the whole server"; closing untracks it even if the close
  fails; stale ones are taken out under the lock and closed outside it, "so the cleanup doesn't block other
  endpoints"; on the client's side a timeout or a bad reply becomes a message to the agent and ends the episode.
  Law: stale when `now - last_used > req.last_used`. Sizes: stale after 3,600 s by default; client time limit 300
  s, "None means no timeout, which is not a good default" [all account].
- In the kit: a place as an environment: it holds its state and its tools, and any worker can step it. A rule the
  kit could follow: a new one per place; "done" kept apart from "cut short"; a fault in one never ends the
  dispatcher; one unused for a set time is closed by a program.
- Law carried: step: action to (observations, reward, done, truncated). Stale if now - last_used > A.
- Condition carried: met by v2's state on the work. S5b-17 and S5b-18 carry the paper's side (one interface; the
  worker as a function); the code adds the containment and the reaping.
- Size carried: A = 3,600 s in the field.
- Group: new: one narrow interface between the parts. Also 8, and 5 (partitions against one failure taking the
  rest).
- Competes with, depends on: S5b-17; S5b-18; S3a-53; S5b-29 (a fault stays in its station).
- Opened: account only.

### S5a-12. One explicit schema as the single interface between layers
- From: C4: A5-009; C4 added: A6-031, A6-033, A6-044 (adam-2013 lines 210 to 243, 289 to 291; nothaft-thesis-2017
  lines 1298 to 1420, 1512 to 1603, 1705 to 1736, 3689 to 3907).
- In the field: [all account; none of these places was opened here] seven layers with a schema as the "narrow
  waist": everything above it is independent of everything below; the authors call the explicit schema "the
  greatest contribution". As it held up over four years: layers were merged in practice; an interface set too low
  lets each layer's implementation "leak through", set too high it leaves programmers unable to "meaningfully
  reason about the performance and semantics of the code"; convenience classes that cached costly values lazily
  were withdrawn because it was "very difficult to reason about when a state had been calculated"; a converter
  made of one small function per field with no shared state, so that "any two functions that independently pass
  their directed tests can be called in a chain correctly"; tying the implementation to one serialisation library
  "burned us in the long run"; an interface that made users name an indexed file "precluded us from optimizing the
  query execution".
- In the kit: the form in which the kit's parts hand work to each other (the record of a place, a proposal, a
  check's result). As a rule: one written form between parts; a part is tested alone against it.
- Law carried: none in numbers. The condition for composing parts tested alone: no shared state between them.
- Condition carried: met by choice.
- Size carried: none.
- Group: new: one narrow interface between the parts. It is the group session S5b named; S5b-17 holds the same
  statement from four other systems.
- Competes with, depends on: S5b-17.
- Opened: account only (an old-account entry: its places need opening before a choice leans on it).

### S5b-17. One narrow interface between the parts; a new part is one adapter, and the adapter is written by hand
- From: `ACC-P08` P08-7 (X-074 lines 552 to 650, 207 to 235), P08-10 (lines 759 to 878, 885 to 888), P08-34 (X-088
  lines 232 to 244, 187 to 196), P08-43 (lines 462 to 492, 1180 to 1188), P08-47 (lines 580 to 615, 682 to 693, 1208 to
  1220); `ACC-P12` P12-17 (X-087 lines 125 to 132, 363 to 402, 725 to 788), P12-29 (lines 234 to 281, 988 to 1008);
  `ACC-P13` P13-13 (X-070 lines 106 to 177, 509 to 521), P13-14 (lines 179 to 206, 562 to 572, 599 to 613), P13-16
  (lines 247 to 259, 405 to 409, 515 to 517), P13-35 (X-063 lines 67 to 104, 116 to 118, 175 to 187).
- In the field: the genome stack: "the protocol only needed to implement a single interface to be compatible with the
  rest of the stack"; "placing the schema as the narrow waist enforces a strict separation between data storage/access
  and data processing"; a schema and a binary format "seem interchangeable, they are not in practice. A schema is a
  higher level of abstraction ... and allows for data serialization techniques to be changed"; seven layers, five in
  practice; old formats are read "with modest performance degradation", not quantified; records are made to stand
  alone (one per sample and site; a site with several alternatives is split into records of two). The workflow system:
  the remote steps "are repetitive and independent of the specific simulation tool" and sit behind one interface, with
  a plugin per scheduler and per transport chosen once per machine; a plugin per code writes inputs from stored data
  and parses outputs into typed data, which "makes the outputs interoperable among different codes and allows for
  their direct reuse as inputs"; formats by hub and spoke, "each new code has the task to provide the data in an
  established format"; the front end was cut loose from two storage back ends; plugins are found at installation,
  where before they "had to be placed in the source tree ..., tightly coupling the development cycle of the core code
  and of the plugins". The laboratory software: "a central workflow manager and six independent modules", three of
  them needed for the loop; "The modularity ... decouples interdependent tasks"; the planner sees only "stochastic
  response surfaces": it gives values between 0 and 1 and gets one number back; the device modules "provide the mapping
  between the abstract response surfaces ... to the actual scientific procedures", so that the planner "can be
  agnostic about actual scientific procedures and can thus be applied to different procedures simultaneously"; "this
  programming exercise is the only manual step to the deployment, and cannot be automated"; one session is one
  configuration file, and how far a person is involved is a setting in it. The planning tool: each component a class,
  one configuration that owns the proposer and the stop set, several of each selectable, defaults filled in. Law as
  stated: with one interface a part needs one adapter "to be compatible with the rest". Sizes: 47 plugin packages for
  over 90 codes and about 80 workflows (March 2020); four schedulers and two transports (2015); five applications of
  the laboratory software "by only editing the configuration file"; four planners; five planner values laid out to
  eight positions. [account]
- In the kit: the interfaces between the dispatcher and a worker (what a request holds and what comes back), between a
  check and the sorter, between the ledger and all else. Kinds of worker (a model and effort; one request; a held
  chain) and kinds of check are the parts behind them. A rule the kit could follow: the dispatcher and the selector
  see a place as one fixed record (state, score, cost) whatever kind of worker or check stands behind it, and a new
  kind is added by one adapter to that record.
- Law carried: adapters number the kinds of worker plus the kinds of check, not their product [mine]. The price of
  the planner's abstraction: it cannot use what the interface hides (the laboratory planner gets one number a trial).
- Condition carried: met: the kit's parts are programs around requests. The field's limit carries whole: the adapter
  for a new kind "cannot be automated" (for a model: the form of its request and the parser of its answer). One number
  back loses the reason for a failure, which S5b-28 uses.
- Size carried: field: the counts above; the cost of the old path "modest", unmeasured. Kit: none computable.
- Group: new: one narrow interface between the parts.
- Competes with, depends on: S2-40 (new: the job's description kept apart from its running), the nearest group of
  another session; S1-50 (a request carries all it needs); S2-6; S5b-11.
- Opened: account only.

---

