# Adversarial review of the kit's decision layer as one algorithm (1 December 2026)

Reviewer: a Fable 5.2 session started from `REVIEW-HANDOFF.md` alone, no helpers. It did not open any other report of
this round (`REVIEW-CODEX.md` appeared in this folder while it worked and was not read; no other Fable report existed).
Under review: `docs/program/hypotheses/KIT-ALGORITHM-2026-12-01.md`, read whole, with its notes; the source texts were
opened at 07 p2-9, 04 p19-20, 09 "Testing in parallel" and "Pipeline Window", and 10 (the lines on independence, the
black box, remark (b), Theorems 5 and 7). Nothing was edited, downloaded or run on the kit. Not a graph-of-thoughts
search: one reviewer reading, redoing the proofs by hand and the arithmetic by script.

## Verdict

1. **Does the algorithm hold?** Not as written. The landing rule is sound (only an exact tree on which the full
   command ran is published), and it is far closer to one algorithm than round 1. But the handlers leave the main
   case undefined (a unit with no test targets, which is about nine jobs in ten), can run without end, and act on a
   check result before the items ahead of it are settled.
2. **What breaks.** Theorem A (the credit counts a helper's own reading: 2.34 times one session's work in an ideal
   replay, against a bound of 2); the choice k = 1 (with 2 or 3 workers the document's own formula scores "never
   split" better); "nothing added" for small jobs (every job pays up to two full suite runs); "near the best possible"
   (the comparator is the kit's own schedule); and R has no bound, so "never much worse than one session" is not a
   guarantee. In the best case, at the document's constants, his median large job gains 1.2 times at this
   repository's 596-second suite.
3. **How sure.** Sure of the handler faults and of the arithmetic: each is read from the text and redone by hand or
   by script. The speed-up figures are an ideal replay of the promotion rule with the document's constants, not a
   run. R, H1 and everything on real jobs are unmeasured, as the document says.

How each finding was checked is marked **[hand]**, **[script]** or **[memory]** (from memory, not read). The replay
script is in the appendix. Finding ids: D breaks the design, B breaks a bound or a proof, C weakens a claim, N wording.

## Findings that break the design

### D1. Units with no targets are undefined, and a free-text job can never be split [hand; share by script]

- **Where.** Dispatch step 3; CheckFinished; I4's closing; I3.
- **What is wrong.**
  (a) The plan is asked for inside an `if` that already requires "h's range has at least two unstarted items whose
  predecessors are published". A free-text holder has no items until its plan. As written the condition is never true,
  so no free-text job is ever split.
  (b) A free-text holder that ends without a plan has T = ∅ (so has any part marked unverified). "T(x) did not
  already pass on the tree ahead" is false for an empty set under the usual reading (all of nothing pass), so x never
  passes; the next line then closes its unit and drops it: the job's work is never published. Under the other reading
  it is published, but I4 ("close every unit whose targets all pass ... stop the running ones") stops every running
  unit with no targets at the next publication.
  (c) The item that publishes the plan's acceptance tests: the tests fail on M by construction. With T = those tests
  it fails its check; with T = ∅ see (b). No line publishes it.
  (d) I3 for a job that never reaches a plan: no outcome was ever written, so the report lists every sentence as not
  covered. True and useless.
- **Size.** Jobs that ran any test: 135 of 972 (14 % of jobs, 44 % of time). The empty-target case is the main case.
- **Fix.** One explicit rule per case: a unit with no targets lands on K alone, is reported unverified, and is never
  closed by I4; a tests-only item is published when K passes and its new ids fail; in step 3 the plan is asked for
  before the two-item test, with a rule for a plan that yields fewer than two startable parts.

### D2. A result behind the head is acted on before the items ahead are settled [hand; Zuul text read]

- **Where.** CheckFinished (the fail branch and the "already passed on the tree ahead" branch); Dispatch step 1.
- **(a) A failure is blamed on the wrong unit.** Queue [y, x]; both runs start. y breaks an id of K. x's tree
  contains y, so x's run fails too. The handler says "x fails: drop x; its unit becomes ready again (fresh session...)"
  with no test of where x stands. If x's event is handled first (y's failed ids are being rerun, or the stamps are
  equal and x's unit is older: events of one kind go by unit age, the queue by finishing order), x's unit is redone
  and c_w is halved twice. Source 09 does not do this: "Since D was dependent on C, it is not clear whether D's
  failure is the result of a defect in D or C"; D is kept and re-tested.
- **(b) A unit is closed on a tree that is never published.** y's fix also makes x's target pass. At x's event "T(x)
  already passed on the tree ahead: close x's unit; drop x". Then y fails on K and is dropped. x's target fails on M,
  its unit is closed, and nothing reopens it ("release a unit for each failing target whose signature is new": the
  signature is the old one). The item is lost and I4 is false after the event. Lemma 1 covers only the head ("which,
  for the head, is M").
- **(c) A conflict with an unpublished tree sends a unit to a session that cannot see it.** x merges cleanly onto M
  but not onto M + y. Step 1: "a text conflict counts as a failed check (its unit rebases)". The fresh session may
  read only published trees (I2), and on M there is no conflict, so it has nothing to rebase onto. It bounces until y
  is published, or for nothing if y then fails. This contradicts I2's "a reset costs check time and no model work"
  and theorem C's "each queue item's result comes no later than under one-at-a-time testing".
- **Fix.** No verdict of any kind (fail, duplicate, conflict) for an item until every item ahead is published or
  dropped; then judge it against the published M. That is Zuul's rule, and with it the "no later than serial" claim
  holds.

### D3. The algorithm can run without end, and the stop rule fires on the wrong units [hand; sums by script]

- **Where.** CheckFinished (fail branch); SavePoint; UnitStopped; no close handler.
- **(a) A failed check has no count.** "its unit becomes ready again" every time; a failed check is not a stop
  signature, so job-stop never comes. Cases that fail every time: the right fix needs a change in a pinned target file
  (the test is wrong, or a helper in that file is renamed); a legitimate change renames, deletes or re-parametrises
  a test id in K ("K never loses an id"); a holder-written acceptance test guessed a wrong import path.
- **(b) The restart series has no last term.** An item that cannot be done is rerun at 10.9, 21.8, 43.6, 54.5, 65.4,
  87.2, 130.8 M tokens cumulative (runs 1 to 7 at t0 = 10.9 M). Luby's bound is for a run with a finite expected time.
- **(c) Equal signatures stop the wrong thing.** The signature is (test id, error type, top frames). A unit stopped
  twice while the same target fails the same way has equal signatures by construction, so job-stop comes at the
  second stop and the series is never longer than two terms in the common case. Stops by the window ceiling go through
  the same handler: two ordinary hand-overs in the middle of one item stop the whole job. A unit whose frames shift
  never matches and falls under (b).
- **(d) The budget cuts a healthy holder.** "u's tokens since its last new best" for a holder with no targets counts
  from its start, on any tick. The document's token clock counts every re-read (1.26 M over 15 calls is 84 K a call),
  so a holder with a 300 K window passes 10.9 M in about 36 calls. The median large job is 14.2 M tokens. It is then
  restarted "from its last best save point", which it does not have.
- **(e) The repeat test is not under "if item commit".** On a tool-call tick that commits nothing, the triple (tree,
  targets passing, signature) equals the last one recorded, so read literally a unit is stopped at its first tick
  after its first item commit.
- **(f) Job-stop and the job's end are not defined.** Step 2 still starts ready units with job-stop set (the hand-off
  says it stops new starts); stuck units stay stopped; no handler says when the job is over or what is reported. With
  job-stop set and a unit stopped, nothing is busy and the job is not done, so theorem B's first sentence is false.
- **Fix.** A fixed number of redos per unit, then its items go back to one session and are listed unverified (a
  serial fall-back, which is also what makes "never much worse than one session" provable); separate stop reasons
  (stuck, ceiling, memory) with separate rules; a close handler; the repeat test under the item commit.

### D4. Events and tie-breaks that are missing: two faithful dispatchers decide differently [hand]

Section 5 calls F3 and Codex 4 answered. These points have no line in section 2.3:

| point | what the text gives |
|---|---|
| end of the base run | not among the six events, yet it sets K_0, S (inside τ_time) and c_max; c_w is undefined before it; whether the base run counts as a running check run is not said |
| the plan | step 3 holds a model call and a check run (publishing the tests) inside one Dispatch step; there is no PlanReady event; what other events do meanwhile is not said |
| a dispatcher tool failure | section 5 (F3, point 21) says "failed check or failed start, retried once, then job-stop"; no handler has it |
| compare-and-set fails | no branch. M_0 is the repository's head, so a commit by the owner or another session during the job makes every later publication fail |
| what a redo keeps | "fresh session, base M" (CheckFinished), "its unit rebases" (step 1), "never a discarded branch" (section 5, F4), "from its last best save point" (UnitStopped), "a session starts or restarts only at base M" (lemma 1): four different bases and amounts of kept work |
| is a promoted unit a holder | 1.1 defines the holder as the first unit; step 3 says "each running holder". Finding B1 shows the two readings give different theorems |
| "the later half" | of an odd count; of all unstarted items or only of those whose predecessors are published |
| c_w / 2 | rounding; what happens to runs already above a smaller window |
| the memory floor | which unit is stopped and with which signature (two such stops with an empty signature are "equal") |
| "work done" in the rework guard | see B2: under one reading the guard never fires |
| a new unit for a failing target | "release a unit for each failing target whose signature is new" does not ask whether a running unit already owns that target; as written it duplicates it |
| reruns of failed ids | "run them once more on X" needs selection by id (the document allows full runs only) or a second full run, another S |
| progress records | who runs a unit's targets at each item commit: the session (then "targets passing" is a model's claim) or the dispatcher (then runs outside the model, which load the machine the check uses) |
| an item added by the owner | who writes its targets; how a free-text holder without a plan takes it |
| stamps | "stamped when the dispatcher receives it": equal stamps depend on the clock's grain; a sequence number would be total |

### D5. A unit lands once, at the end of its range, so a wrong guess is found a whole unit late [hand]

- **Where.** UnitFinished ("a session ended its range") is the only way into the check; precedence needs publication.
- **Counterexamples.**
  (a) A regression made at item 1 of a 20-item range is seen at the unit's check, after item 20 plus S. Then
  "fresh session, base M": the range is redone, or the new session must find the commit. "Each item has its own
  exact-tree result, so no bisect" (section 5, Codex 1) is true of queue items, which are whole units.
  (b) A text conflict is found at step 1, after the unit has ended.
  (c) Parts that build on an earlier part: "at least two unstarted items whose predecessors are published", and the
  holder publishes only when its whole range ends. A feature whose parts form a chain (schema, then interface, then
  screen) has nothing to promote until the holder is done.
  (d) A wrong acceptance test: the first signal is the budget, 10.9 M tokens later (four times a median helper's
  2.76 M), and job-stop after 21.8 M.
- **Against the owner's words** of 1 December ("wrong guesses should be cheap ... instead of going through a whole
  session and finding out later").
- **Fix.** Queue each item commit (or every few), so a failure names an item and predecessors publish early; that
  needs a shorter check (C7). Without tokens: a trial merge of each save point against M and the queue, by the
  dispatcher, to see a conflict at the first commit that makes it.

## Findings that break a bound or a proof

### B1. Theorem A does not hold with the credit the handlers define [hand; replay by script]

- **Where.** SavePoint ("credits(u) += (Δtime, Δtokens)" on every tick); theorem A's step "n·k·τ ≤ w".
- **What is wrong.** The credit of a promoted unit counts its start and its reading, which is τ itself, and any
  redo. So the work of w that a promotion by a promoted unit needs is k·τ minus its own reading: on the time clock S
  seconds at k = 1 (τ_time = 214.2 s + S, the reading 214.2 s), on the token clock about nothing (τ_tok is the median
  reading). The source's credit counts only machine transitions ("n transitions were performed on the machine since
  the previous promotion", 07 p5), every machine starts at 0 after a promotion, and τ is a fixed weight on a fork
  vertex (p4).
- **Counterexample.** Ideal replay (independent items, no rework, every check passes, H1 true): 2,400 s of work in
  20-second items, S = 1 s, 8 workers: 15 promotions, W = 2.34·w, tokens +133 %. The bound says 2.00 and +100 %. With
  the credit counting item work only: 1.63.
- **The other reading does not save it.** If only the first unit promotes, A holds but D fails: the first promoted
  unit carries half the job alone, so the speed-up is below 2 for any number of workers (replay: 1.94 at 19,200 s of
  work).  Under neither reading do A and D both hold.
- **τ is a median.** "Each promotion adds at most τ" needs a maximum, or the mean for a bound in expectation. The
  quartiles given (0.44, 1.26, 2.95 M) fit a log-normal with a mean of 2.8 to 4.3 M, 2.2 to 3.4 times the median
  (assumption: log-normal; the mean itself is not in the document).
- **Label.** Section 0 cites the work guarantee as "heartbeat Theorem 2, p6". It is a new claim resting on H1 and on
  a different credit.
- **Fix.** Credit = item work only (start a new unit's credit at −τ, or count from its first write); τ a high
  quantile, replaced per job; decide in the text that every unit with two unstarted items is a holder; mark A derived.

### B2. Nothing bounds R, and the promotion guard does not [hand]

- **Where.** "R ≤ (work done)/k" in step 3; "R += the redo when it ends"; theorems A and B.
- **What is wrong.** R is added when a redo ends, so it lags the redos in flight. The guard stops promotions only:
  units already running (up to m) are still redone and restarted without limit (D3a, D3b). "Work done" is not
  defined: if it is the stage-1 work so far, it contains R, and at k = 1 the guard can never fire. At best R ≤ w/k
  plus what is in flight, which at k = 1 is three times one session's work, not two.
- **Size, indicative only.** The library's record r57-0311 [quoted there, not re-read here]: textual conflicts in
  19.8 % of 601 same-agent pull-request pairs (pairs over hours to days, a different setting). Four units are six
  pairs: 73 % for at least one conflict if the pairs were independent. Each conflict costs a fresh session, at least
  τ_tok.
- **Consequence.** "Never much worse than one session" (theorem B) is (1 + 1/k) + R/w with R free. It is a
  measurement to make, not a guarantee.
- **Fix.** The serial fall-back of D3: once R passes its allowance no unit is redone in parallel; what is left goes
  back to one session. Then R ≤ allowance + m·(one unit) can be written down.

### B3. Theorems B and C need a fixed number of workers and no wait on a window [hand]

- **Where.** ResourceCrossing ("recompute m"); theorem B's "some worker or the check is busy"; theorem C's count.
- **Counterexample.** The kit spends up to (1 + 1/k) + R/w times one session's tokens, and sooner. It crosses a
  5-hour window that one session would not have crossed; m falls to 0; nothing is busy until the reset. C exceeds
  (1 + 1/k)·T_solo + S + R_t by hours. Graham's count m·C = W + idle is for one m.
- **Fix.** State both theorems for a fixed m ≥ 1; add the wait as its own term; apply the fit test to the whole
  remaining job before the first promotion, not to one start.

### B4. Theorem C compares the kit with its own schedule [hand; Sgall p20 read]

- **The inequality itself held.** I redid the four phases and m·C ≤ W + (m − 1)·P + m·B + m·r; it is right for a
  fixed m, with lemma 2 and D2's fix.
- **(i) The releases are the kit's own.** A promoted unit is "released" when the kit promoted it; a redo when the
  kit's check failed. r = a_k is then at most OPT by definition. The whole loss of the split rule (workers idle beside
  a holder that has unstarted items; lemma 2 is true only because unpromoted items are not units) sits inside r.
- **(ii) OPT is given one check and the kit's wasted runs.** B ≤ ΣS ≤ OPT holds only for an optimum that replays
  every check run of the kit, the wasted ones too, one at a time. Against the best schedule on the machine the kit
  uses (c check runs at once) the constant is 2 + c, not 3.
- **(iii) "The gap to the best possible guarantee is at most a factor 1.5" (section 0).** 3/(2 − 1/m) is 3, 2, 1.8,
  1.71, 1.6 for m = 1, 2, 3, 4, 8: at least 1.5, never at most. And Sgall's 2 − 1/m is against the optimum of the
  instance, the 3 against the realised runs: the two cannot be set side by side. The reduction itself (S → 0 gives
  Sgall's batch problem, so no rule beats 2 − 1/m) is right.
- **Fix.** Keep C as a check that the placement is list scheduling. "Near the best possible in time" needs D proven
  against the job, not against the runs.

### B5. The choice k = 1 does not follow [hand; values by script]

- **(i) Small m.** min{(1 + 1/k)·m, 2 + k + 1/k}: at m = 2, k = 1 gives 4 and never splitting gives 2; at m = 3, 4
  against 3; at m = 4 a tie; k = 1 is the strict minimum only from m = 5. The document's own figures put the width at
  1.6 to 3.8 workers per check run and the parallelism reached by hand at 2.2.
- **(ii) T* is not a lower bound.** Heartbeat's span counts τ at every fork (07 p4). Eight items of 60 s: w = 480 s;
  fully split, the span is 3·τ + 60 ≥ 702 s. One session finishes before "the lower bound on any schedule". If s is
  meant without τ, then (1 + k)·s is not the source's bound.
- **(iii) "Measurements can only raise k from 1, never lower it."** x = 0.25, m = 8: k = 1 gives 2.5, k = 0.5 gives
  2.25, by the document's formula.
- **(iv)** It rests on D (a sketch) and leaves out S, B and R.
- **(v) Ski rental** is an analogy: after buying nothing more is paid; after a promotion the next one costs again.
  That 2 + k + 1/k is smallest at 1 is the arithmetic-geometric mean, not the break-even argument.
- **(vi) The regime.** The source sets k = 20 for 5 % because τ is far below the work between promotions (1.5 µs
  against 30 µs, p9). Here the reading before the first write (210 s) is 62 % of a median writing helper's life
  (341 s).
- **Fix.** Call k = 1 a starting value; compute k per job class from the measured τ, item length and m.

### B6. Theorem D [hand]

A sketch by its own account. Its one argument, "delays happen only while every worker is busy", is false: a
promotion also waits for the fit test, job-stop, the rework guard, unpublished predecessors (S plus the queue) and,
for free text, the plan and the publication of its tests. A promotion that waits for a free worker is the lazy
splitting the source sets itself apart from (p2-3: "independent from the load of the workers"). With B1's fix and
every unit a holder the bound is plausible for independent items; I could not prove or refute it (the source's
proof is in Coq, not in the paper).

### B7. Lemma 1: I1 holds by definition and promises less than it reads [hand; shares by script]

- **(a) The flaky rule publishes regressions.** A regression that fails with probability p is caught only if it
  fails twice: p². It is published with 1 − p² (p = 0.5: 75 %; p = 0.1: 99 %), and in p·(1 − p) of cases K loses the
  id for good. A test that fails in the full run and passes when rerun alone (order-dependent state) is a
  deterministic regression classed flaky.
- **(b) K holds ids, not content.** Only target files are pinned. A unit can make an old test pass by editing it.
- **(c)** A test that failed at the base and is not a target can fail for a new reason unseen.
- **(d)** "Every id in K_i ran and passed on M_i" with K_i = pass(M_i) is true by definition. The property wanted is
  K_i ⊆ K_{i+1}, which (a) breaks.
- **(e) "No revert of a published landing is needed."** One is needed after (a); after a job-stop or the owner's
  stop with half the parts published on his line (the job is not atomic: BHG p1, "otherwise it has no effect at
  all"); after a failed compare-and-set.
- **Fix.** An id that passed on the tree ahead and fails on the candidate is a failure unless it is shown flaky on
  the tree ahead; a changed K test file is listed in the report; the job publishes to its own line and to the owner's
  line once, at the close.

## Findings that weaken a claim

### C1. "Whom it serves" leaves out the algorithm's own entry condition [script on `jobs.jsonl`]

Section 0's shares reproduce: 33.2 % of jobs and 77.6 % of time at a 1-second check, 25.9 % and 75.3 % at 596 s. With
"the job ran a test" added (JobStart sends a repository without a test command to one session, and a unit without
targets is D1): 10.5 % of jobs and 40.1 % of time, 9.7 % and 39.8 % at 596 s. That is section 5's own F1 figure, not
the headline. And in that class the reference is not one session: jobs covering 69 % of his time already ran two or
more helpers at once, at a parallelism of 2.2.

### C2. "Every other job runs as exactly one session, with nothing added" [hand; script]

JobStart starts a full base run for every job in a repository with a test command, and every holder goes through
the landing check: C = max(w, S) + S, and nothing is reported done before publication (I2). The median job that never
splits lasts 145 s; at S = 596 s it becomes 8.2 times longer (2.1 times at S = 120 s). **Fix:** start the base run
only when the holder nears its first heartbeat; no landing check for a holder that never split.

### C3. The speed-up in the best case, at the document's constants [script, an ideal replay, not a run]

Independent 60-second items, no rework, every check passes, H1 true, four check runs at once that do not slow each
other; against one session that runs the suite once (w + S). The two figures are the two readings of the credit.

| work of the job | S = 1 s | S = 120 s | S = 596 s | tokens added |
|---|---|---|---|---|
| 20 min | 1.2 to 1.3 | 1.2 | 1.0 | 18 to 71 % |
| 40 min (his median large job) | 1.8 to 2.1 | 1.7 | 1.2 to 1.25 | 9 to 89 % |
| 80 min | 2.4 to 3.2 | 2.3 to 2.7 | 1.7 | 13 to 58 % |
| 5.3 h, 8 workers | 5.1 to 5.8 | 4.5 to 5.3 | 3.0 to 3.3 | 12 to 21 % |

The first helper starts 214 s + S after the job (810 s at this repository's suite), for a free-text job after the
plan and one more check run. Three times faster at S = 596 s needs more than five hours of independent work. This
does not meet "a very considerable amount of speed up" for the median large job, before any rework.

### C4. "No forecast decides anything": the inputs, sorted [hand]

| input | fact or forecast |
|---|---|
| K_0 | a fact of one run; a flaky test is in or out by chance |
| the test command, its ids, per-test results | given by whom? A program cannot find and parse the test command of an unseen repository; either a model does (a forecast) or a list of supported runners (specific scenarios). "Stable ids" fails for parametrised and renamed tests |
| targets of a list of issues | a model writes them |
| the free-text plan, its acceptance tests, its predecessors | a model, written before the code exists |
| equal signatures | a rule of thumb on text (D3c) |
| flaky by two runs | a sample of two (B7a) |
| m | r57-0414's check term uses Z = 341 s, the median of helper tasks given by hand; a kit unit is half of what is left of a job |
| the fit test at a promotion | a forecast of the new unit's tokens |
| S, τ, t0 | medians and a p90 of one person's transcripts on one PC; t0 is a helper's total applied to "tokens since the last new best" |
| before the base run ends, unseen repository | the dispatcher knows nothing: no K_0, no S, no c_max, no ids |

### C5. Tokens [hand; script]

- **The clock is not defined.** 1.26 M over 15 calls is 84 K a call: it counts every re-read. The plan's meter
  counts a cached re-read at about 1 % of a fresh token (library r57-0175). In counted tokens a split can lower the
  total (smaller windows) while fresh tokens rise (each helper reads the files again). The bound is in one unit, the
  cost in the other.
- **"The two clocks agree."** 1.26 M / 214.2 s = 5,880 a second holds only without S. With τ_time as the table
  defines it: 3,770 a second at S = 120 s, 1,555 at 596 s. The token credit is reached after 184 s, the time credit
  after 810 s, when the holder has spent 5.6 M tokens. The time clock decides alone; "barely delays" is wrong.
- **"Split into four pays 3.8 M (27 %)."** At S = 596 s three promotions need 2,430 s of credit; the median large job
  has 2,393 s of work. In the replay it splits once or twice.
- **What the rules add** against the model-decided kit, which never split and so added nothing: 1.26 M a promotion
  (median; the mean is higher, B1); a fresh session, at least as much, for every failed check, text conflict and
  restart; the plan call; the target runs at item commits.

### C6. "Serialisable (BHG p13)" [hand; BHG from the notes' quotes]

A unit reads its base and git's merge compares overlapping text, not what was read. Unit B reads a function that A
changes and writes elsewhere: both land, and no serial order gives that result. What holds is recoverable and
cascadeless, plus a check of the exact tree. Also [memory]: FF2(Pm, 1) has no field for a job that returns to stage 1.

### C7. Better-known methods [library records as cited; the rest from memory]

- **Shorten the check first.** The library's own ranking (c1-0403 to c1-0405, a hypothesis): shorten the run, then
  batch what waits, then test ahead. The document takes the third with "full runs only". S is in τ_time, in every
  landing, and twice in every small job (C2).
- **One cause, many failing tests.** The design computes failure signatures and uses them only to stop. Grouping a
  list's failing tests by signature before the first promotion (failure bucketing [memory]) would stop the two
  halves fixing one cause twice; I4 sees the duplicate only after a publication.
- **Trial merges at save points** (speculative merging [memory]): see D5.
- **A backup copy against a restart:** not decidable from the reading. Luby's remark (b) (p6: with an overhead at the
  first step "it is always better to continue the first run") is in the notes and was not weighed; a restart here
  costs a fresh session.
- **Batching** replaces testing ahead where the machine has no spare contexts: in the replay, one check at a time
  at S = 596 s is 1.2 to 1.8 times slower than four at once, and with 8 workers slower than with 4 (11,948 s against
  9,456 s for 5.3 h of work).
- **Calvin** needs each unit's sets in advance; I agree it cannot be used.

## Wording

- N1. "The later half is the oldest frame": 07 p8 says the upper half of the outermost loop's remaining range; p5-6
  says the outermost pair. For one flat list they coincide; the sentence joins two things.
- N2. Section 7 says all ten sources were read in full; the notes give parts for 01, 02, 06, 07.
- N3. Section 5, F4: "never a discarded branch" against "fresh session, base M".
- N4. "Job-stop" stops promotions and restarts in the handlers, not starts.

## Section 5's verdicts I would change

| finding | the document | after this review |
|---|---|---|
| F3, Codex 4 (one algorithm) | answered | not answered: D1, D3e, D3f, D4 |
| F4 (cost of a clash) | answered | the text contradicts itself on what a redo keeps (D4); D2c |
| F5 (the factor) | answered | partly: the inequality holds, the comparator is the kit's own (B4) |
| F9 (ratio on the wrong model) | answered | not answered: B1, B5 |
| F10 (reverts) | answered | partly: B7e |
| F12 (day one) | answered | partly: C4, last row; D4, first row |
| F16 (tokens unbounded) | answered | not answered: B1, B2, C5 |
| Codex 1 (lost obligation) | answered | partly: B7a, B7b, D2b |

## What held (tried to break, could not)

- Theorem C's inequality for a fixed m, as said in B4.
- The lower-bound reduction to Sgall's Theorem 5.
- The quotes I opened say what the document says: heartbeat Theorems 2 and 3 and the oldest frame (p6-7), the loop
  split into halves with the upper half promoted (p8), Zuul's window rule and its two ends, Luby's independence and
  black box, Sgall's Theorems 1 and 5.
- What is on the main line. With two items fixing one test, and with the head failing after the items behind it
  passed, every published tree was one the full command had passed. What goes wrong there is the unit list (D2).
- I2 as a rule: no chain of redone model work, apart from D2c.
- "Testing ahead is where the speed comes from" on a long suite: 1.2 to 1.8 times in the ideal replay.
- The algebra for x > 1 (k = √x, ratio (1 + 1/√x)²) and c·Z/S + 1 (1.57 and 3.84).
- Section 0's shares and the median large job (369 jobs, 14.2 M tokens, 2,393 s) from `jobs.jsonl`.
- Theorem B's inequality in every ideal replay (no rework): C ≤ 2·w + S.

## What I could not check

- The constants 210 s, 1.26 M, 341 s, 10.9 M, 6,860 tokens a second and 2.2: their scripts are not in the repository.
- Heartbeat's proofs (in Coq, outside the paper). Graham 1966 was not reopened; I used the notes' quotes.
- R, H1, the flaky share, restarts: nothing has run on the kit. Whether the kit's code delivers these events.
- Round 1's design and reviews were not opened; section 5 was taken as the hand-off states it.
- r57-0414 and r57-0416 were used from the library board's lines, not read in full.

## Appendix: the replay behind B1 and C3

Run with `node`. Variants: `asWritten` (a unit's credit counts its start and reading), `workOnly` (item work only),
`onlyH` (only the first unit promotes). Constants from section 4 of the document; 5,900 tokens a second is 14.2 M over
2,393 s. All in the kit's favour: independent equal items, no rework, every check passes, H1 true.

```js
const START = 4.2, READ = 210, TAU_TOK = 1.26e6, RATE = 5900;
function run({w, e, S, m, c, k = 1, variant}) {
  const tauT = START + READ + S, n = Math.round(w / e);
  let t = 0, id = 0, promotions = 0, W = 0;
  const mk = (items, first) => ({id: id++, unstarted: items, cur: 0, pre: first ? 0 : START + READ,
                                 creditT: 0, creditK: 0, first, done: false, fin: null});
  const units = [mk(n, true)], running = () => units.filter(u => !u.done);
  while (running().length) {
    let again = true;                       // Dispatch step 3, oldest holder first, while a worker is free
    while (again) {
      again = false;
      if (running().length >= m) break;
      for (const h of running()) {
        if (variant === 'onlyH' && !h.first) continue;
        if (h.creditT >= k * tauT && h.creditK >= k * TAU_TOK && h.unstarted >= 2) {
          const give = Math.floor(h.unstarted / 2);
          h.unstarted -= give; h.creditT = 0; h.creditK = 0;
          units.push(mk(give, false)); promotions++; again = true; break;
        }
      }
    }
    for (const u of running()) {            // one second
      W += 1;
      if (u.pre > 0) {                      // start and reading: overhead, not part of w
        u.pre -= 1;
        if (variant !== 'workOnly') { u.creditT += 1; u.creditK += TAU_TOK / (START + READ); }
        continue;
      }
      if (u.cur <= 0) { if (u.unstarted > 0) { u.unstarted--; u.cur = e; } else { u.done = true; u.fin = t; W -= 1; continue; } }
      u.cur -= 1; u.creditT += 1; u.creditK += RATE;
      if (u.cur <= 0 && u.unstarted === 0) { u.done = true; u.fin = t + 1; }
    }
    t += 1;
  }
  const fins = units.map(u => u.fin).sort((a, b) => a - b), slots = Array(c).fill(0); slots[0] = S; // base run
  let C = 0;
  for (const f of fins) {                   // landings first come, first served, c runs at once, all pass
    let i = 0; for (let j = 1; j < c; j++) if (slots[j] < slots[i]) i = j;
    const st = Math.max(f, slots[i]); slots[i] = st + S; C = Math.max(C, st + S);
  }
  return {C, speedup: (w + S) / C, workRatio: W / w, promotions, tokensAdded: promotions * TAU_TOK / (w * RATE)};
}
console.log(run({w: 2400, e: 20, S: 1, m: 8, c: 4, variant: 'asWritten'}));   // B1: workRatio 2.34, tokens +133 %
console.log(run({w: 2400, e: 60, S: 596, m: 8, c: 4, variant: 'workOnly'}));   // C3: speed-up 1.25
```

The shares of C1 and C2 are filters on `jobs.jsonl` in this folder: `files >= 2`, `work >= 4.2 + 210 + S`,
`tokens >= 1.26e6`, with and without `tests >= 1`; the unsplit jobs are the rest with `wall > 0`, each compared as
`(max(wall, S) + S) / wall`.

## Addendum after reading the Codex report (1 December 2026)

Everything above was written before `REVIEW-CODEX.md` was opened and is left as it was. This part was added after
reading it in full. "Traced" means followed by hand through section 2.3's handlers; "not rechecked" means taken from
the Codex report as it stands.

### Corrections to this report

1. **The landing rule is not sound as written** (verdict line 1; "What held", fourth point). Codex finding 2, third
   history, traced: Q fails at the base. A fixes Q without having it as a target. B, behind A, breaks Q. B's run ends
   first and passes: Q is not in K, not a target ahead, not B's own. A is published and Q enters K. B is then
   published on its earlier verdict and K loses Q. Tested one at a time, B fails. So testing ahead changes the
   verdict and I1 is false after the event. The two histories I tried did not include this one. Fix, as Codex gives
   it: at every change of head the stored per-test results are judged again against the current K; no new run.
2. **Sgall's reduction** ("What held", second point) holds only if the kit has no power Sgall's schedulers lack. The
   kit can stop and restart a unit and sees item commits. Codex's caution is right. B4 (iii)'s arithmetic stands.
3. **c·Z/S + 1** ("What held"): the arithmetic is right, the model is not. Workers are freed before the check, so
   one check slot saturates at m = c·Z/S (Codex finding 12). At Z = 341 s and S = 596 s that is 0.57: one worker
   already over-feeds it.

### In the Codex report and not in this one

- A flaky verdict from a trial run that is later discarded still takes the id out of K (traced).
- Results carry no attempt or queue generation: the result of a cancelled run can arrive after its rerun has started
  (traced).
- A promotion moves "unstarted" items while the holder may be starting one of them: no atomic claim (traced).
- r57-0414's width has a term for ready work. If that counts units only, a lone holder has width 1 and no worker is
  ever free to promote into (the board's line of the record read; the record not read in full).
- Theorem D: a job with long elapsed work and few tokens never reaches the token credit, so it never splits while
  workers are free (traced).
- The check window: Zuul limits the prefix of the queue that may run; the kit limits the checks running, so more than
  c_w trial trees can be exposed (09 read).
- Failed ids are rerun at every landing, old failures of a red base included (traced).
- Section 0's share counts whole-job totals over all threads, while the credit is per holder, so the true share is
  lower; 42 of the 248 "by hand" jobs qualify only by sessions started (not rechecked).
- The kit's present hooks, one at session start and five before a tool call, do not deliver token counts after a
  call or test results after a commit (not rechecked).
- A two-item list in which B needs A published: a deadlock if "predecessors are published" also binds inside one
  range. Under the reading of D5(c) there is no deadlock and no split. The text does not settle it.

### In this report and not in the Codex report

- The best-case speed-up at the document's constants (C3).
- The cost to small jobs over the whole population (C2); Codex gives one case, 1,192 s against 597 s.
- The budget that cuts a healthy holder (D3d).
- Faults found a whole unit late (D5).
- The reading "only the first unit promotes" saves theorem A and breaks D (B1).
- T* is not a lower bound when the span counts τ (B5 ii); τ's mean from its quartiles (B1).

### Where the two agree (Codex finding and this report's)

1 and D1; 2 and D2; 3 and D3, B2; 4 and B7, C6; 5 and D4, D3e; 6 and B1; 7 and C2, B3; 8 and B4, B3; 9 and B6;
10 and B5; 11 and D3c; 12 and C5; 13 and C1; 14 and C4; 15 and C7; 16 and the table of section 5's verdicts.
