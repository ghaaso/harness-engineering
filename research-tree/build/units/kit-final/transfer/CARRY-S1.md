# CARRY-S1. The structure of code and of work, carried into the kit's terms

Session S1 of step 3 of the kit's final-design round (Fable, effort xhigh), 10 December 2026, on the brief
`research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`. His words (`research-tree/build/KIT-FINAL-DESIGN-STATE.md` lines
7 to 21; `research-tree/build/KIT-REDO-STATE.md`, "His words for this round") outrank this file.

**Standing.** Nothing was run, built, fetched or tried. This file designs nothing, chooses nothing and judges no
design. Every size given for the kit is a derivation from a field's law, or arithmetic on a record of this
repository, and is marked [mine]; none is a result.

**What was carried.** The five new accounts of the field under `research-tree/build/units/kit-final/accounts/`:
`ACC-P49-codestruct.md` (83 entries), `ACC-P50-codestruct.md` (42), `ACC-P51-codestruct.md` (80),
`ACC-P52-codestruct.md` (111), `ACC-C50-codestruct.md` (24): 340 entries, all read whole. The old account
`kit-redo/FIELD-KIT-codestruct.md` holds no entry (10 lines), so there is no dropped mechanism of an old account to
carry. `TRANSFER.md` (the record) was read whole; its groups 1 to 10, its quantities Q1 to Q14 and its relations R1 to
R3 are used by those names.

**How each statement is known.** [account]: taken from the account entry named in the "From" line, whose reader read
the text. [opened]: I opened the plain copy at the lines given, in this session. [mine]: my own step, an inference or
arithmetic no text states. A "From" line gives the entry and the place the entry gives. Texts are under
`C:\Users\User\Documents\projects\research-runs\` unless a repository path is given.

**Words used for the kit's side.** A *place* is one unit of text to be written (a symbol, a region of a file). A
*piece* is the set of places one worker is given. The *map* is the program-made graph of the code (v2 part 1). A
*margin* is a neighbour's side given as fixed, read-only text. The *spanning piece* is the record's one piece of items
that cross borders, done first. A *round* is one closed set of places worked at once on one *base text*. The *whole
check* is the check run on the joined result.

**Two groups are new** (they are not among the ten of the record's section 3):
- `new: locating` = finding, before the work, the places a change touches (S1-9 to S1-31).
- `new: invalidation and reuse` = what must be redone, and what may be reused, after something changed (S1-32 to
  S1-38).

Contents: A independence and the cut (S1-1 to S1-8) · B locating by the code's structure (S1-9 to S1-19) · C locating
as a measured step, by rules, by history and by models (S1-20 to S1-31) · D invalidation and reuse (S1-32 to S1-38) ·
E the theory of dispatch (S1-39 to S1-42) · F several writers and large changes (S1-43 to S1-47) · G checks and
selection (S1-48 to S1-50) · lists (a) to (e).

---

## A. Independence and the cut

### S1-1. A dependence is two accesses to one location, one of them a write, in an order
- From: P52-45 (MIT 6.189 lecture 11, slide 16, `lec11.txt` 333-358); P52-80, P52-81 (CMU 15-411 lecture 20, slides
  9-14, `20-dep.txt` 102-218); P52-88 (slides 53-56, lines 641-694); P49-62 (Tip, section 2, `tip94.txt` 302-346).
- In the field: "Data dependence exists for a dynamic instance i and j iff either i or j is a write operation; i and j
  refer to the same variable; i executes before j." Three kinds: true or flow (write, then read), anti (read, then
  write), output (write, then write). Anti and output are called false: they come from the reuse of a name, not from a
  value that passes. A fourth relation is control dependence: whether j runs at all hangs on a test at i (defined by
  post-dominance). Condition: per dynamic instance. Sizes: none. [account]
- In the kit: two pieces of one round are dependent when one writes a location the other reads or writes. A location
  is a named thing of the code: a symbol's signature, a symbol's body, a file's import block, a line of a registry or
  configuration file, a schema entry.
- Law carried: with read sets R and write sets W over locations, pieces a and b are independent iff
  W(a) ∩ (R(b) ∪ W(b)) is empty and W(b) ∩ R(a) is empty [mine, from the definition]. "i executes before j" becomes
  the order the job would have had in one hand; where the request fixes none, a flow dependence has no direction until
  one is chosen, and anti and output dependences exist all the same (two pieces that both rewrite one import block).
  Control dependence becomes: a place that exists only if another place's decision goes one way. No counterpart: the
  dynamic instance (a place is written once).
- Condition carried: met where R and W of a piece can be listed from the map before it is written (S1-32). Broken
  where a worker reads what it was not given. Not knowable yet: how complete R can be for a worker that is a model,
  since what it will read is not a property of the code alone.
- Size carried: none from the field. From this repository's counts of one person's 564 past jobs: 1.7 % of files were
  written by more than one thread and 78.6 % of files were written once (C50-24; `units/kit-speed/MEASUREMENTS.md`
  line 436 [opened]): that is the output-dependence share between threads as the work was then cut. Flow and anti
  shares were not counted: "the read and write sets of pieces" are "not counted anywhere" (C50-24) [account].
- Group: 1.
- Competes with, depends on: needs S1-32 (which reads are known beforehand) and S1-24 (which locations a kind of
  change writes). The record's group 1 states the unit as "a piece all of whose inputs are fixed before it starts";
  this entry gives the test on two sets that says whether that holds.
- Opened: `MEASUREMENTS.md` lines 433-437. The field's definitions: account only (their reader copied them from the
  slides as pictures).

### S1-2. With no dependence carried between iterations, all iterations run at once (the DoAll loop)
- From: P49-6, P49-7 (Stanford CS243 lecture 9, slides 6-10 and 29, `L9.txt` 57-149, 505-510); P52-41, P52-42,
  P52-43, P52-44, P52-46 (MIT slides 3-23, `lec11.txt` 32-490); P52-79, P52-96 (CMU slides 3-8 and 75).
- In the field: a dependence is loop-carried "if it crosses iteration boundaries"; "DoAll loops: loops without
  loop-carried dependences"; "If there are no loop carried dependences → parallelizable". Iterations go to processors
  in contiguous blocks, Iters = ceiling(N/NUMPROC), processor P running P*Iters to MIN((P+1)*Iters, N), with a barrier
  before and after. Loops are chosen because the time is there ("90% of the execution time in 10% of the code") and
  because the number of iterations is "usually much larger than the number of processors". Condition: loops normalised
  to step 1; the lecture's goal is direct parallelisation "without loop transformations". [account]
- In the kit: the set of places of a job between which no dependence runs (S1-1) is one DoAll: every place at once,
  one barrier. The loop is the repeated edit: one change made at N sites.
- Law carried: no place-to-place dependence in the set → the whole set in parallel; hand-out in blocks of
  ceiling(N/p) for p slots; one barrier per set. Iteration → place; processor → slot (Q1, bounded by R3's rate of
  tokens); barrier → the whole check or the landing. No counterpart: the index space; places are not numbered by an
  affine index, so independence comes from the map (S1-9 to S1-11), not from subscripts.
- Condition carried: met for a job that is one repeated edit over sites that do not read each other (S1-45). Broken
  for a job of a few unlike places: one-file jobs were 191 of 564 and the median job had 3 files (C50-24;
  `MEASUREMENTS.md` lines 409, 437 [opened]). Not knowable yet: the share of a job's places that lie in such sets (the
  record's Q12 seen from its other side).
- Size carried: block size ceiling(N/p): 100 sites on 8 slots gives 13 [mine]. The field's "90 % in 10 %" is about
  running programs and is not carried.
- Group: 1.
- Competes with, depends on: one block per slot (this entry) against more pieces than slots (the record's group 1:
  twice the slots) and against splitting only on demand (S1-41); see list (d) 1. Needs S1-3.
- Opened: account only.

### S1-3. Analysis proves independence, never dependence; outside its domain the question is undecidable; one miss spoils the set
- From: P49-8 (CS243 slides 14-15, `L9.txt` 209-266); P49-14 (slide 28, lines 482-503); P52-38 (the audit's
  second-hand copy of the same slides); C50-12 (the learning file D 4.2, through LANE-C lines 384-385, 75-81).
- In the field: only loop bounds and array indexes that are affine in the loop variables are analysed; "Equate each
  dimension of array access; ignore non-affine ones - No solution [→] No data dependence - Solution [→] there may be a
  dependence" (`L9.txt` 231-233 [opened]; the arrows are lost in the copy). Outside the domain: "Memory Disambiguation
  is Undecidable at Compile Time" (lines 209-218 [opened]). Earlier tests could "prove independence but not
  dependence". From the parallelising compiler's record: "A single missed dependence renders loop not parallelizable -
  E.g. a random number generator - Ask users for help on unresolved dependences" (lines 499-502 [opened]). From the
  data texts: "You can check if an FD is violated by an instance, but you can't prove a FD using just an instance"
  (`docs/program/learning/MECHANISMS-DATA.md` lines 135-136 [opened]).
- In the kit: a rule for what the map may assert. It may say "these two pieces are independent" only where a program
  proves it inside a domain it decides (names resolved by syntax and types). Everywhere else the answer is "may
  depend". History and past jobs can show a claimed independence false; they cannot show it true.
- Law carried: answer ∈ {independent (proved), may depend}; never "depends" as a proof and never "independent" from
  data. One place of unknown reads in a set makes the set not a DoAll. The field's last resort ("ask users") becomes a
  question at the gate, or a model turn on that one pair.
- Condition carried: met for statically resolved names in typed code. Broken for names built at run time, reflection,
  configuration and generated code (S1-15, S1-24). Not knowable yet: the share of a real job's pairs that fall outside
  the decided domain.
- Size carried: none in the field beyond the Illinois set (13 programs, 50,000 lines, parallelised by hand) [account].
  In the kit, to be measured: pairs of places proved independent over all pairs of a job (list (e) 2).
- Group: 1 (it is the condition under the record's section 5, row 11).
- Competes with, depends on: a locator that ranks by likelihood (S1-30, S1-31) gives the opposite kind of answer
  (likely touched, nothing proved); the two are not interchangeable: list (d) 2.
- Opened: `L9.txt` 205-316 and 437-503; `MECHANISMS-DATA.md` 134-138.

### S1-4. Many small questions: cheap exact tests first, results remembered, a dear general solver behind
- From: P49-9, P49-10, P49-11 (CS243 slides 8, 12-13, 16-21, `L9.txt` 84-108, 171-206, 247-394); P52-47 (MIT slides
  24-34); P52-88, P52-89, P52-90, P52-91, P52-92, P52-93, P52-94, P52-95 (CMU slides 53-74, `20-dep.txt` 641-918).
- In the field: whether two accesses meet is the existence of integers inside the loop bounds with equal subscripts:
  "Equivalent to integer linear programming", "NP-complete" (`L9.txt` 278-283 [opened]); 2n variables and m equations;
  2*n problems for a nest of depth n. Dependence analysis is "Typically solving many tiny, repeated problems", for
  which general packages are "Inappropriate"; so: "Use memoization to remember the results of tests performed"; "Apply
  a series of relatively simple tests"; "Backed up by a more expensive algorithm" (lines 300-316 [opened]). The
  ladder: subscripts sorted into separable and coupled, and by the number of indexes (ZIV, SIV, MIV); ZIV ("If
  (e1-e2)!=0 No Dependence exists"); strong SIV (d = (c1 − c2)/a, dependence iff |d| ≤ U − L); GCD (no bounds used);
  Banerjee (bounds); Delta (coupled pairs); Omega (exact, by ILP); "Continue until prove independence". Condition:
  "In practice, we rarely need Fourier-Motzkin Elimination, and never have to split the problem"; coupled subscripts
  "can cause imprecision". A conservative test is "Never incorrect, may be less than optimal". [account, except where
  marked]
- In the kit: the question "do these two pieces meet" asked for every pair of a job is the same shape: very many
  small questions, most of them answered by a trivial test. A ladder for the kit, cheapest first: different files with
  no symbol in common; no path between them in the map (S1-11); no matched-call path (S1-10); a model turn or the
  owner for what is left.
- Law carried: stop at the first proof of independence; remember each answered pair under a key made of the two
  places' content; the dear step is reached rarely. No counterpart: the tests themselves (subscripts, greatest common
  divisors, loop bounds); only the order of the ladder and its stopping rule carry.
- Condition carried: the rungs must be conservative, each one "never incorrect". Met for rungs made of reachability
  over a map that over-reports (S1-11). Broken if a rung is a guess (a ranker's score). Not knowable yet: how rarely
  the last rung is reached on real jobs.
- Size carried: pairs to test for N places: N(N−1)/2, 4,950 for 100 places [mine]; with remembered answers a pair is
  paid once per state of the two places. The field's "rarely" has no number.
- Group: 1; the remembering is `new: invalidation and reuse` (S1-35).
- Competes with, depends on: depends on S1-11 and S1-10 for its rungs. Same form as the record's group 3 ("cheap
  checks in order") applied to the cut, not to the product.
- Opened: `L9.txt` 205-316.

### S1-5. A false dependence is removed, not obeyed: private copies, and reductions joined after the barrier
- From: P49-12 (CS243 slides 23-26, `L9.txt` 395-479); P52-48, P52-49, P52-50, P52-51 (MIT slides 37-43,
  `lec11.txt` 712-841).
- In the field: a temporary written before it is read in every iteration carries only anti and output dependences;
  they are removed by giving each iteration its own copy (privatization), with "a final assignment to maintain the
  correct value after the loop nest". An accumulation (X = X + A[i]) carries a true dependence and is still run in
  parallel as a reduction: one partial result per processor, combined after a barrier by one processor. Conditions of
  a reduction: "Only associative operations" and "The result is never used within the loop". An induction variable
  made by strength reduction is rewritten "as a function of the loop variable". Array privatization needs value
  analysis, not only location analysis. Limit: privatization "does not remove a true dependence". [account]
- In the kit: places that meet only at a shared accumulating location (a registry of handlers, an export list, a
  changelog, a list of routes, a test index) are in a reduction: each piece returns its own entries and a program
  appends them after the round. Places that meet only at a scratch name are privatized: each piece gets its own name.
- Law carried: an output or anti dependence on a location whose final content is an order-free combination of the
  pieces' contributions is removed by (private part per piece) + (one combining step by a program after the barrier).
  The two conditions carry as they stand: the combining operation is associative (set union, append where order does
  not matter), and no piece reads the combined result during the round. Processor 0's summing → the landing program.
- Condition carried: met for registries and lists. Broken where a piece must read the whole list to decide its own
  entry (a unique number, an ordering by priority): then the dependence is true. Not knowable yet: how many of a
  job's shared locations are of the reducible kind.
- Size carried: none in the field. The record's group 1 holds the same device from another field (C1: a figure that
  needs the whole sample gathered per region as a small table and merged, "producing identical results"); here it
  comes with its two conditions.
- Group: 1.
- Competes with, depends on: competes with the record's spanning piece for the same locations: a shared list can go
  into the spanning piece (done first, by one hand) or be reduced (done last, by a program): list (d) 3.
- Opened: account only.

### S1-6. Any order is legal that keeps every dependence pointing forward; what is free at once is a front
- From: P52-82, P52-83, P52-84, P52-85, P52-86, P52-87 (CMU slides 15-47, `20-dep.txt` 221-638); P52-53 (MIT slides
  46-47, loop skewing); P49-65 (Tip 3.1.3, `tip94.txt` 562-645, for the same rule on statements).
- In the field: the distance vector d = It − Is of a dependence; a dependence vector is plausible iff it is
  lexicographically non-negative; a transformation T of the visiting order is legal iff T d stays lexicographically
  positive for every d: "The new visit order must respect the dependence partial order!" Interchange, reversal and
  skewing are the matrices [[0,1],[1,0]], diag(−1 at i), [[1,0],[1,1]]. Skewing turns a nest with dependences in both
  dimensions into one whose inner loop over an anti-diagonal is parallel (a wavefront, 2*N−3 outer steps). On
  statements: "the partial ordering of the vertices induced by the dependence edges must be obeyed so as to preserve
  the semantics". Condition: holds for distance vectors. [account]
- In the kit: the order in which places are written and landed is free up to the partial order the dependences give;
  the places with no unfinished predecessor form the front that can be worked at once (the layers of S1-39).
- Law carried: an order is legal iff no place is written before a place it truly depends on (flow); anti and output
  dependences are first removed where S1-5 allows. No counterpart: the vectors and the matrices (places have no
  iteration space); the legality rule alone carries.
- Condition carried: met where the true dependences between places are known beforehand. Broken where they are found
  while writing (S1-25). Not knowable yet: the depth of the partial order on real jobs (the record's Q12).
- Size carried: none.
- Group: 1.
- Competes with, depends on: the record's section 5, row 6 (how passed places are joined: batches, pairs, any order):
  "any order" is this rule for places with no path between them.
- Opened: account only.

### S1-7. Parallelism is taken at the outermost level that is independent; taken too fine it slows the work
- From: P49-13 (CS243 slides 25-26, `L9.txt` 437-472); P52-54 (MIT slides 48-50); P52-52 (MIT slides 44-45);
  C50-24 (this repository's counts of past jobs, through LANE-C).
- In the field: the speed of a parallelised program is bounded by its serial part ("Suppose 90% of a program is
  parallelized, what is the limit of the parallelism speed up?"), by synchronisation ("DoAll loops have 'barriers';
  processors wait for all iterations to finish") and by communication ("Movement of dependent data across
  processors"); on the 2D FFT ("> 1000 lines of code", "Multiple levels of calls"): "Parallelizing innermost loops
  will slow down the program!", "Outermost loop parallelized", "Requires interprocedural parallelization!"
  (`L9.txt` 437-472 [opened]). The rule: "Don't parallelize if the amount of work within the loop is too small or
  Transform into outer-loop parallelism". The cost of finding the outer level: a call inside a loop makes it
  unparallelisable unless the analysis crosses the call; analysing the callee on each trace is "Possibly exponential",
  once only gives the "unrealizable path problem", inlining brings "Large code bloat". [account]
- In the kit: a piece is the largest unit that is independent of its siblings (a feature's files, a module), not the
  smallest (a line, a function body), because every worker start and every barrier has a cost; and seeing that a large
  unit is independent needs the map to cross calls (S1-10).
- Law carried: time with p slots ≥ serial share + (parallel share)/p + (starts × start cost) + (barriers × wait).
  With 90 % parallel the limit is 10-fold at any p (Amdahl; the slide leaves it as a question) [mine]. Start cost →
  the tokens and seconds to bring a worker to its first write; barrier → a check that waits for the last piece.
- Condition carried: the kit meets "start cost is not negligible": a helper's first write came after a median 209 s
  (`MEASUREMENTS.md` line 214 [opened]; 13 turns, 78 % of it model time, C50-24 [account]). The threshold for "too
  small" is not given by the field.
- Size carried: from the counts: the largest piece of a past job was 2.1 times the mean piece in median and held 28 %
  of the work after the front in median, 21 % pooled (`MEASUREMENTS.md` line 436 [opened]); by the bound above a job
  whose largest indivisible piece is 21 % of its work cannot go faster than 4.8-fold whatever the width [mine].
- Group: 1 and 7 (the size of a piece).
- Competes with, depends on: the record's group 1 (piece size "has an optimum"; pieces far more than workers) and
  group 7 (size from a measured order); S1-41 gives a rule that needs no size. Three rules for one place: list (d) 1.
- Opened: `L9.txt` 437-503; `MEASUREMENTS.md` lines 214, 436.

### S1-8. For every read, who wrote it last: the same worker, another worker, or no one
- From: P52-56, P52-57, P52-58, P52-59 (MIT slides 59-67, `lec11.txt` 1087-1233; read by their reader as pictures).
- In the field: where memory is not shared, communication has to be identified. Location-centric: which locations
  written by one processor are used by another. Value-centric: "Who did the last write on the location read? Same
  processor → just read the local copy; Different processor → get the value from the writer; No one → Get the value
  from the original array". A last-write tree maps each read iteration to the write that made its value, or to ⊥ (no
  writer in the loop). The communication set is the part of that relation where sender and receiver differ; send and
  receive loops are generated from it. Named optimisations: eliminating redundant communication, aggregation,
  multi-cast identification. Sizes: none. [account]
- In the kit: workers share no memory during a round, so the kit is the distributed case. For each location a piece
  reads, the last writer in the job's order is: the piece itself (its own text); another piece of the round (that
  piece's product has to reach it, so the two are ordered or joined); no one (the base text is right).
- Law carried: a margin cut from the base text is valid exactly for the reads whose last writer is "no one". A read
  whose last writer is another piece of the same round is a flow dependence (S1-1) and the base text is the wrong
  value for it. Multi-cast → one text needed by many pieces sent once (the shared prefix, the record's group 6);
  aggregation → the items one piece needs from another sent together.
- Condition carried: needs W of every piece before the round (S1-24, S1-32). Met where a program lists the places a
  job writes. Broken where a piece's writes are found only while it works (S1-25).
- Size carried: none in the field. For the kit, countable from one job's plan: reads by last writer in three classes;
  the share in the second class is the share of margins that the base text cannot supply [mine].
- Group: 1 (the margin) and 6 (the text sent once).
- Competes with, depends on: sharpens the record's group 1, point 1 ("for each border the neighbour's side as fixed,
  read-only text"): list (c) 2. The record's B4 (a description of the neighbour's *finished* change) is the second
  class served after the fact.
- Opened: account only.

---

## B. Locating by the code's structure

### S1-9. What a change at a place can affect is a forward slice; what a place needs is a backward slice; both are reachability in a dependence graph
- From: P49-61, P49-62, P49-63, P49-64, P49-65, P49-72 (Tip, sections 1 to 3.1 and 3.6, `tip94.txt` 19-645,
  1288-1591); P50-8 (Reps TR1386, s.4.2, lines 676-704); P51-21 (Reps, author version, s.3.2, lines 555-685); P51-77,
  P51-78, P51-79 (York EECS 4313 module 11, slides SL-2 to SL-14); P52-16 (impact-analysis lecture, section 3.2,
  `lecture4.txt` 97-100).
- In the field: a slice is "the parts of a program that potentially a[ff]ect the values computed at some point of
  interest"; a forward slice is "all statements and control predicates dependent on the slicing criterion". In a
  program dependence graph (statements and predicates as nodes; flow and control dependences as edges) "the slice
  w.r.t. v consists of all vertices from which v is reachable". Three ways of computing it (Weiser's iterated
  data-flow equations, the information-flow relations of Bergeretti and Carré, the graph) have intraprocedural
  accuracy that "is essentially the same"; the graph is "especially useful if several slices of the same program are
  required". A static slice is computed "without making assumptions regarding a program's input". Limits: "At least
  one slice exists for any criterion: the program itself"; finding the smallest is undecidable; in the survey's own
  examples "the static slice ... consists of the entire program". From the lecture: for one input only one of three
  assignments runs, yet the static slice holds all three (`lecture4.txt` line 100 [opened]). Sizes: graph
  construction O(e × n); one slice "in linear time, O(V + E)"; flow edges can reach E = O(V²). [account]
- In the kit: the forward slice from the places a job will write is the over-reported set of places that may have to
  change or be re-checked (the candidate set of S1-20). The backward slice from a place is what its worker may need to
  see (the source of its margins). Both are walks over the map.
- Law carried: affected(W) = all nodes reachable forward from W along flow and control edges; needs(p) = all nodes
  from which p is reachable. Statement → place; edge → a map edge (calls, uses, defines, overrides, imports). It is a
  superset by construction, and the superset can be everything.
- Condition carried: the field's graph has a node per statement and flow edges from reaching definitions. A map
  with one node per symbol and edges from syntax breaks that: it has no flow edges inside a body and no control
  dependence, so its slices are coarser. Whether the kit's map is fine enough is a fact of how it is built, not known
  from the record ("the map from syntax, over-reporting", the record's section 7).
- Size carried: the cost carries: one walk is linear in the map. The size of the result does not: no text gives the
  typical share of a program in a slice. To be measured: |affected(W)| over the map's size per job (the "change rate"
  of S1-20); it settles the record's section 9, question 2.
- Group: `new: locating`; it feeds group 1 (the cut) and group 9 (a) (what a worker is given to see).
- Competes with, depends on: S1-10 makes it precise across calls; S1-11 and S1-12 make it cheaper or smaller; S1-16
  replaces "may" by "did, on this run". The record's section 9, question 1, is this entry's condition.
- Opened: `lecture4.txt` 87-100. Tip and Reps: account only (two readers, two copies of Reps, the same law).

### S1-10. Across calls, only paths whose returns match their calls count; summaries per procedure make each query linear
- From: P49-66, P49-67, P49-68 (Tip 3.2, `tip94.txt` 647-979); P50-1, P50-2, P50-3, P50-4, P50-6, P50-9, P50-14
  (Reps TR1386, lines 142-411, 706-818, 1534-1572); P51-17, P51-19, P51-21, P51-23, P51-25 (Reps, author version).
- In the field: a slicer that follows every edge across calls enters a procedure from one caller and leaves into
  another (the "calling context" problem) and over-includes: in the survey's two-procedure example "the slice consists
  of the entire program". Remedy: label the call edge of call site i "(i" and its return edge ")i"; a path counts only
  if its word is in a context-free language (matched → matched matched | (i matched )i | e | ε; realizable → matched
  realizable | (i realizable | ε). "some realizable paths may also be infeasible execution paths, [but] none of the
  non-realizable paths are feasible". The practical form: one exhaustive stage computes summary edges (which output of
  a call depends on which input), after which each slice is a two-pass walk. Sizes: general CFL-reachability "cubic in
  the number of nodes"; at most CallSites × Params² summary edges, found in O((P × E × Params) + (CallSites ×
  Params³)); each slice then O((P × E) + (CallSites × Params²)), linear in the augmented graph; the Wisconsin tool
  sliced C programs "as large as 51,000 lines". Conditions: every procedure reachable from main; aliases resolved
  first; where source is missing, "Worst-case assumptions have to be made". [account]
- In the kit: a walk of the map that passes through a shared helper must not leave it into callers it did not come
  from. Without that, any widely used helper joins every pair of its callers and the forward slice of S1-9 swells
  toward the whole code.
- Law carried: affected_matched(W) ⊆ affected_plain(W), and both hold every truly affected place [mine, from the
  quoted property]. The summary of a procedure (which of its outputs depend on which of its inputs) is the unit
  computed once per version of the code and reused by every query: P → symbols, E → edges inside one symbol, Params →
  parameters and globals of a symbol, CallSites → call edges of the map.
- Condition carried: needs call sites told apart and parameters told apart in the map: a map that only says "A calls
  B" cannot do it. Broken for calls through values (callbacks, dynamic dispatch) unless resolved (S1-15).
- Size carried: for a map of 2,000 symbols, 20,000 call sites, 5 parameters, 50 inner edges: about 0.5 M summary edges
  at most and of the order of 3 M steps to find them, then about 0.6 M steps a query [mine, from the bounds, constants
  taken as 1]. A program's seconds, no tokens. The field's 51,000 lines is the one size at which it is known to have
  worked.
- Group: `new: locating`.
- Competes with, depends on: against S1-11 (plain reachability: cheaper, larger). Feeds S1-4's ladder as a rung.
- Opened: account only (P50 and P51 read two copies of Reps independently and give the same grammar and bounds).

### S1-11. Dropping a constraint gives a faster answer that is still safe: every coarser analysis is a superset
- From: P50-15, P50-11 (Reps TR1386, lines 79-90, 773-781, 1039-1064); P51-18 (author version, lines 72-77, 641-650);
  P52-14 (lecture, section 3.1, `lecture4.txt` 87-93); P52-10, P52-11 (section 2.2-2.3, lines 70-82).
- In the field: "a CFL-reachability problem can be solved in an approximate fashion by treating it as an ordinary
  reachability problem ... an approximate (but safe) solution, via a method that is asymptotically faster": linear
  against cubic. A flow-insensitive analysis "assumes that any statement can be executed immediately after any other
  statement". On the call graph: "some change in p has the potential to impact changes in all nodes reachable from p";
  its faults: it ignores "the dynamic aspects", cannot tell "the conditions that cause impacts of changes to
  propagate", and "captures no information flowing via returns" (`lecture4.txt` 91-93 [opened]). On any graph of
  artifacts: the reachability matrix "has the risk of over-estimating" (line 82 [opened]); in(i) and out(i) count the
  nodes with a direct impact on i and likely to be modified with i.
- In the kit: a ladder of maps for the same question, each a superset of the next: same file; reachable over any
  edge; reachable over matched calls; reachable over flow edges.
- Law carried: coarser ⊇ finer ⊇ truth, with cost falling as precision falls; so a coarse rung can prove "not
  affected" and can never prove "affected" (S1-3).
- Condition carried: holds only while every rung over-reports. One limit carries as a fault, not as slack: a call
  graph alone misses impact that flows back through a return value, so "reachable from p over call edges" is not a
  superset unless callers are followed too [mine, from lines 91-93].
- Size carried: none. out(i) per place is countable from the map.
- Group: `new: locating`.
- Competes with, depends on: with S1-10 (precision) and S1-12 (cutting the over-report by a guess).
- Opened: `lecture4.txt` 70-93.

### S1-12. The over-report is cut by distance, by step-by-step confirmation, or by how often things change; each cut trades recall
- From: P52-12, P52-13, P52-27 (lecture, sections 2.3 and 5.2, `lecture4.txt` 83-86, 443-446); P51-62 (Software
  Engineering at Google ch. 22, `ch22.txt` line 107).
- In the field: "SLOs which are farther than a threshold distance from SLO i are considered not to be impacted"
  (distance = path length; the example's is 2; no threshold is given). Or the set is built incrementally: "only SLOs
  that are actually impacted by the change request are put in the CIS", recursively (lines 84-86 [opened]). Or the
  suggestions are pruned to the frequently changed (a Zipf law: "a small number of entities tend to change
  frequently") or the recently changed, to a threshold. A direction without a number: "the farther away in the
  dependency graph a test is from the impacted files, the more unlikely a failure is to have been caused by the
  change itself". [account, except where marked]
- In the kit: the opening rule of the record's group 9 (a) ("opens a node ... when the chance that the worker needs
  its inside passes a set share") is this pruning; the field gives its three forms and no threshold.
- Law carried: kept(W) = {x in affected(W) : distance(x, W) ≤ k}, or the fixpoint of "confirm, then follow", or the
  top t by frequency or recency. Each lowers the false-positive set and raises the discovered set of S1-20.
- Condition carried: the incremental form needs something that says "actually impacted" at each step: in the field a
  person; in the kit a model turn or a rule by kind of change (S1-24). The distance form needs distance counted along
  the map's edges (the record's group 9 (a) already says so).
- Size carried: none: no threshold in any text. To be measured: misses against k (list (e) 4).
- Group: `new: locating`; 9 (a).
- Competes with, depends on: against S1-3: a pruned set is no longer a superset, so nothing pruned is proved
  independent: list (d) 2.
- Opened: `lecture4.txt` 83-86.

### S1-13. Ask for one answer at one point, not all answers everywhere; summaries first, queries after
- From: P50-13, P50-18, P50-5 (Reps TR1386, lines 91-99, 368-411, 1469-1532, 1586-1641); P51-24, P51-27, P51-28
  (author version, lines 923-989, 1032-1089); P50-14, P51-25 (the hybrid scheme).
- In the field: an exhaustive analysis gives every point its whole set of facts; a demand analysis decides one fact at
  one point, and "focuses on the nodes that reach the specific target(s)". Reasons given: narrowing to points and to
  facts of interest; and "sidestepping incremental updating": "each demand would be solved using the current program,
  so the answer would be up-to-date". Stated as rules of a database, the demand form comes "essentially for free" from
  the exhaustive one. Sizes: on 38 C programs of 300 to 6,000 lines, with a value demanded for every use of a scalar
  integer variable, the demand algorithm was faster "by a factor ranging from 1.14 to about 6". Conditions: it wins
  "when only a small number of demands are made, or when most demands are answered yes"; no asymptotic gain is known.
  The hybrid: an exhaustive stage (summary edges), then demands answered in linear time. [account]
- In the kit: per job, compute the affected set for that job's places only, on the code as it is now; per version of
  the code, compute the summaries once.
- Law carried: cost(job) = cost(queries from the job's places) on top of cost(summaries, once per version). Demand
  → a job's places; exhaustive stage → the map's summaries; "sidestepping incremental updating" → no stored affected
  sets to keep true while the code changes.
- Condition carried: met: a job asks about few places against the code's many. Unknown: how many versions of the
  code a set of summaries survives during a round in which pieces land (S1-34 gives the test).
- Size carried: the field's 1.14 to 6 is for dataflow facts on small C programs and is not carried as a figure.
- Group: `new: locating`.
- Competes with, depends on: depends on S1-10. Competes with a map recomputed whole after every landing.
- Opened: account only (two readers agree on the figures).

### S1-14. The precise locating computation does not parallelise well and has a cubic worst case
- From: P50-16, P50-17, P50-20, P50-21 (Reps TR1386, lines 100-131, 1678-1718, 1761-1822); P51-26 (author version,
  lines 89-104).
- In the field: "Interprocedural slicing is log-space complete for P"; so "unless P = NC, there do not exist
  algorithms ... in which (i) the number of processors is bounded by a polynomial in the input size, and (ii) the
  running time is bounded by a polynomial in the log of the input size". Several of these problems are O(n³) with no
  sub-cubic method known, and "the real source of the O(n³) bottleneck is that a CFL-reachability problem needs to be
  solved". Older whole-function methods "can take exponential time in the worst case". Condition: P ≠ NC; "believed
  not to be efficiently parallelizable". [account]
- In the kit: precise locating across calls is a step that many workers do not shorten. It belongs to the serial
  share s of the record's group 1, with the spanning piece, the whole check and the hand-back.
- Law carried: s ≥ time(locating)/time(job) whatever the width. A program's time, not a model's.
- Condition carried: the limit is the problem's (method part 3 of the record: only the problem's limits refute).
  Whether it binds depends on the map's size: at the sizes of S1-10's illustration it is seconds [mine].
- Size carried: cubic in the map's nodes at worst; structure brings it to the bounds of S1-10.
- Group: 1 (the size of s) and `new: locating`.
- Competes with, depends on: none wants its place; it is a floor under S1-9 to S1-13.
- Opened: account only.

### S1-15. Where a name cannot be resolved the analysis must assume the worst; "does this change escape" is a dataflow question that loses precision at aliases
- From: P49-70 (Tip 3.4, `tip94.txt` 1174-1259, 1564-1574); P50-7, P50-12 (Reps TR1386, lines 423-674, 1066-1467);
  P51-20 (author version, lines 314-553); P50-27 (CodePlan, section 6, `codeplan/paper.txt` 1542-1570).
- In the field: with pointers and arrays a definition and a use stand in one of three relations: complete
  intersection, partial intersection, or "maybe" (not decidable statically: a[i] against a[j], a dereference), and the
  search "makes worst-case assumptions in the case of Maybe Intersections". Lyle's rule: any update of an array
  element is an update and a use of the whole array. A points-to analysis gives "a superset" of what each pointer may
  point to, used as a first step. A dataflow question with finitely many facts and distributive functions is solved
  exactly as reachability in a graph with D+1 nodes per program point, in O(E D³); but "Expressing a problem so that
  it falls within the IFDS framework may, in some cases, involve a loss of precision", for example aliasing. From the
  system built on models: static analysis is rich "in statically typed languages like C# and Java"; in "Python
  (without type hints) or JavaScript" it "can be more challenging"; not handled at all: "data flow dependencies,
  complex dynamic dispatching (via virtual functions and dynamic castings), algorithmic dependencies (e.g., when input
  lists are expected to be sorted), and various execution dependencies"; nor "configuration files, metadata files,
  project setting files, external dependencies" (`codeplan/paper.txt` 1542-1570 [opened]).
- In the kit: this is how sure v2's "stays inside its body or escapes" (D98) can be. "Escapes" is a dataflow fact of
  the solvable kind where objects and calls are resolved, and a forced "maybe" where they are not.
- Law carried: escapes(change) ∈ {no (proved), maybe}; maybe ⇒ treated as yes. A whole container (a dictionary of
  handlers, a module's namespace) counts as written and read by any piece that touches one element, unless elements
  are told apart.
- Condition carried: met on typed code with direct calls. Broken, by the texts' own lists, on dynamic dispatch,
  names from strings, data-shape assumptions, threads, and every file that is not code. This answers the record's
  section 9, questions 1 and 3, in kind: the invisible links are named; how often they occur is not.
- Size carried: none in any text read. To be measured per repository: the share of call edges and of changed places
  that fall in "maybe" (list (e) 3).
- Group: `new: locating`; 1 (it sizes the spanning piece: every "maybe" goes there or into a check).
- Competes with, depends on: S1-30 (history) and S1-16 (execution) see some links this cannot; they prove nothing.
- Opened: `codeplan/paper.txt` 1542-1582.

### S1-16. Run it and record: what one execution touched is exact for that execution and for nothing else
- From: P49-73, P49-74, P49-75, P49-76, P49-77 (Tip, section 4, `tip94.txt` 1617-2477); P52-8, P52-15, P52-17
  (lecture, sections 2.1, 3.1, 3.2, `lecture4.txt` 69, 94-100).
- In the field: a dynamic slice "relies on some speci[fi]c test case": in the lecture's example 3 nodes against the
  static slice's 6 (line 100 [opened]). Software reconnaissance: "(i) execute the program once with a feature and
  once without the feature; (ii) mark portions of the source code that were executed the first time but not the
  second time; and (iii) the marked code are likely to be in or close to the code implementing the feature" (line 69
  [opened]). Path-based impact: after a change to p, every procedure called by p, invoked after p ends, or returned
  into, on the recorded trace, is taken as affected; binaries can be instrumented (lines 94-96 [opened]). Sizes: every
  dynamic method spends at least O(N) in executed statements N; a graph with one node per executed statement is
  unbounded; the number of distinct dynamic slices can be O(2^n); cheaper forms that mark nodes or edges of the static
  graph are imprecise. Limits: the result holds "with respect to the given trace"; some methods return slices that do
  not terminate. [account, except where marked]
- In the kit: before a round a program runs the existing tests with recording on and keeps, per test, the places it
  executed. That gives (a) the tests that can see a place (which checks to run for a piece) and (b) a locator for a
  request that names a behaviour: the places run with the behaviour and not without.
- Law carried: touched(run) ⊆ truly-reachable ⊆ static slice. An under-report: it proves "this test reaches this
  place" and never "nothing else does".
- Condition carried: needs code that runs and tests that exercise the behaviour; a program's work, no tokens (the
  record's group 2, preparation of kind (a)). Broken for places no test runs.
- Size carried: none carried. To be measured: places covered by no test, per repository (those have no selector in
  the record's group 4 sense).
- Group: `new: locating`; 2 (prepared ahead); 3 (which look can see which place).
- Competes with, depends on: complements S1-9 (over-report) from below; together they bracket the truth.
- Opened: `lecture4.txt` 69, 94-100.

### S1-17. Decomposition slices: the statements that lie in one slice only can be changed without touching the rest
- From: P49-81, P49-83 (Tip 6.3, 6.6, `tip94.txt` 2718-2762, 2817-2892); P51-80 (York, slides SL-15 to SL-18).
- In the field: a decomposition slice for a variable is the union of its slices at every output and at the end; with
  outputs removed (an ORD slice): "Two ORD slices are independent if they have no statements in common"; "A statement
  which occurs in more than one ORD slice is dependent; otherwise it is independent"; the complement is the program
  less the slice's independent statements. "The essential observation ... is that independent statements in a slice do
  not a[ff]ect the data and control [fl]ow in the complement." Rules: independent statements may be deleted;
  assignments to independent variables may be added anywhere in the slice; "New control statements that surround any
  dependent statements will a[ff]ect the complement's behavior"; a change to a dependent variable needs the slice
  extended or a new variable. Result: "Merging changes to components into the complete program is a trivial task.
  Since it is guaranteed that changes to an ORD slice do not a[ff]ect its complement, only testing of the modi[fi]ed
  slice is necessary" (`tip94.txt` 2729-2762 [opened]). Also: cohesion read from the overlap of output slices
  (disjoint: low; large overlap: high), with "no quantitative measures"; relative complements of slices have
  "diagnostic value". Sizes: none.
- In the kit: a cut by rule with a guarantee attached. Each output of the code (an endpoint, an exported function, a
  command) has its slice; the places that lie in exactly one slice are that slice's own, and the places in several
  are shared.
- Law carried: a piece that writes only the own places of one slice, under the rules above, cannot change the
  behaviour of any other slice, and only that slice's tests need running. The shared places of all slices are, by the
  same definition, the content of the record's spanning piece. Variable → an output of the code; statement → place.
- Condition carried: the guarantee is the field's for single-procedure programs under an exact dependence graph; on
  the kit's map it holds as far as the map's slices are supersets (S1-9, S1-15). Broken by a new control path around
  shared places. Not knowable yet: how large the own part is: if most places are shared, the cut gives little.
- Size carried: none in the field. To be measured on real repositories: places in exactly one output's slice over
  all places (list (e) 1). This number is the record's section 5, row 11 ("the share of a job's changes that span
  borders") computed from the code alone, before any job.
- Group: 1.
- Competes with, depends on: against a cut by file, by folder or by owner (S1-45) and against a planner's borders
  (the record's section 5, row 11): list (d) 4. Depends on S1-9 and S1-10.
- Opened: `tip94.txt` 2718-2762.

### S1-18. Two variants of one base are joined by comparing slices; if the slices of the affected points differ, the changes interfere
- From: P49-80 (Tip 6.2, `tip94.txt` 2663-2715).
- In the field: Horwitz, Prins and Reps: from Base and variants A and B build the three dependence graphs; the
  affected points of a variant are the vertices whose slice differs from Base's (found by a forward slice from the
  directly changed vertices); build a merged graph; "If di[ff]erent slices are found, the changes interfere and the
  integration cannot be performed"; if they do not, test that the merged graph "corresponds to some program", else
  again no integration. Differencing by the same means: "only the program components re[fl]ecting changed behavior
  need to be tested". Sizes: two slices are compared "in linear time of the sum of their sizes". Conditions:
  single-procedure programs; correspondences between vertices "are assumed to be available"; a partitioning technique
  not based on slices "produces more accurate results". (`tip94.txt` 2665-2715 [opened])
- In the kit: a program's test, run when two finished pieces are joined, that says "these two interfere" without
  running the code: compute for each piece the places whose backward slice changed against the base; if a place
  affected by one piece has a different slice after the other is applied, they interfere.
- Law carried: interfere(A, B) iff some point affected by A or by B has, in the merged graph, a slice different from
  its slice in its own variant. No interference and a well-formed merge ⇒ both behaviours are kept.
- Condition carried: met only as far as the map is a dependence graph in the field's sense (S1-9's condition). It
  sees interference through code; it does not see what S1-15 lists as invisible.
- Size carried: linear in the slices compared. No rate of interference is given by the text; S1-43 gives rates from
  human teams.
- Group: 10 (several writers on text that is not independent) and 3 (a look by a program at a pair).
- Competes with, depends on: against running the whole check on every join (the record's section 5, row 6) and
  against the speculative join of S1-43, which does run it. A cheaper, narrower look at the same fault ("belongs to
  two places").
- Opened: `tip94.txt` 2663-2715.

### S1-19. Slices choose the tests to run and narrow the search for a fault
- From: P49-82, P49-79 (Tip 6.1, 6.4, `tip94.txt` 2595-2660, 2765-2814).
- In the field: after a change only the tests that execute an affected definition-use pair are run again; "tests are
  reusable for statements with the same control slice". For a wrong value, only statements in its slice can have
  contributed; dicing: the fault is likely in slice(wrong) minus slice(right). Limits: dicing "is not fail-safe in
  the presence of multiple bugs, and when computations that use incorrect values produce correct values"; combined
  slices "may produce misleading information" in the same cases. Sizes: none. [account]
- In the kit: (a) the checks run for a piece are those whose slice meets the piece's writes; (b) when the whole
  check fails after a join, the places to suspect are those in the failing check's slice and not in the slices of the
  checks that pass.
- Law carried: tests(piece) = {t : slice(t) ∩ W(piece) ≠ ∅}; suspects = slice(failing) − slice(passing), valid for
  one fault.
- Condition carried: one fault at a time is broken when several pieces land together (the batch of S1-46); the text
  says so itself.
- Size carried: none.
- Group: 3 (which look sees which place); the record's section 5, row 6 (naming the piece at fault).
- Competes with, depends on: against S1-46's way of naming the culprit (rerun each failing test against each change)
  and against splitting a failed batch (v2 part 8).
- Opened: account only.

---

## C. Locating as a measured step: by rules, by history, by models

### S1-20. The impact sets and their measures: starting, candidate, actual, discovered, false-positive
- From: P52-1, P52-2, P52-3, P52-4, P52-5, P52-6, P52-21 (impact-analysis lecture after Tripathy and Naik ch. 6,
  `kit-arch-2026-12-01/C/t4-impact-lecture/lecture4.txt` 17-67, 138-140); P50-31 (CodePlan 4.3, `codeplan/paper.txt`
  898-946); P50-41 (Agentless, `agentless/paper.txt` 637-645, 763-779).
- In the field: from the request a starting set (SIS); from analysing it a candidate set (CIS); after the change the
  actual set (AIS), which "is not unique" since "one can implement a CR in many ways"; found only while implementing:
  the discovered set (DIS, "an underestimation"); candidates not touched: the false-positive set (FPIS). "The error in
  impact estimation can be computed as (|DIS| + |FPIS|)/|CIS|." Recall = |CIS ∩ AIS|/|AIS|; precision = |CIS ∩
  AIS|/|CIS|. Adequacy: inclusiveness = 1 if AIS ⊆ CIS and 0 otherwise, and "An inadequate approach is in fact
  useless ... the actual modification will be certainly affected by errors". Sharpness: ChangeRate = |CIS|/|System|,
  wanted ≪ 1. Adherence: S-Ratio = |AIS|/|CIS|. Amplification = |indirectly impacted|/|directly impacted|, expected
  near 1. The trade: "For a larger CIS, the probability of identifying all actual impacts is higher; the down side is
  that many false positives are encountered" (lines 20-67 [opened]). For a tool that suggests: low precision "will
  waste software maintainers' time, and maintainers will stop using them"; low recall means they "will miss to change
  some entities, thereby introducing defects" [account]. The same counts on model systems: matched, missed and
  spurious blocks; a patch is in the right place if it "edits a superset of all locations in the ground truth patch"
  [account].
- In the kit: CIS is the set of places a round is opened with; AIS is what was landed; DIS is every place written or
  needed that was not in the round (the "work found while working" of the record's section 5, row 3); FPIS is every
  prepared place that was not used.
- Law carried: the six formulas as they stand, per job. They put a number on two things the record leaves as words:
  the record's group 2 (prepare three to five times more places than are used) is a chosen S-Ratio of 0.2 to 0.33
  [mine]; closing preparation during a round is safe exactly when DIS is empty (inclusiveness 1).
- Condition carried: AIS not unique carries in full: two workers given one request touch different places, so recall
  against one landed change understates. Costs differ in the kit as in the field: a false positive made by a program
  costs nothing (the record's group 2, kind (a)); a miss costs a round's delay or a fault.
- Size carried: none in the teaching text. Sizes for the kit come from S1-23, S1-26, S1-30 and S1-31. To be
  measured: DIS and FPIS per job (list (e) 5); this is the record's measurement 15 with its two halves named.
- Group: `new: locating`; 2 (how much is prepared).
- Competes with, depends on: gives the scale on which S1-9 to S1-31 are compared; it does not choose between them.
- Opened: `lecture4.txt` 17-67.

### S1-21. The ripple of a module as a number: how many of its definitions leave it, weighted by where they land
- From: P52-18, P52-19 (lecture, section 4, `lecture4.txt` 101-135).
- In the field: inside a module a 0-1 matrix Zm says which occurrence of a variable passes its value to which (it is
  reflexive and transitive); Xm says which occurrence passes to which other module (through a global, an input
  parameter, an output parameter); Vm marks the definitions; C holds each module's cyclomatic complexity. "Logical
  ripple effect" of m = (Vm Zm Xm C)/|Vm|; stability is its reciprocal. Example: three definitions, one reaching one
  module and three another, arbitrary complexities: 4/3 = 1.33, stability 0.75. Condition: the matrices and the
  general formula are pictures missing from the copy; the example's complexities are "arbitrary". [account]
- In the kit: a number per place, computable by a program from def-use facts: the more of a place's definitions
  escape, and the heavier the receivers, the more a change there spreads.
- Law carried: ripple(place) = Σ over its definitions that reach other places of the weight of each receiving place,
  divided by its number of definitions. C → any stated weight of a receiver (its size; its number of dependants).
- Condition carried: needs def-use inside a place and across places; a map from syntax alone may not hold Zm.
- Size carried: none beyond the worked example.
- Group: `new: locating`; 1 (a ranking of candidates for the spanning piece).
- Competes with, depends on: against out-degree in the map (S1-11) and against change frequency (S1-30) as the
  ranking of "where a change spreads".
- Opened: account only; the formula in general form was not seen by anyone.

### S1-22. From the request to the first places: no program does it alone
- From: P52-7, P52-9 (lecture 2.1, `lecture4.txt` 69); P52-105, P52-111 (aider's blog, `t5-aider/repomap-blog.txt`
  53-102, 277-301); P50-42 (Agentless 6.1-6.2, `agentless/paper.txt` 1083-1279).
- In the field: mapping a request's concepts onto code is the concept assignment problem: "difficult to fully
  automate ... because programs and concepts do not occur at identical levels of abstractions, thereby necessitating
  human interactions". Search by name "often fails when the concepts are hidden in the source code, or when the
  programmer fails to guess the program identifiers" (line 69 [opened]). A tool built on models, in 2023: "relies on
  the user to specify which source files will need to be modified". On 300 benchmark issues classified by hand: about
  half give the file; exact lines in fewer than 10 %; 10 % lack the information needed; 5 % carry a misleading
  suggestion; solve rates are highest where the location is given in words and lowest with no clue, and there a fixed
  pipeline does worse than agents that search. [account]
- In the kit: the starting set comes from the request by a model turn, by the owner, or by execution (S1-16) where
  the behaviour can be run. Everything after it (S1-9 to S1-21) is a program's.
- Law carried: none as a formula. The carried statement is a limit and whose it is: the problem's (the request does
  not name code).
- Condition carried: holds for requests in words. Does not arise for a job that starts from a failing check or from
  a named symbol.
- Size carried: from the benchmark: half of requests name the file [account]; for the owner's jobs not counted.
- Group: `new: locating`; the record's "what stays the problem's" (its section 0, point 5).
- Competes with, depends on: S1-23, S1-28 and S1-31 are the model-side and learned-side ways of making this step.
- Opened: `lecture4.txt` 69.

### S1-23. Narrowing by a model in fixed stages, each on a shorter text: files from the tree, elements from skeletons, lines from code
- From: P50-34, P50-35, P50-36, P50-37 (Agentless, sections 3.1, 4, 5.2.1, `agentless/paper.txt` 321-452, 602-613,
  806-921).
- In the field: (1) the repository as an indented tree of names plus the issue go to a model, which lists files;
  embedding retrieval over chunks (after the model names irrelevant folders) adds files; the two lists are combined.
  (2) For those files a skeleton (class and function headers, fields, signatures, comments) goes in one request; the
  model names classes and functions. (3) Their full code goes in; the model names edit locations; this is sampled
  four times and the four sets are kept apart. Sizes (share of 300 issues whose true edit locations remain; mean
  lines kept): files by the tree 78.67 %; by embedding 67.67 % without and 70.33 % with the folder filter; combined
  81.67 % at 3,424 lines. Elements from skeletons 58.33 % at 698 lines; from complete files 53.67 % at 778 lines.
  Edit locations: greedy 50.67 % at 189 lines; straight from files 47.00 % at 208; four samples merged 56.33 % at
  342; four samples apart 48.33 to 49.67 % at 165 to 213 each (`agentless/paper.txt` 810-921 [opened]; the table's
  rows are told apart by the cost column: the unfiltered embedding row is the dearer and the worse one, as the body
  says). The body's reason for the whole-file loss: "LLMs cannot handle long context very well, so providing the
  entire file contents can confuse the model". Limit: with no location clue in the issue, searching agents do better.
- In the kit: a locator made of a few model requests on program-made summaries, with a known loss at each stage.
- Law carried: recall at the end is the product of what each stage keeps: here 0.82, then 0.58, then about 0.50 of
  all issues; text shown falls 3,424 → 698 → about 190 lines. More text per stage lowered recall in both comparisons
  (whole files against skeletons; files straight to lines). Two unlike locators kept more than either alone (78.67
  and 70.33 → 81.67). Sampling the last stage and merging raises recall (50.67 → 56.33) and text (189 → 342 lines).
- Condition carried: one benchmark of Python issues, one model, single-issue jobs; measured against one known
  patch, which understates (S1-20: the actual set is not unique). Whether a job of many places behaves so is unknown.
- Size carried: as a ceiling for a model-made starting set on that benchmark: the true places survive to line level
  in about half of the cases, to file level in about four fifths. Inclusiveness (S1-20) is therefore far from 1: a
  round opened on such a set alone needs a way for discovered places to enter.
- Group: `new: locating`; 9 (a) (summaries opened by level).
- Competes with, depends on: against S1-9 (a program's superset) and S1-31 (a ranker). Supports the record's group
  9 (a) with a measured case of "a summary first, the full text only below it".
- Opened: `agentless/paper.txt` 806-921.

### S1-24. A rule table from the kind of change to the relation to follow: body, signature, field, class, import
- From: P50-27, P50-28, P50-29 (CodePlan 2.2, `codeplan/paper.txt` 402-552); P52-32 (the audit's copy); P52-23
  (lecture 5.2: call, use, define relations and file layout).
- In the field: a dependency graph over code blocks with seven relation pairs (parent/child and construct; imports;
  base/derived class; overrides; calls; instantiates; uses a field), built from syntax trees; each merged edit is
  classified (method body, method signature, field, class declaration, constructor signature, import; added,
  modified, deleted) and the graph is updated at the change site only. Then: "When the body of a method M is edited,
  we perform escape analysis ... to identify if any object accessible in the callers of M ... has been affected ...
  If yes, the callers of M ... are identified as affected blocks. Otherwise, the change is localized to the method
  and there are no affected blocks. If the signature of a method is edited, the callers and methods related to it
  through method-override relation ... are affected", in the graph before and after; a field: "the statements that
  use F, the constructors of C and sub/super-classes of C"; a class: "the methods that instantiate it and its
  sub/super-classes"; an import: "the statements that use the imported module". Assumed: "there is no use of a newly
  added class or an import"; "we have found the rules in Table 1 to be adequate" (`codeplan/paper.txt` 526-552
  [opened]). Whether a flagged site really needs an edit is left to the model. Limits: S1-15's list; and "It trusts
  the LLM's response for change-may-impact analysis" (lines 1572-1576 [opened]).
- In the kit: the program-made step that turns "this place will be changed in this way" into the places to add to
  the round, and the test of v2's D98: a body-only change that does not escape adds nothing.
- Law carried: affected(change) = Rel(D, B, r(kind)) ∪ Rel(D', B, r(kind)), r being the table; for a body change,
  ∅ unless escape. To use it before the work, the kind of change must be known before the work: for a place where
  the request fixes the kind (a rename, a new parameter, a moved field) the affected set is computable beforehand;
  where the kind is only known after the write, the set is computable only after it (S1-25).
- Condition carried: typed code, static relations. Unknown: how often the kind of change at a place is known from
  the request.
- Size carried: on its six repositories (2 to 97 files changed), rules plus model left 2 of 672 target blocks
  unedited (all in one Python task) [mine, summed from P50-32's rows, which are read from a scrambled table]. Two of
  the six repositories are not public.
- Group: `new: locating`; 1 (which items span borders: every signature, field, class and import change does; a body
  change does only if it escapes).
- Competes with, depends on: against S1-9 (follow every edge) as the narrower, kind-aware walk; depends on S1-15 for
  "escapes"; feeds S1-8 (the write sets).
- Opened: `codeplan/paper.txt` 526-552, 1542-1582.

### S1-25. The plan grows with the work: obligations are added after each edit, and a check closes the loop
- From: P50-23, P50-24 (CodePlan 1, 2.1, 7, `codeplan/paper.txt` 131-392, 1602-1611); P52-20, P52-25 (lecture 5,
  `lecture4.txt` 137, 337-433); C50-17 (learning file R 2.1, through LANE-C line 397).
- In the field: seed edits trigger derived edits; a plan graph of obligations (block, instruction, pending or done)
  is extended after every merge with the blocks S1-24 names, until none is pending; then the oracle runs and its
  errors seed the next pass. Why online: "the edit actions are carried out by an LLM whose results cannot be predicted
  before-hand and the state-space is unbounded". The textbook's loop is the same with a person: change, find related,
  change; "A Guru is consulted when the maintenance engineer cannot identify more entities"; and "Gurus rarely exist
  and comprehensive test suites are generally incomplete". The learning file: "A plan fixed before the run cannot
  adapt to what is found". Limit of the built system: "it currently focuses on updating one block at a time"
  (`codeplan/paper.txt` 1578-1582 [opened]). Sizes: tasks of 2 to 97 files; a second pass was needed "due to the
  inherent variability" of the model, with no block added or lost between passes. [account]
- In the kit: the open form of a round: the set of places is not closed; each landed place can add places.
- Law carried: places(t+1) = places(t) ∪ affected(edit at t) by S1-24; stop when no place is pending and the check
  passes. In this form the derived places are a function of the edits made, not of the request.
- Condition carried: the field's own built form is serial (one block at a time); nothing in it says how the loop
  behaves with many writers at once. A place added while its neighbours are being written is the record's case of
  two pictures of one state (its group 8).
- Size carried: none for how many places are derived per seed (the table that holds it is scrambled in the copy).
  For the owner's jobs: files per job median 3, mean 7 (C50-24; `MEASUREMENTS.md` line 409 [opened]).
- Group: 2 and the record's section 5, row 3 (work found while working); `new: locating`.
- Competes with, depends on: against closure during a round (the record's group 2, point 5) and against S1-32's
  static case. What decides between them is S1-24's condition: how much of the kind of each change is known before
  it is made: list (d) 5.
- Opened: `codeplan/paper.txt` 1542-1582; `MEASUREMENTS.md` line 409.

### S1-26. A check that fails says where a rule is broken, not where the change belongs
- From: P50-30, P50-32 (CodePlan 4.2, 5.1, 5.3, `codeplan/paper.txt` 845-884, 960-1248).
- In the field: applying the seed and then repairing whatever the build or the type checker reports fails in two
  named ways. Changes of behaviour that break no rule are not flagged (a return value changed; a new parameter with a
  default; a body that now expects a new key; a missing initialisation). And the error sits at the wrong end: "an
  error may manifest in a derived class's overridden function signature mismatch, but the fix is necessitated in the
  base class's virtual function signature"; the build also "may obscure subsequent errors, only displaying selected
  errors at a given time" (`codeplan/paper.txt` 1121-1137 [opened]). "Oracles ... aim to detect errors and hence will
  only flag code that violates certain rules. This is not aligned with the task of propagating changes" [account].
  Sizes: with the same context given, repair by the oracle alone left unedited 69 of 151 target blocks on one
  repository and 101 of 438 on another (the table's 337 matched; the body's "437" does not add up to 438 with 101
  missed, lines 1113-1114 [opened]), 6 of 58, 5 of 10, 3 of 4 and 10 of 11 on the others: 194 of 672 [mine, summed];
  and it added blocks the target does not have (13 and 25 on the first two).
- In the kit: a failed check is a selector (the record's group 4) and a look (group 3); used as the locator of what
  to change next it misses silent places and points at the dependant, whose "repair" undoes the intended change.
- Law carried: places-found-by-check ⊆ places that violate a checked rule; derived places that violate none are
  outside it at any number of passes.
- Condition carried: met by any check that tests rules of form (compiler, type checker, linter) and by tests that
  predate the change. A check written from the request for the new behaviour is another thing (S1-49).
- Size carried: the field's 29 % unfound is for migrations and small edits on six repositories; not carried as a
  rate. It bounds from below what a repair loop without a locator leaves undone there.
- Group: 3 and 7 (the loop through the check); `new: locating`.
- Competes with, depends on: against the record's group 7 read as "the check sorts, the rest goes round" where the
  round's places were never complete: the loop converges on the checked rules, not on the request.
- Opened: `codeplan/paper.txt` 1106-1137.

### S1-27. What an edit request is given: the place whole, its surroundings as signatures, and the earlier changes that caused it
- From: P50-25, P50-26, P50-33 (CodePlan 2.1, 2.3, 5.2, `codeplan/paper.txt` 361-373, 572-646, 1254-1368); P50-38
  (Agentless 3.2, `agentless/paper.txt` 459-484, the window and the edit form).
- In the field: the block to edit in full inside a sketch of its class (other members as declarations, bodies
  folded), so that the output goes back "without ambiguity"; spatial context (related code reached over the graph);
  temporal context (every earlier edit on the path from the plan's roots to this node, as before and after, with the
  cause stated: "B calls A"); the order: task, earlier changes, causes, related code, code to change. Without both
  contexts on one repository: missed blocks 0 → 39, then 30; spurious 0 → 4, then 52 and 54 over three passes
  (without spatial context the model "may incorrectly perceive missing code elements and attempt to create them").
  The other system: a window of ±10 lines round each location, joined with "...", and the answer as search-and-replace
  edits, "more cost-efficient ... more reliable and accurate" than whole code. Sizes: prompt templates of 75 to 81
  lines; one repository for the ablation; the two contexts were removed together. [account]
- In the kit: the content of one request for one place, and so of the margin: signatures of what it uses; and for a
  place that exists because another place changed, that change as before and after with its relation.
- Law carried: no formula. Two directions with one measured case each: no causal context → misses; no surrounding
  signatures → invented places. The second is a source of spurious writes that a margin prevents.
- Condition carried: the temporal part exists only for derived places, and only after the causing change is made:
  inside one closed round it is available for the spanning piece's changes (done first) and for nothing else.
- Size carried: agrees in kind with the record's B4 (a description of the neighbour's finished change, about 130
  tokens, removed 98 % of meet-only failures in one constructed setting); here: one repository, 151 blocks.
- Group: 9 (a) and 1 (the margin).
- Competes with, depends on: depends on S1-24 (which earlier change is the cause) and S1-29 (signatures as the
  stable summary). Competes with giving whole files (S1-23's measured loss; S1-28).
- Opened: account only.

### S1-28. A map of the whole repository in a fixed budget: definitions with their signatures, ranked by how often they are referenced
- From: P52-106, P52-107, P52-108, P52-109, P52-110 (aider's documentation and blog, `t5-aider/repomap-docs.txt`
  53-151, `repomap-blog.txt` 108-273).
- In the field: sending everything "won't work for even moderately sized repos"; hand-picked whole files are "a bulky
  way to send code context": the model "doesn't need to see the entire implementation ... it just needs to understand
  it well enough to use it". The map lists files with their key symbols and "the critical lines of code for each
  definition", from syntax trees (definitions and references by tree-sitter, 17 grammars), and is cut to a budget by
  "a graph ranking algorithm, computed on a graph where each source file is a node and edges connect files which have
  dependencies"; what is kept is "the ones which are most often referenced by other portions of the code". If the
  model needs more it names files and they are added. Sizes: the budget "defaults to 1k tokens" and grows "when no
  files have been added to the chat". Limits: "This alone may give it enough context" is worded "may"; the ranking
  algorithm is not specified; no measurement is given. [account]
- In the kit: a candidate for the root of the record's tree of prefixes (group 6): one program-made text every
  worker of a job reads, the same for all, so cacheable once.
- Law carried: content = top of the symbols by reference count that fits B tokens. No law of what B buys.
- Condition carried: the field's form relies on a second turn ("ask for more files"); a worker that is one request
  has none, so what the map lacks has to be in its margin beforehand (S1-9) or the place is discarded and reopened.
- Size carried: 1k tokens is the product's default, not a result.
- Group: 9 (a) and 6.
- Competes with, depends on: ranking by global reference count (this) against opening by distance from the place
  (the record's group 9 (a); S1-12) against ranking by the request (S1-31): three rules for which summaries a worker
  sees: list (d) 6.
- Opened: account only.

### S1-29. Facts made per file from syntax alone and joined on demand; an edit inside a body never changes them
- From: P51-71, P51-72, P51-73, P51-74, P51-75, P51-76 (GitHub's stack graphs, `t5-stackgraphs/blog.txt` 97-268);
  P52-39 (the audit's note of its limits); P52-61, P52-62, P52-64, P52-65 (rust-analyzer's architecture,
  `t3-rustanalyzer/architecture.md` 72-200).
- In the field: "at index time ... we look at each file completely in isolation"; "At query time ... We can load the
  graphs for each of the files"; a name binding is a path from reference to definition that a symbol stack admits.
  Why: a binding can change because "it was an intermediate file that changed"; without per-file facts every change
  means re-analysing everything, "quadratic in the number of changed files, rather than linear". No build and no
  repository configuration are needed. In the analyzer: "syntax tree is built for a single file. This is to enable
  parallel parsing of all files"; parsing never fails (a tree plus a list of errors); a per-file summary "stable over
  modifications to function bodies"; and the stated invariant: "typing inside a function's body never invalidates
  global derived data". Limits: the per-file scheme stops before data flow through parameters, inheritance and
  generic types (left open in the post). Sizes: none. [account]
- In the kit: the map's unit is the file and its outward summary; margins are made of summaries. A piece that edits
  bodies only leaves every other piece's margin true for the whole round; a piece that changes a summary is, by that
  fact, a spanning item.
- Law carried: summary(file) is a function of that file's text only; body edit ⇒ summary unchanged ⇒ no other
  piece's inputs change. Map build cost is linear in changed files and parallel over files.
- Condition carried: holds for languages where the outward face of a file is syntactic. Broken where the face
  depends on inference through other files (inferred return types, re-exports, macros, decorators that register).
- Size carried: none.
- Group: 1 (the test for "spans a border") and `new: invalidation and reuse`.
- Competes with, depends on: gives S1-34 its comparison (summary before and after). The cheap, syntactic counterpart
  of S1-15's escape question; where they disagree S1-15 is the safer.
- Opened: account only.

### S1-30. What changed together before is likely to change together again: rules mined from history, with their measured hit rates
- From: P51-1, P51-2, P51-3, P51-4, P51-5, P51-6, P51-7, P51-8, P51-9, P51-10, P51-11, P51-12, P51-13, P51-14,
  P51-15, P51-16 (Zimmermann and others 2005, `zimmermann/paper.txt` 21-850); P52-35 (the audit's copy); P52-22,
  P52-24, P52-26 (lecture 5.2: co-change records, same developer, similar names).
- In the field: commits are regrouped into transactions (same author and message, at most 200 s apart; changes of
  more than 30 entities dropped as merges); a rule x1 ⇒ x2 has a support count (transactions holding both) and a
  confidence (that count over the transactions holding x1); rules are mined on demand for the current change only
  (about 0.5 s a query, against "several days" for all rules). It finds coupling "that cannot be detected by program
  analysis": across languages, to documentation, to data files. Sizes over eight projects (`zimmermann/paper.txt`
  554-659 [opened]): given one changed entity, at loose thresholds (support 1, confidence 0.1), suggestions come in
  66 % of queries, hold 33 % of what was changed with it, are right 29 % of the time, and the top three hold a right
  one in 70 %; at file level 82 %, 25 % and 72 %; for changes to existing entities only, recall 44 %. As a warning of
  a forgotten change at strict thresholds (confidence above 0.9, support 3): it fires for 3 % of missing items (one
  in 33), is right in more than two of three, and raises a false alarm on 2 % of finished transactions. "One can
  either have precise suggestions or many suggestions, but not both." Conditions [account]: under a month of history
  to reach its level; very old history lowers it; weighting recent changes lifted recall 0.24 → 0.28 on one project
  and nothing on another; new entities "cannot be predicted from history"; renames are not followed; rules reflect
  "good practices as well as bad practices". The lecture's other sources (same developer; similar names, with "False
  positives: Similar names may be unrelated") come with no sizes.
- In the kit: two separate uses, at the two ends of the threshold. Loose: a source of candidate places that syntax
  cannot see (S1-15's list), feeding S1-20's candidate set. Strict: a look at hand-back that says "this job usually
  also touched X".
- Law carried: conf(x1 ⇒ x2) = count(x1 ∪ x2)/count(x1), mined for the job's places only; candidates = consequents
  above (support, confidence). As a look, its miss share m (the record's Q10) on forgotten places is 0.97 by the
  field's count, with 2 % false alarms: a layer that almost never fires and is mostly right when it does.
- Condition carried: needs the repository's own history in logically separate commits; the kit's own landings
  become that history afterwards. Broken on a new repository and for new code.
- Size carried: as above; by the record's group 3 law, a layer with m = 0.97 lowers a fault share by 3 % [mine].
  As a locator, recall about a third at precision under a third: inclusiveness (S1-20) is not approached.
- Group: `new: locating`; 3 (a layer with a measured m).
- Competes with, depends on: complements S1-9 (different links). Gives likelihoods, so by S1-3 it can add places to
  a round and can never remove a dependence: list (d) 2.
- Opened: `zimmermann/paper.txt` 554-659.

### S1-31. A learned ranker of the files a job will touch: what this repository measured, and what any such model is bound by
- From: C50-21, C50-22, C50-23 (the owner's file-prediction track, through LANE-C lines 405-417); C50-8, C50-9,
  C50-10, C50-11, C50-15, C50-16 (his learning files, through LANE-C lines 373-396).
- In the field: this repository's own record, second-hand through the earlier field file. Files are ranked from history
  counts (joint change weighted by one over the commit's size), imports and folders. Sizes: about one right file in
  seven among the top ten (precision at 10 about 0.14); the top 200 hold 79 to 99 % of the right files; every learned
  form ended within about 0.015 of plain counting; 86 to 95 % of right files are tied to another right file, yet "a
  file tied to some top-10 file is right only 1.7 to 2.7 times as often as other" files
  (`docs/program/hypotheses/GRAPH-TRANSFORMER-HYBRID-2026-11-30.md` lines 86, 108, 111 [opened]; the other figures
  [account]); right files with no history and no link that it cannot reach: 30, 66 and 21 % by repository; three
  repositories, all in training. Another system (86 Python repositories): "a right node outside the extracted
  subgraph cannot be recovered". Bounds on any such model: a model with one vector per file cannot tell apart two
  files with the same surroundings, so the prediction must be a relation between the request and each file; "a mean
  or a softmax cannot count"; a table per file "says nothing about a file or a repository it has not seen"; transfer
  is shown only inside one family of graphs; "All of the data is still a sample" (one person's 564 jobs); "a
  predictor used before the work may read only what exists before the work".
- In the kit: a ranked list of files as a candidate set, wide (top 200) or narrow (top 10).
- Law carried: none; sizes only. At 200 files the list is near a superset and proves nothing; at 10 files most
  entries are wrong.
- Condition carried: the account gives "79 to 99 % in the top 200" and "30, 66 and 21 % unreachable" side by side;
  the two are not reconciled there and the source was opened at three lines only. Not shown on a repository outside
  training (his ruling: the model is to work on one it was not trained on).
- Size carried: ChangeRate (S1-20) of a 200-file candidate set is 200 over the repository's files; S-Ratio at the
  measured median of 3 files a job is 3/200 [mine].
- Group: `new: locating`.
- Competes with, depends on: against S1-23 (a model on summaries) and S1-9 (a program's walk) for the candidate set;
  same standing as S1-30 under S1-3.
- Opened: `GRAPH-TRANSFORMER-HYBRID-2026-11-30.md` lines 86, 108, 111 (by search); LANE-C not opened beyond its
  ledger lines.

---

## D. Invalidation and reuse: what is redone, and what may be reused, after something changed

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

### S1-33. Three ways to order the work: fixed beforehand, restart on a missing input, suspend on a missing input
- From: P49-34, P49-35, P49-36, P49-37, P49-45, P49-46, P49-52 (`bsac/paper.txt` 57-84, 346-392, 953-1073,
  1389-1616, 1999-2026); P52-29 (the audit's copy).
- In the field: a build system is a scheduler (the order) composed with a rebuilder (does this key need work), and
  the two choices are independent: of 12 combinations 8 are existing systems and the other 4 work. Topological: the
  order is computed first; "any missing keys or dependency cycles can be detected from the graph and reported to the
  user before any work has commenced"; static dependencies only. Restarting: start in any order; a task that fetches
  an out-of-date key is aborted and later "restart[ed] from scratch"; "not minimal in the sense that a task may start,
  do some meaningful work, and then abort"; one system keeps the order it found and "uses it as the starting point for
  the next build", reducing aborts "often to zero". Suspending: the task waits while its dependency is built, then
  resumes; minimal; suspension is by blocked threads ("can require significant resources, especially if a large number
  of tasks are suspended") or by captured continuations. The rule between the last two: suspending "is better than a
  restarting scheduler only if the cost of avoided duplicate work outweighs the cost of suspending tasks. Note,
  furthermore, that the cost of duplicate work may often be just a fraction of the overall build cost"
  (`bsac/paper.txt` 1002-1073 [opened]). Parallel building "is restricted to the scheduler"; with a restarting
  scheduler a key is sometimes requeued "only because of races", and a kept order separates such keys "over time".
- In the kit: a worker that finds it needs a place that is not finished can be discarded and started again later
  (restart) or kept waiting (suspend); or the order is fixed so that this never happens (topological, S1-32).
- Law carried: suspend iff cost(work repeated on restart) > cost(holding the worker). In the kit's quantities
  [mine]: for a worker of one request the repeated work is at most that one request (its output, and its prefix read
  from the cache), while a held session is re-read at every wake and loses its cached prefix after five minutes
  without a hit (Q4, Q6): the smaller the unit, the further the rule leans to restart. The remembered order becomes a
  fact kept per repository from earlier jobs.
- Condition carried: restart needs a discard that leaves nothing behind (v2: proposals in a copy). The order
  remembered from an earlier job can be out of date and is only a starting point.
- Size carried: none in the field ("often to zero", "a fraction" have no numbers). The costs on both sides hang on
  Q3 and Q13.
- Group: 5 (dispatch) and `new: invalidation and reuse`.
- Competes with, depends on: restart is the record's "discard and make again" (section 5, row 4) met from another
  field; suspend is v2's chain kept in one hand.
- Opened: `bsac/paper.txt` 1002-1073.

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

### S1-36. Only registered reads make parallel work equal to sequential work; a shared store punishes what a local run forgives
- From: P51-53 (`skyframe-content.txt` 42-86); P49-48, P49-49, P49-51, P49-53 (`bsac/paper.txt` 1817-1997,
  2031-2091); P52-68 (rust-analyzer, `architecture.md` 260-279).
- In the field: "Since functions can only interact with each other by way of requesting dependencies, functions that
  don't depend on each other can be run in parallel and Bazel can guarantee that the result is the same as if they
  were run sequentially"; "If all the input data of all functions is recorded, Bazel can invalidate only the exact
  set of nodes"; a read "without a registered dependency" can "cause incorrect incremental builds"
  (`skyframe-content.txt` 57-86 [opened]). With a shared cache, "things that are wrong but usually harmless in local
  builds often cause serious problems": irrelevant differences (tool paths, embedded times) stop sharing; an output
  that is not declared is missing when the declared one is copied; a missing dependency is worse because results
  "might only be built once ever". Non-deterministic tasks lower cache hits; volatile tasks "cannot be cached"; rules
  that "mutate a shared file" are excluded from caching by hand. Work that may crash or be non-deterministic is run
  in a process of its own. Sizes from one large build: "on unlimited CPUs the speed up would be less than 10%", and
  "a handful of build tasks ... take up a significant fraction of build time (at least 15%)"; a warm cache, 5 s
  against up to 2 h. [account, except where marked]
- In the kit: (1) the condition under the record's group 1 ("the checks pass alike at any width"): every read of
  every worker registered. (2) Text shared through the cache by exact prefix (Q4, Q5) is a shared store in this
  sense: any irrelevant difference in a program-made prefix (an order of files, a time, an absolute path) ends the
  sharing. (3) A piece that mutates a shared file cannot be reused or run beside its like (S1-5 or the spanning
  piece). (4) A wrong product in a reuse store is copied into every later job.
- Law carried: registered reads for all ⇒ result at any width equals the one-hand result, as far as each task is a
  function; the kit's tasks are not functions, so what carries is the weaker form the record already states (the
  same checks pass) plus the exact form for everything a program makes.
- Condition carried: v2 registers reads; whether a worker can read around the register (a shell command, a tool) is
  a platform fact not in the record.
- Size carried: the build's "less than 10 % from more CPUs" is that build's span (S1-39), not carried.
- Group: 1; 6 (the prefix as a shared store); `new: invalidation and reuse`.
- Competes with, depends on: gives S1-1, S1-8 and S1-35 their condition.
- Opened: `skyframe-content.txt` 42-86.

### S1-37. A unit is redone whole or not at all; a dear unit is cut into groups; a node is split so that its readers depend on as little of it as they use
- From: P51-51, P51-56, P51-57 (`skyframe-content.txt` 5-23, 124-203).
- In the field: "the invalidation of a node is an all-or-nothing affair: when a dependency changes, the dependent
  node is always rebuilt from scratch, even if a better algorithm would exist that would mutate the old value".
  Reasons for not mending in place: "limited performance gains" and the "Difficulty to validate that the result of
  the mutation is the same as that of a clean rebuild would be". Instead a dear step is decomposed (an app's classes
  split into groups compiled apart, so unchanged groups are kept). Nodes are split by what readers need: the state
  of a file (does it exist, its kind) apart from its content, "because the latter can be used in cases where the
  contents of the file are not actually needed". Sizes: none. [account]
- In the kit: a place that failed or was invalidated is written again whole from its inputs; a place too dear to
  redo is cut smaller; and a place's summary is kept apart from its body so that most readers depend on the summary
  only.
- Law carried: no formula. The field's reason carries as a statement about checking: a mended product cannot be
  shown equal to a fresh one without making the fresh one.
- Condition carried: met where places are small enough that redoing is cheap (the record's group 3, "discard-and-
  remake ... is cheap only if the place is small").
- Size carried: none.
- Group: 7 (the size of a piece; the way out) and `new: invalidation and reuse`.
- Competes with, depends on: stands with "few tries, then discard" in the record's section 5, row 4, from a field
  that had the choice and gave its reason.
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

## E. The theory of dispatch

### S1-39. Work, span and the greedy bound: never leave a slot idle while something is ready, and the finish is within twice the best with no knowledge of durations
- From: P52-97, P52-98, P52-99, P52-100, P52-101, P52-102, P52-103, P52-104 (CMU 15-210 notes on parallel
  scheduling, `t2-cmu210/scheduling.txt` 5-291); P51-38 (the heartbeat paper's related work); C50-1, C50-2 (Graham
  1966 through LANE-C lines 440-447).
- In the field: a computation is a graph of dependences; work W is its nodes, span S its longest path. With p
  processors at least max(⌈n/p⌉, d) rounds are needed; "Any greedy strategy will take at most n/p + d rounds", so
  greedy is "at most twice" the optimum; "time = Θ(W/p + S)"; W/S is "the parallelism ... about how many processors
  can be usefully utilized ... Beyond that, the returns begin diminish". Finding the best schedule is NP-complete;
  "There exists an optimal greedy strategy", and not every greedy one is optimal. Graham's system: identical
  processors, a partial order, a priority list; a free processor "immediately ... scans the list L" for the first
  task not begun whose predecessors are complete; no task is interrupted (`kit-algorithm-2026-12-01/text/
  05-graham-ocr.txt` lines 32-64 [opened]); finish at most total work over n plus (n−1)/n of the longest chain,
  hence within 2 − 1/n of the best [account]. The proofs use only which tasks are ready. Limits of the models: no
  cost for starting a task, no wrong precedence, no redo; unit tasks in the pebble game.
- In the kit: W is the sum of the places' times; S is the longest chain of places that truly depend on each other,
  with the spanning piece at its head and the whole check at its tail; p is the slots the meter carries (R3).
- Law carried: finish ≤ W/p + S for any dispatcher that starts a ready place whenever a slot is free; useful width
  ≈ W/S; nothing about durations is needed. The record's bound 1/(s + (1 − s)/p) is the same statement with s = S/W.
- Condition carried: "ready" must be known (S1-32); starting must cost little against a place (the model has no
  start cost: S1-41 puts it back); a place redone after a failed check is new work not in W.
- Size carried: "The true span of any past job" was not counted (C50-24). One bound from what was counted: the
  largest piece held 21 % of the work pooled, so S ≥ 0.21 W and W/S ≤ 4.8 for jobs cut as they then were [mine].
- Group: 5 (one simple dispatcher suffices; its distance from the best is bounded) and 1 (the size).
- Competes with, depends on: against a dispatcher that estimates durations or optimises an order (the record's
  group 5 gives the price of a model-based controller from another field).
- Opened: `05-graham-ocr.txt` lines 1-420 (the system and examples 1 to 3). The course notes: account only.

### S1-40. Under greedy dispatch, more slots, shorter tasks or fewer constraints can each finish later; the damage is bounded
- From: C50-3, C50-4 (Graham 1966 through LANE-C lines 448-451); P52-40 (the audit, from the abstract).
- In the field: "an increase in the number of processing units can cause an increase in the total length of time
  needed to process a fixed set of tasks" (`05-graham-ocr.txt` lines 8-12 [opened]); the same for shortening tasks
  and for relaxing the order [account]. The ratio of the two finishing times is bounded by 1 + (n − 1)/n', "best
  possible in the sense that it cannot be replaced by any smaller function of n and n'" (lines 441-443, found by
  search [opened]). The list alone matters this much: in the paper's third example, "by simply using a different
  list L', we have shortened ω by nearly a factor of two" (lines 376-420 [opened]). With the list ordered by longest
  remaining chain the ratio to the best is still up to 2 − 2/(n+1) [account].
- In the kit: a change that looks like pure gain (another slot, a faster model on some places, a dependence removed
  by S1-5) is not guaranteed to shorten a job run by a greedy dispatcher; the loss cannot pass the bound.
- Law carried: finish(after)/finish(before) ≤ 1 + (n − 1)/n', n and n' the slots before and after: 1.75 at
  n = n' = 4, 1.875 at 8 [mine].
- Condition carried: the model's (fixed list, no interruption, known precedence). The kit's dispatcher may reorder
  when a place finishes, which the model forbids; whether anomalies survive that is not in the text.
- Size carried: the bound only; how often an anomaly occurs is not given.
- Group: 5.
- Competes with, depends on: qualifies S1-39 and every "more width" statement of the record's group 1: a
  comparison of two widths needs the same order of hand-out.
- Opened: `05-graham-ocr.txt` lines 1-420 and lines 441-443, 884, 1381 by search.

### S1-41. Split off a new worker only after enough own work since the last split, and split the outermost part first: overhead and delay are then both bounded with no estimate of sizes
- From: P51-29, P51-30, P51-31, P51-32, P51-33, P51-34, P51-35, P51-36, P51-37, P51-39 (Acar and others, "Heartbeat
  scheduling", `kit-algorithm-2026-12-01/text/07-hb.txt` 26-719); C50-7, P52-37 (second-hand copies).
- In the field: parallel calls run as ordinary calls; every N units of work the oldest pending parallel call is
  promoted to a real thread. With τ the cost of one promotion: total work ≤ (1 + τ/N) w and span ≤ (1 + N/τ) s; with
  N = kτ: "bounded overheads (e.g., 5% for k = 20), while increasing the span by k"; near optimal "for all programs
  with sufficient parallel slackness", w/s ≫ kP (`07-hb.txt` 40-90 [opened]; the Greek letter is lost in the copy).
  The bounds "rest[s] upon promoting the oldest possible frame"; the decision is "processor-local", "never too lazy
  nor too eager", and "cannot be defeated by adversarial programs". What it replaces, each with its failure:
  hand-tuned cut-offs and block sizes (2048 items; min(8P, 2048), which "in an already-parallel context ... might end
  up creating an overwhelming number of threads"); cost prediction ("breaks down when confronted with parallel
  functions whose complexity cannot be predicted"); splitting when another worker asks (a burst of requests "might
  all have to wait ... because the system has been 'too lazy'"); and any "irrevocable sequentialization", after
  which "the work of the sequentialized task, which is large, now directly factors into the span". Sizes [account]:
  τ measured 1.2 to 1.9 µs, N set to 30 µs; below 10 µs over-parallelised, above 100 µs under-used; hand-tuned codes
  showed thread-creation overheads over 25 % in 10 of 28 cases, heartbeat under 5 % in all, with threads fewer "in
  many cases at least one order magnitude". Mechanics: a join counter per thread, a pool of ready threads; a loop is
  one descriptor split in half at promotion. Condition: the forks are written in the program; it decides only when
  latent parallelism becomes real.
- In the kit: a worker holding a piece with independent parts hands one off only after it has itself done k times
  what a hand-off costs, and hands off the largest (outermost) remaining part.
- Law carried: tokens ≤ (1 + 1/k) × the one-hand tokens; longest chain ≤ (1 + k) × the fully split chain. τ → the
  cost of starting a worker; N → own work between two hand-offs; "oldest frame" → the largest remaining independent
  part; the loop descriptor → a list of like places halved at each hand-off.
- Condition carried: "the forks are given" is met only where the independent parts of a piece are known from the
  map (S1-3). Slack w/s ≫ kP is the record's Q12, not measured.
- Size carried: τ here is between a launch of 3.8 s and a helper's median 209 s to its first write (C50-24;
  `MEASUREMENTS.md` line 214 [opened]; the start cost apart from useful reading was "not counted"). At k = 20 that
  puts N between about 76 s and about 70 minutes of own work per hand-off [mine]: with workers that are sessions the
  5 % rule allows a split only on pieces of the order of an hour; with a worker of one request, τ is one start and N
  is of the order of a minute. The size hangs on Q13 and on what a start costs in tokens (Q3).
- Group: 7 (the size of a piece) and 1.
- Competes with, depends on: against the cut made wholly beforehand into more pieces than slots (the record's group
  1) and against a piece size from a measured order (group 7): list (d) 1. The field's verdict on fixed cut-offs
  ("no guarantee ... on different input data") is about the first.
- Opened: `07-hb.txt` 40-90; `MEASUREMENTS.md` line 214.

### S1-42. A plan written by a model as a graph of calls, handed out by a program as inputs arrive: what the model's turn costs and where it stops paying
- From: C50-5, C50-6, C50-18 (LLMCompiler and the learning file R 3.1, through LANE-C lines 566-578, 397-399);
  P52-33 (the audit's copy).
- In the field: a planner model writes tasks with placeholders for earlier outputs; a fetching unit "with no model"
  starts every task whose placeholders are filled; tasks are started as they are written (streaming). Sizes
  (`kit-arch-2026-12-01/C/llmcompiler/paper.txt` 259-263, 915-923, 987-993, 1091-1103, found by search [opened]):
  streaming gave 1.30 (21.72 s → 16.69 s) where tool calls were long enough to "hide the Planner's latency", and 1.01
  and 1.03 where they were short; it is "not achieving the N× latency speedup", "mostly due to the overhead
  associated with [the] Planner and final answering process that cannot be parallelized": 1.88 s and 1.62 s, "more
  than half" of one benchmark's latency; and "the straggler effect": the slowest of the parallel calls took 1.13 s
  against a mean of 0.61 s. Its conclusion: "(i) reduce the planner overhead and (ii) minimize the occurrence of
  stragglers". Limits [account]: a task depends on another "exactly when it uses its placeholder" (calls without
  shared state: nothing expresses two tasks that touch one file); "for more complex branching it may be better to do
  a recompilation or replanning". From the learning file: a split finer than the problem's joints adds wrong
  branches; expanding the points of an outline one by one "ignores dependencies between points".
- In the kit: the planner as the one centre made of model turns (the record's group 5, point 2), with a measured
  case of its share and of the straggler at the join.
- Law carried: time = planner + max over parallel tasks + join; with the planner and the join fixed, width shortens
  only the middle, and the middle is its slowest member.
- Condition carried: tasks there are look-ups of about a second; places take tens of seconds, so the planner's
  share is smaller in the kit and the straggler's larger [mine]. Dependence as "uses an output" misses S1-1's anti
  and output dependences.
- Size carried: the field's figures are for look-up tools and are not carried. The straggler ratio (slowest about
  twice the mean of a handful) is the kind of spread the record's group 2 lap rule needs measured (Q13's spread).
- Group: 5 and 1 (the planner off the default path); 2 (the straggler).
- Competes with, depends on: against a program's cut (S1-17, S1-24) for who names the pieces: the record's section
  5, row 11.
- Opened: `llmcompiler/paper.txt` at the lines above.

---

## F. Several writers, and changes too large for one hand

### S1-43. Two lines of work that merge cleanly as text still fail together at a measured rate, and the longer they stay apart the more often
- From: P49-15, P49-16, P49-17, P49-18, P49-19, P49-20, P49-25, P49-27, P49-28 (Brun, Holmes, Ernst and Notkin 2011,
  `kit-arch-2026-12-01/C/crystal/paper.txt` 36-812); P52-34 (the audit's copy).
- In the field: two repositories stand in one of seven relations: same, ahead, behind; and, once diverged: textual
  conflict, merges but fails to build, builds but fails its tests, or clean. A tool performs the merge, the build and
  the tests in the background on clones and reports what it found: "pending conflicts ... are guaranteed to occur",
  not guessed. Sizes: over nine open projects (3.4 M lines, 550,000 versions) 17 % of merges had a textual conflict
  [account]. In the three with runnable tests, at each of 5,355 merges: "76% of merges completed cleanly, 16% ...
  textual conflict, 1% ... build failure, and 6% ... test failure"; "The 266 textual conflicts ... only represent 67%
  of all conflicts" (`crystal/paper.txt` 259-276 [opened]). The next sentence there ("33% of the 399 merges that the
  version control system reported as being a clean merge, actually were a build or test conflict") does not agree
  with those percentages: by them, 7 points of the 83 that merged as text, about 8 %, failed the build or the tests,
  and such failures are about a third of all conflicts [mine]. Persistence: a textual conflict lasted 9.8 days on
  average (median 1.6) and a cleanly mergeable divergence 11 days (median 1.9). Growth: "of all conflict
  relationships ... 93% developed from" the cleanly mergeable state, and "20%" of those states "devolved into a
  conflict"; "Every TEXTUAL relationship could have been prevented by earlier incorporation of others' changes"
  (lines 293-297, 375-390 [opened]). Two cases: a merge clean as text broke a test through a configuration file; a
  merge clean as text failed to compile on a missing type. Conditions: committed work only; a look-ahead of two
  operations; for long builds the report is late; open-source teams of people; the histories do not say what the
  developers knew. [account]
- In the kit: (1) a rate, from people's work, for the fault that belongs to two places: pieces whose texts do not
  meet still fail together. (2) A law of drift: the time two finished pieces stay unjoined is itself a cause of
  conflict. (3) A program step: join every pair of finished, unlanded pieces in a copy in the background and run the
  checks, before either lands.
- Law carried: P(fail together | clean as text) > 0, about 0.08 in that record; P(conflict) rises with the time
  apart (a fifth of clean divergences ended in conflict). "Do not meet" has to be read over build and test
  dependence, not over text.
- Condition carried: people over days, not workers over minutes within one closed round on one base; the drift law
  bears on rounds that stay open while other rounds land, and on the owner's own edits beside a job.
- Size carried: the 0.08 and the third are the field's; for the kit they are the record's Q-less unknown "the share
  of faults that belong to two places" (its section 5, row 6) with a first outside figure.
- Group: 10.
- Competes with, depends on: sharpens the record's group 1, point 3: list (c) 3. The background join competes with
  S1-18 (no run) and S1-46 (one run for many): list (d) 8.
- Opened: `crystal/paper.txt` 252-300, 372-392.

### S1-44. The state of two lines of work is classified by the first of a fixed list that holds, and the state fixes what may be done
- From: P49-21, P49-22, P49-23, P49-24 (`crystal/paper.txt` 404-535).
- In the field: a developer's copy is in the first that holds of: uncommitted, in conflict, build failure, test
  failure, OK; "This is all the information about state that is needed to provide the generally best advice". Each
  relation of S1-43 with each state fixes the possible actions and their results (in conflict: "all operations except
  'merge' are discouraged"). Five kinds of guidance: who made the change; whether the action can be done now or must
  wait; what it will change elsewhere; who is able to do it; and whether someone has already done the fix, so that
  waiting is cheaper. Found by enumerating all situations of three developers over two operations. Sizes: none.
  [account]
- In the kit: a table for the landing program: for each pair of pieces (finished, unlanded) its relation, and from
  it one of: join now, wait for the other to land, discard and regenerate one.
- Law carried: decision = table[relation, state], relation ∈ the seven, state by first match. No rates.
- Condition carried: the field's table is for people who can choose; the kit's actors are programs, so "who is
  capable" and "ease" become "which piece is cheaper to regenerate".
- Size carried: none.
- Group: 10 and 5.
- Competes with, depends on: against v2's split of a failed batch; depends on S1-43 for the relation.
- Opened: account only.

### S1-45. A change too large to land at once is cut by ownership into pieces that can each land alone, with dependent edits grouped
- From: P51-58, P51-59, P51-65, P51-70 (Software Engineering at Google, ch. 22, `t4-swegoogle/ch22.txt` 13-81,
  176-264, 304-312); P52-31 (the audit's copy).
- In the field: "as a codebase and the number of engineers working in it grows, the largest atomic change possible
  counterintuitively decreases"; the chance of a merge conflict grows with the files in a change and "is compounded by
  the number of engineers". So a master change is sharded "based upon project boundaries and ownership rules into
  changes that can be submitted atomically", each through its own test and submit line; "individual shards should be
  committable independently. This means that they don't have any interdependence or that the sharding mechanism can
  group dependent changes (such as to a header file and its implementation) together" (line 286 [opened]). The tool
  "caps the number of outstanding shards" and runs at low priority. One team does it for all: its "errors generally
  fall into a small set of categories" and it "can have a playbook". Before starting, the author states the "estimated
  impact ... (i.e., how many smaller shards the large change would generate)". Sizes: "more than 700 independent
  changes, touching more than 15,000 files per day", later ten times that; "more than 500,000 references" in one
  migration; 10 to 20 % of a project's changes. [account, except where marked]
- In the kit: the cut by rule for a repeated edit (S1-2's loop): borders by folder or owner, dependent pairs kept in
  one piece, a cap on pieces outstanding.
- Law carried: a shard is legal iff it can land alone: no dependence across shards, or the dependent edits in one
  shard. That is S1-1 on write and read sets, with the grouping as the remedy. The cap is the record's "one flow in
  the loop is fixed" (group 7, point 5) from another field.
- Condition carried: the field's changes are "pure refactorings ... preserving local semantics", made by a tool from
  one pattern. A feature job is not that; the law carries to its repeated part only.
- Size carried: the field's widths are for mechanical changes and are not carried. The estimate before the start
  (the number of shards) is S1-20's |CIS| stated up front.
- Group: 1.
- Competes with, depends on: borders by owner against borders by slice (S1-17) or by a planner: list (d) 4.
- Opened: `ch22.txt` 276-286.

### S1-46. Many independent changes are tested as one batch; a failing test is rerun against each change to name the culprit
- From: P51-60, P51-61, P51-62, P51-63, P51-64 (`ch22.txt` 83-152, 202-206, 276-294).
- In the field: "they rarely interact with one another, and most affected tests are going to pass ... As a result,
  we can test more than one change at a time". Two stated facts under it: the changes are "very narrow in scope,
  preserving local semantics", and "correct more often than not". Steps, "started fresh every three hours": per
  change "a sample of 1,000 randomly-selected tests"; those that pass are gathered into one; "Run the union of all
  tests directly affected"; "For each nonflaky test that fails, rerun it individually against each change"; a report
  per change. For shards: the union of affected tests once, then per shard "just the intersection of its affected
  tests with those that failed the first run"; "Most of these unions cause almost every test in the codebase to be
  run, so adding additional changes to that batch of shards is nearly free" (`ch22.txt` 125-152, 276-286 [opened]).
  Sizes: most shards affect "fewer than one thousand tests, out of the millions"; the union run "can take more than
  six hours". Against it: "independent low-probability events are almost certainties at large enough scale", so
  recently flaky tests are ignored on submit; failures that were there before the change are ignored. Diagnosis: one
  cause in 25 files "is pretty straightforward"; in 10,000 files "the proverbial needle". Tests are what let anything
  be changed at all ("no haunted graveyards").
- In the kit: one way of joining passed pieces (the record's section 5, row 6): a small sampled check per piece;
  the affected checks once on the union; each failing check rerun per piece.
- Law carried: checks run = (sample × pieces) + |union of affected| + (failed × pieces), against Σ |affected(piece)|
  when each is checked alone; it wins when failures are few and the affected sets overlap. A check that fails
  without cause at rate f makes a clean batch of T checks fail with chance 1 − (1 − f)^T [mine]: 0.1 % a check over
  1,000 checks is 63 %.
- Condition carried: both stated facts are conditions: pieces narrow and independent, and each more likely right
  than wrong (the record's Q8). The rerun names one culprit per failing check; a fault that needs two pieces
  together is named by neither (S1-43).
- Size carried: none carries; the kit's check counts and times are not in the record.
- Group: 3; the record's section 5, row 6.
- Competes with, depends on: against pairs (the record's F3), any order (group 1), the interference test without a
  run (S1-18) and slices (S1-19): list (d) 8.
- Opened: `ch22.txt` 125-152, 276-286.

### S1-47. A generated change is made again, not mended; an old name is kept alive beside the new one so that users move one at a time
- From: P51-66, P51-67, P51-68, P51-69 (`ch22.txt` 55-63, 156-170, 188-222, 252-274, 290-302).
- In the field: changes are "cattle: nameless and faceless commits that might be rolled back or otherwise rejected
  at any given time with little cost"; "tooling can be updated and new changes generated at very low cost, so losing
  a few cattle now and then isn't a problem"; generation is automated "so that the parent change can be updated as
  users backslide into old uses or textual merge conflicts occur". For a shared interface: "type aliasing and
  forwarding functions are invaluable for allowing existing users to continue to function while we ... migrate users
  to them non-atomically": first the alias, then the substitution user by user, then removing the old. Typed
  languages "reject invalid transformations before they even get to the testing phase"; dynamically typed ones are
  "extra difficult". The formatter runs "as a separate pass so that the change-specific tooling does not need to
  concern itself with formatting". Review: pattern tools "automatically approve ones that meet their expectations";
  people see "only a small subset that are anomalous". Sizes: above about 500 edits a tool is cheaper than hands; one
  migration of 500,000 references took "several months". Limit: uses "in generated code" and behaviour that others
  lean on form a long manual tail. [account]
- In the kit: (1) a piece that conflicts or is stale is regenerated from the present base. (2) A spanning change is
  turned into three steps: add the new beside the old (small, first), move each user (a DoAll), remove the old
  (last); during the middle step every piece is correct against either name. (3) Workers are not asked for
  formatting; a program formats. (4) A program passes the products that match the expected pattern; a model or a
  person sees the rest.
- Law carried: with a forwarding form in place, a user's piece depends on neither the order nor the timing of the
  other users' pieces: the spanning item's dependence is removed for the round, as S1-5 removes a false one.
- Condition carried: the language must have a forwarding form; holds for names and types, not for a change of
  behaviour. The removing step is a second spanning change, at the end.
- Size carried: none carries.
- Group: 1 (the spanning item), 3 (the look by pattern), 7 (the way out).
- Competes with, depends on: the alias against the record's spanning piece "with both ends together": list (d) 7.
  Regeneration against v2's merger session: list (d) 9.
- Opened: account only.

---

## G. Checks and selection

### S1-48. A generator is kept honest only by checks that are sound; a model judging its own kind adds no soundness
- From: P51-40, P51-41, P51-42, P51-43, P51-44, P51-45, P51-46, P51-47, P51-48, P51-49, P51-50 (Kambhampati and
  others 2024, a position paper, `kit-arch-2026-12-01/C/llmmodulo/paper.txt` 7-508); P52-36 (the audit's copy);
  C50-19, C50-20 (learning files R 7.4, R 5.4, through LANE-C lines 399-401).
- In the field: a loop of generate, test, critique: "If at least all the hard critics sign off on the current
  candidate, then that is considered a valid solution"; "the soundness ... is inherited from the soundness of the
  correctness (hard) critics"; "The completeness of the system depends on the LLM's ability to generate all
  potentially relevant candidates". Models "cannot take on the role of hard critics with soundness guarantees"; with
  self-critique "the performance is in fact worse because the system can't recognize a correct" answer and passes
  over it. Critiques range from "No, try again" to all the faults; a controller pools them and may ask for a
  candidate "from a different part of the implicit search space". People act once per domain and once per problem,
  not inside the loop. Sizes, all from the authors' other studies and called preliminary: about 12 % of a model's
  plans run and reach the goal unaided; with a sound verifier in the loop 82 % and 70 % on two domains within 15
  rounds, about 10 % on an obfuscated one; on a travel benchmark a rise of six times within 10 rounds from 0.7 %.
  From the learning files: "planning plus execution with no verification lets errors compound"; "a judge of the same
  kind as the generator is a self-judge". [account]
- In the kit: what a check must be to count as a gate, and what the loop round it does.
- Law carried: valid ⇔ every sound check passes; the kit's soundness is that of its checks; its completeness is the
  generator's. A check made of model turns is, in this field's terms, a soft critic.
- Condition carried: "sound" needs a model of what right is (a verifier, a simulator, tests); "someone has to write
  that simulator too". Where the request does not fix what right is there is no hard critic (the record's group 4
  limit).
- Size carried: the field's rounds (10 to 15) and shares are for planning puzzles and are not carried.
- Group: 3.
- Competes with, depends on: bears on the record's section 5, row 10 (a look by a model: never a gate, or a layer if
  independent and proof-tested): this field denies it soundness and reports self-critique lowering results; what
  would settle it is the same measured miss share: list (c) 9. Many rounds against a sound critic compete with "few
  tries, then discard": list (d) 10.
- Opened: account only.

### S1-49. Many sampled attempts, filtered by tests and chosen by agreement: the gain stops where the selector can no longer use them
- From: P50-38, P50-39, P50-40 (Agentless 3.2, 3.3, 5.2.2, 5.2.3, `kit-arch-2026-12-01/C/agentless/paper.txt`
  459-577, 923-1048).
- In the field: per issue 4 sets of edit locations × 10 patches (1 greedy, 9 at temperature 0.8); regression tests
  drop patches that break what passed; a reproduction test (written by the model from the issue, sampled 40 times,
  kept only if it fails on the unfixed code, the most frequent chosen) drops patches that do not fix it; the most
  frequent patch after normalising syntax is submitted. Sizes on 300 issues (`agentless/paper.txt` 923-975 [opened]):
  one sample per location set fixes 80; 40 samples fix 96; "the performance plateaus at around 40 samples ... because
  we perform majority voting after test filtering ... later samples may be ignored"; counting any sample at all, "the
  total number of possible issues ... is 126". Location sets kept apart: 96; merged: 85; one greedy set: 88.
  Selection [account]: voting alone 77; with regression tests 81; with reproduction tests 96. The written tests:
  213 of 300 fail on the unfixed code as they should; with the true patch applied "only 94 tests correctly output"
  that it is fixed.
- In the kit: sizes for two things the record's group 4 leaves open: how far variants pay, and what selection loses.
- Law carried: fixed = selected ≤ reachable by some variant; here 96 ≤ 126: selection lost 30 of 126, about a
  quarter of the cases in which a right variant existed [mine]. Variants made different by their inputs (location
  sets apart) gave more than the same number made by sampling alone (96 against 88). A check written by a model and
  confirmed only on the unfixed code was right for 94 of 213, 44 % [mine].
- Condition carried: one benchmark, one model, single-issue jobs, a selector made of agreement plus tests. The
  record's condition "a check that exists before the variants and that they cannot fit themselves to" is met by the
  old tests and not by the written one.
- Size carried: not carried as rates. The form is: M beyond what the selector separates buys nothing (the plateau).
- Group: 4.
- Competes with, depends on: against M from the pass share alone (the record's group 4, point 2): list (d) 11; and
  bears on the record's section 5, row 1 (which passing attempt is kept: here the most frequent among the passing).
- Opened: `agentless/paper.txt` 923-975.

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

## Lists

### (a) Entries not carried, by reason (18)

1. **Analyses whose objects the kit's map does not hold** (the shapes of heap structures; control flow between
   statements; nets of concurrent processes; slices made by rewriting the program): P50-10, P51-22, P49-69, P49-71,
   P49-78, P50-19 (which states no mechanism). They would carry only to a map with one node per statement.
2. **Generating loop code, and loop optimisations for memory locality**, which act on an index space places do not
   have: P52-55, P52-78.
3. **Uses outside the subject** (security of message protocols, attribute grammars, formal-language problems):
   P50-22.
4. **How a tool shows advice to a person, and how one tool's own code is organised, tested and released**: P49-26,
   P52-70, P52-71, P52-73, P52-76, P52-77. No quantity or part of the kit answers to them.
5. **A way of working for whoever designs**, not a part of the kit (writing the model as a running prototype): P49-50.
   It is for the designer to take or leave.
6. **Laws about tables whose terms have no counterpart, which the earlier field file itself marked "as analogy, not
   as a result of the source"**: C50-13 (a split is lossless exactly when the shared columns determine all of one
   part; `MECHANISMS-DATA.md` lines 198-201 [opened]), C50-14 (facts known at different times in different tables).
   They would carry if each invariant of the code were listed with the places it mentions: then "a rule that can no
   longer be checked inside one part" (lines 210-211 [opened]) is computable for a cut.

### (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| one-file jobs among the owner's past jobs | 191 of 564 (33.9 %), 13.9 % of the hours | `units/kit-speed/MEASUREMENTS.md` line 437 [opened] |
| files per job | median 3, mean 7 | same, line 409 [opened] |
| files written once; by more than one thread | 78.6 %; 1.7 % | same, line 436 [opened] |
| largest piece of a job | 2.1 times the mean piece (median); 28 % of the work after the front (median), 21 % pooled | same, line 436 [opened] |
| commands over 60 s; a thread waiting alone on one | 21.6 % of work time; 15.8 % | same, line 434 [opened] |
| write turns; whole-file writes among them | 16.4 % of work time; 62 % | same, line 270 [opened] |
| a helper's time to its first write; launch | median 209 s (13 turns); 3.8 s | same, line 214 [opened]; C50-24 [account] |
| never counted on past jobs | which pieces were independent; read and write sets; the true span; start cost apart from own work | C50-24 [account] |
| turns of an agent on one issue | "upwards of 30 or 40" | P50-34 [account] |
| text shown per stage of a staged locator | 3,424, 698, about 190 lines | `agentless/paper.txt` 810-838 [opened] |
| default budget of a repository map | 1k tokens | P52-108 [account] |
| largest program sliced by the summary method | 51,000 lines of C | P50-14, P51-25 [account] |
| regrouping commits: window; size dropped as a merge | 200 s; more than 30 entities | P51-2 [account] |
| co-change query; all rules beforehand | about 0.5 s; several days | P51-6 [account] |
| batch test train | every 3 h; 1,000 sampled tests a change; union run over 6 h | `ch22.txt` 137-146 [opened] |
| edits above which a generating tool beats hands | about 500 | P51-68 [account] |
| bound on passes of a fixed-point loop in a spreadsheet | 100 by default | P49-55 [account] |
| a hash against a key in a build trace | 32 bytes against 4 | P49-41 [account] |
| cost of one thread start; chosen beat | 1.2 to 1.9 µs; 30 µs | P51-34 [account] |
| hand-parallelised reference set | 13 programs, 50,000 lines | `L9.txt` 484-486 [opened] |
| the conflict study's base | 9 projects, 3.4 M lines, 550,000 versions; tool of 5,200 lines | P49-17, P49-28 [account] |
| tables of other tools' and models' scores | not transcribed by the readers or here (CLAUDE.md rule 9) | P50-34 to P50-42, P51-40 |

### (c) Statements of `TRANSFER.md` that these accounts contradict or sharpen

1. Lines 63-64, 1216-1219, 1376-1377 ("the field on the structure of code has no account"; "Nothing is carried"):
   no longer so. 340 entries; this file.
2. Lines 295-296 (the margin as "the neighbour's side as fixed, read-only text"): sharpened by S1-8. A margin cut
   from the base text is valid only for reads whose last writer in the round is no one.
3. Lines 304-306 ("Pieces whose reach does not meet are landed in any order") and line 1297: sharpened by S1-43
   (clean as text is not clean: about 8 % of such merges failed build or tests in one record of teams), by S1-17 and
   S1-6 (what "do not meet" can mean and prove), and by S1-18 (a test for it without a run).
4. Lines 297-303 and 1302, and section 9, lines 1414-1427 (the five questions). In kind: (1) a program finds a
   superset where names resolve statically (S1-9, S1-10, S1-24); the links it cannot see are named (S1-15); (2) the
   size of the over-report is in no text; the texts' own examples reach the whole program; three numbers that give
   it are computable from the code alone (list (e) 1, 3, 4); (3) D98 is a rule with a named condition (S1-24) and a
   computable but imprecise test (S1-15), with a syntactic stand-in (S1-29); (4) the edges are S1-24's relation
   pairs with calls matched to returns (S1-10), at the costs of S1-10 and S1-14; (5) rings are one piece or a bounded
   number of passes (S1-32).
5. Lines 741-742 (reuse of a finished place by equal prefix, text and joins): sharpened by S1-35. The key has to
   hold the instruction's version and the hash of every text actually read; a key of the terminal inputs alone is
   unsound for a writer that is not deterministic.
6. Lines 395-396 and 1294 (preparation closed during a round): S1-32 gives the class for which closure loses
   nothing (static reads, kind of change known beforehand); S1-25 is a built system that extends its plan after
   every edit for the stated reason that the edit cannot be predicted; S1-20 names the measure (the discovered set).
7. Lines 311-315 (s "is the designer's to cut"): S1-14 puts a floor under s (precise locating does not
   parallelise); S1-39 gives a ceiling on useful width from what was counted (W/S ≤ 4.8 as jobs were then cut);
   S1-40 says a wider run is not guaranteed faster.
8. Lines 273-281 and 1298 (the size of a piece; "more pieces than workers"): two further rules for the same place,
   S1-7 (the outermost independent level) and S1-41 (split after k start costs, no estimate); S1-41's source reports
   fixed cut-offs failing on other inputs.
9. Lines 497-498 and 1301 (a look by a model as a claimable layer): S1-48's field denies such a look soundness and
   reports self-critique lowering results; S1-49 gives one measured case of a model-written check (right for 44 %).
10. Lines 477-483 and 1295 (few tries, then discard): supported by S1-37 and S1-47 (redo whole; regenerate);
    opposed under another condition by S1-48 (10 to 15 rounds against a sound critic raised the pass share).
11. Lines 898-908 (the opening rule of group 9 (a); "The share of misses at a given openness is not known"): S1-12
    has the rule in three forms and no threshold; S1-23 has one measured case of summaries first; S1-28 one product's
    budget.
12. Lines 563-567 (M from the pass share): S1-49 adds a bound from the selector (a plateau; a quarter of reachable
    cases lost at selection).
13. Lines 999-1000 (the merger session as the weak path): S1-47 gives the field's alternative (regenerate from the
    present base) and S1-44 a table for when.

### (d) New places where two or more mechanisms compete (the record has eleven)

| # | the place | the mechanisms | what would settle it |
|---|---|---|---|
| 1 | the size of a piece and when it is cut | one block per slot (S1-2); more pieces than slots, cut beforehand (record, group 1); the outermost independent level (S1-7); split on demand after k start costs (S1-41); a measured order (record, group 7) | the start cost of each kind of worker in tokens and seconds (Q3, Q13) and the spread of place times |
| 2 | what kind of answer the locator gives | a proved superset (S1-9 to S1-11, S1-24); a ranking by likelihood (S1-12, S1-23, S1-30, S1-31) | the discovered set per job for each, on the same jobs; whether a round may admit discovered places |
| 3 | a shared accumulating location | in the spanning piece, first (record); as a reduction, last (S1-5); behind a forwarding form (S1-47) | whether any piece reads the combined result during the round; how many such locations a job has |
| 4 | who draws the borders (adds to the record's row 11) | own places of output slices (S1-17); owner or folder (S1-45); the file and its summary (S1-29); a planner (S1-42) | the share of places in exactly one slice; the share of a job's edits that are body-only |
| 5 | a closed set of places or a growing one (adds to row 3) | static: ordered beforehand (S1-32); dynamic: extended after each edit (S1-25) | the share of places whose kind of change is fixed by the request; the discovered set |
| 6 | which summaries a worker sees | by global reference count (S1-28); by distance from its place (S1-12; record 9 (a)); by rank against the request (S1-31); by cause (S1-27) | reads of what was not given, per rule, on the same places |
| 7 | a change that spans borders | one piece with both sides, first (record, device (i)); a forwarding form so both names hold during the round (S1-47) | whether the code admits a forwarding form; the cost of the removing step |
| 8 | finding the fault of a join (adds to row 6) | a whole check per join; a batch, then each failing check per piece (S1-46); interference by slices, no run (S1-18); suspects by slices (S1-19); every pair joined in the background (S1-43) | a check's time against the number of pieces; the share of faults that need two pieces |
| 9 | a piece that is stale or conflicts | merged by a model (v2); regenerated (S1-47); cancelled on a new revision (S1-38); restarted or suspended (S1-33) | the cost of one piece against the cost of holding or merging |
| 10 | the loop through a check (adds to row 4) | many rounds against a sound critic (S1-48); few tries, then discard (record, group 3) | the miss share of the check for that kind of place; faults found later by number of tries |
| 11 | how many variants | from the pass share (record, group 4); up to what the selector separates (S1-49) | the cases in which a right variant existed and was not chosen |

### (e) What would have to be measured, cheapest first

By a program on code and history already on disk (no model, no tokens; each still needs his word as an experiment):
1. The share of places that lie in exactly one output's slice, per repository (S1-17).
2. For the places of past multi-file changes: the pairs a ladder of cheap tests proves independent (S1-3, S1-4).
3. The share of call edges, and of changed places, that the map must mark "maybe": dynamic dispatch, names from
   strings, files that are not code (S1-15).
4. |affected(W)| over the map's size for the written places of past changes, by plain and by matched reachability
   (S1-9, S1-10), and the places missed at distance 1, 2, 3 (S1-12).
5. From past changes' diffs: the share of edits that are body-only against signature, field, class or import
   (S1-24, S1-29); the candidate, discovered and false-positive sets where a plan was recorded (S1-20).
6. Reads by last writer in three classes, on past multi-file changes (S1-8); shared accumulating locations per
   change (S1-5).
7. Co-change rules on the repository's own history: recall and precision at loose and strict thresholds (S1-30).
8. The time of the summary stage and of one query on the map (S1-10, S1-14).

By running code in a container (no model):
9. Places that no test executes; the tests that reach each place (S1-16, S1-19).

With model requests (tokens; the record's own list, section 6, with these added):
10. The start cost of a worker of one request and of a session, in tokens and seconds (S1-41; Q3, Q13).
11. Inclusiveness and S-Ratio of a model-made starting set on our jobs (S1-23, S1-20).
12. What selection loses among passing variants; how often a model-written check is right (S1-49).
13. The miss share of a look by a model on planted faults (S1-48; the record's Q10).
