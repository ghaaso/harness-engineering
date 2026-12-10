# Account P49: the structure of code and of work (kit final-design round, step 2)

Reader P49 (Opus), 10 December 2026. Brief: `research-tree/build/briefs/KIT-FINAL-STEP2-READ.md`. Field account
`research-tree/build/units/kit-redo/FIELD-KIT-codestruct.md` holds no entry (its lines 1-10; none of the packet's keys
found in it), so every entry below is new. Written in the texts' own terms; no judgment, no design, nothing carried
over. Places are line ranges of the plain copy named in the table.

| id | key | plain copy | lines in plain copy | lines read | entries |
|---|---|---|---|---|---|
| X-317 | C8 (Tip, slicing survey) | `research-runs/kit-redo-2026-12-07/kit/C-codestruct/C8-tip-slicing-survey/tip94.txt` | 3330 | 1-3330 | 23 (P49-61 to P49-83) |
| X-313 | C4 / bsac (Build systems a la carte) | `research-runs/kit-arch-2026-12-01/C/bsac/paper.txt` | 2702 | 1-2702 | 32 (P49-29 to P49-60) |
| X-310 | C1 / crystal (Brun et al., FSE 2011) | `research-runs/kit-arch-2026-12-01/C/crystal/paper.txt` | 870 | 1-870 | 14 (P49-15 to P49-28) |
| X-325 | C11 / t1-cs243 (CS243 lecture 9) | `research-runs/kit-arch-2026-12-01/C/t1-cs243/L9.txt` | 520 | 1-520 | 9 (P49-6 to P49-14) |
| X-328 | t3-salsa-a (Salsa, red-green) | `research-runs/kit-arch-2026-12-01/C/t3-salsa/algorithm.md` | 78 | 1-78 | 5 (P49-1 to P49-5; P49-4 shared with X-329) |
| X-329 | t3-salsa-b (Salsa, durability) | `research-runs/kit-arch-2026-12-01/C/t3-salsa/durability.md` | 13 | 1-13 | 1 (P49-4, shared) |

Total: 6 texts, 7,513 lines read, 83 entries (P49-1 to P49-83).

---

# X-328 and X-329: Salsa book, "The red-green algorithm" and "Durability"

## P49-1. Revision counter on inputs (X-328, t3-salsa-a)
- What it is: the database holds one current revision; every set of an input advances it; each input carries the
  revision in which it last changed. This is what lets a later call tell whether anything it read is newer than its
  cached result.
- Law: "The Salsa database always tracks a single **revision**. Each time you set an input, the revision is
  incremented. [...] For each input, we also track the revision in which it was last changed." (algorithm.md line 8)
- Sizes: none stated (revisions named R1, R2, R3, line 8).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: section "Database revisions", algorithm.md lines 6-8.

## P49-2. Re-execute when an input of a tracked function changed (X-328, t3-salsa-a)
- What it is: a tracked function's call stores its returned value and records which other tracked functions it read
  and the revisions when their values last changed. On a later call in a new revision, if none of those inputs
  changed the cached value is returned; if they changed "(or may have changed)" the function is run again.
- Law: "if the database is in a new revision, then we check whether any of the inputs to this function have changed in
  that new revision. If not, we can just return our cached value. But if the inputs _have_ changed (or may have
  changed), we will re-execute the function" (line 12). Example: `parse_module` reads `module.text`; after
  `set_text(...)` the next call "executes again!" (lines 14-43).
- Sizes: none stated.
- Conditions: dependencies are recorded dynamically at the call ("we also track what _other_ tracked functions it
  depends on", line 12). "may have changed" also forces re-execution (line 12).
- Cannot do: none stated.
- Depends on: P49-1.
- Place: section "Basic rule: when inputs change, re-execute!", lines 10-43.

## P49-3. Backdating: an unchanged output after a changed input stops the change spreading (X-328, t3-salsa-a)
- What it is: when an intermediate tracked function (`parse_module`) is re-executed because its input changed, its
  new result is compared with the old one; if equal, the result is "backdated": recorded as not changed, so a caller
  (`type_check`) that depends on it is not re-executed for that reason.
- Law: "We will then compare the resulting AST. If it's the same as last time, we can _backdate_ the result, meaning
  that we say that, even though the inputs changed, the output didn't." (line 60). Order: "First re-execute
  `parse_module`, since its input changed." then compare (lines 59-60).
- Sizes: none stated.
- Conditions: holds where "many changes to the source text [...] still produce the same AST", e.g. adding a comment
  (line 57). Needs an equality comparison of results (line 60).
- Cannot do: none stated.
- Depends on: P49-2.
- Place: section "Backdating: sometimes we can be smarter", lines 45-60.

## P49-4. Durability classes: one last-changed revision per class, skipping edge-by-edge checks (X-328 and X-329)
- What it is: each input is given a durability, "the notion of how often some piece of tracked data changes"
  (algorithm.md line 64); "the probability that an input's value will change" (durability.md line 4). For each
  durability level the revision in which some input of that level last changed is kept. A tracked function that
  depends, transitively, only on high-durability inputs is known valid after a change to a low-durability input
  without walking its input edges one by one.
- Law: "For each durability, we track the revision in which _some input_ with that durability changed. If a tracked
  function depends (transitively) only on high durability inputs, and you change a low durability input, then we can
  very easily determine that the tracked function result is still valid, avoiding the need to traverse the input
  edges one by one." (algorithm.md line 77). "if no high durability input has changed, it can skip traversing their
  dependencies" (durability.md lines 8-10).
- Sizes: two levels named, low (the default, durability.md line 5) and `Durability::HIGH` (algorithm.md line 73;
  durability.md line 7). No numbers.
- Conditions: set by hand when the input is set (`.with_durability(salsa::Durability::HIGH)`, algorithm.md lines
  68-75; "you can manually specify", durability.md line 6). Typical high-durability inputs: crates from crates.io
  (algorithm.md line 66), "data read from the standard library or other inputs that aren't actively being edited by
  the end user" (durability.md lines 12-13); the current workspace low (algorithm.md line 66). Called "an
  optimization" (algorithm.md line 62; durability.md line 3: "can greatly improve the performance").
- Cannot do: helps only functions whose transitive inputs are all high durability (algorithm.md line 77); otherwise
  the ordinary check (P49-2) runs.
- Depends on: P49-1, P49-2.
- Place: algorithm.md section "Durability: an optimization", lines 62-77; durability.md lines 1-13.

## P49-5. Dependency recording is per call, at run time (X-328, t3-salsa-a)
- What it is: a function's dependencies are the other tracked functions and inputs it actually invoked during its
  run, stored with the result; a tracked function may depend on other tracked functions rather than on inputs
  directly (`type_check` calls `parse_module`), so the dependencies form a chain from inputs through intermediate
  results.
- Law: "When you invoke a tracked function, in addition to storing the value that was returned, we also track what
  _other_ tracked functions it depends on" (line 12); "Often, though, tracked functions don't depend directly on the
  inputs. Instead, they'll depend on some other tracked function." (line 47)
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: lines 12, 47-55.

# X-325: Stanford CS243 (M. Lam), lecture 9, "Basic Parallelization"

Plain copy `L9.txt`, 520 lines, read 1-520. The relational symbols of the slides (the signs between terms in the
constraints, e.g. "2  iw, ir  5") are in a symbol font and are absent from the plain copy; a UTF-8 re-extraction
(`accounts/plain/X-325-L9-utf8.txt`) loses them the same way. Formulas below are quoted as the plain copy has them,
blanks included; the figures (slides 16 and 21) were not seen as pictures. Slide numbers are the page footers.

## P49-6. DoAll loop: a loop without loop-carried dependences runs all iterations in parallel (X-325, t1-cs243)
- What it is: "Find loops whose iterations are independent" and "Divide up iterations across machines" (lines
  77-81). A dependence edge is loop-carried "if it crosses iteration boundaries" (lines 145-146); "DoAll loops: loops
  without loop-carried dependences" (line 148). The goal is "Direct parallelization (without loop transformations)":
  "Can we execute all iterations in a loop nest in parallel?" (lines 59-60).
- Law: DoAll = no loop-carried data dependence (lines 148, 508).
- Sizes: number of iterations "typically scales with the problem", "Usually much larger than the number of processors
  in a machine" (lines 79-80). Examples: `FOR i = 1 to 100 A[i] = A[i] + B[i]`; `FOR i = 11 TO 20 A[i] = A[i-1] + 3`;
  `FOR i = 11 TO 20 A[i] = A[i-10] + 3` (lines 133-140).
- Conditions: domains "signal processing, scientific applications, machine learning"; "Has dense matrices"; "Lots of
  parallelism [...] But still hard to get good performance"; "Machine dependent, automation provides portability"
  (lines 44-49).
- Cannot do: loop transformations are outside this lecture's goal (line 59).
- Depends on: P49-7, P49-8.
- Place: slides 6-7, 10 and 29, lines 57-82, 130-149, 505-510.

## P49-7. Iteration space as a polytope, sequential order lexicographic (X-325, t1-cs243)
- What it is: an n-deep loop nest defines an n-dimensional polytope; each iteration is a coordinate in it; the
  sequential execution order is the lexicographic order of the coordinates.
- Law: "n-deep loop nests: n-dimensional polytope"; "Iterations: coordinates in the iteration space"; "Sequential
  execution order: lexicographic order" (lines 120-123).
- Sizes: example `FOR i = 0 to 5 / FOR j = i to 7`, order "[0,0], [0,1], ..., [0,6], [0,7], [1,1], ..., [1,6],
  [1,7]" (lines 113-126).
- Conditions: "Assume: iteration index is incremented by 1 in the loop" (line 122).
- Cannot do: none stated.
- Depends on: none.
- Place: slide 9, lines 111-127.

## P49-8. Domain of the analysis: affine indices and bounds (X-325, t1-cs243)
- What it is: the analysis takes only array indexes and loop bounds that are affine functions of the surrounding loop
  indexes and of symbolic constants; for each array dimension the two accesses are equated and non-affine dimensions
  ignored. No solution means no dependence; a solution means there may be one.
- Law: "Array index: cnin + cn-1in-1+ ... + c1i1+ c0"; "Affine expression: linear expression + a constant term
  (c0)" (lines 162-163); "Loop bounds are affine expressions of outer loop indexes" (line 165); symbolic constants are
  "variables with constant values inside the loops" (lines 167-168); "Equate each dimension of array access; ignore
  non-affine ones - No solution  No data dependence - Solution  there may be a dependence" (lines 231-233, arrow
  glyphs absent).
- Sizes: common patterns "A[i], A[j], A[i-1], A[0], A[i+j], A[2*i], A[2*i+1] A[i,j], A[i-1, j+1]" (lines 154-155);
  example `for i = 1 to n / for j = 2i to 100 / a[i+2j+3][4i+2j][i*i] = ... / ... = a[1][2i+1][j]` with the
  dimension `i*i` non-affine (lines 226-229, 241-245).
- Conditions: outside the domain the problem is undecidable: "Memory Disambiguation is Undecidable at Compile Time",
  example `read(n) For i = a[i] = a[n]` (lines 209-218).
- Cannot do: non-affine dimensions are ignored, so the answer is conservative ("there may be a dependence", line
  233).
- Depends on: P49-9.
- Place: slides 11, 14-16, lines 151-168, 209-266.

## P49-9. Data dependence as integer linear programming (X-325, t1-cs243)
- What it is: for a read and a write (or two writes) of the same array, a dependence exists if there exist two
  iterations inside the loop bounds that touch the same element; this is a system of integer linear constraints.
  For two instances of the same access, a constraint excluding the instance depending on itself is added.
- Law: example `FOR i := 2 to 5 do A[i-2] = A[i]+1`: "integers iw, ir 2  iw, ir  5 ir = iw - 2" (line 198); write
  against write "integers iw, iv 2  iw, iv  5 iw - 2 = iv - 2", "add constraint iw  iv" (lines 203-206). General:
  "For every pair of accesses not necessarily distinct (F1 , f1 ) and (F2, f2) one must be a write operation. Let
  B1i1+b1  0, B2i2+b2  0 be the corresponding loop bound constraints, integers i1, i2 B1i1 + b1  0, B2i2 + b2 
  0 F1 i1+ f1 = F2 i2+f2. If the accesses are not distinct, then add the constraint i1  i2. Equivalent to integer
  linear programming: integer i A1i  b1  A2i = b2" (lines 271-280). Matrix form with B1, b1, B2, b2 (bounds) and
  F1, f1, F2, f2 ("same memory location") on slide 16 (lines 253-266).
- Sizes: example iterations 1-4 read A[2]..A[5], write A[0]..A[3] (lines 189-191). "Integer linear programming is
  NP-complete - O(size of the coefficients) or O(nn)" (lines 282-283).
- Conditions: four dependence kinds: true (write then read), anti (read then write), output (write then write) (lines
  173-184).
- Cannot do: none stated beyond P49-8.
- Depends on: P49-8.
- Place: slides 12, 13, 16, 17, lines 171-206, 247-283.

## P49-10. Cheap exact tests first, an expensive general solver behind them, memoization of repeated problems (X-325, t1-cs243)
- What it is: dependence analysis solves "many tiny, repeated problems"; general ILP packages "optimize for large
  problems" and are "Inappropriate"; so results of tests are memoized, a series of simple tests is applied (GCD;
  range overlap), and a more expensive algorithm (Fourier-Motzkin elimination) backs them up. History: the original
  approach was "Many simple tests derived to handle patterns in programs [...] To prove independence but not
  dependence", "But new patterns keep emerging  new papers keep emerging"; Maydan, Hennessy and Lam (PLDI 1991) were
  "1st to formulate data dependence as integer linear programming" with the key idea "Achieve generality for a
  well-defined domain (affine indices)", "Optimize evaluation for the common patterns", "Rely on general, but more
  expensive solution when necessary!"; "Outcome: Data dependence analysis solved (no more papers)"; "Lesson: Leverage
  general Maths abstraction".
- Law: "Use memoization to remember the results of tests performed" (line 306; "of simple tests", line 375). "Apply a
  series of relatively simple tests (11.6.2) - Example 1: GCD: 2*i, 2*i+1; GCD for simultaneous equations - Example 2:
  Test if the ranges overlap" (lines 308-311). "Backed up by a more expensive algorithm" (line 313).
- Sizes: Maydan et al., PLDI 1991, pages 1-14 (lines 93-94); ILP called "A very expensive algorithm; most programs
  have simple indices" (line 98).
- Conditions: "In practice, we rarely need Fourier-Motzkin Elimination, and never have to split the problem" (lines
  393-394).
- Cannot do: the simple tests alone prove "independence but not dependence" (line 89).
- Depends on: P49-9, P49-11.
- Place: slides 8, 18, 21, 29, lines 84-108, 297-317, 369-394, 512-518.

## P49-11. Fourier-Motzkin elimination with branch on fractional solutions (X-325, t1-cs243)
- What it is: to test whether the system has a real solution, variables are eliminated one at a time; to eliminate
  x1, every expression is written as a lower or upper bound of x1 and a transitive constraint is formed for each pair
  of lower and upper bound. If no real solution remains there is no integer solution. If a real but not integer
  solution is found, heuristics look for an integer one, and two subproblems are created.
- Law: "Rewrite all expressions in terms of lower or upper bounds of x1 - Create a transitive constraint for each pair
  of lower and upper bounds" (lines 323-326); "L1(x2, ..., xn)  x1  U1 (x2, ..., xn)  L1(x2, ..., xn)   U1 (x2,
  ..., xn)" and the four pairs L1U1, L1U2, L2U1, L2U2 (lines 331-334); "If there is no real solution, then there is no
  integer solution" (line 317); "Create 2 subproblems if a real, but not integer, solution is found. For example, k =
  .5 is a solution, (no integer solutions) create two problems, by adding k  0 and k  1 respectively to original
  constraint." (lines 388-391).
- Sizes: worked example `FOR i = 1 to 5 / FOR j = i+1 to 5 / A[i,j] = f(A[i,i], A[i-1,j])`: write-write trivially no
  dependence; A[i,j] against A[i',i'] gives "1  0"; A[i,j] against A[i'-1,j'] gives "1  i; i  4 i  j -2; j  5",
  eliminating i gives "1  4; 1  j -2; j  5", "3  j; j  5", eliminating j gives "3  5" (lines 339-367; glyphs
  absent; the slide's "Quiz: is there a dependence?" is left as a quiz).
- Conditions: "rarely need" it in practice (line 393).
- Cannot do: a real solution does not prove an integer solution (lines 386-391).
- Depends on: P49-9.
- Place: slides 19-21, lines 313-394.

## P49-12. More parallelism through privatization, reduction and interprocedural analysis (X-325, t1-cs243)
- What it is: dependences on a temporary that is written before it is read in each iteration (scalar `t`, or array
  `t[j]`) are removed by giving each iteration its own copy (privatization); accumulations (`sum = sum + A[i]`,
  `sum[i] = sum[i] + B[i,j]`) are reductions; interprocedural analysis finds parallel loops across calls, using a call
  graph ("Node: Function, Edge: Caller to callee").
- Law: none stated beyond the examples (lines 415-434, 476-477).
- Sizes: 2D FFT example: "> 1000 lines of code", "Multiple levels of calls"; "Parallelizing innermost loops will slow
  down the program!"; "Outermost loop parallelized", "Requires interprocedural parallelization!" (lines 460-472).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P49-6.
- Place: slides 23-26, lines 395-479.

## P49-13. Performance limits: Amdahl's law, barrier and communication overhead, grain (X-325, t1-cs243)
- What it is: the speed-up of a parallelized program is limited by its unparallelized part (Amdahl's law), by
  synchronization overhead (DoAll loops end in barriers where processors wait for all iterations) and communication
  overhead (dependent data moved across processors), and by the grain chosen: fine-grain parallelism in innermost
  loops, coarse-grain in outermost loops.
- Law: "Amdahl's Law - Suppose 90% of a program is parallelized, what is the limit of the parallelism speed up?"
  (lines 440-443; no answer given in the text). "DoAll loops have "barriers"; processors wait for all iterations to
  finish." (lines 448-449). "Communication overhead: Movement of dependent data across processors" (lines 451-452).
- Sizes: 90% parallelized (line 442). Hardware slide: Blackwell Ultra, 20 SMs in each of 8 GPCs; each SM 128 CUDA
  cores, 4 Tensor Cores (D = A x B + D, size 256x16), 256 KB Tensor Memory; 15 PetaFLOPS dense NVFP4 (lines 15-39).
- Conditions: 2D FFT: innermost-loop parallelization slows the program (lines 465-466). "Quiz: Which is better?" on
  grain (line 456) is left as a quiz.
- Cannot do: none stated.
- Depends on: P49-6.
- Place: slides 2-3, 25-26, lines 12-39, 437-472.

## P49-14. Empirical process: implement the known techniques to find the missing ones (X-325, t1-cs243)
- What it is: the Stanford SUIF parallelizer "Implemented known techniques to discover missing techniques", found many
  affine indices and many inner loops that "ran slower if parallelized", identified what was needed and developed
  interprocedural array reduction and privatization; one missed dependence blocks a loop; unresolved dependences are
  put to users.
- Law: "A single missed dependence renders loop not parallelizable - E.g. a random number generator - Ask users for
  help on unresolved dependences" (lines 499-502).
- Sizes: Illinois (Kuck et al.) 1989, Perfect Club benchmark, hand-parallelized, "13 Fortran programs, 50,000 lines of
  code" (lines 484-486); SUIF (Lam et al.) 1995 (line 488); "Parallelized a huge loop not previously known to be
  parallel" (line 498).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P49-10, P49-12.
- Place: slide 28, lines 482-503.

# X-310: Brun, Holmes, Ernst, Notkin, "Proactive detection of collaboration conflicts" (ESEC/FSE 2011)

Plain copy `paper.txt`, 870 lines, read 1-870 (references 784-870 included). Two-column layout: the columns are
interleaved line by line, so a quoted passage may sit in alternate halves of consecutive lines. The paper writes the
clean relationships with an overline (TEXTUAL, BUILD and TEST with a bar); the plain copy loses the bar, so the barred
and unbarred names print alike (e.g. "TEST :" at line 178 is the barred one). Below the barred form is written
`TEXTUAL-bar`, `BUILD-bar`, `TEST-bar`; this is the reader's notation for the overline, decided from the definitions
at lines 172-186. Figures 4-6 (tables and histograms) are scrambled in the plain copy (lines 138-163, 218-250,
298-400); sizes below are taken from the prose where it states them, and from Figure 3 only where its rows are intact.

## P49-15. Speculative analysis over version-control operations (X-310, crystal)
- What it is: instead of guessing at possible conflicts, the tool performs the version-control operations a developer
  may perform next, in the background on clones: it merges the committed code of two developers, builds it and runs
  its tests, and reports the result. Merges that would succeed are not reported as conflicts; textually clean merges
  that fail to build or test are reported as conflicts.
- Law: "Speculative analysis [4] does not guess at possible conflicts. Instead, it speculatively performs the work and
  executes the VCS operations in the background on clones of the program: it actually merges George's and Ringo's
  committed code, builds it, and runs its tests." (lines 117-120). "pending conflicts -- including textual, build, and
  test -- are guaranteed to occur (unless a developer modifies a committed change)" (lines 806-810). "our notion of
  speculative VC relies instead on pre-computing [...] contingent information about VC operations before the
  programmer has even considered taking the associated speculative action" (lines 716-721).
- Sizes: none stated for the analysis itself (see P49-25 for the tool).
- Conditions: works from committed code only: "our approach assumes that when a developer commits code to the VCS,
  the de[veloper] decided to share that code" (lines 124-127, 68-70); "Crystal does not report conflicts until they
  have been committed to some repository" (lines 719-720). Lookahead is limited "to two rounds of version control
  operations: one developer performs one VC operation and then the other developer may or may not perform one"
  (lines 375-378). For large projects with long builds and test suites "Crystal will experience that latency" (lines
  552-555).
- Cannot do: delays reports "until a commit occurs, but commits tend to be frequent in a DVCS" (lines 722-724).
  Exploratory uncommitted edits are not seen (lines 720-722).
- Depends on: P49-16.
- Place: sections 1, 2, 7.2, 7.4, 9; lines 36-55, 117-127, 709-728, 716-721, 805-812.

## P49-16. Seven relationships between two repositories (X-310, crystal)
- What it is: a classification of the state of two repositories by what their changesets are and what happens if
  they are merged: SAME (same changesets), AHEAD (superset), BEHIND (inverse of AHEAD); and, for repositories that
  share an initial sequence then diverge: TEXTUAL (cannot be merged automatically by the VCS), BUILD (merges
  automatically but fails to build), TEST (merges and builds but fails its test suite), TEST-bar (merges, builds and
  passes). BUILD-bar and TEXTUAL-bar are defined "with the obvious meanings".
- Law: definitions at lines 118-137 and 172-182. "When build scripts and test suites are not available, we will
  distinguish only five relationships: SAME, AHEAD, BEHIND, TEXTUAL-bar, and TEXTUAL." (lines 183-186).
- Sizes: seven relationships (line 115); five without build and test (line 185).
- Conditions: "Higher-order conflicts, such as BUILD and TEST, are not considered by existing VCS systems" (lines
  188-189); "others naturally arise for other analyses; for example, consider when a test suite passes but a
  performance analysis or code style checker does not" (lines 190-192). Applicable to centralized and distributed
  VCSs; the paper presents DVCSs (lines 74-78). Simplifying assumptions: push and pull only with the master; commit
  only when all tests pass; the tool handles arbitrary pushes, pulls and commits (lines 106-111).
- Cannot do: none stated beyond the conditions.
- Depends on: none.
- Place: section 3, lines 72-192; Figure 2 lines 138-170.

## P49-17. Textual conflicts are the norm (RQ1) (X-310, crystal)
- What it is: a retrospective measurement over project histories of how often developers' copies were in conflict
  relationships when they merged, and how often an earlier merge would have conflicted.
- Law: "conflicts are the norm: for each subject system, there were no times when all pairs of developers were in
  consistent relationships (SAME, AHEAD, or BEHIND) with each other." (lines 190-193)
- Sizes: nine systems, 3.4 million lines of code, 550,000 development versions (lines 22-27; lines 745-747: "over
  550,000 development versions [...] spanning 3.4 million distinct (and a total of over 500 billion, over all
  versions) NCSL"). Figure 3 totals: 3,433 KNCSL, 298 developers, 138,549 changesets, 20,138 days; rows e.g. Git 267
  KNCSL, 27 devs, 20,785 changesets, 1,741 days; Samba 1,363 / 59 / 58,802 / 5,001 (lines 138-158); history ends
  Feb 13, 2010 (line 163). Selection: Git and the eight most active GitHub projects with at least 10 developers, at
  least 1000 changesets, not a Git copy of a CVS repository (lines 178-183). Of all merges "one in six, or 17%, had
  textual conflicts"; "The other 83%" had none (lines 197-203). Zimmermann's CVS figure: 23% to 47% of merges had
  textual conflicts (lines 172-174), "may be smaller [...] due to better merging algorithms in DVCSes" (lines
  199-200). Potential earlier merges: "On average, 19% of the potential merges would have resulted in a textual
  conflict", 81% clean (lines 213-216, 252-255).
- Conditions: Figure 5 computed for every commit at which developers who did eventually merge could have done so
  earlier (lines 213-215).
- Cannot do: see P49-28 (construct and external threats).
- Depends on: P49-16.
- Place: section 4.1, lines 185-255; Figures 3-5.

## P49-18. Higher-order conflicts hidden in clean merges (X-310, crystal)
- What it is: textually clean merges are not always safe; build and test failures after an automatic merge are
  conflicts the VCS does not report. Measured by computing the relationships at each merge, using the project's
  build system and test suite.
- Law: "The 266 textual conflicts reported by the version control system only represent 67% of all conflicts. Stated
  another way, 33% of the 399 merges that the version control system reported as being a clean merge, actually were a
  build or test conflict." (lines 273-276)
- Sizes: 5,355 merges in Git, Perl5 and Voldemort (lines 264-265); "76% of merges completed cleanly, 16% of merges
  resulted in a textual conflict (TEXTUAL), 1% of merges resulted in a build failure (BUILD), and 6% of merges
  resulted in a test failure (TEST)" (lines 269-273). Overall "17% of merge operations required human assistance to
  resolve a textual conflict" (lines 259-260).
- Conditions: only the three systems with a non-trivial test suite that could be run (lines 246-250, 265-267).
- Cannot do: the other six systems were measured for TEXTUAL and TEXTUAL-bar only (lines 246-250).
- Depends on: P49-15, P49-16.
- Place: section 4.2, lines 257-283; Figure 4 caption lines 244-250.

## P49-19. Persistence of conflict and of clean-merge relationships (RQ2) (X-310, crystal)
- What it is: the lifespan of a relationship, from the changeset that introduced it to the changeset that resolved
  it; the longer a relationship persists, "the more opportunities it has to change into a more severe relationship"
  (lines 290-292).
- Law: lifespan = first changeset introducing the relationship to the changeset resolving it (lines 294-296, 265-267).
- Sizes: TEXTUAL "persisted for 9.8 days and involved 23.2 changesets -- 11.6 per developer -- (with median values of
  1.6 days and 3 changesets)"; worst case MaNGOS 334 days and 676 changesets by one developer (lines 252-258).
  TEXTUAL-bar "persisted for 11 days and spanned 23 changesets -- 11.5 per developer -- (with median values of 1.9
  days and 3 changesets)"; worst cases Voldemort 138 days, Gallery3 232 changesets "while each of the possible merges
  along the way would have been textually clean and fully automated" (lines 269-279). Histograms: "eight-bucket
  geometric-progression histograms" (lines 369-371).
- Conditions: conflicts between changesets never merged in the history were omitted (lines 296-297, 247); only four
  systems (Gallery3, Insoshi, MaNGOS, Voldemort) "Due to the sheer volume of the data and computation" (lines
  247-250).
- Cannot do: the histories do not record when developers found out or began resolving (P49-28).
- Depends on: P49-16.
- Place: section 4.3, lines 285-297, 247-279; Figure 6 lines 298-371.

## P49-20. Clean merges escalate into conflicts (RQ3) (X-310, crystal)
- What it is: every conflict relationship develops from a state in which a second developer changes code without
  having incorporated a first developer's work; the measurement traces from which relationship each conflict arose.
- Law: "of all conflict relationships (TEXTUAL, BUILD, and TEST), 93% developed from a TEST-bar relationship; the
  other 7% of conflict relationships developed from a BEHIND relationship." (lines 293-296). "Every TEXTUAL
  relationship could have been prevented by earlier incorporation of others' changes." (lines 375-376)
- Sizes: 93% and 7% (above); "20% of TEST-bar relationships devolved into a conflict. The remaining 80% of TEST-bar
  relationships were merged successfully" (lines 385-390).
- Conditions: some BUILD and TEST relationships could also be prevented; the others "would at least be discovered
  locally and immediately, and would never be committed" (lines 378-383).
- Cannot do: "they do not record information that would allow us to determine how often a BEHIND relationship
  devolves into a conflict. We suspect that BEHIND relationships are also risky." (lines 402-408)
- Depends on: P49-16, P49-19.
- Place: section 4.4, lines 281-408.

## P49-21. Systematic exploration of the advice space from a global view (X-310, crystal)
- What it is: to find what information reduces the frequency and duration of conflicts (RQ4), the authors analysed a
  hypothetical global view of all version-control information in all repositories: (1) enumerate all possible
  situations, (2) determine from the global view the best course of action for the team, (3) identify what
  information that decision depended on, (4) classify the advice.
- Law: the four steps, lines 426-434.
- Sizes: "all situations with three developers, using the third developer to represent arbitrary other developers
  and repository hierarchies" (lines 438-441); lookahead two rounds of VC operations (lines 375-378).
- Conditions: the feedback from users "drove us to systematically explore the complete space" (lines 612-613).
- Cannot do: none stated.
- Depends on: P49-16, P49-22, P49-23, P49-24.
- Place: section 5 opening, lines 410-441, 375-389.

## P49-22. Five local states, classified by first match (X-310, crystal)
- What it is: a developer's repository is in one of: uncommitted, in conflict (two heads not automatically mergeable),
  build failure, test failure, OK. The states are not mutually exclusive; the paper classifies a state "as the first
  one in the list that holds". The local state limits which operations apply.
- Law: list, lines 406-424; "classifies each developer's state as the first one in the list that holds. This is all
  the information about state that is needed to provide the generally best advice to the team." (lines 432-435).
  "If A's state is "uncommitted", then the "update" operation cannot be applied. If A's state is not "uncommitted",
  then the "commit" operation is inapplicable. If A's state is "in conflict", then all operations except "merge" are
  discouraged. [...] If A's state is not "in conflict", then the "merge" operation is inapplicable. The "build
  failure" and "test failure" states do not limit the possible actions -- VCSes are as yet unaware of such local
  states" (lines 494-506).
- Sizes: five states (line 406).
- Conditions: "these states obscure some information", e.g. whether the working copy is updated to all changesets;
  the list omits a repository with two heads that can be merged automatically (lines 428-431).
- Cannot do: as in the conditions; "Our approach and tools can handle such situations" (line 432).
- Depends on: none.
- Place: section 5.1, lines 404-435; section 5.2, lines 491-506.

## P49-23. Actions per relationship and their consequences (X-310, crystal)
- What it is: the relationship and the local states fix the possible actions and their results: SAME nothing to do;
  AHEAD may push (then SAME); BEHIND may pull (then SAME); TEXTUAL may pull (then "in conflict") or push (B "in
  conflict"); BUILD may pull and merge ("build failure") or push (B "build failure"); TEST likewise with "test
  failure"; TEST-bar may pull and merge (then AHEAD) or push (B merges cleanly).
- Law: list, lines 449-468. Same action, different consequence: clean pull in BEHIND gives SAME, in TEST-bar gives
  AHEAD (lines 469-481); side effects: "incorporating B's changes into A may put A and another repository C into a
  TEXTUAL relationship" (lines 483-485).
- Sizes: none stated.
- Conditions: "The consequences of applying available actions can be tricky to understand and remember" (line 469).
- Cannot do: none stated.
- Depends on: P49-16, P49-22.
- Place: section 5.2, lines 442-506.

## P49-24. Five kinds of guidance: Committer, When, Consequences, Capable, Ease (X-310, crystal)
- What it is: information about how an action would affect state and relationships. Committer (who made the relevant
  changes, which may differ from the repository's owner because changes are pulled through others); When (can the
  action be done now or must it wait, e.g. until the other pushes); Consequences (will an action, perhaps on another
  repository, change the relationship); Capable (who can perform the action that changes it: if Ringo has pushed,
  George must resolve; if George has pushed, he no longer can; if neither, either); Ease (has someone made changes,
  not yet pushed, that would resolve the conflict, so that waiting for their push is better).
- Law: definitions and examples, lines 523-535 and 442-489 (columns interleaved). Effects claimed: Committer "reducing
  the time required to resolve it [6]"; When and Capable "eliminating the overhead of manually figuring out if an
  action can be performed now"; Consequences "a peek into the future, also limiting undoing and redoing of work";
  Ease "if someone else may have an easier time resolving a conflict" (lines 505-535).
- Sizes: five types; one concerns the relationship (Committer), four the action (lines 523-526).
- Conditions: assumes "developers perform actions in a tree hierarchy, pushing only to and pulling only from a
  parent"; only two developers sharing a common parent, "because in all other cases, the developers' relationship is
  dependent on actions by others" (lines 514-521).
- Cannot do: relationships between developers without a common parent are outside (lines 518-521).
- Depends on: P49-22, P49-23.
- Place: section 5.3, lines 508-535 with lines 442-506.

## P49-25. Higher-order conflict cases and what earlier notice would have allowed (X-310, crystal)
- What it is: two Voldemort cases. Malformed non-code resource: a textually successful merge broke a test because the
  merge invalidated `cluster.xml`; earlier notice would have allowed "sequentializing the changes to cluster.xml
  and/or [...] earlier testing of the merged version". Missing type: a merge without textual conflict failed to build
  with four compilation errors; with notice the developer "may have chosen to do the merges in an alternate order, or
  manually".
- Law: "Early identification of higher-order conflicts between developers reduces -- or at the least is highly
  unlikely to increase -- the time to resolve a conflict." (lines 539-541)
- Sizes: case 1, 10 October 2009, branches 50b74 and 00c35; 00c35 edited 17 times, last changeset eight minutes
  before the merge; 50b74 not edited for 48 days; patch 63,413 lines (lines 544-559). Case 2, 9 November 2009,
  branches c77a4 (edited three times) and 7f776 (11 times), both modified within four days of the merge; four
  compilation errors; resolved by merging a further branch 68e3b (lines 561-575).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P49-15.
- Place: section 5.4, lines 537-575.

## P49-26. Delivering the advice: severity at a glance, detail on demand (X-310, crystal)
- What it is: the tool conveys information "without overwhelming or distracting the developer": a main window
  summarising all projects and relationships for scanning; no window ever opened asynchronously; detail hidden until
  asked for; icons by colour and shape in stable locations; a system-tray icon showing the most severe state over all
  tracked repositories; mouse-over tooltips with the action and the Committer, Consequences and Ease guidance. Colour
  = severity: green needs no merging, yellow merges automatically, red needs manual merging. Solid icon = the
  developer can affect the relationship now (When and Capable combined); hollow = cannot; solid but unsaturated =
  "might".
- Law: lines 584-600 and 605-624.
- Sizes: seven relationship icons (Figure 8, lines 601-609). Example windows: "Let it be" four collaborators,
  "Handle with care" five (lines 569-574).
- Conditions: scalability by letting developers select the relationships of interest; information is provided even
  about developers not using the tool; "Advantages accrue when more members of a team use Crystal, but this is not
  necessary" (lines 539-548). Developers can select a subset of the tests to execute for large projects with
  extensive test suites (lines 550-552).
- Cannot do: long builds and test suites delay the report, though "it would still identify relevant information
  sooner than other existing methods" (lines 552-555).
- Depends on: P49-15, P49-24.
- Place: section 6 and 6.1, lines 577-660.

## P49-27. Comparison with awareness tools and continuous tools (X-310, crystal)
- What it is: awareness tools report where teammates are working (risking false positives when a change does not
  affect the other, or was exploratory, lines 95-106); Palantir shows which developers change which artifacts by how
  much; FASTDash a spatial view of files being edited; Syde flags conflicting AST changes ("yellow", "red" once one
  user committed; examines files every save); CollabVS flags editing an element that depends on an element edited but
  not checked in; Safe-commit "does the deepest program dependence analysis, identifying changes that are guaranteed
  not to cause tests to fail" (lines 677-707). Continuous compilation and continuous testing run work in the
  background after edits; "These continuous approaches are reactive, albeit very fast" (lines 686-716).
- Law: four reasons for fewer false positives and negatives: "First, our approach computes actual pending conflicts
  rather than estimating potential ones"; "Second, Crystal does not report conflicts until they have been committed";
  "Third, [...] aids developers in performing safe merges earlier"; "Fourth, [...] multiple levels of conflicts --
  textual, build, and test" (lines 709-728). Related finding cited: "The number of defects rises as the amount of
  parallel work increases [23]" (lines 647-648); developers "eschew parallel work to avoid having to resolve
  conflicts [...] or rush their work into the trunk" (lines 651-653). Mining: Ball et al. coupling "based on the
  probability that two classes are modified together" (lines 732-737).
- Sizes: none stated.
- Conditions: "Such awareness can be a distraction unless a conflict is imminent" (lines 672-673).
- Cannot do: none stated.
- Depends on: P49-15.
- Place: sections 2, 7.1-7.4, lines 95-106, 638-721, 730-741.

## P49-28. Tool size, use, and the paper's own limits (X-310, crystal)
- What it is: the tool's size and early use, and the threats the paper names.
- Law: none stated.
- Sizes: Crystal "5,200 NCSL of Java", tested on Windows, Mac OS X and Linux; needs read access to collaborators'
  repositories (lines 664-668); used since early July 2010; one co-author monitors "49 clones of 10 projects belonging
  to eight actively working collaborators" (lines 601-603); 50 DVCS users surveyed before building (lines 629-634);
  works with Mercurial (line 559). Case of redundant work: a fix already pushed "six days earlier" (lines 796-802).
- Conditions: construct threat: histories do not record "(1) when or how the developers found out about the
  relationship, (2) when the developers began trying to resolve the relationship, and (3) had the developers known
  about the relationship earlier, would they have done anything differently?"; nothing is recorded for pulls from
  BEHIND or pushes from AHEAD (lines 730-741). Internal: DVCS histories stand for CVCS practice; "the effect of the VCS
  on developer behavior is not established" (lines 742-756). External: nine open-source systems "may not be
  characteristic of other systems" (lines 758-766). Usability: Crystal "might also harm productivity by distracting
  developers or leading them to premature integration"; a developer may quit it while "heads-down" (lines 768-781).
- Cannot do: "Our evaluation of Crystal is preliminary and qualitative; future work should evaluate it via both
  qualitative and quantitative user studies." (lines 763-766; also 563-565). "Crystal, indeed, may well not be
  appropriate for all classes of developers." (lines 788-789)
- Depends on: P49-15, P49-26.
- Place: sections 6.2, 8, 9, lines 601-636, 662-668, 723-802.

# X-313: Mokhov, Mitchell, Peyton Jones, "Build systems a la carte: Theory and practice" (JFP 30, e11, 2020)

Plain copy `paper.txt`, 2702 lines. Read in order; entries are written in parts as the reading went (sections 1-5.3
first, lines 1-1349; then the rest). Haskell code is quoted as the plain copy has it; some code blocks are broken by
the layout (e.g. lines 635-643) and some symbols (arrows, set signs, the "not equal" sign) are lost.

## P49-29. The build abstraction: store, task description, build (X-313, bsac)
- What it is: any build system brings up to date a store mapping keys to values (files to contents; cells to values).
  Values are inputs (given by the user), outputs (end products) or intermediates. The store also holds persistent
  build information, "its "memory"". A task description says how to compute the new value for one key from the
  up-to-date values of its dependencies. A build system takes a task description, a target key and a store and
  returns a store in which the target and all its dependencies are up to date. A task gets a callback `fetch` to
  find the values of the keys it depends on, and "is completely isolated from the world of compilers, calc chains,
  file systems, caches".
- Law: `newtype Task c k v = Task (forall f. c f => (k -> f v) -> f v)`; `type Tasks c k v = k -> Maybe (Task c k v)`
  (input keys map to Nothing) (lines 444-449); `type Build c i k v = Tasks c k v -> k -> Store i k v -> Store i k v`
  (line 498). The memoryless `busy` build system (lines 509-518) recursively runs `fetch`, storing each result.
- Sizes: `busy` example: A1 = 10, other cells 20, B1 = 30, B2 = 60; wrong order would give 40 (lines 540-549).
- Conditions: `busy` "terminates with a correct result" given an acyclic task description but "is not a minimal build
  system": having no memory (i = ()) it recomputes keys with several dependents again and again (lines 530-533); a
  set of processed keys removes repeats within one build, but "To save work between builds, it is necessary to store
  some build information i persistently" (lines 553-562). "Many build systems use hashes of values as compact
  summaries with a fast equality check." (lines 414-415)
- Cannot do: the paper "steer[s] clear of many engineering aspects of real build systems", discussed in section 8
  (lines 85-87).
- Depends on: none.
- Place: sections 3.1-3.3, lines 394-562.

## P49-30. Minimality (X-313, bsac)
- What it is: the property "essential for build systems; indeed, it is their raison d'etre": execute each task at
  most once per build, and only if it transitively depends on a changed input. MAKE reaches it by file modification
  times plus executing the task graph in topological order.
- Law: "Definition (Minimality). A build system is minimal if it executes tasks at most once per build, and only if
  they transitively depend on inputs that changed since the previous build." (lines 164-165). "if the dependency
  graph is acyclic, then each task needs to be executed at most once" (lines 146-147). "The only way to achieve the
  "at most once" requirement while producing a correct build result [...] is to build all keys in an order that
  respects their dependencies." (lines 960-963)
- Sizes: makefile example, three tasks util.o, main.o, main.exe; a change to util.h forces a full rebuild, a change to
  main.c a partial one (lines 126-146). MAKE "developed more than 40 years ago" (line 122).
- Conditions: MAKE is minimal "only under the assumption that you do not" alter a file's modification time without
  changing it, e.g. with `touch` (footnote 5, lines 211-213). "Cyclic task dependencies are typically not allowed"
  (lines 147-149).
- Cannot do: "Dynamic dependencies complicate minimality" (line 225); see P49-37.
- Depends on: P49-29.
- Place: sections 2.1, 4, lines 120-174, 960-963.

## P49-31. Correctness: inputs untouched, every non-input consistent with its task (X-313, bsac)
- What it is: a build is correct when the target and all its dependencies are up to date, meaning recomputing each
  key from the task description and the final store gives the stored value; inputs must not be corrupted.
- Law: with I the input keys and O the non-input keys reachable from the target: "for all input keys k in I: getValue
  k result == getValue k store" and "for all non-input keys k in O [...] getValue k result == compute task result."
  "A build system is correct if it produces a correct result for any tasks, key, and store." (lines 705-727).
  `compute task store = runIdentity (run task fetch)` with `fetch k = Identity (getValue k store)` (lines 679-684).
- Sizes: none stated.
- Conditions: "All build systems discussed in this paper are correct only under the assumption that the given task
  description is acyclic"; `busy` "will loop indefinitely given a cyclic tasks" (lines 729-733). The definition
  "needs to be adjusted" for non-deterministic tasks and shallow cloud builds (lines 735-737; see later entries).
- Cannot do: cycles (above).
- Depends on: P49-29.
- Place: section 3.6, lines 668-737.

## P49-32. Tasks classified by the effects they may use (X-313, bsac)
- What it is: the constraint `c` on the task's computation context classifies task descriptions: Functor (a linear
  chain of dependencies, e.g. Docker layers, Collatz), Applicative (dependencies static, known from the formula
  without computing it), Selective (conditionals; dependencies over-approximated statically, models DUNE), Monad
  (dynamic dependencies: which cell is read depends on another cell's value, e.g. INDIRECT, Ackermann), MonadFail
  (tasks that may fail, e.g. division by zero), MonadPlus/MonadRandom (non-determinism), MonadState i (read and write
  access to the persistent build information, used for cloud caches). Task is polymorphic in `f` so that one task
  description can be run by many build systems, each with its own `f`.
- Law: list, lines 587-620. "Functorial tasks correspond to computations with a linear dependency chain" (line 896);
  "we statically know that a Task Functor has exactly one dependency" (lines 907-911).
- Sizes: Fibonacci (Applicative, `dependencies (fibonacci 5) = [4,3]`, lines 837-852); Ackermann needs Monad
  ("cannot be expressed as an applicative task, because it needs to perform an intermediate recursive call to
  determine the value of one of its dependencies", lines 854-876); cloud Ackermann with a `Map (Integer, Integer)
  Integer` cache: "you do not want to recompute A(4, 2) = 2^65,536 - 3 unnecessarily; all of its 19,729 decimal digits"
  (lines 919-950; the exponent is flattened in the plain copy as "265,536").
- Conditions: `busy` on a Functor task builds each key at most once, "partially fulfilling the minimality
  requirement" but "has no mechanism to decide which input keys changed" (lines 599-602). "For minimal build systems,
  however, dynamic dependencies, and hence monadic tasks, are much more challenging" (lines 660-663).
- Cannot do: "one can statically determine the sets of possible dependencies of the formulae IF(...) but this cannot
  be done in general" (lines 647-649).
- Depends on: P49-29.
- Place: sections 3.4, 3.5, 3.8, lines 564-663, 827-951.

## P49-33. Static dependencies extracted by running the task in another context; dynamic ones tracked during a run (X-313, bsac)
- What it is: an applicative task's dependencies are found "without doing any of the actual work" by running it with
  `f = Const [k]`, whose fetch records the key and returns no value. A monadic task's dependencies cannot be found
  this way (Const has no Monad instance); it must be run on a store with concrete values, recording each key/value
  pair fetched.
- Law: `dependencies task = getConst $ run task (\k -> Const [k])` (lines 748-749); `track :: Monad m => Task Monad k
  v -> (k -> m v) -> m (v, [(k, v)])` via WriterT, `trackingFetch k = do v <- lift (fetch k); tell [(k, v)]; return v`
  (lines 791-796); for Functor, `dependency task = getConst (run task Const)` (lines 910-911).
- Sizes: `dependencies (sprsh1 "B1") = ["A1","A2"]`, `"B2"` gives `["B1"]` (lines 759-763); tracking sprsh2 B1 with
  C1 = 1 gives `(10,[("C1",1),("B2",10)])`, with C1 = 2 gives `(20,[("C1",2),("A2",20)])` (lines 809-818).
- Conditions: static extraction only for Applicative (and Functor) tasks (lines 777-781).
- Cannot do: "This cannot be done statically" for monadic tasks (line 779).
- Depends on: P49-32.
- Place: sections 3.7, 3.8, lines 739-822, 906-911.

## P49-34. Scheduler and rebuilder are separable and orthogonal (X-313, bsac)
- What it is: a build system splits into the part that schedules tasks in dependency order (the scheduler) and the
  part that decides whether a key must be rebuilt (the rebuilder). The two choices are "typically deeply wired into
  any build system" but "turn out to be orthogonal, which leads us to a new classification of the design space".
- Law: lines 61-64 and 965-968; "A build system can be split into a scheduler [...] and a rebuilder. Suppose the
  scheduler decides that a key should be brought up to date. The next question is: does any work need to be done, or
  is the key already up to date? Or, in a cloud build system, do we have a cached copy of the value we need?" (lines
  1077-1080). Table 1 (lines 346-363): MAKE file modification times, topological, static, minimal yes, cutoff no,
  cloud no; EXCEL dirty cells and calc chain, restarting, dynamic, no, no, no; SHAKE previous dependency graph,
  suspending, dynamic, yes, yes, no; BAZEL cloud cache and command history, restarting, dynamic (user rules cannot),
  no, yes, yes (columns interleaved in the plain copy; assignment by the prose of lines 375-386 and sections 2.1-2.4).
- Sizes: three schedulers (line 970), four fundamental rebuilders "each with a number of tweaks and variations"
  (lines 1083-1085).
- Conditions: none stated here.
- Cannot do: none stated here.
- Depends on: P49-29.
- Place: sections 1, 2.5, 4, 5, lines 57-84, 346-392, 953-972, 1075-1085.

## P49-35. Topological scheduler (X-313, bsac)
- What it is: precompute a linear order that satisfies dependencies (find the acyclic graph of the target's
  dependencies, then a topological order) and execute the required tasks in that order.
- Law: lines 976-980. Advantage: "simplicity"; "any missing keys or dependency cycles can be detected from the graph
  and reported to the user before any work has commenced" (lines 989-991).
- Sizes: example order main.o, util.o, main.exe (lines 982-987).
- Conditions: needs the dependencies of each task in advance, so only Applicative tasks: "ruling out dynamic
  dependencies" (lines 993-1000).
- Cannot do: dynamic dependencies (above).
- Depends on: P49-33, P49-34.
- Place: section 4.1, lines 974-1000.

## P49-36. Restarting scheduler, with the calc chain as a remembered order (X-313, bsac)
- What it is: build tasks in an arbitrary order; if a task fetches an out-of-date key, abort it, build the dependency,
  and later restart the task from scratch. EXCEL keeps the discovered order (the calc chain) and starts the next build
  from it, so that when a change does not alter dependencies there are no aborts; BAZEL keeps the most recent
  dependency information from which it computes an order, and may still abort if a new dependency is out of date.
- Law: EXCEL: "if computing a cell C requires the value of a cell D that has not yet been computed, EXCEL aborts
  computation of C, moves D before C in the calc chain, and resumes the build starting with D" (lines 199-203);
  "build always succeeds regardless of the initial calc chain (barring truly circular dependencies); the calc chain is
  just an optimisation" (lines 206-208). General form, lines 1004-1012.
- Sizes: example sequence main.exe (abort), main.o, util.o, main.exe (restart) (lines 1009-1012); "to reduce the
  number of aborts (often to zero)" (line 1025).
- Conditions: "it requires a technical mechanism to abort a task [...] leads to engineering concerns in the real
  world"; "it is not minimal in the sense that a task may start, do some meaningful work, and then abort, repeating
  that same work when restarted" (lines 1019-1023). BAZEL "is not minimal in the sense that it may restart a task
  multiple times"; "in practice, the cost of duplicate work due to the use of a restarting scheduler may often be just
  a small fraction of the overall build cost" (lines 336-339).
- Cannot do: minimality (above).
- Depends on: P49-34.
- Place: sections 2.2, 2.4, 4.2, lines 198-209, 332-339, 1002-1030.

## P49-37. Suspending scheduler (X-313, bsac)
- What it is: build dependencies when they are requested, suspending the running task until they are up to date, then
  resuming it. With a suitable rebuilder this gives a minimal build system with dynamic dependencies.
- Law: lines 1034-1048 (main.exe suspended, main.o, main.exe resumed and suspended, util.o, main.exe completed);
  "This scheduler (when combined with a suitable rebuilder) provides a minimal build system that supports dynamic
  dependencies." (lines 1053-1054)
- Sizes: none stated.
- Conditions: building several dependencies in parallel "requires a more explicit task suspension and resumption",
  by blocking threads or processes ("relatively easy, but can require significant resources, especially if a large
  number of tasks are suspended"; feasible with cheap green threads; SHAKE's original approach) or by
  continuation-passing style ("efficient, but requires the build script to be architected to allow capturing
  continuations"; SHAKE's current approach) (lines 1055-1068). "While a suspending scheduler is theoretically
  optimal, in practice, it is better than a restarting scheduler only if the cost of avoided duplicate work outweighs
  the cost of suspending tasks." (lines 1070-1073)
- Cannot do: none stated beyond the conditions.
- Depends on: P49-34.
- Place: sections 2.3, 4.3, lines 279-288, 1032-1073.

## P49-38. Early cutoff (X-313, bsac)
- What it is: when a task is executed and its result is unchanged from the previous build, the tasks that depend on
  it need not be executed, so the build stops early.
- Law: "When it executes a task and the result is unchanged from the previous build, it is unnecessary to execute the
  dependent tasks" (lines 290-292). Fig. 3: a comment added to main.c; rebuild stops after main.o is found unchanged
  (lines 251-253).
- Sizes: Collatz: c8 from c0 = 6 is 6, 3, 10, 5, 16, 8, 4, 2, 1; from c0 = 40 it is 40, 20, 10, 5, ...; "We can
  therefore stop the recomputation after just two steps, since c2 = 10 has not changed." (lines 896-904)
- Conditions: SHAKE and BAZEL support it, MAKE and EXCEL do not (lines 292-294; reason in P49-39). All traces except
  deep traces support it (lines 1186-1188).
- Cannot do: see P49-39 for dirty bits.
- Depends on: a rebuilder that can mark a key clean after an unchanged result (P49-39).
- Place: sections 2.3, 3.8, lines 290-294, 896-904.

## P49-39. Dirty-bit rebuilder (X-313, bsac)
- What it is: one persistent bit per key: after a build all are clean; changes between builds mark keys dirty; a key
  whose transitive dependencies are all clean is not rebuilt. EXCEL marks the modified cell and, transitively, all
  cells depending on it, using a static over-approximation of dependencies; MAKE uses file times as a dirty bit set
  when a file is older than its dependencies.
- Law: lines 1089-1094. EXCEL over-approximation: dirty "(i) if its formula statically refers to a dirty cell, or (ii)
  if the formula calls a volatile function like INDIRECT", and IF follows both branches; "it is safe for it to make
  more cells dirty than necessary, but not vice versa" (lines 1103-1108; also lines 225-230 with "(iii) the formula
  itself has changed"). Minimal with early cutoff: "start with all inputs that have changed marked dirty, then a key
  must be rebuilt if any of its direct dependencies are dirty, marking the key dirty only if the result has changed.
  At the end of the build, all dirty bits must be cleared." (lines 1131-1134)
- Sizes: one bit per key (line 1089).
- Conditions: early cutoff is "difficult" for EXCEL because dependents are already marked dirty, and for MAKE
  "impossible to mark a file clean and at the same time not mark the files that depend on it dirty"; MAKE can
  approximate it by not modifying the result, "but then it will be rebuilt in every subsequent build" (lines
  1118-1125). MAKE needs timestamps that only go forward, "which can be violated by backup software" (lines
  1115-1116). The minimal early-cutoff variant "only works if all targets are rebuilt each time"; successive
  execution numbers avoid resetting, leading to verifying step traces (lines 1135-1139).
- Cannot do: "useful to reduce memory consumption [...] However [...] in constrained environments where a dirty bit is
  chosen, it is often done as part of a series of compromises" (lines 1127-1129).
- Depends on: P49-34.
- Place: section 5.1, lines 1087-1139; section 2.2, lines 225-237.

## P49-40. Verifying traces (X-313, bsac)
- What it is: record, for each built key, the hash of its value and the hashes of the dependencies used; next time,
  if all dependencies still have the recorded hashes, skip the key, else rebuild and record a new trace. Supports
  dynamic dependencies, minimality and early cutoff.
- Law: `recordVT :: k -> Hash v -> [(k, Hash v)] -> VT k v -> VT k v`; `verifyVT :: (Monad m, Eq k, Eq v) => k -> Hash
  v -> (k -> m (Hash v)) -> VT k v -> m Bool` (lines 1159-1162). `data Trace k v a = Trace { key :: k, depends ::
  [(k, Hash v)], result :: a }` (lines 1197-1201). For monadic tasks the dependencies "are only recorded from previous
  executions stored in VT"; two traces for one key "will both request the same dependency first, since Task Monad is
  deterministic" and may diverge after (lines 1178-1183). "for suspending schedulers [...] in many cases, the actual
  build steps are performed as a consequence of checking if a key needs rebuilding!" (lines 1183-1184)
- Sizes: example util.o at hash 8 depended on util.c at hash 7 and util.h at hash 2 (lines 1146-1150).
- Conditions: the trace is the persistent "memory", so "it is helpful for it to be of modest size" (lines 1164-1166).
  Optimisations: Applicative systems can omit dependency keys (lines 1209-1211); one Trace per key, `Map k (Trace k v
  (Hash v))`, has "only very minor benefit" lost: if dependencies change and change back with an unchanged value, the
  key is rebuilt where the full history would skip it; but the number of traces is bounded "by the number of distinct
  keys, regardless of how many builds are executed" (lines 1213-1221).
- Cannot do: as in the one-trace condition.
- Depends on: P49-34, P49-33.
- Place: section 5.2, 5.2.1, lines 1141-1221.

## P49-41. Verifying step traces (X-313, bsac)
- What it is: SHAKE's form: instead of a hash per dependency, store for each key its result hash, the time it was last
  built, the time its result last changed, and its dependency keys. A key is up to date unless some dependency changed
  after the key was built.
- Law: `data StepTrace k v = StepTrace { key :: k, result :: Hash v, built :: Time, changed :: Time, depends :: [k] }`
  (lines 1232-1240). verifyVT: find the latest trace for k (none: False); if h differs from result: False; "For each
  key d in depends: Make sure d is up to date, suspending the current task if needed; If d's latest changed time is
  greater than k's built time, return False"; else True (lines 1248-1258). "A variant with only one Time field would
  lose early cutoff and indeed corresponds quite closely to MAKE." (lines 1260-1261). The time "only needs to record
  which execution of the build is running [...] monotonically increasing between runs" (lines 1262-1264).
- Sizes: "A typical cryptographic hash takes up 32 bytes, while a key (in SHAKE) is an Int taking only 4 bytes";
  for applicative tasks "the size of a StepTrace O(1) instead of O(n), where n is the number of dependencies" (lines
  1274-1279). Fig. 7 example: full build at time 1; util.c changed, util.o rebuilt at 2; util.c changed back, main.exe
  rebuilt under step traces but not under verifying traces; main.exe changed stays 1 (lines 1282-1289).
- Conditions: SHAKE allows arbitrarily large values and custom equality, so "Hash v is not a valid encoding" there
  (lines 1276-1278). "Other than when building subsets of the targets, we are unaware of any other situation where
  verifying step traces are less powerful." (lines 1290-1291)
- Cannot do: the change-and-change-back case above.
- Depends on: P49-40, P49-37.
- Place: section 5.2.2, lines 1223-1291.

## P49-42. Constructive traces: stored results, reusable across users (X-313, bsac)
- What it is: like a verifying trace but storing the resulting value; many traces per key can be kept and shared with
  other users, giving cloud builds. Three cases: no possible value, rebuild; current value matches one, skip;
  otherwise copy a possible value into the store without building.
- Law: `recordCT :: k -> v -> [(k, Hash v)] -> CT k v -> CT k v`; `constructCT :: (Monad m, Eq k, Eq v) => k -> (k ->
  m (Hash v)) -> CT k v -> m [v]` (lines 1302-1305); the three cases, lines 1317-1326. Applicative systems "can index
  directly from the key and the hashes of its dependencies to the resulting value, for example, using a Map (k, [Hash
  v]) v"; with traces on a central server "the client can compute the key and the hashes of its dependencies locally
  and then make a single call to the server to retrieve the result" (lines 1328-1333).
- Sizes: none stated.
- Conditions: more than one possible value "because some build tools are non-deterministic" (lines 1313-1315). "In
  practice, many cloud build systems store hashes of values in the trace store [...] and have a separate
  content-addressable cache" (lines 1335-1337).
- Cannot do: none stated here.
- Depends on: P49-40.
- Place: section 5.3, lines 1293-1337.

## P49-43. Cloud build: content-addressable cache, memo table, shallow builds (X-313, bsac)
- What it is: in large teams members execute the same tasks; a cloud build system shares results among them and
  supports shallow builds that materialise only end products locally. BAZEL keeps a content-addressable cache (hash
  of content to content) and a memo table of all executed commands with input and output hashes; the memo table
  predicts the result hash from the dependency hashes, bypassing execution, and the cache gives the content.
- Law: lines 365-370. Example, Fig. 4: sources with hashes 1, 2, 3; util.o 4, main.o 5, main.exe 6 found in history and
  main.exe downloaded (it "must be materialised, because it is the end build product"); util.c changed to hash 7; no
  entry, so util.o built (hash 8), main.o downloaded, main.exe linked, results uploaded (lines 316-330).
- Sizes: hashes as above.
- Conditions: "old entries are regularly evicted from the cloud storage" (footnote 6, line 341). As of writing BAZEL
  user-defined rules cannot have dynamic dependencies (lines 332-335, 363). In Tasks terms, sharing goes through
  `Tasks (MonadState s)` with get and modify on a cache (lines 913-920).
- Cannot do: none stated here.
- Depends on: P49-42.
- Place: sections 2.4, 3.8, lines 301-371, 913-951.

## P49-44. Deep constructive traces (X-313, bsac)
- What it is: a constructive trace verifies a key through its immediate dependencies, which must first be brought up
  to date, so verification time grows with the number of transitive dependencies. A deep constructive trace records
  only the hashes of the terminal input keys and decides from them alone; this gives shallow builds.
- Law: main.exe: a constructive trace looks at util.o and main.o; a deep one at util.c, util.h and main.c (lines
  1349-1351). Generalisation: "the technique also works if we skip any number of dependency levels (say n levels).
  The input-only approach is the special case of n = [infinity], and constructive traces are the special case of n =
  1. By picking values of n in between we would regain some early cutoff, at the cost of losing such simple shallow
  builds, while still requiring determinism." (lines 1365-1387; the infinity sign is lost in the plain copy). Under
  determinism "one needs just a single cloud lookup for obtaining the value of the target key from the hash of its
  terminal inputs", and intermediates "can therefore be requested in a single batch query" (lines 2059-2065).
- Sizes: n levels as above.
- Conditions: "Tasks must be deterministic: If the tasks are not deterministic then it is possible to violate
  correctness"; "No early cutoff [...] since the results of intermediate computations are not considered" (lines
  1357-1363). Frankenbuild (Fig. 12): profiling is non-deterministic; after main.prof is evicted and rebuilt with a new
  hash, report.txt downloaded through the deep trace keyed on main.exe is inconsistent with main.prof; "The result
  violates all three definitions of correctness" (lines 2126-2150).
- Cannot do: early cutoff; correctness with non-deterministic tasks (above).
- Depends on: P49-42.
- Place: sections 5.4, 8.3, 8.4, lines 1339-1387, 2059-2065, 2122-2150.

## P49-45. Build systems as scheduler composed with rebuilder; the empty cell filled (X-313, bsac)
- What it is: a Scheduler takes a Rebuilder and builds a Build; a Rebuilder wraps a task that always rebuilds into a
  task that rebuilds only if needed and keeps the book (persistent information ir in a state monad). "we can compose
  any scheduler with any rebuilder and obtain a correct build system". Table 2 places existing systems:
  topological x dirty bit MAKE; restarting x dirty bit EXCEL; suspending x verifying traces SHAKE; topological x
  verifying traces NINJA; topological x constructive CLOUDBUILD; restarting x constructive BAZEL; topological x deep
  constructive BUCK; suspending x deep constructive NIX. The suspending x constructive cell is CLOUD SHAKE: "a
  cloud-capable build system that is minimal and supports both early cutoff and monadic dependencies".
- Law: `type Scheduler c i ir k v = Rebuilder c ir k v -> Build c i k v`; `type Rebuilder c ir k v = k -> v -> Task c
  k v -> Task (MonadState ir) k v` (lines 1407-1408); "the resulting Task is always monadic; static dependency
  analysis can be performed on the original Task Applicative if needed" (lines 1422-1423); "These two abstractions
  are the key to modularity" (line 1433). Table 2, lines 1372-1384 (rows and columns interleaved in the plain copy;
  placement by the prose of lines 1438-1624 and 2416-2419).
- Sizes: "12 possible combinations, 8 of which are inhabited by existing build systems [...] Of the remaining four
  spots, all result in workable build systems." (lines 1395-1397)
- Conditions: any system with the topological scheduler inherits the restriction to static dependencies (lines
  1475-1477).
- Cannot do: see P49-58 (FABRICATE).
- Depends on: P49-34 to P49-44.
- Place: sections 6, 6.1, 6.5, lines 1389-1436, 1569-1624.

## P49-46. The concrete models: MAKE, EXCEL, SHAKE, BAZEL's build queue (X-313, bsac)
- What it is: MAKE = topological scheduler + modTimeRebuilder (persistent info: current time and a map of
  modification times, updated by the external system; a key is dirty if never built or a dependency is newer).
  EXCEL = restarting scheduler + dirtyBitRebuilder (persistent info: a dirty bit per key and the calc chain); the
  external system must supply "a transitively closed set of dirty bits. [...] It is OK to mark too many cells as
  dirty; but not OK to mark too few"; the scheduler's partial fetch fails with `Left dep` on an unprocessed dependency,
  then dep is moved before the key and the key restarted. SHAKE = suspending scheduler + vtRebuilder: verify, else run
  with `track`, record the new trace; the scheduler's recursive fetch keeps a set `done` so no key is built twice.
  BAZEL's restarting scheduler uses a build queue starting with all dirty keys; a key whose dynamic dependency is
  dirty is marked blocked and deferred; "Whenever a key is successfully rebuilt, all keys that were previously blocked
  on it are added back to the queue".
- Law: lines 1444-1466 (MAKE), 1488-1532 (EXCEL), 1536-1558 (SHAKE), 1574-1595 (ctRebuilder: current value in the
  cached list is kept; else any cached value; else execute and record), 1588-1595 (BAZEL queue).
- Sizes: none stated.
- Conditions: SHAKE "actually uses verifying step traces"; these were implemented too "and they compose with
  schedulers as you would hope" (lines 1565-1567). BAZEL users cannot define new monadic rules; built-in rules cover
  common dynamic cases (lines 1600-1603).
- Cannot do: none stated.
- Depends on: P49-45.
- Place: sections 6.2-6.5, lines 1438-1616.

## P49-47. Constructive traces bolted onto verifying traces; versions in the key (X-313, bsac)
- What it is: CLOUD SHAKE keeps SHAKE's verifying traces and consults the constructive (cloud) trace only when the
  verifying trace does not match, avoiding re-engineering of the central database. Cloud entries carry the version of
  the build script and of the rule, so a version change makes nothing match.
- Law: `addCloud :: k -> Ver -> Ver -> [[(k, Hash v)]] -> v -> [k] -> IO ()`; `lookupCloud :: (k -> m (Maybe (Hash
  v))) -> k -> Ver -> Ver -> m (Maybe (v, [[k]], IO ()))` (lines 1769-1772). "If either version changes, then it is
  as though the key has changed and nothing will match. These versions are important to avoid using stale build
  products" (lines 1777-1780). Dependencies are a list of lists because SHAKE lets a list of dependencies be specified
  at once "so they can all be built in parallel" (lines 1782-1784); produced files are passed (lines 1786-1788);
  lookup allows an explicit Nothing for unbuildable keys and returns at most one result "for simplicity" (lines
  1790-1794).
- Sizes: none stated.
- Conditions: "We have not found any significant downsides from the bolt-on approach thus far, so it may be a sensible
  route to go even if developing from scratch - allowing an optimised verified trace implementation in many cases and
  falling back to a more complex implementation (requiring consulting remote servers) only rarely." (lines
  1799-1802). Caches are on shared file systems, not yet HTTP; mounting HTTP as a file system on Windows needs
  administrator rights (lines 1804-1809).
- Cannot do: HTTP hosting not completed (line 1804).
- Depends on: P49-40, P49-42.
- Place: section 7.3, lines 1764-1809.

## P49-48. What a shared cache exposes: irrelevant differences, undeclared outputs, missing dependencies (X-313, bsac)
- What it is: "a cloud build is less forgiving about untracked operations - things that are wrong but usually
  harmless in local builds often cause serious problems in a cloud setting". Irrelevant differences (tool paths,
  embedded times) prevent cache sharing; a rule that does not declare all produced files works locally but fails when
  its declared output is downloaded without the undeclared one; a missing dependency is worse because "with a cloud
  build they might only be built once ever". A lint mode coupled to FSATrace, which detects which files a command
  reads and writes, helps with the last two.
- Law: lines 1826-1859.
- Sizes: Standard Chartered: "Building from scratch with a warm cache takes around 5 s, saving us up to 2 h" (lines
  1822-1824). Example paths /usr/bin/gcc and /usr/local/bin/gcc (line 1833); Foo.hs produces Foo.hi and Foo.o (lines
  1842-1847). "In practice, most issues encountered during the move to cloud builds for GHC were caused by failing to
  declare produced files." (lines 1847-1849)
- Conditions: remedies for irrelevant differences: relative paths, depending only on version numbers of system
  binaries, controlling the environment (NIX), compiler flags for determinism (lines 1836-1839).
- Cannot do: none stated.
- Depends on: P49-43, P49-47.
- Place: section 7.4, lines 1817-1859.

## P49-49. Experience from SHAKE and from building GHC (X-313, bsac)
- What it is: SHAKE's design unchanged since its first paper while the implementation matured; resources were added
  "for handling situations when two build tasks contend on a single external resource"; the biggest change moved the
  suspending scheduler from blocking threads to continuations. HADRIAN (GHC's build system on SHAKE) replaced a
  MAKE-based system whose problems came from "(i) poor abstraction facilities of makefiles, notably the need to
  program in a single namespace of mutable string variables and (ii) the lack of dynamic dependencies". Profiling
  gives critical paths and other metrics.
- Law: none stated.
- Sizes: "roughly 5,000 subsequent commits to the SHAKE project" (lines 1690-1692). Building GHC 8.8 from scratch
  "takes 1 hour on Windows", including the compiler, "29 bundled libraries [...] (each in vanilla and profiled way),
  and 6 bundled executables" (lines 1884-1887); a commit that does not affect the binaries builds "in just 3 minutes,
  by simply creating symbolic links to the previously built results"; a change to the Stage 1 compiler makes further
  cache hits unlikely, "limiting benefits of the build cache to Stage 1 only" (lines 1889-1895). Profiling: "more
  CPUs would not help (on unlimited CPUs the speed up would be less than 10%)", and "a handful of build tasks (two
  anomalously slow Haskell compilations and calls to slow single-threaded configure) take up a significant fraction
  of build time (at least 15%)" (lines 1902-1908).
- Conditions: "A small number of GHC build rules cannot be cached. These rules register libraries in the package
  database, and rather than producing files, they mutate a shared file"; they are labelled by hand to be excluded
  (lines 1897-1900). Experience with the CI cache "has been mixed" (line 1889).
- Cannot do: as in the conditions.
- Depends on: P49-37, P49-47.
- Place: sections 7.2, 7.5, lines 1688-1705, 1861-1908.

## P49-50. Executable prototypes as the design language (X-313, bsac)
- What it is: the models were written as executable Haskell; "It forced misconceptions to surface early. It required
  us to be explicit about side effects. It gave us a huge incentive to design abstractions that had simple types and
  an explicable purpose." A one-line type gave "a tangible, concrete basis for productive conversations, much more so
  than general debate about "tasks"". The Scheduler and Rebuilder abstractions "emerged fairly late in the project as
  we repeatedly reviewed, redesigned, and refactored our executable prototypes". Expressing the earlier forms as the
  same type showed SHAKE's continuation-style `Action k v v` isomorphic to `Task Monad k v` and MAKE's `Rule k v v`
  isomorphic to `Task Applicative k v`.
- Law: lines 1642-1686; isomorphisms lines 1716-1756 (`toAction (Task run) = run (\k -> Depends k Finished)`).
- Sizes: translations to Rust and Kotlin "in both cases there was a loss of precision due to language-specific
  limitations" (lines 1665-1667). All models executable, on Hackage as build-1.0 (footnote 2, line 109).
- Conditions: needed a data constructor with a polymorphic field, a higher-kinded variable, a constraint-kinded `c`,
  and type classes (lines 1662-1665). Expressing DUNE led to the Selective type class (lines 1671-1674).
- Cannot do: none stated.
- Depends on: P49-29, P49-45.
- Place: sections 7.1, 7.2, lines 1640-1686, 1710-1756.

## P49-51. Failures and partial stores (X-313, bsac)
- What it is: three ways to model errors: put failure in the value type (`Either e v`; a task may then depend on a
  file being missing and must rebuild when it appears), put failure in the computation context `f` (e.g. `Maybe`;
  tasks unaware of failures get them "for free"), or require a failure class in the constraint `c` (MonadFail), with a
  build system that aborts early and returns `Either String (Store i k v)`.
- Law: `liftEither task = Task $ \fetch -> runExceptT $ run task (ExceptT . fetch)` (lines 1941-1944); sprsh4 with
  `fail "division by 0"` (lines 1982-1988).
- Sizes: fetchA1A2 example: B1 gives Just 30, B2 Nothing (lines 1955-1960).
- Conditions: the base model "assumes a world where the store is fully defined" and every compute succeeds (lines
  1922-1923).
- Cannot do: the failure-handling build system's implementation is omitted (lines 1995-1997).
- Depends on: P49-32.
- Place: section 8.1, lines 1920-1997.

## P49-52. Parallel building is a scheduler matter (X-313, bsac)
- What it is: "all the build systems we address can actually build independent keys in parallel"; "the complications
  are restricted to the scheduler". Topological: start a task whenever all its dependencies are complete. Restarting:
  n threads read keys from the build queue; a key needing an unbuilt dependency is moved to the end, sometimes only
  because of races; if the order is persisted (as in EXCEL), "potentially racey dependencies will be separated, giving
  better parallelism over time". Suspending: start several dependencies at once (a list of keys, as in SHAKE; or the
  Applicative parts of a monadic task in parallel).
- Law: lines 2005-2019. "Once sufficient parallelism is available, the next challenge is preventing excess parallelism
  and machine resource starvation, which is usually achieved with a thread pool/limit." (lines 2021-2023)
- Sizes: n threads (line 2009).
- Conditions: none stated.
- Cannot do: implementations omitted (lines 2025-2026).
- Depends on: P49-35, P49-36, P49-37.
- Place: section 8.2, lines 1999-2026.

## P49-53. Impure tasks: untracked dependencies, non-determinism, volatility (X-313, bsac)
- What it is: real tasks are not functions. Untracked dependencies (the compiler version not recorded); non-
  determinism (results from a possible set, e.g. GHC with parallelism naming variables differently); volatility
  (changes every build, e.g. RANDBETWEEN, phony rules; "volatile tasks cannot be cached", modelled as depending on a
  key RealWorld changed every build). Untracked dependencies can be marked volatile, "fixing the untracked dependency
  at the cost of minimality". Correctness for non-deterministic tasks: the produced value must belong to the set of
  possible results.
- Law: lines 2037-2057; adjusted correctness lines 2079-2082 (example set {A1 + 1, A1 + 2}).
- Sizes: none stated.
- Conditions: sandboxing (BAZEL) guards against missing dependencies "but none are likely to capture all dependencies
  right down to the CPU model and microcode version" (lines 2053-2055). BUCK assumes determinism to reduce cloud
  lookups (lines 2059-2062). `Task MonadRandom` can express dependency-level non-determinism; real tasks mostly have
  value-level non-determinism (lines 2087-2091). Non-determinism reduces cloud cache hits (line 2126).
- Cannot do: none stated beyond the conditions.
- Depends on: P49-31.
- Place: section 8.3, lines 2031-2091.

## P49-54. Cloud engineering: communication, offloading, eviction, shallow builds (X-313, bsac)
- What it is: corners the model lacks. Communication "can become a bottleneck, so it is important to send only the
  minimum amount of information"; offloading tasks to cloud workers, "potentially running vastly more commands in
  parallel"; eviction of old values, possibly keeping traces so builds can "pass-through" hashes whose values are not
  known; shallow builds that never materialise intermediates, some materialising a file only when the user opens it.
- Law: shallow-build correctness: "Instead of demanding that all keys reachable from the target match, we only
  require matches for the target itself and the input keys reachable from the target." (lines 2122-2124)
- Sizes: REFLOW orchestrates "terabytes of data" (lines 2101-2102).
- Conditions: the modelled cloud storage "grows indefinitely" (line 2108).
- Cannot do: see P49-44 (Frankenbuild).
- Depends on: P49-43, P49-44.
- Place: section 8.4, lines 2093-2124.

## P49-55. Iterative computations and cycles (X-313, bsac)
- What it is: some computations are loops to a fixed point (LaTeX; Excel's self-referencing cell); the paper encodes
  them not as circular tasks but as a bounded series of iterative steps; cyclic dependencies are not handled.
- Law: "It is important that the number of executions is bounded, otherwise the build system may not terminate"
  (lines 2163-2166).
- Sizes: Excel "Iterative Calculations" runs a formula at most N times per calculation, "N is a setting that defaults
  to 100" (lines 2158-2160).
- Conditions: LaTeX can be "bistable or diverging over multiple executions" (lines 2165-2166). Frameworks that allow
  cycles assume tasks are monotonic (lines 2170-2172); PLUTO allows cyclic rules with a user resolution strategy
  (lines 2427-2430).
- Cannot do: "We choose not to deal with cyclic dependencies" (line 2170).
- Depends on: P49-31.
- Place: section 8.5, lines 2152-2172.

## P49-56. Key-dependent value types and multiple-output tasks (X-313, bsac)
- What it is: the key determines the type of its value (files to strings, programs to versions), by a typed fetch
  `k v -> f v`. A task producing several outputs (ghc A.hs gives A.hi and A.o) is a single key for the set; a Partition
  maps any key to the members of its elementary subset in a consistent order, so each output resolves to the same set
  key.
- Law: `type Fetch k f = forall v. k v -> f v`; `newtype TaskT c k v = TaskT (forall f. c f => Fetch k f -> f v)`
  (lines 2206-2210); `type Partition k = k -> [k]` (line 2269). "both A.hi and A.o must ask for exactly the same Files
  key. If one File key swapped the order of the list to Files, then it would likely run GHC twice." (lines 2263-2264)
- Sizes: none stated.
- Conditions: "like all key-dependent tasks, this example could be expressed without key dependence, at the cost of
  some type safety" (lines 2237-2238).
- Cannot do: none stated.
- Depends on: P49-29.
- Place: sections 8.6, 8.7, lines 2174-2293.

## P49-57. Self-tracking: the task itself as a dependency (X-313, bsac)
- What it is: a build system recomputes a task when its dependencies change or when the task itself changes, by
  treating the task's script as a value the task depends on (B1 depends on B1-formula). Precise self-tracking needs
  tasks described in a non-embedded language so they can be compared as data; with a full programming language "the
  only safe approach is to assume (pessimistically) that any change to the build system potentially changes any build
  task".
- Law: `selfTracking :: (s -> Task Monad k v) -> Tasks Monad k s -> TasksT Monad (Key k v s)`; Script keys build the
  script, Value keys build the script, parse it and run it (lines 2346-2361).
- Sizes: none stated.
- Conditions: EXCEL and NINJA self-track (line 2297); "Self-tracking is uncommon in software build systems, where one
  often needs to manually initiate a full rebuild even if just a single task has changed" (lines 235-237). HADRIAN
  tracks command lines as values, "partial self-tracking" (lines 1877-1881).
- Cannot do: equality on arbitrary tasks given as functions (lines 2316-2320).
- Depends on: P49-56.
- Place: sections 2.2, 7.5, 8.8, lines 232-237, 1877-1881, 2295-2364.

## P49-58. File watching instead of polling, and its new failure modes (X-313, bsac)
- What it is: "for the largest projects, the mere act of checking the modification time for all the input files can
  become prohibitive"; BAZEL and BUCK use file-watching APIs. Then a running task may become obsolete from a concurrent
  change and can be cancelled and restarted; spurious cycles may form during a series of edits; continuously running
  builds meet concurrent modification of outputs, solved by giving tasks exclusive access to their outputs
  (sandboxing).
- Law: lines 2368-2396. "topological schedulers [...] cannot be easily adapted to support such situations, since a new
  topological sort may be required when file dependencies change" (lines 2379-2381).
- Sizes: none stated.
- Conditions: TUP has "a refined dirty-bit implementation that watches the file system for changes and can thus avoid
  rechecking the entire graph" and deletes stale results (lines 2439-2441).
- Cannot do: an output corrupted by a concurrent download is one "the build system will be unable to detect"
  (lines 2389-2390).
- Depends on: P49-35, P49-36.
- Place: section 8.9, lines 2366-2396.

## P49-59. What the framework cannot model: FABRICATE's traced script (X-313, bsac)
- What it is: in FABRICATE a build is a script run in order; each command is traced at the operating-system level to
  record what it reads, and later runs skip commands whose inputs have not changed. It supplies "a list of build
  statements, in a user-scheduled order, without declaring what each statement reads or writes".
- Law: lines 2446-2467. Encoding would make each command a key with a linear dependency between successive keys and
  lift the tracing into a monadic Task; "the mapping is not perfect as gcc writes to arbitrary files whose locations
  are not known in advance"; capturing writes needs two callbacks, read and write (lines 2461-2467).
- Sizes: none stated.
- Conditions: other systems are "minor variations": DUNE (arrows, then selective functors), NINJA (topological +
  verifying traces), NIX (coarse-grained, packages not files), PLUTO (cycles with user resolution), REDO (almost
  SHAKE), TUP (lines 2405-2441).
- Cannot do: "The one build system we are aware of that cannot be modelled in our framework is FABRICATE" (lines
  2446-2447).
- Depends on: P49-45.
- Place: section 9.1, lines 2405-2467.

## P49-60. Self-adjusting computation and memoisation as relatives (X-313, bsac)
- What it is: self-adjusting computations adjust automatically to input changes, mostly in memory, dynamically
  allocating new keys to share intermediate results, and often propagating deltas ("changed by +1") rather than new
  values. Memoisation stores function values; "Memoisation can, therefore, be reduced to a minimal build system [...]
  but not vice versa, since minimal build systems solve a more complex optimisation problem": a minimal build system
  also recomputes incrementally when an input changes.
- Law: self-adjusting sort recalculates "in O(log n) time where n is the length of the input" (lines 2474-2476);
  edit distance as `Tasks Monad Key Int` (lines 2515-2543); "when an input ai is changed, only necessary, incremental
  recomputation will be performed - an optimisation that cannot be achieved just with memoisation" (lines
  2545-2547).
- Sizes: O(log n) (above).
- Conditions: "When a delta is small, it can often be propagated to the output more efficiently than by recomputing
  the output value from scratch." (lines 2483-2485)
- Cannot do: "We plan to investigate how these insights can be utilised by build systems as future work." (lines
  2489-2490); whether a common abstraction exists is left open (lines 2549-2551).
- Depends on: P49-30.
- Place: sections 9.2, 9.3, 10, lines 2469-2564.

# X-317: Tip, "A survey of program slicing techniques" (CWI report CS-R9438, 1994)

Plain copy `tip94.txt`, 3330 lines. The plain copy has lost the ligatures fi, fl, ff ("a ect" = affect, "de ned" =
defined, " ow" = flow) and most mathematical signs (set membership, union, intersection, arrows, angle brackets of
criteria); quotations below keep the plain copy's text, with the lost signs restored only in square brackets where
the reading is fixed by the surrounding prose. Bracketed reference numbers of the original are printed as bare
numbers. Entries written in parts as the reading went (lines 1-1259 first).

## P49-61. Program slice and slicing criterion; static and dynamic, backward and forward (X-317, C8)
- What it is: "A program slice consists of the parts of a program that potentially a[ff]ect the values computed at
  some point of interest, referred to as a slicing criterion." Weiser's slice is "a reduced, executable program
  obtained from a program P by removing statements, such that S replicates part of the behavior of P"; another common
  definition is "a subset of the statements and control predicates [...] which directly or indirectly a[ff]ect the
  values computed at the criterion, but which do not necessarily constitute an executable program". A static slice is
  computed "without making assumptions regarding a program's input", a dynamic slice "relies on some speci[fi]c test
  case". A backward slice gathers what the criterion depends on by a backward traversal; a forward slice "consists of
  all statements and control predicates dependent on the slicing criterion".
- Law: static criterion: a pair <line-number, variable> (lines 64-66); dynamic criterion: a triple <input, occurrence
  of a statement, variable> (lines 161-164). Weiser's slice property: "whenever P halts for a given input, S also halts
  for that input, computing the same values for the variables in V whenever the statement corresponding to node n is
  executed" (lines 362-366). "A slice is statement-minimal if no other slice for the same criterion contains fewer
  statements. Weiser argues that statement-minimal slices are not necessarily unique, and that the problem of
  determining statement-minimal slices is undecidable." (lines 366-369)
- Sizes: Figure 1: a 10-line program computing sum and product of the first n numbers; slice w.r.t. <10, product>
  drops all of sum (lines 94-132). Figure 2: dynamic slice w.r.t. <n = 2, 8^1, x> omits the else branch, while "the
  static slice [...] w.r.t. criterion <8, x> consists of the entire program" (lines 195-206). Weiser's definition
  1979 (line 24).
- Conditions: "The main reason for this diversity is the fact that di[ff]erent applications require di[ff]erent
  properties of slices." (lines 74-75). Venkatesh's three dimensions: static vs. dynamic, backward vs. forward,
  closure vs. executable; quasi-static slices fix some inputs (lines 213-219). Weiser "claims that a slice corresponds
  to the mental abstractions that people make when they are debugging a program" (lines 70-72).
- Cannot do: "At least one slice exists for any criterion: the program itself" (lines 365-366); minimality cannot be
  computed in general (above).
- Depends on: P49-62.
- Place: sections 1, 1.1, 1.2, 3.1.1, lines 19-206, 358-369.

## P49-62. Data dependence and control dependence on the control flow graph (X-317, C8)
- What it is: the "cornerstones of most slicing algorithms". The CFG has a node per statement and control predicate,
  edges for possible flow of control, and Start and Stop nodes. For slicing only flow dependence matters: node j is
  flow dependent on node i if i defines a variable x that j references and a path from i to j has no other definition
  of x ("the de[fi]nition of x at node i is a reaching de[fi]nition for node j"). Control dependence is defined by
  post-dominance.
- Law: flow dependence: "x [in] Def(i), x [in] Ref(j), and there exists a path from i to j without intervening
  de[fi]nitions of x" (lines 316-321). "A node i in the CFG is post-dominated by a node by j if all paths from i to
  Stop pass through j. A node j is control dependent on a node i if: there exists a path P from i to j such that any u
  [not equal] i, j in P is post-dominated by j, and i is not post-dominated by j." (lines 322-327). For structured
  control flow, "the statements in the branches of an if or while are control dependent on the control predicate"
  (lines 330-334).
- Sizes: example: node 7 flow dependent on node 4 by path 4, 5, 6, 7; node 7 control dependent on node 5 (lines
  336-346).
- Conditions: the loop-carried / loop-independent distinction "can be ignored" for slicing (lines 313-316). Arbitrary
  control flow needs the general method of reference 27 (lines 329-330).
- Cannot do: none stated.
- Depends on: none.
- Place: section 2, lines 302-346.

## P49-63. Weiser's slicing by iterated data-flow equations (X-317, C8)
- What it is: slices are approximated by computing, for each CFG node, sets of relevant variables, starting with
  directly relevant ones (data dependences only), then adding the variables of branch predicates that control a
  relevant statement, iterating to a fixpoint. The fixpoint of the statement sets is the slice.
- Law: for criterion C = <n, V>: "R0_C(i) = V when i = n. For every i ->CFG j, R0_C(i) contains all variables v such
  that either (i) v [in] R0_C(j) and v [not in] Def(i), or (ii) v [in] Ref(i), and Def(i) [intersect] R0_C(j) [not
  empty]" (lines 379-381); "S0_C = {i | Def(i) [intersect] R0_C(j) [not empty], i ->CFG j}" (line 385); "Infl(b) of a
  branch statement b is de[fi]ned as the set of statements that are control dependent on b"; "B^k_C = {b | i [in]
  S^k_C, i [in] Infl(b)}" (lines 388-393); R^{k+1}_C(i) = R^k_C(i) [union over] b [in] B^k_C of R0_(b,Ref(b))(i)
  (line 422); S^{k+1}_C = B^k_C [union] {i | Def(i) [intersect] R^{k+1}_C(j) [not empty], i ->CFG j} (line 429); "The
  sets R^{k+1}_C and S^{k+1}_C are nondecreasing subsets [...]; the [fi]xpoint of the computation of the S^{k+1}_C sets
  constitutes the desired program slice" (lines 433-437).
- Sizes: example, criterion <10, product>: S0_C = {2, 4, 7, 8}, B0_C = {5}, S1_C = {1, 2, 4, 5, 7, 8}; fixpoint at
  S1_C (lines 438-446; Table 1 lines 400-415).
- Conditions: "an output statement will never be part of a slice" (its Def set is empty and nothing is control
  dependent on it); fix by treating write(v) as "output := output || v" (lines 447-454). Weiser's definition of
  indirectly relevant branch statements "contains an error"; the modified definition of reference 63 is followed
  (footnote 3, lines 395-397). Lyle's version is "essentially the same" (lines 455-457); Hausler restates it in
  denotational style (lines 489-493).
- Cannot do: statement-minimal slices are undecidable (P49-61); output statements excluded unless the output variable
  is added (above).
- Depends on: P49-62.
- Place: section 3.1.1, lines 349-493.

## P49-64. Bergeretti and Carre's information-flow relations (X-317, C8)
- What it is: three relations per statement S, computed syntax-directed and bottom-up: lambda_S (value of v on entry
  may affect expression e), mu_S (e may affect v on exit), rho_S (v on entry may affect v' on exit). The set E_S^v of
  expressions affecting v gives a "partial statement": replace every statement without such expressions by an empty
  statement. Forward slices come from the corresponding relation in the other direction.
- Law: properties, lines 502-505 (relation symbols lost in the plain copy; named lambda, mu, rho in the original);
  construction for empty statement, assignment, sequence, if, if-else and while in Figure 4 (lines 460-487; while is
  "e[ff]ectively transform[ed] into an in[fi]nite sequence of nested one-branch if statements", using the transitive
  and reflexive closure, lines 539-543). A slice for v at an arbitrary place: insert a dummy assignment v' := v with a
  fresh v' and slice on the final value of v' (lines 544-548).
- Sizes: Figure 5: expressions potentially affecting product at the end: {1, 2, 4, 5, 7, 8}; "The result is exactly the
  same as the slice computed by Weiser's algorithm" (lines 553-560).
- Conditions: no relations for I/O statements; read(n) treated as n := SomeConstant and writes as empty statements
  (footnote 4, lines 571-573).
- Cannot do: none stated here.
- Depends on: none.
- Place: section 3.1.2, lines 495-560.

## P49-65. Slicing as reachability in the program dependence graph (X-317, C8)
- What it is: Ottenstein and Ottenstein restate static slicing as reachability in a PDG: vertices are statements and
  control predicates, edges are data and control dependences; the criterion is a vertex and the slice is every vertex
  from which it can be reached. A mapping from vertices to source text recovers the program text.
- Law: "For single-procedure programs, the slice w.r.t. v consists of all vertices from which v is reachable." (lines
  604-605). "The key issue is that the partial ordering of the vertices induced by the dependence edges must be obeyed
  so as to preserve the semantics of the program." (lines 569-584). Horwitz et al.: "if two programs have isomorphic
  PDGS, they are strongly equivalent"; their variant is minimal in that removing any dependence edge kind would give
  inequivalent programs with isomorphic PDGs (lines 586-594). "for the computation of program slices, only [fl]ow
  dependences and control dependences are necessary" (lines 594-596).
- Sizes: Figure 6 PDG of the 10-line example (lines 576-583, 614-645).
- Conditions: a PDG criterion corresponds to <n, V> with V all variables defined or used at the vertex, so "slicing
  criteria of PDG-based slicing methods are less general than those of methods based on data[fl]ow equations or
  information-[fl]ow relations" (lines 598-603; simulation of finer criteria in section 3.6.2). The Ottensteins' PDG
  has a vertex per subexpression and explicit file descriptors, so irrelevant reads are not sliced away and "slices
  will execute correctly with the full input of the original program" (lines 609-612).
- Cannot do: as in the conditions.
- Depends on: P49-62.
- Place: section 3.1.3, lines 562-645; section 1.1, lines 103-110.

## P49-66. Interprocedural slicing by summary sets and new criteria; the calling-context problem (X-317, C8)
- What it is: Weiser slices the procedure holding the criterion, treating each call as defining Mod(P) and using
  Use(P) (actuals for formals), then generates new criteria in called procedures (Down) and calling procedures (Up),
  repeating until no new criteria appear. Because descending into Q from P later ascends to every caller of Q, the
  method follows infeasible paths (enter from P, exit to P'), the "calling context" problem, and over-includes.
- Law: "A call to P is treated as though it de[fi]nes all variables in Mod(P) and uses all variables in Use(P)" (lines
  656-658); new criteria (i) <n_Q, V_Q> at the last statement of each called Q, (ii) <N_R, V_R> at each call to P in a
  caller R; "The closure (Up [union] Down)*({C}) contains all criteria necessary" (lines 672-684). Conjectured fix:
  compute all Up sets first, only to include procedures that transitively call the criterion's procedure, then only
  Down sets; Reps: this corresponds to the two passes of the Horwitz-Reps-Binkley algorithm (lines 747-776).
- Sizes: Figure 8: Mod(Add) = {a}, Use(Add) = {a, b}, Mod(Multiply) = {c}, Use(Multiply) = {c, d}; Down({<10,
  product>}) = {<11, {a}>, <17, {c, d}>}; the call Add(sum, i) at line 6 brings in lines 6 and 3, so "the slice
  consists of the entire program" (lines 717-745). Figure 9: without combining Down criteria, "procedure P will be
  sliced n times" (lines 785-788). Hwang, Du and Chou (expanding recursive calls to a fixpoint, no calling-context
  problem) take time "O(2^k), i.e., exponential in the length of the program" for a family P^k of recursive programs
  (lines 790-800).
- Conditions: "The fact that Weiser's algorithm does not take into account which output parameters are dependent on
  which input parameters is a cause of imprecision" (Figure 7: a := 17 included through a spurious dependence) (lines
  658-670). "Worst-case assumptions have to be made when a program calls external procedures, and the source-code is
  unavailable." (lines 684-716). The fix works only when a call is treated as a multiple assignment Mod(p) := Use(p)
  (footnote 6, lines 810-811).
- Cannot do: as above.
- Depends on: P49-63.
- Place: section 3.2.1, lines 647-800.

## P49-67. Interprocedural slicing by information-flow relations (X-317, C8)
- What it is: Bergeretti and Carre slice the called procedure for each output parameter, then replace each call by
  assignments of fictitious expressions over the input parameters each output depends on; a side-effect-free function
  call becomes a fictitious expression of all actuals.
- Law: lines 804-836. "As only feasible execution paths are considered, this approach does not su[ff]er from the
  calling context problem." (lines 832-833)
- Sizes: Figure 8, slice on final product: all statements except sum := 0, Add(sum, i) and write(sum) (lines
  838-839).
- Conditions: none stated.
- Cannot do: "the computed slices are not truly interprocedural since no attempt is done to slice procedures other
  than the main program" (lines 834-836).
- Depends on: P49-64.
- Place: section 3.2.2, lines 802-839.

## P49-68. The system dependence graph, two-phase traversal and summary edges (X-317, C8)
- What it is: Horwitz, Reps and Binkley's SDG: a PDG for the main program and a procedure dependence graph for each
  procedure, with call-site, actual-in/actual-out and entry, formal-in/formal-out vertices modelling value-result
  passing, plus call, parameter-in, parameter-out edges and transitive interprocedural (summary) edges computed from an
  attribute grammar over the call graph. Slicing runs in two phases: first all vertices reaching the criterion without
  descending into calls (summary edges side-step the calls), then descending into the side-stepped calls.
- Law: SDG vertices and edges, lines 843-867; two phases, lines 902-906. Reps et al.'s summary-edge algorithm: a
  worklist of "same-level realizable paths" (paths that obey call-return structure and start and end in the same
  procedure); such paths between formal-in and formal-out of P induce summary edges between the matching actual-in and
  actual-out at every call to P; start from length-zero paths at each formal-out, extend by adding an edge at the
  beginning; a demand version computes summary edges incrementally (lines 948-961).
- Sizes: Figure 11 (SDG of Figure 8): slice on write(product) excludes sum := 0, Add(sum, i), write(sum) (lines
  917-929). Time bounds deferred to section 3.6.3.
- Conditions: interprocedural data-flow analysis removes actual-out and formal-out vertices for never-modified
  parameters, "resulting in more precise slices" (lines 908-911). Call-by-reference works if aliases are resolved:
  transform to an alias-free program (more precise) or use generalized flow dependence (more efficient) (lines
  911-915). Partial SDGs (programs under development, library calls) and forward slices are outlined (lines 943-946).
  Lakhotia's single-pass three-valued-tag algorithm gives identical slices but tags may change twice, so "it is
  unclear if Lakhotia's algorithm is really an improvement" (lines 963-979).
- Cannot do: "Slices computed by the algorithm of 44 are not necessarily executable programs"; making them executable
  either creates procedure variants ("the slice is no longer a restriction of the original program") or adds all
  parameters present at some call to every call plus their dependences ("yielding larger slices") (lines 931-941).
- Depends on: P49-65.
- Place: section 3.2.3, lines 841-979.

## P49-69. Slicing with unstructured control flow: jumps must be added explicitly (X-317, C8)
- What it is: dependence-based slicing omits gotos, because "no statement is either data or control dependent on a
  goto", so slices can be wrong (Figure 12: the slice without the goto does not terminate). Fixes: treat an
  unconditional jump as a pseudo-predicate with a 'true' edge to the target and a 'false', non-executable edge to the
  textually next statement (augmented CFG and PDG; Ball and Horwitz; Choi and Ferrante, both with proofs); or Choi and
  Ferrante's second method (classical PDG, add a goto to the immediate post-dominator of each excluded statement, then
  remove cascaded gotos); or Agrawal's rule on the standard PDG.
- Law: Agrawal: "an unconditional jump statement J should be included in the slice if and only if the immediate
  postdominator of J in the slice di[ff]ers from the immediate lexical successor of J in the slice"; statements it
  depends on are added; post-dominator tree traversed in pre-order, iterating "until no jump statements can be added"
  (lines 1135-1155). A conditional jump `if P then goto L` is included if P is in the slice (lines 1128-1133).
  Labels of excluded statements move to "the closest post-dominating statement that occurs in the slice" (lines
  1088-1089). Structured jumps only (C break, continue, return): one traversal; add jumps only if control dependent on
  an included predicate; conservative form: include all jumps control dependent on an included predicate (lines
  1160-1169).
- Sizes: none stated.
- Conditions: Weiser-based variants (Lyle: include any goto with a non-empty set of active variables; Gallagher and
  Lyle: include a goto if it jumps to a label of an included statement; Jiang et al.: extra rules for goto, break,
  continue) are shown by Agrawal to give incorrect slices in some cases (lines 985-1004). Choi and Ferrante's
  goto-only language yields "overly large slices" for structured constructs in some cases (lines 1091-1101).
- Cannot do: augmented PDGs "require more space [...] and their construction takes more time" and "non-executable
  control dependence edges give rise to spurious dependences in some cases"; the second Choi-Ferrante approach gives
  smaller slices but "may include goto statements which do not occur in the original program" (lines 1109-1123).
  Agrawal gives "no proof" (lines 1156-1158).
- Depends on: P49-65.
- Place: section 3.3, lines 981-1172.

## P49-70. Slicing with arrays, records, pointers and aliasing (X-317, C8)
- What it is: Lyle treats any update of an array element as an update and a reference of the whole array. With
  aliasing, data dependence is generalised to potential dependence over potential aliases, or defined over abstract
  memory locations (Horwitz, Pfeiffer, Reps; Agrawal, DeMillo, Spafford). Reaching definitions are then defined over
  l-valued expressions and their memory locations, with three cases between a def e1 and a use e2: Complete
  Intersection (e1's locations a superset of e2's), Maybe Intersection (cannot be decided statically, e.g. a[i] vs a[j],
  pointer dereference), Partial Intersection (e1's locations a subset of e2's).
- Law: potential data dependence: "(i) s de[fi]nes a variable X', (ii) s' uses a variable X, (iii) X and X' are
  potential aliases, and (iv) there exists a path from s to s' in the CFG where X is not necessarily de[fi]ned"
  (lines 1186-1191). Extended reaching definitions: traverse "until it [fi]nds Complete Intersections, makes worst-case
  assumptions in the case of Maybe Intersections, and continues the search for the array or record parts which have
  not been de[fi]ned yet in the case of Partial Intersections" (lines 1245-1248).
- Sizes: Figure 13: `p = &x; *p = 2; q = p; write(*q)`: Jiang et al.'s algorithm wrongly omits statement 2 (lines
  1211-1259). Cost: Agrawal et al.'s PDG construction costs the same as for scalars, "because the worst-case length of
  potential reaching de[fi]nitions paths remains the same, and determining maybe intersections and partial
  intersections [...] can be done in constant time" (lines 1569-1574).
- Conditions: "This altered notion of data dependence can in principle be used in any static slicing algorithm" (lines
  1191-1192). "more accurate static slices can be determined in the presence of non-scalar variables if more advanced
  but computationally expensive data dependence analysis were performed" (lines 1581-1583).
- Cannot do: "the approach by Jiang et al. appears to be [fl]awed" (lines 1249-1251).
- Depends on: P49-62, P49-65.
- Place: section 3.4, lines 1174-1259; section 3.6.3, lines 1564-1574.

## P49-71. Static slicing of concurrent programs: the program dependence net (X-317, C8)
- What it is: Cheng generalises the CFG and PDG to a nondeterministic parallel control flow net and a program
  dependence net, adding selection dependence (nondeterministic selection such as Occam-2 ALT), synchronization
  dependence (start or end of one statement depends on start or end of another) and communication dependence (a value
  influences another through interprocess communication); slices are reachability in the net. Weak control dependence
  is used: it also links a loop predicate to the statements after the loop.
- Law: lines 1263-1286. Slice extraction "O(V + E)" in the net's vertices and edges (lines 1578-1580).
- Sizes: example: lines 9 and 10 of Figure 1 are weakly but not strongly control dependent on the while predicate on
  line 5 (lines 1283-1286).
- Conditions: the only static approach to concurrent programs (lines 1427-1428).
- Cannot do: "Cheng does not clearly state the semantics of synchronization and communication dependence, nor does he
  state or prove any property of the slices computed by his algorithm"; no complexity estimate for computing the
  dependences (lines 1276-1278, 1576-1578).
- Depends on: P49-65.
- Place: section 3.5, lines 1261-1286.

## P49-72. Accuracy and cost of static slicing methods, and which can be combined (X-317, C8)
- What it is: a comparison by problem (Table 2: method, interprocedural, control flow, data types, interprocess
  communication) and by computation method (Table 3: "orthogonal" problems per method).
- Law: accuracy: intraprocedural accuracy of data-flow equations, information-flow relations and PDGs "is essentially
  the same" (lines 1383-1388); Weiser's interprocedural method is inaccurate because its summary relates all inputs
  to all outputs and ignores call-return structure; the methods of references 16, 44, 45, 74 are accurate and (except
  16) handle recursion (lines 1392-1406); the three precise unstructured-control-flow solutions are conjectured
  equally accurate (lines 1413-1415). A PDG slice for an arbitrary criterion <s, V>: find the CFG node of s, the
  reaching definitions of V there, and slice from the corresponding vertices (lines 1368-1376). Combination: "In
  principle, solutions to di[ff]erent problems could be combined if they appear in the same row of Table 3 (i.e., if
  they apply to the same computation method)" (lines 1590-1591). Executable vs. statement-set slices: "for static
  slicing of single-procedure programs this is merely a matter of presentation" (lines 1310-1351).
- Sizes: Weiser intraprocedural O(v x n x e) (v variables, n CFG vertices, e CFG edges; Weiser's own bound O(n x e x
  log(e)) counts bit-vector steps of length O(v)) (lines 1434-1438, 1468-1478); Bergeretti-Carre O(v^2 x n) (lines
  1439-1441); PDG construction O(e x n) (control dependences O(n) when structured, O(e x n) otherwise; reaching
  definitions O(e x d), d <= n) (lines 1442-1449); slice extraction from a PDG "in linear time, O(V + E)", "especially
  useful if several slices of the same program are required"; flow edges can blow up to E = O(V^2) (lines 1450-1458).
  Weiser interprocedural: O(Globals x TotalSites + Visible^2 x sum_p(Sites_p x N_p x E_p)) (lines 1481-1493);
  Bergeretti-Carre interprocedural O(Visible^2 x sum_p(n + Visible x Sites_p)) (lines 1495-1502); Horwitz-Reps-Binkley
  summary edges O(TotalSites x E_PDG x Params + TotalSites x Sites^2 x Params^4); Reps-Horwitz-Sagiv-Rosay O(P x E_PDG
  x Params + TotalSites x Params^3), asymptotically smaller when procedures P are far fewer than call sites (lines
  1506-1525); SDG slice extraction in two passes O(V + E) (lines 1526-1529); Lyle's goto method O(v x n x e) (lines
  1531-1538); Agrawal's lexical successor tree O(n) (lines 1556-1562). Products are written "x" here; the plain copy
  drops the sign.
- Conditions: Table 2 shows only problems addressed, not quality, except incorrect solutions footnoted (lines
  1302-1305); Horwitz et al. 44 handles non-recursive procedures only per Table 2 footnote f (line 1347). "We are not
  aware of any slicing algorithms that use more e[ffi]cient program representations such as the SSA form" (lines
  1456-1458).
- Cannot do: no complexity estimates are stated for the unstructured-flow algorithms of references 2, 9, 21 (line
  1556).
- Depends on: P49-63 to P49-71.
- Place: section 3.6, lines 1288-1591.

## P49-73. Dynamic slicing by Korel and Laski's dynamic flow concepts (X-317, C8)
- What it is: the execution history is a trajectory of labelled occurrences of statements. Three relations: DU
  (a use to its last definition), TC (an occurrence of a control predicate to the occurrences control dependent on it),
  IR (occurrences of the same statement, symmetric). The slice is iterated from the last definitions of the criterion
  variables and the controlling tests to a fixpoint. The slice must contain the criterion statement and traverse each
  loop as often as the original.
- Law: criterion <x, I^q, V> (lines 1633-1641); "S^{i+1} = S^i [union] A^{i+1}" with "A^{i+1} = {X^p | X^p [not in]
  S^i, (X^p, Y^t) [in] (DU [union] TC [union] IR) for some Y^t [in] S^i, p < q}" (lines 1706-1709); fixpoint exists
  as q is finite (lines 1711-1713). IR exists "to traverse the trajectory in both directions, and to include all
  statements and control predicates that are necessary to ensure termination of loops in the slice" (lines
  1764-1769).
- Sizes: example, criterion <n = 2, 8^12, {x}>: A0 = {5^9}, A1 = {3^7, 4^8}, A2 = {7^6, 1^1, 3^3, 3^11, 4^4}, A3 =
  {2^2, 7^10}; slice is every statement except statement 6 (x := 18) (lines 1741-1753; the text writes "statement 5,
  corresponding to statement 6^5", line 1751). Without IR, input n = 1 gives a non-terminating slice (Figure 15,
  lines 1755-1764).
- Conditions: TC is defined syntax-directed, "for structured program constructs only" (lines 1694-1695). The
  criterion definition "is somewhat inconsistent"; a minimal one is <x, q, V> (footnote 11, lines 1647-1650).
- Cannot do: "no proof is provided that this is always su[ffi]cient" (line 1769); backward traversal of IR includes
  statements not needed for the value or for termination (Figure 16: statement 6 included needlessly) (lines
  1771-1779).
- Depends on: P49-61, P49-62.
- Place: section 4.1.1, lines 1617-1783.

## P49-74. Dynamic slicing by Gopal's dynamic dependence relations (X-317, C8)
- What it is: dynamic versions of the information-flow relations, taking only the dependences of the branch actually
  executed and unwinding a loop k times, k being the number of executions.
- Law: Figure 17 (lines 1786-1815); dynamic slice for the final value of v: the expressions e with (e, v) in the
  relation for program P (lines 1863-1868). "a simple transitive closure operation, as was used in the static case, is
  insu[ffi]cient" (lines 1859-1861).
- Sizes: Figure 18, input n = 2: expressions affecting x at the end {1, 2, 3, 4, 5, 7} (lines 1870-1875).
- Conditions: for some inputs smaller slices than Korel-Laski (Figure 19 b excludes x := 18) (lines 1884-1890).
- Cannot do: "for certain cases, Gopal's algorithm may compute a non-terminating slice of a terminating program"
  (lines 1879-1883); excludes the final write (line 1875).
- Depends on: P49-64.
- Place: section 4.1.2, lines 1817-1890.

## P49-75. Dynamic slicing on dependence graphs: marked PDG, dynamic and reduced dynamic dependence graphs (X-317, C8)
- What it is: Miller and Choi build a dynamic PDG incrementally on demand: before execution a static PDG, object code
  that writes a log, and an emulation package; programs are split into emulation blocks (typically a subroutine) that
  are re-executed from the log when flowback analysis reaches them. Agrawal and Horgan: (1) mark executed PDG vertices
  and slice statically in the induced subgraph (imprecise: a flow edge between executed vertices may not have occurred);
  (2) mark edges as dependences arise (imprecise with loops: an edge marked once stays marked); (3) a Dynamic
  Dependence Graph with one vertex per occurrence; slice = vertices reaching the criterion. The Reduced DDG merges
  vertices whose transitive dependences map to the same statement set: "a new vertex is only introduced if it can
  create a new dynamic slice".
- Law: lines 1930-2027. RDDG construction without the whole history keeps "(i) for each variable, the vertex
  corresponding to its last de[fi]nition, (ii) for each predicate, the vertex corresponding to its last execution, and
  (iii) for each vertex in the RDDG, the dynamic slice w.r.t. that vertex" (lines 2098-2101).
- Sizes: approach (2) gives the same result as Korel-Laski but needs "only O(n^2) space" against trajectories "in
  principle unbounded in size" (lines 1978-1982). DDG vertices = executed statements, unbounded; number of dynamic
  slices worst case "O(2^n)", program Q_n (sums over subsets) (lines 2001-2012). RDDG: "at most O(2^n) space", slices
  extracted in "O(1)" as vertices carry their slice (lines 2411-2414). Example: four DDG vertices merged into one
  (lines 2021-2027).
- Conditions: the RDDG check "involves some run-time overhead"; RDDG slices have "the same precision" as DDG slices
  (lines 2016-2019). Unmarking edges of earlier iterations "is incorrect" (lines 1975-1976).
- Cannot do: approaches (1) and (2) are imprecise (above).
- Depends on: P49-65, P49-73.
- Place: section 4.1.3, lines 1892-2101.

## P49-76. Interprocedural, composite-data and distributed dynamic slicing (X-317, C8)
- What it is: Agrawal, DeMillo and Spafford use dynamic dependences over memory locations, so globals need nothing
  special and "no alias analysis is required"; call-by-value is a sequence of assignments f_i := a_i before entry
  (Use sets of actuals before entry, Def sets of formals after), value-result adds copies back on exit, reference
  needs nothing. Kamkar et al. compute procedure-level slices (which call sites affect a parameter) on a dynamic
  dependence summary graph of procedure instances with activation and summary-dependence edges; an execution slice is
  the part reaching the criterion; three constructions: static intraprocedural dependences (inaccurate with
  conditionals), all at run time (accurate, recomputed at every call), static inside basic blocks and dynamic between
  blocks. Choi, Miller and Netzer add linking edges for potential dependences, resolved by summaries or at run time.
  Composite data: Korel and Laski treat each element or field as a variable and each allocated object by a unique
  name; Agrawal et al. use compiler memory locations, so only Complete and Partial intersections arise at run time.
  Distributed: Korel and Ferguson record per task a trajectory and rendezvous triples (A, C, B) and add communication
  influence; Duesterwald, Gupta and Soffa's Distributed Dependence Graph has one vertex per statement, static control
  edges, data and communication edges added at run time, with one construction and one slicing process per program
  process; Choi et al.'s parallel dynamic graph has synchronization vertices and edges and finds read/write and
  write/write conflicts.
- Law: lines 2103-2294. Distributed slice of Korel-Ferguson preserves behaviour only "if the rendezvous in the slice
  occur in the same relative order as in the program" (lines 2227-2230); Duesterwald et al. include all input
  statements and replace nondeterministic communication by deterministic communication (lines 2249-2257).
- Sizes: Kamkar et al.: O(P^2) space and time, P executed procedure calls (lines 2416-2420). Duesterwald et al. and
  Cheng: O(n^2) space, slices in O(n^2); per-process slicing O(e_i), communication overhead at most O(e) (lines
  2450-2457).
- Conditions: the combined static/dynamic approach is unclear with composite variables and pointers, needing alias
  analysis at run time (lines 2161-2163, 2474-2477). One vertex per statement makes the distributed DDG inaccurate
  with loops (Figure 16: whole program) (lines 2274-2277); Cheng's dynamic method generalises the marked-vertex approach
  and "yields inaccurate slices" (lines 2279-2285).
- Cannot do: as in the conditions.
- Depends on: P49-73, P49-75.
- Place: sections 4.2-4.4, lines 2103-2294.

## P49-77. Accuracy and cost of dynamic slicing methods, and their combination (X-317, C8)
- What it is: Table 4 (method, executable, interprocedural, data types, interprocess communication) and Table 5
  (orthogonal problems per method). Unlike the static case, executable and non-executable dynamic slices differ: a
  non-executable slice may lack the loop-counter increments.
- Law: "The slices computed by Korel and Laski's algorithm [...] are less accurate than those computed by the
  algorithms by Agrawal and Horgan [...] and Gopal [...] This is due to Korel and Laski's constraint that their slices
  should be executable. Slices of terminating programs, as computed by Agrawal and Horgan and Gopal, may consist of
  diverging programs." (lines 2352-2358). "Apart from the work by Venkatesh 79, there is very little semantic
  justi[fi]cation for any of the methods for computing `non-executable' slices" (lines 2345-2349). Combination: flow-
  concept methods "may be integrated with little problems"; dependence-graph methods differ in graph form (one vertex
  per occurrence vs. static PDG) and in memory locations vs. variable names (lines 2459-2473).
- Sizes: all dynamic methods spend at least O(N) during execution, N executed statements (lines 2390-2394);
  Korel-Laski O(N) trajectory space, O(N^2) flow-concept space, O(N x (v + n)) to build, O(N) per slice (lines
  2401-2406); Gopal O(N) history, O(n x v) relation space, O(N^2 x v^2) time, slice in O(v) (lines 2407-2410);
  Agrawal-Horgan O(2^n) space, O(1) per slice (lines 2411-2414); composite-data adaptations keep the scalar bounds
  (lines 2443-2448).
- Conditions: the tables show only problems addressed, not quality or combinability (lines 2310-2313).
- Cannot do: none stated beyond the above.
- Depends on: P49-73 to P49-76.
- Place: section 4.5, lines 2296-2477.

## P49-78. More accurate slices by transformation beyond deletion (X-317, C8)
- What it is: all methods above delete statements and trace dependences backwards; "if the singular objective is to
  obtain slices that are as small as possible, both of these constraints need to be dismissed". Constant propagation,
  merging conditionals, loop-invariant motion and unrolling give smaller slices; Field and Tip compile programs to the
  Pim graph, optimise it by an algebraic specification oriented as a term rewriting system, and trace a dynamic
  dependence relation for rewriting back from a store expression to the source.
- Law: Weiser: "good source language slicing requires transformations beyond statement deletion" (lines 2504-2505).
- Sizes: Figures 22 and 23: traditional slicing returns the whole program; the accurate slices "have been computed"
  in ASF+SDF (lines 2518-2593).
- Conditions: none stated. Cannot do: none stated. Depends on: P49-61. Place: section 5, lines 2499-2593.

## P49-79. Slicing in debugging: backward and forward slices, dicing, zooming out, algorithmic debugging (X-317, C8)
- What it is: only statements in the slice on a wrong value can have contributed to it; a forward slice shows what a
  faulty statement affects. Dicing: bug likely in slice(y) minus slice(x) when x is right and y wrong. Static slicing
  finds dead code and uninitialised uses. Agrawal zooms out from the failure point by successively larger data and
  control slices and combines dynamic slices by union, intersection and difference. Flowback analysis browses the
  dependence graph interactively. Algorithmic debugging asks the user about units, applied to a slice so that "many
  irrelevant questions can be skipped".
- Law: lines 2597-2660.
- Sizes: none stated.
- Conditions: dicing "is not fail-safe in the presence of multiple bugs, and when computations that use incorrect
  values produce correct values (coincidental correctness)" (lines 2616-2619); combined slices "may produce misleading
  information" in the same cases (lines 2639-2641).
- Cannot do: as in the conditions. Depends on: P49-61, P49-73. Place: section 6.1, lines 2595-2660.

## P49-80. Program differencing and integration by comparing slices (X-317, C8)
- What it is: differencing finds the components of a new version with changed behaviour, "only the program
  components re[fl]ecting changed behavior need to be tested". Horwitz, Prins and Reps integrate variants A and B of
  Base: build PDGs; affected points are vertices whose slice differs from Base; build a merged PDG; check that the
  slices at affected points are preserved in the merge, else the changes interfere; check the merged PDG is feasible,
  else no integration.
- Law: five steps, lines 2681-2698. Affected points via "a forward slice w.r.t. all directly a[ff]ected points"
  (footnote 19, lines 2713-2715). Slices compared "in linear time of the sum of their sizes" without a component
  mapping (lines 2704-2706).
- Sizes: none stated.
- Conditions: a partitioning technique not based on slices "produces more accurate results because semantics-
  preserving transformations can be accommodated" (lines 2672-2674); semantic justification in reference 76; Brouwerian
  algebra restatement proves associativity of consecutive integrations (lines 2700-2711).
- Cannot do: interfering or infeasible merges are refused (lines 2693-2698). Depends on: P49-65. Place: section 6.2,
  lines 2663-2715.

## P49-81. Decomposition slices for change without side effects (X-317, C8)
- What it is: Gallagher and Lyle decompose a program into components by decomposition slices (union of slices on v at
  every output of v and at the end); output-restricted (ORD) slices; statements in more than one ORD slice are
  dependent, others independent; the complement is the program minus the slice's independent statements and outputs.
  Independent statements do not affect the complement's data and control flow, giving rules: delete independent
  statements; add assignments to independent variables, logical expressions and outputs anywhere; new control around
  dependent statements affects the complement.
- Law: definitions lines 2729-2744; rules lines 2746-2756. "Since it is guaranteed that changes to an ORD slice do not
  a[ff]ect its complement, only testing of the modi[fi]ed slice is necessary." (lines 2761-2762)
- Sizes: none stated.
- Conditions: changes to a dependent variable need the slice extended or a new variable (lines 2758-2760).
- Cannot do: none stated. Depends on: P49-61. Place: section 6.3, lines 2718-2762.

## P49-82. Slicing in testing: output-influencing def-use pairs, regression and incremental testing (X-317, C8)
- What it is: each def-use pair must be exercised in a successful test and influence an output (lie in an output
  slice); static, dynamic (merged instances, "slight loss of precision") and hybrid slices (static for one variable
  subset, typically scalars, dynamic for arrays and pointers: "reasonable e[ffi]ciency with reasonable precision").
  Regression testing re-runs only tests executing affected def-use pairs found by backward and forward slices from the
  change. Bates and Horwitz: affected statements are new ones or ones with different slices; tests are reusable for
  statements with the same control slice, proved exercised by the same tests.
- Law: lines 2767-2814.
- Sizes: none stated. Conditions: interprocedural def-use pairs via Kamkar's summary graph (lines 2785-2791).
- Cannot do: none stated. Depends on: P49-73, P49-75. Place: section 6.4, lines 2765-2814.

## P49-83. Other uses: compiler tuning, parallel execution of slices, cohesion, interface slices (X-317, C8)
- What it is: Larus and Chandra find redundant common subexpressions as isomorphic dynamic-slice DAGs of two
  registers, valid on all paths if PC1 dominates PC2 and neither the register nor the inputs change between them.
  Weiser runs several slices in parallel and splices their outputs to keep the original I/O behaviour; the slices
  must "cover" the behaviour; only structured control flow, because reconstruction "becomes unsolvable in the presence
  of irreducible control [fl]ow". Ott and Thuss classify module cohesion by overlap of output slices (disjoint: low;
  shared predicates: control; non-empty intersection and differences: data; large overlap, pipeline: high). Beck and
  Eichmann slice a module to the operations used via an interface dependence graph; Ning et al. add condition-based
  slices.
- Law: lines 2819-2892.
- Sizes: none stated.
- Conditions: condition (iii) of Larus-Chandra "is impossible to verify in general" (lines 2837-2839); Ott and Thuss
  give "no quantitative measures" (lines 2868-2869).
- Cannot do: as in the conditions. Depends on: P49-61, P49-75. Place: sections 6.5, 6.6, lines 2817-2892; conclusions
  (section 7, lines 2894-3043) restate P49-72 and P49-77 and add that dynamic slicing with arbitrary control flow "has
  not been studied yet" (lines 3001-3004). References lines 3053-3330 read; they hold no mechanism.

