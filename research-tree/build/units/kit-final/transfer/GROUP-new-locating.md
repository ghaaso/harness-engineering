# Group new: locating

21 blocks, from: S1 S4b S5a S5b S6a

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

### S4b-13. Finding by the language server in place of search and read
- From: `ACC-O7d`: O7d-31 (`costs.md` lines 287 to 289).
- In the field: "A single 'go to definition' call replaces what might otherwise be a grep followed by reading
  multiple candidate files"; installed language servers "report type errors automatically after edits, so Claude
  catches mistakes without running a compiler". Condition: typed languages; the plugin installed. [account]
- In the kit: the locating step done by a program that answers exactly (S1's new group), and a check by a program
  after each edit (group 3, point 2: "a check by a program misses nothing of the kinds of fault it tests").
- Law carried: reads per symbol located: 1 call, against 1 search and k candidate files; k is not given.
- Condition carried: typed code. For dynamic code nothing is said: the record's section 9, question 3.
- Size carried: none in the page.
- Group: new: locating.
- Competes with, depends on: S1's blocks on locating.
- Opened: account only.

### S5a-46. What the worker does not know is fetched for it: retrieval by sections, a summariser in between; error, lookup, corrected code
- From: `ACC-P07`: P07-2, P07-4, P07-5 (ai-coscientist-2023 lines 111 to 227, 230 to 308, 362 to 383).
- In the field: [account] every section of an interface's documentation is embedded beforehand, the planner's
  query at run time, and sections are chosen by distance; for an interface the model does not know, one function is
  chosen first and its documentation passed "through a separate GPT-4 model to perform code retention and
  summarization" before the planner sees it; one short page sits in the system prompt and the rest is retrieved
  (114 functions; a catalogue of 1,110 items) (P07-4). A searching sub-agent grounds plans: graded on five points
  with anything under three a failure, the searching model reached the top mark on 4 of 7 cases, and on one case
  every model without search was wrong (P07-2). In the joined study the planner used a wrong method name, then
  consulted the documentation and corrected the code; the module in question was released after the model's
  training data ended (P07-5).
- In the kit: what a place needs and the model cannot recall: an interface newer than the model, the repository's
  own forms. It is retrieved by section and given.
- Law carried: none stated.
- Condition carried: in the case shown the lookup came after the error: one failed attempt was spent first. Whether
  a program can tell beforehand that a place uses an interface the model does not know: not known.
- Size carried: none for the kit.
- Group: `new: locating`; also 9 (a).
- Competes with, depends on: S5a-47; S5a-14.
- Opened: account only.

### S5a-47. Retrieval cut into tools the agent calls in any order, with a live status and a stop rule
- From: `ACC-P11`: P11-1, P11-2, P11-7, P11-10 (ai-paperqa2 lines 86 to 151, 576 to 694, 1114 to 1118).
- In the field: [account] the system "treats retrieval and response generation as a multi-step agent task instead
  of a direct procedure"; four tools; the agent "can return to and change keyword searches ... after observing the
  amount of relevant papers it finds"; the version with "a hard-coded sequence of actions ... had significantly
  lower accuracy (t(3.7) = 3.41, p = 0.015)". In the best runs: 1.26 ± 0.07 searches and 0.46 ± 0.02 link
  traversals a question; the tools share one state (P11-1). **The stop rule, in the prompt:** "Once you have five
  or more pieces of evidence from multiple sources, or you have tried a few times, call [the answer tool] ... The
  current status of evidence/papers/cost is {status}" (P11-7). Candidates: 12 by default; chunks overlap by 750
  characters (P11-2). Parsing: one parser gave 16,040 tokens a paper on average and the other 8,903 over 5,363
  papers; better parsing and larger chunks "did not significantly increase precision, accuracy, or recall" on the
  retrieval test, and mattered for tables (P11-10).
- In the kit: how what a place needs is found: in a fixed order by programs (S5a-11), or in the worker's own order
  with a status line and a stop rule.
- Law carried: the stop rule: enough evidence from more than one source, or a few tries; the state of evidence and
  cost is shown to the worker at every step.
- Condition carried: the field's task is search in an open literature, where "finding the correct paper ... often
  requires iterating and revising queries". In a repository the map is closed and a program can list a symbol's
  users; whether the worker's own order still gains there is not known.
- Size carried: [mine] with 1.26 searches a question on average, the gain over the fixed order came from about a
  quarter of a second search per question. One parser's output was 45 % smaller in tokens than the other's.
- Group: `new: locating`; also new: when the plan is made.
- Competes with, depends on: a new competing place, list (d) row 3: fixed access patterns against the worker's own
  order of search.
- Opened: account only.

### S5a-49. One step outward along the links from the best-scored, kept by overlap
- From: `ACC-P11`: P11-6 (ai-paperqa2 lines 106 to 108, 163 to 167, 759 to 867).
- In the field: [account; four places opened] from every paper that holds a summary scored 8 or more, the links
  are followed one step, forward and back; the candidates are put in bins by how many of the starting papers they
  are linked to; bins under a threshold are dropped and a cap of twelve applied. **Law:** the threshold is the
  overlap fraction times the number of starting papers, rounded up; the fraction's default is one third (the plain
  copy prints it as "31" and "13", lines 795 to 796, 821) [opened]. The worked case: six starting papers led to
  "one DOI cited by four papers, five DOIs cited by three papers, 29 DOIs cited by two papers, and 428 DOIs cited
  by just one paper" (lines 812 to 813); "with an α = 2/5 and traversing from six source DOIs, all citations not
  appearing in at least three source DOIs were discarded" (lines 817 to 819); under the cap this "meant ... only
  keeping six of the bin of 29" (line 822) [opened]. The account copies the two statements as they stand; by the
  rule they belong to two values of the fraction [mine]: at 2/5 the threshold is 3; at the default 1/3 it is 2,
  and one, five and then six of the 29 fill the cap of twelve. About nine in ten of all links met were linked to
  one starting paper only. Without the step, recall of the right source fell significantly; accuracy fell at p =
  0.069.
- In the kit: the record's group 9 (a), distance counted along the map's edges: one step along who-uses-what from
  the places already found to matter, keeping what is tied to a set share of them, under a cap.
- Law carried: threshold = the fraction times the number of sources, rounded up. A use in the kit [mine]: a symbol
  used by at least that share of a piece's places is a candidate for the prefix that the piece's places share.
- Condition carried: the links have to be in the data; the field's sources of links were partial. The kit's map
  over-reports edges (the record), which makes the bins wider, not empty.
- Size carried: in the worked case 6 of 463 candidates pass the default threshold before the cap is filled from
  the next bin: the overlap rule sets aside 98.7 % [mine].
- Group: `new: locating`; also 9 (a) and 6.
- Competes with, depends on: S5a-47; S5a-13.
- Opened: ai-paperqa2 lines 794 to 796, 811 to 822.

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

### S6a-15. The wait for one named item when reads cannot be addressed
- From: `FIELD-GENETICS.md` B4 item 3 (A1-039); `ACC-P01-genetics.md` P01-13, P01-15; `ACC-O5-genetics.md` O5-1,
  O5-3; X-006 lines 72 to 89, 123 to 223; X-016 lines 1203 to 1333, 1492 to 1515.
- In the field: the user wants one of the k information strands and can only draw at random. Laws: with no code
  each read is the wanted strand with chance 1/k: "E[τi] = n and Tmax = Tavg = n" for n = k, and "P[τi > r] =
  (1 − 1/n)^r" (X-016 lines 1226 to 1255) [account]. The code that is best for reading everything gives nothing
  here: for a systematic any-k-of-n code "E[τi(C)] = k" (X-016 lines 1514 to 1515) [account]; "This is as good (or
  bad) as not using any code at all" (X-006 lines 73 to 76) [opened]. A code that holds no plain copy of the
  strand is worse: "(k/R) log(1/(1−R)) > k" (X-016 lines 1498 to 1508) [account]. The classical families do no
  better: "Hamming, simplex, systematic MDS, Golay, Reed-Muller, the random access expectation is k" (X-006 lines
  217 to 218) [account]. The general formula counts the subsets that give the strand back: E[τi(G)] = nHn − Σ
  α_s^i(G)/C(n − 1, s), s from 1 to n − 1, α_s^i the number of s-subsets of the columns whose span holds the
  strand (X-006 lines 209 to 216) [opened in the copy with symbols, where the sum, α and "n−1" over "s" stand on
  separate lines; the binomial is the account's reading and fits what is printed]. For general sizes the problem
  is "an open and intriguing question" (X-006 lines 195 to 196). Condition: uniform draws with repeats; no errors;
  codes over a field of q elements, q a prime power.
- In the kit: a worker or a program that needs one named fact and can take only what comes: a store without an
  index, results that return in no order, a text searched by reading through it.
- Law carried [mine]: with k items in the pool and no way to address them, the wait for a named one is k reads on
  average, and the chance of still waiting after r reads is (1 − 1/k)^r: 37 % after k reads, 5 % after 3k. An
  index makes it 1. The field's finding carries whole: spares arranged for getting everything back do not shorten
  the wait for one thing.
- Condition carried: "cannot be addressed" is a condition the kit breaks by choice wherever a program keeps a map
  (the record's part 1); there the limit does not bind and S6a-16 buys nothing. It holds where the kit has no key:
  the order in which the results of a round come back, and what a model finds by reading through a long text.
- Size carried: a factor k between reading through and looking up: 100 for a pool of 100 items.
- Group: new: locating (S1's group; touches 9 (a)).
- Competes with, depends on: S6a-16.
- Opened: X-006 lines 28 to 130; `arxiv-2501.12274-dna-storage-random-access.utf8.txt` lines 796 to 804.

### S6a-16. Mixed copies: a named item got back from combinations before its own copy comes
- From: `ACC-P01-genetics.md` P01-14, P01-16, P01-17; `ACC-O5-genetics.md` O5-2, O5-4, O5-5, O5-6, O5-8, O5-9,
  O5-10; X-016 lines 1280 to 2051; X-006 lines 131 to 141, 192 to 205, 228 to 369, 488 to 873.
- In the field: each strand is written plainly and also in small sums with others. A strand is then got back from
  its own copy or from any set whose span holds it ("x1 = −x2 + (x1 + x2)", X-006 lines 131 to 132; only the span
  of what was drawn matters, lines 138 to 141) [account]. Laws and sizes [account unless said]:
  - one parity strand does nothing: a (k + 1, k) code has E = k (X-016 lines 1342 to 1360, 1471 to 1476);
  - four strands and their four neighbour sums: "E[τ1] = 403/105 ≈ 3.838 = 0.9595k" (X-016 lines 1526 to 1587);
    blocks of this code keep the ratio (lines 1632 to 1749);
  - twice as many written as wanted (rate 1/2): below 0.9456k as k grows; the limit is (8√3π − 18)/27 (X-006 lines
    200 to 202), which is 0.9456 [mine: 8 x 1.7321 x 3.1416 = 43.53; less 18; over 27];
  - two strands, solved in closed form: the best is 0.914 x 2, with plain and mixed copies in a fixed proportion
    (X-006 lines 297 to 333; in X-016, lines 1775 to 1858, the share of plain copies is 2 − √2 = 0.586);
  - three strands: 0.8815 x 3, at 0.834 plain copies of each strand per mixed copy of each pair (X-006 lines 556
    to 565); four: at most 0.8638 x 4, at 0.95 (lines 613 to 617, 722);
  - any number: at most π²/12 = 0.8225 per strand in the limit, with plain copies and pair sums drawn alike
    (X-006 lines 741 to 756, 833 to 836); the bound uses the symmetric choice, which the authors' own
    computations say is not the best (lines 737 to 740);
  - the floor: "T_max ≥ (k+1)/2" for any code (X-016 lines 1889 to 1912); with the rate, n − (n(n − k)/k)(Hn −
    Hn−k) (X-016 lines 1919 to 1998; X-006 prints the same bound with its factor flattened, line 2893 of its copy
    with symbols [opened]); by rate, 1/R + ((1 − R)/R²) log(1 − R), which is 1/2 as R goes to 0 and 1 as R goes
    to 1 (X-016 lines 2002 to 2036);
  - balance: making the numbers of copies equal across the strands, and across the mixed forms, lowers both the
    worst and the mean wait (X-006, Lemmas 2 and 3, lines 264 to 296); that the even pattern is the best in general
    is conjectured, and proved for two strands only (lines 859 to 866);
  - the picture: strands are points and pair sums are lines between them; a strand is got back "if and only if" its
    point "belongs to a connected component ... that contains a cycle", a drawn point counting as a cycle of
    length 1 and a pair drawn in two forms as a cycle of length 2 (X-006 lines 514 to 525).
  Condition: uniform draws; no errors; sums exist (a field); many columns (the limits are for large numbers of
  copies); the wait per strand does not rise when the message is made longer, "T(ak)/(ak) ≤ T(k)/k" (X-006 lines
  203 to 204).
- In the kit: where a named fact cannot be looked up, facts held in combination (a check on a pair of places) can
  settle it before its own check returns.
- Law carried [mine]: for one named item under unaddressed reads, the gain from any arrangement of spares lies
  between a factor 1/2 (the floor (k + 1)/2k) and the best known, 0.82; an index gives a factor 1/k (S6a-15). So
  the field's own sizes say what mixing is worth against addressing: less than 2 against k. The picture carries in
  part: with a check per place (a point) and a check per join (a line), a place is settled when its component of
  passed checks holds a cycle, if a join check fixes one side once the other is known. That "if" is the property
  of a sum over a field, and code text does not have it in general: a join that passes with one side right shows
  that the other side fits at the border, not that it is right. It holds for the facts a join does determine (a
  signature, the type of a field). What has no counterpart: the sums, the size of the field, the best proportions.
- Condition carried: unaddressed reads: broken by choice in most of the kit (S6a-15). A join that determines:
  holds for some facts only; which ones is a question for the field on the structure of code.
- Size carried: 0.82 to 0.95 of k against 1/k. Nothing further can be computed for the kit.
- Group: new: locating (touches 3: which look can settle which place).
- Competes with, depends on: S6a-15 (an index); the record's whole check (group 1, point 3).
- Opened: `arxiv-2501.12274-dna-storage-random-access.utf8.txt` lines 2351 to 2355 and 2889 to 2894; the rest
  account only.

