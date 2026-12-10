# Account P50: the structure of code and of work (kit final design, step 2)

Reader P50 (Opus), 10 December 2026, under `research-tree/build/briefs/KIT-FINAL-STEP2-READ.md`. In the field's own
terms only: no judgment, no design, nothing carried over. The field's existing account
(`research-tree/build/units/kit-redo/FIELD-KIT-codestruct.md`, 10 lines) holds no entry, so every entry below is new.

| id | key | text | lines in plain copy | lines read | entries |
|---|---|---|---|---|---|
| X-318 | C9a | Reps, "Program analysis via graph reachability", TR1386 (1998); plain copy `research-runs/kit-redo-2026-12-07/kit/C-codestruct/C9-reps-graph-reachability/reps-tr1386-iisc.txt` | 2176 | 1-2176 | 22 (P50-1 to P50-22) |
| X-314 | C5 / codeplan | Bairi and others, CodePlan, arXiv 2309.12499; `research-runs/kit-arch-2026-12-01/C/codeplan/paper.txt` | 1911 | (filled below) | |
| X-315 | C6 / agentless | Xia and others, Agentless, arXiv 2407.01489; `research-runs/kit-arch-2026-12-01/C/agentless/paper.txt` | 1780 | (filled below) | |
| X-337 | LANE-C.md | Earlier round's field file, lane C; `harness-engineering/research-tree/build/units/kit-speed/arch/LANE-C.md` | 584 | (filled below) | |

Note on the Reps plain copy: it is not UTF-8 and pdftotext lost most mathematical symbols (arrows, set membership,
union, meet, lambda, the "lambda S." of the dataflow functions, the reversed-relation bars over "pointsTo"). Formulas
below are quoted as the plain copy shows them, with the lost symbol named in square brackets where the sentence
around it says what it is.

---

## Text X-318: Reps, Program analysis via graph reachability (TR1386)

## P50-1. CFL-reachability: a path counts only if its word is in a context-free language (X-318, C9a)
- What it is: edges of a graph carry labels from an alphabet; a path's word is the concatenation of its labels; a path
  connects two nodes only if its word belongs to a given context-free language L. This filters out paths that a plain
  reachability question would count.
- Law: Definition 2.1: "A path in G is an L-path if its word is a member of L." Four varieties: all-pairs L-path,
  single-source, single-target, single-source/single-target; also multi-source, multi-target, multi-source/multi-target
  (lines 149-169). Example: L of matched parentheses and square brackets with e's interspersed; exactly one L-path s to t,
  word "[(e [])eee [e ]]" (lines 171-184).
- Sizes: none stated beyond the example.
- Conditions: "A CFL-reachability problem is not an ordinary reachability problem (e.g., transitive closure)" (lines
  145-147).
- Cannot do: none stated here.
- Depends on: nothing.
- Place: s.2, Definition 2.1, lines 142-184.

## P50-2. Ordinary reachability and CFL-recognition as the two special cases (X-318, C9a)
- What it is: ordinary graph reachability is CFL-reachability with every edge labelled e and L = e*; transitive closure
  is "the all-pairs e*-problem"; ordinary reachability is the regular-language special case. CFL-recognition of a string
  is a single-source/single-target CFL-reachability problem on a linear (chain) graph of |string| edges.
- Law: "There is an L-path from s to t iff [string in] L [100]" (lines 196-200).
- Sizes: single-source ordinary reachability "in time linear in the size of the graph (nodes plus edges) using
  depth-first search" (lines 208-209). Valiant: CFL-recognition "in less than cubic time" (line 210).
- Conditions: Valiant's sub-cubic algorithm "handles CFL-reachability problems on trees and directed acyclic graphs, as
  well as on chain graphs. Unfortunately, the algorithm does not seem to generalize to CFL-reachability problems on
  arbitrary graphs" (lines 210-212).
- Cannot do: the sub-cubic method does not extend to arbitrary graphs (lines 211-212).
- Depends on: P50-1.
- Place: s.2, lines 186-212.

## P50-3. The general solver: grammar normalisation and edge addition to a fixed point (X-318, C9a)
- What it is: the grammar is normalised so each production's right side has at most two symbols; edges are added to the
  graph by three patterns (A -> epsilon adds a self-loop A; A -> B adds an A edge parallel to a B edge; A -> B C adds an
  A edge over a B-then-C path) "until no more edges can be added"; the answer is the set of edges labelled with the
  grammar's root symbol. Described as a generalisation of the CYK algorithm.
- Law: "all CFL-reachability problems can be solved in time cubic in the number of nodes in the graph" (lines 203-204,
  357). Fig. 2 patterns (lines 398-407).
- Sizes: cubic in nodes, "When an appropriate worklist algorithm is used (together with suitable indexing structures)"
  (lines 352-354).
- Conditions: the cubic bound needs the worklist algorithm and indexing structures (lines 352-354).
- Cannot do: none stated.
- Depends on: P50-1.
- Place: s.3, lines 346-355 and Fig. 2, lines 396-407.

## P50-4. Exploiting the graph's structure beats the general cubic bound (X-318, C9a)
- What it is: for the dataflow problems of s.4.1 the graph has ND nodes (N supergraph nodes, D dataflow facts); using
  "some special structural properties of the graph" the problem is solved faster than the general bound. A similar gain
  holds for interprocedural slicing.
- Law: O(ED^3) against the general-case O(N^3 D^3), E the number of edges of the supergraph (lines 359-366).
- Sizes: as in the law.
- Conditions: holds for "the CFL-reachability problems that arise from the construction described in Section 4.1"
  (lines 362-363) and for interprocedural slicing [77] (lines 365-366).
- Cannot do: none stated.
- Depends on: P50-3, P50-7.
- Place: s.3, lines 357-366.

## P50-5. CFL-reachability equals Datalog chain programs; database evaluation methods apply (X-318, C9a)
- What it is: each labelled edge is a fact e(m,n); each production p -> q0 q1 ... qk is a chain rule
  p(X,Y) :- q0(X,Z1), q1(Z1,Z2), ..., qk(Zk,Y). The problem is solved by bottom-up semi-naive evaluation; tabulation and
  the Magic-sets transformation from deductive databases then apply. The conversion runs both ways: any Datalog program
  whose rules are all chain rules over binary base facts is a CFL-reachability problem.
- Law: chain rule form (lines 372-377, 392); "algorithms for demand versions of program-analysis problems can be
  obtained from their exhaustive counterparts essentially for free by specifying the problem with Horn clauses and then
  applying the 'Magic-sets' transformation" (lines 383-385).
- Sizes: none stated.
- Conditions: base facts "must all involve binary relations" (lines 388-389); all rules must be chain rules (line 387).
- Cannot do: a rule that is not a chain rule cannot be converted directly (see P50-12, lines 1211-1213).
- Depends on: P50-1.
- Place: s.3, lines 368-411; s.7.2, lines 1729-1759.

## P50-6. Realizable paths in the supergraph: matching returns to calls filters infeasible paths (X-318, C9a)
- What it is: whether a path is a feasible execution is undecidable, but paths with mismatched calls and returns are
  surely infeasible. The supergraph G* joins one control-flow graph per procedure; each call is a call node and a
  return-site node with three edges (call-to-return-site, call-to-start, exit-to-return-site). Call site i labels its
  call-to-start edge "(i" and its exit-to-return-site edge ")i"; all other edges e. Matched paths (fully balanced) and
  realizable paths (partially balanced: every ")i" balanced by a preceding "(i", not conversely) are defined by grammars.
- Law: matched -> matched matched | (i matched )i | e | epsilon, for 1 <= i <= CallSites; realizable -> matched
  realizable | (i realizable | epsilon (lines 251-262). A realizable path from start to n "ends, in general, with some
  number of activation records on the call stack"; pending records = unmatched "(i" (lines 337-340).
- Sizes: indices 1 to CallSites, "the total number of call sites in the program" (lines 244-245).
- Conditions: "some realizable paths may also be infeasible execution paths, [but] none of the non-realizable paths are
  feasible execution paths" (lines 469-471): the language characterises a superset of the feasible paths.
- Cannot do: does not exclude all infeasible paths (lines 227-228, 469).
- Depends on: P50-1.
- Place: s.2, lines 214-343; Fig. 1, lines 271-322.

## P50-7. IFDS: dataflow as reachability on an exploded supergraph (X-318, C9a)
- What it is: an IFDS problem (interprocedural, finite, distributive, subset) has a supergraph, a finite fact set D,
  and distributive functions 2^D -> 2^D on edges. Each supergraph node n is exploded into D+1 nodes <n,d> and <n,0>
  (0 = the empty-set node, Greek lambda lost in the copy); each edge into the "representation relation" of its function.
  A path from <m,d1> to <n,d2> means: if d1 holds at m, d2 holds at n. The meet-over-all-realizable-paths solution is
  read off as realizable-path reachability from <start_main, 0>.
- Law: MOP_n = meet over q in Paths(start,n) of pf_q(top); MRP_n = meet over q in RPaths(start_main,n) of pf_q(top)
  (lines 451-463; meet symbol lost). "MRP_n characterizes the execution state at n more precisely than MOP_n" (lines
  473-475). Representation relation: a distributive f has a graph of 2D+2 nodes; edge 0->d means d in f(S) for every
  S; edge d1->d2 means d2 not in f(empty) and d2 in f(S) whenever d1 in S; every graph has edge 0->0 so composition of
  functions is pasting of graphs (lines 522-529, 569-584). Edge rules (iii)-(v) of G# (lines 590-599). "d is in MRP_n
  iff there is a realizable path in G# from node <start_main,0> to node <n,d>" (lines 606-608, proof in [76]).
- Sizes: representation relation 2D+2 nodes (line 523); main of Fig. 1 with two variables gives six-node relations
  (lines 531-533); each node exploded into D+1 nodes (lines 586-587). Example result: MRP at exit_P is {g} (lines
  671-674).
- Conditions: functions must distribute over the meet: f(a meet b) = f(a) meet f(b) (footnote 2, lines 479-481); for
  some problems such as constant propagation MOP is uncomputable (line 479). Intersection problems are handled by
  dualising to union ("must-be-X" complement of "may-not-be-X", lines 494-499). Call-to-return-site edges let the
  framework handle local variables and parameters (lines 501-506). Covers gen/kill problems and non-gen/kill ones
  (possibly-uninitialised variables, truly-live variables, copy-constant propagation) (lines 506-510).
- Cannot do: "Expressing a problem so that it falls within the IFDS framework may, in some cases, involve a loss of
  precision", e.g. aliasing; "once a problem has been cast as an IFDS problem, it is possible to find the MRP solution
  with no further loss of precision" (lines 512-515).
- Depends on: P50-6, P50-3.
- Place: s.4.1, lines 423-674; Figs. 3-4.

## P50-8. Slicing by following dependences in a program dependence graph (X-318, C9a)
- What it is: a backward slice with respect to a set S of program elements is every element that might affect,
  directly or transitively, the values used at S; a forward slice is every element that might be affected by S. The
  value at p is directly affected by the variables used at p, by assignments reaching p, and by the predicates that
  control how many times p runs; so a slice follows chains of the "directly-affects" relation. The PDG's nodes are
  statements and predicates; its edges are control and flow dependences.
- Law: "slices can be obtained in time linear in the size of the PDG by solving an ordinary reachability problem on
  the PDG"; backward slice of v = "all PDG nodes from which there is a path to v along control and/or flow edges"
  (lines 701-704).
- Sizes: linear in PDG size (line 701).
- Conditions: intraprocedural (one PDG); slices "consist of elements that are not necessarily textually contiguous"
  (lines 678-679). Uses listed: understanding, maintenance, debugging, testing, differencing, specialisation, reuse,
  merging (lines 680-684).
- Cannot do: crossing procedure boundaries needs P50-9.
- Depends on: nothing.
- Place: s.4.2, lines 676-704; Fig. 5.

## P50-9. Interprocedural slicing on the system dependence graph with the L(slice) language (X-318, C9a)
- What it is: the SDG joins one PDG per procedure; each call is a call node with actual-in and actual-out nodes, each
  entry an entry node with formal-in and formal-out nodes; globals are extra value-result parameters. Call edges,
  parameter-in and parameter-out edges connect the PDGs. Weiser's original algorithm is ordinary reachability on the
  SDG and is imprecise: it follows paths with mismatched calls and returns (Fig. 5: "sum = 0" wrongly reaches
  "printf i" by entering add from the first call site and returning to the second). Labelling parameter-in and call
  edges "(i" and parameter-out edges ")i" excludes those paths.
- Law: unbalanced-right -> unbalanced-right matched | unbalanced-right )i | epsilon; slice -> unbalanced-right
  realizable (lines 799-805). "The nodes in the backward slice with respect to t are all nodes n such that there exists
  an L(slice)-path between n and t" (lines 807-811); argument of lines 812-818.
- Sizes: none beyond P50-14.
- Conditions: needs a program "that does not have any unreachable procedures (i.e., all procedures are transitively
  callable from main)" (lines 793-795). "The issue of how to create appropriate PDGs/SDGs is mostly orthogonal to the
  issue of how to slice them" (lines 770-771); SDG is "a class of program representations", different per language;
  prior work for arrays, reference parameters, pointers, non-structured control flow (lines 762-768).
- Cannot do: undecidable in general whether an SDG path is a feasible execution (line 783).
- Depends on: P50-6, P50-8.
- Place: s.4.2, lines 706-818.

## P50-10. Shape analysis as three CFL-reachability problems on an equation dependence graph (X-318, C9a)
- What it is: dataflow equations (one per program variable per control-flow edge; Fig. 7 schemas for x := atom,
  read(x), nil, y, car(y), cdr(y), cons(y,z)) approximate the shapes of heap terms. Their dependence graph has nodes
  <p,z>, plus atom and empty, with edges labelled id, hd, tl, hd^-1, tl^-1 (cons gives hd/tl, car hd^-1, cdr tl^-1).
  Balanced hd ... hd^-1 paths are values "taken apart" by a matching car or cdr; one unmatched hd or tl gives what one
  more car or cdr would reach.
- Law: L1: id_path -> id_path id_path | hd id_path hd^-1 | tl id_path tl^-1 | id | epsilon; L2: hd_path -> id_path hd
  id_path; L3: tl_path -> id_path tl id_path (lines 1000-1007); "the grammar-theoretic analogs of McCarthy's rules:
  car(cons(x, y)) = x and cdr(cons(x, y)) = y" (lines 1013-1014). Domain Shape = 2^L((hd + tl)*(at + nil)) (line 898).
- Sizes: example answers: L1 for <n12,y> = {<n12,y>,<n8,y>,<n11,y>,empty}; L2 = {<n10,temp>,<n5,z>,<n4,z>,atom}; L3 =
  {<n10,y>,<n9,y>,<n8,y>,<n11,y>,empty} (lines 1026-1032); combined into a regular-tree grammar (lines 1035-1037).
- Conditions: languages with non-destructive heap manipulation only: cons, car, cdr but "not rplaca and rplacd"; no
  circular structures, dags and trees allowed (lines 828-834); one constructor or selector per statement (assumption
  "not essential", lines 835-837). Solutions are "in general, infinite", so reported indirectly as equations or a
  regular-tree grammar (lines 930-934).
- Cannot do: using one Shape per variable instead of a set of shapes (2^Shape) loses precision: grammar (ii) breaks the
  link between branches of different cons alternatives (lines 936-972); a single descriptor may hold hd.tl.at and
  hd.tl.hd.at "even though the two paths cannot occur together in a single term" (lines 899-901).
- Depends on: P50-1, P50-3.
- Place: s.4.3, lines 821-1037; Figs. 6-7.

## P50-11. Flow-insensitive analysis and allocation-site folding (X-318, C9a)
- What it is: a flow-insensitive analysis "ignores the actual structure of the program's control-flow graph, and
  instead assumes that any statement can be executed immediately after any other statement". Heap storage is folded:
  all locations allocated at one site become one pseudo-variable (s1: p = malloc(...) treated as s1: p = &malloc_s1).
  Points-to analysis gives a superset of the variables a pointer may point to; it is a preprocessing step that lets
  other dataflow functions be more precise.
- Law: none stated beyond the definitions.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: nothing.
- Place: s.4.4, lines 1039-1064.

## P50-12. Andersen points-to analysis recast as a chain program and then CFL-reachability (X-318, C9a)
- What it is: assignments are normalised to four forms (p = &q; p = q; p = *q; *p = q), each giving a base fact
  (assignAddr, assign, assignStar, starAssign). Shapiro-Horwitz's form of Andersen's algorithm adds points-to edges by
  rule until reapplying every statement's rule adds nothing. As Horn clauses the first three rules are chain rules; the
  fourth, pointsTo(R,S) :- starAssign(P,Q), pointsTo(P,R), pointsTo(Q,S) (4.3), is not. Melski's construction: keep a
  reversed relation (pointsTo-bar) and reversed base facts, giving eight chain rules (Fig. 9b), then read off a grammar.
- Law: rules (4.3)-(4.7) (lines 1215-1371); grammar of lines 1385-1396; "Points-to facts can now be determined by
  solving L(pointsTo)-reachability problems" on a graph whose nodes are program variables and whose edges carry the
  eight labels (lines 1399-1405).
- Sizes: example of six statements (lines 1156-1161) processed once in order reaches quiescence (lines 1163-1164);
  result: f points to both b and c (lines 1419-1467).
- Conditions: statements are generally "considered multiple times" until no rule adds an edge (lines 1080-1082); in the
  example one pass suffices only because of the processing order (lines 1163-1164). Rule (4.6), pointsTo-bar(Q,P) :-
  pointsTo(P,Q), "is unsatisfactory for our purposes because rule (4.6) is not itself a chain rule" (lines 1243-1247).
- Cannot do: footnote 3: reference [89] "does not actually give a full description of the method" (lines 1087-1088).
- Depends on: P50-5, P50-11.
- Place: s.4.4, lines 1066-1467; Figs. 8-9.

## P50-13. Demand analysis: answer one fact at one point instead of all facts everywhere (X-318, C9a)
- What it is: an exhaustive algorithm gives every point its full fact set; a demand algorithm decides whether one fact
  holds at one point. Five reasons given: narrowing to points of interest (hot spots, user queries); narrowing to facts
  of interest (only the variables used at p); reducing work in preliminary phases by propagating only relevant demands
  (MayMod = DMod plus alias phase); sidestepping incremental updating (each demand solved on the current program, so the
  answer is up to date); demand as a user-level operation. For problems cast as CFL-reachability, demand algorithms come
  "for free" as single-source, single-target, multi-source or multi-target problems.
- Law: "an algorithm for solving, for example, single-target (or multi-target) reachability problems focuses on the
  nodes that reach the specific target(s), it minimizes the amount of extraneous information computed" (lines
  1519-1521). Demand IFDS = single-source/single-target L(realizable) question; exhaustive = single-source (lines
  1523-1527).
- Sizes: none in this section beyond P50-18.
- Conditions: "experimental results showed that in situations when only a small number of demands are made, or when
  most demands are answered yes, a demand algorithm for IDFS problems ... runs faster than an exhaustive algorithm"
  [49,48] (lines 1529-1532). Answering one fact may need related facts at other points; such auxiliary information
  should be minimised (lines 1511-1514).
- Cannot do: "it is not known how to solve single-source/single-target (or single-source/multi-target)
  CFL-reachability problems any faster than single-source CFL-reachability problems" (lines 1527-1529).
- Depends on: P50-1, P50-5 (Magic sets, tabulation, lines 1729-1752).
- Place: s.1 lines 91-99; s.5 lines 1469-1532; s.7.1 lines 1720-1727.

## P50-14. Hybrid scheme: an exhaustive summary-edge stage, then linear-time demand slicing (X-318, C9a)
- What it is: partially balanced parenthesis problems split into two stages. Stage one (exhaustive) adds summary edges
  to the SDG, each standing for a matched path between an actual-in and an actual-out node of the same call site. Stage
  two (on demand) solves only regular-reachability problems on the augmented SDG: single-target L(realizable) from n
  gives S; the slice is S plus the multi-target L(unbalanced-right) solution from the actual-out nodes of S.
- Law: linear grammars unbalanced-right -> unbalanced-right summary | unbalanced-right e | unbalanced-right )i |
  epsilon; realizable -> summary realizable | e realizable | (i realizable | epsilon (lines 1552-1556).
- Sizes: P procedures, E maximum control and flow edges in any PDG, Params maximum actual-in nodes in any PDG: at most
  CallSites x Params^2 summary edges; all found in O((P x E x Params) + (CallSites x Params^3)) (lines 1543-1546); each
  slice in time linear in the augmented SDG, O((P x E) + (CallSites x Params^2)) (lines 1563-1568). Used in the Wisconsin
  Program-Slicing Tool, "essentially the full C language", "successfully applied to slice programs as large as 51,000
  lines" (lines 1569-1572).
- Conditions: applies to partially balanced parenthesis problems; "A similar technique also applies in the case of IFDS
  problems" (lines 1534-1539). Summary edges computed through the call-structure / attribute-grammar correspondence of
  [46] (lines 1851-1855).
- Cannot do: none stated.
- Depends on: P50-9, P50-13.
- Place: s.5, lines 1534-1572.

## P50-15. Approximation by dropping the language: ordinary reachability as a safe, faster answer (X-318, C9a)
- What it is: a CFL-reachability problem can be solved approximately by treating it as ordinary reachability; this
  gives "an approximate (but safe) solution, via a method that is asymptotically faster". Weiser's slicing (P50-9) is an
  instance: it reports effects through mismatched paths.
- Law: ordinary single-source reachability linear in nodes and edges; CFL-reachability cubic in nodes (lines 79-84).
- Sizes: linear vs cubic (lines 80-84).
- Conditions: the approximation over-reports (includes "unwanted components", lines 774-777).
- Cannot do: none stated.
- Depends on: P50-2, P50-3.
- Place: s.1, lines 79-90; s.4.2, lines 773-781.

## P50-16. The O(n^3) bottleneck stated declaratively (X-318, C9a)
- What it is: several program-analysis problems are solvable in O(n^3) with no known sub-cubic algorithm. The text
  rejects transitive closure as the cause (it is sub-cubic [95]); "the real source of the O(n^3) bottleneck is that a
  CFL-reachability problem needs to be solved", shown for certain set-constraint problems [66,67]. The "dynamic
  transitive-closure" account (online insertions into a relation) is called the operational characterisation; the
  CFL-reachability account the declarative one.
- Law: as quoted (lines 104-106, 112-115).
- Sizes: O(n^3) (line 100).
- Conditions: "in many cases" (line 104): a belief of the author, shown for certain set-constraint problems.
- Cannot do: no sub-cubic algorithm known for the dynamic transitive-closure version (lines 111-112).
- Depends on: P50-3, P50-20.
- Place: s.1, lines 100-115; s.7.3, lines 1796-1797.

## P50-17. Limits on parallel solution: P-completeness of interprocedural slicing and dataflow (X-318, C9a)
- What it is: via CFL-reachability it was shown that interprocedural slicing is log-space complete for P,
  interprocedural dataflow analysis is P-hard, and finite-set (gen/kill) interprocedural dataflow is log-space complete
  for P. Set-constraint problems of [66] are also PTIME-complete because the conversion runs in log-space.
- Law: "unless P = NC, there do not exist algorithms for interprocedural slicing and interprocedural dataflow analysis
  in which (i) the number of processors is bounded by a polynomial in the input size, and (ii) the running time is
  bounded by a polynomial in the log of the input size" (lines 129-131).
- Sizes: as in the law.
- Conditions: holds unless P = NC; "PTIME-complete problems are believed not to be efficiently parallelizable" (lines
  1804-1806).
- Cannot do: these problems "very likely" lack efficient parallel algorithms (lines 117-119).
- Depends on: P50-1, P50-20.
- Place: s.1, lines 116-131; s.7.3, lines 1801-1806.

## P50-18. IDE: environment transformers exploded into micro-functions; demand vs exhaustive measured (X-318, C9a)
- What it is: Interprocedural Distributive Environment problems: the fact at a point is a finite environment (finite
  symbols to a finite-height value domain) and each operation a distributive environment transformer. An explosion like
  s.4.1 gives a larger graph whose edges carry simple "micro-functions"; each micro-function on d1 -> d2 is the effect
  of d1's value on d2's value. Dynamic programming on it gives the MRP solution, exhaustively for all symbols at all
  points or on demand for one symbol at one point. Handles copy-constant propagation (x = 7, y = x) and linear-constant
  propagation (also y = -2*x + 5).
- Law: exploded representations of identity, env[x|7], env[y|env(x)], env[y|-2*env(x)+5], each with an edge 0 -> 0
  labelled lambda v.v for composition (lines 1604-1610; Fig. 10).
- Sizes: experiment on 38 C programs of 300 to 6,000 lines: linear-constant found more constants than copy-constant in
  6 of the 38; the demand algorithm, demanding values for all uses of scalar integer variables, was faster than the
  exhaustive one "by a factor ranging from 1.14 to about 6" (lines 1634-1641).
- Conditions: finite environments, distributive transformers (lines 1588-1590); the 6-of-38 result is "In contrast to
  previous results for numeric Fortran programs [37]" (lines 1638-1639).
- Cannot do: none stated.
- Depends on: P50-7, P50-13.
- Place: s.6, lines 1586-1641.

## P50-19. Going beyond chain programs for more powerful analyses (X-318, C9a)
- What it is: because CFL-reachability is the chain-program subclass of Datalog, and tabulation and transformation
  techniques apply to logic programs in general, "more powerful program-analysis algorithms can be obtained by going
  outside the class of pure chain programs" [78].
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P50-5.
- Place: s.6, lines 1574-1584.

## P50-20. Interconvertibility of CFL-reachability and set constraints (X-318, C9a)
- What it is: Melski and Reps: CFL-reachability problems and a subclass of definite set constraints are equivalent in
  both directions; [67] extends this to a class of set constraints used for higher-order languages. Results transfer:
  PTIME-completeness passes to set constraints; demand solution passes to set constraints ("this had not been previously
  investigated"); slicing and shape analysis for higher-order languages become expressible in CFL-reachability,
  including slicing a higher-order language with heap data but no destructive update.
- Law: equivalence statement, lines 1778-1782.
- Sizes: none stated.
- Conditions: the conversion "can be performed in log-space" (line 1802). CFL-reachability applications "have been
  limited to first-order languages" before [67] (lines 1815-1816).
- Cannot do: each problem "could be formulated using the (respective) opposite formalism, but it may be awkward" (lines
  1794-1795).
- Depends on: P50-1.
- Place: s.7.3, lines 1761-1822.

## P50-21. Function-at-a-time frameworks vs pointwise explosion; worst cases of earlier algorithms (X-318, C9a)
- What it is: IFDS and IDE are variants of the Sharir-Pnueli framework with three changes: (i) the domain is
  restricted (2^D finite, or environments); (ii) functions must be distributive; (iii) the call-to-return-site edge may
  carry a function, which lets recursive procedures with locals and parameters be covered. Earlier algorithms
  manipulate functions as a whole rather than pointwise.
- Law: none stated as formula.
- Sizes: "for general IFDS and IDE problems, both the iterative and call-strings algorithms can take exponential time
  in the worst case" (lines 1701-1702).
- Conditions: (i) and (ii) make IFDS/IDE less general than Sharir-Pnueli; (iii) more general (lines 1691-1694).
  Elimination algorithms' efficiency depends "on the way functions are represented" (lines 1703-1704). Holley-Rosen
  "qualified" problems use an expansion phase "but do not take advantage of distributivity to do the expansion
  pointwise" (lines 1713-1718).
- Cannot do: Sharir-Pnueli and Knoop-Steffen elimination algorithms "are not as efficient as the algorithms presented
  in [81] and [88]" because they manipulate whole functions (lines 1704-1707).
- Depends on: P50-7, P50-18.
- Place: s.7.1, lines 1678-1718.

## P50-22. Other uses of CFL-reachability: protocol security, attribute grammars, formal-language problems (X-318, C9a)
- What it is: Dolev, Even and Karp reduce validation of two-party ping-pong protocols to single-source/single-target
  CFL-reachability: edges are operations, the grammar captures cancellation (encrypt with X's function cancels decrypt
  with X's; appending a name cancels stripping and comparing it); "A protocol is shown to be insecure if and only if the
  graph contains a path whose word is in a certain language". Horwitz, Reps and Binkley: call structure corresponds to a
  context-free grammar and transitive dependences among parameter nodes to attribute dependences, used to compute
  summary edges; IO graphs and TDS graphs of attribute grammars are CFL-reachability problems. Formal-language uses:
  emptiness of a regular language intersected with a context-free one; 2DPDA/2NPDA recognition; acceptance of an
  input-free pushdown automaton.
- Law: as quoted (lines 1846-1849).
- Sizes: none stated.
- Conditions: the intruder may be a legitimate user who can intercept, alter, impersonate (lines 1835-1838).
- Cannot do: none stated.
- Depends on: P50-1.
- Place: s.7.4, lines 1824-1873. Lines 1875-2176 are acknowledgements and references (read; no mechanism).

---

## Text X-314: Bairi and others, CodePlan (arXiv 2309.12499)

Note on the plain copy: Tables 2 and 3 are scrambled by the text extraction (columns run together, some cells
missing, the validity-check marks lost). Values below are given as the plain copy shows them; where a row is assigned
by order, the entry says so and names the body sentence that agrees.

## P50-23. The repository-level coding task: seed edits, derived edits, an oracle (X-314, C5 / codeplan)
- What it is: tasks such as package migration, fixing static-analysis or test error reports, fixing a buggy coding
  pattern, refactoring, or adding type annotations start from seed specifications; these trigger further edit
  requirements that "need to be propagated across dependencies in the code repository". The goal is to generate the
  derived specifications automatically until the repository is valid with respect to an oracle (building without
  errors, passing static analysis, a type system, tests, or a verification tool).
- Law: "Given a start state of a repository R_start, a set of seed edit specifications Delta_seeds, an oracle Theta such
  that Theta(R_start) = True, and an LLM L, the goal ... is to reach a repository state R_target = ExecuteEdits(L,
  R_start, P) where P is a chain of edit specifications from Delta_seeds union Delta_derived ... so that Theta(R_target)
  = True" (lines 147-153; symbol names lost in the copy and taken from Algorithm 1, lines 251-252).
- Sizes: the evaluated tasks need "inter-dependent changes to many files (between 2-97 files)" (lines 27-28).
- Conditions: code in a repository "is inter-dependent and the entire repository may be too large to fit into the
  prompt" (lines 18-20).
- Cannot do: none stated here.
- Depends on: nothing.
- Place: s.1, lines 13-33 and 131-173.

## P50-24. The plan graph: a DAG of edit obligations, extended while it runs, closed by the oracle (X-314, C5 / codeplan)
- What it is: a directed acyclic graph with several roots; each node an obligation <B, I, status> (B a block, i.e. a
  sequence of code locations; I an edit instruction; status pending or completed); an edge records the cause, i.e. the
  dependency relation between the blocks, naming which Rel clause of the may-impact rules created the target obligation.
  Outer loop: seeds become roots; AdaptivePlanAndExecute runs; then the oracle runs and its error locations and
  diagnostics become the next seeds; it ends when the oracle returns an empty set. Inner loop per pending node: (1)
  extract the fragment, (2) gather context, (3) prompt and call the LLM, (4) merge, classify the change, update the
  dependency graph, (5) find affected blocks, mark B completed, and for each affected block B' add an edge from B to the
  pending node for B' (created if absent).
- Law: Algorithm 1 (lines 251-324); "If a node exists for B' in the plan graph and it is pending, then we add an edge
  ... Otherwise, the edge is added to a newly created node for B'" (lines 389-392). An iteration ends "Once all the
  nodes in the plan graph are marked as completed and no new nodes are added" (lines 648-652).
- Sizes: none stated.
- Conditions: the plan is extended online because "the edit actions are carried out by an LLM whose results cannot be
  predicted before-hand and the state-space is unbounded" (lines 1602-1606); online planning "is used when the effect of
  actions is not known and the state-space cannot be enumerated a priori. It requires monitoring the actions and plan
  extension" (lines 1602-1604).
- Cannot do: "it currently focuses on updating one block at a time"; multiple simultaneous block updates left to future
  work (lines 1578-1582).
- Depends on: P50-26, P50-28, P50-29.
- Place: s.2.1, lines 249-392; s.2.3.1, lines 562-570; s.2.3.2, lines 603-652; s.7, lines 1602-1611.

## P50-25. The edited fragment as a sketch of its enclosing class (X-314, C5 / codeplan)
- What it is: extracting only block B loses its relation to surrounding code; the whole file takes prompt space "and is
  often unnecessary". For a block inside a class, the full code of B is kept and only the declarations of the class and
  its other members, with other subtrees (e.g. method bodies) "folded" away in the AST. The names and types of members
  give context; the sketch lets the LLM make several simultaneous changes at the right places (add a field, take a
  constructor argument, initialise the field) and lets the output be placed back into the AST "without ambiguity, even
  when there are multiple simultaneous changes".
- Law: none stated.
- Sizes: none stated.
- Conditions: "We found the surrounding context is most helpful when a block belongs to a class" (lines 364-365).
- Cannot do: none stated.
- Depends on: AST parsing (P50-27).
- Place: s.2.1 step 1, lines 361-367; s.2.3.1 ExtractCodeFragment, lines 572-583.

## P50-26. Spatial and temporal context, and the five-part prompt (X-314, C5 / codeplan)
- What it is: spatial context is related code reached through the dependency graph (e.g. methods called from B);
  temporal context is the earlier edits that caused the need to edit B, obtained by "linearizing all paths from the root
  nodes of the plan graph to the target node", each change a before/after pair, plus the causes (edge labels): if A is
  connected to B by CalledBy, B's temporal context is A's before/after and the statement "B calls A". Prompt order: p1
  task instructions; p2 earlier code changes (temporal); p3 causes for change; p4 related code (spatial); p5 code to be
  changed next; closing instruction to edit p5 consistently with p2-p4, or output "No changes."
- Law: prompt template, lines 617-646.
- Sizes: prompt template size 81 lines for the migration tasks and 75 for temporal edits (Table 2, line 767).
- Conditions: the same contextualisation is given to the baselines, so that "the key difference between CodePlan and
  oracle-guided repair is that CodePlan uses adaptive planning" (lines 875-879). Zero-shot prompting only (line 1584).
- Cannot do: few-shot examples and chain of thought not used (lines 1584-1586).
- Depends on: P50-24, P50-27.
- Place: s.2.1 step 2, lines 369-373; s.2.3.1, lines 585-601; s.2.3.2, lines 606-646.

## P50-27. The dependency graph over code blocks: seven relation pairs, built from ASTs (X-314, C5 / codeplan)
- What it is: nodes are import statements, methods, classes, field declarations and statements (excluding those that
  operate only on variables local to the enclosing method); labelled edges carry seven relation pairs: ParentOf/ChildOf
  and Construct/ConstructedBy (syntactic), Imports/ImportedBy, BaseClassOf/DerivedClassOf, Overrides/OverriddenBy,
  Calls/CalledBy, Instantiates/InstantiatedBy, Uses/UsedBy (field use). The repository is a forest of ASTs with
  dependency edges between subtrees. A file-local analysis gives syntactic and import relations; the rest need "an
  inter-class, inter-procedural analysis that can span file boundaries", done by class hierarchy analysis.
- Law: D = (N, E), E a set of labelled edges (lines 409-411).
- Sizes: none stated.
- Conditions: C#: tree-sitter ASTs and custom logic per relation (e.g. Calls/CalledBy from invocation_expression
  nodes); LSP servers or CodeQL could be used instead (lines 667-684). Python: Jedi for references and declarations
  (lines 685-692). Another language needs "a dependency graph with the relations identified in Figure 4" (lines
  702-706). Quality depends on the language: rich in statically typed C# and Java; "more challenging" in Python without
  type hints or JavaScript (lines 1542-1546).
- Cannot do: dynamic dependencies are not handled: data-flow dependencies, dynamic dispatch through virtual functions
  and casts, algorithmic dependencies (e.g. inputs expected sorted), execution dependencies (multi-threading,
  distributed processing) (lines 1548-1553). Non-code artifacts (configuration, metadata, project settings, external
  dependencies) are not in the graph (lines 1565-1570).
- Depends on: nothing.
- Place: s.2.2.1, lines 402-428; s.3, lines 657-706; s.6, lines 1542-1570.

## P50-28. Change classification and incremental update of the dependency graph (X-314, C5 / codeplan)
- What it is: by pattern-matching code before and after the LLM edit, ClassifyChanges labels atomic changes:
  modification (method body MMB, method signature MMS, field MF, class declaration MC, constructor signature MCC,
  import MI), addition (AM, AF, AC, ACC, AI) and deletion (DM, DF, DC, DCC). One LLM edit can yield several atomic
  changes. UpdateDependencyGraph re-analyses only the change site: modifications recompute incident edges (constructors
  excepted: their syntactic relation to the class need not be recomputed); additions create nodes and edges, the added
  element's node before the statements that use it; adding an overriding method C.M redirects Calls/CalledBy edges from
  B.M to C.M when the receiver is of type C; deleting it redirects them back.
- Law: Table 1, columns 1-3 (lines 437-501); rules in lines 511-524. Relations are kept "until the affected blocks are
  modified": a renamed caller keeps its caller-callee edge until the caller itself is updated; "import numpy" changed to
  "import numpy as np" keeps ImportedBy (lines 1433-1454); a class renamed A to B is still found through the earlier
  temporal edit (lines 1463-1473).
- Sizes: none stated.
- Conditions: static snapshots lose these relations; the incremental analysis "analyzing only the code portions that
  have been modified" is said to reduce the cost against build processes (lines 1514-1525; no measurement given).
- Cannot do: none stated beyond P50-27.
- Depends on: P50-27.
- Place: s.2.2.1 ClassifyChanges and UpdateDependencyGraph, lines 429-524; Table 1; s.5.3, lines 1431-1473 and
  1514-1525.

## P50-29. Change may-impact analysis: which relation to follow, by kind of change (X-314, C5 / codeplan)
- What it is: Rel(D, B, rel) is the set of blocks connected to B by rel in D; D and D' are the graphs before and after
  the update. Method body edited: escape analysis decides whether an object accessible in M's callers was affected; if
  yes, Rel(D, M, CalledBy), otherwise no affected blocks. Signature edited: callers plus Overrides and OverriddenBy in
  both D and D' (the change may itself add or remove @Override). Field F of C modified: UsedBy of F, ConstructedBy of
  C, BaseClassOf and DerivedClassOf of C. Class modified: InstantiatedBy and sub/super-classes in D and D'. Constructor:
  similar but only D. Import modified: ImportedBy. Added classes and imports give no affected blocks.
- Law: Table 1, column 4 (lines 437-501); rules in lines 531-552.
- Sizes: none stated.
- Conditions: "We assume that there is no use of a newly added class or an import in the code" (lines 549-550). "In our
  experiments, we have found the rules in Table 1 to be adequate"; the rules can be configured (lines 550-552).
  Addition and deletion rules "are designed along the same lines" and are not explained step by step (lines 547-549).
  The decision whether a may-impacted call site really needs an edit is left to the LLM: "we do not know a-priory
  whether the call-sites need editing. Thus CodePlan leaves this decision upto the LLM" (lines 1223-1224).
- Cannot do: "It trusts the LLM's response for change-may-impact analysis. In cases where the LLM response is incorrect
  or spurious, it may lead to erroneous updates"; multiple iterations helped "there may be instances where this
  approach may not suffice" (lines 1572-1576).
- Depends on: P50-27, P50-28.
- Place: s.2.2.2, lines 526-552.

## P50-30. Why the oracle alone does not find derived edits (X-314, C5 / codeplan)
- What it is: oracle-guided repair applies the seed, runs the oracle (build or Pyright), parses error locations, and
  gives each error with its fragment to the LLM. It fails in two ways named by the text. (a) Behavioural changes that do
  not break the build go unflagged: changing a return value from True to False; a new parameter with a default value
  (T-2), so no call site errors; a function body that now expects a new dictionary key "api_endpoint" (T-3); a new field
  whose constructor initialisation is missing (Ext-1). (b) The build is "agnostic to cause-effect": when an overriding
  method's signature changes per the seed, the build blames the overriding method, and fixing that error "would end up
  reverting the seed change"; also the build "may obscure subsequent errors, only displaying selected errors at a given
  time".
- Law: "Oracles such as Pyright, or Build aim to detect errors and hence will only flag code that violates certain
  rules. This is not aligned with the task of propagating changes across a repo" (lines 1225-1229).
- Sizes: see P50-32.
- Conditions: the baselines get the same spatial and temporal context (lines 875-879, 1020-1022).
- Cannot do: none stated.
- Depends on: P50-23.
- Place: s.1, lines 191-203; s.4.2, lines 845-884; s.5.1, lines 1121-1137, 1150-1166, 1179-1229; s.5.3, lines
  1475-1512.

## P50-31. Evaluation measures: block metrics and diff-restricted similarity (X-314, C5 / codeplan)
- What it is: matched blocks (edited in target and predicted), missed blocks (edited in target, not in predicted),
  spurious blocks (edited in predicted, not in target); Levenshtein distance per file between predicted and target;
  Diff BLEU = BLEU(DIFF(source, target), DIFF(source, predicted)), which compares only the changed hunks because plain
  BLEU is "overly high" when edits touch a small part of a file; 1.0 when modifications match exactly. Validity check:
  passes the oracle and makes the correct edit per the ground truth.
- Law: Diff BLEU definition, lines 935-942.
- Sizes: none stated.
- Conditions: source and target repositories are manually preprocessed for uniform style (e.g. "this" qualifier),
  because LLM prompting "tends to establish a uniform style throughout the codebase" (lines 795-805). Seeds identified by
  manual inspection (lines 787-788).
- Cannot do: "since the LLM does not necessarily make the exact edit present in the ground truth, both DiffBLEU and L.D.
  may not have perfect 1.0 and 0 values" (lines 1175-1177).
- Depends on: nothing.
- Place: s.4.3, lines 898-946; s.4.1, lines 785-805.

## P50-32. Measured results: CodePlan against oracle-guided repair (X-314, C5 / codeplan)
- What it is: results on six repositories with gpt-4-32k: two proprietary C# logging migrations (Int-1, Int-2), one
  public C# NUnit-to-XUnit migration (Ext-1), three public Python temporal-edit tasks (T-1, T-2, T-3).
- Law: none.
- Sizes: Table 2 as the plain copy gives it (columns Int-1, Int-2, Ext-1, T-1, T-2, T-3; lines 751-767): files 91 168 55
  21 137 4; lines of code 8853 16476 8868 3883 20413 1874; files changed "47 97 21 2 23" (five values); seed changes
  "41 63 42 2 11" (five values); derived changes "110 375 16 0 8 3 10" (seven values); size of diff 1744 4902 1024 104 15
  39; seed edits "242 242 379 76 41"; prompt template 81 81 81 75 75 75. Rows with five or seven values cannot be
  aligned to columns from the copy. Migration repositories filtered for at least 50 files (line 738); temporal-edit
  repositories with at least 10,000 stars, commits after 1 November 2021 (lines 780-783).
  Table 3 (lines 1047-1106), block metrics and Diff BLEU as matched/missed/spurious, Diff BLEU:
  Int-1: CodePlan Iter 1 151/0/0, 0.99; Iter 2 151/0/0, 1.00; Build-Repair 82/69/13, 0.81.
  Int-2: CodePlan Iter 1 438/0/0, 0.99; Iter 2 438/0/0, 1.00; Build-Repair 337/101/25, 0.66 (the body says "437 for
  Int-2", line 1113; the table says 337).
  Ext-1: CodePlan 58/0/0, 1.00; Build-Repair 52/6/1, 0.94.
  T-1: CodePlan 8/2/0, 0.90; Pyright-Repair 5/5/0, 0.76; Pyright-Strict-Repair 8/2/0, 0.90; Coeditor-CodePlan 8/2/0,
  0.90; Coeditor-Pyright-Repair 5/5/0, 0.66; Coeditor-Pyright-Strict-Repair 5/5/0, 0.65.
  T-2: CodePlan 4/0/0, 0.86; Pyright-Repair 1/3/0, 0.00; Strict 1/3/0, 0.00; Coeditor-CodePlan 3/1/0, 0.82; the two
  Coeditor repair forms 1/3/0, 0.00.
  T-3: CodePlan 11/0/0, 0.92; Pyright-Repair 1/10/0, 0.00; Strict 1/10/0, 0.00; Coeditor-CodePlan 10/1/0, 0.78; the two
  Coeditor repair forms 1/10/0, 0.00.
  Levenshtein distance (build errors in brackets), assigned by row order, lines 1052-1079: Int-1 60 (4), 0 (0), 6465
  (46); Int-2 90 (6), 0 (0), 7496 (68); Ext-1 0 (0), 530 (8); T-1 1044, 1090, 1045, 1160, 1205, 1139; T-2 248, 344,
  344, 254, 344, 344; T-3 358, 798, 798, 717, 798, 798. The order agrees with the body: 4 build errors after Iter 1 on
  Int-1 (lines 1139-1141), eight build errors for Build-Repair on Ext-1 (line 1154), higher L.D. for Coeditor-CodePlan on
  T-2 and T-3 (lines 1234-1235). Abstract: "5/6 repositories to pass the validity checks" against none for the
  baselines (lines 30-32).
- Conditions: a second iteration was needed "due to the inherent variability in Large Language Model (LLM) responses";
  block metrics did not change between iterations, only the edits (lines 1009-1015, 1139-1148). Seed edits for C# made
  by the LLM from a prompt; for temporal edits applied as stored patches (lines 1001-1004). Pyright strict mode matched
  CodePlan only on T-1 (lines 1171-1173). With Coeditor as edit model, same analysis and planning, one edit site missed
  in T-2 and in T-3; attributed to "the difference in context-understanding abilities", e.g. instantiating an argument
  instead of adding a parameter to the caller (lines 1231-1242).
- Cannot do: "our evaluation is restricted to a few repositories. More experimentation will be required" (lines
  1557-1563). Two repositories are proprietary and their data not released (lines 238-239).
- Depends on: P50-24 to P50-31.
- Place: s.4.1 Table 2, lines 714-843; s.5.1 Table 3, lines 960-1248.

## P50-33. Ablation: removing temporal and spatial context (X-314, C5 / codeplan)
- What it is: on Int-1, tracking of temporal changes was stopped and no temporal or spatial context was given. Without
  temporal context the LLM does not see why a block must change: missed blocks rise (base-class virtual method not
  updated after the derived method's signature changed, Fig. 8; callers of CreateService() not given the new "Context"
  parameter, Fig. 9). Without spatial context the LLM "may incorrectly perceive missing code elements and attempt to
  create them": spurious blocks rise (it created GetUserSubscription() and a class-level CurrentUser, Fig. 10).
- Law: none stated.
- Sizes: Table 4 (lines 1310-1327), matched/missed/spurious, Diff BLEU, Levenshtein (build errors): with contexts
  (Iter 1 + Iter 2) 151/0/0, 1.00, 0 (0); without contexts Iter 1 112/39/4, 0.73, 3674 (34); Iter 2 121/30/52, 0.53,
  4522 (68); Iter 3 121/30/54, 0.51, 4524 (69).
- Conditions: one repository (Int-1) only. The text refers to "Table 2" for these results (line 1287); the numbers are
  in Table 4. Temporal and spatial context were removed together, not one at a time (lines 1274-1276).
- Cannot do: none stated.
- Depends on: P50-26.
- Place: s.5.2, lines 1254-1368.

---

## Text X-315: Xia and others, Agentless (arXiv 2407.01489v2)

Note on the plain copy: Tables 1, 2 and 5 are scrambled by extraction (rows and columns interleaved). Comparative
leaderboard rows of other tools (Tables 1, 5, 6) are not transcribed, under CLAUDE.md rule 9 ("no leaderboard
tables"); only what the text says about the mechanisms, and Agentless's own sizes, are kept.

## P50-34. A fixed three-phase pipeline in place of an agent that chooses its own actions (X-315, C6 / agentless)
- What it is: each issue goes through localisation, repair and patch validation in a fixed order; the LLM performs
  each step but is not allowed "to autonomously decide future actions or operate with any complex tools". The text
  names three limits of agents it sets out to avoid: (1) complex tool usage/design: an abstraction layer of API calls
  between agent and environment needs careful input/output formats and "can easily lead to incorrect or imprecise tool
  design/usage", and since each action depends on previous turns, errors waste LLM queries; (2) lack of control in
  decision planning: with a large action space the agent "can be extremely easy ... to become confused and perform
  sub-optimal explorations", and long runs are hard to understand and debug; (3) limited self-reflection: agents "tend to
  take all information/feedback and do not know how to filter out or correct irrelevant, incorrect, or misleading
  information", so "an incorrect step can be easily amplified".
- Law: ten numbered steps of Fig. 1 (lines 323-347): repository tree (1), LLM ranks top-N files (2), embedding
  retrieval (3), skeletons to classes and functions (4), full code to edit locations (5), sample patches (6), sample
  reproduction tests (7), select test by execution on the original code (8), rank with regression and reproduction tests
  (9), submit top patch (10).
- Sizes: "an agent can take upwards of 30 or 40 turns" (lines 94-95).
- Conditions: "none of the techniques used by AGENTLESS in isolation are revolutionary" (lines 579-582).
- Cannot do: on problems whose issue text gives no clue to the location, "the closed-source agent tools perform better
  compared to AGENTLESS", which the text attributes to agents' ability "to use complex code search tools" (lines
  1270-1279).
- Depends on: P50-35 to P50-40.
- Place: abstract lines 10-39; s.1 lines 74-128; s.3 lines 321-347 and 579-589; s.8 lines 1339-1349.

## P50-35. File-level localisation: a repository tree to an LLM, joined with filtered embedding retrieval (X-315, C6 / agentless)
- What it is: (a) the "repository structure format", a tree like the Linux tree command (same-level files aligned,
  subdirectories indented), with the issue text, goes to the LLM, which lists the top N suspicious files. (b) Because the
  tree holds no code, embedding retrieval adds files: the LLM first names irrelevant folders from the same tree; files in
  them are dropped; the rest are cut into chunks, embedded, and ranked by cosine similarity to the embedded issue text.
  (c) The two lists are combined "by selecting top N most common files localized by both".
- Law: cosine similarity between query embedding and chunk embedding (lines 381-384).
- Sizes: top three suspicious files; chunk size 512, chunk overlap 0; text-embedding-3-small through LlamaIndex; greedy
  decoding (lines 604-608). Table 2 file level, as the copy gives it (lines 813-823): Prompting-based 78.67%;
  Embedding-based w/o irrelevant filtering 67.67%; Embedding-based w/ irrelevant filtering 70.33%; Combined 81.67%;
  lines of code 3,221, 3,388, 3,622, 3,424 and costs $0.02, $0.05, $0.04, $0.06 in copy order. The body says "using the
  prompting-based or the embedding-based retrieval method alone can locate the ground truth file in 78.7% and 67.7% of
  cases respectively ... combining them to obtain 81.7%" (lines 872-874), and that without folder filtering "both the
  performance and cost become worse" (lines 867-869); the copy does not let the 67.67% and 70.33% rows be told apart
  with certainty against that sentence.
- Conditions: "Contains GT" = share of problems whose ground-truth edit locations remain in the set (lines 857-860).
  The two methods "complement each other in identifying different sets of relevant files" (lines 874-876).
- Cannot do: the tree "does not contain detailed source code information" (lines 331-332).
- Depends on: nothing.
- Place: s.3.1.1, lines 349-386; s.4, lines 602-608; s.5.2.1, lines 855-876; Table 2.

## P50-36. Element-level localisation through file skeletons (X-315, C6 / agentless)
- What it is: for each suspicious file a "skeleton format": headers of classes and functions; for classes, fields and
  method signatures; class-level and module-level comments kept. The skeletons of all suspicious files go to the LLM in
  one prompt; it returns the classes and functions to examine.
- Law: none stated.
- Sizes: all localised files make "a large context window (>3000)"; element localisation reduces it "(<800)" (lines
  878-885). Table 2 related-element step (lines 825-828): complete file 53.67%, 778 lines of code; skeleton 58.33%, 698;
  costs $0.15 and $0.02 in copy order. The body: with complete files "not only is the cost much higher but also the
  number of localized groundtruth issues is reduced" (lines 895-897).
- Conditions: the text's explanation: "LLMs cannot handle long context very well, so providing the entire file contents
  can confuse the model" (lines 897-899). Files "contain[ing] thousands of lines" make full input "impractical/costly"
  (lines 423-427).
- Cannot do: none stated.
- Depends on: P50-35.
- Place: s.3.1.2, lines 389-435; Fig. 2; s.5.2.1, lines 878-903.

## P50-37. Edit-location localisation, and sampled location sets kept apart (X-315, C6 / agentless)
- What it is: the full code of the localised elements (possibly from several files) goes to the LLM, which names the
  final edit locations by line numbers, functions or classes. Four ways were compared: greedy (one set); direct from
  file level (skipping the element step); multi-samples merged into one set; multi-samples kept as separate sets
  (default), each repaired separately.
- Law: none stated.
- Sizes: four samples of edit locations per issue, giving four sets (lines 608-610). Table 2 edit-location step (lines
  830-838), as the copy gives it: Greedy 50.67%, 189 lines, $0.06; Direct from file-level 47.00%, 208, $0.18;
  Multi-samples merged 56.33%, 342, $0.07; Multi-samples 49.67% 165, 49.33% 180, 49.33% 213, 48.33% 168, $0.07 (four
  sample rows; pairing of lines to rows uncertain in the copy).
- Conditions: going direct from file level is worse in cost and performance: "the model can become confused when
  providing a large context" (lines 912-915). Merging finds more ground truth "but at the expense of having to add more
  context as the input during the repair phase"; separate sets each "provide similar localization performance while also
  limiting the input context" (lines 915-920).
- Cannot do: none stated.
- Depends on: P50-36.
- Place: s.3.1.3, lines 437-452; s.5.2.1, lines 905-921.

## P50-38. Repair: a padded context window, a search/replace diff, many sampled patches (X-315, C6 / agentless)
- What it is: around each edit location a window [start - x, end + x] is cut (e.g. a class on lines 40-78 gives
  [40 - x, 78 + x]); several windows are joined with "..." between them. The LLM writes a Search/Replace edit (the
  original snippet and its replacement), applied by matching the search text, rather than the whole code. The text:
  this "avoids generating the complete code and instead focuses on producing small edits, which are not only more
  cost-efficient, but also more reliable and accurate (less chances for hallucination)". Several patches per issue:
  greedy first, then samples at higher temperature.
- Law: window rule, lines 464-469.
- Sizes: x = 10 lines ("a context window of +-10 lines", line 611); per location set 10 patches (1 greedy, 9 sampled),
  so 40 patches per bug; sampling temperature 0.8 (lines 602-613). Table 3 (lines 880-891): greedy location set (40
  samples) 88 (29.33%), $0.22; multi-samples merged (40 samples) 85 (28.33%), $0.24; multi-samples (4 x 10) 96
  (32.00%), $0.29. Fig. 6: with one greedy sample per location set "80" fixes; performance "plateaus at around 40
  samples"; counting every sample instead of the one selected, 126 issues (42.0%) could be solved (lines 939-975).
- Conditions: the plateau is put down to majority voting after filtering: "later samples may be ignored since it is
  difficult for them to offset the majoritively voted patch" (lines 959-967). Separate location sets help because "each
  different location sets may localize different ground truth locations and provide different context" (lines
  931-934).
- Cannot do: the gap between 96 and 126 is left to "even better patch re-ranking and selection techniques" (lines
  971-975).
- Depends on: P50-37, P50-40.
- Place: s.3.2, lines 459-484; Fig. 3; s.4, lines 609-613; s.5.2.2, lines 923-975.

## P50-39. Reproduction tests generated, executed on the unfixed code, and chosen by agreement (X-315, C6 / agentless)
- What it is: the repository holds only regression tests, never a bug-triggering test, because the issue has just been
  raised. The LLM, given the issue and an example test, writes a whole test file that prints "Issue reproduced" if the
  bug is present, "Issue resolved" if fixed, "Other issues" otherwise. Many are sampled; each is run on the original
  repository and kept only if it prints "Issue reproduced"; tests are normalised (comments, spaces, test names) and the
  most frequent is chosen.
- Law: selection rule, lines 542-550.
- Sizes: 40 test samples (1 greedy, 39 sampled) (lines 615-616). Of 300 problems, 213 reproduction tests printed the
  reproduction message on the original code; with the ground-truth patch applied, "only 94 tests correctly output the
  Issues resolved message" (lines 787-794). Fig. 7: one test per issue gives 100 selected tests over 300 issues and 90
  fixes; 40 per issue gives 96 fixes; plausible tests do "not increase drastically (apart from going from 1 to 5
  samples)" (lines 1033-1048).
- Conditions: the drop from 213 to 94 is "partially explained" by issue texts that "may not contain enough information
  to generate complete test cases" (lines 795-797). Contrast drawn with agents that "rely on an LLM agent to decide
  whether the test is correct"; here the decision is by execution (lines 316-319). The ground-truth patch is used only
  to measure test quality (footnote 2, lines 863-864).
- Cannot do: a generated test "can potentially be incorrect/imprecise" (lines 565-566).
- Depends on: nothing.
- Place: s.2.3, lines 313-319; s.3.3.1, lines 488-550; s.5.1.3, lines 781-804; s.5.2.3, lines 1009-1048.

## P50-40. Patch selection: regression filter, reproduction filter, fallback, AST-normalised majority vote (X-315, C6 / agentless)
- What it is: all existing tests are run on the original code to get the passing set; the LLM is asked which of these
  should not be run because the fix may legitimately change them; the rest are the regression tests. Patches with the
  lowest number of regression failures are kept; of those, only patches for which the reproduction test prints "Issue
  resolved"; if none does, regression results alone decide. Then majority voting: each patch is normalised by parsing
  old and new code into ASTs, unparsing to a canonical form without docstrings, and diffing; the most frequent
  normalised patch is submitted. A patch that passes the reproduction test but fails regression is removed, which
  "reduces the likelihood of an incorrect reproduction test selecting a correct patch" (sic, lines 797-801).
- Law: order of filters, lines 554-577.
- Sizes: Table 4 (lines 985-989): majority voting alone 77 (25.67%), $0.00; + regression tests 81 (27.00%), $0.01; +
  reproduction tests 96 (32.00%), $0.25. Footnote 1: using SWE-bench's own PASS_TO_PASS list instead, "the performance
  on SWE-bench Lite will be 98" (line 629). Python ast library for normalisation (line 614).
- Conditions: the PASS_TO_PASS list was not used "as requested by the SWE-bench maintainers"; the evaluation setup was
  modified to run arbitrary tests (lines 618-621).
- Cannot do: none stated.
- Depends on: P50-38, P50-39.
- Place: s.3.3.2, lines 552-577; s.4, lines 614-621; s.5.2.3, lines 977-1007.

## P50-41. Measuring location: a patch is right in place if it edits a superset of the true locations (X-315, C6 / agentless)
- What it is: "% Correct Location": the share of problems where the patch "edits a superset of all locations in the
  ground truth patch", at file, function and line granularity; also % resolved, average cost, average tokens.
- Law: superset rule, lines 640-644.
- Sizes: Agentless with GPT-4o, line/function/file correct location 35.3% / 52.0% / 69.7% (last row of Table 1,
  line 698, assigned as the Agentless row by its position; the rest of Table 1 is scrambled).
- Conditions: "it is possible to fix a bug in a different location than the ground truth"; comparing with it "can still
  serve as an approximate measure" (lines 768-770). "the percentage of patches with correct locations correlates heavily
  with the solve rate"; the text's counterexample: one commercial tool with file-level location at 90.0% and a solve
  rate of 23.67%, which it cannot explain without that tool's trajectories (lines 771-777).
- Cannot do: none stated.
- Depends on: nothing.
- Place: s.4 Metrics, lines 637-645; s.5.1.2, lines 763-779.

## P50-42. Benchmark problems classified: missing information, leaked answers, misleading suggestions (X-315, C6 / agentless)
- What it is: each problem of SWE-bench Lite was classified by hand from its issue text and true patch on three axes:
  description quality, solution in description, location information. Problems with the exact patch in the issue, a
  misleading solution, or too little information were removed to form SWE-bench Lite-S.
- Law: none.
- Sizes: not enough information 10.0%; exact ground-truth patch in the issue 4.3%; exact steps in natural language 9.7%;
  misleading solution 5.0% (lines 136-138, 1096, 1118-1123). Exact lines given in "very few cases (<10%)"; "around half
  of the issues already provide the location of the file" (lines 1132-1135). Lite-S has 249 problems (line 1154).
  Agentless resolves 96 of 300 (32.00%) on Lite (lines 703-704) and 84 (33.73%) on Lite-S (line 1221); 194 of 500
  (38.80%) on SWE-bench Verified (lines 1310-1311); average cost $0.70 (line 712).
- Conditions: insufficient information includes a required function name or error string not given, and issues with
  several readings of which only one passes the true test (lines 1097-1105). By category on Lite-S: all selected tools
  did better on issues giving solution steps; highest solve rates when location is in natural language, then stack
  traces; hardest with no location clue (lines 1264-1271). With reproducible examples in the issue, "the solve rate of
  all prior approaches drop", while Agentless, which writes its reproduction test from the issue text, stays high (lines
  1169-1177).
- Cannot do: threats named: possible leakage of true patches into GPT-4o training, not checkable since the model is
  closed (lines 1317-1325); results "might not generalize to other datasets" (lines 1327-1336).
- Depends on: nothing.
- Place: s.6.1, lines 1083-1145; Fig. 8; s.6.2, lines 1147-1279; s.6.3, lines 1281-1313; s.7, lines 1315-1336.
