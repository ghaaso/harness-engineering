# Reading notes for KIT-DECISION-LAYER-2026-12-01 (the designing session's own, kept for hand-over)

Sources: `C:\Users\User\Documents\projects\research-runs\kit-throughput-2026-12-01\sources\`. Page = PDF page (slides: one per page).
Greek letters are lost in the `pdftotext` text of 02, 03, 04; quotes below keep only exact words.

## 01 CMU 15-418 lecture 8, work distribution and scheduling (read in full)
- p3 "Always implement the simplest solution first, then measure performance to determine if you need to do better."
- p6-7 static assignment when "the cost (execution time) of work and the amount of work is predictable"; p8 semi-static: "recent past good predictor of near future", "Application periodically profiles itself and re-adjusts assignment".
- p9 dynamic assignment when "The execution time of tasks, or the total number of tasks, is unpredictable."
- p11-13 granularity: "Useful to have many more tasks* than processors" / "But want as few tasks as possible to minimize overhead of managing the assignment" / "Ideal granularity depends on many factors".
- p15-16 long task last = imbalance; "Schedule long tasks first"; "Requires some knowledge of workload (some predictability of cost)"; splitting the long pole "May not be possible (perhaps long task is fundamentally sequential)".
- p19 "A task is not removed from queue and assigned to worker thread until all task dependencies are satisfied".
- p20 "in the limit, if the system knows everything, use fully static assignment".
- p28 PARALLEL_CUTOFF: "Sort sequentially if problem size is sufficiently small (overhead of spawn trumps benefits of potential parallelization)".
- p29 "'parallel slack' = ratio of independent work to machine's parallel execution capability (in practice: ~8 is a good ratio)"; "But not too much independent work so that granularity of work is too small".
- p45 steal from top: "this is a 'larger' piece of work, so the cost of performing a steal is amortized over longer future computation".

## 02 CMU 15-210, parallel scheduling (read in full)
- p17 greedy = places min(r, p) pebbles each round (symbols lost); p18 proof by simulation: greedy never later than any pebbling.
- p23 lower bound max(W/p, D) [symbols lost]; p24 "Any greedy strategy will take at most" W/p + D rounds; p25 "So greedy is within a factor of 2 of the lower bound."
- p28 parallelism = W/D: "Roughly speaking it's about how many processors can be usefully utilized to speed up the algorithm." / "This is why we strive to reduce SPAN!"
- Assumption: unit-time nodes, DAG known (a node is ready only when all predecessors done); no overhead per node.

## 03 Mitzenmacher and Vassilvitskii, Algorithms with Predictions (read in full)
- p2 binary search from the predicted slot, doubling outward: cost at most 2 log(error); "even an exceptionally bad predictor cannot do much harm."
- p2 ski rental: rent b days then buy: "a simple deterministic strategy will guarantee that she does not spend more than twice as much as she would have had she known the future." Trusting the forecast costs OPT + error: "she can spend arbitrarily more money than if she applies the simple deterministic strategy above."
- p3 consistency / robustness; "there is often a tension between consistency and robustness".
- p5 learned Bloom filter: forecast as a prefilter, a backup filter "prevents any false negatives"; threshold "depends on our test queries being representative of the future".
- p6 what to predict: "predictions should be grounded in reality"; "an approach to fully predict the whole instance would fail the test".
- p8 caching: plugging the forecast in as truth: "allowed for pathological examples where the predictions led the algorithm astray".
- p9 price of misprediction = metric with exact info / metric with predicted info; assumption "if the future is going to look like the past".
- p11 queues: predictors that "keep long jobs behind short jobs most of the time" help most under high load.
- p14 exercise 2: combine two algorithms to get min of both ratios.

## 04 Kumar, Purohit, Svitkina, Improving Online Algorithms via ML Predictions (read in full)
- p2 "The best known deterministic algorithm for ski rental is the break-even algorithm: rent for the first b - 1 days and buy on day b." ratio 2, no deterministic algorithm better.
- p2 "if the predictions are used naively, one cannot ensure robustness".
- p3 Algorithm 1 (buy day 1 iff y >= b) is 1-consistent, ALG <= OPT + error, unbounded ratio when y small and x >= b.
- p3-4 Algorithm 2: if y >= b buy at start of day ceil(lambda b), else at day ceil(b/lambda); ratio <= min{(1+lambda)/lambda, (1+lambda) + error/((1-lambda) OPT)}; (1+1/lambda)-robust, (1+lambda)-consistent; "setting [lambda] close to one is conservative and yields a more robust algorithm" (exact words: "is conservative and yields a more robust algorithm").
- p6 "Note that no algorithm can yield any non-trivial guarantees if preemptions are not allowed." (non-clairvoyant, sum of completion times)
- p6 round robin 2-competitive, optimal; p7 Lemma 3.1: two monotonic algorithms run "in parallel" at rates lambda and 1-lambda give min{alpha/lambda, beta/(1-lambda)}; SPJF ratio 1 + 2 error/n; PRR = SPJF at rate lambda + RR at 1-lambda.
- Assumptions: preemption free and resumable at no cost; one machine; error is L1; no assumption on error distribution.

## 05 Owhadi-Kareshk, Nadi, Rubin, Predicting merge conflicts (ESEM 2019; arXiv 1907.06274; read in full)
- p1 speculative merging = all branch combinations merged in the background; "constantly pulling and merging a large number of branch combinations can quickly get prohibitively expensive" (their reason to predict).
- p5 Table I, feature set 1, simultaneously changed files: "If the value of this feature is zero, no conflict can occur."; p7 "the chance of conflicts is zero if there are no simultaneously changed files"; importance 0.93-0.98 (p8 Table IV).
- p6 base rate 21,734 of 267,657 (8.12 %). p9-10 safe class precision 0.97-0.98, recall 0.93-0.96; conflict class precision 0.48-0.63, recall 0.68-0.83; p10 predictor "as a pre-filtering step for speculative merging".
- Limits: features of finished branches (known only after the work); textual conflicts only; p10 "We do not consider the chronological order"; per-language classifiers.
- Counterexample for us: at tens of units an exact pairwise check of committed work costs milliseconds, so the predictor's reason (cost of checking all pairs) does not hold once work exists.

## 06 Rocha and Borba, Using acceptance tests to predict merge conflict risk (EMSE 28:27, 2023; read in full)
- p3 risk = two tasks change common files; "We predict that there is no risk of a merge conflict if the intersection between two TestI is empty."
- p2 "false negatives could lead to unexpected conflicts"; false positives "discourage but do not prevent parallel tasks"; p10 lower precision means "the team would unnecessarily delay work on a task."
- p20 Table 4: 3,712 of 6,360 pairs (58.4 %) changed a common file; 37.6 % of risky pairs share only files outside the tests' reach.
- p20 Table 3: intersection >= 1 flags 96.70 % of pairs, precision 0.59, recall 0.98. Computed: flagged risky share 0.59 vs base 0.584; unflagged ~210 pairs, ~74 risky (35 %): little separation at this base rate.
- p18 odds ratio 2.07; p25 intersection size vs common files Spearman 0.21; p26 Table 10 history-based TextI precision 0.75, recall 0.46.
- p9 TestI(T175) 21 files, 4 changed. p24 conflicts outside the intersection through dependence ("semantic conflicts").
- p28 rank candidates by "the sum of the size of its intersection values related to each ongoing task"; threshold "optimistic (emphasis on precision ...) or pessimist strategy (emphasis on recall ...)". p32 "there is no solution to extinguish merge conflicts".

## 07 CMU 15-418 lecture, transactional memory (read in full; slide numbers as printed = PDF page + 1 from page 22 on)
- slide 34: "Data versioning (ALLOWS transaction to abort)"; "Conflict detection and resolution (WHEN to abort)".
- slide 38 eager: "Good: faster commit (data is already in memory)"; "Bad: slower aborts, fault tolerance issues"; lazy: "Good: faster abort (just clear log), no fault tolerance issues"; "Bad: slower commits".
- slide 39 read set / write set; read-write and write-write conflicts. slide 40 pessimistic: "might as well do it now to avoid wasted work."; "Contention manager" decides to stall or abort.
- slide 42 optimistic: detect at commit; "On a conflict, give priority to committing transaction"; "Several STM systems use optimistic for reads and pessimistic for writes".
- slide 44: eager "Good: Detect conflicts early (undo less work, turn some aborts to stalls)"; "Bad: no forward progress guarantees"; lazy "Good: forward progress guarantees"; "Bad: detects conflicts late, can still have fairness problems".
- slide 45 granularity: object "Bad: false sharing on large objects (e.g. arrays)"; "Can mix and match to get best of both worlds". slide 46 "Optimal design remains an open question".
- slides 57-58 TSX: "TSX does not guarantee progress"; "Writing fallback paths still require locks" (a fallback path is needed).

## 08 CMU 15-445 lecture 17, concurrency control theory (Fall 2025; read in full)
- slide 7 strawman: "Before a txn starts, copy the entire database to a new file and make all changes to that file." / "If the txn completes successfully, overwrite the original file with the new one." / "If the txn fails, just remove the dirty copy."
- slide 15 shadow paging: "Make modified pages visible to other txns only when the txn successfully commits." "Instant recovery after a crash!"
- slide 18: "Pessimistic: Do not let problems arise in the first place." "Optimistic: Assume conflicts are rare; deal with them after they happen."
- slide 29: "If each transaction preserves consistency, every serializable schedule preserves consistency."
- slide 30: "Two operations conflict if: They are by different transactions, They are on the same object and one of them is a write."
- slide 34: "This is to check whether schedules are correct. This is not how to generate a correct schedule."
- slide 36: "A schedule is conflict serializable iff its dependency graph is acyclic."
- slide 43: the DBMS does not "understand the meanings of the operations or the data"; "Conflict Serializability is what systems support because it can be enforced efficiently."

## 09 CMU 15-445 lecture 19, timestamp ordering and optimistic control (Fall 2025; read in full)
- slide 5: "If you assume that conflicts between txns are rare and that most txns are short-lived, then forcing txns to acquire locks adds unnecessary overhead."
- slide 9: OCC "creates a private workspace for each txn"; at commit it "compares workspace write set to see whether it conflicts with other txns"; "If there are no conflicts, the write set is installed into the "global" database."
- slide 10: phases Read, Validation, Write.
- slide 13: "Original OCC algorithm uses serial validation."
- slide 14: "Backward Validation: Check whether the committing txn intersects its read/write sets with those of any txns that have already committed." (marked "More Common")
- slide 17: WriteSet(T1) intersected with ReadSet(T2) empty (symbol form). slide 18: "T1 must abort even though T2 did not modify the database."
- slide 24: "Use a global latch to limit a single txn to be in the Validation/Write phases at a time."
- slide 25: "OCC works well when the number of conflicts is low"; "Txns access disjoint subsets of data."; problems: "High overhead for copying data locally." "Validation/Write phase bottlenecks." "Aborts are more wasteful than in 2PL because they only occur after a txn has already executed."
- slide 28: "Conflict serializability on reads and writes of individual items guarantees serializability only if the database's set of objects is fixed."
- slides 29-30 re-execute scans: "Run queries again at commit to see whether they produce a different result to identify missed changes."
- slide 48: "There is no one protocol that is always better than all others..."

## 10 Benoit and others, "Checkpointing à la Young/Daly: An Overview" (IC3 2022, hal-03830322; PDF pages; read in full)
- p2: "taking too many checkpoints leads to high overhead, especially when there are few failures while taking too few checkpoints leads to a large re-execution time after each failure." Young/Daly period sqrt(2 mu C): mu "is the application MTBF (Mean Time Between Failures)", C "is the checkpoint duration".
- p3: waste C/W failure-free plus (1/mu)(D + R + W/2) failure-induced; "both sources of waste, failure-free and failure-induced, should be balanced in the optimal solution"; assumes W an order of magnitude above C, D, R.
- p4: for non-memoryless failures "the optimal checkpoint strategy is unknown"; Weibull shape below 1: periodic not optimal. Overlap with slowdown factor: the formula "becomes" sqrt(2 mu C/(1 - omega)) (symbols lost). [The deliverable also quotes p4 "one should checkpoint all the time if checkpointing is free!": verify by grep before use.]
- p5: fork-join of 300 tasks: "checkpointing each task à la Young/Daly is not good enough!"; added checkpoints cut E(all-tasks) from >14 h to <12.75 h. Task systems: "checkpoint every task" de-facto standard; recovery "only requires the re-execution of the task(s) that were executing when the failure stroke".
- p6: linear chains by dynamic programming (Toueg and Babaoglu); heuristic "checkpoint at the end of the current task as soon as the total work executed since the last checkpoint exceeds the quantity" sqrt(2 mu C); general workflows: expected makespan #P-complete; CkptAll against CkptNone.
- p6-7 unknown MTBF: "There is no other solution than to learn the value of μ by trial and error" (halve after a failure, double after quiet periods; deliverable quotes "the next estimate is either half or twice the current one": verify by grep). Heuristic [56]: "The checkpoint period is dynamically adjusted so that the aggregate checkpointing cost always equals the expected rework cost after failure recovery."
- p7: unknown C under I/O contention; one I/O token at a time.
- p7-8 silent errors: detection latency; "if the error stroke before the last checkpoint, and is detected after that checkpoint, then the checkpoint is corrupted"; "perform a verification just before taking each checkpoint"; W = sqrt(mu_silent (V + C)); intermediate verifications pay when V much below C; detectors have limited recall and precision. [Deliverable quotes "is corrupted and cannot be used to restore the application": verify by grep.]
- p9: failures come in cascades, against the independence assumption.
