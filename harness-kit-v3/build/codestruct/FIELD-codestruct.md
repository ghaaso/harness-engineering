# Field account: the structure of code (kit v3 build, fresh reader)

Rec (Claude, reading): not the owner's decision. `harness-kit-v3/ARCHITECTURE.md` is unchanged.

This file was written on 9 December 2026 by a reading subagent of the kit v3 build session. The build was on branch `work/kit-v3-build`, at Bilal's commit `d4da5c21`. Section 15 of the design asks for this account. It says: "A reader with a fresh window should read that field whole and judge those two decisions again before anything is built on them." The judgment itself is in `D113-D114-JUDGMENT.md`, which sits beside this file.

This account describes the field in its own terms. Each entry gives the same five things, in the form that `research-tree/build/units/kit-redo/FIELD-KIT-codestruct.md` set:
1. what the mechanism does, step by step, and the law it follows;
2. its sizes as the text gives them, with their conditions;
3. what it depends on;
4. what it cannot do, with the case;
5. the exact place in the text.

The five questions of TRANSFER.md §9 are answered after the entries. Nothing in this file is judged for the kit; the judgment file does that.

## How each statement is known

- **[opened]**: I read the downloaded text at the file and lines named, in this session.
- **[account]**: taken from `research-tree/build/units/kit-speed/arch/LANE-C.md` or from `arch/audit/AUDIT-C.md`. I did not open the source behind it.
- **[mine]**: my own inference or arithmetic. No text says it.

A mark covers the statement or group of statements it follows.

## The texts

All paths are under `/Users/eash/kit3-work/sources/codestruct/`. URLs, bytes and hashes are in `MANIFEST.md` there. The line numbers in this file belong to these text files. They are not the PC copies' line numbers that the design cites; the judgment file maps the design's citations onto these files.

| Short name | File | What it is | How it was read |
|---|---|---|---|
| TIP | `C8-tip-slicing-survey/tip94.txt` (2,995 lines) | F. Tip, "A Survey of Program Slicing Techniques", CWI report CS-R9438, 1994 | whole |
| RP | `C9-reps-paper-umich/program-analysis-graph.txt` (1,161 lines) | T. Reps, "Program Analysis via Graph Reachability", invited paper, ILPS 1997 | whole |
| TR | `C9-reps-tr1386-iisc/reps-cfl-reachability-tr1386.txt` (2,003 lines) | the same title, the longer Wisconsin report TR-1386, 1998 | whole; the parts that repeat RP were checked against RP, not re-studied |
| DEP | `C10-cmu15411-dep/20-dep.txt` (896 lines) | CMU 15-411/611, "Data Dependence in Arrays", Goldstein, 9 April 2026 | whole as text; the picture slides 40-46 were not seen |
| IMP | `T8-impact-lecture-emu/lecture4.txt` (524 lines) | EMU CMSE520 Spring 2026, "Lecture 4. Impact Analysis", after Tripathy and Naik pp. 223-247 | whole |
| LSC | `T7-swegoogle-ch22/ch22.txt` (170 lines) | *Software Engineering at Google*, ch. 22 "Large-Scale Changes" (CC BY-NC-ND 4.0) | whole |
| SKY | `T4-bazel-skyframe/skyframe.txt` (143 lines) | Bazel reference page "Skyframe" | whole (lines 1-86 are site navigation) |
| ROSE | `O6-zimmermann-tse2005/e0429.txt` (1,026 lines) | Zimmermann, Weißgerber, Diehl, Zeller, "Mining Version Histories to Guide Software Changes", IEEE TSE 31(6), 2005 | in part: abstract, sections 1-3, the rule examples, the results summaries of 7.3-7.8 |

The text is laid out in two columns for ROSE, so a cited range can mix the two columns. The quoted words are at the lines named.

---

## A. Program slicing

### CS-A1. The static backward slice by dataflow equations (Weiser)

1. **What it does.** A slicing criterion is a statement together with a set of variables. The slice is "the parts of a program that (potentially) affect the values computed at" that point (TIP 21-22, 58-63). Weiser's algorithm works backwards over the control-flow graph:
   - it carries the set of "relevant" variables from the criterion;
   - it includes each statement that defines a relevant variable;
   - for each included statement, it adds the branch statements that decide whether that statement runs, as new criteria;
   - it repeats until nothing changes (TIP 321-388).

   The law: a statement belongs to the slice if a value flows from it to the criterion through definitions and uses, with no redefinition in between, or if it decides whether such a statement runs [opened].
2. **Sizes.** The time is O(v·n·e), where v is the number of variables, n the number of graph nodes and e the number of edges (TIP 1359-1362). The survey reports no slice size measured on a real program anywhere [opened; the survey was read whole].
3. **Depends on.** A control-flow graph, and the sets of variables defined and referenced at each node (TIP 276-279) [opened].
4. **Cannot.** It cannot find the smallest slice: "statement-minimal slices are not necessarily unique, and ... the problem of determining statement-minimal slices is undecidable" (TIP 317-320). In one case the survey shows (its Fig. 22), traditional slicing returns the entire program, where constant propagation would show that one branch never runs (TIP 2318-2326) [opened].
5. **Place.** TIP 21-22, 58-63, 276-279, 317-388, 1359-1362, 2318-2326.

### CS-A2. The slice as reachability in a program dependence graph

1. **What it does.** A program dependence graph (PDG) has one vertex per statement or predicate. It has two kinds of edge:
   - **flow dependence**: a definition of x at i reaches a use of x at j with no redefinition between;
   - **control dependence**: defined through post-dominance; in structured code, the statements in a branch depend on the branch's predicate (TIP 283-296).

   A backward slice with respect to v is all vertices from which v can be reached (TIP 563-572; RP 577-581). "For the purposes of slicing, only flow dependence is relevant"; anti and output dependence are not needed (TIP 278-282) [opened].
2. **Sizes.** With arbitrary control flow, control dependence is computed in O(e·n) time, and the whole PDG in O(e·n) (TIP 1366-1373). Once the PDG exists, "slices can be extracted in linear time, O(V + E)", where V and E are the vertices and edges in the slice. This "is especially useful if several slices of the same program are required" (TIP 1373-1376). In the worst case the slice is the entire program. Flow edges can grow quadratically: "E = O(V²)" (TIP 1377-1380) [opened].
3. **Depends on.** Dependence edges that are complete for every language feature in use (see CS-A5 and CS-A6).
4. **Cannot.** It cannot return a slice smaller than its edges allow. Its worst case is the whole program [opened].
5. **Place.** TIP 89-98, 276-296, 563-572, 1366-1382; RP 577-581.

### CS-A3. The forward slice: what might be affected

1. **What it does.** "Informally, a forward slice consists of all statements and control predicates dependent on the slicing criterion." It is computed "in a similar way" to the backward slice, by "tracing dependences in the forward direction" (TIP 125-131). In RP's words it is "the set of all program elements that might be affected by the computations performed at members of S" (RP 521-524). Its use before an edit: "Before making a change to s, one could examine the forward slice w.r.t. s, indicating the program parts affected by s" (TIP 2383-2386) [opened].
2. **Sizes.** The cost is the same as for a backward slice. No text gives a forward-slice size on real code [opened].
3. **Depends on.** The same graph as CS-A2.
4. **Cannot.** It reports what *might* be affected, not what is. Whether a path in the graph is a possible execution "is, in general, undecidable" (RP 158-160) [opened].
5. **Place.** TIP 119-131, 2383-2386; RP 517-526.

### CS-A4. Slicing across procedures: the calling-context problem, the system dependence graph and summary edges

1. **What it does.**
   - **Weiser's version.** When a slice reaches a call or a procedure's entry, it creates new criteria in the callers (Up) and the callees (Down), and takes the closure (Up ∪ Down)* (TIP 626-631).
   - **The flaw.** "when the computation 'descends' into a procedure Q that is called from a procedure P, it will 'ascend' to all procedures that call Q, not only P". Those paths are infeasible. In the survey's Fig. 8, "the slice consists of the entire program" (TIP 685-699).
   - **The fix (Horwitz, Reps and Binkley).** Build a system dependence graph (SDG): the procedures' PDGs joined by call, parameter-in and parameter-out edges. Add **summary edges**, from an actual-in to an actual-out of a call, wherever the callee carries a dependence between them. Then slice in two passes (TIP 792-815, 879-883).
   - **Faster summary edges (Reps, Horwitz, Sagiv and Rosay).** A worklist finds "same-level realizable paths", which "obey the call-return structure of procedure calls". The same work has a demand version, which "incrementally determines the summary edges" (TIP 920-933).
   - **In graph terms.** Only paths whose calls and returns match, called *realizable* paths, are followed (RP 163-205, 600-639) [opened].
2. **Sizes.**
   - Horwitz-Reps-Binkley summary edges: O(TotalSites·E_PDG·Params + TotalSites·Sites²·Params⁴).
   - Reps-Horwitz-Sagiv-Rosay: O(P·E_PDG·Params + TotalSites·Params³).
   - Extracting one slice: O(V+E), with the whole SDG as the worst case (TIP 1426-1449).
   - RP gives the same in its own terms. There are at most CallSites·Params² summary edges, found in O(P·E·Params + CallSites·Params³) time; each slice after that takes O(P·E + CallSites·Params²) (RP 958-978).
   - Hwang, Du and Chou's method can take time exponential in the size of the program (TIP 740-748, 1422-1423).
   - The only program size in the slicing texts: the Wisconsin Program-Slicing Tool "supports essentially the full C language" and "has been successfully applied to slice programs as large as 51,000 lines" (RP 979-981). The texts give no slice sizes for those programs [opened].
3. **Depends on.**
   - The source of every procedure.
   - Aliasing settled first, either by transforming the program or by a generalised flow dependence (TIP 884-891).
   - The assumption that no procedure is unreachable (TR 745-747).
   - "The issue of how to create appropriate PDGs/SDGs is mostly orthogonal to the issue of how to slice them". Arrays, reference parameters, pointers and non-structured control flow each need their own construction work (TR 718-726) [opened].
4. **Cannot.**
   - "Worst-case assumptions have to be made when a program calls external procedures, and the source-code is unavailable" (TIP 630-631, 671).
   - Partial SDGs, for "programs under development, or programs containing library calls", are only "outlined" (TIP 916-919).
   - The work cannot be spread efficiently over processors: "Interprocedural slicing is log-space complete for P", so unless P = NC no algorithm has polynomially many processors and polylogarithmic time (RP 79-91; TR 102-117) [opened].
5. **Place.** TIP 604-748, 792-933, 1400-1449; RP 79-91, 163-205, 582-639, 951-981; TR 102-117, 718-747.

### CS-A5. Slicing with unstructured control flow

1. **What it does.** Conventional PDG slicing "produce[s] incorrect results in the presence of unstructured control flow". Because "no statement is either data or control dependent on a goto", a goto enters the slice only when it is the criterion itself. In the survey's Fig. 12 the resulting 'slice' does not terminate (TIP 965-977). The repairs (Ball and Horwitz; Choi and Ferrante; Agrawal) add the jumps back. Agrawal's rule adds every jump that is control dependent on a predicate already in the slice (TIP 978-1130) [opened].
2. **Sizes.** The survey lists the costs of these repairs among its cost tables (from TIP 1450). It gives no slice sizes [opened].
3. **Depends on.** Knowing every jump; an augmented flow graph [opened].
4. **Cannot.** Weiser's splicing of slices run in parallel "becomes unsolvable in the presence of irreducible control flow" (TIP 2606-2609) [opened].
5. **Place.** TIP 949-1130, 2599-2609.

### CS-A6. Slicing with arrays, records, pointers and aliases

1. **What it does.**
   - **Lyle's rule for arrays.** "any update to an element of an array is regarded as an update and a reference of the entire array" (TIP 1132-1134).
   - **Possible aliases.** A potential alias gives a *potential* data dependence (TIP 1137-1155).
   - **Composite data.** A definition and a use can stand in three relations: a **complete intersection** (the definition covers the use), a **maybe intersection** ("It cannot be determined statically whether or not the memory locations ... coincide") or a **partial intersection**. The extended reaching-definition search "makes worst-case assumptions in the case of Maybe Intersections" (TIP 1182-1203).
   - **Points-to analysis.** In CFL form it is flow-insensitive and gives a superset of the true points-to facts (TR 991-1012) [opened].
2. **Sizes.** None. The survey notes that "more accurate static slices can be determined in the presence of non-scalar variables if more advanced (but computationally expensive) data dependence analysis were performed" (TIP 1490-1492) [opened].
3. **Depends on.** An alias or points-to analysis run before slicing.
4. **Cannot.** It cannot settle maybe intersections statically, so it assumes the worst. One published method (Jiang et al.) is called flawed (TIP 1204-1212) [opened].
5. **Place.** TIP 1132-1212, 1490-1492; TR 718-726, 991-1012.

### CS-A7. Dynamic slicing

1. **What it does.** A dynamic slice keeps only what affected the criterion in one execution on one input. The survey's Fig. 2 example shows why this matters: the static slice there "consists of the entire program" (TIP 142-180). The methods are Korel and Laski's trajectories, and Agrawal and Horgan's dynamic dependence graph and its reduced form (TIP 1780-1900) [opened].
2. **Sizes.**
   - A dynamic dependence graph's size depends on "the number of executed statements, which is unbounded". The number of dynamic slices can be O(2^n) (TIP 1878-1889).
   - Marking vertices of the static graph is imprecise and can yield the entire program (TIP 1830-1843, 1856).
   - The costs are in TIP 2218-2240 [opened].
3. **Depends on.** Running the program, with instrumentation.
4. **Cannot.** It says nothing about inputs that were not run [opened, by the definition at TIP 142-150].
5. **Place.** TIP 142-180, 1830-1889, 2218-2240.

### CS-A8. Decomposition slices (Gallagher and Lyle): changes that cannot affect the rest

1. **What it does.**
   - A **decomposition slice** for a variable v is the union of the slices on v at every statement that outputs v, together with the slice at the program's last statement (TIP 2493-2497).
   - An **ORD slice** is a decomposition slice with its output statements removed.
   - Two ORD slices are **independent** if they share no statement.
   - A statement in more than one ORD slice is **dependent**; one in only one is **independent**.
   - The union of the maximal ORD slices is the whole program (TIP 2497-2508).

   The maintainer follows a set of guidelines:
   - change only independent statements and variables;
   - remember that "New control statements that surround any dependent statements will affect the complement's behavior";
   - before changing a dependent variable, either "extend the slice so that v is independent" or "introduce a new variable".

   With those guidelines kept, "Merging changes to components into the complete program is a trivial task. Since it is guaranteed that changes to an ORD slice do not affect its complement, only testing of the modified slice is necessary" (TIP 2508-2525) [opened].
2. **Sizes.** None [opened].
3. **Depends on.** Static slices, and edits that keep the guidelines.
4. **Cannot.** A dependent statement cannot be changed independently. The guarantee holds only while the guidelines are kept [opened].
5. **Place.** TIP 2485-2525.

### CS-A9. Program differencing and integration (Horwitz, Prins and Reps)

1. **What it does.**
   - **Differencing** splits the old and new versions' components into groups of equal behaviour; "only the program components reflecting changed behavior need to be tested". Comparing slices is one way to form the groups. A partitioning that accepts semantics-preserving changes "produces more accurate results" (TIP 2439-2450).
   - **Integration** takes a Base program and two variants, A and B. It builds the three PDGs and finds the **affected points**: vertices whose slice differs from the one in Base. It merges the graphs, then compares the slices at the affected points. "If different slices are found, the changes interfere and the integration cannot be performed". Otherwise it checks that the merged graph corresponds to some program (TIP 2451-2467).
   - Footnote 19 says the affected points are found by a forward slice from the directly affected points (TIP 2470-2482) [opened].
2. **Sizes.** None [opened].
3. **Depends on.** Correspondences between the vertices of the three graphs are "assumed to be available" (TIP 2454-2455). The algorithm rests on the single-procedure slicing algorithm (TIP 2451-2452) [opened].
4. **Cannot.** It cannot merge interfering changes. It also rejects a merged graph that is not a feasible PDG (TIP 2465-2467) [opened].
5. **Place.** TIP 2439-2482.

### CS-A10. Choosing regression tests by slicing

1. **What it does.**
   - **Gupta, Harrold and Soffa.** "Backward and forward static slices serve to determine the program parts affected by the change, and only test cases which execute 'affected' def-use pairs need to be executed again" (TIP 2554-2563).
   - **Bates and Horwitz.** The statements affected are the new ones and those whose slices differ. Tests can be reused across statements that have the same 'control' slice, and the two authors prove that statements in one such class are exercised by the same tests (TIP 2564-2574) [opened].
2. **Sizes.** None [opened].
3. **Depends on.** Static slices of the old and the new program.
4. **Cannot.** The survey names no limit beyond those of static slicing.
5. **Place.** TIP 2554-2574.

### CS-A11. Slices for parallel execution, module cohesion and module interfaces

1. **What it does.**
   - **Parallel execution (Weiser).** Several slices run in parallel and their outputs are spliced together, keeping the original input and output behaviour. The set of slices must "cover" the program's behaviour (TIP 2599-2605).
   - **Cohesion (Ott and Thuss).** A module's cohesion is measured by how much its slices overlap (TIP 2610-2624).
   - **Interface slicing (Beck and Eichmann).** An interface dependence graph has vertices for type definitions, globals and subprograms, and an edge for every def-use relation. Computing an interface slice "corresponds to solving a reachability problem" in that graph. Slices across modules are found by deriving new criteria in the imported modules (TIP 2629-2639) [opened].
2. **Sizes.** Ott and Thuss: "no quantitative measures are presented" (TIP 2624) [opened].
3. **Depends on.** Executable static slices; structured control flow (TIP 2605-2607) [opened].
4. **Cannot.** Splicing is unsolvable under irreducible control flow (TIP 2609) [opened].
5. **Place.** TIP 2599-2639.

---

## B. Analysis as graph reachability

### CS-B1. Context-free-language (CFL) reachability, and plain reachability as a safe approximation

1. **What it does.** Many program analyses become path problems on a labelled graph. Only paths whose labels form a word of a context-free language count; for calls and returns, that language is matched parentheses (RP 155-205). "Although the question of whether a given path ... corresponds to a possible execution path is, in general, undecidable, in many cases certain paths can be identified as being infeasible because they correspond to 'execution paths' with mismatched calls and returns" (RP 155-162). Treating a CFL problem as plain reachability gives "an approximate (but safe) solution, via a method that is asymptotically faster" (RP 59-64) [opened].
2. **Sizes.**
   - Single-source plain reachability is linear in nodes and edges; CFL-reachability is cubic in nodes (RP 54-58).
   - For the dataflow framework (IFDS, a standard class of interprocedural dataflow problems), the paper gives O(E·D³) against O(N³·D³) (RP 878-885).
   - The "O(n³) bottleneck": no sub-cubic algorithm is known, and the paper argues that the reason is the CFL problem itself, not transitive closure (TR 87-101) [opened].
3. **Depends on.** A graph representation of the program. For IFDS, distributive dataflow functions (RP 365-369) [opened].
4. **Cannot.**
   - Realizable paths are a superset of feasible paths (RP 318-321; TR 194-198).
   - The framework loses precision under aliasing (RP 343-346; TR 448-451).
   - The work cannot be spread efficiently over processors unless P = NC (RP 79-91).
   - Iterative and call-string algorithms can take exponential time (TR 1591-1592).
   - Applications "have been limited to first-order languages". A later construction reaches higher-order languages that manipulate heap data, but only where they do "not permit destructive updating of fields" (TR 1690-1698) [opened].
5. **Place.** RP 54-91, 155-205, 318-369, 856-885; TR 87-117, 194-198, 448-451, 1591-1592, 1680-1698.

### CS-B2. Exhaustive, demand-driven and hybrid analysis

1. **What it does.**
   - **Exhaustive analysis** answers every query.
   - **Demand-driven analysis** answers one query (RP 70-78). Among the paper's reasons for demand: few queries; interactive tools; and "Sidestepping incremental-updating problems". After an edit, "updating all invalidated information can be expensive", whereas "each demand would be solved using the current program, so the answer would be up-to-date" (RP 886-917).
   - **The hybrid scheme** computes the summary edges once, exhaustively, then answers each slice by plain reachability over the augmented graph (RP 951-978) [opened].
2. **Sizes.**
   - Demand is faster "when only a small number of demands are made, or when most demands are answered yes" (RP 940-945).
   - An experiment on 38 C programs of 300 to 6,000 lines asked for the values at all uses of scalar integer variables. The demand algorithm was faster than the exhaustive one "by a factor ranging from 1.14 to about 6" (RP 1030-1036; TR 1532-1538) [opened].
3. **Depends on.** A fixed program version for the exhaustive stage [mine].
4. **Cannot.** The texts give no incremental algorithm for updating summary edges after an edit. The demand version of the summary-edge worklist is the nearest (TIP 932-933) [opened].
5. **Place.** RP 70-78, 886-1036; TR 1385-1477, 1532-1538.

---

## C. Data dependence in arrays and loops

### CS-C1. Kinds of dependence, distance vectors, and legal reordering

1. **What it does.**
   - There is a dependence between an access a and an access b when "a and b access the same memory location", "There is a path from a to b" and "Either a or b is a write" (DEP 102-112).
   - Its kinds: flow (write then read), marked "true"; anti (read then write), marked "false"; output (write then write) (DEP 115-120).
   - A dependence is **loop-carried** when it crosses iterations and **loop-independent** otherwise (DEP 154-177).
   - A **distance vector**, d = I_t − I_s, and the **direction vectors** describe how far a dependence reaches (DEP 218-229, 316-328).
   - A loop transformation changes the order in which iteration points are visited: "The new visit order must respect the dependence partial order!" (DEP 503-512).
   - A unimodular transformation is legal if every distance vector, multiplied by the transformation's matrix, stays lexicographically positive (DEP 600-611) [opened].
2. **Sizes.** None [opened].
3. **Depends on.** Linear subscript expressions (DEP 685-688) [opened].
4. **Cannot.** It cannot solve the general problem, with non-linear subscripts: "too hard" (DEP 639-683) [opened].
5. **Place.** DEP 9-21, 100-177, 218-229, 316-399, 503-512, 600-617, 639-683.

### CS-C2. Dependence tests: conservative by construction

1. **What it does.**
   - "Finding integer solutions to system of linear Diophantine Equations is NP-Complete". The usual approximation is "Conservative Testing": try to assert that "No dependence exists". It is "Never incorrect, may be less than optimal" (DEP 687-695).
   - The procedure:
     1. split the subscripts into separable and coupled groups;
     2. classify each subscript as ZIV, SIV or MIV (zero, single or multiple index variables) "to reduce complexity of the tests";
     3. apply single-subscript tests and "Continue until prove independence";
     4. test the coupled groups together;
     5. merge the direction vectors (DEP 714-766).
   - **Strong SIV test:** d = (c1 − c2)/a, with a dependence only if d is an integer and |d| ≤ U − L (DEP 807-828).
   - **GCD test:** conservative (DEP 846-854).
   - **The hierarchy:** GCD, strong SIV, Banerjee, Delta, and the Omega test, which uses integer programming "to find exact distance if it exists" (DEP 871-879).
   - If the test proves independence: parallelise, or rearrange for locality (DEP 885-892) [opened].
2. **Sizes.** None. No count is given of how often the tests prove independence [opened].
3. **Depends on.** Linear subscripts, and loop bounds (Banerjee) [opened].
4. **Cannot.** "Coupling can cause imprecision in dependence testing" (DEP 740-743). A test that fails to prove independence leaves the dependence assumed [opened, by DEP 691-695].
5. **Place.** DEP 670-892.

---

## D. Impact analysis and change propagation

### CS-D1. The impact sets and their measures

1. **What it does.**
   - A change request starts the process. From the request, the code and the documents, one finds the **starting impact set** (SIS). Analysing the SIS adds more elements, and their union is the **candidate impact set** (CIS).
   - The **actual impact set** (AIS) is known after the change is made. "Given that one can implement a CR in many ways, the AIS set is not unique". The process is iterative (IMP 20-22, 30-33).
   - The **discovered impact set** (DIS) holds the elements found during implementation that were not in the CIS: "an underestimation".
   - The **false-positive impact set** (FPIS) holds those estimated but not impacted: an overestimate.
   - The error is (|DIS| + |FPIS|)/|CIS| (IMP 25-28, 32-34) [opened].
2. **Sizes.** The lecture defines measures, not values.
   - Recall = |CIS ∩ AIS|/|AIS|, and precision = |CIS ∩ AIS|/|CIS| (IMP 36-37).
   - "For a larger CIS, the probability of identifying all actual impacts is higher; the down side is that many false positives are encountered" (IMP 57).
   - **Adequacy** means AIS ⊆ CIS. Inclusiveness is 1 if that holds and 0 otherwise. "An inadequate approach is in fact useless" (IMP 58-61).
   - **Effectiveness** has three parts: ripple sensitivity, with amplification = |IISO|/|DISO| (indirectly over directly impacted objects) tending to 1; sharpness, with ChangeRate = |CIS|/|System| ≪ 1; and adherence, with S-Ratio = |AIS|/|CIS| tending to 1 (IMP 62-74).
   - The lecture's examples are small tables. It gives no measured value on a real system [opened].
3. **Depends on.** Finding the SIS, which is "the concept assignment problem". It is "difficult to fully automate ... because programs and concepts do not occur at identical levels of abstractions". Text search such as grep "often fails when the concepts are hidden in the source code, or when the programmer fails to guess the program identifiers". The alternatives the lecture gives are software reconnaissance (run the program with and without a feature, and compare what ran) and feature location in a dependency graph, done by a person reading one function at a time (IMP 76) [opened].
4. **Cannot.** It cannot have a unique target, because the AIS is not unique (IMP 22) [opened].
5. **Place.** IMP 2, 20-37, 57-76.

### CS-D2. Reachability matrices, and two ways to prune the candidates

1. **What it does.**
   - Links between software life-cycle objects (SLOs) form a connectivity matrix. The reachability graph built from it "shows the entities that can be impacted ... and there is a likelihood of overestimation". "The dense reachability matrix ... has the risk of over-estimating the CIS" (IMP 78-93).
   - There are two ways to cut false positives (IMP 95-99):
     - **Distance-based:** objects farther than a threshold distance are counted as not impacted. Distance is the number of steps; SLO8 ⇒ SLO4 ⇒ SLO0 gives a distance of 2.
     - **Incremental:** "For every SLO in the SIS, one considers all the SLOs interacting with it, and only SLOs that are actually impacted by the change request are put in the CIS. The identification process is recursively executed until all the impacted SLOs are identified" [opened].
2. **Sizes.** None [opened].
3. **Depends on.** The traceability links.
4. **Cannot.** The lecture does not state what distance pruning costs in adequacy [opened]. By its own definition of adequacy (IMP 58-61), any true impact beyond the threshold sets inclusiveness to 0 [mine].
5. **Place.** IMP 78-99.

### CS-D3. Impact by dependencies: call graph, PDG, executed paths

1. **What it does.**
   - Dependency-based impact analysis studies syntactic dependencies "because syntactic dependencies are likely to cause semantic dependencies" (IMP 101).
   - **Call graph:** "some change in p has the potential to impact changes in all nodes reachable from p in G", computed by transitive closure (IMP 103-105).
   - **PDG:** static and dynamic slices (IMP 113-117).
   - **Executed paths:** impact analysis from instrumented binaries (IMP 108-111) [opened].
2. **Sizes.** None [opened].
3. **Depends on.** A call graph or a PDG.
4. **Cannot.** A call graph works "while ignoring the dynamic aspects", so it gives "an imprecise impact set". It "captures no information flowing via returns" (IMP 106-107) [opened].
5. **Place.** IMP 101-117.

### CS-D4. The ripple effect

1. **What it does.** Inside a module, a reflexive and transitive relation describes how a change to one variable propagates to others. Between modules, values travel three ways:
   - through a global variable;
   - through input parameters, from caller to callee;
   - through output parameters and returns, from callee to caller (IMP 118-138).

   The lecture also names a logical ripple effect [opened].
2. **Sizes.** Only worked examples [opened].
3. **Depends on.** Which variables are defined and used where.
4. **Cannot.** The lecture names no limit beyond the examples.
5. **Place.** IMP 118-158.

### CS-D5. The change-propagation loop and its heuristics

1. **What it does.** The engineer changes the first entity, then looks for related entities, changes them, and repeats. When no more can be found, the engineer consults a "Guru": a senior developer or a comprehensive test suite (IMP 161). "Gurus rarely exist and comprehensive test suites are generally incomplete". A heuristic with low precision "will waste software maintainers' time, and maintainers will stop using them". One with low recall makes maintainers "miss to change some entities, thereby introducing defects" (IMP 163).
   - The heuristics draw on modification records (IMP 168-171):
     - **HIS:** historical co-change;
     - **CUD:** call, use and define links;
     - **FIL:** the file layout;
     - **DEV:** the same developer;
     - **process:** recent or frequent changes;
     - **textual:** similar names (IMP 172-176, 397-398, 511-519).
   - The ways to prune the suggestions: by frequency (Zipf), by recency, or at random (IMP 521-524) [opened].
2. **Sizes.** Only a worked example (Rohan and Krushna). No measured precision or recall [opened].
3. **Depends on.** Modification records in source control (IMP 168).
4. **Cannot.** Without a Guru, the loop has no stopping signal it can trust (IMP 163) [opened].
5. **Place.** IMP 161-176, 397-398, 511-524.

### CS-D6. Mining version histories for coupling (ROSE)

1. **What it does.** ROSE turns the version archive into transactions and mines association rules from them: "Programmers who changed these functions also changed....". The rules are used to suggest further changes, to warn about incomplete changes, and to "show up item coupling that is undetectable by program analysis" (ROSE 11-16, 44-49). The paper calls this **evolutionary coupling**, as opposed to logical coupling found by program analysis (ROSE 78-86). Its examples:
   - an attribute, `fKeys[]`, coupled to the properties file `plugin.properties`: "In 10 out of 11 times that fKeys[] has been changed, plugin.properties has been changed, too" (ROSE 95-104), a dependency "undetectable by program analysis" (ROSE 113);
   - a C function in `_Qdmodule.c` coupled to a Python function in `qdsupport.py`: "It would require cross-language program analysis to detect this coupling" (ROSE 422-445);
   - coupling within documentation (from ROSE 446) [opened].
2. **Sizes.** On eight open-source projects:
   - **Navigation** (support 1, confidence 0.1): "in 66 percent of all queries, ROSE makes recommendations for which the average recall is 33 percent and the average precision is 29 percent". The likelihood that the top three suggestions hold a correct location is 70 percent (ROSE 624-635, 642-646).
   - **Error prevention** (confidence 0.9, support 3): feedback 3 percent. When a warning is issued, it predicts about 75 percent of the missing items, but "the percentage of missed alarms is on average 97 percent". Precision is above 66 percent (ROSE 628-641).
   - **Closure:** about one false alarm in 50 transactions (ROSE 672-679).
   - **Files instead of entities:** suggestions in 82 percent of queries, recall 25 percent, a correct location in the top three in 72 percent (ROSE 713-720).
   - **Changes to existing entities only:** "The average recall almost doubles to 44 percent" (ROSE 717-720, right column).
   - The trade-off in the paper's words: "One can either have precise suggestions or many suggestions, but not both" (ROSE 621-622) [opened].
3. **Depends on.** A version archive with enough history. For ECLIPSE, it took "less than a month" for recall and precision to come close to their maximum (ROSE 753-755) [opened].
4. **Cannot.** It cannot predict new features. KOFFICE scores lower because "continuously many new features are inserted (which cannot be predicted from history)" (ROSE 636-641) [opened].
5. **Place.** ROSE 11-16, 44-49, 78-113, 420-450, 621-720, 753-755. Not read: sections 4 and 5 (how transactions and rules are built), 7.1-7.2 in detail, and 7.9-9.

---

## E. Large changes and incremental builds in practice

### CS-E1. Large-scale changes at Google: what they are and how they are made

1. **What it does.**
   - A large-scale change (LSC) is a set of logically related changes that cannot be submitted as one atomic unit (LSC 8). It is "almost always generated using automated tooling" (LSC 9) and mostly has near-zero functional impact (LSC 15).
   - As a codebase grows, the largest atomic change it can take gets smaller. Version-control limits and merge conflicts grow with the number of files and engineers (LSC 5, 31-36).
   - The tools: Kythe "provides a complete map of the links between parts of our codebase", answering questions such as "Where are the callers of this function?". Compiler-based indices drive transformations over syntax trees (LSC 87-88).
   - Human effort should "scale sublinearly with the codebase", and the change tooling should be "comprehensive" (LSC 89). The rule of thumb: above 500 edits, learn the tools (LSC 90) [opened].
2. **Sizes.** "a double-digit percentage (10% to 20%) of the changes in a project" are LSCs (LSC 54). One LSC can touch hundreds of thousands to millions of references (LSC 16) [opened].
3. **Depends on.** Good tests: "Without good tests, such work would be impossible" (LSC 54); semantic indexing (LSC 87) [opened].
4. **Cannot.** See CS-E2 and CS-E3 for the cases.
5. **Place.** LSC 5-16, 29-36, 54-55, 87-90.

### CS-E2. Sharding a large change into pieces that land alone (Rosie)

1. **What it does.**
   - Rosie splits a master change into shards, "which can be tested, reviewed, and submitted independently" (LSC 92). It shards "based upon project boundaries and ownership rules into changes that can be submitted atomically". Each shard goes through its own test-mail-submit pipeline, and Rosie caps how many are outstanding (LSC 121).
   - "individual shards should be committable independently. This means that they don't have any interdependence or that the sharding mechanism can group dependent changes (such as to a header file and its implementation) together" (LSC 133).
   - The change is generated by tools, so it can be generated again (LSC 117-118). Changes are "cattle" (LSC 124-127).
   - Review is by global approvers, with manual review only of anomalies (LSC 139-141) [opened].
2. **Sizes.**
   - Thousands of changes per day (LSC 144).
   - The scoped_ptr case: more than 500,000 references, and at its peak more than 700 independent changes covering 15,000 files per day (LSC 73-74) [opened].
3. **Depends on.** Project and ownership boundaries; tests (LSC 121, 129) [opened].
4. **Cannot.**
   - The scoped_ptr case had "a very long tail of tracking down various nuanced behavior dependencies (another manifestation of Hyrum's Law), fighting race conditions with other engineers, and uses in generated code that weren't detectable by our automated tooling". These were found by the testing infrastructure (LSC 75).
   - "scoped_ptr was also used as a parameter type in some widely used APIs, which made small independent changes difficult". A call-graph tool that would change an API and its callers "transitively, in one commit" was rejected, because the result would be "too large to commit atomically" (LSC 76) [opened].
5. **Place.** LSC 73-77, 92, 117-144.

### CS-E3. Staging a shared change through an alias

1. **What it does.** scoped_ptr was removed in three steps (LSC 77):
   1. "first making it a type alias of std::unique_ptr";
   2. "then performing the textual substitution between the old alias and the new";
   3. "before eventually just removing the old scoped_ptr alias".

   "language features such as type aliasing and forwarding functions are invaluable for allowing existing users to continue to function while we introduce new systems and migrate users to them non-atomically" (LSC 97). Static analysis (Tricorder) then stops the old form coming back (LSC 146) [opened].
2. **Sizes.** None beyond the scoped_ptr figures [opened].
3. **Depends on.** The language. "For languages that lack these features, it is often difficult to migrate systems incrementally" (LSC 97) [opened].
4. **Cannot.** It does not work as well on dynamic code: "statically typed languages are much easier to perform large automated changes in than dynamically typed languages. Compiler-based tools along with strong static analysis ... reject invalid transformations before they even get to the testing phase ... languages like Python, Ruby, and JavaScript that are dynamically typed are extra difficult" (LSC 98) [opened].
5. **Place.** LSC 77, 97-98, 146.

### CS-E4. Testing by transitive closure, and the train of batched changes

1. **What it does.**
   - **Test selection.** The CI system runs the tests a change touches directly and "any tests that transitively depend on the changed files". But "the farther away in the dependency graph a test is from the impacted files, the more unlikely a failure is to have been caused by the change itself" (LSC 49). Footnote 6 adds: "This probably sounds like overkill, and it likely is", and the "right" set of tests is "active research" (LSC 159).
   - **Testing shards.** Each shard runs over "the transitive closure of every test it might affect" (LSC 95, 129). Several shards are batched: first "the union of all affected tests for all shards", then each shard on "the intersection of its affected tests with those that failed the first run" (LSC 130).
   - **The train.** "The core insight to LSCs is that they rarely interact with one another". The train rests on two facts: LSCs are pure refactorings, "very narrow in scope, preserving local semantics", and individual changes "are correct more often than not" (LSC 58-61). Its steps (LSC 63-68):
     1. run 1,000 random tests for each change;
     2. join the changes that pass into one "uber-change", the train;
     3. run the union of all tests the train touches directly, which can be "every single test" and take "more than six hours";
     4. rerun each failing non-flaky test against each change;
     5. report.

     The train starts every three hours.
   - Flaky tests and failures that were there before the change are set aside (LSC 131-132, 137) [opened].
2. **Sizes.**
   - "the vast majority of shards affect fewer than one thousand tests, out of the millions across our codebase".
   - A union of shards' tests usually runs "almost every test", so adding shards is "nearly free" (LSC 130).
   - Finding a failure's cause in 25 files is "pretty straightforward"; in 10,000 files it is "like the proverbial needle in a haystack" (LSC 50) [opened].
3. **Depends on.** A build dependency graph from files to tests (LSC 49) [opened].
4. **Cannot.** The chapter gives no figure for how failure likelihood falls with distance (LSC 49). It does not say how to pick the right set of tests (LSC 159) [opened].
5. **Place.** LSC 49-51, 58-68, 95, 129-137, 159.

### CS-E5. Skyframe: registered reads, restart, invalidation, change pruning

1. **What it does.**
   - A build is a graph of nodes. A function computes a node and requests the other nodes it needs through `env.getValue`. If a value is not ready, the call returns null and the function returns null too. The dependency is then evaluated and "the original node builder is invoked again" (SKY 95-96).
   - `getValues` evaluates several dependencies "in parallel" (SKY 97). A function "can request SkyKeys in multiple passes if it cannot tell in advance all of the nodes it needs" (SKY 95).
   - Read side effects "are an unregistered dependency and as such, can cause incorrect incremental builds" (SKY 99-100).
   - When every input is a registered request, Bazel gets:
     - hermeticity;
     - "Correct and perfect incrementality": it invalidates "only the exact set of nodes that need to be invalidated";
     - parallelism: "functions that don't depend on each other can be run in parallel and Bazel can guarantee that the result is the same as if they were run sequentially" (SKY 101-103).
   - **Rebuilding.** Bazel rebuilds "the reverse transitive closure of the set of changed input files", invalidating from the bottom up. Change pruning: if a rebuilt node's value equals its old value, the nodes invalidated because of it are "resurrected". For example, a changed comment in a C++ file gives the same .o file, so nothing is relinked (SKY 105-108).
   - **Invalidation is "all-or-nothing".** A dependent node is always rebuilt from scratch. Bazel does not support in-place updates because the gains were limited and because "Google values builds that are bit-for-bit repeatable". The way round it is to split an expensive step into groups (SKY 110-116) [opened].
2. **Sizes.** None on the page [opened].
3. **Depends on.** All reads registered; deterministic functions; a "directed acyclic graph" of dependencies (SKY 95, 101) [opened].
4. **Cannot.** An unregistered read breaks correctness (SKY 99-100). A node cannot be updated in place (SKY 110) [opened].
5. **Place.** SKY 87-116.

---

## The five questions of TRANSFER.md §9, answered from the texts

### 1. Can a program find every change that spans a border? How complete is it, and which links stay invisible?

**Short answer.** A program can list a set that contains everything that *might* be affected. It can never list the smallest such set. The list is complete only for the dependences the graph builder sees, and the texts name many links it does not see. No text gives a completeness figure.

- **What can be listed.** A forward slice lists "all program elements that might be affected" (RP 521-524; TIP 125-131). A safe approximation is cheap: plain reachability instead of CFL-reachability (RP 59-64), and linear time once the graph exists (TIP 1373-1376) [opened].
- **What cannot be listed.** The least set: statement-minimal slices are undecidable (TIP 317-320), and so is the feasibility of a path (RP 158-160) [opened].
- **Links the texts name as unseen, or seen only by worst-case assumption:**
  - calls into code without source (TIP 630-631, 671);
  - pointers, aliases and array elements: "Maybe Intersections", handled by worst-case assumptions (TIP 1182-1203); points-to results are a superset (TR 991-1012);
  - jumps (break, goto, continue), unless the graph is augmented (TIP 965-977);
  - links settled only at run time: "linking edges" that "have to be resolved at run-time" (TIP 2034-2039, in the context of hybrid static and dynamic slicing);
  - any read a function makes without registering it (SKY 99-100);
  - "behavior dependencies (another manifestation of Hyrum's Law)", race conditions and "uses in generated code that weren't detectable by our automated tooling", all found by testing (LSC 75);
  - dynamically typed languages, which are "extra difficult" (LSC 98);
  - coupling across languages, and between code and a properties file or documents, which is "undetectable by program analysis" and visible in history (ROSE 95-113, 422-450);
  - higher-order languages with destructive update, which lie outside the CFL methods described (TR 1690-1698) [opened].
- **Names built from strings, and configuration.** No text I read treats names built from strings, or reflection, as a case. The only configuration case is ROSE's properties file, and it was found by history, not by analysis (ROSE 95-104) [opened].
- **How complete, in a number.** No text gives one [opened; TIP, RP, TR, DEP, IMP, LSC and SKY were read whole].

### 2. How large is the over-report?

**No text gives a measured size on real code.** TIP, RP, TR, DEP, IMP, LSC and SKY were read whole, and none reports a slice size or a candidate-set size for a real program [opened].

- **What the texts do give: bounds and cases.**
  - The worst case is the entire program (TIP 1377-1378, 1446-1449).
  - Weiser's calling-context flaw gives the entire program in the survey's example (TIP 685-699).
  - Traditional slicing gives the entire program where constant propagation would not (TIP 2318-2326).
  - Fig. 2's static slice is the entire program (TIP 179-180).
  - Flow edges can grow quadratically (TIP 1379-1380) [opened].
- **Measures without values.** The lecture defines ChangeRate = |CIS|/|System| ≪ 1 and S-Ratio = |AIS|/|CIS|, but gives no values (IMP 69-74) [opened].
- **The only counts, and why they do not settle it.**
  - At Google, "the vast majority of shards affect fewer than one thousand tests, out of the millions" (LSC 130). That is an over-report at the grain of tests, accepted as "overkill" (LSC 159).
  - ROSE's history suggestions have 29 percent precision at 33 percent recall (ROSE 631-633). That is a history-based candidate set, not a slice.

  Neither is the share of the code that a program must count as "may be affected" by one change [opened].

The field therefore does not decide section 5, row 11. Measuring it is left to the kit [mine].

### 3. How sure is "stays inside its body or escapes", on typed and on dynamic code?

**No text gives a size of how often a body edit escapes, on either kind of code** [opened]. What the field offers instead:

- **An exact form for registered values.** Skyframe's change pruning rebuilds a node, compares its new value with the old, and "resurrects" the dependents if the two are equal (SKY 108). This is exact, after the fact, and only for values that pass through registered dependencies (SKY 99-102) [opened].
- **A conservative form by slices.** The affected points are the vertices whose slice changed (TIP 2456-2457, 2564-2570). Comparing slices is less accurate than a partitioning that accepts semantics-preserving changes (TIP 2444-2450) [opened].
- **The interface between procedures.** Summary edges record what a procedure carries from its inputs to its outputs (TIP 920-931; RP 958-962) [opened]. A body edit that leaves a procedure's summary edges as they were leaves its callers' slices as they were. No text states this as a test [mine].
- **Typed code.** Compiler-based tools "reject invalid transformations before they even get to the testing phase" (LSC 98). Names and signatures can therefore be checked by a program [opened]. Behaviour still escapes those checks: Hyrum's-law dependencies were found only by tests (LSC 75) [opened].
- **Dynamic code.** It is "extra difficult" (LSC 98). The text gives no size and no method [opened].
- **Arrays.** Dependence tests are conservative, "Never incorrect, may be less than optimal" (DEP 691-695) [opened].
- AUDIT-C's finding 2 quotes another paper (O2): "the change is localized to the method and there are no affected blocks" [account; not opened].

### 4. Along which edges is distance counted, and what does reachability over them cost?

**Edges in the texts:**
- flow dependence and control dependence (TIP 276-296);
- call, parameter-in, parameter-out and summary edges (TIP 792-815, 920-933);
- call-graph edges (IMP 103-105);
- globals, input and output parameters, and returns (IMP 134-138);
- call, use and define (CUD), historical co-change (HIS), file layout (FIL), same developer (DEV), process, and similar names (IMP 172-176, 397-398, 511-519);
- the build graph from files to tests (LSC 49, 95);
- registered node requests (SKY 95-97) [opened].

**Distance.** The lecture counts distance as steps in the reachability graph (IMP 96-98). Google observes that failure likelihood falls with distance in the dependency graph, but gives no figure (LSC 49) [opened]. Neither text measures what a distance cut-off loses.

**Cost:**
- Weiser's method: O(v·n·e) per slice (TIP 1359-1362).
- PDG construction: O(e·n); then each slice O(V+E) of the slice; flow edges can reach O(V²) (TIP 1366-1380).
- Summary edges: at most CallSites·Params², found in O(P·E·Params + CallSites·Params³); each slice after that O(P·E + CallSites·Params²) (RP 958-978).
- Plain reachability is linear and CFL-reachability cubic. The plain one is a safe approximation, but over the SDG it is the imprecise Weiser-style slice (RP 54-64, 600-609).
- The call-graph closure: no cost given, and imprecise (IMP 105-107).
- History mining: its cost is in ROSE sections 4 and 5, which I did not read.
- None of this work parallelises well: interprocedural slicing is P-complete (RP 79-91) [opened].

### 5. Which units cannot be cut at all (rings)?

**No text names rings as a unit or gives a rule for them** [opened]. What the texts do:

- **The analysis handles cycles; it does not cut them.** Weiser's iteration runs to a fixed point (TIP 321-388). Summary edges are found by a worklist over same-level realizable paths, which covers recursion (TIP 920-931) [opened].
- **Dependent statements are one unit for change.** A statement shared by several ORD slices cannot be changed independently. The remedy is to extend the slice or introduce a new variable (TIP 2502-2523) [opened].
- **Coupled subscripts are tested together** (DEP 714-745) [opened].
- **Dependent edits are grouped into one shard**, "such as to a header file and its implementation" (LSC 133) [opened].
- **A shared type that blocked independent changes was staged with an alias, not cut** (LSC 76-77, 97) [opened].
- **Skyframe's graph must be acyclic** (SKY 95) [opened].
- **The dependence partial order must be kept** by any reordering (DEP 503-512) [opened].

In graph terms, the places that each lie in the others' forward slices form a strongly connected component, and they cannot be put into levels. The texts' practice is to group them (LSC 133) or to stage the change so the cycle disappears (LSC 77) [mine]. No text gives a size.

### What no text gives

How often changes span borders on real jobs (measurement 15). The nearest statement is Google's "they rarely interact with one another" (LSC 58), about LSCs that are "pure refactorings" (LSC 60). It is not a count, and it does not cover feature work [opened].

---

## What was not read, and what could not be seen

- **ROSE.** Read in part: sections 4 and 5 (building transactions and rules), the setup of 7.1-7.2, and 7.9 to the end.
- **TR-1386.** The parts that repeat RP were compared with it, not studied a second time. Its own additions are cited above.
- **Pictures not seen.**
  - CMU slides 40-46.
  - The figures in TIP, which come out garbled as text. LOST-INVENTORY C11 names other garbled figures, in T1, T2 and T3; those texts were not read here.
  - The CMU PDF also lacks slide numbers 19-20, 22, 24-26, 48-52 and 64-65.
- **Not opened at all**, the other texts of LANE-C's ledger:
  - T1 (MIT 6.189 lecture 11), T2 (Stanford CS243 lecture 9), T3, T5, T6 (rust-analyzer), T9 (Aider), T10 (stack graphs), T11;
  - the papers O1 to O5 and O7.

  Statements that rest on them are marked [account].
- **Could not be got.**
  - The Reps TR from the author's host, `https://www.cs.wisc.edu/wpis/papers/tr1386.pdf`: it answered HTTP 202 with an empty body, which looks like a bot challenge.
  - The Notkin slicing lecture: behind a sign-in.
  - Reps's slides: 403.
  - The Edinburgh dependence lecture: 410.

  Details are in `MANIFEST.md`.
- **Editions.** The CMU deck and the EMU lecture are the 2026 editions. The CMU deck has the same byte count as the PC copy. The lecture is not proven to be the same file.
