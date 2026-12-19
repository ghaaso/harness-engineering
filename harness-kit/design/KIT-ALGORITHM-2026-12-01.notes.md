# Reading notes: the kit's decision layer by algorithm design and analysis (1 December 2026)

Kept by the designer session (kit-algorithm-design, Opus) as it read. Sources in
`C:\Users\User\Documents\projects\research-runs\kit-algorithm-2026-12-01\sources\` (outside the repository), text by
`pdftotext -layout`, whitespace squeezed, page markers added (`text\*.sq.txt`). Page = PDF page; slide decks by PDF
page, which for Wayne's decks equals the number printed at the slide's foot. Quotes are exact apart from symbols the
text extraction lost (marked [sym]). Each note: what the mechanism can do, what it cannot, the counterexample.

Download, 1 December 2026, 02:06: all ten items, `curl --ssl-no-revoke`, every PDF begins `%PDF-`, sizes as announced
in HANDOVER.md section 4. Item 8 (Bernstein, Hadzilacos and Goodman, chapter 1): the server refuses HEAD (403) but
serves a plain GET to curl's own user agent (200, 1,684,899 bytes, checked a second time without any user-agent
string); nothing was got round. Graham 1966 is an image scan: read from the archive's OCR text beside it.

## 01. Wayne, slides for Kleinberg and Tardos, "4. Greedy Algorithms I" (read: 4.1 interval scheduling, interval
partitioning, 4.2 minimising lateness; pages 1 to 37)

- Greedy can fail outright: the cashier's rule with postage denominations, "140¢ = 100 + 34 + 1 + 1 + 1 + 1 + 1 + 1"
  against "Optimal: 140¢ = 70 + 70" (p6). A greedy rule is right only where a proof says so for that structure.
- Interval scheduling: earliest finish time first is optimal (p13-14), proof by "stays ahead": the greedy's r+1-th job
  "finishes no later than" the optimum's, so it can replace it.
- Interval partitioning: "The depth of a set of open intervals is the maximum number of intervals that contain any
  given point. Key observation. Number of classrooms needed ≥ depth." (p22). Earliest start first uses exactly depth
  rooms (p23). Mechanism: a **structural lower bound** every solution obeys, met by the algorithm.
- Minimising maximum lateness on one resource: earliest deadline first is optimal (p32). Proof by **exchange**: "Exchanging
  two adjacent, inverted jobs i and j reduces the number of inversions by 1 and does not increase the max lateness"
  (p31); "Observation 1. There exists an optimal schedule with no idle time." "Observation 2. The earliest-deadline-
  first schedule has no idle time." (p28). Counterexample for shortest processing time first and smallest slack (p26).
- The three strategies, p33, verbatim: "Greedy algorithm stays ahead. Show that after each step of the greedy algorithm,
  its solution is at least as good as any other algorithm's." "Structural. Discover a simple "structural" bound
  asserting that every possible solution must have a certain value. Then show that your algorithm always achieves this
  bound." "Exchange argument. Gradually transform any solution to the one found by the greedy algorithm without hurting
  its quality."
- For the kit: the landing check is one resource that serves one landing at a time. If landings had deadlines, EDF
  would be the exchange-optimal order; the kit's objective is the job's end (makespan) and the order of service at one
  server with release times does not change the last completion as long as the server is never idle while a landing
  waits (Observation 1 and 2's idea: no idle time). Derived here, used in the deliverable's check-stage lemma.

## 02. Wayne, "11. Approximation Algorithms" (read: 11.1 load balancing, pages 1 to 15)

- p2: an "ρ-approximation algorithm. Runs in polynomial time. Solves arbitrary instances of the problem. Finds solution
  that is within ratio ρ of optimum. Challenge. Need to prove a solution's value is close to optimum, without even
  knowing what is optimum value." Mechanism: compare against **lower bounds** on the optimum, not the optimum itself.
- p4: "Input. m identical machines; n ≥ m jobs, job j has processing time tj. Job j must run contiguously on one
  machine. A machine can process at most one job at a time." Makespan = maximum load. p5: "Load balancing is hard even
  if m = 2 machines" (from PARTITION): the exact optimum is out of reach even with known sizes.
- p6: "List-scheduling algorithm. Consider n jobs in some fixed order. Assign job j to machine i whose load is smallest
  so far." It needs no size before the job runs on the machine it is given: the next job goes to the machine that is
  free first.
- p7: "Theorem. [Graham 1966] Greedy algorithm is a 2-approximation. First worst-case analysis of an approximation
  algorithm." "Lemma 1. For all k: the optimal makespan L* ≥ tk." "Lemma 2. The optimal makespan L* ≥ (1/m) Σk tk."
  ("One of m machines must do at least a 1/m fraction of total work.")
- p8-9 proof: the last job j on the bottleneck machine i; "When job j assigned to machine i, i had smallest load. Its
  load before assignment is L[i] - tj ; hence L[i] - tj ≤ L[k] for all 1 ≤ k ≤ m." Summing, L[i] - tj ≤ L*, and
  "L = L[i] = (L[i] - tj) + tj ≤ 2L*".
- p10-11 tightness: "m machines, first m (m - 1) jobs have length 1, last job has length m." List scheduling 2m - 1,
  optimum m. The counterexample is one long job arriving last: **the long unit started late** is the whole loss.
- p12-14: LPT (sort longest first, then list scheduling) is a 3/2-approximation by "Lemma 3. If there are more than m
  jobs, L* ≥ 2 tm+1" and "[Graham 1969] LPT rule is a 4/3-approximation", tight at (4m - 1)/(3m). LPT needs the sizes
  in advance: it is not available to a scheduler that learns a unit's size only when it ends.

## 03. Karger, MIT 6.854 Notes #25, "Online Algorithms" (2021 page; read all)

- Setting: "suppose input arrives a little at a time, need instant response"; "online, early decision without complete
  info can mess you up"; "problem isn't to decide fast, rather what to decide."
- Definition: "k-competitive if for all sequences etc. C_A(σ) ≤ k C_MIN(σ)"; "sometimes, to ignore edge effects,
  C_A(σ) ≤ k C_MIN(σ) + O(1)". "we think of competitve analysis as a (zero sum) game between algorithm and adversary";
  "can imagine that adversary is adapting to algorithm's choices (to get worst sequence)".
- Ski rental (rent 1, buy T): "Only choice is after how many days to buy." "worst ratio is at moment I have bought
  skis (adversary will stop there)". "Ratio (d+T)/min(d+1,T) minimized at d+1=T." "ratio is 2-1/T<2." Mechanism:
  **break-even**: pay rent until the rent paid equals the purchase price, then buy. Limit: one unknown (number of
  days), a purchase that makes every later day free, one currency.
- Graham's rule, P||max Cj: "Always assign to least loaded machine: any alg has 2 lower bounds: average load and
  maximum job size." Proof: "claim every machine has L-pj (else wouldn't have assigned last job to M1)"; "thus OPT ≥
  L-pj+pj/m"; "but OPT ≥ pj, so (2-1/m)OPT ≥ L". Better online algorithms exist ("Albers '97: 1.923") by "keep some
  machines small"; "algorithms not too bad, proofs awful!"
- Paging: "LRU, FIFO k-competitive", "Lower bound: no online algorithm beats k-competitive" (adversary "always ask for
  the one A doesn't have"). "Lower Bound can be proven without knowing OPT, often is." "competitive analysis doesn't
  distinguish LRU and FIFO, even though know different in practice." Mechanism and limit: the worst-case ratio is a
  guarantee, not a forecast of the typical case.
- Potential functions (move to front, "amortized cost: real plus potential", "summing telescopes potential and leaves
  real cost"): the tool for an amortised bound over a sequence of events.
- Randomised algorithms: "A randomized online algorithm is a probability distribution over deterministic online
  algorithms." Adversaries: oblivious, adaptive, fully adaptive ("knows all coin tosses. So algorithm is deterministic
  for it"). Yao: "If give random input for which no deterministic alg does well, we get a lower bound." Randomised
  marking paging is O(log k) against an oblivious adversary.
- For the kit: the job's sizes and failures are produced by model sessions, not by an adversary that reads the
  dispatcher; still, a worst-case ratio is the only guarantee that holds on every job (the owner's "consistent"). A
  bound is proved against lower bounds on the optimum (average load, longest job), never against the optimum itself.

## 05. Graham, "Bounds for Certain Multiprocessing Anomalies", BSTJ 45 (1966) 1563-1581 (read all, OCR text; the
formulas partly lost in OCR were read from the words around them)

- The machine (p1563-1564): "n identical processing units", tasks with "a partial-order < on T and a function μ:
  T → [0, ∞)". "Once a processor Pi begins a task Tj, it works without interruption on Tj until completion". The rule:
  "at any time t a Pi completes a task, it immediately (and instantaneously) scans the list L (starting from the
  beginning) until it comes to the first task Tj which has not yet begun to be executed. If all the predecessors of Tj
  ... have been completed by time t then Pi begins working on Tj." Otherwise the next; "If Pi proceeds through the
  entire list L without finding a task to execute then Pi becomes idle". Ties: "assign Tk to Pi, the processor with the
  smaller index." Mechanism: **no processor is idle while a task is ready**; durations are not used by the rule.
- Anomalies (p1567): ω changes if one "(i) Change[s] the task list L; (ii) Decrease[s] the function μ; (iii) Relax[es]
  the partial-order <; (iv) Change[s] the number of processors from n to n'." "While it might first be expected that
  (ii), (iii), or (iv) (with n' > n) would cause a decrease in ω, easy counterexamples show that is not always the
  case." Example 3: a different list shortens ω "by nearly a factor of two".
- Theorem (p1570-1571): if G' ≤ G (durations not longer, order not stricter) then ω'/ω ≤ 1 + (n - 1)/n'; "this bound
  is the best possible in the sense that it cannot be replaced by any smaller function of n and n'" (p1567). With n = n'
  this is 2 - 1/n.
- The proof's mechanism (p1567-1568), the one this design reuses: from the last-finishing task go back through the
  idle periods and build "a chain of tasks T_c1 < T_c2 < ... < T_cr which has the property that whenever a processor is
  idle (i.e., executing an empty task φi) then the other processor is executing one of the T_ck". The step that makes it
  a chain: if the task before were not a predecessor, then "P_i should not have been idle ... since at least one task,
  namely T_jk, was eligible to be executed at that time." Hence total idle ≤ (n' - 1) × (length of the chain), and
  n'ω' = (work) + (idle) ≤ nω + (n' - 1)ω.
- Tightness by varying each parameter alone (Examples 5 to 8, p1571-1580): changing the list, shortening tasks (Example
  6: "ω' ≥ 2n - 1 + ε for any list L' which may be used"), relaxing the order (Example 7), adding processors (Example 8:
  ratio "arbitrarily close to 1 + (n - 1/n')"). Counterexample to the intuition that more workers or a removed
  dependency can only help: they can lengthen the run by up to this factor, never more.
- Concluding remarks (p1580-1581): critical-path priority ("the "ready" task ... which currently heads the longest
  chain of unexecuted tasks") still has worst case "2 - 1/(n+1)" (formula partly lost in OCR; read from the words "the
  best possible bound on this ratio is given by"); with no precedence "4/3 - 1/(3n)". So a longest-path-first rule buys
  almost nothing in the worst case under precedence. Empirical: "examples in which ω'/ω0 ≥ 1.1 are quite common."
- For the kit: the guarantee needs only "no worker idles while a unit is ready", not the sizes. A worker held idle by a
  rule (a reservation, a predicted-overlap hold) breaks the chain step and with it the bound (Fable F5). A unit paused
  behind another adds a precedence edge: the bound then holds against the new graph's longer chain.

## 04. Sgall, "On-Line Scheduling - A Survey" (1998; read all, pages 1 to 32; references not read)

- The paradigms (p3-4): "Scheduling jobs one by one" (each job assigned before the next is seen); "Unknown running
  times. Here the main on-line feature is the fact that the running time of a job is unknown until the job finishes;
  an on-line algorithm only knows whether a job is still running or not." "at any time all currently available jobs
  are at the disposal of the algorithm; any of them can be started now on any machine(s) or delayed further." "Jobs
  arrive over time" (clairvoyant). The kit's units are of the second kind: **non-clairvoyant, with precedence, released
  over time** (new units appear as facts arrive).
- Competitive ratio (p2): "An on-line algorithm is σ-competitive if for each input instance the objective value of the
  schedule produced by the algorithm is at most σ times larger than the optimal objective value. The competitive ratio
  may depend on m, but should be independent of n". With an additive term (p3): "an algorithm is then σ-competitive if
  its objective value is at most some constant plus σ times the optimal objective value".
- Objectives (p4): makespan ("formalize the viewpoint of the owner of the machines"); total completion, flow and
  waiting time ("the viewpoint of a user"). The kit's per-job objective is makespan; across a backlog of jobs, the
  owner's own wait per job is flow time.
- Precedence (p5): "In the on-line framework a job is known only after all its predecessors in the dependency graph are
  processed". Restarts (p6): "a running job can be stopped and restarted later ... thus in order to finish, it has to be
  assigned to the same machine(s) for its whole running time without an interruption."
- Shop scheduling defined (p6-7): "flow shop, if the order of the tasks is fixed and it is the same for all jobs".
- List Scheduling (p7), verbatim: "(i) The jobs are ordered in arbitrary list (sequence). (ii) Whenever some machine is
  idle, we schedule on it the first job on the list which is available (i.e., it is not scheduled yet, the current
  time is greater than its release time, and all its predecessors in the precedence graph are finished)." "since it
  does not use the information about running times, it carries over to the paradigm [of] unknown running times."
- Theorem 1 (p7-8): "The competitive ratio of List Scheduling is 2 - 1/m." Proof with precedence and release times:
  "Let J1 be the job that finishes last. If no predecessor of Ji in the dependency graph finishes after the release
  time of Ji, we stop. Otherwise Ji+1 is defined as the latest-finishing predecessor of Ji. It follows that whenever
  some machine is idle, either one of the jobs J1,...,Jk is running or it is before the release time of Jk (otherwise
  one of the jobs Ji would be available and hence scheduled). The optimal schedule has to schedule these jobs
  sequentially from Jk to J1, and it can start only after Jk is released. This proves that the total time when some
  machine is idle is bounded by the optimal makespan".
- **Theorem 5 (p20), the lower bound that makes list scheduling "near the best possible"**: "For batch-style scheduling
  with unknown running times, no deterministic algorithm is better than (2 - 1/m)-competitive and no randomized
  algorithm is better than (2 - O(1/√m))-competitive." Proof: m(m - 1) + 1 jobs of length 1; "After we see which job is
  scheduled last, we change its running time to m. As the algorithm does not see the running times, it has to behave
  identically." And (p20): "Theorem 1 shows that List Scheduling is 2 - 1/m competitive also if release times are
  allowed ..., the same bound is true even with precedence constraints. This competitive ratio is tight for
  deterministic algorithms". Counterexample that fixes the limit: the long unit that happens to be started last.
- Theorem 4 (p19), reduction: a batch-style σ-competitive algorithm gives a 2σ-competitive one with release times, by
  phases; "for a certain class of algorithms the competitive ratio is increased only by 1 ... includes all algorithms
  that use a greedy approach similar to List Scheduling" (p20).
- Restarts with doubling (p21, related machines): "we guess that all jobs have some chosen running time, then run the
  appropriate schedule. If any job is not finished in the guessed time, we stop it, double the estimate, and repeat the
  procedure for all such jobs." Gives O(min(log m, log R)) there. Mechanism: doubling restarts buy a guarantee where
  placement depends on the unknown length; it costs a log factor.
- Parallel jobs (p21): greedy is 2 - 1/m "regardless of the rule by which we choose the job to be scheduled"; with
  precedence and non-malleable parallel jobs "no reasonable on-line algorithm exists" (lower bound m, p21-22).
- Shop scheduling one by one (p17): "For flow shop and job shop scheduling it turns out that no deterministic algorithm
  is better than 2-competitive. To design 2-competitive algorithm is trivial: just reserve for each job the needed time
  on both machines."
- Flow time (p24, p29-30): with unknown running times and no preemption, the waiting-time ratio can be (n - 1)t against
  0; "we have to use preemption"; Round Robin is 2-competitive for total waiting time (batch). With release times "no
  good on-line algorithms w.r.t. total flow time even for sequential jobs" (Ω(n^1/3) deterministic). Mechanism: for a
  user's wait across jobs, time-slicing is needed; for one job's makespan, it is not.
- Jobs over time, makespan (p26): "there exists a 2-competitive algorithm"; non-preemptive with known lengths "the
  simple algorithm which always schedules the available job with the longest running time; this algorithm is
  1.5-competitive", lower bound 1.3473. Greedy-Interval (p27-28): doubling epochs τ = 2^i, "4-competitive w.r.t. the
  total weighted completion time and simultaneously 3-competitive w.r.t. the makespan": one schedule near-optimal for
  two objectives at once (**bicriteria by doubling epochs**).
- Conflicting jobs (p30): only an independent set of the conflict graph may run at once; ratio 2 by colouring the
  available jobs and running one colour: the model for "two units that may not run together".
- Resource augmentation (p31): "If we allow the on-line algorithm to use machines with speed 1 + ε, there exists a
  (1 + 1/ε)-competitive algorithm for minimizing total flow time". Extra knowledge (p31): LPT order one by one gives
  "4/3 - 1/(3m), an improvement from 2 - 1/m".
- For the kit: (a) list scheduling's 2 - 1/m is the best any deterministic dispatcher can promise when unit lengths are
  unknown, so "near the best possible" has a precise meaning; (b) its proof survives release times and precedence,
  which is what lets new units appear during the run; (c) it does not survive a rule that leaves a worker idle while a
  unit is available.

## 07. Acar, Charguéraud, Guatto, Rainey and Sieczkowski, "Heartbeat Scheduling: Provable Efficiency for Nested
Parallelism", PLDI 2018 (read: sections 1 to 4, pages 1 to 8; read from `pdftotext` without `-layout`, the two
columns being mixed in the layout text; formulas whose symbols were lost were read from the words around them)

- The problem (p1-2): "the overheads of creating and managing parallel threads can overwhelm their benefits";
  "poor management of overheads can result in massive slowdowns in practice--sometimes as much as 50x"; "it is also
  easy to overcompensate by reducing overheads too much, thereby creating too few threads to keep cores well fed."
  Granularity control "aims at coarsening the leaf-level subcomputations"; lazy splitting "creating threads on demand,
  postponing the creation of threads until other workers are in need." Oracle-guided scheduling (a cost forecast per
  call) "breaks down when confronted with parallel functions whose complexity cannot be predicted reasonably precisely".
- The mechanism (p2): "at every N steps, the top-most stack frame corresponding to a parallel call [is promoted] into
  a proper thread". "The idea is to evaluate parallel function calls using conventional stack frames, essentially
  sequentially, and to promote these frames into proper threads when sufficient amount of sequential work has been
  performed since the last promotion." Against lazy splitting by steal requests (p2-3): "numerous steal requests may
  lead to a large number of promotions"; heartbeat "is independent from the load of the workers in the system. It
  relies solely on a processor-local decision, based on the number of cycles elapsed since the previous promotion, and
  is thus never too lazy nor too eager in creating parallelism."
- Bounds (p3; τ the cost of one promotion, N the heartbeat, w the sequential work, s the span of the fully parallel
  run): total work W ≤ (1 + τ/N)·w; total span S ≤ (1 + N/τ)·s; with work stealing T ≤ W/P + O(S), so
  T ≤ (1 + τ/N)·w/P + O((N/τ)·s); with N = kτ, T ≤ (1 + 1/k)·w/P + O(k s): "bounded overheads (e.g., 5% for k = 20),
  while increasing the span by k. Thus, for all programs with sufficient parallel slackness, where w/s ≫ kP,
  performance should be close to optimal." "The fact that these bounds hold is not immediate and, in particular, rests
  upon promoting the oldest possible frame." "unlike most scheduling techniques based on heuristics, hearbeat
  scheduling cannot be defeated by adversarial programs." "heartbeat scheduling is agnostic to the specific
  load-balancing algorithm".
- Formal rules (p5-6): HBStep runs a sequential step and adds one credit while "n < N ∨ ¬promotable(k)"; HBPromote
  applies when at least N steps have passed and a promotable frame exists: "the rule takes the oldest PAIRL frame in the
  stack and promotes it by spawning the corresponding right branch into a separate abstract machine." "Promoting the
  oldest pair is necessary to minimize the span degradation, similarly to how one should steal the oldest frame in
  work-stealing."
- Theorem 1 (correctness, p6): sequential, fully parallel and heartbeat evaluation give the same value. Theorem 2 (work,
  p6): work(heartbeat) ≤ (1 + τ/N)·work(sequential); proof by induction with "a nonzero number of credits". Theorem 3
  (span, p6-7): span(heartbeat) ≤ (1 + N/τ)·span(parallel); "much trickier"; "critically relies on the fact that we
  systematically promote the oldest promotable frame". Mechanised in Coq.
- Implementation (p7-8): promotion needs "constant-time access to the top-most promotable frame"; a frame may be popped
  "before it is promoted (e.g., the left branch of a pair terminates before the right branch gets promoted)"; polling
  "in between every sequential block". When promoted, "the left-branch has already begun its execution". Loops: the
  promotion "splits the range of that loop in half".
- What it can and cannot do, for the kit. Can: give a split rule with **no forecast** whose cost on any job is a fixed
  share of the sequential work (a job that never reaches N of work is never split: cost exactly sequential), and whose
  loss of parallelism is a fixed factor of the span. Cannot, as published: (1) it assumes a promotion costs τ and the
  promoted branch costs no more than it would have sequentially; a kit helper re-reads context (a fixed load per unit,
  hc1-0104), which is part of τ only if τ is measured to include it; (2) the work bound compares with one sequential
  run, so it is the owner's "never much worse than one session" in work, while the time bound needs w/s ≫ kP; (3) the
  span bound needs the oldest latent unit promoted first; (4) it counts steps on one processor's clock, so the kit's
  "credit" must be the work done by the session holding the latent units since its last promotion; (5) no serial stage
  after the work: the landing check is outside its model.

## 06. Schwiegelshohn, slides from Pinedo's "Scheduling" (2006, on Pinedo's site; read: notation pages 9 to 13 and
the flow-shop part, pages 134 to 167; the rest of the 207 pages not read)

- Notation (p10): "Pm : m identical machines in parallel"; "Fm : flow shop with m machines in series ... each job must
  be processed on each machine using the same route ... queues between the machines ... FIFO queues, see also
  permutation flow shop"; "FFc: flexible flow shop with c stages in series and several identical machines at each
  stage, one job needs processing on only one (arbitrary) machine at each stage." (p12) "precedence constraints (prec)
  ... representation as a directed acyclic graph (DAG)"; "preemption (prmp)". (p13) "machine breakdowns (brkdwn)".
- The kit's machine is FF2 with m identical machines at stage 1 (sessions doing the work) and one at stage 2 (the
  landing check), precedence among the jobs, stage-1 times unknown: FF2(Pm, 1) | prec, non-clairvoyant | Cmax.
- Flow shops (p134): "The main objective in flow shop scheduling is the makespan. It is related to utilization of the
  machines." "If the First-come-first-served principle is in effect, then jobs cannot pass each other. Permutation flow
  shop". Recurrence (p135): C(i, jk) = max(C(i-1, jk), C(i, jk-1)) + p(i, jk): a job leaves stage i when both its own
  previous stage and the previous job on this stage are done. "There is always an optimal schedule without job sequence
  changes in the first two and last two machines."
- F2||Cmax (p144): "The optimal solution is always a permutation. Johnson's rule produces an optimal schedule." Set I:
  p1j ≤ p2j, scheduled first in increasing p1j (SPT); Set II: p2j < p1j, afterwards in decreasing p2j (LPT). Proof by
  adjacent interchange (p145-146), the exchange argument of source 01. "The SPT(1) - LPT(2) schedule structure cannot be
  generalized to yield optimal schedules for flow shops with more than two machines." (p151) "F3 || Cmax is strongly
  NP-hard."
- Proportionate flow shop (p151): with p(i, j) = pj, "C max = Σ pj + (m - 1) max(p1, ..., pn) ... (independent of the
  sequence)".
- **Flexible flow shop, the kit's shape (p165-166)**: "FFc | pij = pj | Cmax ... LPT heuristic optimal for a single
  stage ... NP hard". Example "p1 = p2 = 100 p3 = p4 = ... = p102 = 1; 2 stages: 2 machines at first stage, 1 machine
  at second stage": the longest-first schedule is worse than the optimum (the slide's figures 201 and 102 are its
  Gantt charts; not all of their labels survive in the text). Counterexample: **longest first starves the single
  second stage at the start and then queues every landing at the end**; long jobs first is right for stage 1 alone,
  wrong when one machine follows.
- SPT for total completion (p167): "SPT rule is optimal for FFc | pij = pj | ΣCj if each stage has at least as many
  machines as the preceding stage" (the kit has fewer at stage 2, so not this case).
- Job shops (p168): "If a job from J1,2 has completed its processing on machine 1 the postponing of its processing on
  machine 2 does not matter as long as machine 2 is not idle." Mechanism used in the deliverable: the makespan of the
  last stage depends on its idle time, so the rule at the single check is **never idle while a landing waits**.
- What the material does not give: a bound for FF2(Pm, 1) with unknown stage-1 times and precedence. The deliverable
  derives one by Graham's chain argument (source 05) with the check as one more resource, and says it is derived here.

## 08. Bernstein, Hadzilacos and Goodman, "Concurrency Control and Recovery in Database Systems" (1987), chapter 1
(read: 1.1 and 1.2, pages 1 to 11; 1.3 and 1.4 left to the successor, HANDOVER-2.md)

- Atomicity (p1): "1. each transaction accesses shared data without interfering with other transactions, and 2. if a
  transaction terminates normally, then all of its effects are made permanent; otherwise it has no effect at all."
- Commit (p5): "Executing a transaction's Commit constitutes a guarantee by the DBS that it will not abort the
  transaction". "a user should not trust T's output until the DBS tells the user that T has committed."
- Cascading abort (p6-7): "The effects of a transaction T are of two kinds: effects on data ... and effects on other
  transactions, namely, transactions that read values written by T. Both should be obliterated." "Aborting these
  transactions may trigger further abortions, a phenomenon called cascading abort."
- **Recoverable** (p7): "T cannot commit until all transactions that wrote values read by T are guaranteed not to
  abort, that is, are themselves committed." "An execution is recoverable if, for every transaction T that commits,
  T's Commit follows the Commit of every transaction from which T read." "delaying the processing of certain Commits is
  one way the DBS can ensure that executions are recoverable."
- Output through users (p8): "The DBS can prevent users from prematurely propagating the effects of an uncommitted
  transaction T by deferring T's output statements until after T commits." For the kit: nothing is reported to the
  owner as done before its landing is audited.
- **Avoiding cascading aborts** (p9): cascades "entail the possibility of uncontrollably many transactions being forced
  to abort because some other transaction happened to abort ... In practice, DBSs are designed to avoid cascading
  aborts." "a DBS avoids cascading aborts (or is cascadeless) if it ensures that every transaction reads only those
  values that were written by committed transactions." "To achieve cascadelessness, the DBS must delay each Read(x)
  until all transactions that have previously issued a Write(x, val) have either aborted or committed."
- **Strict** (p10-11): "delays both Reads and Writes for x until all transactions that have previously written x are
  committed or aborted. Strict executions avoid cascading aborts and are recoverable." Then "the Abort operation can be
  implemented using before images" (for the kit: undo of a landing by revert is correct only under strictness).
- For the kit (reasoned here): a unit = a transaction; its base = what it reads; its landing = its commit. Fable F10's
  cascade is a non-cascadeless execution: units started on a provisional landing read uncommitted data. Rule: a unit
  starts or rebases only on an audited (committed) main line.

## 08, continued. Sections 1.3 and 1.4 (pages 11 to 23; read by the second designer session)

- Strict (p11): "a DBS that ensures strict executions delays both Reads and Writes for x until all transactions that
  have previously written x are committed or aborted. Strict executions avoid cascading aborts and are recoverable."
- Serialisable (p13): "an execution is serializable if it produces the same output and has the same effect on the
  database as some serial execution of the same transactions." Consistency (p15) rests on "each transaction preserve
  database consistency": the counterexample for the kit is a unit that passes its tests yet breaks a contract no test
  holds (Codex 2); serial landing order proves nothing about meaning.
- Order (p15-16): a user who needs T1 before T2 must wait for T1's commit before submitting T2: the kit's rule that a
  successor starts only on a published predecessor.
- Scheduler (p20-21): execute, reject or delay; it "can predict neither the operations that will be submitted in the
  future nor the relative order": the non-clairvoyant position of the kit's dispatcher.

## 09. Zuul, project gating (read all of the page's text)

- "A gating system should always test each change applied to the tip of the branch exactly as it is going to be
  merged." Dependent pipeline: "speculative execution of test jobs; it assumes that all jobs will succeed and tests them
  in parallel"; "if one fails, then changes that were expecting it to succeed are re-tested without the failed change.
  In the best case, as many changes as execution contexts are available may be tested in parallel and merged at once. In
  the worst case, changes are tested one at a time". Jobs for E: "merge changes A, B, C, D and E, then test".
- Window: "Each time a change successfully merges, the window is increased by one. Each time a change fails, the window
  is halved"; start "twenty changes by default"; floor and ceiling; "if builds frequently succeed, the window should be
  large ... if they frequently fail, it should be small in order to minimize waste."
- Global repo state: one frozen state per queue item for all its jobs.
- Can: raise the check's throughput with spare execution contexts, never later than serial, model work never reset
  (speculation lives in the queue). Cannot: judge against a failing base (the kit's obligations do that); help when the
  machine has no spare contexts or tests contend for them.

## 10. Luby, Sinclair and Zuckerman 1993 (read all, pages 1 to 13; re-extracted without -layout)

- Setting (p2): run A for t1, restart "using an independent sequence of random bits" for t2, ...; the only information
  is whether A stopped. Theorem 3 (p5): with the distribution known, (t*, t*, ...) is optimal; Theorem 4 (p7): still
  optimal among probabilistic and mixed (suspend and continue) strategies.
- Universal strategy (p9): S_univ = (1, 1, 2, 1, 1, 2, 4, 1, 1, 2, 1, 1, 2, 4, 8, 1, ...); Theorem 5: T(S_univ, p) ≤
  192·ℓ_p(log ℓ_p + 5); Remark (c) (p11): any constant factor works if the time per length stays balanced. Theorem 7
  (p11): every strategy has some p with T ≥ (1/8)·ℓ log ℓ.
- Remark (b) (p6): with an overhead at the first step "it is always better to continue the first run": a restart with a
  fixed cost τ must be weighed against it.
- Cannot, for the kit: independence (same model, same brief) and black box (the kit has progress facts); a healthy long
  run is cut a log factor of times in the worst case.
