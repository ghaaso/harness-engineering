**Verdict.** The redesign contains a recognizable scheduling algorithm and a defensible bound for a fixed two-stage machine. The written dispatcher fails on ordinary inputs and does not meet the promised per-job guarantee against solo execution or the best feasible schedule.  
**What breaks.** Free text cannot reach its planner. Speculation can discard a needed fix. Setup work can earn another setup, retries can spend without limit, and the claimed minimax choice already fails at three workers.  
**Confidence.** High on the handler traces, arithmetic, and restricted serial-check proof. The frequency of these failures and the realized speed, token cost and quality on unseen repositories remain unmeasured.

# Harness Kit decision layer · independent round-two review

Codex, 1 December 2026. The subject is `KIT-ALGORITHM-2026-12-01.md`. Section numbers refer to that design. Source numbers and page conventions follow its hand-off. I used the local sources, both **round-one** reviews and the preserved job data. I did not consult the simultaneous round-two Fable review. Each finding identifies its check method. The examples are constructed unless identified as transcript measurements.

## Breaks the design

### 1. The first free-text promotion is unreachable. A valid two-item list can also deadlock

**Where and check.** §§1.1–1.2, JobStart, Dispatch step 3, UnitFinished. Traced by hand.

*Free text.* JobStart sets the holder’s item range to empty. Both credits reach their thresholds and a worker is free. Dispatch first requires at least two unstarted eligible items. Inside that guard it asks for the plan only if the holder has no items. No state satisfies both conditions. Even with that guard moved, the proposed test-publication item has no defined acceptance predicate. With empty targets, “all targets already pass” is vacuously true and the item is dropped. If its targets are the newly written acceptance tests, those tests are required to fail on main and still fail when only their definitions are added. An ordinary fix landing requires them to pass. There is no transition that registers an expected failing test under those rules.

*List.* Give one holder the ordered items A and B, with B requiring publication of A. It commits A privately. It cannot start B until A is published, cannot publish until UnitFinished, and cannot finish its range until it processes B. Only one item remains, so the two-item promotion guard cannot rescue it. If the session executes B immediately, it violates the published-predecessor rule. An acyclic item graph is insufficient when the publication boundary is a range. Likewise, finding two eligible items somewhere in a range does not establish that the entire later half is eligible. Rereading the range file before work also leaves a race between reading an item and claiming it.

**Fix.** Give planning its own transition, reachable directly on the first eligible heartbeat. Give test registration a distinct operation that preserves existing obligations, verifies the new IDs ran and failed as expected, and registers their immutable specifications. Represent absent targets explicitly. Publish a completed prefix before blocking on an internal predecessor, or form only ranges whose dependencies permit a single publication. Atomically claim an item against a range generation before starting it.

### 2. A speculative result can close a unit, revoke an obligation or start model redo before its parent is accepted

**Where and check.** CheckFinished, Dispatch step 1, I1–I2 and I4, Lemma 1. Constructed queue histories by hand.

| Queue history | Consequence under the written handler |
|---|---|
| A and B independently fix test U. A publishes first and its audited tree passes U. | Closing B is justified. This is the duplicate-fix case the redesign handles. |
| A, B and C are queued. The check on A is pending. The checked prefix A+B passes U because of A. C also fixes U on its own. C’s handler sees U already passing on the tree ahead and drops C. A later fails another obligation and is removed. B without A leaves U failing. | C was permanently closed using a premise that disappeared. Restarting the runs *still in the queue* cannot recover a discarded C. Rediscovering U, if the signature rule allows it, would spend another session. |
| On the base, Q fails. A fixes Q incidentally. A+B passes the targets of A and B but breaks Q. The suffix check finishes first, when Q is outside K. A then publishes and Q enters K. | A cached Boolean “passed” for B now permits a lost fix. Rechecking the **stored per-ID results** against the current K at head would reject B with no new test run. The handler says a passed suffix waits. It has no promotion-to-head transition specifying which interpretation wins. |
| K contains P. A speculative suffix fails P once and passes its rerun. It later gets discarded. | The first line of CheckFinished already removed P from global K. An unpublished, possibly invalid prefix changed the obligations on the published revision. Even genuine nondeterminism on that suffix says nothing about whether the base can safely lose P. |
| A will fail. B is valid alone, but A+B fails an obligation because of A. B’s failure is delivered first, for example while A’s failing IDs are being rerun. | B immediately leaves the queue for fresh model work. A then fails. Serial validation would have tested B alone. An arbitrarily long model redo makes B’s valid result later even if concurrent test runs never slow one another. |

After removing a head, an old result for its suffix may arrive after a new run has started. A successful compare-and-set protects a parent hash. It does not by itself identify the active attempt, authorize its obligation changes or restore a dropped unit.

**Fix.** A suffix check may cache observations. Only a head transition may close a duplicate, revoke an obligation, publish, or authorize fresh model work. Key every result by job, unit, attempt, queue generation, exact ordered prefix, tree hash and test manifest. On head change, drain cached ready heads in order. Re-evaluate obligations and duplicate status against the current published parent. Invalidate obsolete results on every removal, including a duplicate removal. On a failed compare-and-set, refresh and revalidate before changing M, K or any unit status. This preserves useful testing ahead. [09, *Testing in parallel* and *Global Repo State*]

### 3. Neither “stop” stops all spending. A failed check can retry forever

**Where and check.** UnitStopped, OwnerInput, CheckFinished failure branch, Dispatch steps 1–3, §0’s claim that rework is capped. Traced by hand.

Let a candidate repeatedly finish its assigned range and fail the same pinned acceptance check. CheckFinished makes the unit ready. Placement starts it again. This cycle never enters UnitStopped, so two equal **stop** signatures never occur. Charging R when a redo ends and turning off **promotion** do nothing to this retry path. Work already admitted can also overshoot by an entire attempt or several attempts. If “work done” includes R, the test `R ≤ work done` at k = 1 cannot reject any promotion on that account. A token window that refills permits this process to continue. A handed-back unresolved job is a different outcome from a successful solo run.

OwnerInput(stop) sets the flag. Placement still starts a previously ready unit, checks still start, and a head failure still requeues work. If “stop” is instead taken to prohibit those starts, a worker may sit idle with an entry in the ready list, contrary to Lemma 2 as stated. The lemma and a genuine stop can coexist by defining admission and terminal status consistently. Failed predecessors also need a terminal disposition for their dependents.

**Fix.** Define running, draining, cancelled, exhausted and completed states. Define which of dispatch, check, publish and retry each permits. Reserve tokens for an entire logical job across all its attempts before each chargeable call, keep the debit on cancellation, and bound in-flight overruns. Give failed checks their own retry and hand-back transitions. Use disjoint accounts for useful work, starts, discarded work, checks and idle waiting. An absolute cap bounds spend. A ratio against solo additionally needs a valid denominator and a comparable accepted result.

### 4. The invariants prove less than a reader of the completion report would infer

**Where and check.** §§1.1, 1.5, JobStart, CheckFinished, OwnerInput, Lemma 1 and §5 F10–F11. Checked by hand against local source 08, pp. 7–11, 13 and 15.

- **I1.** An intermittently wrong implementation can pass on its first audited run. In fact it can pass twice on the bad tree. A mixed pair on one tree proves two observations differ. A newly introduced race can itself cause that difference. Exempting the ID can admit the regression. A test already failing at the base can change from a known assertion failure to a crash before reaching that assertion. Its ID was outside K, so the new failure need not block publication. New untargeted tests can fail for the same reason. Pinning only the candidate’s target file also leaves old fixtures, discovery configuration and shared assertions mutable. Conversely, a legitimate request to correct an obsolete test in a pinned file can force endless redo.
- **I2.** Published-base isolation is valuable for repository trees. BHG’s strictness also concerns writes to previously written uncommitted objects, and serializability concerns the complete read/write history. Consider two units that each read a manifest saying the other optional implementation is enabled. Each disables its own implementation in a different file. Both public-base reads are allowed. Both patches can merge, leaving neither enabled, although serial execution of those decisions would leave one enabled. If the suite omits this invariant, the first safe response after discovery can be a revert or forward fix of a **published** change. This is a semantic repair, distinct from cascading abort caused by reading another session’s unpublished tree. Giving a model A+B’s unpublished tree to resolve a suffix conflict would violate the claimed isolation directly.
- **I3.** “Import both date formats while preserving offsets” is one sentence. A plan that cites it and checks both formats can omit offsets while attaining 100% sentence coverage. A list of issues need not have checks. A runnable repository test command supplies no missing issue-specific oracle. The no-check path reports every outcome unverified but never constructs the outcomes for an unplanned free-text job. There is no close handler to partition sentences and outcomes, and OwnerInput does not update either ledger.
- **I4.** The positive case needs actual passing targets on the current published M. Unknown, skipped, empty, and observed passing must be separate states. A queued item closed by another publication needs to be removed along with its obsolete candidate generations. A simultaneous UnitFinished for that closed attempt must be ignored.

**Fix.** Index observations, failed signatures and flaky evidence by tree, environment and immutable check specification. Record baseline-failure changes and test-manifest changes explicitly. Quarantine uncertain acceptance and report its affected outcomes. Provide a reviewed path for intentional test changes. Build a requirement ledger at intake and update it on every owner event. Report the original request or clause as unverified where its meaning lacks an independent check. Limit the isolation guarantee to named data and effects. Track interface versions or validate cross-unit contracts where the application requires them.

### 5. One dispatcher is sketched, but its transition function is partial

**Where and check.** §§2.1–2.4, Lemmas 1–2, §5 F3 and Codex 4. Independently transcribed the state, input events and outputs by hand.

| Dispatcher element | What can be transcribed | First unresolved decision |
|---|---|---|
| State | Published M, K and failures, ranges and bases, unit status and credits, ready and check queues, check window, outcomes, R and stop flag. | A base pending flag, published versus provisional obligations, leases, attempt/generation IDs, stop history and terminal conditions are needed to distinguish histories with different legal next actions. |
| Input order | Receive time, then CheckFinished, UnitFinished, UnitStopped, ResourceCrossing, OwnerInput, SavePoint, then age. | Two OwnerInput events lack unit ages. Two events for the same attempt can tie. An inline UnitStopped from SavePoint and an already queued UnitFinished can free one lease twice. Assign an ingress sequence, event ID and an explicit rule for internally generated events. |
| Initialization | Start one holder and a background base audit. | BaseRunFinished is absent. It cannot be processed as an ordinary queue head. If the holder ends before the base, K, S, the stable targets and the initial check window are unknown. A missing runner, a broken runner and a runner reporting zero discovered tests have different meanings. |
| Credits and recovery | A tick adds credit. An item commit records progress. Stopped and failed units can restart. | Applying repeat detection on an unchanged tool tick stops productive reading. Inserting a state before testing membership can stop even the first commit. No owner of the progress-test run or its cost is specified. “Fresh from last best”, “base M” and “rebase” produce different trees when M advanced. |
| Placement and promotion | Oldest ready unit first. When there is spare capacity and nothing ready, an eligible holder donates a later half. | r57-0414 also limits width by *ready work*. If that counts only active plus visible ready units, an empty ready list leaves no free authorized worker to create work. Distinguish capacity from demand. Define child-holder eligibility, odd-range rounding, age ties, per-item prerequisites and an atomic handoff. |
| Resource and output actions | Start, check, stop, requeue, publish or report. | Specify who stops at the memory floor, which line wakes the queue, rounding after halving an odd window, behavior after failing to start, and whether model conflict resolution occupies a worker or a check slot. No close event or transition implements the final report. |

**Fix.** Specify each input’s preconditions, new state and emitted actions. Add baseline completion, attempt failure, cancellation acknowledgement, head advancement, and job close. Make each action idempotent. For recovery, persist the old tip, its known-good checkpoint and the new published base, then say which patch and checks are reapplied. For equal timestamps replay the same ordered event log. Deterministic replay conditional on inputs is achievable even when different runs receive different events. In the archived Rust setup, the six entries in `harness-kit/rust/crates/kit-setup/src/wiring.rs` are one SessionStart and five PreToolUse hooks. That table does not deliver post-commit test vectors, completed-call token deltas, or cancellation acknowledgements.

## Breaks a bound

### 6. Theorem A lets promotion overhead earn credit for the next promotion

**Where and check.** SavePoint, Dispatch step 3, §§0, 3 Theorem A, 4. Hand derivation and numerical check. Source 07, pp. 3, 5–7.

In Acar et al., sequential evaluation steps earn credits. Creation has a distinct cost, the child starts with zero credit, and the proof compares evaluations of the **same computation**. The kit credits deltas from a session’s start, including its initial reading. H1 limits item cost after setup. It does not turn setup into solo work.

Normalize the token startup cost to τ = 1 and take k = 1. The original holder performs 1 unit of useful work and promotes. Plenty of small independent items remain. The new holder spends 1 on startup and reading before its first edit. Its tick earns 1 credit, so it can promote again. Give the starts sufficient elapsed time to satisfy the other clock, at least three slots, and enough remaining items in the child’s half. All remaining useful work totals 0.1. Both actual starts cost exactly τ, H1 holds on useful items, and R = 0. Then `n·k·τ = 2 > w = 1.1`, and `W = 3.1 > 2.2`. Resetting the parent’s counter cannot remove the child’s startup credit. Forbidding child promotion would be a materially different algorithm and changes the span argument.

Even with clean credit accounting, 1.26 M is a median. The reported 75th percentile is 2.95 M. A payment of τ per start is not an upper bound on actual charges. Planning, polling, split-induced test writing and fresh-session rereads also need a cost account. The original theorem has one operational cost metric. Transferring it to both elapsed work and tokens is a new theorem.

**Fix.** For each clock, allow credits only from disjoint useful work comparable to the solo execution. Exclude setup, retries, waiting and gate time. Reset both residual and child credits at the split and charge actual overhead once. If useful work is at most w and each promotion costs at most its reserved τ, summing disjoint credits gives `n k τ ≤ w` and `W ≤ w + nτ + R`. With estimates, report the overrun term explicitly. Instrumenting the two clocks does not establish H1.

### 7. Theorem B omits real intervals and charges. The no-promotion equality does not follow

**Where and check.** §§1.3, 3 Theorem B, 4 and §5 F1/F16. Hand accounting.

For a run that finishes, elapsed time is bounded by the sum of stage-1 worker time, total check service, and intervals when neither is working. Removing that last term requires an argument. A ready unit can wait for a token-window reset with zero admitted workers. A range can wait on its own unmet publication. The base audit, owner wait, infrastructure recovery and a failed compare-and-set do not all have the four scheduling phases used in the proof. No new item has to be released for one of these delays to occur.

Even a successful one-item job can use one full base audit and a second full audit on its changed tree. With one check slot, a 1-second edit and two 596-second audits take at least 1,192 seconds of gate time. A normal solo run doing the edit and one final check takes 597 seconds in this example. This refutes the **exactly one session, nothing added** claim. It does not by itself refute the looser twice-solo-plus-S inequality. On a matched baseline that already does both audits, charge those shared costs to both arms.

For the proposed inequality, reserve one fee per actual promotion partitioned into stage-1 overhead and one successful extra landing. W is defined as stage-1 work only. Putting S inside τ in A and then adding services in B requires this partition to avoid charging the same allowance twice. There can be extra base and test-registration runs, targeted progress runs, invalidated successful suffix runs and landings for newly discovered units with no promotion at all. The handler reruns **every failed ID**, including longstanding deterministic failures on a red base. Those charges can recur at every landing. Failed attempts and speculative waste are not all concurrency-caused. An R defined that narrowly cannot absorb them by declaration. Finally `w_t ≤ T_solo` is a valid substitution **after** all preceding charges have been bounded.

**Fix.** Publish an accounting identity with observed useful work, actual start/recovery work, all validation attempts, and uncovered idle intervals. Define the same service and acceptance contract for solo. Derive the desired ratio only for the subset with bounded charges and liveness. An unconstrained additive R cannot deliver “never much worse” in time or tokens.

### 8. Theorem C’s serial-check proof survives. The speculative and variable-width extensions do not follow

**Where and check.** §§1.2, 1.6, Lemma 2, Theorem C and its lower-bound paragraph. Re-derived by hand and enumerated small fixed-machine instances by script. [02 slides 6–10, 04 pp. 3, 7–8 and 20, 05 journal pp. 1567–1568, 06 pp. 10 and 165–168]

**What can be proved.** Fix the jobs, processing times, acyclic precedence, exogenous releases, constant positive m, and one serial check server. Require all jobs to finish, nonpreemptive work-conserving service and immediate publication on check completion. From the last completion, follow the latest published predecessor backwards until the current job’s own release is binding. Before that root release r, bound worker idleness by mr. On each subsequent chain interval, waiting for a worker implies zero idle workers. Execution of its stage-1 work contributes at most `(m−1)P` idle worker-time across the chain. While waiting for or using the check, charge at most m idle workers for each of B busy seconds. Thus

    C ≤ W/m + (1−1/m)P + r + B.

Against OPT for that **fixed instance and machine**, `W/m ≤ OPT`, `r+P ≤ OPT` by the precedence path, and `B ≤ ΣSᵢ ≤ OPT` by the single check server. This proves 3·OPT there. Group r with P. Bounding four separate terms by OPT would only give 4·OPT.

**Where the extension fails.** With four check contexts, four one-second prefix runs can overlap. Their total service is four seconds while the stage can clear them in one. The corresponding workload lower bound is `ΣSᵢ/4`, apart from any genuinely serial publication work. Bounding B by the serial service sum gives no bound by OPT on this faster machine. A checked suffix may wait for head publication *after its own check ended*. Its completion and publication times cannot be interchanged in the backward chain. Immediate redo on a failed speculative prefix also defeats the claimed per-item dominance over serial testing, as finding 2 shows. Memory and thread headroom cannot establish zero test slowdown under shared I/O, caches or databases. The Zuul documentation describes a pipeline and its best/worst qualitative behavior. It does not prove the kit’s per-item inequality. [09, *Testing in parallel* and *Pipeline Window*]

ResourceCrossing changes m. Eight independent one-second jobs admitted on one worker take eight worker-seconds. Increasing the available width to eight only after the work is finished cannot retroactively make its work term `W/8`. Use the actual capacity timeline and compare against an offline scheduler with the same exogenous caps. Freezing all schedule-induced retries and their observed releases in OPT also rewards waste. A run that unnecessarily executes the same fix 100 times can appear near-optimal against an oracle obliged to execute those same 100 attempts. The §3 assumptions table both includes reworks as new runs and says concurrency-induced rework is outside OPT.

**Lower bound.** Sgall’s theorem is for unknown-length, nonpreemptive batch jobs on identical machines. Reducing from it requires exposing those same jobs and powers to both algorithms, with free or negligible splitting and checks, without extra length information from progress signals. Sending S to zero alone does not do that. Even if both bounds applied to the same problem, their ratio would be `3/(2−1/m)`. It is 2 at m=2, 1.8 at m=3, and about 1.548 at m=16. It approaches 1.5 from above. The stated “at most 1.5” is arithmetically reversed.

**Fix.** Retain the restricted theorem as a dispatch benchmark. Define a second comparator on the same original request, acceptance contract, available resources and attainable attempts, allowing it to avoid unnecessary recovery. Model concurrent validation and serial publication as distinct resources with explicit prefix invalidations. The general factor 3 is unproved by this argument. The counterexamples to proof steps do not prove every possible three-factor result false.

### 9. The second promotion clock breaks the span argument even with free workers and no clashes

**Where and check.** Dispatch step 3, §3 Theorem D. Constructed family by hand against source 07, pp. 3, 5–8.

Consider 64 independent items with elapsed work L apiece and very little model output. One example is a short edit followed by a long deterministic local computation. Give the job eight workers, set k = 1, and let *all* useful tokens for the whole job fall below the first token heartbeat. Every window fits, seven workers stay free, but the holder can never promote. Its stage-1 time is 64L. With L large relative to fork overhead, the fully split computation can have span below 2L, even including a balanced tree of starts. With negligible final gate service, r = R = 0, the displayed D bound would be below `2·64L/8 + 2·2L = 20L`, plus that small gate service. Waiting is not already covered by busy workers in this example. A window-fit veto or a lack of events on a long tool call can produce the same kind of delay.

The paper selects the **outermost promotable frame on a particular execution stack**. For native loops it first selects an outermost eligible loop, then halves that loop’s remaining iteration range. Choosing the oldest *session* and halving an arbitrary item list implements neither stack selection nor its join semantics. A job-wide critical path can also be extended by rework even when only `R_t/m` enters through average work.

**Fix.** Either define the corresponding fork/join computation, promotable frames, permitted delays and join costs, or give a new span theorem for list ranges. Include time spent below the other clock or blocked by admission. A work budget and an unconditional wall-clock span guarantee can conflict. State which one yields.

### 10. The minimax calculation is wrong at m = 3 and the best class-specific k can be below 1

**Where and check.** §3 “The choice k = 1”, §4. Hand minimization and scripted arithmetic. This grants the proposed B/D expressions temporarily and omits their additive costs as the document does.

At `a=b=1`, both branches are increasing in a and b, so the worst point of the normalized envelope is correctly identified. Its value is

    Fₘ(k) = min{m(1 + 1/k), 2 + k + 1/k}.

The branches meet at k = m−1. On the second branch the minimum is 4 at k = 1 when that point is in its active interval. On the first branch the value decreases towards m as k grows. The infimum over k > 0 is therefore `min(m,4)` for integer m ≥ 1. At m = 3, k = 4 gives 3.75; k = 1 gives 4. For m ≥ 4, k = 1 does minimize this **stripped-down envelope**. This says nothing yet about the implemented scheduler’s worst case.

At fixed slackness `x=w/(m s)`, the envelope equals

    min{m x(1 + 1/k), x(1 + 1/k) + 1 + k} / max(1,x).

The second expression is minimized at `k=√x` for **all** x > 0. Compare it with the first branch’s limiting value `mx/max(1,x)`. At m = 16 and x = ¼, k = ½ yields 2.25 against 2.5 at k = 1; the solo limit is 4. At m = 2 and x = 4, the square-root choice gives 2.25 but k = 20 gives 2.1. A prior policy restriction k ≥ 1 would prohibit the first example by definition, not derive that restriction. S, r, B, R and uncharged costs are absent from this optimization.

**Fix.** Correct the envelope and state the admissible k interval and objective. Estimating class slackness is a forecasting decision. Karger’s break-even calculation optimizes one known purchase against repeated rentals of known price. It supplies no proof for recurrent promotions on two clocks. [03, *Online Algorithms*, ski-rental example]

### 11. The kit can stop before reaching the very Luby cutoff that would succeed

**Where and check.** SavePoint, UnitStopped and §3 “Restarts”. Checked by hand against source 10, pp. 2, 6, 9 and 11.

Take a deterministic workload that needs 1.5·t₀ tokens from its initial state, has no intermediate passing target, and gives the same failure signature throughout. Use small enough token increments to check just after the cutoff, and a fresh tree at intervening saves so the repeat-state condition does not fire first. Under the source series, the two runs of length t₀ fail and the third allowance, 2t₀, succeeds. In the kit, the second equal stop signature sets job-stop before that allowance. Even independent draws from a **degenerate** runtime distribution have identical signatures here. Equality cannot establish a common cause. Two unrelated units can also share a top-frame signature.

In the other direction, a changing tree can consume more than the day-one **10.9 M tokens** before its first budget stop, plus a tool-call overshoot. A new best resets the stall clock. The evidence accumulated on the way may be expensive to reconstruct. A fresh model session with the same brief could use fresh independent randomness, but the checkpoint, changed main, adaptive progress observations and shared environment change the experiment. Nor does a passing test guarantee the always-correct output required of a Las Vegas algorithm.

Luby’s upper bound is on **expected total time**, `192 ℓ(log ℓ + 5)` in the source’s time units, where ℓ is the optimal expected restart time for that distribution. The lower bound concerns some distribution for each universal strategy. Neither bounds an individual kit session or the cost of a handed-back job. An arbitrary t₀ also restricts the available cutoff grid. The downstream p90 of writing helpers is not a lower bound on the probability that a healthy coding unit avoids every stop rule.

**Fix.** Keep Luby as an experimental restart policy with explicit attempt and job budgets. Log false stops on productive units and escapes from repeated failure. Confirm a suspected common cause with an independent observation before terminating other units. To claim the source guarantee, offer its actual fixed-input, independent, black-box restart experiment and compare expected time to the same verified outcome.

## Weakens a claim

### 12. Elapsed work, tokens and gate capacity are three different limits

**Where and check.** §4 constants, §0 “no forecast”, r57-0414. Recomputed by script and checked by hand.

| Full check S | τ_time = 214.2 + S | 1.26 M / τ_time | Printed width expression at c = 1 | Maximum one-slot full runs/hour |
|---:|---:|---:|---:|---:|
| 1 s | 215.2 s | 5,855 tokens/s | 342.00 | 3,600 |
| 120 s | 334.2 s | 3,770 tokens/s | 3.84 | 30.00 |
| 596 s | 810.2 s | 1,555 tokens/s | 1.57 | 6.04 |

The reported 5,900 uses approximately the start-plus-reading time alone. At S = 596 it is the wrong rate by a factor of about 3.8. Even equal marginal medians would not show that individual holders cross both lines together or still own two eligible items when they do. A first-call context near 59 K and cumulative usage of 1.26 M before first write measure different quantities. Some pre-write reading is useful work a solo session would also perform.

Workers are explicitly freed before validation. Under a sustained backlog with m stage-1 workers taking Z per candidate, their offered rate is `m/Z`; c full-check slots can serve `c/S` if concurrent checks retain their speed. The continuous crossover for **stage-1 workers** is `m = cZ/S`. The extra 1 in §4 needs a different convention for what m counts. With Z = 341 s and S = 596 s, even one repeatedly productive worker offers about 10.56 candidates/hour to a 6.04/hour gate. The printed 1.57 is the value of its expression, not a guarantee of a queue-free width. Releases, long chains or a slow model can leave the gate idle. Also, Zuul’s window limits the **prefix of changes eligible to run**. Dispatch limits *currently running checks*. With a slow head, quick suffix results can free slots for many further checks and leave far more than c_w speculative candidates exposed to invalidation. [09, *Pipeline Window*]

**Token audit.** Three promotions at the reported median add an illustrative 3.78 M pre-write tokens, 26.6% of a 14.2 M-token job, before charging any redo. This mixes medians and does not estimate the counterfactual increment. Range-file reads, plans and generated tests, fresh sessions, rebase prompts, returned test logs and context rereads can all increase tokens versus the old no-split path. A scripted target run, baseline, merge or speculative audit directly uses zero model tokens when its output never enters a model call. It still uses wall time and compute, and failure can induce model redo. The historical counter deduplicates assistant message IDs per job and sums input, cache creation, cache read and output fields. The dispatcher needs to specify that convention, metering frequency and in-flight reservation. Even a repaired A at k = 1 permits twice the solo tokens before R.

**Fix.** Measure joint threshold-crossing times while enough eligible work remains. Measure gate service and throughput at each concurrency with real project environments. Report tokens by purpose and status, including discarded attempts, with elapsed time to final acceptance. Treat medians and percentiles as priors. An update from one first landing is another sample.

### 13. The measured population matters. The 34% figure does not measure how many jobs the algorithm can split

**Where and check.** §§0, 4, 5 F1/F12/F16, STEP1-COUNT, count-jobs.mjs and classify.mjs. Recomputed in memory by script from the preserved JSONL, without running the kit.

The archive contains **972 prompts, 406.99 active hours and 17,540,469,886 tokens**. Of these, 369 wrote at least two distinct observed paths. They account for 37.96% of prompts and 78.12% of active time. The 100 prompts that satisfy the loose ≥1.5× model *and* contain a recognized test command account for **10.29% of prompts and 39.98% of time**. In total 135 prompts contain a recognized test command. The 100-job figure is an intersection of historical predicates. It measures neither installations with a runnable suite nor jobs with tests covering each requested outcome.

For an independent reconstruction of §0, I filtered for at least two files, at least 1.26 M total tokens, and reported total work at least `214.2+S` seconds.

| S | Passing that filter | Share of jobs | Share of active time | Passing it with an observed test |
|---:|---:|---:|---:|---:|
| 1 s | 323 | 33.23% | 77.58% | 102 |
| 596 s | 252 | 25.93% | 75.31% | 94 |

This recovers the rounded **26% / 75%** and approximately the short-check result. The short-check job count rounds to **33%, not 34%** using these fields. Using active wall time instead of summed work yields 322 and 237 jobs respectively. The exact designer scratch calculation is not preserved beside these aggregates. More importantly, both reconstructions use **whole-job totals across all threads**. One holder need never accumulate that much on either clock while two unstarted items remain. At least two files can implement one inseparable change. One file can contain independent work, shell writes go uncounted, and parallel read-only investigation is possible. The classifier’s “upper bound” holds only inside its chosen file-count model.

Two reproducible details further qualify the baseline. The code’s by-hand flag is `maxConcHelpers ≥ 2 OR sessionsStarted ≥ 2`. Of 248 flagged jobs, 42 qualify only through the session-start count, which does not establish simultaneous execution. Also, 139 rows have `workAfter > work`. The counter prepends a common first-write timestamp to each thread’s later events, which can add time before a later-starting thread existed. Its constructed serial-equivalent time is not a measured solo completion time. The 114 earlier unprompted runs and these 972 owner prompts also have different populations and delegation behavior.

**Fix.** Use the counts to select a useful evaluation population, including short, long, untestable, already-parallel and serial-chain requests. Replay holder-local credit on recorded events with exact item availability where available. For actual speed-up, compare normal solo, the existing kit, and the redesigned dispatcher on identical starting snapshots, requests, models and acceptance contracts. Hold out whole repositories. Include unsuccessful, unsplit and unverified requests. Report time to accepted request, accepted requests/hour, total tokens per accepted request, slowdown frequency and tails, independent quality checks, incorrect done claims and owner interventions. A busy historical cohort identifies where to test. No observed share yet establishes broad speed-up.

### 14. Several inputs called facts are observations about an old run or decisions about policy

**Where and check.** §§1, 2 and 4, I1–I4. Classified by hand against the data definitions and the two historical width/order records.

| Input | What is known | What remains uncertain or needs a policy |
|---|---|---|
| Request, issues, items, predecessors, targets, O | The submitted text, list IDs, named files and bytes can be recorded. DAG acyclicity can be tested. | Issue-to-test mapping, independence, graph completeness, clause meaning and test adequacy. A model writes the free-text parts and oracle. A new owner item can invalidate a graph or add an obligation. |
| M, bases, pins, actual merge, read state | Hashes, the exact trial merge and a compare-and-set result identify particular revisions. | A clean merge cannot reveal an old semantic assumption. Stable test identity also depends on fixtures, discovery and dependencies. A legitimate specification change requires a version transition. |
| Test command, K, failures, signatures, flaky status | On a pinned tree and environment, the dispatcher can know which checks actually ran and their observed results. Two executions can disagree. | Unknown before the base finishes. Missing checks, environment failures, failure meaning, whether matching frames share a cause, and whether flakiness was introduced by the patch. |
| Elapsed credit, work/R, workers and windows | Event deltas, billed usage, current leases and currently observed availability can be recorded. | Attribution to useful solo work or concurrency-only redo is counterfactual. Future memory, token draw, grant duration and in-flight overshoot are forecasts. R is posted late. |
| S, τ, Z, t₀, c_max, k and stop thresholds | The base run yields one duration and resource sample. Historical medians, p90s and their sample sizes are observations. | Their transfer to the new repository, concurrent check speed, healthy-unit cutoff, true span/slackness, two-signature cutoff and acceptable excess spend. Choosing 2 because it is the first repeated count does not calibrate a common-cause detector. |

**Fix.** Ship a typed pending-baseline state with a single-holder policy and restricted publication. Distinguish unavailable from zero. Define conservative missing-data behavior, version each external prior, log its replacement, and split operator limits from estimates. The helper constants are from one owner and machine. The reported 2.2 work/wall ratio over already-parallel jobs bounds parallelism of the corresponding observed computation under consistent work accounting. It does not determine a new job’s `w/(m s)`.

### 15. Existing mechanisms replace identifiable decisions, with different assumptions

**Where and check.** §§1.6, 2 and 5 F19. Compared by hand with local sources 07 and 09 and the round-one records listed below. Additional product or method details are marked **from memory, not read**.

| Mechanism | Decision it could replace | What it cannot guarantee here |
|---|---|---|
| Work stealing or a shared ready queue | Worker assignment after tasks exist. Heartbeat explicitly allows a separate load balancer. [07 pp. 3, 7] | Granularity, correct natural-language decomposition or a bound on model starts. A stealing theorem for strict computations cannot be applied to arbitrary restarts. |
| Bors-style staging and batched checks, alongside GitHub merge groups or Zuul testing ahead | Own prefix construction, gate ordering and invalidation. Batching amortizes S when changes wait. Test ahead on likely-successful prefixes. [09, *Testing in parallel*; r57-0317–0320] | Products need separate batch/isolation policies. GitHub grouping does not imply automatic bisection. Flaky, interacting or nonmonotone failures can require more than one bisection. |
| Ekstazi-style dependency selection, Bazel/Buck affected targets | Shorten S or replace full-suite enumeration on supported, dependency-complete subgraphs. [c1-0403; Bazel/Buck comparison **from memory, not read**] | Skipping a check changes I1’s literal “ran on this tree”. Replace it only with a justified equivalence proof/cache key, or keep a full pre-publication audit and measure the critical path. |
| Failure bucketing, spectrum-based fault localization, speculative merging such as Crystal (**from memory, not read**) | Bucket candidate common causes, rank code for diagnosis, or perform early real-tree conflict probes. | Neither signature equality nor suspiciousness proves two faults identical. A clean speculative merge supplies no semantic acceptance or bound on lost reasoning. |
| MapReduce/Spark backup attempts and LATE | Replace a destructive restart with a capped concurrent attempt for isolated stragglers. Keep the first **validated** result. [a1-0345–0346; Spark comparison **from memory, not read**] | Added attempts spend tokens and can share a cause. Output deduplication, a common budget and independently validated completion are required. |
| Algorithms with predictions | Replace a fixed promotion threshold or ranking inside a correctly specified rent-or-buy or scheduling subproblem. [Round-one review, D1; this round’s 03, ski rental] | A known-price guarantee cannot survive arbitrary errors in the price, return on splitting, or credit account without a new proof. |
| Calvin-style deterministic ordering | Replace model arbitration on declared, bounded read/write sets such as a registry allocation. [w1-0331] | Unknown future reads and unrestricted code edits can require reconnaissance and restart. This cannot validate the meaning of a free-text feature. |

**Fix.** Use an existing staging queue and existing dependency graph as comparison arms where a project has them. No cited alternative beats a proved end-to-end bound on the full kit, since this review found no such bound to compare. Several can remove an entire source of scheduling or validation work.

## Wording

### 16. The round-one closure table sometimes points to a sentence rather than an executable transition

**Where and check.** §5, checked by hand against the actual §2.3 branches, both earlier reviews, notes and records. The rows below give the closest handler for each disposition.

| Round-one finding | Handler or actual change | Round-two status |
|---|---|---|
| F1, F12, F16 | JobStart overlaps the base audit; promotion tests two credits. | Population counted, startup improved. No proof of no added solo cost, a cap on total tokens, or cold-start readiness. Findings 1, 3, 6, 7, 12–14. |
| F2, F11, Codex 1 and 3 | Dispatch plan branch, pin check, duplicate check and updates to K. | Hard frame grouping is gone. Deterministic serial lost-fix example repaired. Empty plans, speculative duplicate close, K changes, flaky regressions and missing outcomes remain. Findings 1–4. |
| F3, F17, Codex 4 | §2.2 priorities and Dispatch 1→2→3. | A substantial procedural improvement. Missing transitions still prevent a uniquely replayable machine. Finding 5 and the 22-point audit below. |
| F4, F10, Codex 2 | Dispatch merges real trees; CheckFinished requeues failures. Published main is distinct from the candidate queue. | Previous one-save rollback claim withdrawn. Branch preservation, provisional failures and the need for a semantic repair after publication remain open. Findings 2, 4, 5. |
| F5, F6, F9 | Old product gate and ski-rental rule removed; Placement and two-clock Promotion replace them. | Core single-check proof survives. Worker-width formula, token work and general span/competitive bounds need repairs. Findings 6, 8–10, 12. |
| F7, F13 | SavePoint and UnitStopped. | Item commit replaces turn; signature and budget are defined in outline. Progress observation, retry liveness, exact event delivery and leases remain unresolved. Findings 3, 5, 11. |
| F8, F14, F15 | Old marginal-worker inequality, pause policy and overlap gate are absent. | Removed as claimed. These old mechanisms need no new proof. |
| F18, F19 | Event loop and §2.4 model roles; heartbeat, queue and restart mechanisms selected. | Event-driven design is appropriate. If long calls produce no tick, a spend or time limit needs its own enforceable event. Other replacements are assessed in finding 15. |
| W1–W4 | Promotion credits, FIFO queue, rerun on X and oldest-first placement. | W2 gives a publish order once head transitions are defined. W1 uses forecasts, W3 observes nondeterminism, and W4 misattributes oldest-first to r57-0416, which includes value/reservation rules and shortest expected check with age conditions. |
| W5–W8 | New restart citation, real-tree merges, removal of per-turn checkpoint policy, §2.4. | W5 and W7 describe genuine replacements. W6 counts a merge per check attempt including invalidations. W8 names the model roles, but rebase input and whether its session holds a resource are unspecified. |

**F3’s 22 points, checked against §2.3.** Numbers below are the original questions, so that “removed” can be distinguished from “implemented.”

| Old point(s) | Closest line and disposition |
|---|---|
| 1–2 | Dispatch 2–3 removes the old D1/D2 and D3/D4 interfaces. Oldest-first is explicit. Width versus *visible ready work* can still prevent the first promotion. |
| 3–6 | The old age-directed pause, reset and waiter-resume paths are gone. Current queue age and current recovery transitions have their own issues. |
| 7–8 | Dispatch 1 calls a conflict a failed check; no line assigns the resolution’s slot. SavePoint names an item commit but does not obtain/pay for the passing-target vector. |
| 9–12 | SavePoint names tokens since last best; UnitStopped advances i. That resolves the clock and drops next-model escalation. Signature normalization, the logical cap, first-best initialization and successor accounting remain unspecified. |
| 13–14 | Dispatch 1 fills vacant check slots. JobStart covers a missing **repository runner**. Neither defines an oracle for an issue with no target in a repository that has tests. |
| 15–17 | CheckFinished reruns on the same tree; this is not causal flake attribution. The coverage map and old frame grouping are gone, but top project frames still enter the stop signature without a normalization rule. |
| 18–20 | The hot-file predictor, old marginal split and λ fit are gone. Check-window size and rounding survive in CheckFinished/ResourceCrossing. Partial items, recursive holder eligibility, capacity vs ready count and a safe handoff remain open. |
| 21–22 | “Retry dispatcher tool failure once” occurs in §5 only. There is no failed-start handler or retry counter for it in §2.3. §2.2 provides inter-kind precedence but not a tie rule for equal-kind/equal-age or non-unit events. |

**Fix.** Give each surviving obligation an executable transition or mark it open. Cite work/span results as adaptations where the machine changes. Scope “all read in full” in §§0 and 7 to the assigned portions. The notes identify selected sections for 01, 02, 06 and 07. Source 01’s no-idle exchange argument concerns maximum lateness on one server. Source 06 p. 168 gives a job-shop observation; these are not proofs for this speculative queue. [01 slides 28, 31–32; 06 pp. 165–168]

## What held

- **The restricted scheduling result.** I checked the serial-gate chain argument by hand and enumerated 12,288 fixed-machine schedules in memory. There were three jobs; all eight forward-edge DAGs on their fixed ordering; stage-1 lengths in {1,3}; check lengths in {1,2}; releases in {0,2}; m in {1,2,3}. Workers used oldest-ready dispatch and a single FIFO gate. The script reconstructed the last-predecessor chain and checked both the first inequality and 3 times the maximum of the worker-work, serial-gate-work and release-plus-path lower bounds. There were zero violations. This is a cross-check of finding 8’s proof, not a test of the kit.
- **Protecting a fixed pass, in the deterministic serial case.** If M passed A, a candidate must actually run and pass A before publishing. That rejects the original fix-then-regress trace. Publishing only the exact tested head with a successful expected-parent comparison also protects against a competing write *when failure of that comparison aborts the state transition*.
- **Private work and deferred public output.** An item commit on a private branch preserves its Git bytes. Restricting cross-unit reads to published versions prevents the specific dirty-read cascade. Source 08’s narrower recoverability intuition applies there. A saved branch still needs a usable resume path. [08 pp. 7–11]
- **The historical concentration of work.** I reproduced the 369 multi-file jobs, the 100-job test intersection and their active-time shares. Those jobs justify examining parallel execution even though the number of requests with realized gains remains unknown.

## What I could not check

There is no implemented dispatcher or matched solo evaluation in the submitted material. I could not establish H1, actual spending by a new helper versus solo on the same remaining work, independent restart behavior, joint holder-local threshold crossings, full-suite concurrency on unseen repositories, or the frequency of unsafe acceptances and reversions. The archived count scripts and aggregates support the reconstructions above. The designer’s exact helper-calibration and heartbeat-coverage scripts are absent from the named repository directory. I did not independently reproduce the 1,085-helper medians and p90 from raw helper transcripts. I could inspect existing hook wiring, but could not verify end-to-end delivery of the proposed six-event protocol against a running implementation.

**Local source key.** 01 and 02 are Wayne’s greedy and approximation slides. 03 is Karger’s online-algorithms lecture. 04 is Sgall’s online scheduling survey. 05 is Graham’s 1966 paper on multiprocessing anomalies. 06 is Schwiegelshohn’s scheduling slides after Pinedo. 07 is Acar and colleagues’ heartbeat paper. 08 is Bernstein, Hadzilacos and Goodman, chapter 1. 09 is Zuul’s *Project Gating*. 10 is Luby, Sinclair and Zuckerman on Las Vegas restarts. Page and section citations identify the passages checked in these local copies.

For the owner’s decision, the highest-value first implementation is the head-only publication rule plus an aggregate spend ledger, exercised on the counterexamples in findings 1–5. The serial-gate theorem then supplies a reference scheduler. A matched evaluation on held-out requests is what could establish whether extra sessions buy a considerable speed-up at acceptable token use and quality.
