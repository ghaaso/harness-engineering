# Reading notes, sources 08 to 10 (continues docs/program/hypotheses/KIT-DECISION-LAYER-2026-12-01.notes.md)

Written by the research session at its window ceiling; to be appended unchanged to the notes file above. Quotes are
exact words as read; slide numbers as printed on the slide, PDF pages for 10.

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
