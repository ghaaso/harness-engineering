# Group new: invalidation and reuse

8 blocks, from: S1 S3b S5a S5b

### S1-32. A task whose inputs can be listed without running it can be ordered beforehand; one whose inputs depend on what it reads cannot
- From: P49-29, P49-32, P49-33, P49-55, P49-59 (Mokhov, Mitchell and Peyton Jones, "Build systems à la carte",
  `kit-arch-2026-12-01/C/bsac/paper.txt` 394-951, 2152-2172, 2405-2467); P49-5 (Salsa, `t3-salsa/algorithm.md` 12,
  47-55); P51-52 (Bazel's Skyframe page, `t3-skyframe/skyframe-content.txt` 25-71); P52-28 (the audit's copy).
- In the field: a task computes one key from the values of the keys it fetches. If its fetches do not depend on any
  fetched value (applicative), its dependencies are found "without doing any of the actual work"; if they do
  (monadic: which cell is read depends on another cell's value), "This cannot be done statically": the task has to be
  run with tracking. A function "can request SkyKeys in multiple passes if it cannot tell in advance all of the nodes
  it needs". One system gives no declarations at all: a script in the user's order, each command traced for what it
  reads, later runs skipping commands whose inputs did not change; it is the one system the paper's model cannot
  express. Cycles: every system discussed is "correct only under the assumption that the given task description is
  acyclic"; loops to a fixed point are encoded as a bounded number of steps (Excel's default 100). [account]
- In the kit: a place is static if the map can list its reads before it is written, and dynamic if what it must read
  turns up while it is written. The record's closed round (group 2, point 5) is the static case.
- Law carried: static reads ⇒ the round's order and its independent sets are computable before any worker starts
  (S1-33, topological); dynamic reads ⇒ only an order found while running. A ring of places that read each other has
  no order at all: it is one piece (the record's section 9, question 5), or a bounded number of passes.
- Condition carried: whether a place is static is partly the code's (S1-15) and partly the worker's: a model's reads
  are not fixed by the place. A registered read outside the given set is the dynamic case showing itself.
- Size carried: none in the field. To be measured: the share of places whose registered reads stayed inside what the
  map listed (the record's measurement 14).
- Group: `new: invalidation and reuse`; 2 (closure); 1.
- Competes with, depends on: S1-25 is the dynamic case built on models; list (d) 5.
- Opened: `skyframe-content.txt` 42-71. The paper's sections 3.4 to 3.8: account only.

### S1-34. Redo only what depends on a change; and stop where a redone thing comes out the same
- From: P49-30, P49-31, P49-38, P49-60 (`bsac/paper.txt` 120-174, 290-294, 668-737, 896-904, 2469-2564); P49-2, P49-3
  (Salsa, `algorithm.md` 10-60); P51-54, P51-55 (`skyframe-content.txt` 88-122); P52-30 (the audit's copy).
- In the field: "A build system is minimal if it executes tasks at most once per build, and only if they transitively
  depend on inputs that changed". What is invalid after a change is "the reverse transitive closure of the set of
  changed input files"; found bottom-up from the changed inputs (best when the same target is built again) or
  top-down from the target (best when "the node graph is large, but the next build only needs a small subset").
  Early cutoff: "When it executes a task and the result is unchanged from the previous build, it is unnecessary to
  execute the dependent tasks"; the same under two other names: backdating ("even though the inputs changed, the
  output didn't") and change pruning ("the nodes that were invalidated due to a change in this node are
  'resurrected'"; a changed comment gives the same object file, so no link) (`skyframe-content.txt` 88-122 [opened]).
  It needs an equality test on results. Correctness: every non-input equals what its task computes from the final
  store, and inputs are untouched. [account, except where marked]
- In the kit: when a place lands during a job, the places to look at again are those that read it, transitively;
  and the walk stops at any place whose outward summary (S1-29) is the same as before.
- Law carried: redo(change) = reverse closure of the changed places over "reads", cut at every node whose summary is
  equal before and after. So a landed piece that changed only bodies invalidates nothing downstream; a changed
  signature invalidates its readers and no further unless their summaries change too.
- Condition carried: needs a summary that is a function of text (S1-29) and equality on it. A worker's product is
  not a function of its inputs (a model's output differs from run to run), so "redo" does not reproduce the old
  result; the cutoff compares summaries, not whole texts, for that reason.
- Size carried: one field size: with a shared cache, a compiler's build of an hour took 3 minutes for a commit that
  did not change the binaries (P49-49) [account]. Nothing for code jobs.
- Group: `new: invalidation and reuse`; 1 (it is the test of whether a margin is still true).
- Competes with, depends on: against re-running the whole check after every landing (the record's group 7, point 4
  sizes the check slots for every returning place).
- Opened: `skyframe-content.txt` 88-122.

### S1-35. What the record of a finished task must hold for it to be skipped or copied: hashes of what it read; inputs alone are not enough when tasks are not deterministic
- From: P49-39, P49-40, P49-41, P49-42, P49-43, P49-44, P49-47, P49-54, P49-56, P49-57 (`bsac/paper.txt` 232-237,
  301-371, 1087-1387, 1764-1809, 2093-2150, 2174-2364).
- In the field: four ways to decide. A dirty bit per key: the mark may over-approximate, "it is safe for it to make
  more cells dirty than necessary, but not vice versa". A verifying trace: the hash of the result and the hashes of
  the dependencies used; skip if all still match. A constructive trace: the same, with the value stored, so that it
  can be copied instead of made; several values per key are allowed "because some build tools are
  non-deterministic". A deep constructive trace: hashes of the terminal inputs only, one lookup for a whole target;
  its conditions: "Tasks must be deterministic: If the tasks are not deterministic then it is possible to violate
  correctness", and "No early cutoff"; the counter-case is a build in which a non-deterministic intermediate was
  remade with a new hash and a downstream file fetched by the deep key no longer fits it ("violates all three
  definitions of correctness"). The task's own script is a dependency (self-tracking); entries carry the version of
  the rule: "If either version changes, then it is as though the key has changed and nothing will match". A task
  with several outputs is one key for the set, and each output must resolve to the same key or the task runs twice.
  Sizes: a hash 32 bytes against a key of 4; one trace per key bounds the store by the number of keys. [account]
- In the kit: the record's group 6, point 6 ("a place whose prefix, text and joins equal those of a place already
  done ... is not run; its result is copied") is a constructive trace. The field says what its key has to be.
- Law carried: reusable(place) iff version(instruction) and the hashes of every text the earlier worker actually
  read are equal now. Keyed on the request and the base text alone (the deep form) it is sound only if every place
  between is deterministic, which a model's write is not: a copied place can then disagree with a neighbour that was
  written afresh. Over-marking as changed is safe; under-marking is not.
- Condition carried: needs the list of what a worker read (registered reads) kept with its product. A piece that
  writes several places is one key.
- Size carried: none for code jobs. Reuse saves a place's whole cost when it hits; no text gives a hit rate.
- Group: `new: invalidation and reuse`; 6 (point 6).
- Competes with, depends on: sharpens the record's group 6, point 6: list (c) 5. Depends on S1-36.
- Opened: account only.

### S1-38. Work reads an unchanging snapshot; a change makes a new revision and cancels what read the old one; inputs that rarely change are not re-examined
- From: P49-1, P49-4 (Salsa, `algorithm.md` 6-8, 62-77, `durability.md`); P49-58 (`bsac/paper.txt` 2366-2396);
  P52-60, P52-63, P52-66, P52-69, P52-72 (rust-analyzer, `architecture.md` 19-37, 136-151, 202-225, 285-292,
  377-388).
- In the field: the store "always tracks a single revision"; each set of an input increments it. A host "to which
  you can transactionally apply_change"; readers hold "an immutable snapshot". On a change the counter is bumped, and
  a computation that "notices that the counter is incremented" stops itself: "its results are now stale, and it also
  blocks modification of the inputs". Inputs carry a durability; "If a tracked function depends (transitively) only
  on high durability inputs, and you change a low durability input, then we can very easily determine that the
  tracked function result is still valid, avoiding the need to traverse the input edges one by one"; high: library
  code "that aren't actively being edited"; low: the workspace. The inputs are held as plain facts with the build
  tool and the file system kept out; the file layer gives "consistent snapshots". With file watching in place of
  polling, "a running task may become obsolete" and is cancelled and restarted; a precomputed order "cannot be easily
  adapted". Sizes: two durability levels; no numbers. [account]
- In the kit: a round's base text is a snapshot with a number; a landing makes the next number; a worker whose reads
  include something a landing changed is stale and is cancelled; text from outside the workspace (libraries,
  vendored code) is of high durability and its margins are never re-examined within a job.
- Law carried: valid(product) iff no location it read has a last-changed revision above the revision it started
  from; for a product that read only high-durability text, one comparison (the high class's last-changed revision)
  replaces the walk.
- Condition carried: met where landing is by a program on a copy (v2). The cancel is cheap only where the cancelled
  unit is small.
- Size carried: none.
- Group: `new: invalidation and reuse`; 8 (state outside the worker).
- Competes with, depends on: v2 has leases and generations for the same end (the record's section 5, row 3); this
  is the same mechanism with its two refinements (the summary cutoff of S1-34; durability classes).
- Opened: account only.

---

### S3b-28. The key of reuse: what goes into the hash, what is left out of it, and which finished work may serve
- From: `ACC-AR2` AR2-18 (X-095 `orm/nodes/caching.py` 17 to 159; `orm/nodes/process/process.py` 35 to 130;
  `orm/nodes/node.py` 843 to 940), AR2-19 (`orm/nodes/process/process.py` 41 to 112;
  `engine/processes/calcjobs/calcjob.py` 528 to 549), AR2-20 (`manage/caching.py` 148 to 204); `ACC-AR5` AR5-15
  (X-101 `src/paperqa/settings.py` 846 to 864), AR5-18 (`src/paperqa/docs.py` 156 to 435).
- In the field: the workflow engine hashes a piece of work from its class, its attributes less two lists, the hash
  of its files, the machine's id, and each input's hash under its label. Left out for a job: queue name, account,
  quality-of-service, priority, the limits of time and memory, the version; and the fields that change while it
  runs. A match is looked up among records of the same class; on a hit the attributes are copied, the files reused
  without copying, the outputs cloned, and the source noted; a job taken from the cache returns its stored exit
  status and is not run [account]. Which work may serve: "finished and sealed"; not one whose returned items are
  identities ("Matching input hashes do not guarantee the same returned node identities"); one whose containers
  still match their stored hashes ("Membership edits invalidate the root hash; older archives may have a stale
  hash"); one whose class still loads [opened]; and not one that ended with an exit code marked as barring reuse: no
  retrieved folder, out of memory, out of time, invalid account, node failure, stopped by a monitor, storing failed
  (100, 110, 120, 131, 140, 150, 160) [account]. A version declared by the job and its parser is written into a
  hashed attribute, so a changed version gives another hash [account]. Reuse is off by default and switched on per
  kind of work by patterns, the most specific pattern deciding and a tie being an error of configuration [account].
  The literature system names its stored index by a digest of every setting that changes what is stored (folder,
  embedding, parser, chunk size, overlap), so that changed settings make another index "instead of reusing a stale
  one", and keys a document by the hash of its content; a document already held is not added again [account, not
  opened].
- In the kit: the record's group 6, point 6: a place whose prefix, text and joins equal those of one already done is
  not run. A rule the kit could follow: the three lists below, kept by a program.
- Law carried: key = hash(kind of work; the inputs' hashes; every setting that changes the result; a version of the
  worker's instruction and of the check). Left out: what changes how it runs and not what it gives (slot, queue,
  limits of time and size). May serve: work that finished and is sealed, did not end on a failure of a resource or
  an early stop, and whose stored hash still equals the hash computed now.
- Condition carried: met as bookkeeping. Different at the root: the field's job is a fixed program, so an equal key
  means the same result; a model's reply differs from run to run (the record's limit for group 1), so an equal key
  gives a result that passed, not the result a new run would give. Not known: how often keys repeat within a job
  and across jobs.
- Size carried: none.
- Group: `new: invalidation and reuse` (S1's group). Also 6 (point 6).
- Competes with, depends on: S2-28; S5b-13; the record's line 1222 to 1223 (reuse keyed on command and inputs
  "cannot tell that an earlier output was changed afterwards": this code recomputes the stored hashes to tell).
  Depends on S3b-25 (a stopped job) and S3b-21 (sealed).
- Opened: `orm/nodes/process/process.py` 41 to 100.

---

### S5a-23. A finished job is not run twice: equality of the job's document
- From: C12: A6-055, A6-057; C12 added (code): A6-070 (fireworks-2015 lines 448 to 521; `dupefinder.py`,
  `launchpad.py`).
- In the field: "Two Workflows mapping to the same JSON document will produce the same result, provided that the
  jobs are themselves deterministic (the same input reliably produces the same output)"; the same holds for one
  job, and with the full output stored this gives "duplicate checking at the sub-workflow level"; where several
  users submit, "redundancies are automatically eliminated" (lines 457 to 468) [opened]. A job with a duplicate
  that has run or is running is not run; its launch data and output are copied and its actions applied (A6-055)
  [account]. In the code only a job that carries a finder is checked, at check-out, by a query and optionally a
  pairwise test that "might slow FireWorks performance somewhat" (A6-070) [account]. Kept by default: the tasks,
  parameters, input, machine, times and error traces; not kept: the versions of the code (A6-057) [account].
- In the kit: the record's group 6, point 6: a place whose prefix, text and joins equal those of a place already
  done is not run.
- Law carried: equal document, equal result, under the field's condition.
- Condition carried: "provided that the jobs are themselves deterministic" is broken: a model's output is not. What
  equality gives in the kit is weaker: a result that passed its checks exists for this exact input. What is not in
  the key (there the code's versions; here the rest of the code the checks ran against) can make the copy stale.
- Size carried: none. The share of a job's places that repeat an earlier place is not known.
- Group: `new: invalidation and reuse`; also 6.
- Competes with, depends on: S5a-34 (an update that stops where the change dies).
- Opened: fireworks-2015 lines 448 to 470. The code entry rests on the account.

### S5a-34. An update that stops where the change dies
- From: `ACC-O4`: O4-6 (plan-retro-star lines 270 to 305, 524 to 572).
- In the field: [account] after an expansion the new nodes get values; the change is carried up the path of
  ancestors and into sibling sub-trees, and "it immediately stops when the influence of the expansion vanishes".
  Siblings share one value, stored once in their parent, which allows "a O(1) delta update ... avoiding a direct
  computation which may require O(k) or O(depth(T)) summations". In the worst case an expansion touches every open
  item; in fact only those "on the current best synthesis solution".
- In the kit: when a place lands or fails, which estimates, summaries and prefixes are made again. As a rule: walk
  upward from the changed node, make each node's value again, and stop at the first node whose value does not
  change; a value shared by siblings is kept once at their parent.
- Law carried: the cost of an update is the depth of the tree at worst and constant where the change dies at once.
- Condition carried: needs values that are sums or minima over children, so that "unchanged" can be told. A
  summary written by a model has no such test of sameness other than equal text.
- Size carried: none.
- Group: `new: invalidation and reuse`; also 9 (a).
- Competes with, depends on: S5a-23; the record's group 9 (a) (summaries of changed nodes only are remade).
- Opened: account only.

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

