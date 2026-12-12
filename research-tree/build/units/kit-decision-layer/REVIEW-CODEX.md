<!-- Pasted by the owner into session c8f034ae on 2026-12-01: the second model's review (Codex), written from
REVIEW-HANDOFF.md. Kept verbatim. The paste ends in the middle of finding 4 ("would persist the following."); the rest
was not pasted. -->

**Verdict.** Keep the deterministic dispatcher as a hypothesis. The design as written cannot guarantee correct acceptance, cheap recovery, or broad speed-up.  
**What breaks.** A full batch check can approve a lost fix. A clash caught immediately can cost a whole session. The split and scheduling proofs cover narrower machines than the kit implements.  
**Confidence.** High on those counterexamples and on D1’s conditional arithmetic. The share of real jobs that benefit, the token savings, and the size of any speed-up are unknown.

# Adversarial review of the Harness Kit decision layer

1 December 2026 · Independent review by Codex. Fable 5.2 Extra was unavailable in this session. Decision and section references refer to the 1 December design. Source numbers match its §6. Page numbers refer to the local PDFs, and slide numbers are the numbers printed on the slides. Numerical examples below are constructed unless identified as measurements.

The kit assigns coding units to model sessions in private Git worktrees and lands them through one serial check. D1 decides when to split, D2 how wide to run, D3 which unit goes next, D4 which units may run together, D5 how to handle clashes, D6 where to save, D7 when to stop or retry, and D8 what to accept.

## Breaks the design

### 1. The full suite can pass the batch policy while an accepted fix is broken

**Where.** D8, §2, and the use of D8 as a backstop in §5.

| Revision | Actual failing tests | What the gate sees |
|---|---|---|
| Batch start | A, B | Both failures are allowed. |
| After unit 1 | B | Target A passes. The kit removes A from its current failing set. |
| After unit 2 | A | Target B passes. A regressed through a dependency absent from the recorded coverage. A is unselected. The build passes. |
| Batch close | A | The full suite **observes A fail**. Comparing with the batch-start set finds zero new failing IDs. Both landings stand. |

This needs two deterministic tests, a correct full-suite runner and one selection miss. Even an exact batch-start baseline loses the obligation created by an intervening fix. Also, a previously unexecuted test’s result at the current revision is unknown. Calling the incrementally updated set `F(M)` exact hides that distinction.

**Repair.** Track the tests and acceptance conditions each landing promises to keep passing, keyed by stable identity and revision. Apply passing obligations to every later batch result. Validate that the expected tests actually ran, including formerly failing targets that could disappear, skip, or have their assertions weakened. Keep tentative landings on an integration ref. Publish the exact tested tree only after the batch audit, with an atomic check that the destination still has the expected parent. Record provisional and published outcomes separately.

One rerun on main cannot classify flakiness. A candidate failure followed by a passing main run fits both a deterministic regression and an intermittent failure. A failing main run can coexist with a worse candidate. Preserve the two outcomes, repeat on both immutable revisions under matched conditions when warranted, and give inconclusive results a defined disposition. Bisection also needs a reproducible predicate with a monotone boundary to isolate a first bad prefix. Two independent changes can *each* break the same test. Reverting the first leaves the second failure in place. An intervening fix, a dependent landing, or a flaky run further defeats the one-bisect, one-revert, one-redo claim. Rebuild from the last audited tree and revalidate dependent candidates when isolation fails.

### 2. D5 bounds the time to notice some clashes. Its rollback can erase the whole branch’s useful work

**Where.** D4–D6, §2, and the one-interval claim in §§1 and 5.

Older unit A and younger unit B start from the same revision. B changes a line in turn 1 and spends 19 more turns implementing and testing code that depends on its choice. At A’s next save, A changes that line incompatibly for the first time. The very first eligible merge check detects the clash. D5 sends B to the save **before B first touched the file**. That is B’s starting revision. Twenty turns are at risk even though detection took one check. The number 20 can be made arbitrarily large. Keeping the commits makes salvage possible. It supplies no upper bound on the amount of reasoning or code that must be redone. The kit’s own record w1-0404 already limits its checkpoint argument to work independent of earlier reads.

The same problem can escape text detection entirely. A chooses milliseconds for a persisted expiry field. B reads the old seconds contract and implements a reader in a different file. Both unit tests round-trip local fixtures. Git merges cleanly. A cross-version fixture could find the bug at batch close. Without that fixture it can ship. A later symptom may force B and its dependents to redo whole units. Serial commit order proves the order of Git trees. Database validation needs observed read/write sets, and its consistency result assumes each transaction preserves the invariant. Re-running selected tests does not replay B’s original reads. The learned Bloom filter’s backup holds every missed member of a **fixed, known set**. The kit has no such inventory of semantic defects. [03 p. 5, 07 slides 39–44, 08 slides 29–30 and 43, 09 slides 14, 17 and 28–29]

**Repair.** Preserve both tips. Try rebasing the newest recoverable work and validating the affected contract before discarding earlier turns. Track the revision of shared schemas, generated inputs and declared interfaces. Check those versions and run cross-unit contract tests at the first dependent save. Distinguish a saved tree, a clean trial merge, a passing target, and an audited integration. Set an explicit budget for recovery and cascaded rebases. The honest worst case includes all dependent work since the bad assumption. For duplicate fixes, test the target on the earlier landing **alone** before closing B. Testing B’s rebased tree can pass because it still contains B’s own fix.

Even Git’s answer is specific to the trees, merge base, strategy, and options used. The “shared filename first” filter can skip a structural conflict when one side adds a file `api` and the other adds `api/schema`. The changed leaf-path sets are disjoint, yet both paths cannot coexist as written. Trial-merge the actual candidate trees at integration, including paused and queued work when it returns. At 16 live tips there are 120 unordered live pairs. Checks against historical landings, repeated saves and repeated per-file invocations add work beyond that count. The millisecond cost needs measurement. Source 05 measured textual merge scenarios from human repositories. [05 pp. 1, 5–6, 8 and 10]

### 3. The validator can certify a plan that omits the user’s request

**Where.** D3–D4, D8 and “The place of the model”, §2. Also the claimed domain of the solo fallback in §§3 and 5.

Suppose the request is to import two date formats and preserve timezone offsets. The model proposes units for the two formats. Their named files exist, their distinct checks fail at the base, and their DAG is acyclic. Both fixes pass. No unit preserves offsets. The validator accepts the plan, and its entire forecast can remain wrong after the last test. Conversely, a new feature may need new files, a new test, or a prerequisite interface before its tests can even collect. A list of issues can contain dependencies and lack executable checks. A list supplies identifiers. It supplies neither independence nor a test oracle for each item.

The deepest frame has the same problem. Two independent callers can pass different bad inputs to a shared validation helper and fail on the same line. D4 forces their fixes into one unit. One root cause can also surface through different frames. The grouping decision changes the graph and available width before D3 runs. A “hot” file may encode ordered migrations or dependency constraints. Its edit is safe to defer only when the landing transformation preserves those constraints. The repository already records that all seven contradicted tree-build units in one reviewed sample had passing lane tests. That is direct evidence against treating passing checks as complete verification of model claims. [t7-0101, w1-0400]

**Repair.** Distinguish declared dependencies, inferred dependencies and unknowns in the plan. Attach each requested outcome to an independent acceptance condition where possible. Support bundled prerequisites, new tests, and non-test deliverables explicitly. Keep frame groups reversible and require evidence of a shared fix before closing grouped targets. Restrict deferred edits to specified transformations with invariant checks. When an obligation lacks a check, leave it visible as unverified and include it in the final quality judgment. A solo fallback can still be useful for that job.

### 4. Two faithful dispatchers can make opposite decisions on the same event

**Where.** D1–D4 and D7–D8, §§2–4, plus the precedence inherited from r57-0414–0416.

| Identical input | Implementation choices allowed by the text | Observable difference |
|---|---|---|
| New repository, idle worker, two ready units | D1 needs D2’s granted width, D2 needs D1’s marginal test. The first helper and first landing are supposed to supply the cost needed to authorize them. No in-repo sizes exist for queued work or span. | Start a helper, continue solo, or wait for an observation that can never arrive. |
| Long critical-path unit overlaps a running unit. A short unit has no overlap. | D3 chooses longest path, D4 prefers zero overlap, and the inherited scarce-window rule can choose value per token. D3 supplies D4’s candidates while D4 supplies D3’s eligible set. | Different starts and a different critical path. |
| Only one ready candidate overlaps. Predicted redo is expensive. | The §1 summary says overlap only ranks. D4’s product test permits a start **only if** the cost test passes. | One dispatcher starts it, another idles. With a long running unit, the short candidate can wait much longer than its own duration. |
| Completion, a cap crossing, and a save arrive together. Two units have the same start time. | D7 has time and token thresholds, D5 uses age, D8 can audit whenever idle. Event priority, age ties, batch cutoff and “idle” after an audit are unspecified. | Land, pause, start a retry, or repeatedly audit an unchanged head. |

**Repair.** A single event-driven algorithm is feasible. Its policy must choose between those outcomes. One implementable specification would persist the following.
