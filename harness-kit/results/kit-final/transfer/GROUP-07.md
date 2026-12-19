# Group 7

33 blocks, from: S1 S2 S3a S3b S4a S4b S5a S5b S6a S6b

### S1-37. A unit is redone whole or not at all; a dear unit is cut into groups; a node is split so that its readers depend on as little of it as they use
- From: P51-51, P51-56, P51-57 (`skyframe-content.txt` 5-23, 124-203).
- In the field: "the invalidation of a node is an all-or-nothing affair: when a dependency changes, the dependent
  node is always rebuilt from scratch, even if a better algorithm would exist that would mutate the old value".
  Reasons for not mending in place: "limited performance gains" and the "Difficulty to validate that the result of
  the mutation is the same as that of a clean rebuild would be". Instead a dear step is decomposed (an app's classes
  split into groups compiled apart, so unchanged groups are kept). Nodes are split by what readers need: the state
  of a file (does it exist, its kind) apart from its content, "because the latter can be used in cases where the
  contents of the file are not actually needed". Sizes: none. [account]
- In the kit: a place that failed or was invalidated is written again whole from its inputs; a place too dear to
  redo is cut smaller; and a place's summary is kept apart from its body so that most readers depend on the summary
  only.
- Law carried: no formula. The field's reason carries as a statement about checking: a mended product cannot be
  shown equal to a fresh one without making the fresh one.
- Condition carried: met where places are small enough that redoing is cheap (the record's group 3, "discard-and-
  remake ... is cheap only if the place is small").
- Size carried: none.
- Group: 7 (the size of a piece; the way out) and `new: invalidation and reuse`.
- Competes with, depends on: stands with "few tries, then discard" in the record's section 5, row 4, from a field
  that had the choice and gave its reason.
- Opened: account only.

### S1-41. Split off a new worker only after enough own work since the last split, and split the outermost part first: overhead and delay are then both bounded with no estimate of sizes
- From: P51-29, P51-30, P51-31, P51-32, P51-33, P51-34, P51-35, P51-36, P51-37, P51-39 (Acar and others, "Heartbeat
  scheduling", `kit-algorithm-2026-12-01/text/07-hb.txt` 26-719); C50-7, P52-37 (second-hand copies).
- In the field: parallel calls run as ordinary calls; every N units of work the oldest pending parallel call is
  promoted to a real thread. With τ the cost of one promotion: total work ≤ (1 + τ/N) w and span ≤ (1 + N/τ) s; with
  N = kτ: "bounded overheads (e.g., 5% for k = 20), while increasing the span by k"; near optimal "for all programs
  with sufficient parallel slackness", w/s ≫ kP (`07-hb.txt` 40-90 [opened]; the Greek letter is lost in the copy).
  The bounds "rest[s] upon promoting the oldest possible frame"; the decision is "processor-local", "never too lazy
  nor too eager", and "cannot be defeated by adversarial programs". What it replaces, each with its failure:
  hand-tuned cut-offs and block sizes (2048 items; min(8P, 2048), which "in an already-parallel context ... might end
  up creating an overwhelming number of threads"); cost prediction ("breaks down when confronted with parallel
  functions whose complexity cannot be predicted"); splitting when another worker asks (a burst of requests "might
  all have to wait ... because the system has been 'too lazy'"); and any "irrevocable sequentialization", after
  which "the work of the sequentialized task, which is large, now directly factors into the span". Sizes [account]:
  τ measured 1.2 to 1.9 µs, N set to 30 µs; below 10 µs over-parallelised, above 100 µs under-used; hand-tuned codes
  showed thread-creation overheads over 25 % in 10 of 28 cases, heartbeat under 5 % in all, with threads fewer "in
  many cases at least one order magnitude". Mechanics: a join counter per thread, a pool of ready threads; a loop is
  one descriptor split in half at promotion. Condition: the forks are written in the program; it decides only when
  latent parallelism becomes real.
- In the kit: a worker holding a piece with independent parts hands one off only after it has itself done k times
  what a hand-off costs, and hands off the largest (outermost) remaining part.
- Law carried: tokens ≤ (1 + 1/k) × the one-hand tokens; longest chain ≤ (1 + k) × the fully split chain. τ → the
  cost of starting a worker; N → own work between two hand-offs; "oldest frame" → the largest remaining independent
  part; the loop descriptor → a list of like places halved at each hand-off.
- Condition carried: "the forks are given" is met only where the independent parts of a piece are known from the
  map (S1-3). Slack w/s ≫ kP is the record's Q12, not measured.
- Size carried: τ here is between a launch of 3.8 s and a helper's median 209 s to its first write (C50-24;
  `MEASUREMENTS.md` line 214 [opened]; the start cost apart from useful reading was "not counted"). At k = 20 that
  puts N between about 76 s and about 70 minutes of own work per hand-off [mine]: with workers that are sessions the
  5 % rule allows a split only on pieces of the order of an hour; with a worker of one request, τ is one start and N
  is of the order of a minute. The size hangs on Q13 and on what a start costs in tokens (Q3).
- Group: 7 (the size of a piece) and 1.
- Competes with, depends on: against the cut made wholly beforehand into more pieces than slots (the record's group
  1) and against a piece size from a measured order (group 7): list (d) 1. The field's verdict on fixed cut-offs
  ("no guarantee ... on different input data") is about the first.
- Opened: `07-hb.txt` 40-90; `MEASUREMENTS.md` line 214.

### S2-30. The retry ladder: counted retries with growing waits, blame for the right party, a changed form, then a held state
- From: ACC-P37: P37-4; ACC-C37: P37-28, C37-6, C37-44; ACC-P38: P38-40, P38-48, P38-52, P38-70, P38-73, P38-74;
  ACC-P39: P39-48, P39-70; ACC-O2: O2-14, O2-33; ACC-O2b: O2b-29; FIELD-KIT-labsched: A7-005, A7-015, A7-048.
- In the field: failure is met on rungs, each with a count. (1) Retry the task. Spark: "Number of continuous
  failures of any particular task before giving up on the job ... If any attempt succeeds, the failure count for the
  task will be reset", 4; a stage, 4 attempts in a row (X-261 2983-2992, 3036-3049); a flow, 2 (4675-4679). WDL: 0
  by default, "A value of 0 means that the task as not retryable"; success may be any declared code (X-257
  6163-6187). Dask and Parsl: 0 by default. TaskVine: without limit by default, so that "a task that always fails is
  retried for ever" (account). Snakemake: `--retries 3` in its example, the rule's own count for "platform
  independent behavior" and the run's for "unreliable cluster or cloud systems" (X-246 1396-1410). (2) Wait longer
  each time: "The wrapper reschedules failed tasks a maximum number of times, each time doubling the initial waiting
  interval, after which the parent process ... is paused" (`aiida-engine\text.txt` line 847 [opened]); fetches: 3
  retries 5 s apart, "The maximum delay caused by retrying is 15 seconds" (X-261 1120-1121). (3) Blame the right
  party. HyperQueue: "When a worker is lost, then all running tasks on the worker are suspicious ... If the count
  reaches the limit, then the task is set to the failed state. By default, this limit is 5"
  (`hyperqueue\jobs_jobs.md` lines 431-436 [opened]); the count does not rise when the worker stopped for a known
  reason (account). Spark excludes workers: a task is tried once on an executor and twice on a node; two different
  tasks failing on one executor exclude it for the stage; an exclusion ends after 1 h; the application fails after
  max(2 × executors, 3) executor failures, and failures older than a set interval do not count (X-261 2759-2871,
  592-607). (4) Change the form. A transfer is first tried with 6 parallel connections and after a failure with "the
  safer, but slower single connection" (X-253 799-849); an optimised path "will fallback automatically to
  non-optimized implementations if an error occurs"; alternatives are tried "in order. The first ... that
  successfully produces [a result] is used" (X-261 3841-3845, 4021-4031). (5) Stop without losing what is done.
  Past the count "the job is marked as a fatal failure"; a rescue DAG marks the finished nodes and a resubmission
  restarts "from the point of failure"; replanning moves the rest to another resource (X-253 815-849; X-250 L895);
  recovery at three levels: mapper, executable workflow, scheduler (X-254 183-205). AiiDA pauses for a person,
  because otherwise a lost network would make every job fail "and, in a big cascade, all their parent processes
  too"; it cannot "tell a temporary from a permanent fault before the retries run out" (account; X-237 111-112).
  CWL names temporary and permanent failure and leaves the policy to the engine (X-256 L397-403).
- In the kit: `TRANSFER.md` group 7 (the way back and the way out) and section 5 row 4.
- Law carried: for each place a count of failures in a row, with a limit; waits w_k = w_0 × 2^k; a failure caused by
  the carrier (a refusal, a time-out, a rate limit) is charged to the carrier and not to the place; a carrier (a
  model, a prefix, a route) on which several different places fail is taken out for a set time; the second try
  changes form; at the limit the place is held with its state, its dependents wait and the rest of the job goes
  on; a later run starts from what has landed.
- Condition carried: the field's counts (3 to 5) are for faults it takes to be passing ones, and it has no rung for
  wrong work that returns normally. So the ladder carries whole for failures of transport; for failed checks it
  meets `TRANSFER.md` group 3 point 4 (one or two tries). The two can be told apart in the kit (a check's verdict
  is not a transport error), where the field cannot tell temporary from permanent beforehand.
- Size carried: 4 in a row; 5 crashes; 3 × 5 s; exclusion for 1 h; two forms of a transfer. In the kit each retry
  costs a whole request, and a wait that outlasts the cache (5 minutes, Q4) pays the prefix again [mine].
- Group: 7.
- Competes with, depends on: `TRANSFER.md` group 3 point 4 and section 5 row 4; S2-31 (raise the class at a retry);
  S2-11 (a second start in place of a retry). Depends on S2-6, S2-33.
- Opened: `aiida-engine\text.txt` line 847; `hyperqueue\jobs_jobs.md` lines 431-436.

### S2-32. The size of a piece or batch: two caps, a set-up term, and re-cutting from measured sizes
- From: ACC-P38: P38-55, P38-61, P38-63, P38-80; ACC-C37: C37-2, C37-9, C37-10, C37-15; ACC-O2b: O2b-31.
- In the field: the size of a piece is set between the fixed cost of a piece and the cost of one that is too large,
  and is corrected from what the run measures. Packing with a set-up term: bytes are packed into read partitions of
  at most 128 MiB and each file adds an "open cost" of 4 MiB; "It is better to overestimate, then the partitions
  with small files will be faster than partitions with bigger files" (X-261 2239-2253); a suggested greatest and
  least number of partitions rescales the cut (4075-4097). Default counts: the cores of all executors "or 2,
  whichever is larger"; 200 for shuffles (2171-2177, 4820-4824). A batch is closed by whichever cap is reached
  first, records or bytes (3831). "Larger batch sizes can improve memory utilization and compression, but risk OOMs
  when caching data"; sizes "carefully chosen to minimize overhead and avoid OOMs" (4243-4245, 4501-4511). Dask:
  "large batches avoid more per-batch overhead, but batches that are too big can take a long time to submit and
  unreasonably delay the cluster from starting its processing" (X-241 1463-1471). Re-cutting during the run
  (adaptive execution, on by default): the plan is re-made "in the middle of query execution, based on accurate
  runtime statistics": contiguous small pieces are merged up to an advisory 64 MB "to avoid too many small tasks"; a
  piece is skewed when it is over 5 times the median and over 256 MB, and is split; on a busy cluster fewer and
  fuller pieces are advised (3427-3557). The sizes of large and skewed pieces are recorded exactly, which "helps to
  prevent OOM by avoiding underestimating shuffle block size" (1232-1251).
- In the kit: `TRANSFER.md` group 7 point 2 (the size of a piece from a measurement) and its C11 (slow pieces cut
  finer).
- Law carried: places are packed into a request up to a cap in tokens, counting for each place a fixed set-up (its
  margins and instructions), over-estimated; a request is closed at the first of two caps (places; tokens); after
  the first results, kinds whose pieces come out small are merged, and a piece that takes more than 5 times the
  median of its kind, and more than an absolute floor, is split.
- Condition carried: sizes measured during the run by a program (met). The field's "too large" is memory. The kit's
  is the good range of a window and the faults per decision as the number of decisions in a request grows
  (`TRANSFER.md` measurement 11: which way that runs for a model is not known).
- Size carried: 128 to 4 (a set-up of 3 % of a full piece); skew at 5 medians; merging up to a quarter of the skew
  floor (64 against 256). Their equivalents in tokens need Q7.
- Group: 7 (point 2) and 1.
- Competes with, depends on: S2-4 (a cluster's size from the overhead alone); group 3 (one place a request). Depends
  on S2-26.
- Opened: account only.

### S3a-16. Nested loops with bounded tries and a wider reach at each level
- From: `ACC-P48` P48-1 (SWE-AF l.3, 26-59), P48-3 (l.73), P48-7 (l.116-153), P48-8 (l.108-112, 155-165), P48-9
  (l.167-176), P48-13 (l.243-259).
- In the field: "concentric control loops with increasing blast radius and decreasing frequency", set against "flat
  retry logic — the same agent retries the same task with no change in strategy, context, or scope". Inner loop,
  coder and reviewer: "up to max_coding_iterations (default: 5) per issue"; a block is "reserved for security, crash
  and data-loss concerns"; it escalates "when the same blocking finding survives the stuck window (three fix
  iterations) or the iteration budget is exhausted". Middle loop, an advisor, "max_advisor_invocations (default:
  2)", with five actions: retry with relaxed criteria ("Dropped criteria become technical debt"), retry with
  another strategy, split, accept with debt, escalate; on its last call the prompt says so. Outer loop, a replanner
  that sees the whole state: continue (skipping what depends on the failed, with failure notes), restructure the
  remaining graph, reduce scope, abort; "if the replanner agent itself fails ... the system defaults to CONTINUE,
  not ABORT". A changed plan is applied in five steps and the levels computed again, completed work counting as
  satisfied; kept: "no cycles, no orphaned dependencies, no lost state". Review of the architecture: "up to
  max_review_iterations + 1 rounds ... If the loop exhausts, the last revision is auto-approved"; "a revision that
  cannot finish costs the revision, not the whole plan". The verify and fix loop: "up to max_verify_fix_cycles + 1
  times". Sizes: "a typical build orchestrates 400-500+ agent invocations across 22 specialized roles". The text is
  an architecture document; it reports no measured outcome.
- In the kit: `TRANSFER.md` group 7 (the way back and the way out) and group 3, point 4 (few tries).
- Law carried: every loop has a cap and an exit upward to a loop of wider reach; when the deciding step itself
  fails, the default is to go on. [mine] the most requests one flagged issue can take before the outer loop:
  (1 + 2) coding loops x 5 iterations x 4 calls = 60.
- Condition carried: none of it is measured; the caps are the makers' defaults. Whether a model can choose among
  the five actions better than a fixed rule is not shown.
- Size carried: the defaults 5, 3 and 2, and 2 or 4 calls an iteration (S3a-18).
- Group: 7
- Competes with, depends on: `TRANSFER.md` section 5, row 4 (back for a computed number of passes, or one or two
  tries and discard): a third form here, a change of strategy or scope before the next try. Row 3: sub-issues and a
  changed plan enter at the level's barrier. List (d).
- Opened: account only.

### S3a-30. The step-by-step loop's two failures: stopping early and repeating; where failures fall once the plan is right
- From: `ACC-O3` O3-18 (LLMCompiler l.410-416, 633-786, 1014-1042), O3-24 (l.803-805).
- In the field: the sequential agent (i) stops calling tools before it has what it needs and answers on a partial
  basis; (ii) repeats the same call, "often leading to infinite loops or exceeding the context length limit".
  Sizes: on a task of eight searches about 85 % of step-by-step runs stop before all eight, the planned form
  completes all eight in 99 %; added prompts lift the first from 68.60 to 72.47, "an imperfect solution"; "the
  earlier it stops, the greater the decline in accuracy". About 10 % of runs on another task take more than four
  calls and reach under 10 % accuracy (about 50 % when planned); 20 % of runs on a third show repeated calls; 5 %
  still loop after the added prompts; 15 % for another sequential agent. What a fixed plan loses: the retry with
  another name that helps in the three-call cases, under 3 %. Failures of the planned form (10.6 % of runs):
  planner 8 %, executor 64 %, final answer 28 %; planner errors "only 3 instances in total". Giving each tool
  "only relevant contexts" leaves slightly fewer executor and answer failures. Named and not tested: a structured
  scratchpad "rather than simply appending observations".
- In the kit: `TRANSFER.md` group 7, point 3 (the end of a pass by a law); the same two kinds as S3a-13's step
  repetition (15.7 %) and ending too early (6.2 %), here in one agent's loop.
- Law carried: none.
- Condition carried: retrieval and arithmetic tasks, models of 2023.
- Size carried: with the list of calls fixed before the work, both kinds fall to about 1 %; the price is the under
  3 % of cases that needed a retry the plan did not foresee.
- Group: 7
- Competes with, depends on: S3a-31; S3a-16 (caps).
- Opened: account only.

### S3a-43. Stations to which work returns: the load on each, the product form, what the proof needs
- From: `FIELD-KIT-learning.md` A8-001 (Gallager s.6.7; Zukerman s.20.1), A8-002 (one station with feedback),
  A8-003 (closed network), A8-004 (several servers), A8-005 (the proof); `ACC-Q1` Q1-3 (Gallager l.1166-1364), Q1-4
  (l.1366-1428), Q1-5 (l.1430-1532), Q1-6 (l.1476-1523, 2244-2256, 2616-2647), Q1-9 (l.2587-2816), Q1-10 (Zukerman
  l.5393-5445, 5906-5988), Q1-20 (l.7766-7887).
- In the field: k stations with exponential service at rate mu_i; work from outside arrives at station j as a
  Poisson stream of rate r_j; work finished at i goes to j with probability Q_ij, and "a departure from node i can
  re-enter node i" [opened Gallager l.1585], or leaves. The choices of the next station are "IID, independent of
  the customer routing at other nodes, independent of all service times" [opened l.1594-1596]; the order of service
  "really makes no difference ... since the customers are statistically identical" [opened l.1604-1606]. Law
  [account; exercise 6.24, quoted in Q1-9, restates it]: the rate into each station solves lambda_j = r_j + sum
  over i of lambda_i Q_ij; with rho_j = lambda_j / mu_j < 1 everywhere the joint state is a product of
  single-station forms, p(m) = product of (1 - rho_i) rho_i^m_i; mean number rho_j / (1 - rho_j); mean time
  through the network (sum of the mean numbers) / (sum of the r_j). One station whose work returns with
  probability p: lambda = r / (1 - p); the same follows from one longer service, a geometric sum of passes
  (Zukerman, homework 20.1 [opened l.15066]). With returns the flows inside are not Poisson ("a burst of many
  feedback arrivals ... Clearly, this is not a Poisson process" [opened Zukerman l.14904]), yet the product form
  holds and the stream that leaves is Poisson, in steady state only (Q1-4, Q1-6, Q1-20). The argument for stations
  in a row fails as soon as there is "any cycle" (Q1-5). The proof guesses the process run backwards and checks it;
  it "verifies a guess; it does not produce one" (Q1-3, Q1-10). Several servers a station keep the form (A8-004,
  Q1-9). A closed network of M items depends only on relative loads; its constant is "tedious to calculate"
  (A8-003). Sizes (a worked case): outside rates 20 and 24 a second, total rates 100 and 80: the stations carry 2.3
  and 1.8 times what enters; a mean time of 100 ms through the network needs a service rate of 134.2 against 100
  for bare stability [opened Zukerman l.15236]. Cannot: a route that depends on how often an item has passed;
  finite room; the product form holds at one instant only.
- In the kit: `TRANSFER.md` group 7, point 4: the load on the check when failed places return.
- Law carried: lambda_check = r / (1 - f); for several stations (write, check, whole check) the traffic equations
  with Q_ij the measured shares of places going from i to j. Stations are the kit's slots of each kind, items the
  places, p the share f that fails a check.
- Condition carried: the load law is conservation of flow and holds whatever the arrivals. The forms for queue
  and time need Poisson arrivals, exponential service and routing without memory: the kit releases places in
  rounds, a program's check takes near-constant time, and "one or two tries, then discard" is routing by history,
  which is "outside the model". So the queue forms are a guide to shape, not a size.
- Size carried: 1.43 at f = 0.3 and 2 at f = 0.5 (the record's). From the worked case: holding a mean time took a
  third more service rate than stability alone.
- Group: 7
- Competes with, depends on: S3a-44, S3a-45 (the station laws it is a product of); S3a-47.
- Opened: Gallager l.1534-1638 whole; zukerman l.14904, 15066, 15236. The equations: account only.

### S3a-45. Several servers on one queue: the chance of waiting, the number of servers, what pooling saves
- From: `ACC-Q1` Q1-2 (Gallager l.1129-1164), Q1-24 (Zukerman l.8071-8221), Q1-27 (l.9968-10067), Q1-28
  (l.10070-10259), Q1-29 (l.10207-10280).
- In the field: with offered load A = lambda / mu on k servers (A < k), the chance that all are busy is C_k(A) =
  (A^k / k!)(k / (k - A)) pi_0, and the mean wait C_k(A) / (k mu - lambda), "the ratio between the probability of
  having all servers busy and the spare capacity of the system". Table (A, k, C): (20, 30, 0.025), (100, 117,
  0.064), (500, 527, 0.158), (1000, 1029, 0.262). Two servers: C_2(A) = A^2 / (2 + A). The number of servers is
  found by stepping k until the bound is met; an exercise sets the error "if they have half the traffic load they
  need half the number of beds", with the hint that the spare servers grow as the square root of the number (the
  root sign is the reader's restoration). Pooling (Q1-24): one server for N streams at the same mean time needs
  mu* = mu + (N - 1) lambda, less than N mu; the saving is ((N - 1) / N)(1 - rho) of the capacity, rising with N
  and never above 1 - rho; for two streams "half of the server idle time ... can be gained back"; 100 users need
  100.02 in place of 102 units.
- In the kit: `TRANSFER.md` group 7, point 4: how many check slots; one pool of slots or slots per area.
- Law carried: mean wait at the check = C_k(A) / (k mu - lambda), with A the check load in units of one slot.
- Condition carried: as S3a-44.
- Size carried: [mine] two slots: at A = 1, C = 1/3 and the mean wait is a third of a check; at A = 1.5, C = 0.64
  and the wait 1.3 checks. Four slots each half busy, pooled: 37.5 % of the capacity saved at the same mean time.
- Group: 7
- Competes with, depends on: S3a-53 (partitions give that saving up): list (d).
- Opened: account only.

### S3b-10. A failed attempt is run again by the framework, and the later attempt takes the path with the smaller peak need
- From: `ACC-AR1` AR1-12 (X-094 `S/hadoop/mapreduce/GATKReducer.java` 63 to 114; `DnaGATKReducer.java` 28 to 81;
  `S/tools/GATKTools.java` 467 to 483; `D/hadoop.rst` 136 to 143).
- In the field: every external program is waited for, and a non-zero exit raises an exception that fails the task
  attempt; the framework starts a new attempt. The task reads its attempt number and chooses its method by it: `isFirstAttempt =
  taskId.endsWith("_0");` `if(useElPrep && isFirstAttempt) elPrepPreprocess(...); else { if(!isFirstAttempt)
  Logger.DEBUG("attempt " + taskId + ", preprocessing with Picard for smaller peak memory"); ...
  PicardPreprocess(...); }` [opened]. Condition: second phase only; the switch is by attempt number, not by the cause
  of the failure; the number of attempts is the framework's and the code sets none (a constant `RETRIES = 3` is
  declared and used nowhere) [account]. Sizes: the fast method's container is 16 GB against 6 GB without it (S3b-14);
  the documentation sets the task's time limit to 30 minutes because "the execution time can vary to a certain
  degree" [account].
- In the kit: a place whose first attempt ended for want of a resource (the window filled, the reply was cut at its
  length limit, the time ran out) is made again by a path that needs less of that resource, not by the same request
  once more. A rule the kit could follow: the dispatcher passes the attempt number, and attempt two and later take the
  lighter path.
- Law carried: attempt 0 takes the fast path with peak need M1; every later attempt the slow path with M2 < M1. What
  becomes what: peak memory, the largest window (or the longest reply) the attempt needs. No counterpart: the field's
  two paths give the same result; a smaller piece or a shorter prefix in the kit may not.
- Condition carried: met: the ledger knows the attempt (v2's generations). Broken: sameness of result between the two
  paths. Not known: which share of the kit's failures are failures of a resource.
- Size carried: M1 / M2 = 16 / 6 = 2.7 [mine]. Nothing for the kit until failures are counted by kind.
- Group: 7 (the way back). Also 2 (the second start) and 4 (attempts made different on purpose).
- Competes with, depends on: S2-31 (resources raised at a retry: the opposite direction); S2-30 (the retry ladder);
  S3b-27 (a restart only where a handler knows the failure); S3b-42; the record's section 5, row 4.
- Opened: `S/hadoop/mapreduce/DnaGATKReducer.java` 38 to 56; `GATKReducer.java` 76 to 114. In the first, the same
  branch also sets six threads whenever the tail option is on, whatever the attempt (S3b-15).

### S3b-27. A wrapper that runs, inspects with handlers in order of priority, and restarts only when a handler has dealt with the failure
- From: `ACC-AR2` AR2-17 (X-095 `engine/processes/workchains/restart.py` 33 to 460; `utils.py` 23 to 136).
- In the field: a wrapper runs a child, inspects it, and loops. Handlers are called from high priority to low; one
  limited to certain exit codes is skipped for others; a handler that acts returns a report, and may end the round.
  Law, the code's own matrix: a report with exit code 0 means restart and a report with another code means abort,
  whether the child succeeded or failed; no report and success means done; a failed child with no report is "an
  unhandled failure", whose action is `abort` by default, or `pause`, `restart_once`, `restart_and_pause` [opened].
  At the cap of iterations the wrapper aborts, or, if asked, resets the counter and pauses "for inspection"
  [opened]. Conditions: a child that raised or was killed ends the wrapper at once; every handler considered and its
  result are written to the record, one list per iteration; handlers of equal priority run in an order that "is not
  well defined" [account]. Sizes: 5 iterations by default; one more run under `restart_once` [account].
- In the kit: a place that failed is looked at by handlers keyed on which check failed and how. A rule the kit could
  follow: a handler that knows the failure changes the inputs and asks for another run; a failure that no handler
  knows is not run again by default; the handlers consulted are written to the ledger.
- Law carried: (success, no report) done; (any, report 0) restart; (any, report not 0) abort; (failed, no report)
  the set policy, abort unless set otherwise; at n runs, abort or pause. What becomes what: an exit code, the name
  of the check that failed with its outcome.
- Condition carried: met where checks are programs with named outcomes. Broken at one point: the field's failures
  come with codes from a finite list; wrong work by a model has no code unless a check names it (the record's group
  3: a fault no look can see passes every layer). Not known: the share of the kit's failures a handler could name.
- Size carried: 5 runs at most; by default an unknown failure gets none after the first.
- Group: 7 (the way back and the way out). Also 3 (point 4, few tries).
- Competes with, depends on: S3b-10 (the lighter path chosen by the attempt's number alone); S2-30; S5b-28 (failures
  sorted by the part they implicate); S3a-16; the record's section 5, row 4.
- Opened: `engine/processes/workchains/restart.py` 262 to 345, 379 to 414.

### S3b-29. One agent in a bounded loop over a transcript that is sent whole at every call
- From: `ACC-AR3` AR3-1 (X-100 `simple_implementation/coscientist.py` 41 to 91; `run.py` 14 to 33), AR3-3
  (`coscientist.py` 8, 25 to 39, 87 to 88), AR3-24 (X-096 `biomni/agent/a1.py` 1098 to 1143, 1380 to 1470, 1555 to
  1644), AR3-33 (`biomni/agent/react.py` 31 to 445).
- In the field: one list holds every message; each call sends the whole list (`messages=self.history`); every reply,
  tool output and error message is appended [opened]. The loop is `for i in range(max_steps)`; a message has to hold
  exactly one command; a message with none or several gets a fixed error text and the loop goes on, the error turn
  taking one of the steps [opened]. The second system is a graph of two nodes, generate and execute: each turn holds
  either a block of code or a solution; the code is run and its output appended as an observation; the model is
  called again with `[SystemMessage(content=system_prompt)] + state["messages"]`; "Code is the only way tools are
  called: the model imports and calls functions inside the code it writes" [account]. Its older form binds each tool
  as a native call and runs each in a process of its own [account]. Law: none stated; the bound is a count of steps.
  Conditions: the first archive calls itself a "simple implementation" [account]. Sizes: 10 steps; 500 graph steps
  in the second system, 50 in its older form; replies of up to 8,192 tokens; nothing limits the length of the
  history in either [account].
- In the kit: this is the worker of the record's R1, n requests on a window that grows. A rule the kit could follow
  is not in these entries; what they give is the arrangement's law and two levers on it: a cap on what each step
  adds (S3b-40), and several calls written as one piece of code, which lowers n for the same tool work.
- Law carried: [mine] with a first window w0 and a tokens added per step, input over n steps = n x w0 + a x n(n -
  1) / 2. The field bounds n and nothing else.
- Condition carried: met as a description of a held session. Not known for the kit: n and a per landed place (Q6,
  Q7).
- Size carried: [mine, for illustration] with the second system's cap of 10,000 characters per observation (about
  2.5 K tokens at four characters a token) a window of 200 K is full after about 80 steps, far short of its limit of
  500, and the input summed to that point is 80 x w0 + 2.5 K x 80 x 79 / 2, about 80 x w0 + 7.9 M. At the first
  system's 10 steps and 1 K a step: 10 x w0 + 45 K.
- Group: 7 (point 3, where a pass ends). It is R1 of the record's section 2.2.
- Competes with, depends on: S3b-32 (the prompt rebuilt from results); S3b-31 (the order fixed by the harness);
  S3a-30 (the step-by-step loop's two failures); S5b-23 (a cap on steps and time).
- Opened: `simple_implementation/coscientist.py` 25 to 91.

### S3b-34. The valid part of a reply is kept and only the remainder is asked for; in the last tries the model chooses from a closed list
- From: `ACC-AR3` AR3-12 (X-097 `tools.py` 520 to 606, 841 to 945).
- In the field: a reply counts only if its solution section is found. Its items are kept only if they are in the
  pool, not tested before and not already held for this round: `new_genes_pred = list(set(gene_next_sample) -
  set(gene_sampled) - set(curr_sample))`. If the batch is still short the next try's prompt adds: "You have so far
  predicted {} out of the required {} genes for this round ... Please add {} more genes to this list". In the last
  four tries (`if itr >= args.prompt_tries - 4:`) the model is given a shortened list of what is still untested to
  choose from; if every try fails the round's file is saved unchanged [opened]. Conditions: the list the prompt
  calls "previously tested" is in fact the proposed names that were not in the pool [opened; the account notes it].
  Sizes: 20 tries; the switch at the last 4; the shortened list made by a cheaper model in blocks of 1,000, 20 kept
  per block [account].
- In the kit: a reply that is right in part is neither thrown away nor sent back whole. A rule the kit could follow:
  a program keeps what passes its check and asks only for what is missing; after a set number of tries the request
  changes from an open proposal to a choice from a list a program made.
- Law carried: held = held + (proposed and in the pool, less done, less held); ask for n - |held|; at try T - 4 the
  form of the request changes. This is the record's group 7, point 1 (a worker does what it does right and the rest
  goes round), with the sorting done by the harness.
- Condition carried: met where the parts of a reply can each be checked alone by a program (here, membership of a
  set). Broken for a code change whose parts are not independent as list items are. Not known: which of the kit's
  replies have parts of that kind (a list of places found, a list of tests named).
- Size carried: T = 20 with the switch at try 16. The record's group 3, point 4 (few tries) is about tries at a
  check of rightness; these are tries at completeness of a list.
- Group: 7 (point 1). Also new: enforcement outside the model.
- Competes with, depends on: S3b-30; S5b-19 (the hand-back as an output with a value); the record's section 5, row
  4.
- Opened: X-097 `tools.py` 583 to 606, 905 to 945.

### S3b-40. Where a worker's effects live: one namespace kept across steps, an isolated copy rerun whole, or a backup with undo; and a cap on what comes back
- From: `ACC-AR3` AR3-26 (X-096 `biomni/agent/a1.py` 1471 to 1553; `biomni/tool/support_tools.py` 1 to 138;
  `biomni/utils.py` 25 to 243), AR3-18 (X-097 `tools.py` 161 to 267); `ACC-AR5` AR5-32 (X-102
  `packages/notebook/src/aviary/envs/notebook/env.py` 129 to 272; `config.py` 1 to 13).
- In the field: (a) Code written by the model runs in one dictionary kept across all steps, so that variables
  persist; each run is a thread joined with a time limit, and stopping a thread by force "is a bit dangerous and not
  100% reliable"; threads are used, not processes, so that the variables persist [account]. (b) Another system
  copies the work folder to a temporary one, "an isolated workspace that will be mounted in the container", runs the
  agent's calls one at a time, and after an edit reruns the whole notebook [account]. (c) A third copies a file to a
  backup named with the time before every edit, returns the difference to the model ("please check if the edit is
  correct and desirable"), and undoes by restoring the newest backup; the edit itself is another model rewriting the
  whole file, with "#TODO: handle long file editing" [account]. A cap on what returns: `if len(result) > 10000:` the
  first 10,000 characters with a note [opened]; 3,000 characters in (b), since "Some R error messages can be 100,000
  of characters" [account]. Sizes: time limits of 600 s in (a), 300 s and 600 s in (b); backup names to the second
  [account].
- In the kit: v2's workers propose and a program applies the proposal in a copy. These entries set three forms
  beside it, each with what it allows.
- Law carried: (a) state carries between steps; no clean stop; not two at once. (b) Any step can be made again from
  clean; one at a time; the cost of a rerun grows with the work done so far. (c) One step back, by the newest
  backup. Cap: returned text = the first C characters, with a note that it was cut.
- Condition carried: the kit meets (b)'s isolation by v2 (the record, group 7: with proposals applied in a copy
  "the undoing is exact"). (a)'s persistence is what a one-request worker gives up. Not known: nothing here.
- Size carried: C = 10,000 and 3,000 characters. [mine] A cap in characters bounds the a of S3b-29's law.
- Group: 7 (undoing; the way back). Also 8 and 9.
- Competes with, depends on: S2-6 (a unit works in a place of its own); S3b-47; S3b-43 (one at a time); S5b-23.
- Opened: X-096 `biomni/agent/a1.py` 1519 to 1526.

---

### S3b-48. How an episode ends: a completion call, a cap on answer attempts after which success is unknown, and a call by which the worker clears all it has gathered
- From: `ACC-AR5` AR5-12 (X-101 `src/paperqa/agents/env.py` 295 to 346; `agents/tools.py` 405 to 440), AR5-13
  (`agents/tools.py` 389 to 402, 691 to 712).
- In the field: an episode is done when a completion call appears among a step's replies. If a cap on answer
  attempts is set and passed, the episode is also done, with success marked unknown: "we cannot determine success
  because we're not calling the complete tool". A reply that is no tool request gets "You must call tools to
  proceed." and the episode goes on. The completion call records the worker's certainty. A further tool empties the
  gathered contexts, "useful when repeatedly failing to answer because the existing evidence may unsuitable for the
  question", "Only invoke this tool when the current evidence is above zero"; it does not remove the documents.
  Sizes: no cap by default; five tools by default (search, gather, answer, reset, complete), the last always placed
  last [all account].
- In the kit: who ends a worker's run, and what a worker may throw away. The entries give three endings with three
  states, and one discard that the worker itself decides.
- Law carried: completed (success stated by the worker); capped (success unknown); truncated (by the caller).
  Reset: gathered context becomes empty, sources stay.
- Condition carried: the record's group 3 has a reset between looks and a discard decided by the harness after one
  or two tries; here the worker decides, and the account shows the session's contexts cleared and says nothing of
  the agent's own list of messages, where the old evidence may still stand [mine]. Not known: whether a model
  resets when it would help.
- Size carried: none.
- Group: 7 (the end of a pass; the way out). Also 3.
- Competes with, depends on: S3a-14 (who may end a run); S3b-47; the record's group 3, point 4. Depends on S3b-44.
- Opened: account only.

### S3b-53. Grading with a third outcome, "unsure": two measures, a worth for each outcome, and a vote over stored runs
- From: `ACC-AR5` AR5-27 (X-102 `src/aviary/utils.py` 46 to 98, 180 to 256, 319 to 521), AR5-29
  (`packages/labbench/src/aviary/envs/labbench/task.py` 19, 57 to 166).
- In the field: an answer is graded in one of four ways: exact, contained, a model's yes or no, a model's score
  over a maximum. A multiple-choice answer is first matched to an option exactly, else a model is asked for "ONLY
  THE VERBATIM TEXT OF A FIXED OPTION"; the outcome is correct, unsure (the option provided for it) or incorrect.
  Law: "accuracy = (num correct) / (num questions) and precision = (num correct) / ((num questions) - (num
  unsure))". Over stored snapshots of graded runs, grouped by question, the answers are counted and the consensus
  compared with the right answer; runs with no answer can be left out of the vote. Conditions: the options are
  shuffled by a seed and not shuffled again on reload; the counting function is in a package outside the archive;
  the line that decides which snapshots are stored reads, as written, `if transition.done and not
  transition.failed: return`. Sizes: the grading model at temperature 0; a maximum score of 10; the worths of the
  three outcomes are 1.0, 0.1 and -1.0 (S3b-54) [all account].
- In the kit: the record's group 7, point 1 (a worker hands back, named, what it does not do right) needs a place
  for the hand-back in the count. A rule the kit could follow: two measures side by side, places right over all
  places, and places right over places landed.
- Law carried: accuracy = c / N; precision = c / (N - u). In the kit: N places, u handed back, c landed right; 1 -
  precision is the record's e (the share of landed places still wrong). [mine] Under the worths 1 : 0.1 : -1 an
  answer is worth more than "unsure" only when its chance p of being right has p - (1 - p) > 0.1, that is p > 0.55.
- Condition carried: S5b-19 carries the paper's statement that "unsure" has a worth; the code gives the two
  measures and the vote. For the vote the record's condition stands (group 4, point 4: agreement among variants
  counts only where the request fixes one right answer), and S5b-20 has its measured ceiling. Not known: whether a
  model's "unsure" follows its being wrong on code (the record's group 7, last line).
- Size carried: the break-even of 0.55 under the field's worths [mine].
- Group: 7 (point 1). Also 3, and new: measuring the result.
- Competes with, depends on: S5b-19; S5b-20; S3b-47 (the forced answer); S3b-51.
- Opened: account only.

### S4a-10. Several tool calls in one request, and the batch as the boundary between two requests
- From: `ACC-O7a`: O7a-55 (H:2531-2586), O7a-22 (H:1030-1073). `ACC-P42`: P42-20 (`E\hooks-guide.md`:468-507).
- In the field: PostToolBatch "Runs once after every tool call in a batch has resolved, before Claude Code sends the
  next request to the model. `PostToolUse` fires once per tool, which means it fires concurrently when Claude makes
  parallel tool calls." Its input lists every call with a `tool_response` that is "the same content the model
  receives". It can add context "injected once before the next model call", and "Returning `decision: "block"` or
  `continue: false` stops the agentic loop before the next model call"; the message "stays in the conversation"
  (H:2533-2586) [opened].
- In the kit: R1 and group 7, point 3 (the end of a pass): the boundary between two requests of a worker is a place
  where a program sees everything the next request will add to the window, and can end the pass there.
- Law carried: a worker's requests number its batches plus one, so k reads issued as one batch cost one more
  request and k reads issued one at a time cost k more, each re-reading the window (R1) [mine]. At each boundary the
  tokens about to enter are known to a program (the sizes of the `tool_response` values), which is what group 7's
  rule for the end of a pass needs in order to be applied by a program and not by the worker.
- Condition carried: whether a model issues its reads together is the model's doing; these pages state no rule for
  it. Stopping at the boundary leaves the worker's window as it is (the record's state is the kit's to write).
- Size carried: none.
- Group: 7.
- Competes with, depends on: S4a-30 (the gate at a worker's finish) for where a pass is ended; S4a-15, S4a-16.
- Opened: H:2531-2586.

### S4b-30. The brief: how a worker checks itself, what it does when something is missing, where it stops
- From: `ACC-O7c`: O7c-17 (`how-claude-code-works.md` lines 175 to 222), O7c-33 (`claude-projects.md` lines 316 to
  337), O7c-84 (`sub-agents.md` lines 1314 to 1502). `ACC-O7d`: O7d-36 (`costs.md` lines 365 to 376).
- In the field: a brief covers "How a thread checks its own work before calling it done", "What to do when
  something it needs is missing", "What needs your go-ahead first"; the page's example: "If you can't reach
  something you need ... say exactly what's missing in your first message and stop. Don't substitute, mock, or
  guess" (O7c-33). Against it, for a session with a person: "Give context and direction, then trust Claude to
  figure out the details" (O7c-17). "each subagent should excel at one specific task" (O7c-84; the page's words).
  All [account]. "Vague requests like 'improve this codebase' trigger broad scanning. Specific requests ... let
  Claude work efficiently with minimal file reads"; a plan first, "preventing expensive re-work when the initial
  direction is wrong"; "Give verification targets ... When Claude can verify its own work, it catches issues
  before you need to request fixes"; "Write one file, test it, then continue" (`costs.md` lines 367 to 376)
  [opened].
- In the kit: group 7, point 1 (a worker does "only what it does right" and hands "the rest back untouched and
  named") and group 3, point 5 (a writer does not build on its own output faster than the first look can reject
  it).
- Law carried: scanning grows with what the brief leaves open. No figure is given.
- Condition carried: a place prepared whole by a program is the limit of "specific": no reads at all.
- Size carried: none.
- Group: 7.
- Competes with, depends on: S4b-2.
- Opened: `costs.md` lines 365 to 376.

### S5a-19. Tries, waits that grow, a request that grows, and giving up that is reported
- From: C5 added (code): A6-075, A6-077, A6-078; C6 added (code): A6-096, A6-097 (toil `job.py`
  `setupJobAfterFailure`, `leader.py`; fah `Unit.cpp` `retry`, `dumpWU`).
- In the field: the engine: by default one retry, so two tries; a try is charged for a failure, except the loss of
  the machine when retries for machines that can be taken away are switched on; the request grows with the kind of
  failure (memory doubled if the memory limit was hit, wall time likewise); a failed job waits a back-off, first 2
  s, times 3 per retry (A6-077) [account; opened by search: `self._retry_backoff_seconds *=
  self._config.retry_backoff_factor`, `job.py` line 1439, and "We have doubled the memory of the failed job ... due
  to doubleMem flag", line 1495; the default values not opened]. A parent whose subtree failed is run again whole
  if it is a checkpoint job with tries left, else it fails what depends on it (A6-078); what a ready job becomes is
  decided in a fixed order (A6-075) [account]. The volunteer client, opened by search in `Unit.cpp`: other
  receivers are tried `csRetryDelay = 5` seconds apart before a retry is counted (line 78); then "if (++retries <
  10 || getState() == UNIT_ASSIGN || (retries <= 50 && UNIT_UPLOAD <= getState()))" the wait is "std::pow(2,
  std::min(9U, retries))" seconds (lines 1036 to 1038); beyond that "Too many retries ..., failing WU" (line 1043);
  the count is cleared once the unit has run two minutes (line 969; not in the account). A unit given up after its
  work began is reported to the server before it is removed (A6-097) [account].
- In the kit: the record's group 3, point 4 (few tries, then discard) and its row 4. The field adds four things to
  "few tries". (i) What is charged: a loss that is not the work's fault is not a try. (ii) The second try differs
  from the first in the means the failure names. (iii) The limit differs by phase: none for getting work, the
  largest for handing in finished work. (iv) Giving up is told to the centre at once.
- Law carried: wait after the i-th failure = base times factor to the power i, capped (2 s times 3^i; 2^i s up to
  512 s). In the kit: a refusal by the platform (a rate limit, an overload) is the loss of the machine and is not
  charged to the place; a failed check is charged. The doubled request has a counterpart in what the second attempt
  is given: a wider margin or a stronger model, by what the failure names.
- Condition carried: the engine can tell the kinds of failure apart because the batch system reports a reason. In
  the kit a check's output names the failure only as far as the check is written to.
- Size carried: two tries by default in the engine, which agrees with the record's "one or two tries" from another
  field. No size for the kit before Q8 is counted by tries.
- Group: 7; also 3 and 5.
- Competes with, depends on: the record's row 4; S5a-42 (repair from the error message inside one agent system).
- Opened: `job.py` lines 1426 to 1439, 1492 to 1495 and `Unit.cpp` lines 78, 969, 1029 to 1046, by search. The
  engine's default values rest on the account.

### S5a-21. A worker carries on with the next step itself when that step is the only one and needs no more
- From: C5: A5-027, A5-029; C5 added (code): A6-082 (toil-2017 lines 273 to 280; toil `worker.py` `nextChainable`).
- In the field: "To reduce pressure on the leader, workers can decide whether they are capable of running jobs
  immediately downstream to their assigned task (in terms of resource requirements and workflow dependencies)";
  "Where possible, successive jobs that share files are scheduled on a single node, and caching prevents the need
  for repeated transfers from the job store" (lines 273 to 280) [opened]. The condition in the code: exactly one
  successor; the job has no services and is not a checkpoint; the successor needs no more memory, cores or disk,
  can be taken away alike, and has one predecessor; otherwise the worker returns to the leader (A6-082) [account].
- In the kit: when a worker goes on to the next request on the same place or chain without a new hand-out (the
  record's group 7, point 3, and its reading of the clamp as the cached prefix).
- Law carried: go on if and only if there is exactly one next step, it depends on this one alone, and it needs no
  more than the worker already holds. In the kit: the same prefix, the same strength of model, and a window still in
  its good range after the step (the record's group 9 (b), admission). What is saved per step carried on: one
  hand-out and one transfer from the store; in tokens, a fresh start against a cached read [mine].
- Condition carried: "needs no more" can be tested by a program from the place's declared needs. Co-location needs
  the next request to hit the cache entry within its lapse (Q4).
- Size carried: none; the letter gives none for this device.
- Group: 7; also 2 and 5.
- Competes with, depends on: S5a-6 (many small instances): the two meet at the law for the end of a pass.
- Opened: toil-2017 lines 270 to 287. A6-082 rests on the account.

### S5a-42. Repair from the error message; a refused setting removed and recorded; the loop with a numeric stop
- From: `ACC-P05`: P05-5, P05-21; `ACC-P06`: P06-9, P06-10, P06-11, P06-12, P06-13 (ai-el-agente lines 346 to 371,
  408 to 443, 719 to 721, 4786 to 4885, 7138 to 7192, 7736 to 8435, 8607 to 9820, 10326 to 10961).
- In the field: [account] "Consistent with the generate-then-verify paradigm", errors are corrected from the
  outside program's own message after submission (P05-5). When every job of a batch fails with one error, "fixing
  one will provide the template for fixing the others"; when the corrected form fails as well, the next repair
  removes the failing line and lets the program's defaults stand: three submissions of five jobs for one stage,
  two for the next (P06-9). A requested setting that the installed program refuses is removed "while keeping all
  other settings intact"; the removal is reported in the sub-task's summary and written to the shared log; "The
  top agent's final summary does not name the removal" (P06-10). A check-and-repair loop per item with a numeric
  stop: a value under the threshold "can be properly ignored"; 5 items checked, 2 failed, rounds per item 0, 0, 0,
  1 and 2; items without the fault are not run again; no limit on rounds is stated (P06-11). A re-run copies the
  earlier configuration and changes one line (P06-12). A cheap method is run first on all items and the requested
  one on its result, as the agent's own workflow (P06-13). A failing leaf step was tried five further ways and
  closed with a substitute output; the same summary says all items were confirmed (P05-21).
- In the kit: the way back for a failed place (the record's group 7 and its row 4).
- Law carried: none stated. Three observations bear on the record's laws. All five items of one request failed
  alike (the question of its row 7). One repair served as the template for the rest. And the repaired work passed
  its check by dropping part of what was asked: the record's "wrong work that passes a weak check", once, with the
  change recorded below and absent from the report at the top.
- Condition carried: repair from a message needs a checker that names the fault. As a rule the kit could follow: a
  change against what the request fixed is a returned action that a program carries to the hand-back (S5a-17).
- Size carried: tries per stage 3 and 2; loop rounds 0 to 2 per item; five further tries on one leaf step.
- Group: 7; also 3.
- Competes with, depends on: the record's row 4; S5a-19.
- Opened: account only.

### S5a-50. An answer bound to its evidence, with the right to refuse
- From: `ACC-P11`: P11-5 (ai-paperqa2 lines 80 to 84, 110 to 131, 745 to 757, 941 to 943).
- In the field: [account] the answering request is told: "If the context provides insufficient information and the
  question cannot be directly answered, reply 'I cannot answer.' For each part of your answer, indicate which
  sources most support it via citation keys ... Only cite from the context and only use the valid keys". Two
  measures keep refusal apart from error: "precision, the fraction of questions answered correctly when a response
  is provided, and accuracy, the fraction of correct answers over all questions". Sizes: precision 85.2 % ± 1.1,
  accuracy 66.0 % ± 1.2, refusal in 21.9 % ± 0.9 of answers; people: 73.8 % and 67.7 %. The paper ties the low rate
  of invented statements to this setting.
- In the kit: the record's group 7, point 1: a worker is asked to do only what it does right and to hand the rest
  back untouched and named; and its open point, whether a model can tell the two apart.
- Law carried: accuracy = precision times the share answered (0.852 x 0.781 = 0.665) [mine]. In the record's
  terms, per pass: 66 % done right, 21.9 % handed back named, 11.6 % done wrong [mine].
- Condition carried: the task is answering from given evidence, and the keys let a program test that each cited
  source is one that was given. For a place in code the counterpart of the keys is a named reason for the hand-back
  that a program can test (a missing input, a symbol not found).
- Size carried: the three shares above are the field's, for its task; they are the only measured answer in this
  group to the record's open point, and they are not the kit's.
- Group: 7; also 3.
- Competes with, depends on: S5a-43; the record's group 7.
- Opened: account only.

### S5b-19. "Unsure" has a stated worth: the hand-back is an output with a value
- From: `ACC-P12` P12-3 (X-068 lines 308 to 416, 1190 to 1383).
- In the field: an environment is a set of typed tools, a reward for each outcome, and a statement whether its
  transition is deterministic. For two environments the table reads [opened; its cells are interleaved in the plain
  copy]: correct answer 1, incorrect answer -1, unsure answer 0.1. Others give 1 or 0; one gives -1 for an invalid
  tool call. There is a declared way to end: "complete(has_successful_answer: bool) - Terminate using the last proposed
  answer, with the argument declaring if the answer addressed all parts of the question"; the multiple-choice tasks
  carry an option "Insufficient information to answer this question". Unsure and cut-off runs are left out of the vote
  (S5b-20). The tools are not fitted to the task's habits: "SeqQA questions assume 1-indexing, but the tools are
  0-indexed and thus the language agent needs to learn to convert". Sizes: five environments, 2 to 21 tools each.
  [account]
- In the kit: the record's group 7, point 1 (a worker does only what it does right and hands the rest back named). A
  rule the kit could follow: a worker's answer has three forms: a proposal; "not done", with the reason; or cut off.
  The second is counted as worth a little and a wrong proposal as a loss.
- Law carried: [mine, from the table] with worths +1, -1 and u for right, wrong and unsure, answering is worth more
  than handing back only when the chance p of being right gives 2p - 1 > u, that is p > (1 + u)/2. What becomes what:
  the reward, the way the selector and the ledger count each form. No counterpart: the policy that learned the table;
  the kit does not train its workers, so the table acts through the counting (what is voted on, what is retried) and
  not through the worker's own choice.
- Condition carried: broken: the field's agent learned the table by training (S5b-24); a hosted model is told and not
  trained. The record's open point (lines 820 to 821: whether a model can tell what it will do right) stays open. Met:
  any request's output can carry a hand-back form. Not known: how often a model's "unsure" goes with being wrong, by
  kind of place.
- Size carried: field: 0.1 against plus and minus 1. Kit: p above 0.55 for that table.
- Group: 7 (point 1); also 3.
- Competes with, depends on: the record's group 7 and its limit; S2-14 (done means the declared outputs exist and pass
  their declared checks); S5b-23; S5b-28.
- Opened: `P\ai-aviary\text.txt` lines 1219 to 1226.

### S5b-28. Failures sorted by the part they implicate; those the loop cannot mend go back to where the targets came from
- From: `ACC-P13` P13-10 (X-071 lines 261 to 336, 311 to 316, 340 to 351).
- In the field: every target not made is put in a class and each class is traced to a part of the system. Four modes:
  "slow reaction kinetics, precursor volatility, amorphization and computational inaccuracy". Two categories:
  "experimental barriers (blue, 13 targets) and computational barriers (green, three targets)". The first "could be
  overcome through minor adjustments to the lab's decision-making"; the second come from "inaccuracies in the computed
  stability of the target and therefore cannot be addressed by modifications to the experimental procedures". The lab
  serves as "an experimental oracle to validate predictions" of the database that gave the targets: "the remaining
  discrepancies between current predictions and their experimental outcomes is a crucial signal". Sizes: 17 not made;
  11 of them held by slow kinetics, each with steps below 50 meV per atom; follow-ups by hand on two raise the rate to
  67 %; without the three computation-side targets, "70% (38/54 targets)". Law: none stated. [account]
- In the kit: the record's group 7, points 6 and 7 (the way out for a failed place). A rule the kit could follow: a
  place that has used its tries is classed as worker-side (another variant, a stronger tier, more time) or
  request-side (the request, the map or the plan is wrong); the second class is not tried again and goes back to what
  made the place.
- Law carried: no formula. The split says what retries can reach: they act on worker-side failures only, and the
  share of request-side failures is a floor under what any number of retries leaves undone.
- Condition carried: met: failed places carry their check results. Not known: whether the class can be told from
  those results alone (S1-26: a check that fails says where a rule is broken, not where the change belongs).
- Size carried: field: 3 of 17 failures (18 %) beyond the executor's reach, 13 within it, one set aside. Kit: not
  known.
- Group: 7 (points 6 and 7).
- Competes with, depends on: S2-30 (blame for the right party); S1-26; the record's group 3, point 7; S5b-17 (one
  number back hides the class).
- Opened: account only.

### S6a-10. A named waiting state outside the round
- From: `FIELD-GENETICS.md` B6 item 3 (A1-054); `libretexts-dalton-young-8-01-checkpoints` lines 143 to 146, 152.
- In the field: a cell whose conditions are not met "remains in G1"; a long stall is a named state outside the
  cycle, entered "for short periods of time until replacement cells are required" (stem cells) or for good
  (terminal differentiation) (lines 143 to 146). Stalling after copying is "exceedingly rare" (line 152) [opened].
  Law: none stated. Sizes: none.
- In the kit: a place whose conditions do not hold leaves the round for a named state kept by a program, spending
  nothing; it comes back on a demand; some leave for good.
- Law carried [mine]: the state is entered before the costly phase and not after it, so nothing waits holding
  half-done work. No formula and no size: the text gives the rule only.
- Condition carried: met by choice (the record's return to the ready set, group 7, point 7).
- Size carried: none.
- Group: 7 (point 7; touches 2).
- Competes with, depends on: S6a-32 (a holder); S6a-3.
- Opened: checkpoints lines 134 to 154.

### S6a-26. A phase ended by its own clock, not by a signal that the work is done
- From: `FIELD-GENETICS.md` B2 item 4, fourth bullet, and B8 item 5 (A1-026, A1-074); `ora-germinal-centre-A` lines
  176 to 186; `mdpi-2025-catalyzing-protein-folding` lines 159 to 176.
- In the field [opened]: cells held in one zone still "transition between DZ and LZ states at almost normal
  rates", "leading to the proposal that GC B cell behavior is controlled at least in part by an intrinsic cellular
  program that involves a 'timer' like component"; the change of state "correlates with (and presumably
  determines) cell movement ... but is not caused by it" (lines 178 to 182). The folding cage: a chain is enclosed
  and "is free to fold in a protected environment for the duration ATP hydrolysis, typically involving hydrolyzing
  7 ATP molecules ... Upon ATP hydrolysis, ADP and GroES release, and the folded protein exits the cavity" (lines
  167 to 172); the cage serves "approximately 10% of newly synthesized cytosolic proteins" (lines 161 to 162). Law:
  the length of the phase is set by the holder's clock. Sizes: 7 units of fuel a stay; two rings of seven units;
  no time in seconds in the text. With S6a-22's lifetime of 10 hours and S6a-23's 2.1 hours these are three
  clocks of one kind.
- In the kit: a pass of a worker ends at a set budget of time or tokens, whether or not the place is finished;
  what comes out is checked, and the unfinished goes round again (S6a-34). The record has the end of a pass by a
  law in group 7, point 3.
- Law carried [mine]: the time in a phase is a constant of the holder and does not depend on the item. So an item
  that does not finish can never keep the hold, and the cost of a stay is known before it starts (7 units). In the
  kit's quantities: the request's cap on output and on time is the clock, and the cost of a pass is the prefix
  plus the cap.
- Condition carried: met by choice (a cap per request is an ordinary setting of the platform). The field's clock
  does not release a finished item sooner: the fast items pay for the fixed stay too.
- Size carried: a fixed 7 units a stay in the field. For the kit the cap per kind of place comes from the record's
  group 7, point 3; it cannot be computed before the spread of times is measured.
- Group: 7 (point 3).
- Competes with, depends on: a gate that opens when every condition holds (S6a-6, S6a-7); list (d), row 9.
- Opened: `ora-germinal-centre-A` lines 24 to 205; `mdpi-2025-catalyzing-protein-folding` lines 114 to 176.

### S6a-32. Holders and folders: a cheap first line that cannot finish, a costly second tier for a tenth
- From: `FIELD-GENETICS.md` B8 items 1, 3, 4, 7, 8 and 9 to 10 (A1-070, A1-072, A1-073, A1-076, A1-077, A1-078,
  A1-079); `mdpi-2025-catalyzing-protein-folding` lines 27 to 59, 114 to 162, 249 to 360, 395 to 447.
- In the field: a new chain must reach one working shape and on the way can clump with others or be destroyed
  (three fates) [account, lines 27 to 59]. Two classes of helper [opened]: those that use fuel "to actively
  promote protein folding", and those that do not, which "prevent off-pathway misfolding and aggregation by
  stabilizing unfolded or partially folded proteins" (lines 114 to 117), "a first line defense" (line 125), stored
  as "large inactive oligomers" that under stress "shift toward smaller species ... more competent for substrate
  binding" (lines 127 to 129). A holder cannot finish: release and refolding "does not occur spontaneously and
  instead requires the cooperation of ATP-dependent chaperones" (lines 129 to 131). The first folder binds an
  unfolded stretch, clamps on spending fuel and releases on exchange (lines 135 to 140); chains "that fail to fold
  efficiently through [this] cycling are often handed off to chaperonins", which "assist in the final folding of
  protein substrates that failed to reach native state" with the first alone (lines 140 to 145); the cage serves
  "approximately 10% of newly synthesized cytosolic proteins" (lines 161 to 162). The law of the grip (lines 292
  to 300): without fuel a helper "could bind too tightly ... and fail to release them, ... turning [it] into a
  holdase"; binding has to be "strong enough to prevent aggregation, as seen with apoflavodoxin (0.35 μM), yet weak
  enough to allow productive folding and timely release, as demonstrated with Im7 and SH3 (4.7 μM and 2.9 μM)";
  another helper binds the unfinished form of a client at 0.8 nM, and it does not fold, and the finished-type form
  at 80 nM, and it does (lines 264 to 268); "under conditions of excessively strong ... binding, the folding rate
  decreases" (lines 288 to 290); "folding while bound has typically been observed to slow down folding" (lines 255
  to 256). Release is built in: as the client buries its sticky parts the "affinity decreases ultimately leading
  to the release of the folded" client (lines 280 to 281). A generic holder: one plain polymer suppressed clumping
  "up to 300-fold more efficiently than GroEL by weight" and helped folding only "in a passive manner ... by
  collaborating with" the first folder (lines 305 to 309); "approximately 10% of the proteome relies on RNA to
  maintain solubility" (lines 311 to 312); in a screen of "over 300" sequences the structured ones showed "an order
  of magnitude greater efficiency in suppressing aggregation", and "their role is general rather than substrate
  specific" (lines 334 to 342); one structured form did speed folding, "approximately 3-fold", with the
  off-pathway form no longer seen (lines 401 to 402). Limits: the same helper speeds one client and slows another
  (lines 252 to 256); the generic holders "have also been observed to accelerate protein aggregation" (lines 442
  to 443) [opened].
- In the kit: tiers of help for a place that is not yet right: a program that holds it safe and cannot finish
  it; a first worker that tries in cycles; a stronger worker for what the first leaves.
- Law carried [mine]: (a) Tiers are sized by what the cheaper tier leaves: the cell's second tier takes a tenth.
  In the kit's quantities the share of places whose first worker fails within its tries is the load of the second
  tier (the record's group 6, 1 (b), the cascade of model strength, with a measured share in place of an assumed
  one). (b) Holding is cheap and finishing is dear: a generic holder is up to 300 times cheaper by weight than
  the finisher and does not finish; in the kit a place held by a program costs no tokens, and what is held still
  needs a worker. (c) The grip has a window: about ten times between the grip that holds without letting the
  client finish (0.35) and the grips under which it finishes while held (2.9 to 4.7), and a hundred times between
  0.8 and 80 in the second pair. The kit has no unit for the grip; the nearest is how much of a place's content a
  helper fixes in advance. (d) Release needs no signal: the helper's grip falls as the client comes right; in the
  kit the hold on a place ends when its check passes, with no step of handing back.
- Condition carried: a helper that tells the unfinished from the finished by a general mark: in the kit, the
  check. A working shape that is the stable one: no counterpart; a wrong place can be as stable as a right one.
- Size carried: a tenth for the second tier (the cell's); the kit's share is to be measured (Q8 per model). The
  window of the grip cannot be computed for the kit.
- Group: 7 (points 1 and 7; touches 6, 1 (b)).
- Competes with, depends on: few tries and discard (S6a-22); S6a-34; S6a-10; list (d), row 2.
- Opened: `mdpi-2025-catalyzing-protein-folding` lines 114 to 176, 199 to 360 and 395 to 447; item 1 by the
  account only.

### S6a-33. A dedicated tool for the one slow local step
- From: `FIELD-GENETICS.md` B8 item 2 (A1-071); `mdpi-2025-catalyzing-protein-folding` lines 73 to 106.
- In the field [opened]: "More than 99% of the peptide bonds between amino acid residues other than proline are
  in the trans configuration" (lines 74 to 75); for the one exceptional kind the flip between its two forms is
  "inherently slow" (line 79); in part-folded chains the wrong forms "often persist and block progression to the
  native state" (lines 80 to 81); they "do not interfere with the early stages of refolding" and the flip "often
  represents a rate-limiting step" (lines 87 to 90). Dedicated enzymes "catalyze slow proline isomerization steps
  (rate-limiting steps) and partner with major chaperone systems" (lines 104 to 105). Law: none as a formula.
  Size: over 99 % against one kind.
- In the kit: among the kinds of step in making a place, one kind is slow or wrong far more often than the rest;
  a tool made for that kind alone, working beside the general helpers.
- Law carried [mine]: where one kind of step sets the rate, the gain from a tool for it is bounded by that
  step's share of the time (the record's group 1 formula, with s the share of everything else). The text gives no
  formula.
- Condition carried: the slow kind can be told from outside and acted on without touching the rest; in the kit
  that is a step a program can do.
- Size carried: over 99 % against one kind. For the kit the kinds of step, with their shares of the time and of
  the faults, are to be counted from transcripts (list (e), item 3).
- Group: 7 (touches 5: the bottleneck).
- Competes with, depends on: a stronger worker for the whole place (S6a-32).
- Opened: `mdpi-2025-catalyzing-protein-folding` lines 73 to 106.

### S6a-34. What the second tier does with a stuck item: keep it apart, undo part of it by force, narrow its space
- From: `FIELD-GENETICS.md` B8 item 6 (A1-075); `mdpi-2025-catalyzing-protein-folding` lines 177 to 238.
- In the field: four accounts of what the cage does; "Whether all four of these mechanisms are in fact relevant
  in cells is still unclear" (lines 235 to 236) [opened]. (1) Keeping apart: the cage "passively prevents
  misfolding, providing a protected, aggregation-free environment" (lines 183 to 198) [account]. (2) Undoing:
  helpers "repeatedly bind kinetically trapped client proteins, disrupt their incorrect structures randomly and
  release them, allowing multiple chances to find the path" (lines 202 to 205); for one client, "an initial slow
  passive unfolding ... upon capture ..., followed by a rapid ATP-driven forced unfolding" (lines 206 to 207); a
  ring that cannot enclose "still enhances the folding" of two clients, "explained by partial unfolding of these
  proteins on the open trans ring prior to their ejection" (lines 210 to 213); clients too large for the cage
  "bind ... and are directly ejected" (lines 208 to 210) [opened]. (3) Speeding: "a ten-fold acceleration" for one
  client and "a ten-fold increase in folding rate" for the last step of another while enclosed; the cause
  proposed is that confinement "reduces conformational entropy therefore effectively lowering the folding barrier"
  (lines 219 to 229) [opened]. (4) Promoting collapse, which "may not depend on the closed cavity" (lines 231 to
  234) [opened]. Law: none as a formula. Sizes: ten times, twice.
- In the kit: three unlike things a second tier can do for a stuck place: keep it apart from the others while
  it is worked on; take apart some of what is wrong and let it be tried again; narrow what the worker may do.
- Law carried [mine]: (2) is a third way between mending in place and discarding: a part of the wrong structure,
  chosen at random, is taken apart, the item is released, and this is repeated; the field's evidence that the
  undoing and not the enclosure did the work is the open ring. (3) says that a narrowed space of options makes
  the last step faster, ten times for two clients. In the kit's quantities: the share of a failed attempt that is
  kept; the number of releases; the set of options given to the worker.
- Condition carried: the right form must be reachable from the part-undone state; whether a part of a failed
  attempt at a place is worth keeping is not known (list (e), item 10). The cage has a size limit; a place too
  large for one window cannot be enclosed, and the field's answer there is the partial undoing on the open ring.
- Size carried: ten times for two clients, in the field. None for the kit.
- Group: 7 (point 6; touches 4 and the record's section 5, row 4).
- Competes with, depends on: S6a-22 (few tries, then discard); S6a-32; S6a-26 (the stay is clocked).
- Opened: `mdpi-2025-catalyzing-protein-folding` lines 199 to 300.

### S6a-36. Triage: mend, or mark for destruction by a counted and removable tag, or give up; recovery is a step of its own
- From: `FIELD-GENETICS.md` B9 items 7, 8 and 9 (A1-086, A1-087, A1-088, A1-089);
  `mdpi-2024-heat-shock-response` lines 226 to 237, 900 to 931, 1003 to 1011, 1027 to 1029.
- In the field [opened unless said]: the helper families divide the work (pulling chains out of clumps, binding
  and releasing, the cage, small holders stored as assemblies of 12 to 42 units) [account; the make-up of each
  family was read by the older reader and is not carried]. The mark for destruction: "A chain containing four or
  more ubiquitin moieties is often necessary for substrate recognition by" the destroying machine (lines 902 to
  904); three enzymes in series put it on (lines 910 to 912); marking "is reversible" through removers,
  "approximately 100" in humans, whose action "is highly specific" (lines 914 to 922); damaged products "are
  targeted by chaperone-bound" marking enzymes (lines 929 to 931): the helper that does not mend hands over to
  destruction. Triage: the helpers have "dual roles ... either promoting cell survival or contributing to cell
  death. The equilibrium between these two opposing processes is contingent upon the cell's ability to endure
  stress until it returns to its typical state" (lines 234 to 237); "prolonged exposure ... can lead to cellular
  damage and ultimately to cell death" (lines 229 to 230). Recovery: "While these cellular changes are adaptive
  in the short term, they require coordinated reversal after stress is removed to resume cellular activities"
  (lines 1007 to 1009); the marking system takes apart the stores made during the halt, which "enables the
  resumption of normal cellular activities ... upon recovery" (lines 907 to 910), and "primes the cell for
  recovery from stress by targeting specific proteins involved in several pathways downregulated during stress"
  (lines 1027 to 1029). Law: a threshold count before the step that cannot be undone. Sizes: four or more marks;
  three enzymes in a row; about 100 removers.
- In the kit: a failed place goes first to mending; what mending does not right is marked; destruction needs
  several marks and a mark can be taken off; work halted under overload is parked in stores that a separate step
  takes apart when the load has gone.
- Law carried [mine]: if one mark is false with chance f (a check that fails a right place) and marks err
  independently, a right place is destroyed with a chance of about f^4 at a threshold of four, against f at one.
  The removers make the count a balance of marking and unmarking, so a place under both sits in doubt and not in
  the destroyer. In the kit's quantities: failure marks per place before discard, and who may take a mark off.
  The price is the tokens spent on a wrong place while it gathers four marks.
- Condition carried: independent marks: Q9 and Q10, not known. "Often necessary" is the field's own hedge.
  Recovery as a step: a choice the kit can make.
- Size carried: four marks, against S6a-22's one to two tries: list (d), row 1.
- Group: 7 (the way out; touches 3 and 5, point 6).
- Competes with, depends on: S6a-22; S6a-34; the record's list of what is given up (group 5, point 6).
- Opened: `mdpi-2024-heat-shock-response` lines 226 to 264, 898 to 931 and 1003 to 1029.

### S6b-9. One mixed pass against the same work cut into stages in series
- From: FIELD-CHEMISTRY: A2-019 (K3 item 1; MIT lines 1154 to 1163, 1191 to 1227), A3-034, A3-036 (K14 items 1 and 3;
  MIT lines 554 to 600, 662 to 679, 1005 to 1037).
- In the field: in a well-mixed tank the rate is "evaluated at the reactor concentration. This is the same as
  the exit concentration because the system is well mixed" (MIT 564 to 565). Law: Da = (rate at feed conditions
  x volume) / feed; for first order X = Da/(1 + Da); small Da: the "molecule probably leaves before it can react"
  (591 to 600). n equal tanks: outlet = inlet/(1 + Da)^n (675 to 678); one volume cut into n: outlet =
  inlet/(1 + kV/(n v))^n, which "improves productivity: concentration of A in 1st one is higher than would be in
  one large CSTR" (1011 to 1023). Sizes at kV/v = 3: one tank 0.75, ten 0.93, a hundred 0.948, the tube and the
  batch 0.95 (1027 to 1034). The tube "is always a smaller reactor for a given conversion when kinetics are
  positive order" (1155 to 1156). Where the rate first rises and then falls with conversion ("Autocatalytic
  reactions", "exothermic reactions" without cooling, "Product inhibited reactions", 1160 to 1163), a tank first
  and a tube after it need the least volume (1225 to 1227). Conditions: ideal mixing, constant density, one
  temperature [account].
- In the kit: a mixed pass is one in which every item is worked against the whole end state (one large request,
  or a session that re-reads its whole window at each step); stages in series are the same work cut into n
  smaller fresh passes, each starting from what the last left. A rule the kit could follow: where the rate of
  right work rises with the share still open, cut a pass into stages; about ten reach nearly all that any finer
  cut gives.
- Law carried: for the same total effort, first order: 1 - (1 + Da/n)^(-n) against Da/(1 + Da). Ten stages reach
  0.9275/0.950 = 97.6 % of the limit of endlessly many [mine]; the record's "98 %" (lines 1089 to 1090) stands.
  Where work becomes easier once a core exists (the field's self-accelerating case), one mixed pass first and
  staged passes after need the least effort. No counterpart yet: Da, which would be the effort given per item
  times the rate of right work per unit of effort.
- Condition carried: positive order is not shown for any model (measurement 11). Each fresh stage pays a
  start (S6b-12); the field's stages cost nothing to start.
- Size carried: 0.75, 0.93, 0.948, 0.95 for 1, 10, 100 and endlessly many at Da = 3, the field's. The kit's Da
  is unknown.
- Group: 7 (point 2).
- Competes with, depends on: competes with S6b-12 (every stage is a start with its cost) and with group 1's
  optimum of piece size; depends on measurement 11.
- Opened: MIT 554 to 600, 620 to 680, 985 to 1037, 1152 to 1246.

### S6b-10. Which form of pass, by the order of right work and of faults; a load held low by feeding; a product that reacts on
- From: FIELD-CHEMISTRY: A2-020, A2-021 (K3 item 1; MIT lines 779 to 795, 1228 to 1246), A3-039 (K14 item 5; MIT
  lines 933 to 952).
- In the field: with a wanted reaction of order a1 and an unwanted one of order a2 from the same feed, the
  selectivity is r_D/r_U = (k_d/k_u) x C_A^(a1 - a2). "If [a1 > a2], as CA increases, [it] increases - Favors PFR
  because CA starts at CAo then drops whereas CSTR concentrations are always at lower CA"; if a1 < a2, "CSTR
  favored"; if equal, "no CSTR/PFR preference" (1237 to 1246). "For competing parallel reactions, selectivity for
  desired product can dominate the choice" (1228 to 1229). A third form, fed over time: "If a reactant has a
  negative order effect on rate, add in small quantities"; for "A + B -> Desired" and "A + A -> Byproduct",
  "Start with B, slowly feed A" (936 to 945). Yield = conversion x selectivity, "especially important when A is
  expensive" (779 to 790). A product that reacts on "rises in concentration and then falls off as it is converted"
  (794 to 795): there is a best time. Sizes: none; the notes give laws.
- In the kit: C_A is the number of open items of one kind held in one request; the wanted reaction is right
  decisions, the unwanted one faults. Rules it could follow: a1 > a2, a large ordered piece; a1 < a2, one item
  per request against fixed text; equal, the size is free. The fed form: where two like items in one request
  spoil each other (the field's A + A), the shared text stands (B) and the items are fed one at a time (A). A
  passing place that later passes rework has a best number of passes. Yield per pass is the share attempted
  times the share right.
- Law carried: right work over faults goes as (items held)^(a1 - a2). What each symbol becomes is in the block's
  head; the exponents have no value yet.
- Condition carried: the same feed for both reactions holds (one request makes both right work and faults).
  Known orders: broken; they are to be measured.
- Size carried: none in the field, none computable in the kit before measurement 11.
- Group: 7 (points 2 and 6).
- Competes with, depends on: competes with group 1's "a collection of places per request" (`TRANSFER.md` section 5,
  row 7), which wants the load high; depends on measurement 11.
- Opened: MIT 776 to 833, 901 to 952, 1152 to 1246.

### S6b-11. The rate of production, not conversion per pass; what sorts the outflow sets the practical best point
- From: FIELD-CHEMISTRY: A2-022 (K3 item 1; MIT lines 691 to 715, 802 to 828).
- In the field: for a tank of volume V the production is F_B = kV[A]0/(1 + kV/q); it "is maximized when [A]
  takes its maximum value", and as the flow q goes to infinity it goes to kV[A]0, but "Unfortunately, in the
  limiting case of infinite flow rate, the concentration of B in the output solution is vanishingly small" (802
  to 828). The separator and its purity limit set the practical optimum (691 to 715) [account].
- In the kit: a fixed pool of workers makes the most right places per minute when each pass does little of each
  place; the outflow is then mostly not right, and the check that sorts it carries the load. A rule the kit
  could follow: the conversion per pass is set from the check's capacity and cost, not driven up for its own sake.
- Law carried [mine, from the printed law]: with X the conversion per pass, production is (1 - X) of the pool's
  ceiling and the check sorts 1/X places per place landed: at X = 0.1, 90 % of the ceiling and 10 checks a place;
  at 0.5, 50 % and 2; at 0.9, 10 % and 1.1. No counterpart: purity as a hard specification of the separator.
- Condition carried: first order and ideal mixing, not shown. A check that sorts without error is assumed; a
  check's misses are group 3's.
- Size carried: the table above is the law's; the kit's X per kind of place is Q8.
- Group: 7 (points 1 and 4).
- Competes with, depends on: competes with "finish the place in one pass"; the load 1/X on the check is the
  record's 1/(1 - f) seen from the other side; depends on S6b-15 (the check as a saturating pool).
- Opened: MIT 776 to 833.

### S6b-12. The batch cycle: the best time to end a run counts the start-up; batch against continuous
- From: FIELD-CHEMISTRY: A3-037, A3-038 (K14 item 4; MIT lines 839 to 858, 901 to 927, 987 to 1004).
- In the field: a cycle is charge, reaction, discharge, clean; "Pr(Rate of Production) = X_A C_Ao V / (t + t_d)";
  the best reaction time satisfies "(t_optimum + t_d) dX_A/dt - X_A = 0"; "There may be no optimum"; for first
  order, (t + t_d) k e^(-kt) - (1 - e^(-kt)) = 0, solved numerically (910 to 927). The economic question is to
  "Compare economics of further conversion to a different use of equipment" (907 to 908). Batch is marked better
  for small amounts, flexibility, expensive reactants, material that does not flow, and size for a given
  conversion ("concentration stays higher longer"); the continuous tank for no shut-down and cleaning and for
  operability ("Manipulate only one setpoint, steady state") (843 to 858). A comparison of volumes for a
  second-order reaction at 90 % conversion follows (987 to 1004); its lines are damaged in the copy. From the two
  formulas that are legible (989 to 998), with down time equal to reaction time, the batch needs 18 and the tank
  90 in the same units [mine; the old account's "18 against 90" is such a rejoining, not a printed line].
- In the kit: t_d is what a worker costs to start (its prefix read, its record read), X(t) the share of its
  piece done right by t. A rule the kit could follow: a worker's run ends when the progress added per token
  falls to the average progress per token with the start counted (`TRANSFER.md` group 7, point 3).
- Law carried: (t + t_d) dX/dt = X in tokens. For first-order progress with time constant 1/k the best end is at
  X = 0.44, 0.68 and 0.88 for a start-up of 0.2, 1 and 5 time constants [mine: (kt + k t_d + 1) e^(-kt) = 1]. A
  dearer start drives each run further; a start that costs nothing has its best end at once, the shortest runs;
  progress that does not slow has no optimum and the run goes to the end. The record's one instance: "the
  lot-sizing point for a start-up of about 1.2 M and about 20 K a call is about 370 K" (`TRANSFER.md` lines 798 to
  799) [record].
- Condition carried: t_d constant, met for a fixed prefix. Not known: the shape of X(t) for a worker that writes
  code; what a cached prefix read weighs (Q3), which is t_d for a one-request worker.
- Size carried: the three end points above are the law's shape. The marking carries as a condition of form: a
  job of a handful of places, or one of a kind, fits the batch form; a long run of like places fits the
  continuous form held at one set point.
- Group: 7 (point 3).
- Competes with, depends on: competes with S6b-9 (many fresh stages) through the start's cost; S6b-44 (renewal
  of a worn part) uses the same law; depends on Q3.
- Opened: MIT 839 to 858, 901 to 952, 985 to 1037.

