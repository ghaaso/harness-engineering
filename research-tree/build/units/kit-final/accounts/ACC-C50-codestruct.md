# Account C50: the structure of code and of work (kit final design, step 2)

Reader C50 (Opus), 10 December 2026, under `research-tree/build/briefs/KIT-FINAL-STEP2-READ.md`. It finishes the text
that reader P50 read but could not write up (`ACC-P50-codestruct-HANDBACK.md` lines 10, 16-19). In the field's own
terms only: no judgment, no design, nothing carried over.

| id | key | text | lines in plain copy | lines read | entries |
|---|---|---|---|---|---|
| X-337 | LANE-C.md | Field file of the earlier round, lane C; `harness-engineering/research-tree/build/units/kit-speed/arch/LANE-C.md` (a markdown file; it is its own plain copy) | 584 | 1-584 | 24 (C50-1 to C50-24) |

**The text is secondary.** It reports eleven teaching texts (T1-T11), twelve held sources (H1-H12) and seven papers
(O1-O7) (ledger, lines 318-361). Every entry below is second-hand: it gives what LANE-C says a source holds, with
LANE-C's own line range, and the source's place as LANE-C names it. LANE-C's verdicts on a design (the "Forces",
"Rules out", "For a coding job", "For model sessions" and "Which assumption fails for the kit" parts; sections B, D, E
and the judgment in F) are left out.

**Sources LANE-C reports that the field's accounts already hold from the source itself, so no entry is written here:**
T1 MIT 6.189 (P52-41 to P52-59), T2 CS243 (P49-6 to P49-14), T3 CMU 15-210 (P52-97 to P52-104), T4 Skyframe (P51-51 to
P51-57), T5 Salsa (P49-1 to P49-5), T6 rust-analyzer (P52-60 to P52-77), T7 Software Engineering at Google ch. 22
(P51-58 to P51-70), T8 impact-analysis lecture (P52-1 to P52-27), T9 Aider (P52-105 to P52-111), T10 stack graphs
(P51-71 to P51-76), T11 York slicing (P51-77 to P51-80; LANE-C line 34: "Changed no principle"), H10 heartbeat (P51-29
to P51-39), O1 build systems a la carte (P49-29 to P49-60), O2 CodePlan (P50-23 to P50-33), O4 Agentless (P50-34 to
P50-42), O5 Crystal (P49-15 to P49-28), O6 Zimmermann (P51-1 to P51-16), O7 LLM-Modulo (P51-40 to P51-50). The phrases
and figures LANE-C quotes from these (for example T2's "in practice, we rarely need", T7's "counterintuitively
decreases" and "nearly free", T8's "is in fact useless" and "Gurus rarely exist", O1's "more cells dirty", H10's "50x")
were searched for and found in those entries; LANE-C gives nothing beyond them except C50-7 below.

**What is new here:** Graham 1966 (H9), which the field's accounts hold from its abstract only (P52-40); LLMCompiler
(O3), held in another field's account from a collector's page (P12-34) and in P52-33 from an audit; the owner's
learning files (H1-H3); the owner's file-prediction track (H5, H6); the owner's counts of past jobs (H8).

**Not fetched, as LANE-C records it** (lines 336-337): Notkin's slicing lecture (a sign-in page), Reps' reachability
slides (HTTP 403), Edinburgh's dependence lecture (HTTP 410). **Fetched and not read by LANE-C's sessions** (lines
359-361): O5, O6, O7.

---

# H9. Graham 1966, multiprocessing anomalies (reported in LANE-C section 2.4 and A1)

## C50-1. List scheduling: a fixed priority list on identical processors (X-337, LANE-C, Graham 1966)
- What it is: n identical processors; tasks with a partial order (precedence) and times; a fixed priority list L.
  "Whenever a processor is free it takes the first task in L whose predecessors are done; it is idle only when no task
  is ready. No task is interrupted." (lines 440-442)
- Law: the rule as quoted (lines 441-442).
- Sizes: none stated.
- Conditions: identical processors; no task interrupted (lines 440-442).
- Cannot do: "The model has no cost for starting a task, no wrong precedence, no redo." (line 451)
- Depends on: none.
- Place: LANE-C lines 440-442 (Graham, mechanism). Second-hand.

## C50-2. The chain argument: within 2 - 1/n of the best without any task's time (X-337, LANE-C, Graham 1966)
- What it is: for any list, whenever a processor is idle, some other processor is working on a task of one chain of
  the partial order; so the finish is bounded by total work over n plus most of the longest chain. A greedy dispatcher
  that never idles while work is ready reaches this "without knowing any task's time"; what it needs is which tasks are
  ready and that nothing ready waits.
- Law: "the finishing time is at most the total work over n plus (n-1)/n of the longest chain"; hence "within a factor
  2 - 1/n of the best schedule" (lines 444-446).
- Sizes: factor 2 - 1/n (line 446).
- Conditions: a free processor always takes a ready task (lines 446-447).
- Cannot do: see C50-3 and C50-4.
- Depends on: C50-1.
- Place: LANE-C lines 443-447, "the chain argument, p. 1567-1571" as LANE-C gives it. LANE-C line 44 also cites Graham
  with T3 for the greedy bound, and line 48 adds from T3 that the proof uses only which nodes are ready, so it holds for
  a graph that unfolds while it runs. Second-hand.

## C50-3. More workers can lengthen the finish (anomalies) (X-337, LANE-C, Graham 1966)
- What it is: same name as P52-40, which holds only that adding workers can lengthen the finish. LANE-C adds: shortening
  every task, relaxing the precedence, or adding processors "can each make the finish *later*", and the factor of the
  anomaly is bounded and the bound is reached.
- Law: "the factor is bounded by 1 + (n-1)/n' and the bound is reached (examples 5 to 8)" (lines 448-449); n' is the
  changed number of processors as LANE-C writes it (no definition in LANE-C).
- Sizes: bound 1 + (n-1)/n' (line 449).
- Conditions: "no greedy order is guaranteed better than another without times" (lines 50-51; LANE-C marks this
  "Graham, no teaching text"). LANE-C line 456: dropping dependencies "does not always help even when it is safe" (its
  reading of the anomaly).
- Cannot do: none stated beyond the above.
- Depends on: C50-1.
- Place: LANE-C lines 448-449 (examples 5 to 8 of Graham), 50-51. Second-hand.

## C50-4. Choosing the list well needs the times; longest remaining chain first (X-337, LANE-C, Graham 1966)
- What it is: a better list than an arbitrary one needs the tasks' times; even the list ordered by longest remaining
  chain first does not close the gap to the best.
- Law: with "longest remaining chain first" the ratio to the best "is still up to 2 - 2/(n+1)" (lines 449-451).
- Sizes: 2 - 2/(n+1) (line 450).
- Conditions: "(concluding remarks)" of Graham as LANE-C places it (line 451).
- Cannot do: the model has no start cost, no wrong precedence, no redo (line 451).
- Depends on: C50-1, C50-2.
- Place: LANE-C lines 449-451. Second-hand.

# O3. Kim and others, "An LLM compiler for parallel function calling", ICML 2024 (reported in LANE-C section 2.8)

LANE-C's first session read sections 1, 2.2, 3, 4 and 6 of it, about 25,000 of 118,846 bytes (line 357).

## C50-5. A planner's dependency graph of calls, dispatched as soon as inputs exist (X-337, LANE-C, O3 LLMCompiler)
- What it is: same name as P12-34 (another field's account, from a collector's page). LANE-C adds the mechanism's
  parts: a planner model writes the task list with placeholders ("$1, $2") for outputs of earlier tasks, "which fixes a
  directed acyclic graph"; a task fetching unit, "with no model", dispatches every task whose placeholders are filled
  ("a greedy policy") and substitutes the values; an executor runs dispatched tasks at once. Streaming: the planner's
  tasks are dispatched as each is written, not after the whole plan. Replanning: the executor's results go back to the
  planner, which writes a new set of tasks, until the answer is reached.
- Law: dispatch when every placeholder of a task is filled (lines 567-568).
- Sizes: none stated in LANE-C (P52-33 holds the streaming gains 1.30, 1.01, 1.03 from the audit).
- Conditions: streaming "helped where the tool took long and not where the tool was short (4.2)" (lines 572-573). The
  plan's correctness "rests on the planner model and on in-context examples supplied by the user per problem (4.1)"
  (lines 577-578).
- Cannot do: see C50-6.
- Depends on: none.
- Place: LANE-C lines 566-573, 577-578 (O3 sections 3, 4.1, 4.2); line 266 gives the chain "planner -> greedy
  dispatcher -> executors -> replanner". Second-hand.

## C50-6. Independence as data flow only; a plan that cannot be fixed needs replanning (X-337, LANE-C, O3 LLMCompiler)
- What it is: in O3 a task depends on another "exactly when it uses its placeholder". The tasks are calls without
  shared state (searches, arithmetic, an agent on a sub-question); "nothing in the scheme expresses two tasks that touch
  the same file" (LANE-C's statement). A plan that cannot be fixed in advance needs a replanning round, "which
  serialises again".
- Law: quoted from O3: "for more complex branching it may be better to do a recompilation or replanning" (lines
  576-577).
- Sizes: none stated.
- Conditions: calls without shared state (lines 574-576); LANE-C line 309: "LLMCompiler's independence is data flow
  between calls without shared state (O3)".
- Cannot do: express a dependence that is not a value passed from one call to another (lines 574-576).
- Depends on: C50-5.
- Place: LANE-C lines 574-578, 309. Second-hand.

# H10. Heartbeat scheduling, PLDI 2018 (reported in LANE-C section 2.5)

## C50-7. Heartbeat promotion: threads created only at a beat (X-337, LANE-C, H10)
- What it is: same name as P51-29, which holds the mechanism and its bounds from the paper. LANE-C adds two of the
  paper's claims as it reports them: the bound holds for every nested-parallel program and "cannot be defeated by
  adversarial programs", with no size prediction and no tuning.
- Law: overhead and span as in P51-30 and P51-31; LANE-C restates them: work at most (1 + cost/N) times the raw work,
  span at most (1 + N/cost) times the fully parallel span (lines 471-473).
- Sizes: overhead about 1/k, "5 % at k = 20" (line 473).
- Conditions: the bound "rests upon promoting the oldest possible frame" (line 474); it needs parallel slack, "work
  over span well above k times the processors" (lines 476-477).
- Cannot do: "It assumes the parallel structure is written in the program (the forks are given); it decides only
  *when* latent parallelism becomes real." (lines 475-476)
- Depends on: none.
- Place: LANE-C lines 471-477 (H10 p. 3). LANE-C read pages 1-3 only (line 352). Second-hand.

# H1 to H3. The owner's learning files (reported in LANE-C section 2.1)

LANE-C (lines 371-372): "Only the entries that bear on knowing the structure of a job are drawn out here; the files
themselves are the record." The entry numbers (N, D, R) are those of `docs/program/learning/MECHANISMS-NEURAL.md`,
`MECHANISMS-DATA.md` and `MECHANISMS-REASONING.md` (ledger lines 343-345). LANE-C's applications of each to work are
left out.

## C50-8. A prediction about a set of files is a relation between the query and each file (X-337, LANE-C, N 9.7, 9.8)
- What it is: "Two files with the same surroundings get the same vector from any model that builds one vector per
  file, and a score built from two such vectors cannot prefer either."
- Law: as quoted (lines 374-375).
- Sizes: none stated.
- Conditions: the remedy that carries to a new repository: "mark the asked-about things inside the computation (N 9.10,
  'marking the root'), anchor distances (N 10.5), or the relation entering the attention score (N 12.7)" (lines
  376-377).
- Cannot do: a one-vector-per-file model cannot separate two files with the same surroundings (lines 374-375).
- Depends on: none.
- Place: LANE-C lines 373-377 (N 9.7, 9.8, 9.10, 10.5, 12.7; "the comparison's demand R1"). Second-hand.

## C50-9. Counts must survive: a mean or a softmax cannot count (X-337, LANE-C, N 9.5)
- What it is: an aggregation by mean or softmax loses how many there were; LANE-C notes change coupling is a count.
- Law: "a mean or a softmax cannot count" (line 378).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: as the law.
- Depends on: none.
- Place: LANE-C line 378 (N 9.5). Second-hand.

## C50-10. No identities: a lookup table per item says nothing about an item it has not seen (X-337, LANE-C, N 9.10, 13.7)
- What it is: "a lookup table per file says nothing about a file or a repository it has not seen"; a per-repository
  embedding serves only if "fitted inside that repository from its own history".
- Law: as quoted (lines 379-381).
- Sizes: none stated.
- Conditions: holds for a node that must work on any codebase (line 380).
- Cannot do: generalise to unseen files or repositories (line 379).
- Depends on: none.
- Place: LANE-C lines 379-381 (N 9.10, 13.7). Second-hand.

## C50-11. Transfer is proved only inside one family of graphs, and is worse for small graphs (X-337, LANE-C, N 8.2, 8.4)
- What it is: a graph model's transfer is shown only within one family of graphs; small graphs transfer worse.
- Law: none stated.
- Sizes: none stated.
- Conditions: "Two people's repositories are not known to be one family" (lines 382-383; LANE-C's statement).
- Cannot do: transfer outside one family of graphs is not proved (line 382).
- Depends on: none.
- Place: LANE-C lines 382-383 (N 8.2, 8.4). Second-hand.

## C50-12. A dependency can be refuted by data, never proved by it (X-337, LANE-C, D 4.2)
- What it is: an observed counterexample shows a dependency (or an independence) false; no amount of data proves one.
- Law: "A dependency can be refuted by data, never proved by it" (line 384).
- Sizes: none stated.
- Conditions: LANE-C A4 (lines 75-81) sets this beside the compiler texts: analysis in a domain it decides (affine
  indices) can prove independence (T2 15, 8), while data (history, past jobs) can only refute (D 4.2).
- Cannot do: prove a dependency from data (line 384).
- Depends on: none.
- Place: LANE-C lines 384-385, 75-81. Second-hand.

## C50-13. The lossless-join test: a split is safe only if the shared part determines one side (X-337, LANE-C, D 4.3, 4.8)
- What it is: two parts of a table can be joined back without spurious rows only when what they share determines one
  side; a split whose shared part determines neither side "gains rows".
- Law: "A split is safe only if the shared part determines one side (D 4.3, 4.8: the lossless-join test)" (line 386);
  a split whose shared part determines neither side "gains rows" (lines 388-389).
- Sizes: none stated.
- Conditions: none stated. (LANE-C's reading of it for splitting work is marked by LANE-C itself "as analogy, not as a
  result of the source", lines 386-387; left out.)
- Cannot do: none stated.
- Depends on: none.
- Place: LANE-C lines 386-389 (D 4.3, 4.8). Second-hand.

## C50-14. Facts known at different times belong in different tables (X-337, LANE-C, D 4.4)
- What it is: facts that become known at different moments are stored apart.
- Law: "Facts known at different times belong in different tables" (line 390).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: LANE-C lines 390-392 (D 4.4). Second-hand.

## C50-15. All of the data is still a sample (X-337, LANE-C, D 1.2)
- What it is: a complete record of what happened is still a sample of what could happen; a model fitted to it carries
  the habits of whoever produced it.
- Law: "All of the data is still a sample" (line 393).
- Sizes: LANE-C names "the owner's 564 jobs" as "one person's convenience sample" (lines 393-394).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: LANE-C lines 393-394 (D 1.2). Second-hand.

## C50-16. Only what was known at the moment of the question (X-337, LANE-C, D 9.1, 9.4)
- What it is: a predictor used at a moment may read only what existed at that moment.
- Law: "a predictor used before the work may read only what exists before the work" (lines 395-396).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: LANE-C lines 395-396 (D 9.1, 9.4). Second-hand.

## C50-17. A plan fixed before the run cannot adapt to what is found (X-337, LANE-C, R 2.1)
- What it is: a plan made before execution does not take in what execution discovers.
- Law: "A plan fixed before the run cannot adapt to what is found" (line 397).
- Sizes: none stated.
- Conditions: none stated. LANE-C A7 (line 113) cites R 2.1 beside T8 5's change-propagation loop.
- Cannot do: as the law.
- Depends on: none.
- Place: LANE-C line 397 (R 2.1). Second-hand.

## C50-18. Splitting past the problem's own joints; outline-then-expand ignores dependencies between points (X-337, LANE-C, R 3.1)
- What it is: a decomposition finer than the problem's natural joints adds redundant or wrong branches; an outline
  whose points are each expanded on its own "ignores dependencies between points" (the overview's critique of
  outline-then-expand).
- Law: as quoted (lines 397-399).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: LANE-C lines 397-399 (R 3.1). Second-hand.

## C50-19. Planning plus execution with no verification lets errors compound (X-337, LANE-C, R 7.4)
- What it is: without a check between planning and execution, an early error is carried into every later step.
- Law: "planning plus execution with no verification lets errors compound" (lines 399-400).
- Sizes: none stated.
- Conditions: none stated. LANE-C A13 (lines 171-177) cites R 7.4 beside T8 5.1 ("Gurus rarely exist and comprehensive
  test suites are generally incomplete") and T2 28.
- Cannot do: none stated.
- Depends on: none.
- Place: LANE-C lines 399-400 (R 7.4). Second-hand.

## C50-20. A judge of the same kind as the generator is a self-judge (X-337, LANE-C, R 5.4)
- What it is: a checker of the same kind as what it checks shares its blind spots.
- Law: "a judge of the same kind as the generator is a self-judge" (lines 400-401).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: LANE-C lines 400-401 (R 5.4). Second-hand.

# H5 to H7. The owner's file-prediction track (reported in LANE-C section 2.2 and A12)

## C50-21. A ranker of the files a change will touch, from history counts, imports and folders (X-337, LANE-C, H6)
- What it is: files ranked by history counts ("joint change weighted by one over the commit's size"), imports and
  folders, read by trees, measured on the owner's repositories. Counting is "the floor every learned form stayed within
  about 0.015 of".
- Law: co-change weight one over commit size (lines 405-406).
- Sizes: pooled precision at 10 on the change question "about 0.14 (the trees test, H6)" (lines 407-408); "about one
  in seven of the top ten is right" (lines 413-414; also line 167); the trees' top 200 hold "79 to 99 %" of right files
  (line 408, count (b)); right files with no history and no link that it cannot reach: "30, 66 and 21 % by repository"
  (lines 414-415); three repositories, all in training (line 415); every learned form within about 0.015 of counting
  (lines 406-407, 291).
- Conditions: ranks by history "where history exists" (lines 411-412); it predicts the files of the final change
  (line 418).
- Cannot do: "name the few right files with high precision"; reach right files with no history and no link; transfer
  "is not shown (three repositories, all in training)" (lines 413-415).
- Depends on: none.
- Place: LANE-C lines 405-415, 167, 291 (H6). Second-hand.

## C50-22. Ties between right files are common and weak (X-337, LANE-C, H6 count (a))
- What it is: most right files are tied to another right file by a link or an earlier joint change, but being tied to
  a top-ranked file raises a file's chance of being right only a little.
- Law: none stated.
- Sizes: "86 to 95 % of right files are tied (by a link or earlier joint change) to another right file"; "a file tied
  to a top-10 file is right only 1.7 to 2.7 times as often as others" (lines 409-410).
- Conditions: on the owner's repositories (lines 405-406).
- Cannot do: none stated.
- Depends on: C50-21.
- Place: LANE-C lines 409-410 (H6, count (a)). Second-hand.

## C50-23. GREPO: issue text to code locations with query-relative anchors (X-337, LANE-C, H5)
- What it is: graph networks map issue text to code locations, with anchors relative to the query, over an extracted
  subgraph of the repository.
- Law: "a right node outside the extracted subgraph cannot be recovered" (line 417).
- Sizes: 86 Python repositories (line 416).
- Conditions: the right node must lie inside the extracted subgraph (line 417).
- Cannot do: recover a right node outside the subgraph (line 417).
- Depends on: none.
- Place: LANE-C lines 416-417 (H5; "read in full by an earlier session"). Second-hand.

# H8. The owner's counts of past jobs (reported in LANE-C section 2.3)

## C50-24. The measured shape of past jobs: files, writes, the front, the largest piece, waits (X-337, LANE-C, H8 counts 13-15)
- What it is: counts of the owner's 564 past jobs of how work was split among files, writers and threads, and where
  time went. A record of measurements, not a mechanism; given for its sizes.
- Law: none stated.
- Sizes (each LANE-C's line): one-file jobs 191 of 564 (34 % of jobs, 14 % of hours); files per job median 3, mean 7;
  51 median over 240 minutes (line 425). 78.6 % of files written once; 1.7 % written by more than one thread (count 15,
  item 5; line 426). The front (lead alone before the first write) 12 % of W pooled, 51 % in jobs under 7 minutes; 84 %
  model time; 10 % of it look-up turns (count 15, item 1; lines 427-428). The largest piece 2.1 times the mean piece in
  median (6.3 over 240 minutes), 21 % of the work after the front pooled (count 15, item 5; lines 429-430). Long
  commands (over 60 s) 21.6 % of W; a thread waiting alone on one command 15.8 % (count 15, item 3; line 431). Writing
  turns 16 % of W model time; 62 % of write turns write a whole file (count 14, item 4; line 432). A helper's time to
  its first write: median 209 s over 13 turns, 78 % model time; reading 0.3 % of it; launch 3.8 s; a session at work
  reaches its next new file in 44 to 60 s (count 13, 6b; lines 433-434). Shell writes 10.2 % of W (count 15; line 86).
- Conditions: one person's jobs (line 394).
- Cannot do: "Not counted anywhere: which pieces of a past job were independent of each other; the read and write sets
  of pieces; how much of a piece's time is understanding shared with other pieces" (lines 435-436). Also not counted: a
  helper's start cost apart from its piece's own work (line 129); the true span of any past job (line 61); how often a
  large piece could be split below the file (line 232).
- Depends on: none.
- Place: LANE-C lines 425-436, 86, 61, 129, 232 (`units/kit-speed/MEASUREMENTS.md` lines 205-434 as the ledger names
  it, line 350). Second-hand.
