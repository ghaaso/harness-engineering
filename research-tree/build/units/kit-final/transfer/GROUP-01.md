# Group 1

70 blocks, from: S1 S2 S3a S3b S4a S5a S5b S6a S6b S7 S8b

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

### S2-1. Scatter over independent items by a rule; an implicit gather that keeps the input's order; the number of pieces a setting
- From: ACC-P37: P37-13, P37-19; ACC-C37: P37-30, C37-53; ACC-P39: P39-37, P39-52, P39-55, P39-68, P39-72, P39-81;
  ACC-P41: P41-45; ACC-O2: O2-21, O2-38, O2-43; ACC-O2b: O2b-18, O2b-23, O2b-35; FIELD-KIT-labsched: A7-051.
- In the field: a body is run once per element of an array, possibly in parallel, and the outputs are collected with
  no step written for it: for an output T inside the body an Array[T] is available outside, and "The ordering of an
  exported array is guaranteed to match the ordering of the input array" (X-257 line 7857); nested scatters give
  nested arrays (7927); the scatter variable is not exported (13774-13778). The cutting helpers have length laws:
  chunk(array, n) gives consecutive, non-overlapping pieces of n, the last of length(array) % n; zip needs equal
  lengths or raises an error; cross gives M*N (11183-11475). The number of pieces is a setting outside the
  description: `scattergather: split=8`, overridden by `--set-scatter split=2`, "to adapt parallelization according to
  the needs of the underlying computing platform" (X-246 lines 1574-1615; X-247 line 1124 shows 8 in the workflow and
  16 on the command line). One system sets it by rule: "four times as many chunks as the size of the thread pool"
  (X-250 L954). Aggregation is a product by default and a zip on request: two patterns, two datasets and two formats
  give 8 paths or 4 (X-246 157-163). A gather either raises on a failed piece or skips it; the default is to raise
  (X-241 1174-1204). Condition, as stated: "only feasible if data can be split into independent chunks"; read
  alignment can, variant calling cannot, "since all reads overlapping a position in the reference have to be
  considered jointly" (X-250 L356-357). Sizes in use: "an 8,000-wide step" and 25,000 container executions in one
  workflow, 5,000 genomes in one execution (reports, X-256 L421-425); "approximately 3 million tasks" of independent
  simulations and then a merge (X-254 356-360); 64,000 transcripts giving 11,872 items (X-259 L283); a thousand-fold
  speed-up of the client at collections of 100,000 elements (X-260 line 139).
- In the kit: group 1's cut. The list of places is an array made by a program; one request (or one cluster, S2-4) per
  element; the gather is by index and is done by a program, with no model turn to merge. As a rule the kit could
  follow: the number of pieces K is a setting of the run, not of the job's description (S2-40).
- Law carried: the order of gathered results is the order of the cut (the index is the join key); pieces =
  ceil(N / n) for N places at n a piece; a cut inside a cut (area, then place) gives nested lists of results.
  "Four times the pool" stands beside `TRANSFER.md`'s "twice the number of cores" (C1): pieces = c × slots with c
  from 2 to 4. No counterpart: the field's slots are a fixed pool; the kit's are a rate (R3), so "slots" is the width
  W the meter allows at that moment.
- Condition carried: independent chunks: met only for places that group 1 has made independent (inputs fixed, margins
  given); broken for a fault that belongs to two places, which is the field's "considered jointly" and goes to one
  piece (`TRANSFER.md`'s spanning piece). The default "raise" is met if a missing piece stops the landing; "skip"
  would be a silent loss.
- Size carried: the field's widths (8,000; 3 million) are far above any width R3 allows; its limit is
  "hardware-related" (X-256 L425-430), the kit's is the meter. With c of 2 to 4 and W of 4 to some tens [mine, from
  R3's illustration], K is 8 to about 100 pieces. To be measured first: Q12, and the share of places that must be
  considered jointly.
- Group: 1.
- Competes with, depends on: S2-4 (how many places one request carries), S2-32 (pieces re-cut during the run),
  `TRANSFER.md` section 5 rows 7 and 11. Depends on S2-6.
- Opened: account only.

### S2-2. The kinds of width a graph allows; the blocker; the width computed before the run
- From: ACC-P39: P39-35, P39-36, P39-37, P39-38, P39-39, P39-53, P39-54, P39-56, P39-59; ACC-P41: P41-1, P41-6.
- In the field: the degree of parallelism is "the number of concurrently running machines or threads at any given
  time" (X-250 L159). Three kinds. Task parallelism: only "tasks located on parallel branches"; "The maximum number of
  parallel tasks can be computed easily in advance by analyzing the workflow structure"; "fairly limited for
  workflows which are mostly comprised of sequential tasks" (L162-163). Data parallelism (S2-1). Pipeline
  parallelism: sequential steps run at once on different parts of the data, "similar to workers on an assembly line"
  (L360). A pipeline blocker "requires input data to be present as a whole before it is able to start execution"
  (sorting; variant calling after alignment): a point of synchronisation (L535, L421). One node per task "certainly
  isn't the optimal assignment if the tasks vary strongly in their computational cost"; "Additional resources could be
  assigned to slower tasks" (L421, L536). A dependent task "can start its execution as soon as the first data set
  required as input has been generated" (X-249 666-672); "as soon as at least one input record is available at each
  input port" (X-250 L920). Five ways two tasks run under one manager: sequential, concurrent, iterative, tightly
  coupled, steered from outside; the cyclic ones "are not often found in today's WMSs" (X-249 83-143). With constant
  rates of production and consumption the firing order is computed before the run ("pre-calculated firing rules,
  fastest execution"); with variable rates, during it (X-250 L957-984). Of the six systems the survey tabulates, the
  three that do data or pipeline parallelism run on one machine (L849-866). No sizes beyond the examples.
- In the kit: Q12 and the width a job allows. A job's graph of places gives its width before the run; the whole check
  and the spanning piece are blockers; writing, checking and landing form a pipeline in which a check may start on
  the first finished place.
- Law carried: greatest width = the largest set of places none of which waits for another, computable by a program
  before the start; the job's least elapsed time = its longest chain (`TRANSFER.md` group 6 point 2); a blocker waits
  for the slowest of its inputs. Pipeline rule: a check starts when its first input exists. No counterpart for
  "tightly coupled" (two tasks exchanging partial results): the kit has no talk between running workers
  (`TRANSFER.md` group 10).
- Condition carried: computable in advance only for a graph fixed before the run; under S2-42 it is computable per
  segment. The static firing order has no counterpart: the time of a place varies.
- Size carried: none in the field. To be measured: Q12; the number and position of blockers in a job.
- Group: 1.
- Competes with, depends on: S2-8 (barriers); `TRANSFER.md` group 2 point 5 (a closed round is itself a blocker);
  section 5 row 5 (starting on what is not yet checked).
- Opened: account only.

### S2-3. Release by inputs: the graph of who uses what is the only order, and it has no ring
- From: ACC-P37: P37-18; ACC-P38: P38-24; ACC-P39: P39-1, P39-5, P39-46, P39-48, P39-66, P39-67; ACC-C37: C37-54,
  C37-55; ACC-O2: O2-18, O2-40; ACC-O2b: O2b-2, O2b-3, O2b-24; FIELD-KIT-labsched: A7-034, A7-037, A7-041.
- In the field: the order of steps is not written; it follows from who uses whose output. "The execution engine may
  execute a call as soon as all its inputs are available ... as soon as - but not before" (X-257 7579); evaluation
  "depends on the availability of their dependencies, not on the linear orderering of the statements" (13961); "When
  jobs are ready to run (their parent jobs have completed) DAGMan releases jobs" (X-253 220-224); "Parallel execution
  of steps is permitted and encouraged whenever multiple steps have all of their inputs satisfied" (X-256 L399-404);
  one task for each input value received (X-245 ov:69-71). Snakemake works backward from the file that is wanted: a
  rule whose output pattern matches is applied and its inputs become wanted, "until all input files of all jobs are
  either generated by another job or already present" (X-247 381-382); the whole graph is built "upfront, before the
  first job is executed" (1131). An order that carries no data is stated apart: `after` (X-257 7581), or an empty
  flag file touched on success (X-246 1411-1418). In Parsl "Futures are the only synchronization primitive" and a
  graph of n tasks and e edges is executed in O(n + e); a transfer is one more task of the graph; a failed dependency
  fails its dependents (account). Law: "It must be possible to organize all of the statements within a scope into a
  directed acyclic graph" (X-257 2679); a ring "would result in a deadlock" (13872); the cure given is two separate
  scatters over the same input (13926). Size: building the graph is linear in the jobs: 0.2 s and 2.88 MB for 11
  jobs, 60 s and 1.1 GB for 90,000 jobs, on one core of a 1.6 GHz processor (X-247 1170-1171).
- In the kit: the dispatcher's release rule, and group 1 point 1 ("all of whose inputs are fixed before it starts"). A
  place is released when every text it reads is fixed: the base text, its margins, the spanning piece's result. No
  model turn orders the places.
- Law carried: ready(place) = all its inputs exist and are fixed; the order is the partial order of the graph and
  nothing else; an order without data is an edge written as such. Cost of planning by a program [mine, from the
  field's figure]: about 0.7 ms and 12 KB a job, so a job of 1,000 places is ordered in under a second and for no
  tokens. A failed place holds its dependents without running them.
- Condition carried: no ring: met if places that read each other in a ring are one piece (`TRANSFER.md` section 9,
  question 5); how often that happens cannot be known before the structure of code is read (group S1). The whole
  graph before the start: broken where work is found while working (S2-42).
- Size carried: as above. The field gives no time saved by it. To be measured: the share of edges a program can find
  (`TRANSFER.md` section 9, question 1).
- Group: 1.
- Competes with, depends on: a planner that names the order (section 5 row 11); S2-42; S2-25 (a plan fixed before the
  run).
- Opened: Parsl paper `parsl\text.txt` line 147 (the cache key only); the rest account only.

### S2-4. Small tasks clustered into one submission: the fixed overhead paid once, against what a failure then costs
- From: ACC-P37: P37-5; ACC-C37: P37-33; ACC-P38: P38-1, P38-2, P38-3, P38-4, P38-5, P38-6, P38-7, P38-10, P38-26,
  P38-34, P38-43; ACC-P39: P39-49, P39-58; ACC-O2: O2-28, O2-35; ACC-O2b: O2b-16.
- In the field: every submitted job pays a fixed overhead (scheduling, transfers, notifications, book-keeping): "The
  overhead of running any job on the grid is usually 60 seconds or more"; "your jobs should run at least 10 minutes,
  to make the various delays worthwhile" (X-243 lines 26-33). So small tasks are merged, at planning time, into one
  job that pays it once. Forms: per level of the graph and per kind of task, by a number of tasks per cluster or a
  number of clusters, the second winning (74-263); by run time: sorted by decreasing run time and packed into bins up
  to a maximum, or spread over a fixed number of clusters, always adding to the one with the shortest summed run
  time (287-320), because with unlike run times "the benefits of job clustering may be lost if all smaller jobs get
  clustered together" (271-274); by a label, any sub-graph, run in topological order (414-456). A cluster's tasks
  run one at a time (stated advantages: "more efficient execution of short running tasks", fewer transfers "if the
  tasks it manages have common input", X-253 313-341) or under a master with workers. Snakemake: "a connected
  subgraph with the same group id" is one job (X-246 1648); its request is the sum over each parallel layer, the
  maximum over the layers, and for run time the sum of the layers' maxima (774-777); the number of subgraphs per
  submission is a setting (X-247 602-618). The counter-law: "As the size of the task cluster grew, so did the cost of
  fault recovery"; cluster size was "dynamically adjusted ... based on the observed failures" (X-254 220-226). Sizes:
  "improved by over 90%" with appropriate clustering (X-254 215-219); "as much as 97% of the workflow completion
  time" (X-253 557-558); about 470 million tasks submitted as about 22,000 jobs (X-253 1031-1045; its Table 1 prints
  21,912). A hint `short_task` permits an engine to "batch together multiple short_tasks" (X-257 6434-6436).
- In the kit: what one request carries (`TRANSFER.md` section 5 row 7; group 1 point 4). The fixed overhead of a
  request is the read of its prefix (R1) and the request's own latency; a cluster is several places of one area
  written by one request over one prefix.
- Law carried [mine]: the overhead share of a request carrying n places = P·w / (P·w + n·p), w the weight of a
  cached read on the meter (Q3). The field's rule (overhead at most a tenth of the work: 60 s against 10 minutes)
  gives n ≥ 10·P·w / p. Balanced clusters: by expected tokens per place, largest first, each into the lightest
  cluster. What recovery costs: if one faulty place voids its request, a request of n places is lost with chance
  1 − q^n.
- Condition carried: the tasks of a cluster are "of same type" and independent (met inside one area by group 1);
  "appropriate" clustering only. Whether a failed place voids the others of its request is a choice of the kit's
  side (each place has its own check); whether places written in one request fail together is not known
  (`TRANSFER.md` row 7 asks it).
- Size carried [mine, a derivation]: with `TRANSFER.md`'s illustration (P = 20 K, p = 2 K), n ≥ 100·w: 100 places a
  request if a cached token weighs like a fresh one, 10 at w = 0.1, 1 at w = 0. At q = 0.9 a request of 10 places is
  wholly clean 35 % of the time. Q3 sizes one side and Q8 the other; neither is measured.
- Group: 1 (point 4) and 7 (the size of a piece).
- Competes with, depends on: groups 3 and 4 (selection and discard per place want one place a request); S2-32;
  S2-11 (one slow place holds its cluster). Depends on Q3.
- Opened: account only.

### S2-5. The threshold below which work is not spread
- From: ACC-C37: C37-4, C37-5, C37-21; ACC-O2: O2-39; and, for its sizes, entries carried elsewhere: ACC-P38: P38-1;
  ACC-P41: P41-21; ACC-C37: C37-3; FIELD-KIT-labsched: A7-008, A7-035.
- In the field: below a size the work is done in one place. Spark lists files at the driver itself up to 32 paths
  and above that "with another Spark distributed job" (X-261 4874-4878); a small single-partition fragment "can run
  in a single task, skipping the shuffle ... This avoids the scheduling overhead of an unnecessary shuffle for small,
  low-latency queries" (4489-4493; off by default); a sort with a limit stays in memory under a threshold
  (4009-4013). Snakemake runs named rules "on the host node" and does not submit them (X-246 1500-1520). The measured
  edge of spreading: "100 s tasks that consume and produce 1 MB of data run with 90% utilization on 512 workers";
  "either reducing the amount of data being transmitted or the degree of parallelism can lead to better utilization
  for shorter tasks" (X-238 line 448). Parsl's guide to its executors: "task-duration / # nodes [sign lost] 0.01:
  e.g., on 10 nodes, tasks [sign lost] 0.1 s"; above 1,000 nodes, task durations of a minute (`parsl\text.txt` lines
  322-325 [opened]; the signs are lost in the copy and by the example read "at least"). A fresh interpreter per
  call: "overheads may dominate the execution for short running tasks (e.g. less than 30s)" (Work Queue manual,
  account). Growing a pool to full width "with small tasks ... can waste a lot of resources due to executor
  allocation overhead" (X-261 3164-3166).
- In the kit: the gate between a job done in one hand and a job that is cut and spread (group 1's limit: "a job of a
  handful of places has nothing to balance").
- Law carried: work is spread only where (work per unit) / (overhead per unit) is above a set ratio, and the ratio
  needed rises with the width. Parsl's form reads [mine] as seconds per piece ≥ 0.01 × W; `TRANSFER.md`'s rule from
  C12 (concurrency at or below the seconds per task) is the same law with the constant 1. In tokens it is S2-4's
  n ≥ 10·P·w / p: an area with fewer places than that gains nothing from a prefix of its own.
- Condition carried: the field's overheads are a task's start and its transfers. The kit's are the prefix read, the
  setting up of copies and checks by programs, and any planning turn. The dispatcher's own cost per task
  (milliseconds, S2-19) does not bind.
- Size carried [mine]: with a place of 30 s, the C12 form allows W up to 30 and Parsl's up to 3,000; the two rules of
  the field differ by two orders because one of them counts a store on a database (S2-19). The meter (R3) binds
  below both. The threshold in tokens is the one that binds, and it hangs on Q3.
- Group: 1 (its limit).
- Competes with, depends on: S2-4, S2-22. Depends on S2-19, Q3, Q13.
- Opened: `parsl\text.txt` lines 322-325.

### S2-6. The unit sees only declared, unchanging inputs, and works in a place of its own
- From: ACC-P37: P37-17; ACC-C37: P37-22, P37-24, P37-25, P37-26, P37-34, C37-42; ACC-P39: P39-19, P39-63, P39-64;
  ACC-O2: O2-34; ACC-O2b: O2b-12; FIELD-KIT-labsched: A7-024, A7-034, A7-038.
- In the field: a task sees what is declared to it and nothing else. "Parsl Apps must be pure functions, acting only
  on their input arguments"; global variables cannot carry information: "a price paid to allow for easy movement of
  tasks among execution resources"; an app "is executed in a distinct environment that only has access to local
  variables" (account). Remote functions "operate on immutable objects ... their outputs are determined solely by
  their inputs. This implies idempotence, which simplifies fault tolerance through function re-execution" (Ray,
  account). "In WDL *all* types represent immutable values ... a File represents a logical 'snapshot' of the file at
  the time when the value was created. It is impossible for a task to change an upstream value" (X-257 570). Inputs
  are localised "prior to evaluating any expressions"; equal resources once; names kept; read-only (a must from WDL
  2.0) (4593-4633). "Each tool invocation uses a separate working directory, populated according to the CWL tool
  description" (X-256 L284-289); each rule may carry its own software environment, "isolated and independent"
  (X-247 418-423). Shadow directories: each execution in a temporary directory of its own; "Once the rule
  successfully executes, the output file will be moved ... to the real path" (X-246 1373-1395). Written files get "a
  random file name in a temporary directory so as not to conflict with any other task output" (X-257 8873). One
  file-system context per invocation: "moving an evaluation must not change the resource denoted by a File value"
  (6992). Only declared outputs are visible to the caller (4894, 7635). Text from outside is kept out of the
  command: with `env` the engine escapes it, `single_quote(escape(...))`, because "A bad actor could construct a
  string to pass into a task ... this can happen even if only validated workflows are allowed" (5028-5059); a class
  name "taken from the data being read" can load an arbitrary class unless an allow list is set (X-261 5198-5208).
  "Credentials never enter the task environment" (X-245 ag:511). No sizes.
- In the kit: group 1 point 1, and the shipped rule that workers propose and never write. A request's whole input is
  the text a program assembled for it; its output is a proposal in a place of its own, applied by a program on
  success.
- Law carried: output = f(declared inputs) only; inputs are snapshots fixed when the request is built; a second run
  from the same snapshot is always allowed, which is what makes S2-30's retries and S2-11's second copies safe; text
  taken from the repository or from the request enters a prompt as quoted data, never as instruction.
- Condition carried: purity is broken in one respect: a model's output is not determined by its inputs (it differs
  from run to run; the platform's). What holds is "no input other than the declared". Read-only inputs: met if the
  worker has no tool that writes (a choice); broken for a held session with tools. Escaping "mitigates this problem
  almost entirely" (5056), not wholly; the same is true of quoted text in a prompt, and no text read measures it.
- Size carried: none. To be measured: registered reads of what was not given (`TRANSFER.md` measurement 14).
- Group: 1 (point 1).
- Competes with, depends on: S2-38 (opening on demand needs a worker with tools), S2-10 (a resident worker holds
  state between calls). Depended on by S2-11, S2-28, S2-30, S2-35.
- Opened: account only.

### S2-7. The central channel carries references, not values
- From: ACC-P38: P38-43, P38-46; ACC-P41: P41-17, P41-50; ACC-C37: C37-3; ACC-O2: O2-4, O2-39; ACC-O2b: O2b-26,
  O2b-36, O2b-46; FIELD-KIT-labsched: A7-025, A7-031, A7-045, A7-051.
- In the field: what passes through the one central process is kept small; large things go beside it and a reference
  goes through. Dask: "Queues are mediated by the central scheduler ... everything you send will be routed through a
  central point", so the data is scattered and its future is sent (account); "it is wise not to send large objects"
  (X-241 2393-2485); a client may talk "directly to the workers" (800-872). Colmena: a value above a threshold is put
  in a store and replaced by a proxy, resolved at first use and fetched in the background before the task starts;
  "for small inputs (<10 KB), the additional cost ... is larger than the cost of passing the input data through the
  Task Server"; a benefit above about 0.1 MB; results from more than 100 nodes took up to 100 s without it and a
  constant time with it; at 1,024 nodes 100 ms against 100 s (X-238 401-447). Ray keeps object locations in its
  store and not in the scheduler, "because involving the scheduler in each object transfer is prohibitively
  expensive" (account). Spark caps what is collected at the driver: "Jobs will be aborted if the total size is above
  this limit", 1 g (X-261 220-230); small local data stays at the driver under 48 MB (3823-3827). Status travels as
  events in a key-value store in place of "millions of job status files" (Flux, account); all outputs are streamed
  into one file (HyperQueue, account); a job script lists at most 100 files (X-246 1421); forwarding cut output files
  "by a factor of 60" (X-253 1031-1045). Planned: "only store a universally unique identifier ... the data for a
  given analysis step will be fetched as required" (X-260 207-209). AiiDA: what is queried in the database, what is
  large in a file repository (X-237 272).
- In the kit: the coordinating window and the ledger (`TRANSFER.md` section 0 point 2; CLAUDE.md rule 5, "keep a
  coordinator's window small" [record]). What a worker returns to the centre is a handle and a few facts; the text
  goes to a store that programs read.
- Law carried [mine]: cost at the centre grows with (what is routed through it) × (the later turns that re-read it).
  A token placed in a window of many requests is paid Q6 times (13 to 39), so the crossover is lower than the
  field's: a value is passed by handle when its tokens times the re-reads it would get exceed the tokens of the
  handle and of one fetch. The field's cap with abort has a direct counterpart: a cap on what a worker returns to
  the centre.
- Condition carried: a store that workers and the centre both reach (met: files). A proxy "resolved when first used"
  needs a worker that can fetch (a tool call, S2-38) or a program that puts the value into the request before it is
  sent (met for a worker of one request).
- Size carried [mine]: the field's crossover of 10 KB is about 2.5 K tokens at four characters a token; weighed at
  Q6 = 13 the same crossover falls near 200 tokens. The characters per token are not measured here.
- Group: 1 (what stays shared) and 9.
- Competes with, depends on: S2-38; `TRANSFER.md` group 8 point 1 (the record must be sufficient: a record of handles
  alone is coarse). Depends on S2-36.
- Opened: account only.

### S2-8. No barrier between waves: the next task starts as each one finishes
- From: ACC-P41: P41-19, P41-32; FIELD-KIT-labsched: A7-020, A7-024.
- In the field: when tasks run in groups one after another, "We call this group of tasks a 'generation'"; the least
  time is generations × task duration (128 one-core tasks of 10 minutes on 64 cores: 2 generations)
  (`radical-pilot\text.txt` line 185 [opened]); overhead and idling were "inversely proportional to the number of
  generations ... when tasks of one generation terminate, those of the following generation immediately starts
  executing. This eliminates the idling of cores for all generations but the last one" (line 430 [opened]). Ray:
  rounds closed by a global barrier against tasks gathered as they finish: 22.6K against 22.3K steps a second on 1
  CPU, 208K against 290K on 16, 2.16M against 4.03M on 256, "up to 1.8x"; `wait` returns the first k results or a
  time-out (account). Colmena: utilisation near 100 % for most of a run on 1,024 nodes and 85 % for the whole run,
  "the largest source of underutilization resulting from the trailing tasks"; cures named: checkpoint, or split
  tasks into smaller steps so that the decider can use "intermediate results to decide whether the computation
  should be continued" (X-238 321-325). DeepDriveMD: with stages one after another, 119 of 120 GPUs stand idle
  while the model trains; with every stage running continuously, 1.5 times the data an hour and 8.4 and 74.9 times
  the training and inference iterations an hour (X-239 243-251).
- In the kit: the round. `TRANSFER.md` group 2 point 5 closes the set of places for a round; this is what the end of
  a round costs.
- Law carried: with a barrier a round of W places lasts as long as its slowest place, and the slots are busy for a
  share E[T] / E[the largest of W times], which falls as W and the spread of times grow (Ray: no loss at 1, a factor
  1.4 at 16 and 1.87 at 256). Without a barrier a slot takes the next ready place at once and only the job's last
  places trail.
- Condition carried: the field's loss is idle machines. In the kit an idle slot spends no tokens: the loss is
  elapsed time, and tokens only where the wait outlasts the cache, since a prefix lapses 5 minutes after its last
  hit (Q4) [mine]. "Immediately starts" needs ready work at hand (S2-23).
- Size carried: Ray's ratios belong to its simulators' spread of times. For places the spread is not measured
  (`TRANSFER.md` measurement 12).
- Group: 1 and 5.
- Competes with, depends on: `TRANSFER.md` group 2 point 5 (preparation closed during a round) and section 5 row 3;
  S2-11 (a second start shortens the slowest); S2-42.
- Opened: `radical-pilot\text.txt` lines 185, 430.

### S2-9. A model step as an ordinary task of the graph; "agentic map-reduce"
- From: ACC-P39: P39-13, P39-14, P39-16, P39-17, P39-31, P39-32, P39-33.
- In the field (a design record and preview documentation of one workflow engine, 2026; nothing in it is measured):
  a model step is made "a process-like primitive" that "declares inputs and outputs, renders a prompt, calls a
  language model, and emits a result. Every agent run is an ordinary Nextflow task, so it receives work directory
  isolation, parallelism, retries, caching, and lineage" (X-245 ag:14); "one invocation per input record, executed
  as a TaskRun, so parallelism, caching, resume, retry, lineage and reporting are inherited rather than rebuilt"
  (ap:81). "A single agent with one long context does not survive a real workload; the pattern the field is settling
  on is agentic map-reduce: plan, shard deterministically, map agents in parallel over bounded shards, then reduce.
  It gives coverage by construction and keeps cost proportional to the relevant work rather than to the size of the
  input" (ap:20). "Put agents where reasoning is required -- synthesizing the decomposition function, inspecting the
  shards, and the reduction. Everything else is deterministic" (ap:22). Tools are declared and "An agent only
  receives the tools it declares"; a tool call is run by the engine as a task, and "If the ... task fails, the agent
  run also fails" (ag:219, 267). The answer is typed: "provided to the agent as a JSON schema, and the agent's
  response is validated against the schema" (ag:191). Bounds: 20 iterations, 120 s a request, tool output over 32 KB
  passed as a path (ag:381-393). A test of whether a step needs a model at all: it "fails to qualify as agentic if,
  given identical input with a perturbed intermediate result, it does not alter its execution strategy" (ap:127).
  Left out on purpose: memory across invocations, agents calling agents, "Cost tracking, token budgets", partial
  output (ap:89-96).
- In the kit: the kit's own form, stated from the field's side: a model request as a node of a graph that a program
  runs. The "decomposition function" is a third way beside the two of `TRANSFER.md` section 5 row 11: a model writes
  the rule that cuts, and a program applies it to every shard.
- Law carried: one record in and one result out for each invocation; cost in proportion to the relevant work, by the
  construction of the shards; coverage = the union of the shards, by construction. The perturbation test as a rule: a
  step whose course does not change when an intermediate result is perturbed is a program (`TRANSFER.md` 4.3, the
  particular of A3).
- Condition carried: bounded shards (group 1's cut); a schema for every answer (met by choice); the inherited
  guarantees rest on S2-6 and S2-28. The record holds no token budget: R3, the quantity that binds the kit, has no
  counterpart in it.
- Size carried: none measured; the bounds are defaults. 32 KB is about 8 K tokens [mine].
- Group: 1 (and 10: composition "is via channels", never agent to agent).
- Competes with, depends on: section 5 row 11; R1's worker of one request against a tool loop of up to 20 requests
  (inside the loop Q6 applies). Depends on S2-14, S2-28, S2-36.
- Opened: account only.

### S3a-2. Coupling handled at the cut: coupled units in one hand, their users after it
- From: `FIELD-KIT-agents.md` A8-046 (B1 s.3.4, fig. 3), A8-048 (B1 mechanism 2, the paired case), A8-062 (B2 fig. 3,
  appendix D); `ACC-O3` O3-29 (storm l.702-707), O3-32 (l.708-898), O3-36 (caid l.567-578).
- In the field: the manager's rule: "Split the overall implementation work into up to k major tasks ... Make sure
  the high dependent files are in the same major task. Try to split ... at file level first"; a function-level split
  only for a file with a disproportionate number of open functions, with "non-overlapping sets of functions" (O3-29;
  the same words in CAID, O3-36); files with strong or circular dependencies "are grouped together and assigned to
  the same engineer" [opened caid l.65]. The paired case: seeing the coupling at the cut, the manager "packs utils.py
  and async_utils.py into a single assignment and explicitly sequences downstream consumers against it"; it passed
  first review, where separate copies met the coupling at the merge and reworked it (timelines of about 20 and 40
  minutes; one case, A8-048). Law as stated: "once the manager can no longer partition the repository into disjoint
  units, additional engineers create contention faster than useful parallel work" [opened storm l.569]. Sizes: at 4
  writers 91.4 % of tasks are single-file, yet 50.0 % carry dependency signals and 21.7 % of first-round tasks
  overlap another's file scope; at 8, 85.1 % and 35.1 %; first-round overlap against the rejected-review rate:
  r = 0.28 overall, r = 0.78 within 8 writers [opened l.569]. Pass rate by coupling stratum, low / medium / high:
  shared workspace 97.7 / 94.4 / 70.9; one agent 77.7 / 81.6 / 59.5; separate copies 82.1 / 89.0 / 36.3 [the nine
  values opened l.518; their assignment by the account]. CAID, one repository: 2 engineers 0.0 %, 4 engineers 92.1 %
  (distinct files), 8 engineers 44.3 % (several on different functions of one file): the fall comes "from a
  delegation that ignores the ownership boundaries of the file-level" [opened caid l.984]. One agent stays level or
  ahead on small self-contained repositories (chardet 99.7 against 22.1 in the shared workspace); "when task
  boundaries align perfectly with file boundaries, isolation incurs no penalty" (O3-32). Conditions: the coupling
  figures are "proxy measurements"; no repeated runs.
- In the kit: `TRANSFER.md` group 1, point 2 (what spans borders gathered into one piece, done first), here measured
  at the grain of files with a model as the cutter. As a rule: units the map joins go into one piece; pieces that
  use it start after it; the width a job is given is at most the number of disjoint pieces the cut yields.
- Law carried: useful width is bounded by the count of disjoint units; past it refusals grow faster than landed
  work (S3a-1's sizes). "Dependency signal" becomes an edge of the map; "file scope" the piece's reach.
- Condition carried: the cuts measured were made by a model reading the repository; a cut by a program from the map
  was not measured. Whether a program finds the coupling a manager missed is the field of group S1.
- Size carried: with 91 % of tasks in single files a fifth of first-round tasks still met another's scope at 4
  writers, a third at 8. The kit's counterpart, the share of pieces whose reach meets another's at a given width,
  can be counted from the map before a run, with no model.
- Group: 1
- Competes with, depends on: `TRANSFER.md` section 5, row 11 (who draws the borders); S3a-1 and S3a-6 act where the
  cut failed.
- Opened: storm l.518, 569; caid l.65, 984.

### S3a-4. A unit starts only when what it depends on has landed; stubs first; levels and their barrier
- From: `FIELD-KIT-agents.md` A8-059 (B2 mechanism 1), A8-063 (B2 fig. 4, 5); `ACC-O3` O3-28 (storm l.696-698),
  O3-35 (caid l.550-566), O3-37 (caid l.580-637); `ACC-P48` P48-5 (SWE-AF l.92-94), P48-10 (l.180-199).
- In the field: CAID's manager builds a graph of units (files from imports and from which files the tests
  exercise). "A unit v_j is eligible for delegation only if all its dependencies have been satisfied: Ready_t(v_j)
  iff for all (v_i, v_j) in E, v_i in C_t" [opened caid l.63]; the reason: "allowing agents to split tasks
  arbitrarily causes them to miss important parts" [l.63]. Priority goes to tasks that "enable earlier test
  execution, expose more evaluation signals, or lie closer to the upstream end of the dependency chain" [opened
  l.66]. Before any delegation the manager runs test collection, adds "all the undefined functions ... with clear
  docstrings and pass statements" and commits; it never implements them (O3-28; O3-35). For open-ended work: no
  delegation by rubric node, one writer per file, "each task group should include both implementation and execution
  steps" (O3-37). SWE-AF sorts issues into levels by Kahn's algorithm: "a cyclic plan is a hard failure" (P48-5);
  a level's issues run together, then ten gate steps (classify into five outcomes, merge, integration test if
  flagged, debt, split, replan, checkpoint, advance): "No level starts on a dirty foundation"; "A level of 5 issues
  can spawn 10-20 agent invocations in parallel" (P48-10). Sizes: which unit is given out decides much: two runs on
  one repository reached 8.7 % and 34.3 %; the better one assigned the central file, the other never did (A8-063;
  34.3 [opened l.332]). Review (eight repositories, development stage): manager review every round 60.2 % at
  3689.1 s; engineers verifying themselves 55.1 % at 2243.9 s; told to favour speed 54.0 % at 1908.6 s [opened l.439].
- In the kit: the dispatcher's start rule. The stub commit is the spanning piece in small: the interfaces are fixed
  as text before any writer starts (`TRANSFER.md` group 1, device (i)).
- Law carried: Ready(v) if and only if every piece v takes an input from has landed. V becomes the pieces, E the
  map's edges between pieces; once the spanning piece has landed E is empty for pieces that do not meet. Under a
  level barrier a level lasts as long as its slowest piece (S3a-29's "max" term); the per-unit rule has no barrier.
- Condition carried: a graph from imports is what the kit's map gives; "which tests exercise which files" needs a
  run or coverage data: not had. A ring of units is one piece (CAID) or a failure (SWE-AF).
- Size carried: none derivable. The two forms differ by the waiting at the barrier, and "the text gives no figure
  for time spent waiting at the barrier" (P48-10's reader).
- Group: 1
- Competes with, depends on: the level barrier against readiness per unit (list (d)); `TRANSFER.md` group 2,
  point 5 (a round closed while it runs is a level); depends on S3a-2.
- Opened: caid l.63, 65, 66, 332, 439. The others: account only.

### S3a-7. The neighbour's finished change as a short description; the count of faults that belong to two
- From: `FIELD-KIT-agents.md` A8-050 (B4 the metric), A8-051 (the oracle message), A8-052 (the mined tier), A8-053
  (the grading fault).
- In the field: with F_i the tests failing with patch i alone and F_blind those failing after the join, "both sets
  come from the same combined test suite", the interference is F_blind without the union of the F_i; "using
  different tests for individual and merged patches can falsely suggest interference" [opened passes-alone l.115].
  The cause named: one patch changes an interface or invariant the other relies on, and the join is clean as text.
  The message describes the completed change ("the new helper names, required arguments, or return types"),
  "averaging about 130 tokens"; "the mean interference count fell from 2.50 to 0.04, a 98% reduction"; "the result
  assumes a complete and accurate description of the change" [opened l.161]. For return-type changes an agent that
  saw the new interface "still averaged 0.13 failures per run" [opened l.160]. On 12 real helpers: "105 of 108 blind
  runs show interference" [opened l.227]; "97% interference and 82% recovery using an oracle message" [opened l.199;
  the account's "89 of 108" was not found in those words]. In reviewed history: 685 pull requests gave 4,262
  candidate pairs and 417 valid ones (of the rest 36 % conflicted as text, 33 % had an invalid base) [opened l.153];
  "among 834 runs on 417 mined Django pairs, only one showed interference after correcting the grading procedure";
  "the constructed failure rates do not estimate how often these problems occur in practice" [opened l.18]. Cannot:
  messages during ongoing work; more than pairs: "a failure may require three or more changes to occur together,
  even if every pair works correctly" [opened l.196].
- In the kit: the margin of `TRANSFER.md` group 1, with its size and its condition; and the kit's count of faults
  that belong to two places (the record's measurement 15).
- Law carried: D = F_joined without the union of F_alone, every term on the same checks. A piece's own checks run
  alone and the whole check run joined are different suites: by the field's rule that difference alone makes a
  false count.
- Condition carried: the neighbour's change is finished and described completely. The kit meets it only by order
  (the spanning piece first, S3a-4), not by a message between pieces at work (S3a-10). A description did not remove
  every return-type fault. Three or more places: not covered.
- Size carried: [mine] about 130 tokens of margin per changed neighbour: three neighbours add about 400 tokens to a
  request. The effect (98 %, 82 %) is for constructed settings; in reviewed history the fault appeared once in 834
  runs, so how often the kit's jobs hold it is to be measured.
- Group: 1
- Competes with, depends on: depends on S3a-4 (order) and S3a-2 (who the neighbours are).
- Opened: passes-alone l.18, 115, 153, 160, 161, 196, 199, 227.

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

### S3a-29. The whole graph planned in one request, independent calls run at once; the law of its latency
- From: `ACC-O3` O3-17 (LLMCompiler l.172-418, 810-815), O3-19 (l.419-426), O3-21 (l.440-535), O3-22 (l.167-169,
  791-801, 869-879), O3-23 (l.817-918), O3-25 (l.1043-1066), O3-26 (l.1067-1069).
- In the field: a planner writes every call of a question in one plan, later calls taking earlier outputs by
  reference ("$id"); a fetching unit starts each task when what it depends on is done; the step-by-step agent makes
  one model call per tool use. The planner's rules: "Each action MUST have a unique ID, which is strictly
  increasing"; "Ensure the plan maximizes parallelizability"; "Only use the provided action types"; a join is the
  last action (O3-25). Law (O3-23): step by step T_R = sum over i of [T_P(P_i) + T_E(E_i)]; planned T_C = sum over
  i of T_P(P_i) + max over k of T_E(E_k); the speed-up T_R / T_C lies between about 1 (planning dominates) and N
  (execution dominates and the N tasks are equal); "it is crucial to (i) reduce the planner overhead and (ii)
  minimize the occurrence of stragglers". With the plan streamed, a task starts as soon as its line is written
  (O3-22). For calls that depend on each other the whole graph is planned once, against one model call per layer
  for a provider's parallel calling, which "plans only immediate parallelizable tasks" (O3-19). Sizes (input /
  output tokens per question, step by step then planned): 2,900 / 120 and 1,300 / 80 (two calls at once); 20,000 /
  230 and 2,800 / 115 (eight); 46,000 / 470 and 9,200 / 340 (search with arithmetic that depends on it). Latency:
  7.12 to 3.95 s (1.80x); 20.47 to 5.47 s (3.74x for eight-way work); 35.90 to 16.69 s (2.15x). In the eight-way
  case the planner (1.88 s) and the final answer (1.62 s) are "more than half" of the latency, and the slowest
  search takes 1.13 s against a mean of 0.61 s. Streaming gains 1.01x, 1.03x and, where tools are long, 1.30x.
  Looking before deciding (a web shop, O3-21): all ten found items opened at once, then one chosen: 48.2 % success
  in 10.48 s, against 19.8 % in 5.98 s step by step and 38.0 % in 1,066 s for a tree search of up to 30
  trajectories. Conditions: the latency law is stated for independent calls only; one benchmark was built so that
  every search succeeds, to measure decomposition alone (113 questions, 2 to 5 tasks at once; O3-26); the planner's
  examples "only include plans, not observations".
- In the kit: R1 as measured by others on tool-calling jobs: a loop that re-reads its growing history, against one
  planning request and calls at once. Groups 1 and 2 of `TRANSFER.md`.
- Law carried: T_level = T_plan + max over k of T_piece(k) + T_join; the gain over one line is at most N and falls
  toward 1 as T_plan + T_join grows against the slowest piece. P_i becomes what a model still plans (after a
  program's cut: the spanning piece); E_k the pieces; the "max" is the term the record's lap rule (group 2,
  point 4) acts on.
- Condition carried: the field's E_k are tools without side effects; a piece of code is itself a model request, so
  T_E is a request's time (Q13) and each E_k costs tokens.
- Size carried: [mine] input tokens, step by step over planned: 2.2, 7.1 and 5.0 times for 2, 8 and 2 to 5 calls:
  the factor grows with the number of calls one loop strings together (Q6 for jobs of this kind).
- Group: 1
- Competes with, depends on: S3a-31 (planning in rounds), S3a-21 (a chain of planners), S3a-33 (starting early).
- Opened: account only.

### S3a-52. Stages joined by queues: the rate, delivery more than once, what each stage must load
- From: `FIELD-KIT-learning.md` A8-040, A8-041 (D17 mechanism 2).
- In the field: "The filter, pipe, or shared resource with the lowest capacity limits that rate" [opened
  azure-pipes l.39]. A stage can send its result and fail before saying so: "Design each filter to be idempotent
  ... retrying an image-watermarking step shouldn't add another watermark" [opened l.53]; undoing is by recorded
  compensating actions, not one transaction [opened l.42]; "have producers slow down or pause when the pipeline
  can't keep up" [opened l.47]; "Matching data schemas alone don't make steps interchangeable" [opened l.31]; "If
  filters use external state ... Every filter has to load, operate, and persist that state, which adds overhead"
  [opened l.56]. Parallel instances and retries change the order. No sizes.
- In the kit: `TRANSFER.md` groups 1 and 8: stages of programs and one-request workers.
- Law carried: the job's rate is the least of the rates of its stages and of what they share.
- Condition carried: idempotence: a proposal landed twice changes nothing if landing is keyed by content (the
  record's group 6, point 6). The state every stage loads is, for a model stage, its prefix (R1).
- Size carried: none.
- Group: 1
- Competes with, depends on: S3a-36, S3a-54.
- Opened: azure-pipes l.31, 39, 42, 47, 53, 56.

### S3b-1. The number of pieces is a fixed multiple of the slots, with a floor, and the cut is redone until it fits
- From: `ACC-AR1` AR1-3 (X-094 `S/HalvadeOptions.java` 235 to 274; `S/HalvadeResourceManager.java` 129 to 143).
- In the field: the number of second-phase tasks asked for is a fixed multiple of the second-phase slots of the
  cluster; it has a floor; the data are cut for that number, and if the cut yields more pieces than asked the target
  is lowered by 5 % and the cut made again. Law: `reduces = (int) (1.845 * nodes * reducerContainersPerNode);`
  `if (reduces < 26) { reduces = 26; // set a minimum of 26 reduces so at least all big chromosomes have one reduce
  task. }`; `while (tmpReduces > reduces) { ... tmpReduces = splitter.getRegionCount(); factoredReduces = (int)
  (factoredReduces * factor); }` with `factor = 0.95` [opened]; for the second pass of the two-pass run the factor is
  1.75 [opened]. Condition: the user may give the number instead (`nReduces`); the number of first-phase tasks is not
  computed at all, it is the number of input files (S3b-8) [account]. An earlier rule stands commented out in the same
  lines: `coverage = Math.max(1.0, DEFAULT_COVERAGE * (inputSize / DEFAULT_COVERAGE_SIZE))` and `reduces = (int)
  (coverage * REDUCE_TASKS_FACTOR)` [opened], with `REDUCE_TASKS_FACTOR = 1.68 * 15`, `DEFAULT_COVERAGE = 50`,
  `DEFAULT_COVERAGE_SIZE = 86` [account, lines 136 to 138]. Sizes: 1.845 and 1.75 pieces per slot; floor 26; step
  0.95.
- In the kit: pieces of a round against the requests the meter carries at once (p of the record's group 1, from R3).
  A rule the kit could follow: a program sets the number of pieces from p before the round and cuts for it; no model
  turn takes part.
- Law carried: n = max(F, floor(c x p)), c = 1.845; the cut is repeated with the target x 0.95 while it yields more
  than n. What becomes what: second-phase slots, requests at once; regions, pieces; the floor F, the number of natural
  units that each need a piece of their own (the code's stated reason for 26). No counterpart: nodes times containers
  (the kit has one machine and its width is a rate of tokens).
- Condition carried: met: computed by a program before any worker starts. Not known: p (it hangs on Q3), and which of
  the code's two rules fits pieces whose times vary as places' times do: by the slots (the live rule) or by the amount
  of work (the commented one).
- Size carried: [mine] p = 4 gives 7 pieces and p = 16 gives 29, so below about 14 slots the floor decides. The old
  account's count from the paper, 1,261 regions for 59 or 64 tasks at once (record lines 273 to 275; `FIELD-PUBLISHED-
  SYSTEMS.md` line 267 [opened]), is what the commented rule gives: 50 x 1.68 x 15 = 1,260. The live rule on 59 slots
  gives 1.845 x 59 = 108. The same code has held both: about 21 pieces per worker by the amount of data, and under 2
  per slot by the slots.
- Group: 1 (more pieces than slots).
- Competes with, depends on: the record's "twice the number of cores" from C1 (line 274); S2-32 (re-cutting from
  measured sizes); S3b-3 (the count-based cut runs inside the same loop). Depends on S3b-14 (the slots) and S3b-2.
- Opened: `S/HalvadeOptions.java` 235 to 274; `S/HalvadeResourceManager.java` 129 to 143.

### S3b-2. One length for every piece, from the total and the count; small units packed under one key
- From: `ACC-AR1` AR1-4 (X-094 `S/utils/ChromosomeSplitter.java` 302 to 313, 452 to 511).
- In the field: the piece length is the whole length over the wanted count. A unit at least that long is cut into
  equal parts; units shorter than it are packed one after another under one key until the packed length passes a
  fifth of a piece, then a new key begins. Law: `regionLength = (int) (genomeLength / reduceCount);` `regionsPerChr =
  (int)Math.ceil((double)seqlen / regionLength); int regionSize = (seqlen / regionsPerChr + 1);` `if(currentKeySize >
  regionLength/LT_FACTOR) { currentKey++; ...}` [opened]. Condition: used when neither load counts nor a file of
  coupled units is given [account]. Sizes: `LT_FACTOR = 5.0` [account, line 121]. The old account's "regions of 2.5
  million letters" is not a constant of the code: the length follows from the total and the count [account]. Its
  stated limit: the length cut "does not see where the data lie"; equal lengths are equal tasks only if the data are
  spread evenly [account].
- In the kit: a unit is a file or module, length is the text of the job's places in tokens, a key is a piece. A rule
  the kit could follow: piece size is the job's text over the number of pieces; a file larger than a piece is cut into
  equal parts at its own borders; small files of one area are packed into one piece until it passes a fifth of a
  piece.
- Law carried: L = T / n; a unit of size u at least L gives ceil(u / L) parts of equal size; units below L are packed
  while their sum is at most L / 5. T: tokens of all places of the job; n from S3b-1. No counterpart: the field has
  one coordinate, so "one after another" is given; files have no such order, and the packing needs one (the map's
  areas).
- Condition carried: met: a program does it from sizes alone. Broken: equal length is not equal work in code, since a
  place's work follows what has to be decided there; the field's own limit applies in full. Not known: how unevenly
  work is spread per token of code (the record's measurement 12, the spread of times per kind of place).
- Size carried: [mine, from the rule] a packed piece closes after the unit that takes it past L / 5 and each packed
  unit is below L, so packed pieces lie between 0.2 L and 1.2 L: a six-fold spread is built in. For a job of 100 K
  tokens of places and 14 pieces L is about 7 K, and packed pieces start near 1.4 K.
- Group: 1 (the cut by rule). Also 7 (the size of a piece).
- Competes with, depends on: S3b-3 and S3b-4 (the other two cuts of the same code); S2-32; the record's group 7,
  point 2 (size from a measured order). Depends on S3b-1.
- Opened: `S/utils/ChromosomeSplitter.java` 302 to 313, 460 to 495.

### S3b-3. Pieces cut by counted load, or kept as they are and handed out heaviest first
- From: `ACC-AR1` AR1-5 (X-094 `S/utils/ChromosomeSplitter.java` 142 to 151, 383 to 448, 513 to 586).
- In the field: given a file of counts per small window, pieces are cut by count: the target is the total count over
  the wanted number of pieces; windows are added to a piece until the next would pass the target; a single window
  above the target is a piece by itself; a remainder under half the target joins the previous key. Law: `int
  avgReadsPerRegion = (int) (readsPerGenome / reduceCount);` `if (region.reads > avgReadsPerRegion) {...}` own key;
  `else if(currentKeySize + region.reads > avgReadsPerRegion)` close; `if(currentKeySize < avgReadsPerRegion/2 &&
  currentKey > 0)` previous key [opened]. A second option keeps the length cut and renumbers the keys by counted load,
  largest first (`return o2.reads - o1.reads;`), and since a key goes to task `key modulo tasks` the key order is the
  order of hand-out [account]. Condition: the counts come from an earlier run; "no count is taken within the run";
  the counting option is documented as "only used for debugging purposes" [account]. Sizes: the half-target rule;
  counts "per 10k pos" [account].
- In the kit: a count per place that a program has before the round (users of a symbol in the map, lines, an earlier
  job's tokens at that place) stands for load. Two rules the kit could follow: close pieces at equal counted load; or
  keep the cut and start the heaviest pieces first.
- Law carried: A = (sum of counts) / n; close a piece when the next item would pass A; an item above A stands alone;
  a remainder below A / 2 joins the piece before. Order: pieces sorted by counted load, descending. What becomes what:
  reads per window, the count per place. No counterpart for "an earlier run of the same sample": an earlier job on
  the same code is another job.
- Condition carried: met: counts cost no tokens. Broken: the field's counts are the load itself, measured earlier; a
  count taken from the map is a stand-in. Not known: how well any such count foretells a place's time (the record's
  C11 gives its field's figure: a cheap count flags about 15 % of pieces and catches 96 to 100 % of the slow ones,
  lines 1184 to 1187 [record]).
- Size carried: none in the code beyond the half-target rule. [mine] With heaviest first, the pieces still running at
  the end of a round are the lightest ones, so the round's tail is made of its shortest pieces.
- Group: 1. Also 2 (what is started first).
- Competes with, depends on: S3b-2 (cut by length), S3b-4 (borders in gaps), S3b-15 (what the tail gets); the
  record's C11; S2-24 (order among ready work).
- Opened: `S/utils/ChromosomeSplitter.java` 383 to 448. In those lines the counter of pieces is raised only in the
  closing branch (line 429), not for a window that stands alone nor for the last piece of a unit; S3b-1's loop reads
  that counter.

### S3b-4. A border is put in the middle of a gap between coupled units
- From: `ACC-AR1` AR1-6 (X-094 `S/utils/ChromosomeSplitter.java` 315 to 381; `D/options.rst` line 31).
- In the field: given a file of the positions of coupled units, a piece is extended unit by unit while it is shorter
  than the piece length, or while the next unit starts within a set distance of its end; otherwise it is closed
  halfway into the gap and the next begins there. Law: `if ((currentEnd - currentStart) < regionLength) {extend} else
  if (start < currentEnd + MIN_GENE_SEPARATION) {extend} else { currentEnd = currentEnd + (start - currentEnd) / 2;
  ... close }`. Purpose, in the documentation: pieces that follow the units' borders "to avoid counting double".
  Condition: the file is given by the user; the last piece of a sequence runs to its end. Sizes:
  `MIN_GENE_SEPARATION = 100000` [all account].
- In the kit: a coupled unit is a function, a class, or a set of symbols the map ties together; a gap is the stretch
  between two such units. A rule the kit could follow: a border never falls inside a coupled unit; it falls halfway
  into a gap wider than a set least separation.
- Law carried: extend while (length < L) or (next.start < end + g); else border = end + (next.start - end) / 2. g: the
  least separation. No counterpart: one coordinate. In code "distance between two units" has two candidates, lines
  within a file and edges of the map, and the law is silent on which.
- Condition carried: met: units and their extents come from syntax (v2 part 1). Broken: a coupling that crosses files
  has no gap in which a border could be put. Not known: g.
- Size carried: [mine] with the default reference of 3.09 billion letters (S3b-8) and 108 pieces, L is about 29
  million and g = 100,000 is about a third of one per cent of a piece. For the kit g has to be measured.
- Group: 1 (the item that spans is avoided by the cut, where the record's devices (i) and (ii) house it or flank it).
- Competes with, depends on: S3b-6 (the border item sent to both sides); the record's C1, device (i); S3a-2 (coupling
  handled at the cut). Depends on S3b-2 for L.
- Opened: account only.

### S3b-5. The cut is computed once, before any worker starts, and every worker reads it as one small file
- From: `ACC-AR1` AR1-7 (X-094 `S/utils/ChromosomeSplitter.java` 588 to 631; `S/HalvadeOptions.java` 269 to 273),
  AR1-21 (`S/HalvadeOptions.java` 698 to 729, 926 to 967; `S/hadoop/mapreduce/HalvadeMapper.java` 72 to 86).
- In the field: the driver writes the list of pieces (the count, then for each piece its unit's name, start, end and
  key) to one file on the shared file system and puts its path in the job's configuration; every first-phase task
  reads it at start. Law: `dos.writeInt(regions.size()); for(BedRegion region : regions) { dos.writeUTF(region.contig);
  dos.writeInt(region.start); dos.writeInt(region.end); dos.writeInt(region.key); }`. All external programs travel the
  same way, as one archive in each job's cache that each task finds by name; arguments can be added to any of 22
  named tool calls, and an unknown name stops the run. A dry run computes the task sizes and the pieces and returns
  before any job (AR1-1). Sizes: 22 tool names [all account].
- In the kit: the cut is a file a program makes before the round (rows of v2's ledger); a worker's start reads its
  row. A rule the kit could follow: one author of the cut; workers read it and never derive it; a dry run prints the
  cut and the sizes with no request sent.
- Law carried: no law in numbers. The form: one list, four fields a row, written once, read by all. What becomes what:
  the job's configuration, the work order of a request; the cached archive of programs, the tools every worker has.
- Condition carried: met in full; nothing in it hangs on the platform.
- Size carried: [mine] a list of n pieces is n rows of four fields, some tens of tokens a row; at n = 108 a few
  thousand tokens, read once per worker only if each is sent the whole list and not its own row.
- Group: 1 (point 4: the list of work read once). Also new: the job's description kept apart from its running.
- Competes with, depends on: S2-40; S2-6 (the unit sees only declared, unchanging inputs). Depends on S3b-2 to S3b-4.
- Opened: account only.

### S3b-6. A border item goes to every piece it touches; the duplicates are settled afterwards by a rule
- From: `ACC-AR1` AR1-8 (X-094 `S/utils/ChromosomeSplitter.java` 166 to 251; `S/tools/AlignerInstance.java` 108 to
  172), AR1-18 (`S/hadoop/mapreduce/HalvadeReducer.java` 69 to 126; `VCFCombineReducer.java` 40 to 110;
  `S/MapReduceRunner.java` 241 to 273), AR1-23 (X-093 `G/ds/GenomicDataset.scala` 755 to 917; `G/ds/GenomeBins.scala`
  31 to 75; `Doc/api/pipes.rst` 1 to 161).
- In the field: two forms. (a) Duplicate, then keep the best. Each record is looked up by up to four positions, the
  set of piece keys is made unique, and the record is written once per key; one position is an estimate (`// is
  approximation, but is best we can currently do!`); `for(Integer key : keys) { ... context.write(writableRegion,
  writableRecord); count++; }` [opened]. At the join one task reads all results keyed by position and writes, at one
  position, only the record with the highest score: `if(bestVar.get().getPhredScaledQual() <
  tmpVar.get().getPhredScaledQual()) bestVar = tmpVar;` [opened]; a piece uploads a result only if it holds something
  [account]. (b) Flank, then trim. Each record, widened by a flank, is keyed to every equal-length bin it touches:
  `val regions = getReferenceRegions(r).map(_.pad(flankSize))`, `(bins.getStartBin(rr) to bins.getEndBin(rr)).map(b =>
  (rr, b))`; after the external program has run, "discard all items that fall outside of their own partition's region
  bound": `regions.exists(_.overlaps(region))` [opened]. Conditions: (a) holds for records with both ends on one
  sequence unless the user keeps the others; the user may ask for every record at a position; its stated loss is
  "two different findings at the same position are reduced to one by score alone", and the header comes from one file
  [account]. (b) holds for aligned data; the flank is the caller's [opened]. Sizes: up to four positions; flank
  default 0 [opened]; one joining task. The paper behind (a): such doubles "are rarely observed" and 99 % of findings
  equal the sequential run's (`FIELD-PUBLISHED-SYSTEMS.md` lines 269 to 271, 290 [opened]).
- In the kit: a border item is a stretch of text that two pieces both read, or both may change. Two rules the kit
  could follow: (a) both pieces get it and both may report on it, and at landing a program keeps one finding per
  position by a fixed rule; (b) both pieces get it as flank, and each piece's output is cut back by a program to the
  piece's own stretch.
- Law carried: (a) keys(item) = the set of pieces its positions touch; join: per position keep the maximum by score.
  (b) keep an output x only if x overlaps own(piece). What becomes what: position, a place and its line range; own
  stretch, the piece's range of the cut. No counterpart for the score unless a check gives one.
- Condition carried: (b) is met: a program can cut a list of edits back to a range. (a) is broken in one respect: the
  field's doubles are one finding made twice, while two workers' edits of the same lines are two different findings,
  and the field itself names "by score alone" as a loss. Not known: how many items touch two pieces at a given cut
  (the record's measurement 15).
- Size carried: none for the kit. The cost of sending an item to both sides is its tokens times the pieces it
  touches, two for nearly all [mine].
- Group: 1 (margins; items that span).
- Competes with, depends on: the record's C1, device (i) (items that span housed in a piece of their own) and device
  (ii) (a read-only margin, a double assigned by position alone), lines 266 to 272; S3b-4; S3a-7 (the neighbour's
  finished change as a description); the record's section 5, row 6. Depends on S3b-7.
- Opened: `S/utils/ChromosomeSplitter.java` 229 to 241; `S/tools/AlignerInstance.java` 108 to 134;
  `S/hadoop/mapreduce/VCFCombineReducer.java` 55 to 72; `G/ds/GenomicDataset.scala` 786 to 835, 893 to 917.

### S3b-7. The framework partitions, sorts and groups: one call gets all items of one piece, in order; keys by index fail when two lists are numbered differently
- From: `ACC-AR1` AR1-9 (X-094 `S/hadoop/partitioners/`; `S/hadoop/datatypes/ChromosomeRegion.java` 29 to 96;
  `S/MapReduceRunner.java` 206 to 231), AR1-22 (`D/troubleshooting.rst` 15 to 25).
- In the field: the key of a first-phase output carries the unit's index, the position and the piece key. The
  partitioner sends it to task `key modulo tasks`; the sort orders by piece key, then unit, then position; the
  grouping compares the piece key only, so one call receives all records of one piece in order, and the tools' own
  sorting is replaced. Law: `return key.getReduceNumber() % numReduceTasks;` and the comparators quoted in the
  account. Sizes: a key of three 4-byte integers. The documented failure: records are assigned "by index in the
  sequence dictionary ... and this causes wrong matching between steps" when an input lists the units in another
  order than the reference; a later step then runs so slowly that it "seems stuck"; the code holds no check of the
  two orders [all account].
- In the kit: the dispatcher (a program) gathers everything that belongs to a piece and sends it as one request,
  ordered; a worker neither sorts nor searches for its items. A second rule the kit could follow: an item is known by
  a name or a key made from content, or the two orders are compared before the run.
- Law carried: task = key mod n; order (piece, unit, position). In the kit the modulo has no use where workers pull
  from one queue. The failure carries as it stands: the kit's lists (the map, the ledger, the checks) are made by
  different programs at different times, and an index into one is not an index into another.
- Condition carried: met for the grouping. The failure's condition (two numberings of one set) is one the kit can
  meet whenever a list is rebuilt between rounds. Not known: nothing here.
- Size carried: none.
- Group: 1 (point 4). Also 8 (identity in the record).
- Competes with, depends on: S2-36 (ids made from content); S5b-4 (an order nobody wrote down). S3b-6 depends on it.
- Opened: account only.

### S3b-8. The size of an input piece is fixed beforehand by a limit; one unsplittable piece is one task; a coupled pair is never cut
- From: `ACC-AR1` AR1-10 (X-094 `U/HalvadeUploader.java` 149 to 244, 335 to 386; `U/BaseInterleaveFiles.java` 30 to
  115; `U/input/PairedFastQReader.java` 37 to 60; `S/hadoop/mapreduce/HalvadeTextInputFormat.java` 17 to 24).
- In the field: a tool run before the job writes the input as compressed parts and starts a new part when the size
  passes a limit: `private int bestFileSize = 60000000; // <64MB`; `if(tSize > maxFileSize) { writeData(...); part++;
  ...}`. A pair is never divided: a block that cannot take both members is closed, and a pair cut short is undone to
  the last checkpoint (`block.revertToCheckPoint()`). The job declares its input files not splittable, so each part
  is exactly one first-phase task. Condition: the size is tested after each block, so a part may pass the limit by up
  to one block. Sizes: 60,000,000 bytes, changeable; a block of 50,000 lines, "~ only 3MB unzipped -> more accurate
  file sizes"; a bounded queue of 10 blocks per writer thread; default reference size 3,088,286,401 and item length
  151 [all account]. The law of piece size from the paper is in the record (lines 275 to 277): few large pieces
  balance badly, many small ones pay set-up, and the best size was found "after extensive testing" [record].
- In the kit: the piece handed to one request is made beforehand at a set size; text that belongs together (a
  function and its test, a declaration and its definition) closes the piece early instead of being cut. A rule the
  kit could follow: pieces are cut by a program at a size limit, with the overshoot bounded by one unit.
- Law carried: close a piece when its size passes S; on a coupled unit that does not fit, go back to the last unit
  border. S: the field's came from testing and from the size of one storage block. In the kit S has two bounds that
  other mechanisms give: what one request does right (the record's group 7, point 2) and the set-up paid per piece
  (S2-32).
- Condition carried: met: a program cuts and the overshoot is bounded. Not known: S.
- Size carried: the field's 60 MB is its own. [mine] The overshoot is at most one block, under 5 % of a part.
- Group: 1 (the size of a piece). Also 7 (point 2).
- Competes with, depends on: S2-32; the record's lines 275 to 281 (the optimum of piece size; the rule of thumb of
  C12). S3b-1 depends on it for the first phase's count.
- Opened: account only.

### S3b-12. A run is a chain of whole jobs, each a barrier with a finished-mark; a first pass whose findings from all tasks are joined in one task and rebuild the shared input of the second pass
- From: `ACC-AR1` AR1-1 (X-094 `S/MapReduceRunner.java` 63 to 103, 137 to 167, 275 to 285), AR1-15
  (`S/MapReduceRunner.java` 110 to 168; `S/hadoop/mapreduce/RebuildStarGenomeReducer.java` 45 to 165).
- In the field: the driver runs one cluster job after another and waits for each; a failed job ends the run; a job
  refuses to start if its output exists. In the two-pass form every first-pass task does its part and emits what it
  found that the whole needs; one task receives all of it, writes it to one file, rebuilds the shared index with it
  and uploads it; the second pass is the normal job over the new index. Law: `pass1Job.setNumReduceTasks(1);` and the
  skip `skipPass1 = outFs.exists(new Path(tmpOutDir + "/_SUCCESS"));` Conditions: only the first pass has a mark that
  lets it be skipped; "no restart inside the main job is coded". Sizes: one joining task, given half a node's cores
  [all account].
- In the kit: round one: every worker reports what it met that all need (a name, a join, a convention); one task
  joins the reports and rebuilds the shared prefix; round two works over it. A finished round leaves a mark, and a
  re-run skips it.
- Law carried: n tasks, then 1 task, then the shared input rebuilt, then n tasks. The serial share of the run holds
  the one task and one rebuild. Skip rule: a pass whose mark exists is not run again. What becomes what: the index,
  the shared prefix; the mark, a row of the ledger.
- Condition carried: met in form: the record's group 2, point 5 (work found during a round waits for the next) is
  this arrangement. Broken: in the field the first pass does the same work as the second and its findings are of one
  known kind. Not known: whether a first pass over code finds what all pieces need, and what it costs against a
  piece of spanning items done first.
- Size carried: none stated for time. [mine] In the kit the first pass costs one more request per piece and one
  rewrite of the prefix (one cache write).
- Group: 1 (device (iii): a figure for the whole job built in parts, merged, applied in parallel). Also 2 (point 5)
  and 8.
- Competes with, depends on: the record's C1, device (i); S5b-6; S3a-31 (planning in rounds); the record's section 5,
  row 3. Depends on S3b-11 (the prefix is replaced, not mixed).
- Opened: account only.

### S3b-16. The bounds of each piece are stored with the sorted data, and a second dataset is cut to those bounds; the join is then local
- From: `ACC-AR1` AR1-25 (X-093 `G/ds/GenomicDataset.scala` 560 to 753, 2,907 to 3,066), AR1-26
  (`G/ds/ShuffleRegionJoin.scala` 35 to 109, 339 to 493; `Doc/algorithms/joins.rst`; `Doc/api/joins.rst`).
- In the field: a sort can store, per partition, its first item and its furthest-reaching item ("this includes any
  extremely long regions"). A second dataset is then cut to these bounds, each item (widened by a flank) going to
  every partition whose span it overlaps: `regionsWithIndices.dropWhile(!_._1.overlaps(paddedRegion))
  .takeWhile(_._1.overlaps(paddedRegion))`; "It will assign a record to multiple partitions if necessary" [opened].
  The two sides are zipped partition by partition and merged locally with a sliding cache of the second side
  [account]. An even cut of a sorted dataset numbers all items and sends item i to partition floor(i / average),
  never more partitions than items [opened]. Conditions: the first side has to be sorted with its bounds stored
  ("Cannot copartition with an unsorted genomic dataset!"); the note on use: "best used under the condition that
  (repeatedly) repartitioning is more expensive than calculating the proper location of the records" [opened]; an
  item that maps to more than one place cannot be sorted [account]. What it replaces: equal bins, which "can never
  resolve extremely skewed data"; the kept sort and bounds make later joins "much faster because the data are
  already relatively balanced and sorted" [opened]. Sizes: the documentation's "10–100x" for the balancing step
  and the code's note of "roughly 25%" for trimming the cache in place [account; neither opened].
- In the kit: the cut of the code is kept as a table (piece, its range), and every other list about the code (tests,
  checks, the map's references, earlier findings) is cut to the same bounds, an item on a border going to every
  piece it touches. A rule the kit could follow: a worker receives its piece together with the tests and references
  that fall in it, and nothing has to be searched for at run time.
- Law carried: store (first, furthest-reaching) per piece; send an item to every piece whose span overlaps the item
  with its flank; join inside the piece. What becomes what: the second dataset, any list keyed by position in the
  code. No counterpart: one coordinate along which "furthest-reaching" is defined.
- Condition carried: met: a piece's range is known from the cut. Broken: the field's exclusion of items that map to
  more than one place is the kit's common case for a name used in many files, and the record's limit (one far line
  can matter wholly) stands. Not known: the share of such items.
- Size carried: none; the field's figures are its own and were not opened.
- Group: 1 (the cut reused). Also 9 (a).
- Competes with, depends on: S3b-17 (the small side sent to all instead); S3b-6; S2-29 (work goes where its inputs
  are).
- Opened: `G/ds/GenomicDataset.scala` 578 to 596, 2,907 to 2,930, 3,020 to 3,066; `Doc/algorithms/joins.rst` 1 to
  30; `Doc/api/joins.rst` 15 to 30.

### S3b-51. Several sources asked at once for the same facts and merged field by field by fixed rules; stages in order, with a stop as soon as enough is known
- From: `ACC-AR5` AR5-17 (X-101 `src/paperqa/clients/__init__.py` 20 to 263; `src/paperqa/types.py` 1267 to 1343).
- In the field: a document's facts are looked up in stages. Within a stage all providers are asked at the same
  time and their results summed, the sum being a merge field by field: the record with the later date preferred,
  the longer list of authors kept, the larger count kept, lists of sources joined. Stages run in order and stop
  once every field asked for is present. If nothing is found the document is kept as it was. Law: `max(self_value,
  other_value)` for counts and dates; stop when `not all_doc_details.is_hydration_needed(...)`. Sizes: two
  providers and one post-processor by default, five providers with all; a request limit of 10.0 s [all account].
- In the kit: a fact asked of several sources at once (two analysers; the map and a search) and joined by a
  program's rule per field. A rule the kit could follow: where findings are records with fields, the join is a
  fixed function of two records that gives the same result in either order.
- Law carried: merge(a, b) = merge(b, a) field by field (larger, longer, union), so results can be joined in any
  order and at any width: the record's "table plus table" (group 1, point 3). Stop when the need is met.
- Condition carried: met for findings that are records. Broken for findings that are edits of text, which have no
  such per-field rule.
- Size carried: none.
- Group: 1 (point 3, a join with no order). Also 4 (proposers of unlike kinds).
- Competes with, depends on: S3b-6 (the best by score at a position); S3b-38 (a merge by a model); S3b-53 (a
  vote); S3a-12.
- Opened: account only.

### S4a-1. A single model request sent by a program from inside a session
- From: `ACC-P42`: P42-76 (`E\plugins_mods_api.md`:80-125). `ACC-P43`: P43-52 (`E\plugins_mods_reference.md`:179-230),
  P43-48 (:71-92).
- In the field: "A mod can send its own requests to a model for a small job"; `$.model.complete` "sends your prompt
  on its own". What the request holds: the model "you pass"; as system prompt "a short attribution block, then your
  `system`"; as messages "One user message, your `prompt`"; CLAUDE.md and project context "Not included"; tools
  "None" (:86-92). It bills to "the user's plan, API key, or cloud provider" (:96). "A Claude API failure doesn't
  reject the call, so check `r.isAnswered`"; it rejects for "a model your organization blocks" (:123). Options
  `maxTokens`, `timeoutMs`, `effort` (:111-125) [opened]. Sizes: `maxTokens` "1024 by default, up to 64,000 or the
  model's output limit"; a hook's own execution time is 10 seconds an event, "not counting time inside `next` or a
  mods API call" (reference:185, 192) [opened]. The call is itself an event (`model.complete`) that an earlier mod
  can read, change or refuse (P43-48) [account]. The pages read state no limit on how many such calls run at once or
  in a minute [mine: an absence in these pages, not a statement of the platform].
- In the kit: the worker of R1 and R3 ("a worker has to be one request on a shared, cached prefix") and of group 1,
  point 1 (the unit) and group 4, point 1 (a variant). As a rule the kit could follow: a place whose inputs are all
  fixed text is sent by a program as one such request, on a prefix the kit wrote, to a model the program names, and
  what comes back is text (a proposal), never an action.
- Law carried: the request's tokens are P (the `system` and the static blocks of `prompt`) + the place's text + the
  output, once (R1). Nothing of the session rides along: the always-loaded set of S4a-4 is zero here. **The request
  has no tools, so it cannot read what it was not given**: group 1's requirement that a piece's inputs be "fixed
  before it starts" is here a property of the request and not a discipline. What a place needed and did not get
  cannot be fetched by a second step; it shows as a wrong or an unanswered proposal. No counterpart: the session's
  conventions (CLAUDE.md, skills) are absent, so whatever a place needs of them has to be in the prefix (group 8,
  point 1: the record must be sufficient).
- Condition carried: met by choice: a program decides each send (group 5, point 1). The platform's: a session has to
  host the mod (v2.1.287 or later; S4a-35 for the hosts); "with no session around them" (Q14) stays open. Not known:
  the rate and the number at once (Q14, Q1); how such a call weighs on the meter (Q3); whether a program may issue
  several at once from one hook or timer (not stated).
- Size carried: output at most 64,000 tokens or the model's limit, 1,024 unless set: a proposal longer than 1,024
  tokens needs the option. `timeoutMs` is a lap per request set by the program (group 2, point 4, has a place to
  live). TRANSFER's illustrative worker (a 20 K prefix, 2 K written) fits these limits [mine].
- Group: 1 (the unit; also 4, point 1, and 6, point 1a).
- Competes with, depends on: S4a-2 (the same request on the session's own conversation); S4a-8 (a subagent, which
  can read and pays n requests); depends on S4a-3 (the cache) and Q3. Row 7 of the record's section 5 (what one
  request carries) is a choice made per call here.
- Opened: `E\plugins_mods_api.md`:80-125; `E\plugins_mods_reference.md`:179-230.

### S5a-1. Independence is made before the work: equal pieces with fixed borders, every later step run per piece
- From: `FIELD-PUBLISHED-SYSTEMS.md` C1: A4-031, A4-032, A4-033, A4-034, A4-039, A4-041, A4-044; C2: A4-045;
  "in common": A4-063; C9: A6-010; C4 added: A6-028, A6-048 (churchill-2015 lines 25 to 31, 48 to 55, 66 to 72;
  gatk-spark-2018 lines 54 to 59; nothaft-thesis-2017 lines 460 to 474).
- In the field: five steps on one genome; only the first is independent by nature: the reads "can in theory be
  mapped ... independently of one another", and "The remaining steps ... are not embarrassingly parallel by nature
  and, as such, required the development of novel approaches" (line 66) [opened]. Three cuts of the same job:
  by natural unit (24 chromosomes: "utilization of more than 24 CPU cores cannot improve performance", the largest
  "approximately 5 times larger" than the smallest, line 66); by intervals with three merges into one file ("These
  three lengthy single-threaded processes counteract the savings ... average CPU utilization is less than 30%",
  line 53); by equal regions "with fixed boundaries" in which "Nearly all inter-process dependencies in the workflow
  have been removed, including elimination of two major merge points" (lines 67, 48) [opened]. **Law:** scaling is
  "only limited by the need for a few synchronization points and the inherently serial steps (for example,
  deduplication cannot start until all FASTQ file pairs have been aligned)" (line 52); measured, it "closely matches
  that predicted by Amdahl's law ... a speedup in excess of 13-fold between 8 and 192 cores", while the other two
  "showed modest improvements between 8 and 24 cores (2-fold), reaching a maximal 3-fold plateau at 48" (line 28)
  [opened]. Sizes: processor use 92 % against 46 % and 30 % on one 48-core server; twice and four times as fast, ten
  times a serial run with built-in multithreading (line 25); 3 hours on 192 cores, under 1 hour 50 minutes on 768
  (line 28) [opened]; 1,088 samples in under 7 days on 400 machines, 9 minutes a genome (A4-041) [account]. The second system casts
  the same job as one map task per chunk, a sort and grouping by region done by the framework between the phases,
  and one reduce task per region (A4-045; halvade-2015 lines 41 to 46) [opened].
  Conditions: the pieces can be processed independently ("this split-and-merge pattern only works when the data
  chunks can be processed independently of one another", gatk-spark-2018 lines 57 to 58) [opened]; the content has
  a coordinate along which what is near is known ("lack data dependencies ... or have well defined spatial
  communication patterns", A6-028) [account]; memory for as many pieces as slots ("there may not be enough memory
  available to process as many segments as cores", line 69) [opened]. Cannot: the items set aside at the borders are
  not analysed further; the comparison pipeline's authors had stated that parallelising the cross-unit step "was not
  possible" in their design (line 49) [opened].
- In the kit: the cut of a job into places before any worker starts (the record's group 1, points 1 to 3). As a
  rule: the cut is by a fixed rule into pieces of about equal work whose borders do not move; every step after the
  cut (write, check, look) runs per piece; each step that all pieces pass one at a time is listed, and removed where
  one of the field's devices exists for it (S5a-2, S5a-3, S5a-8).
- Law carried: speed against one line of the same work = 1/(s + (1 - s)/p), as the record has it. p: one-request
  workers at once (R3). s: the spanning piece, the whole check and the hand-back over the whole. No counterpart: the
  genome's coordinate, which fixes what is near.
- Condition carried: met by choice: a piece's inputs can all be fixed before it starts. Broken: code has no
  coordinate that bounds what a place needs (the problem's; S1's field). Not known: s for any job (Q12).
- Size carried: from the paper's two ratios, by the formula [mine]: 13-fold from 8 to 192 workers gives s of about
  0.5 % of the one-worker time; a 3-fold ceiling over the 8-worker run gives s of about 6 % (check: it predicts 1.8
  from 8 to 24, the paper says 2). The three devices cut the serial share about twelve-fold. In the kit the same two
  values give 3.9 against 3.4 at p = 4 and 40 against 13 at p = 50 [mine, for illustration]: at the width a window
  sustains (R3) the price of s is small, and it is large only in a burst.
- Group: 1.
- Competes with, depends on: the record's row 11 (who draws the borders); depends on S5a-2 and S5a-3 for what the
  cut cannot make independent, and on S5a-5 for the number of pieces.
- Opened: churchill-2015 `text-from-xml.txt` lines 25, 28, 30, 48, 49, 52, 53, 66, 67, 69; gatk-spark-2018
  `text.txt` lines 54 to 59; halvade-2015 lines 41 to 46. A4-041, A6-028 and A6-048 not opened.

### S5a-2. What crosses a border: a piece of its own, a copy in both pieces, or a read-only margin
- From: C1: A4-035, A4-036; C2: A4-047; "in common": A4-066; C4: A5-014; C11: A6-025; C4 added: A6-034, A6-035
  (churchill-2015 lines 49, 72, 89; halvade-2015 lines 42, 46; nothaft-sigmod-2015 lines 454 to 469, 481 to 518;
  adshcspark-2019 lines 145, 233 to 245; nothaft-thesis-2017 lines 1792 to 1866, 2427 to 2490).
- In the field: three devices for the same trouble. (i) **A piece of its own:** "The addition of an artificial
  chromosome strictly for reads spanning subregions (including interchromosomal reads) allows for parallelized
  deduplication without the need for a costly merge step" (churchill line 49) [opened]. (ii) **A copy in both:**
  "For individual or paired-end reads that span the boundary of adjacent chromosomal regions, two intermediate
  key, value pairs are created, one for each chromosomal region. This redundancy ensures that all required data
  ... is available for each reduce task"; a finding then called twice gets a unique name "or, optionally, retains
  only the variant with the highest ... quality score. Such overlapping variants are rarely observed" (halvade
  lines 42, 46) [opened]; the cluster engine's second join likewise "replicate[s] keys that cross partition
  boundaries into both partitions" (A5-014) [account]. (iii) **A margin:** "at both ends of each region, we include
  a 3 kilobase overlap of the adjacent region. This overlap acts as a 'buffer zone'" (churchill line 72); a finding
  made twice is assigned "based solely on the location of the variant call and its position relative to the fixed
  subregion boundaries" (line 89) [opened]. **Law of the margin's width:** none stated; measured in one system:
  agreement with the one-machine run 99.97 % to 99.99 % with no margin, highest at a margin of 512 KB on blocks of
  128 MB and unchanged at 1,024 KB (A6-025) [account; the table's "512 KB" row found at line 272, the figures not
  opened]. Making the coupled sets disjoint: targets are merged until "no two targets overlap", so that each item
  belongs to "either one or zero" targets and is treated once (A5-014); the merged set is built in parallel by a
  merge that compares only the last region of one sorted set with the first of the next (A6-035) [account].
  Conditions: independence "as long as the regions are far enough apart" (nothaft-sigmod-2015 lines 465 to 469)
  [opened]. Result: (i) with (iii) gives a result identical at any width; (ii) gives 99 % agreement (S5a-4).
- In the kit: an item that belongs to two places (a changed signature, a shared name). (i) is the record's spanning
  piece, done first with both sides together; (iii) is the neighbour's side given as fixed, read-only text; (ii) is
  the same item written by two workers and reconciled afterwards. As a rule the kit could follow for forming the
  spanning piece: the reaches of spanning items are merged until no two overlap, so that every place belongs to one
  coupled set or none.
- Law carried: for (iii), a finding in a margin belongs to the piece that owns its position, by position alone: in
  the kit a change proposed to text inside a margin is dropped by a program and the owner's stands. For (ii) no law:
  the field keeps both or the better-scored; among model sessions the reconciling step is where the measured
  failures sit (the record's group 10: 16 % against 62 %).
- Condition carried: (i) needs a program that finds every spanning item: not known (the structure-of-code field).
  (iii) needs the neighbour's side fixed before the piece starts: a choice. (ii) breaks the record's "never two
  writers on one text".
- Size carried: margin over piece in the field: 3 kb on a 3 Mb example region (0.1 %) and 512 KB on 128 MB (0.4 %)
  [mine]; there the margin is nearly free. In the kit a margin is paid in tokens by every request that carries it;
  its one measured size is the record's 130 tokens for one constructed setting. To be measured: reads across a
  border per place (the record's measurement 14).
- Group: 1; also 10.
- Competes with, depends on: (i) against (ii) is the record's row 6 in another form; depends on S1's blocks for
  what a program can find.
- Opened: churchill-2015 lines 49, 72, 89; halvade-2015 lines 42, 46; nothaft-sigmod-2015 lines 465 to 469. The
  dissertation's join and merge (A6-034, A6-035) and adshcspark's figures not opened.

### S5a-3. A figure that needs the whole is gathered in parts, merged as a small table, and applied in parts
- From: C1: A4-037; C4: A5-011; C8: A6-005; C4 added: A6-037 (churchill-2015 lines 50, 87; nothaft-sigmod-2015
  lines 420 to 428; gatk-2010 lines 131 to 137; nothaft-thesis-2017 lines 2297 to 2410).
- In the field: a correction that "requires examination of covariates across the entire sample" is made by
  "generating covariate tables for each subregion and merging them into a single recalibration table for the entire
  sample. Recalibration is then applied in parallel to each subregion, producing identical results to recalibration
  applied to a single merged" file; each parallel instance then "has input data from the entire genome rather than
  just its region" (churchill lines 50, 87) [opened]. The general form: "Instead of having data structures that are
  modified in parallel, we restructure our algorithms so that we only touch data structures from a single thread,
  and then merge structures in a reduce phase" (nothaft-sigmod-2015 lines 422 to 425) [opened]; a walker that can
  "merge together two reduce results" lets the engine run instances side by side and "ensure correct serial
  reassembly of the results from multiple threads in reference-based order" (gatk-2010 line 136) [opened]. Sizes:
  on 12 processors "only slightly more than one-twelfth the time of the single processing version" (gatk-2010 line
  159) [opened]; fixing the key at two covariates doubled the speed of making it, and inverting the table once per
  key made each lookup a hash lookup (A6-037) [account]. Condition: the figure is a sum over the parts: the merge is
  table plus table (A5-011). What the merged table costs when it is large: "The broadcast introduces a serial step
  that runs for several minutes, as the multiple gigabyte mask table is broadcast to all of the nodes"
  (nothaft-thesis-2017 lines 3083 to 3086) [opened].
- In the kit: a fact every place needs but which is only known from all places together: the names in use, the
  faults seen so far in the job (the record's group 3, point 7), the reads registered across borders. As a rule: a
  program takes a small record per place, merges the records by key, and the merged table is given to every later
  request; nothing but the small tables is merged.
- Law carried: the merge has to give the same table in any order and grouping (a count, a set, a maximum). Holds
  for what a program can count. No counterpart: a figure made by a model reading several workers' outputs is not such
  a sum; the field of agent systems measures it at 57.9 % right (S5a-29).
- Condition carried: met for counts and sets. The cost of sending the merged table to all: in the kit it enters
  every prefix, and a changed table ends the cached part of each prefix it sits in unless it is appended after the
  shared part (Q4; S5a-13).
- Size carried: none computed. The field's serial step of "several minutes" is its own.
- Group: 1; also 8.
- Competes with, depends on: depends on S5a-13 for where the table is put; the record's group 6, point 1 (a).
- Opened: churchill-2015 lines 50, 87; nothaft-sigmod-2015 lines 420 to 428; gatk-2010 lines 136, 159;
  nothaft-thesis-2017 lines 3082 to 3086. A6-037 not opened.

### S5a-4. The same result at any width, set as a requirement and measured
- From: C1: A4-038, A4-040; C2: A4-052, A4-053; C4 added: A6-038 (churchill-2015 lines 31, 46, 70; halvade-2015
  lines 104 to 106; nothaft-thesis-2017 lines 3007 to 3066).
- In the field: "A parallel program is deterministic if, for a given input, every execution of the program produces
  identical externally visible output"; here "regardless of the scale of parallelization the final result is
  identical"; "non-determinism can be introduced at virtually every step ... if configuration parameters are not
  carefully selected" (the tool's own multithreading; its default sampling-down of the data) (line 46) [opened].
  Why it is required: "If determinism is not maintained, then different results could occur based on the available
  resources at the time of analysis" (line 70) [opened]. The weaker form, measured: "the variants found ... match
  99% with variants in the validation set created by a sequential run ... almost all the 1% different variants have
  a very low variant score", because "Certain tools ... produce slightly different results when they operate on only
  part of the data" (halvade line 106) [opened]. Sizes: sensitivity 99.7 % and accuracy 99.9988 %; the pipeline with
  the merges had the lowest false-discovery rate (0.39 %) "but failed to identify approximately 20,000 validated
  variants" (churchill line 31) [opened]. The rebuilt caller against the standard one, by the dissertation's table:
  recall 99.6 % against 99.9 % on substitutions and 96.1 % against 99.2 % on insertions and deletions (A6-038)
  [account; the account says the table's rows run together]. Cannot: changing the second phase's tools "will require
  modification to the source code" (A4-053) [account].
- In the kit: the record's group 1, point 5 ("the checks pass alike at any width") and its limit ("an identical
  result at any width cannot be had"). The field gives the requirement two measurable forms: exact, by using no
  source of chance inside a piece; and a share of agreement with the one-worker run, with a statement of where the
  differences lie.
- Law carried: a piece's result may not depend on which other pieces ran, in what order, or on the resources free
  at the time. In the kit: the outcome of a place's checks is compared between a run at width 1 and a run at width p.
- Condition carried: broken by the platform: a model's output differs from run to run; one text of this group ran
  every configuration three times because of "the inherent noise in LLM inference, even at 0 temperature" (S5a-52).
  So the comparison needs repeats at each width, to tell the width's effect from the spread between runs.
- Size carried: the field's 99 % with the differences in the low-score tail. For the kit: to be measured, as the
  share of places whose check outcome changes with width beyond what it changes between two runs at one width.
- Group: 1; also new: measuring the result.
- Competes with, depends on: depends on S5a-52 (repeated runs).
- Opened: churchill-2015 lines 31, 46, 70; halvade-2015 line 106. A6-038 and A4-053 not opened.

### S5a-5. More pieces than workers; the size of a piece has an optimum; a small job balances badly and can get slower with width
- From: C1: A4-042; C2: A4-046, A4-048, A4-050, A4-051; "in common": A4-064; C4: A5-008, A5-017, A5-019; C8: A6-003
  (churchill-2015 lines 72, 75; halvade-2015 lines 41, 45, 70, 88, 89, 100; adam-2013 lines 337 to 341, 595 to 607,
  786 to 810; nothaft-sigmod-2015 lines 597 to 604, 659 to 663, 723 to 725; gatk-2010 lines 128 to 130).
- In the field: **pieces outnumber workers:** regions at "twice the number of cores available ... leads to improved
  load balancing" (churchill line 72); "the number of map tasks ≫ the number of mappers" and "the number of reduce
  tasks ≫ the number of reducers" (halvade lines 41, 45): 1,552 chunks and 1,261 regions for 59 tasks at once (lines
  88, 89) [opened]. **Law of piece size:** "Very few, large chunks will lead to a high per-task runtime but an
  unevenly balanced workload, whereas many little files will result in a large task scheduling and tool
  initialization overhead. After extensive testing ... ∼60 MB leads to the lowest runtime" (line 70) [opened].
  **A small job:** with "only 225 map tasks and 469 reduce tasks ... A high parallel efficiency of ∼90% is obtained
  when using 8 worker nodes; the efficiency drops to ∼70% when using 16" (line 100) [opened]. **Width that slows:**
  a count that "executes in two minutes on a single node": "When running on the 128 machine cluster, approximately
  75% of the runtime was spent scheduling and broadcasting the task" (nothaft-sigmod-2015 lines 598 to 604)
  [opened]. **The number of tasks is tuned to the shared resource:** on 32 machines 500-way parallelism took 47 min
  10 s and 48-way 32 min 38 s, since "32 CPUs contend for access to the two disks" (adam-2013 lines 795 to 806)
  [opened]. **The cut is made when the data are written, not guessed when they are read:** the store "writes data to
  disk in regularly sized row groups" that can be "split into independent groups" (adam-2013 lines 337 to 341),
  read "without consulting metadata or checking for a file split" (nothaft-sigmod-2015 lines 723 to 725); the older
  form "must guess the proper partitioning", and with 1 GB a node an imbalance of one split (128 MB) "can lead to
  40% differences in loading between nodes" (adam-2013 lines 598 to 607) [opened]; 116 partitions of mean 105 MB,
  standard deviation 7.4 MB (A5-008) [account]. Shard sizes "are calculated by the ... engine and are based on the
  underlying storage characteristics ... and the demands on the system" (gatk-2010 line 129) [opened]. Sizes of the
  runs: 18.11-fold from 3 to 59 tasks at once, "a parallel efficiency of 92.1%", 48 hours to 2 hours 39 minutes
  (halvade line 89) [opened]; 88.5 % on a cloud cluster (A4-050) [account]. A task is run where its input already
  lies, "to minimize remote file access" (line 41) [opened].
- In the kit: the number of places of a round against the slots, and what one more piece costs. The field's "task
  scheduling and tool initialization overhead" per piece is, in the kit, the start of a request and the read of its
  prefix; its "runs where its input lies" is a place sent to a worker whose prefix is already in the cache.
- Law carried: time of a round is about the largest over workers of (the sum of its pieces) plus pieces times the
  fixed cost per piece; the first term falls and the second rises with the number of pieces [mine, from line 70]. In
  tokens the fixed cost per piece is P times r (Q3). No counterpart: equal pieces; places differ in work (S5a-10).
- Condition carried: met: pieces pulled one at a time by free workers. Not known: the spread of work per place
  (the record's measurement 12) and the fixed cost of a start in seconds (Q13) and in tokens (Q3).
- Size carried: pieces per worker in the field's own runs [mine, from its counts]: 2 as the stated rule (C1); 21 and
  26 at 92 % efficiency; 7 and 15 at about 90 %; 3.5 and 7 at about 70 %. At the kit's p = 4 [for illustration]: 28
  to 60 places kept the field near 90 %, and a job of about 14 to 28 places is where it fell to 70 %. The record's
  limit ("a job of a handful of places has nothing to balance") gets a number from these runs: below about 7 pieces
  per worker.
- Group: 1.
- Competes with, depends on: the record's row 7 (one place or a collection per request); S5a-7; S5a-10.
- Opened: churchill-2015 line 72; halvade-2015 lines 41, 45, 70, 88, 89, 100; adam-2013 lines 337 to 341, 595 to
  607, 795 to 806; nothaft-sigmod-2015 lines 597 to 604, 723 to 725; gatk-2010 line 129. A5-008's figures and
  A4-050's 88.5 % not opened.

### S5a-6. Many small single instances in place of one large multithreaded one
- From: C2: A4-049; "in common": A4-065 (halvade-2015 lines 67 to 69, 89, 92, 105; churchill-2015 line 75).
- In the field: the tools' own multithreading scales badly: on 16 cores "the maximum speedup gained by any of the
  ... modules, using 16 threads, is 10, with one module exhibiting no speedup at all. Most modules show good scaling
  behavior up to 4 or 8 threads"; "It is thus more beneficial to start multiple instances ... each instance using
  only a limited number of threads"; the count of instances "might be limited due to memory constraints" (halvade
  line 67) [opened]. Sizes: four instances of 6 cores on a 24-core node (line 89); 48 hours against 120 hours on one
  node, "a factor 2.5" (line 92) [opened]. The other system splits its input into many files "aligned using multiple
  single-threaded parallel instances", and 1,000,000 reads a file in place of 4,000,000 "results in increased
  alignment speed due to better load balancing" (churchill line 75) [opened].
- In the kit: one session that does several things in one window against several workers of one request each (the
  record's R1 and its remark on C2).
- Law carried: the field's reason is that one instance's gain per added thread falls. The kit's counterpart is
  stronger in tokens: a session's window grows with every request it makes, so each added step costs more than the
  one before (Q6: 13 to 39 tokens spent per token taken in). What bounds the count of instances: memory there, the
  meter's rate here (R3).
- Condition carried: met where the work of an instance needs nothing another instance holds in its window. Broken
  for a chain of true dependence.
- Size carried: the field's 2.5. For the kit the ratio is Q6's, measured on reading sessions only; for workers that
  write code it is the record's measurement 7.
- Group: 1; also new: the platform's forms of a worker.
- Competes with, depends on: the record's group 7, point 3 (when a pass ends); S5a-21 (a worker that carries on).
- Opened: halvade-2015 lines 67, 89, 92, 105; churchill-2015 line 75.

### S5a-7. The one shared list is read rarely and in bulk; the take is one atomic rename
- From: C3: A4-054, A4-056, A4-057, A4-058, A4-062; C3 added: A5-072; C3 added (code): A6-086, A6-087, A6-088,
  A6-093 (virtualflow-2020 lines 36, 57, 59, 124, 130; archive `VFVS`: `all.ctrl`, `prepare-todolists.sh`).
- In the field: "there is no direct communication between the processes running in parallel, which is key to
  perfect scaling behaviour without bounds"; linear on 18,000 mixed cores, up to 30,000, and "up to 160,000 CPUs"
  (line 36) [opened]; an earlier program was near-linear "only up to 256 cores" (line 130) [opened]. The one shared
  thing is the list of work: "most cluster file systems are too slow to work off a single simple task list ... it
  may take up to several seconds until one job sees the changes made to a file by another job. These latency
  problems also mean that file locking mechanisms do not prevent these clashes"; a master process or direct
  communication "in most cases ... results in sub-linear scaling behaviour, which normally worsens as more and more
  parallel running processes become involved". **The mechanism:** "minimize the number of instances that the
  parallel processes need to access the task list": "only a single access per batch system job"; a balancer hands
  out "collections of ligands as elementary components (rather than individual ligands)" and "takes into account
  the length of each collection" (line 59) [opened]. **Law, as worked there:** 10 jobs of 100 nodes of 24 cores for
  a week at 30 seconds an item: "the central task list needs to be accessed only 10 times per week to feed a total
  of 24,000 parallel running queues" (line 59) [opened]; 483,840,000 items, 48,384,000 times fewer accesses
  (A4-056) [account; the arithmetic checks: 24,000 x 604,800 s / 30 s]. Four levels (instance, job, job step,
  queue), "required to allow [it] to run on any type of cluster" (lines 57, 124) [opened]. In the code [account;
  the defaults named here were confirmed by search in the archive, see "Opened"]: the take is a rename of the list, which succeeds for one job
  only; arrivals wait a random 3 to 10 s; a loser sleeps 10 to 30 s and tries up to 1,000 times; a holder silent
  for 300 s is taken as dead; the list is split in pieces of 10,000 collections; queues are refilled in turn by the
  count of items, not of collections (A6-086 to A6-088). What it cannot do: a holder alive but stalled over 300 s
  loses the list and may later write its copy back; no central record says who took what (A6-093) [account].
  Depends on: every item independent of every other (A4-062).
- In the kit: the hand-out of places. The record's group 5, point 1 holds that a program decides far more starts a
  second than the kit needs, so the list's own latency does not bind. What has the list's property in the kit is the
  cache: a prefix written by one request can be read by another only once the first has been taken in (session
  S5b's S5b-38 quotes the platform's page: the helpers of one fan-out are held until the first one's response has
  begun, for at most 5,000 ms). As rules: a request carries a collection of independent places of one area, sized
  by expected work and not by count; starts on a new prefix are spread so that one request writes it and the rest
  read it.
- Law carried: accesses to the shared thing per item = 1/(items per collection). In the kit: prefix writes per
  place = 1/n, and a place's cost in tokens = P w / n + P r + its own text and output [mine].
- Condition carried: independence of the places of a collection: a choice after the cut. Whether the places of one
  request fail together: not known (the record's row 7). Q5 for one way of starting helpers is stated by the
  platform's page (S5b-38), not exercised.
- Size carried: the field's 48,384,000 belongs to items of 30 seconds in jobs of a week. In the kit n is bounded by
  the lapse (Q4: 5 minutes without a hit) and by the round's places per area; no figure before Q3.
- Group: 1; also 6 (1 (a)) and new: the platform's forms of a worker.
- Competes with, depends on: the record's row 7; S5a-16 (workers that pull single jobs from one store).
- Opened: virtualflow-2020 `text-from-xml.txt` lines 36, 57, 59, 124, 130; by search in the archive `VFVS`: `all.ctrl` lines 97
  (`central_todo_list_splitting_size=10000`), 134 and 136 (`dispersion_time_min=3`, `dispersion_time_max=10`), and
  lines 331 to 362 of `prepare-todolists.sh` (the 300 s; the sleep of 10 to 30 s). The 1,000 tries and the rest of
  the code entries rest on the account.

### S5a-8. The second shared thing is input and output: work locally, write in batches, do not pass through one file between stages
- From: C1: A4-043; C4: A5-001, A5-002, A5-020, A5-021, A5-025; C3 added: A5-069; C9: A6-011; C3 added (code):
  A6-092 (churchill-2015 line 55; adam-2013 lines 194 to 205, 557 to 563, 759 to 765; virtualflow-2020 line 61;
  gatk-spark-2018 lines 176 to 177; nothaft-thesis-2017 lines 1174 to 1180).
- In the field: "The limit of the I/O capacities of a cluster can be easily reached if many small processes that
  individually handle their I/O and use the shared file system are running in parallel ... and can easily lead to
  crashing the cluster file system"; the remedy: "most I/O operations on the local temporary file systems of the
  computing nodes", and "The final output files are then stored in batches at large time intervals" (virtualflow
  line 61) [opened]; output grouped per collection gives "Less I/O on the shared cluster file system" and no
  clashes between queues (A6-092) [account]. Between stages: each stage "read[s] in a SAM/BAM file, perform[s] a
  bit of processing, and write[s] the data to disk as a new SAM/BAM file", so "performance is limited by disk
  bandwidth"; chained in memory, "eliminating three long writes to disk and an additional three long reads from
  disk. The stages themselves cannot be performed in parallel, but the operations inside each stage are data
  parallel" (adam-2013 lines 194 to 205) [opened]. Size: of a 33-minute sort on 32 machines the sort took 1 min
  37 s, the mapping 1 min 48 s, "and the remainder of the time, 29 min 25 secs, was spent writing the results"
  (lines 759 to 764) [opened]: 89 % [mine]. **The trade stated:** keeping each stage's output means "we can later
  redo all pipeline processing after a certain stage without needing to rerun the earlier stages ... This tradeoff
  makes sense if the cost of keeping data on disk and reloading it later is lower than the cost of recomputing"
  (lines 557 to 563) [opened]. A wrapped tool pays the pass through files again: "pipelining across the steps
  requires the content of intermediate RDDs to be written out to files and then be read back in" (gatk-spark-2018
  lines 176 to 177) [opened]. One writer: "all output must be serialized ... Serialized I/O creates contention at
  both ends of the tool" (nothaft-thesis-2017 lines 1146, 1180) [opened]; the first system's shared file system is
  "a possible performance bottleneck" (churchill line 55) [opened]; the older image program was "bound by
  contention when trying to write all output to a single file" (A5-020) [account].
- In the kit: three things have this shape. (a) Reading: a stage that reads everything, does one step and writes a
  file for the next stage is a session that starts fresh on the record at each step. (b) Landing: every result
  passing one at a time through one writer. (c) The check's machine (Q11).
- Law carried: k stages through the shared store cost k reads and k writes; chained they cost one read, one write
  and k steps. In tokens for k steps on one place [mine]: fresh each time, k P; chained on one cached prefix,
  P w + (k - 1) P r plus what each step appends. No counterpart: the field's stages are fixed in number; a place's
  steps depend on whether its checks pass.
- Condition carried: chaining needs the next request to begin with exactly the earlier text (Q4) within 5 minutes.
  The trade of lines 557 to 563 has a counterpart: a record after every step lets any worker redo or continue from
  that step (the record's group 8); chaining gives that up for the stretch chained.
- Size carried: the field's: three of four reads and writes removed; 89 % of one stage's time in the write. For the
  kit: by Q3; not computable yet.
- Group: 1; also 6 (the whole line is one design) and 8.
- Competes with, depends on: a new competing place, list (d) row 1: a record after every step against steps chained
  on one prefix.
- Opened: virtualflow-2020 line 61; adam-2013 lines 194 to 205, 557 to 563, 759 to 765; gatk-spark-2018 lines 176
  to 181; nothaft-thesis-2017 lines 1137 to 1180; churchill-2015 line 55. A5-020 and A6-092 not opened.

### S5a-9. What stays central grows with the job; adding machines against a larger machine; width that does not pay
- From: C4: A5-016, A5-018; C9: A6-012, A6-013; C10: A6-014, A6-015, A6-017, A6-018; C4 added: A6-039, A6-041
  (adam-2013 lines 750 to 790; nothaft-sigmod-2015 lines 530 to 542, 565 to 574; gatk-spark-2018 lines 176 to 181,
  289 to 315, 455 to 458; parabricks-bmc-2023 lines 148 to 153, 333 to 356, 473 to 480, 527 to 532;
  nothaft-thesis-2017 lines 3069 to 3105, 3163 to 3379).
- In the field: **what is not spread stays on one machine and grows:** the programs not ported "are necessarily
  executed on the Spark Master ... As the processing time is linear in the number of samples, this justifies
  allocating a larger VM" (gatk-spark-2018 lines 293 to 298); the joint step "must process the entire batch of
  samples, with no parallelism available. However, as it turns out its processing time is negligible compared to
  that of pre-processing" (lines 178 to 181) [opened]. **Out against up:** "2 nodes with 8 cores each process at
  229 minutes", a 4 x 8 cluster 168 minutes (lines 455, 458) [opened], one node of 16 cores 165 minutes (A6-013)
  [account]. **Width that is not monotone:** some callers "ran faster with 4 versus 8 GPUs" (parabricks lines 149
  to 151); poorly fitted ones "cost much more to run with GPUs rather than CPUs because the difference in runtimes
  was not sufficient to offset the extra GPU cost" (under $9 against as much as $30; under $14.5 against as much as
  $75; lines 337 to 343); where a caller "did not scale with additional GPUs, the greatest increase in acceleration
  (and thus cost savings) was observed with 2" (lines 353 to 355); the authors' two guesses, untested: a coded
  limit of 4, or the message layer "overloaded by adding additional GPUs" (lines 477 to 479) [opened]. **Their
  rule:** "benchmarking algorithms with a reduced dataset is important before scaling up to an entire study" (lines
  528 to 530) [opened]. **A shared table sent to all is a serial step:** all stages "scale linearly" except one,
  where "The broadcast introduces a serial step that runs for several minutes" (nothaft-thesis-2017 lines 3082 to
  3086); the input "maxes out at a paralellism of 935 tasks" (line 3076) [opened]. **A joint step over all pieces
  outgrows its form:** one pass wrote "a total shuffle of 17TB" that failed on read; re-cut, it fell to
  "approximately 500GB" and ran (lines 3341, 3348) [opened]; the shared data grew by about fifty thousand items per
  added sample (A6-041) [account]. Sizes of the rebuilt stages: within 7 % of the best single-machine tool on one
  machine; "superlinear speedup when increasing the cluster size by 8-16×, and near linear" to 128 machines; dearer
  than the best single-machine tool for two stages, 63 % cheaper over the whole (nothaft-sigmod-2015 lines 530 to
  534, 569 to 574) [opened]; a sort from 17 h 44 min on one machine to 33 min on 32 and 21 min on 100 (adam-2013
  lines 752 to 754) [opened]. A6-014's test of fit: a method is well fitted to width if it saves both time and cost.
- In the kit: what stays in one hand while places multiply: the whole check, the landing, the shared record that
  every prefix carries, and the final report by one model. For the last this group holds a measurement on model
  sessions: reports for 3 items were all made, for 20 items 24.5 % were missing (S5a-40).
- Law carried: time = (the spread part)/p + the central part, and the central part is a function of N, not a
  constant: s rises with the job where a central step reads all pieces. In the kit: s(N) [mine].
- Condition carried: not known which of the kit's central steps grow with N; each is timed in the record's
  measurement 15.
- Size carried: at equal cores, two machines took 39 % longer than one (229 against 165 minutes) [mine]. The
  counterpart in the kit is what a split costs when each half reads the shared part again; its size is P r per extra
  worker (Q3). The field's own rule carries as it stands: time and tokens at widths 1, 2, 4 and 8 on a reduced job
  before a whole one.
- Group: 1; also 5 and new: measuring the result.
- Competes with, depends on: S5a-3 (the merged table); S5a-40; the record's group 5, point 3 (the bottleneck).
- Opened: gatk-spark-2018 lines 176 to 181, 289 to 300, 455, 458; parabricks-bmc-2023 lines 148 to 153, 333 to 356,
  430 to 440, 473 to 480, 527 to 532; nothaft-thesis-2017 lines 3069 to 3105, 3341, 3348; nothaft-sigmod-2015 lines
  530 to 542, 565 to 574; adam-2013 lines 750 to 810. The 165 minutes and A6-041's other figures not opened.

### S5a-10. Slow pieces are predicted by a cheap count, cut finer and run first
- From: C4: A5-013; C11: A6-021, A6-022, A6-023, A6-024, A6-026, A6-027; C4 added: A6-029, A6-042 (adshcspark-2019
  lines 87, 104, 108 to 141, 156 to 245, 290 to 395; nothaft-sigmod-2015 lines 430 to 437; nothaft-thesis-2017
  lines 1118 to 1135, 3484 to 3515).
- In the field: equal-sized pieces do not take equal time: one step "takes up to 70% of the total time" (line 87),
  and cutting "by the same size ... does not solve the problem of computation skew" (line 104) [opened]. **Law:**
  the engine starts "the next task in the task queue ... when there is an idle core", so "if the number of data
  blocks is reasonable and there is no obvious long tail task, the whole program is generally load balanced" (line
  110) [opened]. The exact cost of a block is O(N x M x R x H) and estimating it "will increase the time by at least
  20%"; instead one scan counts features of the input (line 111) [opened]: a block is flagged in any of four tails,
  set at 5 %, 7 %, 5 % and 7 % (line 194) [opened]. Sizes: "the top 5% of the data blocks are up to 16.9% of the
  total running time" (line 190); recall of those "high even reaching 100%", precision "approximately 33%", and
  "segmenting some non-target data blocks does not affect the final running time much ... we give priority to a
  high recall rate" (line 194) [opened]; about 15 % of blocks flagged (84 of 543; 303 of 2,002) (A6-024) [account].
  **When order alone suffices:** on one node "each thread needs to execute more tasks, so long tail tasks could be
  avoided by prioritizing time-consuming blocks even without fine-grained segmentation. Furthermore, excessive
  blocks will lead to extra scheduling overhead"; on six nodes cutting each flagged block in six and running them
  first was shortest; "Too few segments could not avoid long tail tasks and excessive segments will cause extra
  overhead" (line 361) [opened]; 18.4 minutes against 33.9 with no preparation and 27.3 sorted only (A6-026)
  [account]. Other forms of the same trouble: items that belong to no target pile on one worker and are spread by
  "manually randomizing the partitioning" (nothaft-sigmod-2015 lines 430 to 437) [opened]; "we cannot achieve
  optimal load balance with a partitioner that naïvely partitions the genome into uniformly sized ranges"
  (nothaft-thesis-2017 lines 1124 to 1126), and "many issues with work imbalance are due to pathological regions
  ... several orders of magnitude increased coverage" (lines 3513 to 3515) [opened]; these forced a six-month
  rewrite (A6-042) [account]. On one node the rebuilt caller took 83.8 minutes against 326.5 for the multithreaded
  original (A6-027) [account].
- In the kit: places differ in the time they take, and the longest ends the round. As a rule: a count taken from
  the map by a program (no model) flags the places likely to be slow; flagged places start first, and are cut finer
  where the width is large against the number of places; a wrong flag costs little.
- Law carried: a round's time is about the larger of (the longest single place) and (all work)/p. If the slowest
  place is k times the mean, the tail rules when p > N/k [mine]. Check on the field's figures: the slowest 5 % at
  16.9 % of the time gives k of about 3.4; for 543 blocks the tail rules above about 160 workers: at 32 threads
  order sufficed, at 192 cutting was needed [mine].
- Condition carried: needs a cheap signal that ranks places by cost: not known for code (candidates are counts the
  map already has). The thresholds were set on one data set and checked on three of the same kind (A6-023).
- Size carried: by the law, at p = 4 the tail rules only when N < 4k: with k near 3.4, below about 14 places [mine,
  for illustration]; above that, order alone. k for kinds of place is the record's measurement 12.
- Group: 1; also 2.
- Competes with, depends on: a new competing place, list (d) row 2: predicting the slow place before the round
  against the record's group 2 reserve that fires on it during the round.
- Opened: adshcspark-2019 `text.txt` lines 87, 104, 110, 111, 190, 194, 360, 361; nothaft-sigmod-2015 lines 430 to
  437; nothaft-thesis-2017 lines 1118 to 1135, 3484 to 3515. The counts of flagged blocks and the run times rest on
  the account.

### S5a-11. A few fixed ways of reaching the data, made once; the worker supplies only a map and a reduce
- From: C4: A5-004, A5-005; C8: A6-001, A6-002, A6-004, A6-006, A6-007, A6-008, A6-009; C4 added: A6-036 (gatk-2010
  lines 115 to 137, 155 to 163; nothaft-sigmod-2015 lines 132 to 151; nothaft-thesis-2017 lines 2052 to 2232).
- In the field: the framework "makes a contract with the developer, in which analysis tools are constructed so that
  the underlying framework can easily parallelize and distribute processing" (gatk-2010 line 116). It is split into
  traversals, "which provide the division and preparation of data", and walkers, "which provide the map and reduce
  methods". **Law:** "Since many analysis methods ... have similar access patterns, the GATK can provide a small but
  nearly comprehensive set of traversal types ... The small number of these traversal types, shared among many
  tools, enables the core ... team to optimize each traversal for correctness, stability, CPU performance, and
  memory footprint and in many cases allows them to automatically parallelize calculations" (line 117) [opened].
  A piece handed out carries everything for its stretch: shards "contain all the information for the associated
  subregion", and the sharding "is agnostic to the underlying file system or overarching execution manager" (line
  129) [opened]. Sizes: a genotyper "in 57 lines"; 863 minutes on one processor; with 12 "only slightly more than
  one-twelfth the time" (lines 155, 159) [opened]. Where it stops: patterns over several places at once "are not
  implemented", possible only "with a concomitant increase in memory requirements" (line 127) [opened]; calls that
  gather over many places sit at the reduce (line 116). Depends on: input sorted and indexed; work independent per
  place or mergeable two at a time in order (A6-008). **The later critique:** it "uses map-reduce as a programming
  abstraction, it does not use map-reduce as an execution strategy ... organizations use workflow management
  systems for sharding and persisting intermediate data, and managing failures and retries. This ad hoc approach is
  a source of inefficiency"; and running unmodified older tools under a cluster framework "does achieve speedups,
  but does not attack overhead. High overhead occurs due to duplicated loading of indices and poor broadcast
  performance" (nothaft-sigmod-2015 lines 135 to 151) [opened]. Unmodified tools run per block through a pipe are
  "general but not universal": no tool that needs a pass over everything (A6-036) [account].
- In the kit: how a worker reaches the code. As a rule: the ways are few and made once by programs: by place (one
  symbol with its text, its margins and its checks, as a shard carries everything for its stretch) and by join (a
  signature with all its users); the worker supplies the change, and where results combine, the rule that merges
  two.
- Law carried: correctness and cost of reaching the data are engineered once and shared, in place of once per
  tool. In the kit: once per pattern, in place of once per worker's own search. The critique carries whole: stock
  sessions run side by side are the "unmodified legacy tools": faster, with the overhead (each loading the same
  text again) not attacked.
- Condition carried: "nearly comprehensive": a change over several places at once is outside the patterns, as in
  the field, and goes to the spanning piece (S5a-2). Whether two patterns cover most places of real jobs: not known
  (the record's measurement 14 counts the reads of what was not given).
- Size carried: none for the kit. The field's 57 lines for a tool is the size of what is left to the worker.
- Group: 1; also `new: locating` and new: one narrow interface between the parts.
- Competes with, depends on: the record's group 9 (a) (an opening rule); S5a-47 (retrieval left to the agent's own
  order).
- Opened: gatk-2010 `text.txt` lines 116, 117, 127, 129, 130, 136, 155, 159; nothaft-sigmod-2015 lines 132 to 151.
  A6-036 not opened.

### S5a-39. Lists of what is allowed and context files of fixed form; an artefact composed from narrow experts in one fan-out
- From: `ACC-P05`: P05-6, P05-7; `ACC-P06`: P06-6 (ai-el-agente lines 677 to 718, 7259 to 7464, 9909 to 10097).
- In the field: [account] "give the agent a list of allowed commands in the keyword line or each of the input file
  blocks ..., so that it compares against the allowed list. This process is tedious, yet necessary to ensure that
  the agent does not hallucinate and generate incorrect input files"; each block has a context file of seven fixed
  sections, among them what the upstream agent sends, what is mandatory and what is excluded; nine block experts;
  the teaching took "vast expert-human time" (no figure). An input file is composed: a service calls in one turn
  seven narrow experts, one per part of the file, and one call per item for the item's own line; each returns its
  block alone; a script joins them into N files. One expert sets the cores per job from the size of the system and
  of the machine (8, 16 and 24 of 48). **What each expert returned is what entered the file:** in a later round one
  expert returned a setting for a different kind of run than asked, and another returned the form that had already
  failed in the round before.
- In the kit: two things. A closed list against which a worker's output is compared before it is used (the
  record's group 10, point 1: it acts before the write). And one artefact cut into parts of fixed kind, each made by
  a small request, joined by a program (group 1).
- Law carried: none stated.
- Condition carried: the lists and context files are made by hand for each tool. The parts' makers carried nothing
  from the job's earlier failure: the fault seen once was not written into the later requests (the record's group
  3, point 7, absent here, and its cost seen: a second failed submission).
- Size carried: 7 experts and 5 item calls in one turn for 5 files.
- Group: 1; also 3 and new: enforcement outside the model.
- Competes with, depends on: S5a-28 (the recurring fault appended to every later look); S5a-45.
- Opened: account only.

### S5a-40. Independent items: one folder each, one batch; what goes missing at width
- From: `ACC-P05`: P05-10; `ACC-P06`: P06-4, P06-5, P06-14 (ai-el-agente lines 508 to 524, 5635 to 5655, 6952 to
  7116, 7470 to 7743).
- In the field: before computing, one folder is made per item and the item's file moved into it; later stages make
  one job folder per item and stage; orders to lower agents name each item's folder and file in numbered lists
  (P06-4). Once the per-item inputs exist they are sent "in parallel" in one call that carries three lists, and
  per-job results come back; batches of 5, 2 and 1; whether the jobs ran at the same time is not shown (P06-5). A
  generator asked for 2 items returned 5, and all 5 were carried through every stage; one parameter was handed
  down as three different values between the query, the call and the files (P06-14) [account]. **At width:** "one
  issue is incomplete or missing final reports and/or property extractions during post-computation analysis,
  particularly for larger parallel batches of longer calculations ... none of the first-level calculations reports
  were missing, while 24.5% (49 out of 200) of the reports for second-level calculations were missing. In the case
  of inorganic compounds ..., only 1.3% (2 out of 160)" (lines 511 to 516) [opened]. The calculations had been
  done; a follow-up prompt produced the reports (P05-10) [account].
- In the kit: places as independent items, each with its own folder and record; and the last step, made by one
  model over all items (S5a-9).
- Law carried: none stated. The observation: with 3 items per run no report was missing; with 20 items per run
  24.5 % were; with 16 items of shorter runs 1.3 %.
- Condition carried: the batch's size and the length of its runs rose together, and the text names both.
- Size carried: the three points above. In the kit the counterpart is a hand-back written by one model over N
  places against one collected per place by a program (S5a-3).
- Group: 1; also 8.
- Competes with, depends on: S5a-9; S5a-3.
- Opened: ai-el-agente `text.txt` lines 508 to 520.

### S5a-51. A pipeline composed of independent agent queries, per section and per claim; a second model filters by score; a graded verdict with a threshold
- From: `ACC-P11`: P11-9, P11-11, P11-12, P11-13 (ai-paperqa2 lines 193 to 206, 245 to 299, 988 to 993, 1125 to
  1188).
- In the field: [account] an article is made by "a linked set of 5 different queries", four of them runs of the
  agent, one per section, whose outputs a script stitches together; 240 articles, 491.5 ± 324.0 seconds and $4.48
  ± 1.02 each (P11-9). A paper is cut into chunks inside its sections (up to 5,000 characters, the section and
  paper titles included); one model extracts candidate claims and a second gives each "a score out of 10": "Only
  claims scoring 8 or higher are considered"; 35.16 ± 21.72 claims a paper (P11-11). Each claim is then checked
  "independently" against the literature by a run of the agent, in batches of 1,000 (P11-12). The verdict is one of
  eleven graded answers mapped to integers, "which allows us to tune the decision threshold": at 8, 73 % accuracy,
  88 % precision and 7 % false positives on a built test; on statements with no evidence the middle answer was
  chosen 98 % of the time; experts agreed with 70 % of the claims scored 8 and with 70 % of those scored 9 or 10
  (P11-13).
- In the kit: independent pieces made by a fixed cut (by section), each by its own worker, joined by a program
  (group 1); and a look by a second model with a graded answer (group 3).
- Law carried: a graded answer with a threshold gives a trade between what is caught and what is wrongly flagged
  that can be measured and set.
- Condition carried: above the threshold the grade carried nothing further (70 % against 70 %): the grade served
  as a cut, not as an order.
- Size carried: the field's.
- Group: 1; also 3.
- Competes with, depends on: the record's row 10 (a look by a model as a layer); S5a-36.
- Opened: account only.

### S5b-1. Speed-up differs by stage; the bottleneck moves; a short stage gets slower as machines are added
- From: `ACC-P08` P08-1 (X-074 lines 133 to 164, 368 to 375), P08-24 (lines 1745 to 1829, 168 to 169, 412 to 413, 549
  to 550, 2013 to 2015).
- In the field: a pipeline of four steps took about 120 hours for one genome on one node. When others made the first
  and third steps 5 to 10 times faster, the four stages between them, "over 110 hours", became "the performance
  bottleneck" [account]. Rebuilt on a cluster engine, the stages speed up unequally. Table 4.1 [opened; the labels of
  the legacy tools are detached from their rows in the plain copy]: against the fastest legacy figure for each stage on
  one node (1283m, 658m, 44m50, 83m, 6m11; total 2075m1), the five stages at 128 nodes run 49, 32, 2.9, 7.9 and 4.3
  times faster, total 28; at 32 nodes 17, 10, 1.2, 2.1 and 8.6, total 9.3. On one node the rebuilt pipeline "is at best
  three times faster ... at worst, we are approximately at parity" (total 1/1.07) [opened]. The shortest stage gets
  slower with width: 0m43 at 32 nodes, 0m49 at 64, 1m20 at 128: "By increasing the number of machines we use to execute
  this query, we increase scheduling overhead, which leads to degraded performance" [opened]. Law: cost of a run =
  instances x wall time x hourly price [account]. Conditions: the machine type changes with the node count, so that
  linear speed-up "is not clear from Table 4.1" [opened]; the store writes slowly; the text prints two cost figures
  (66 % and 63 %) and two machine names for the cluster (m2.4xlarge in the sentence, r3.2xlarge in the table) [opened
  for the second].
- In the kit: the stages of a job (locating, writing, checking, landing) are the pipeline; machines are workers at
  once (p). A rule the kit could follow: width is set stage by stage from that stage's own measured speed-up, and a
  stage whose whole time is near the time of handing it out is not spread.
- Law carried: the record's group 1 bound, 1/(s + (1 - s)/p), holds stage by stage with a different s for each, and the
  job's gain is held by the stage that scales worst. For a short stage T(p) = t_work/p + t_hand-out(p), the second term
  rising with p, so its best p is small. What becomes what: machines, workers at once; scheduling overhead, the start
  of a request and the read of its prefix (Q13, Q4, Q5). No counterpart: the hourly price (the kit's price is tokens on
  the meter, R3).
- Condition carried: met: the kit's stages differ in kind (S5b-2). Broken: the field's stages are data-parallel inside;
  the kit's writing stage is so only after the cut of group 1. Not known: each stage's s (Q12) and the hand-out time of
  one request.
- Size carried: [mine, from the table's figures] from 32 to 128 nodes, four times the machines, the total falls from
  223m2 to 73m44: 3.0 times, 76 % of linear; stage by stage 2.9, 3.1, 2.3, 3.7 and 0.54. The share of the
  worst-scaling stage in the whole grows from 6 % on one node (143m of 2221m) to 21 % at 128 nodes (15m27 of 73m44).
  For the kit nothing can be computed before the stages are timed; the shape says that the stages the record counts
  into s (the whole check, the landing) take a growing share as the writing is widened.
- Group: 1 (its limits); also 5 (the bottleneck that moves).
- Competes with, depends on: the record's group 1 sizes for a job with too few pieces (lines 277 to 281); S2-5 (the
  threshold below which work is not spread); S1-7 (taken too fine it slows the work); S7-15 (overhead as a sum of
  parts). It gives S5a's C4 a second measured case of a short job slowed by width.
- Opened: `P\adam-avocado-2015\text.txt` lines 1771 to 1829.

### S5b-2. Each stage has its own unit of independence; stages that do not commute bound the reordering
- From: `ACC-P08` P08-2 (X-074 lines 339 to 366), P08-4 (lines 291 to 305, 523 to 527).
- In the field: the four steps are cut along different things. Alignment "is parallel per sequenced read"; calling "is
  typically parallel per position or region in the genome"; filtration "may be parallel per position, may involve
  complex traversals of the genomic coordinate space, or may require us to fit a statistical model to all or part of
  the dataset". Reordering stages to save shuffles, a method taken from query optimisation, is bounded: "several
  preprocessing stages cannot be transposed. For instance, reversing the order of indel realignment and base quality
  score recalibration ... will change the inferred quality score distribution". Changing between the two usual sort
  orders "entails a full shuffle and resort of the dataset". The author's reading: the shuffles are "an artifact caused
  by an abstraction inversion" that "requires that all genomic data is processed in sorted order". Law: none stated.
  Sizes: none stated. [account]
- In the kit: the unit of the cut is chosen per stage: locating by file or symbol, writing by place, a whole check not
  at all. A rule the kit could follow: two stages may change places only where neither reads what the other writes.
- Law carried: the test is S1-1's in the kit's terms: a dependence is two accesses to one location, one of them a
  write. A re-sort becomes a re-grouping of the same places under another key (by file for writing, by test for
  checking); a program does it without tokens, a model does not.
- Condition carried: met: the kit's stages do differ in unit. Not known: which pairs of the kit's stages commute (the
  check of one place and the writing of its neighbour, for one): the registered reads of S1-36 would say.
- Size carried: none in the field; none computable.
- Group: 1.
- Competes with, depends on: S1-1, S1-6 (any order that keeps every dependence pointing forward); S7-24 (choosing a
  plan under estimated cost); the record's group 6, point 5.
- Opened: account only.

### S5b-3. A manager laid over tools that were not built for it cuts and retries a second time, and passes everything through files
- From: `ACC-P08` P08-3 (X-074 lines 269 to 289, 506 to 512), P08-5 (lines 377 to 382, 1167 to 1171, 1818 to 1820).
- In the field: the standard toolkit uses map-reduce "as a programming abstraction ..., it does not use map-reduce as
  an execution strategy"; clusters run it under workflow managers "for sharding and persisting intermediate data, and
  managing failures and retries". This "is not only an inefficient duplication of work, but it is also a source of
  inefficiency during execution: the performance of iterative stages ... is bottlenecked by I/O performance". Cutting
  by hand "can lead to imbalance in work distribution and makes it difficult to run algorithms that require aggregating
  data across all partitions, and lacks the fault tolerance" of the cluster engines. The cure: the stages chained in
  one engine's memory, "eliminating three long writes to disk and an additional three long reads from disk"; "we also
  use in-memory caching to amortize write time across several stages". Law: none stated. Sizes: three writes and three
  reads. [account]
- In the kit: a coordinating session over worker sessions, each of which cuts, saves and retries in its own way; and a
  product that goes from one worker to the next through a model's window. A rule the kit could follow: a product
  passes between stages as a reference that a program applies, not as text one model writes out and another reads in;
  cutting, saving and retrying are done at one level only.
- Law carried: a hand-over through a window costs the product's tokens once as output and once as fresh input for each
  reader, and again at every later request of that reader (R1). A hand-over by reference costs none. Three writes and
  three reads removed become three such pairs. No counterpart: disk bandwidth.
- Condition carried: met: in v2 workers propose and a program applies. Broken where a stage's product is prose that
  the next stage has to read (a plan, a finding): the read stays. Not known: how many hand-overs of each kind a job
  has (Q7 by kind).
- Size carried: field: three writes and three reads. Kit: per hand-over, the product's size times (one output + one
  fresh input); where output weighs more than input on the meter the write is the larger part (Q3). Not computable
  before Q3 and Q7.
- Group: 1 (no step that every piece passes); also 8.
- Competes with, depends on: S2-7 (the central channel carries references, not values); S2-38 (large results passed as
  a handle); S5b-36 (a lead that takes every helper's product into its own window).
- Opened: account only.

### S5b-4. An order nobody wrote down, used as a short cut, fails at the corner cases
- From: `ACC-P08` P08-6 (X-074 lines 195 to 202, 514 to 527, 613 to 620, 652 to 654, 901 to 907, 931 to 940).
- In the field: tools "assume invariants about the sorted order of records on disk. This 'stack smashing'
  (specifically, the layout of data is used to 'accelerate' a processing stage) can lead to bugs when data does not
  cleanly map to the assumed sort order. Additionally, since these sort order invariants are rarely explicit and vary
  from tool to tool, pipelines assembled from disparate tools can be brittle"; "it is not clear that these invariants
  actually improve performance" [account]. Sizes: the rebuilt recalibration against the standard tool: "only 5000 of
  the 180B bases (< 0.0001%) ... differ" [opened]. Corner cases: the standard duplicate marker "mishandles" pairs that
  map to two chromosomes because its traversal "is restricted to processing linearly sorted alignments"; "The current
  best-practice implementations of the BQSR and Duplicate Marking algorithms both fail when processing certain
  corner-case alignments. These errors are caused because of the requirement to traverse reads in sorted order"
  [account]. Two wordings of the cause of the 5,000: the thesis has "due to an error in the GATK, where paired-end
  reads are mishandled if the two reads in the pair overlap" [opened]; the 2015 paper ends the same sentence on
  "overlap" (`nothaft-sigmod-2015\text.txt` lines 401 to 408, two columns interleaved) [opened by search]; the old
  account's C4 (its line 440) words it "caused by a sort order invariant", which I did not find at that place.
- In the kit: conventions that later places lean on and no text states: an order of fields, a habit of naming, where
  tests live. The record has the particular (lines 1168 to 1169): "the cut removes the context that carried such
  rules, so they have to be written". A rule the kit could follow: a convention a worker may lean on is a line of the
  shared prefix or a check run by a program; one that is in neither is not leaned on.
- Law carried: no formula. The chain: an unstated invariant, plus data that does not fit it, gives wrong output in few
  cases, silently, found only by a second implementation run beside the first. In the kit such faults pass the place's
  checks; they are not in the pass share of first attempts (Q8's q) but in the share of passing places that are still
  wrong (Q8's e0), and only a look that does not share the invariant sees them (group 3, point 3).
- Condition carried: met: a one-request worker sees only what it is given, so the context that carried a convention
  is cut. Not known: how many conventions a repository has that no check holds.
- Size carried: field: 5,000 in 1.8 x 10^11, about 3 in 10^8, for one stage; no count for the other. Kit: not
  computable; it would be measured as faults found later per landed place among places whose checks passed.
- Group: 1 (the record's C4 particular); also 8 (what the record has to hold: its failure mode A2).
- Competes with, depends on: S1-36 (a shared store punishes what a local run forgives); S5b-37 (decisions nobody
  stated); S7-16 (errors that go together).
- Opened: `P\adam-avocado-2015\text.txt` lines 928 to 940; `P\nothaft-sigmod-2015\text.txt` lines 401 to 408 and the
  old account's lines 440 and 953, by search.

### S5b-6. A table for the whole job gathered per piece and merged; a rate estimated from counts under a uniform prior
- From: `ACC-P08` P08-11 (X-074 lines 944 to 1005, 395 to 400).
- In the field: each read is turned into a list of (covariate, observation) pairs, one observation being one base seen
  with or without an error; then `table <- observations.aggregate(CovariateTable(), mergeCovariates)`; the read set is
  gone through a second time and each base's quality is rebuilt from the table. "we only touch data structures from a
  single thread, and then merge structures in a reduce phase"; shared-memory programs of the field "tend to be impacted
  significantly by false sharing of data structures". Law, equation 2.1, "a Bayesian model of the mismatch probability
  with Binomial likelihood and a Beta(1, 1) prior": E(P_err | cov) = (#errors(cov) + 1) / (#observations(cov) + 2).
  The system "places no limitation on the number or type of covariates"; two are provided. Sizes: none stated.
  [account]
- In the kit: two things. (1) Any figure a job needs over all its places (names in use, which check failed where,
  faults by kind) is built as one small table per worker and merged by a program; no worker writes a shared table
  while it runs. (2) An estimate of a share from counts: the pass share of first attempts and the miss share of a
  check (Q8, Q10), by kind of place.
- Law carried: q(kind) estimated as (passes + 1)/(attempts + 2); m(check, kind of fault) as (missed + 1)/(planted + 2).
  What becomes what: covariate, the kind of place, the model, the check; observation, one attempt or one planted fault.
  No counterpart: the second pass that rewrites every base; in the kit the table re-sizes the number of variants and of
  looks (the record's groups 3 and 4).
- Condition carried: met: attempts are countable and end in a pass or a fail. Broken: the binomial model takes the
  observations of one covariate as alike and independent; attempts at one place by one model fail alike to a degree
  nobody has measured (Q9). Not known: how many kinds the kit's counts can fill; with many kinds and few attempts
  each, most estimates stay near one half.
- Size carried: [mine] nothing seen: 0.50; 3 passes of 3: 0.80; 9 of 10: 0.83; 29 of 30: 0.94. A miss share of 0.10
  can be claimed after 8 planted faults all caught, 0.05 after 18.
- Group: 1 (C1's third device: a whole-sample figure built in parts); also 3 (the counts that size the looks).
- Competes with, depends on: the record's group 3, points 2 and 6 (proof tests supply the counts); S2-26 (load and
  capacity as measured quantities); S7-17 (how the field measures accuracy).
- Opened: account only.

### S5b-7. Overlapping regions merged into maximal hulls by a fold and a merge; every item mapped to its hull; items with none spread at random
- From: `ACC-P08` P08-12 (X-074 lines 909 to 916, 1007 to 1096), P08-13 (lines 402 to 406, 1062 to 1067, 1821 to 1824,
  1976 to 1981).
- In the field: the standard tool finds the regions to be reworked "by traversing sorted read alignments. In our
  implementation, we fold over partitions where we generate targets, and then we merge the tree of targets. This
  process allows us to eliminate the data shuffle needed to achieve the sorted ordering." Each item with evidence
  gives its region; two sorted sets are merged by one rule: if the last region of the first and the first of the
  second do not overlap, join the lists, else merge those two and go on. The result "is used as an index for mapping
  reads directly to realignment targets". Law: a maximal convex hull is the largest region that is the union of
  regions each of which meets it (equations 2.2 to 2.4; symbols partly lost in the plain copy); the test "is trivial
  to check": regions on different contigs never overlap, on one contig they overlap on a line. "The performance of the
  fold depends on the efficiency of the merge function"; both sets have to be sorted. Items that map to no target "are
  randomly assigned to a 'null' target" and are not reworked; "manually randomizing the partitioning for these reads
  ... resolves load imbalance and mitigates stragglers". Not solved: "the region join ... suffers from stragglers due
  to uneven coverage across the genome". Sizes: none stated. [account]
- In the kit: the spanning piece of the record's group 1. Places whose reaches meet are gathered into one coupled set
  by a program, from the reach of each place, by merging in pairs, with no model turn and no pass that orders the
  whole; each place is then mapped to its set; places in no set are dealt out to workers at random.
- Law carried: S_i is the reach of place i (symbols, files); sets are merged while two of them intersect; what is left
  are the connected components of "their reaches meet", each one unit with one owner. What becomes what: a region on a
  line, a set of names from the map; overlap of intervals, a non-empty intersection; a contig, a part of the code with
  no edge to the rest. No counterpart: order along a line and convexity; sets of names are merged over the map's edges
  instead of by one sorted pass [mine].
- Condition carried: met: a program can list a reach for each place, over-reporting (S1-9, S1-11). Broken: code has no
  coordinate that fixes what is near (the record, lines 329 to 331); merging is transitive, so over-reported reaches
  chain many places into one component (the record's section 9, question 2). Not known: the size of the largest
  component on real jobs (the record's measurement 15).
- Size carried: none in the field; none computable.
- Group: 1 (C1's first device: what spans is gathered into a piece of its own).
- Competes with, depends on: S1-45 (a change cut by ownership, dependent edits grouped); S1-17 (statements in one slice
  only); S7-28 (items that belong to several regions: overlap, copies, or a region of their own); S2-39 (one writer
  for each item); the packing in one paired run of the record's group 10 (lines 974 to 976). For the stragglers: S2-11
  and S5a's C11.
- Opened: account only.

### S5b-31. The best width is a property of the kind of job; a dearer resource pays only above its price ratio; the supporting resource has a plateau of its own
- From: `ACC-P13` P13-24 (X-080 Table 1, lines 127 to 565, and lines 570, 581), P13-25 (lines 574 to 579, 590, 593,
  613), P13-26 (lines 570, 582, 588, 594, 609 to 615), P13-29 (lines 581, 590, 599, 615).
- In the field: six programs, each run on processors only and on 2, 4 and 8 accelerators, on two clouds and one
  on-site system. Minutes at 2, 4 and 8 on the first cloud [account, from the table read whole]: 131.99, 88.27, 41.51
  and 145.16, 97.07, 42.19 (the two germline programs); 28.4, 21.54, 28.6 and 83.7, 134.12, 144.48 (two of the somatic
  ones); 145.14, 109.23, 57.18 (the least fitted, 180.2 on processors only). "Although the two germline workflows
  scaled linearly with the number of GPUs ..., somatic callers ran faster with 4 versus 8 GPUs" for some [opened; text
  and table differ in places as printed, and the account lists where]. "results varied between variant callers on
  which numbers of GPUs were the fastest (ranging from 2 to 8); subsequently cost savings reflect a balance between
  speed and cost of a particular machine type that is not consistent between algorithms or cloud providers"; "Adding
  additional GPUs to the somatic runs resulted in minor improvements in runtimes (if any), but substantial increases
  in costs/hour" [opened]. Law: a run costs its machine's hourly price times its time; "we calculated a cost ratio
  metric by dividing the cost of the workflow by the xSpeedup" [opened] (the figure's caption words it "the ratio
  between cost per hour and fold speed-up"). Savings in the table run from 80 % to minus 747 %. The supporting
  resource: accelerator machines are fixed "with 12 CPUs/1 GPU"; on site "adding CPUs does decrease runtimes ..., but
  that reduction of runtimes plateaued after 48 CPUs" (one program at 8 accelerators) [opened]. Two unchecked guesses
  for 4 beating 8: "(1) the algorithm is hard coded to only use up to 4 GPUs, or (2) the MPI used is overloaded by
  adding additional GPUs" [opened]. The software runs on one system only, so 8 is its ceiling; on site the germline
  programs ran 8 and 15 minutes faster than on the clouds, which the authors put down to the closer coupling of
  processors and accelerators. Conditions: the somatic data are synthetic; one recorded run per configuration on the
  clouds [account].
- In the kit: workers at once (p) for each kind of place; a tier of model as the dearer machine; check slots as the
  supporting resource. A rule the kit could follow: the width for a kind of place is read from a measured curve of
  time against width on a small sample of that kind, and ends where the time stops falling; a dearer tier is used for
  a kind of place only where it cuts the work by more than its weight ratio.
- Law carried: cost(p) = rate(p) x T(p). More of the same worker never lowers tokens per job, since its speed-up is at
  most p; only a resource of another kind does, and it pays if and only if its fold is above its price ratio. [mine,
  from the table's own figures] on the first cloud the 8-accelerator machine stands at about 23 to 1 against the
  processor machine (a fold of 52.42 with 56.21 % saved, and a fold of 3.15 with 628.55 % lost, both give 23): a
  program above 23-fold saves and one below loses. What becomes what: the accelerator machine, a stronger or faster
  tier; the price ratio, the tiers' weight ratio on the meter (Q3); the fold, the factor by which the tier cuts tokens
  or time per landed place (Q7, Q8). Host processors per accelerator become check slots per writing worker, with a
  plateau (there at 6 per accelerator, 48 over 8 [mine]).
- Condition carried: met: kinds of place differ, as the six programs do. Not known: every one of the kit's curves.
  The field's own curves rest on single runs and, for the somatic programs, on synthetic data.
- Size carried: field [mine, from the table]: from 2 to 8 accelerators, four times the width, the well-fitted
  programs gain 3.2 to 3.7 (79 to 92 % of linear); one gains 2.5; one is fastest at 4 and one is slower at 4 and at 8
  than at 2. Kit: none computable.
- Group: 1 (its limits); also 6 (point 1 b).
- Competes with, depends on: S5a's C10 (this is its table whole) and C9 (try on a reduced job before widening); S5b-1;
  S5b-22; the record's group 7, point 4 (check slots sized for 1/(1 - f)); S2-5; S7-15.
- Opened: `P\parabricks-pmc10230726\text.txt` lines 570, 579, 582 and 590.

### S5b-36. A lead that starts helpers in batches and waits for each batch; the tokens spent as the main factor of the result
- From: the leads `ACC-P12` P12-51 and P12-53, from their sources opened here:
  `B\anth-research-system\multi-agent-research-system.txt` (113 lines; lines 37 to 90) and
  `B\codex-subagents\subagents.txt` (1,940 lines; lines 1425, 1479, 1502, 1522 to 1528), by search. Vendors' accounts.
- In the field: [opened] a research feature on read-only search tasks: "Subagents facilitate compression by operating
  in parallel with their own context windows, exploring different aspects of the question simultaneously before
  condensing the most important tokens for the lead research agent". "Multi-agent systems work mainly because they
  help spend enough tokens to solve the problem ... three factors explained 95% of the performance variance in the
  BrowseComp evaluation ... token usage by itself explains 80% of the variance". "agents typically use about 4× more
  tokens than chat interactions, and multi-agent systems use about 15× more tokens than chats". A lead on a stronger
  model with helpers on a weaker one "outperformed single-agent Claude Opus 4 by 90.2% on our internal research eval".
  The effort is set by rules in the prompt: "Simple fact-finding requires just 1 agent with 3-10 tool calls, direct
  comparisons might need 2-4 subagents with 10-15 calls each, and complex research might use more than 10 subagents".
  "the lead agent spins up 3-5 subagents in parallel rather than serially; (2) the subagents use 3+ tools in parallel.
  These changes cut research time by up to 90%". The limit: "our lead agents execute subagents synchronously, waiting
  for each set of subagents to complete before proceeding ... the lead agent can't steer subagents, subagents can't
  coordinate, and the entire system can be blocked while waiting for a single" helper. A second vendor's pages on
  helpers: such workflows "consume more tokens than comparable single-agent runs"; parallel writes bring "conflicts
  and increase coordination overhead"; a helper "inherits the parent agent's model and reasoning effort".
- In the kit: the record's R1 to R3 (width is a rate of tokens). A rule the kit could follow: the number of helpers
  for a job is set by a stated rule from the job's size, not left to the lead; what a helper gives back to the lead is
  condensed.
- Law carried: in tokens a system of helpers at about 15 against one agent's 4 is about 3.75 times the tokens for one
  question [mine]; by R2 that is 3.75 times fewer jobs a window, unless the result could not be had otherwise. A batch
  of k helpers ends with its slowest (S5b-16).
- Condition carried: the field's tasks are read-only and broad ("pursuing multiple independent directions"); for
  writing the second vendor names conflicts. The 80 % is variance explained on one search benchmark: it says tokens go
  with success there, not that more tokens on a coding place raise its pass share. Not known: the same break-down for
  coding jobs.
- Size carried: field: 4 and 15 times; 80 % and 95 %; 90.2 %; up to 90 % of the time; 3 to 5 helpers. Kit: by R3 the
  window carries about four one-request workers sustained (the record, lines 316 to 319); a price of 3.75 times the
  tokens for width runs the other way from the record's one-request worker, whose aim is fewer tokens a job.
- Group: 1 (width for independent reading); also 6 (what a job costs in tokens).
- Competes with, depends on: the record's R1 to R3 and its group 6, point 2 (a target per job); S5b-3 (a hand-over
  through a window); S5b-16 (the barrier); S2-8; S2-9 (a model step as an ordinary task of the graph).
- Opened: the two files at the lines named, by search.

### S6a-11. Work drawn at random with repeats: the law of collecting one of each
- From: `FIELD-GENETICS.md` B4 items 1, 2 and 4 (A1-037, A1-038, A1-040); `ACC-P01-genetics.md` P01-1, P01-3; X-006
  lines 28 to 66; X-007 lines 22 to 30; X-016 lines 10 to 215, 302 to 317, 663 to 671.
- In the field: information is written as n short strands "stored in an unordered manner"; reading "produces
  multiple noisy copies of each designed strand, and these copies are retrieved in a completely unordered fashion"
  (X-006 lines 30 to 34); the cost is the coverage depth, "the ratio between the number of sequenced reads and the
  number of designed strands" (lines 45 to 47) [opened]. Each read is one of the n at random, with repeats. Law:
  reads until each of n has been seen once, "E[ν1(n, k = n)] = nHn = n log n + γn + O(1)", γ about 0.577; until k
  distinct of the n have been seen, "E[ν1(n, k)] = n(Hn − Hn−k)", about n log(n/(n − k)) when n − k grows (X-016
  lines 313 to 317) [opened]. The older account, and the paper it read, give this without the factor n ("is Hn -
  Hn-k", X-006 line 64 [opened]). The factor belongs: the count is the sum of the waits n/(n − i), i from 0 to
  k − 1 (X-016 lines 663 to 671 [account]; the sum checked [mine]). At a mean depth c a share e^(-c) of the items
  has not been drawn: the older account's own step from the Poisson law [account; mine: it is the limit of
  (1 − 1/n)^(cn)]. Condition: every item as likely as any other at each read; reads without error; the source of
  each read known (X-016 lines 169 to 194) [account]. Sizes: an earlier diluted experiment still decoded at
  "roughly 1300 reads per strand" (X-016 lines 87 to 92) [account]; the other figures are prices (list (b)).
- In the kit: three things are drawn without control: (i) which place a worker takes, where nothing is handed out;
  (ii) which fault a look brings up; (iii) the order in which results come back. For (i) the record says that a
  list handed out by a program leaves nothing undone (its 4.1, B4).
- Law carried [mine]: picks to cover N places with no hand-out: N H_N: 29 for 10 places, 519 for 100, 7,486 for
  1,000 (2.9, 5.2 and 7.5 picks per place), against N by a list. Share left undone at c picks per place: e^(-c):
  37 % at 1, 5 % at 3, 0.7 % at 5; for less than one place in 100 left, c above 4.6. For (ii): if each of n faults
  is as likely as any other to be brought up by a look, r looks find n(1 − e^(-r/n)) of them and the last cost the
  most: of 100, the first 90 take 226 looks, 99 take 419, all take 519; the last ten cost 56 % of the looks. n
  becomes the count of places or of faults; a read becomes a pick or a look.
- Condition carried: equal chances: broken wherever a model's attention is uneven (S6a-13). Reads without error:
  broken, each look misses (S6a-14). A hand-out by a program is not a random draw at all; there the law says what
  the alternative costs.
- Size carried: as above. To be measured for (ii): whether the count of distinct faults found, against the number
  of looks, follows n(1 − e^(-r/n)) (list (e)).
- Group: 1 (point 4: how work is handed out; touches 3, the count of looks).
- Competes with, depends on: a hand-out by list (the record's group 1, point 4); S6a-12; S6a-13.
- Opened: X-006 lines 28 to 130; X-007 lines 12 to 30; `X-016-utf8.txt` lines 300 to 319.

### S6a-13. Even draws need the fewest; what is drawn rarely holds up the end
- From: `ACC-P01-genetics.md` P01-5; X-016 lines 18 to 19, 536 to 671.
- In the field: Theorem 1: "For any p, E[ν1p(n, k)] ≥ E[ν1(n, k)]", with equality only for the uniform
  distribution (lines 539, 670 to 671); "the expected number of reads ... is minimized when the channel follows a
  uniform distribution" (lines 18 to 19) [account]. Condition: proved for one read per strand (t = 1) with an
  any-k-of-n code; other distributions are open (lines 2075 to 2076). Sizes: none.
- In the kit: whatever picks at random (a worker choosing work, a look choosing what to examine) does best when
  every item is as likely as any other; any skew adds draws.
- Law carried: the theorem as it stands, a read becoming a pick or a look and p_i the chance that it falls on item
  i. At the extreme the wait for the rarest item alone is 1/p_min: with one item of 100 drawn a tenth as often as
  the rest, about 1,000 picks for that one, against 519 for all hundred when the draws are even [mine]. A hand-out
  by a program is beyond the uniform case: one each.
- Condition carried: t = 1 and interchangeable items, as in S6a-12. For looks by a model the distribution p over
  the kinds of fault is exactly what is not known (Q10).
- Size carried: none in the field; the example is mine. To be measured: how uneven looks are over planted faults of
  each kind (the record's measurement 10 gives it).
- Group: 1 (touches 3, point 2: a look's miss share is not one number where its attention is uneven).
- Competes with, depends on: S6a-11.
- Opened: account only.

### S6b-7. Numbering up: many identical channels, equal treatment put into the shape of the distributor
- From: FIELD-CHEMISTRY: A2-012, A2-013, A2-014, A2-015, A2-016, A2-017 (K2; numbering lines 44 to 45, 62 to 69, 92 to
  100, 125 to 132, 142 to 146, 190 to 207, 234 to 256, 276 to 291, 348 to 366), A3-001, A3-002 (K2 added, items 1 and
  2; mdpi lines 38 to 43, 163 to 186).
- In the field: throughput is raised "by parallelizing microreactors and/or microchannels", a method that
  "ensures that research results carried out in a single microchannel can be directly applied to the design" of
  the plant (numbering 44 to 45, 62 to 64). Law: "The flow equipartition ... is required in order to get the same
  residence time, which results in the same conversion and selectivity" (94 to 97); the uniformity "depends
  largely on the shape of manifolds" (97 to 100). The distribution is computed from a network: each channel one
  compartment, each manifold cut into as many compartments as there are channels, pressure and mass balances
  around each loop; it holds "under laminar flow conditions where the relationship between pressure drop and the
  flow rate in each channel is linear, and the additional pressure drops at entrance, exit, corner, branching,
  and merging of channels are negligible" (197 to 207). "Control by design": flow, temperature and reaction time
  are "implicitly controlled by the shape", which "makes it possible to achieve given operating conditions
  without incorporating a large number of sensors and actuators" (282 to 291). Sizes: twenty channels with a
  trapezium manifold reach equal flow (279 to 281); a channel that widens along its length gives by-product
  yields of 12 % and 16 % against 14 % and 20 % and 6 % more productivity (249 to 255). The thermal and the flow
  design separate only "if reaction progress can be neglected in the inlet and outlet manifolds" (143 to 146).
  The simple model misses "shortcut flow observed at the corners" (348 to 352). A simple model is used first
  because the rigorous one finds its gradient "by repeating CFD simulations while perturbing each design
  variable" (64 to 67). A sensor and an actuator on every reactor "leads to a complicated system which would
  cause various problems during operation" (mdpi 38 to 41) and is "not realistic in terms of cost and
  maintenance" (176 to 180). Three distributors: bifurcation, only for 2 to the n reactors; manifold, any number,
  a blocked reactor found only with a sensor at each; split-and-recombine, a blocked one found "by using two
  sensors" (166 to 186; the lines are doubled in the copy).
- In the kit: N one-request workers on one prefix are the channels; the dispatcher and the prefix are the
  distributor. A rule the kit could follow: equal treatment is built into the form of the request (a
  byte-identical prefix, one model and setting per kind of place, pieces cut to equal size, one check), not
  watched and corrected worker by worker; then what is measured on one request holds for N at once.
- Law carried: in the regime where one request's outcome does not depend on how many run (the field's linear
  regime), q and tokens per place measured at W = 1 hold at W = N. Unequal pieces are channels of unequal
  resistance: they see unequal "residence time" and give unequal conversion; the cut into equal pieces (group 1)
  is the manifold's shape. No counterpart: the resistance network itself.
- Condition carried. Broken: identical channels; places differ, only the form of the request is alike. Cannot be
  known yet: where the linear regime ends on the platform, that is, whether a request's service depends on W (a
  prefix written by one request and not yet readable by the next, Q5; a count limit, Q1): these are the field's
  entrance and branching losses, taken as negligible there.
- Size carried: the field's spread across five reactors is under 2 % for the distributor alone and under 5 %
  running (S6b-8). For the kit: q and tokens per request at W = 1 and at W = N, their difference being the
  non-uniformity. Not measured.
- Group: 1 (touches 5).
- Competes with, depends on: competes with a monitor and a correcting rule on each worker (group 5's loops);
  depends on Q5.
- Opened: numbering 40 to 48, 60 to 70, 90 to 100, 125 to 132, 140 to 146, 190 to 207, 232 to 256, 274 to 291, 346 to
  366; mdpi 36 to 44, 163 to 206.

### S6b-8. The faulty one among many alike, named from two shared measures chosen so that each fault moves them in its own direction
- From: FIELD-CHEMISTRY: A3-003, A3-004, A3-005, A3-006 (K2 added, items 3 to 6; mdpi lines 187 to 206, 255 to 340,
  405 to 461).
- In the field: when one reactor blocks, "the flow and pressure distributions inside the [distributor] change",
  and the deviation at the two measuring points "is different according to the blocked reactor" (mdpi 190 to
  194); "if the distance between two lines in the pressure change diagram is short, this will lead to
  misdiagnosis" (196 to 199). Law: choose the two sensor places and every channel resistance so that the largest
  cosine between the change vectors of any two reactors is least (255 to 264, 283 to 287), subject to a constant
  feed, equal flow in the normal state within a tolerance, bounds on resistances, pressure drop equal to
  resistance times flow in every compartment, and the balances (266 to 281, 288 to 319). Sizes: five reactors; 27
  channels and 16 joints; 10 closed loops (313 to 314); a blocked reactor at 10,000 times the normal resistance
  (165 MPa against 16.5 kPa per unit of flow, the table read by order, 332 to 340); each vector at least 10 kPa
  and the total drop at most 260 kPa (325 to 327). Measured: flows 1.00, 1.01, 1.00, 1.01, 0.99 (435 to 437), "less
  than 2%" between largest and smallest for the distributor alone (414 to 415), "less than 5%" with the reactors
  running, stable "for over 1 hour" (447 to 450). Each artificially blocked reactor was identified (458). When one
  was blocked, "the flow rate shift becomes large as the [reactor] is closer" to it, and "the yield decreased
  because the reaction time was shortened when the flow rate was increased" (454 to 457). Conditions: linear
  resistances; one blockage at a time (the formulation is for "a single blocked" reactor, 289 to 290);
  resistances made to design, each tube measured first (407 to 409). It names the blocked one; it does not
  restore equal flow.
- In the kit: per-request measures are free: every response carries its own counts (tokens read from the cache,
  written to it, output, time). The limit that two sensors relieve, the cost of a sensor on every unit, has no
  price in the kit. What carries, as rules it could follow: (i) the measures watched per round are chosen so that
  each kind of fault moves them in a distinct direction, and each signature is large against the noise (the
  field's floor of 10 kPa); (ii) when one worker stalls, the load is not spread over the others so as to keep the
  total: in the field the neighbours' flow rose and their yield fell.
- Law carried: the criterion, least of the largest cosine between any two fault signatures. For illustration
  [mine]: with the four counts above, a lapsed prefix moves cache reads down and cache writes up; a stalled
  worker moves time up and output to nothing; a broken check moves the pass share to 0 or 1 with the counts
  unchanged. Two faults at once add their vectors and can be misnamed, as in the field.
- Condition carried: one fault at a time is not guaranteed in the kit. Linear addition of signatures is
  assumed.
- Size carried: none can be computed; the signatures are to be measured with planted faults (the record's
  measurement 10 covers it).
- Group: 1 (touches 5, point 9, and new: measuring the result).
- Competes with, depends on: rule (ii) competes with a dispatcher that holds throughput constant (S6b-21);
  depends on S6b-7.
- Opened: mdpi 163 to 206, 255 to 340, 405 to 461.

### S7-14. The work cut by estimated load, and each worker given only the tree its region can need
- From: `FIELD-TREE-barnes-hut.md`: A9-069. `ACC-P14`: P14-38, P14-39, P14-40, P14-41, P14-43. `ACC-P15`: P15-1,
  P15-2, P15-3, P15-4, P15-6, P15-7, P15-8, P15-9, P15-22. `ACC-P17`: P17-75, P17-86, P17-87.
- In the field: "The basic problem in designing a parallel algorithm is the decision of 'who gets what data,
  when?'" (P15-22) [account]. Three steps: divide the bodies among processors; build in each a representation of
  the tree; each processor's bodies walk its own tree "exactly as in the sequential algorithm" (P14-38).
  **(1) The cut** [account]: space is halved again and again, each cut placed where the work below it is a share
  p of the whole, W(x_split) = p; a body's work is what it cost in the last step, good "to a few percent", so the
  cut is found no more finely than that; at the first step all bodies count alike (P14-39, P14-40). The work of
  building is not carried by the bodies, so p is corrected by the imbalance measured in the last step:
  p_new = p_old - l_old w, with w = 0.75 "chosen to prevent the percentile from oscillating", held to
  0.25 < p_new < 0.75, and back to the median when the directions of the cuts change (P14-41). The longest side
  is cut, and the direction changes only when another side is more than 20 % longer (P14-43, P15-1). Simpler
  forms: "order bodies as they would be encountered in a tree-walk, estimate the computational work required to
  calculate the force on each, and give each processor the job of computing forces for a contiguous block of
  bodies" (`text-treeguide.txt` lines 99 to 102) [opened]; leaves in the order of a space-filling curve with work
  sampled (P17-86); halves of equal count (P17-75). **(2) The locally essential tree** [account]: each processor
  holds only the part of the tree its region can need; without it "every processor would need to construct the
  entire BH tree" and large runs "would be impossible on distributed memory parallel computers" (P15-2). It is
  made in log2(N_proc) exchanges: queue what the other side may need, drop what this side never will and put a
  terminal summary cell in its place, exchange, merge (P15-4, P15-6, P15-9); five kinds of object and five flags
  keep this consistent (P15-8); the traffic is a few large blocks of fixed-size items (P15-7). "Sender decides
  what other processors need its parts, then sends these subsets" (P17-87). **(3) The test that decides**
  (Salmon 7.3, lines 5989 to 6067) [opened]: may any point of that region open this cell? "the correctness of the
  algorithm is assured if the DomainOpeningCriterion returns 'false-positives,' but no 'false-negatives'". A false
  positive leads "to unnecessary data communication, and memory usage"; after a false negative the processor
  "would try to inspect the descendants of the cell, which would not be available". The test has to answer
  before the cell is complete: "the geometry of the cell and the geometry of the domain are all that
  DomainOpeningCriterion can use". Under an opening rule that depends on the cell's contents this gives "a very
  large number of false-positives"; under an edge rule "there are no false-positive returns", because "the
  distance used by DomainOpeningCriterion is precisely the same as the distance used by the OpeningCriterion
  itself", and since a larger theta serves the same accuracy "the tree building overhead is much smaller ... both
  in terms of memory and cpu". **(4)** What is queued is sent "in [its] original form": an insert into something
  queued is made on a copy (P15-9) [account].
- In the kit: (1) how places are dealt to slots. (2) and (3) what a worker's prefix holds: the locally essential
  tree of its area, settled by a program before the round by a test that may give too much and may not give too
  little.
- Law carried: (1) W(x) = p, with p corrected by 0.75 times the last measured imbalance inside 0.25 to 0.75; the
  work of a place taken from the last job or round and trusted to a few per cent only. (3) A one-sided test on
  fixed attributes: for an area A and a node c, if any place of A could open c under the place's rule, c's
  children are given; otherwise c's summary. The cell's geometry becomes the map's facts about borders, fixed
  before the round; the cell's contents become what the round's work will change. This is the form of group 1's
  "neighbour's side given as fixed text" for the whole tree and not only for direct neighbours. (4) A summary
  that has been given out is not altered during the round.
- Condition carried: (3) is met if the opening rule uses fixed attributes (S7-2's edge form). A rule by content
  (S7-4) cannot be applied ahead without many false positives; the field uses each, for different work.
  One-sidedness: the kit's map is said to over-report, and a miss shows as a registered read of something not
  given. (1) rests on the next step resembling the last ("if any body's local particle density fluctuates
  rapidly then the time-step is much too large", P14-40): a job's second round resembles its first only if its
  places are of one kind. Not known.
- Size carried: the field's: w = 0.75; 0.25 to 0.75; 20 %; a few per cent. In the kit: the law of how much a
  worker must hold is in S7-15.
- Group: 1 (the cut, the margin) and 9 (a).
- Competes with, depends on: a cut by estimated work competes with group 1's cut by fixed equal borders (which
  needs no estimate); blocks dealt ahead compete with places pulled by free slots (group 5, point 3). Depends on
  S7-2.
- Opened: Salmon 5989 to 6067; `text-treeguide.txt` 94 to 102. The rest account only.

### S8b-6. At an edge: keep the coupling whole and fade what is asked
- From: P22-5 (`burak-fiete-2009` lines 191 to 288, 833 to 842), P22-6 (lines 227 to 273, 293 to 300).
- In the field: a sheet with free edges has to re-form its pattern at the edge as the pattern flows. Ending
  connections and drive abruptly distorts the edge, and edge distortions "globally destroy the possibility of
  generating grid-like SN responses for any neuron, including those in the interior". Fading the connections
  makes a band of uniform activity at the edge. What works: the connections kept the same everywhere and only the
  outside drive tapered to zero. **Law:** "boundary effects scale as the ratio of network periphery to network
  area"; the taper has to be gradual "compared to the spacing between activity blobs". **Sizes:** tapers over 64,
  32 and 16 cells at 128 cells a side, the sharper the more the pattern sticks; 256 a side with the middle taper
  does better; "we were unable to construct an aperiodic network substantially smaller than 10^4 neurons which
  performs comparably well"; a sheet with edges is "upper-bounded in [its] performance by the corresponding
  periodic network" (P22-5, P22-6, P22-12) [account]. Condition: "requires attention to details and tuning".
- In the kit: the border of a piece cut out of the code (group 1, device (ii): the neighbour's side as fixed
  text). The three endings of the sheet, in the kit's terms: nothing beyond the border given and work asked up to
  it (abrupt); the neighbour's side given thinned while work is still asked up to the border (faded coupling); the
  neighbour's side given whole near the border while what the piece is asked to change falls off toward it, the
  border items themselves belonging to the spanning piece (faded drive). As a rule the field supports the third
  and says of the first that its fault is not confined to the border.
- Law carried: the share of a piece that is border falls as the piece grows, as border over content. For code the
  exponent is not known: it is how fast the count of spanning items grows with the size of a piece. The margin's
  width is measured against the reach of one dependency (the field: the taper against the spacing of the bumps).
- Condition carried: a piece large against its border: the problem's, per repository; cannot be known before
  the record's measurements 14 and 15 (reads across a border; the share of changes that span).
- Size carried: none can be computed. The field's own: a taper over a quarter of the sheet's side worked, one
  over an eighth stuck [account: 32 and 16 of 128].
- Group: 1
- Competes with, depends on: the record's group 1, piece size (many small pieces have more border per content);
  9 (d) borders as odds.
- Opened: account only.

### S8b-10. Parts with no carry between them: what splits and what needs the whole
- From: A10-030 (G8), A10-031 (G9), P22-46 to P22-56 (`rns-rome-lecture6-2023`, slides 3 to 33, lines 21 to 666).
- In the field: (the arithmetic the grid code is likened to; a lecture on residue number systems) a number is held
  as its remainders by several moduli. **Laws:** with pairwise coprime moduli every number below M = the product
  of the moduli has one representation; with moduli that share a factor two numbers share one (with 2, 4, 6 both
  0 and 12 read 0, 0, 0) (P22-47). Adding, subtracting and multiplying are done part by part and "do not require
  carries between digits"; "the execution time is determined by the largest module" (P22-49, P22-53). "A large
  number of small moduli is desirable" for speed, at the price of "more units, one for each module", and of a
  conversion that is "a sequential procedure whose number of steps depend on the number of modules" (P22-49).
  The parts are best alike in size (P22-51). What does not split: "comparison in RNS is a difficult operation,
  because RNS is not positional or weighted": that one number "is almost twice" another "is far from apparent"
  from their parts; sign, overflow and division likewise (P22-46, P22-54). Order is recovered by converting to a
  weighted form, lowest part first, one modulus at a time (P22-55); turning the parts back into the number "has
  been one of the major impediments" (P22-56). The scheme pays "in which the number of additions and
  multiplications is much greater than invocations of magnitude comparison, overflow detection, division"
  (P22-46). **Sizes:** a range of 100,000 takes 17 bits whole; the parts 15, 13, 11, 8, 7 cover 120,120 in 18
  bits with no part wider than 4 bits; 32, 31, 15, 7 cover 104,160 in 17 bits (P22-50, P22-51) [all account; the
  slides' formulas for the weighted form and for the remainder theorem are not legible in the copy]. Inside a
  part carries remain (P22-52).
- In the kit: a job cut into pieces, with the same law as the record's group 1 seen in arithmetic. As a rule: the
  frequent operation (writing and checking one piece) is one that splits; the elapsed time of a round is that of
  its slowest piece, so pieces are made alike; the operations that need the whole (the whole check, deciding which
  of two whole results is better, knowing that the job is done) are few and are paid for by a walk over the
  pieces; the cut is sound only if no two pieces overlap in what they decide, else two different wholes look the
  same in every piece.
- Law carried: T_round = the largest t_i, not their sum; T_join grows with the number of pieces when the join
  goes one piece at a time, and does not when each piece's weight in the whole is worked out beforehand (the
  remainder theorem's form; in the kit, what the spanning piece settles first); splitting pays in proportion to
  (piece operations)/(whole operations). The parts say whether two results are equal part by part and nothing
  about which is larger: from pieces that each pass, the order of two whole variants cannot be read.
- Condition carried: pairwise independence of the pieces: the problem's, and where it fails it fails as the field
  says ("passes alone, fails together", the record's group 3). Few whole operations per piece operation: met by
  count in a job of many places.
- Size carried: the field's: five parts bring the width of one operation from 17 bits to 4 for one bit more of
  representation [mine: 18 against 17]. For the kit none: the share of a job that needs the whole is Q12, not
  measured.
- Group: 1 (touches 3)
- Competes with, depends on: S8b-8 (a place-value tree shows order and carries between levels); the record's
  section 5, row 6 (how passed places are joined).
- Opened: account only.

---

