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
