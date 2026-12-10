
---

## Part 2. A workflow system with a kept record, read five years apart (X-087 of 2015, X-088 of 2020), and interfaces

The same system is in the labsched accounts (the 2020 paper as X-237, with the engine's own documentation), carried by
S2 in S2-27, S2-28, S2-30, S2-33, S2-34 and S2-36. What these two accounts add: the 2015 paper, so that three choices
can be seen made and then reversed with the measured reason (polling to events, a stored table of all paths to paths
computed on demand, a row per fact to a document per entry); and the model of the record itself.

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

### S5b-13. Equal content is found by a hash that takes in the inputs' hashes; "this very item" is a random id; a faulty input is traced to everything made from it
- From: `ACC-P08` P08-41 (X-088 lines 429 to 442, 1003 to 1045, 992 to 1000); `ACC-P12` P12-30 (X-087 lines 1022 to
  1044), P12-28 (lines 948 to 1008, 1183 to 1192), P12-26 (lines 1060 to 1097, 1107 to 1177).
- In the field: "If the engine is asked to launch a calculation, it can first check in the database if a calculation
  with the exact same inputs has already been performed. In that case, the engine can simply reuse the outputs". The
  hash covers "the immutable node attributes and the file repository contents. In addition, for a calculation node the
  hashes of all its inputs are also included, such that looking for calculations with identical inputs can be done
  merely by looking at the hash of the calculation itself"; it is computed "As soon as a node is stored and it becomes
  immutable". On a hit the engine "clones the output nodes of the existing calculation and links them to the new
  calculation", which "results in the same provenance graph as if the calculation had actually been run" [account].
  Its use after a failure: "the workflow can be fixed and simply rerun from scratch: thanks to the caching mechanism,
  it will effectively continue from where it previously failed without repeating successful calculations" [opened].
  The premise: "since the inputs are identical, we already know what the outputs are going to be". It is switched on
  per kind of calculation. In 2015 a checksum of each input file was kept "to avoid to store twice the same" file.
  Identity across stores is a second key: every node gets a random id "as soon as it is locally created", since the
  running number "is not preserved when a node is transferred to a different database"; "at import time, it is only
  verified whether a node with the same UUID already exists"; "the probability that two different UUIDs generated in
  different space and time locations can be assumed to be zero". The graph used backwards: "If a pseudopotential is
  discovered to be inaccurate, one can easily find and flag all calculations that were performed with it. One can then
  easily run again all affected calculations ... since each calculation stored in AiiDA is reproducible and the
  provenance of the data is available". Sizes: none (no share of hits, no time saved). [account]
- In the kit: (1) the record's group 6, point 6: a place whose prefix, text and joins equal those of a place already
  done is not run. (2) Two keys for two questions: a content key (are the inputs equal?) and a random id (this very
  entry, across machines and sessions). (3) When a prefix, a join text or a map entry is found faulty after places
  were written from it, the ledger's links name every place made from it.
- Law carried: key(request) = hash(the request's own fixed content, the keys of all its inputs); equal keys, the stored
  result is linked and not made again; a job run again from the start then does only what failed or changed. The set
  to be done again after a fault at X is the descendants of X in the graph of makers, no more and no fewer, if every
  read was recorded. What becomes what: calculation, request; inputs, the prefix id, the place's text, the join texts,
  the model and effort; outputs, the proposal with its check results.
- Condition carried: the field's premise is broken in the kit. "since the inputs are identical, we already know what
  the outputs are going to be" does not hold for a model. A hit is then not "the result" but "a result"; reuse stands
  for a result that passed its checks, and a failed result under the same key says nothing about a second try (the
  record's group 3, point 4, counts on second tries). Met: immutability (S5b-12). Not known: how often equal keys come
  again within a job or across jobs; a program can count it on past jobs.
- Size carried: none in the field. Kit: one whole request saved per hit; the share of hits is not known.
- Group: `new: invalidation and reuse`; 6 (point 6).
- Competes with, depends on: S2-28 (reuse by a key made from content); S1-34, S1-35 (inputs alone are not enough when
  tasks are not deterministic); S1-38; S7-30; S2-16 (attempts compared by a checksum). S5b-27 (pruning by an equal
  intermediate state) meets the same broken premise.
- Opened: `P\aiida-2020\text.txt` lines 985 to 1001 (the rerun from the start).

### S5b-14. Reachability stored for every pair against reachability computed when it is asked for
- From: `ACC-P12` P12-21 (X-087 lines 602 to 649, 721 to 723, 1339 to 1361), P12-27 (lines 185 to 200, 898 to 925);
  `ACC-P08` P08-45 (X-088 lines 821 to 919), P08-42 (lines 444 to 494, 438 to 460, 500 to 531, 1228 to 1299), P08-46
  (lines 533 to 578).
- In the field: 2015: a table of all paths, "all pair of nodes ('parent' and 'child') that are connected together in
  the graph through a chain of links", "automatically updated every time a link is added, updated or removed ... by
  means of database triggers". On a new link from A to B it adds A to B, each parent of A to B, A to each child of B,
  and each parent of A to each child of B; every row keeps the three rows it was made from, so that a removed link
  does not force the table to be made again. Its expected size: "one often creates many small graphs ... This means
  that the size of the DbPath table will remain roughly linear in the number of nodes" [account]. 2020: "the typical
  size of the TC table is significant even for moderately sized provenance graphs, and quickly has an adverse effect
  on the general performance of the database. For example, a subset of just one million nodes ... has 226 million rows
  in the TC table, corresponding to 200GB on disk"; "the time needed to store a new link also increases, as the TC is
  updated with automatic triggers at each update of the links table". It was replaced by paths "computed lazily, or
  on-the-fly ..., whenever ancestors or descendants of a node are queried for", which "greatly reduces the time
  required to store new links and does not require any disk space ..., albeit at the cost of slightly slower queries":
  "the TC-TAB is faster than the TC-OTF, albeit by just a factor of two" [opened]. Law: stored, each question is
  answered in constant time and the cost moves to storage and to every insert; lazy, one walk per question.
  Conditions: "the vast majority of nodes only have a handful of ancestors and descendants and these can be reached in
  a relatively small number of hops"; "this holds for these particular topologies ... but is not necessarily the case
  for more complex graph topologies"; "Very often ... one is only interested in the neighbours directly adjacent".
  Questions are written as a small pattern to be found in the large graph, with filters on the kinds of node and link
  and on labels, and are translated for the database; the same layer serves a stateless web interface with results in
  pages. [account]
- In the kit: the map's question "what can a change at X reach" (S1-9) and the ledger's "what was made from X"
  (S5b-13). A rule the kit could follow: reachability is computed when asked, from stored direct edges; a stored table
  of all pairs is kept only where questions far outnumber changes of edges and the graph stays shallow.
- Law carried: stored: a new edge from A to B adds (1 + ancestors of A) x (1 + descendants of B) rows, and the table
  holds the sum over nodes of their descendants. Lazy: time per question follows the size of the set reached. What
  becomes what: node, a symbol of the map or an entry of the ledger; a new link, every landed change that alters who
  uses what.
- Condition carried: the field's condition (shallow, nearly separate small graphs) is met by one job's ledger (prefix,
  place, proposal, check). For the map of a code base it is broken in kind: few components, long chains through
  shared utilities. Not known: rows per node on the repository's own map; a program counts it.
- Size carried: field: 226 rows per node and about 0.9 KB a row at one million nodes (200 GB over 226 million [mine]);
  the lazy form twice as slow per question. Kit [mine]: at the field's ratio a map of 10,000 symbols would hold about
  2.3 million rows; on a graph where most nodes reach most others the count goes toward N squared, 10^8 at that size.
  The 2015 expectation ("roughly linear") and the 2020 measurement are the same authors on the same kind of graph.
- Group: `new: locating`.
- Competes with, depends on: S1-13 (ask for one answer at one point, not all answers everywhere; summaries first,
  queries after); S1-10 (summaries per procedure make each query linear); S1-14 (a cubic worst case); S7-11 (keeping
  summaries current: build again, update, or compute on need).
- Opened: `P\aiida-2020\text.txt` lines 831 to 851 and 870 to 892.

### S5b-15. Polling replaced by events: under polling one step moves per interval; one connection per machine with a least interval
- From: `ACC-P12` P12-15 (X-087 lines 319 to 361, 885 to 889), P12-16 (lines 334 to 336); `ACC-P08` P08-27 (X-088
  lines 159 to 173, 713 to 762), P08-28 (lines 764 to 788, 730 to 738), P08-29 (lines 740 to 753, 898 to 1001), P08-30
  (lines 715 to 733), P08-36 (lines 210 to 220, 947 to 951).
- In the field: 2015: a background daemon moves each calculation through states kept in the database (new, to submit,
  with the scheduler, finished or failed, with a state for each transition and a failure state for each stage);
  "Periodically, the daemon checks the remote scheduler state"; its three tasks "are run independently"; jobs on one
  machine "are grouped in order to open only one remote connection and avoid to overload the remote cluster". 2020:
  "The key change ... has been the redesign of the engine from a polling-based to an event-based paradigm". Runners
  are separate system processes under a daemon that starts them again; a broker keeps the task queue on disk, "each
  task is only sent to exactly one runner at a time and will eventually be executed", and is kept "until it is
  explicitly acknowledged"; a runner that misses the heartbeat "twice consecutively ... is considered unreachable and
  tasks assigned to it are redistributed"; the broker is answered on a thread of its own that "has no access to the
  database"; a runner runs many processes in one thread and saves a checkpoint of each. A waiting parent is told:
  state changes "are broadcast to subscribed listeners (e.g., a parent workflow waiting for all of its subworkflows to
  finish)", "without the need to periodically poll ..., which would be much more CPU-intensive and less reactive".
  Under polling "the internal logic consists of multiple steps, where only one is processed per polling interval", and
  the old engine's chains finish "in a few discontinuous jumps" [account]. Measured [opened]: 400 chains of three
  processes each on one workstation; the old engine with four tasks at a 5 s interval; the new one held to four
  workers and a 5 s least interval between connections still ends sooner; with twelve workers and no interval it
  completes "three times faster than the old one" and "in half the time required by the constrained one"; "roughly
  35 000 processes per hour"; the old engine submits "slightly faster", "because the procedure was significantly
  simpler with no communication with remote daemon workers". Connections: "new requests are funnelled within existing
  open connections"; a new one only after "a configurable minimal time interval"; the scheduler's list of jobs is
  cached with a least time between refreshes; on the local host "an interval of zero is optimal" [account].
- In the kit: a coordinating session that waits for helpers; the dispatcher's wait for requests; the platform as the
  remote machine. A rule the kit could follow: a waiter is woken by the event (a result written, a child ended), not
  by a timer; calls to a shared service with a rate limit go through one holder with a least interval.
- Law carried: under polling a chain of k internal steps takes at least k intervals beyond its work; a model session
  that polls also pays a re-read of its window at each wake (R1; the record, lines 1232 to 1233). Under events the
  delay is near zero and nothing is re-read while waiting. What becomes what: the polling interval, the wake timer of
  a waiting session; a step, one change of a place's state; two heartbeats missed, a holder silent for two intervals
  loses its claim. No counterpart needed for the broker's disk: the kit's ledger is the kept queue.
- Condition carried: met for a dispatcher that is a program (it can wait on a file event). For a model session it is
  the platform's: a session is woken only by what the platform delivers (S4a and S4b carry which events exist).
- Size carried: field: 3 times at 400 chains of three steps; 2 times from four workers at 5 s to twelve at 0 s; 35,000
  processes an hour is about 10 a second on one workstation [mine]. Kit [mine]: the kit decides fewer than ten starts
  a second (the record, lines 645 to 647), a rate one engine of this kind reaches on a workstation. A polling
  coordinator with a window of w tokens that wakes n times while it waits pays about n x w: at 100 K and 20 wakes,
  2 M tokens for waiting.
- Group: 5.
- Competes with, depends on: S2-27 (a waiting parent holds no slot and does not poll: the same paper from the labsched
  side); S2-34 (a lost worker's task returns to the queue); S2-19 (the ceiling of a central decision-maker); S2-20;
  the record's group 5, point 1.
- Opened: `P\aiida-2020\text.txt` lines 942 to 961 and 985 to 1001.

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
