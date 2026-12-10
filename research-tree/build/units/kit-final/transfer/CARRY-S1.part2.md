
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
