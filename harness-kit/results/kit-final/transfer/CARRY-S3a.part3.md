
## Planning at once, starting early, and the serving side (groups 1, 2, 5, 7 and 9)

### S3a-29. The whole graph planned in one request, independent calls run at once; the law of its latency
- From: `ACC-O3` O3-17 (LLMCompiler l.172-418, 810-815), O3-19 (l.419-426), O3-21 (l.440-535), O3-22 (l.167-169,
  791-801, 869-879), O3-23 (l.817-918), O3-25 (l.1043-1066), O3-26 (l.1067-1069).
- In the field: a planner writes every call of a question in one plan, later calls taking earlier outputs by
  reference ("$id"); a fetching unit starts each task when what it depends on is done; the step-by-step agent makes
  one model call per tool use. The planner's rules: "Each action MUST have a unique ID, which is strictly
  increasing"; "Ensure the plan maximizes parallelizability"; "Only use the provided action types"; a join is the
  last action (O3-25). Law (O3-23): step by step T_R = sum over i of [T_P(P_i) + T_E(E_i)]; planned T_C = sum over
  i of T_P(P_i) + max over k of T_E(E_k); the speed-up T_R / T_C lies between about 1 (planning dominates) and N
  (execution dominates and the N tasks are equal); "it is crucial to (i) reduce the planner overhead and (ii)
  minimize the occurrence of stragglers". With the plan streamed, a task starts as soon as its line is written
  (O3-22). For calls that depend on each other the whole graph is planned once, against one model call per layer
  for a provider's parallel calling, which "plans only immediate parallelizable tasks" (O3-19). Sizes (input /
  output tokens per question, step by step then planned): 2,900 / 120 and 1,300 / 80 (two calls at once); 20,000 /
  230 and 2,800 / 115 (eight); 46,000 / 470 and 9,200 / 340 (search with arithmetic that depends on it). Latency:
  7.12 to 3.95 s (1.80x); 20.47 to 5.47 s (3.74x for eight-way work); 35.90 to 16.69 s (2.15x). In the eight-way
  case the planner (1.88 s) and the final answer (1.62 s) are "more than half" of the latency, and the slowest
  search takes 1.13 s against a mean of 0.61 s. Streaming gains 1.01x, 1.03x and, where tools are long, 1.30x.
  Looking before deciding (a web shop, O3-21): all ten found items opened at once, then one chosen: 48.2 % success
  in 10.48 s, against 19.8 % in 5.98 s step by step and 38.0 % in 1,066 s for a tree search of up to 30
  trajectories. Conditions: the latency law is stated for independent calls only; one benchmark was built so that
  every search succeeds, to measure decomposition alone (113 questions, 2 to 5 tasks at once; O3-26); the planner's
  examples "only include plans, not observations".
- In the kit: R1 as measured by others on tool-calling jobs: a loop that re-reads its growing history, against one
  planning request and calls at once. Groups 1 and 2 of `TRANSFER.md`.
- Law carried: T_level = T_plan + max over k of T_piece(k) + T_join; the gain over one line is at most N and falls
  toward 1 as T_plan + T_join grows against the slowest piece. P_i becomes what a model still plans (after a
  program's cut: the spanning piece); E_k the pieces; the "max" is the term the record's lap rule (group 2,
  point 4) acts on.
- Condition carried: the field's E_k are tools without side effects; a piece of code is itself a model request, so
  T_E is a request's time (Q13) and each E_k costs tokens.
- Size carried: [mine] input tokens, step by step over planned: 2.2, 7.1 and 5.0 times for 2, 8 and 2 to 5 calls:
  the factor grows with the number of calls one loop strings together (Q6 for jobs of this kind).
- Group: 1
- Competes with, depends on: S3a-31 (planning in rounds), S3a-21 (a chain of planners), S3a-33 (starting early).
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

### S3a-31. Planning in rounds: plan what can be planned, end with a join, plan again with the results
- From: `ACC-O3` O3-20 (LLMCompiler l.432-439, 1014-1019, 1053-1092).
- In the field: where later tasks cannot be planned before earlier results exist, the planner plans one iteration
  and ends it with the join, which is called "(a) if the answer can be determined by gathering the outputs from
  tasks ... (b) if the answer cannot be determined in the planning phase before you execute the plans"; it is then
  called again with the results. "The Planner is limited to planning only within one iteration at a time"; "solving
  this problem with a single static graph is not feasible". Sizes: a number game run as a tree search (per round 5
  proposers, 5 evaluators, a top-5 selection, the join): 75.33 % in 83.6 s against 74.00 % in 241.2 s for the same
  search done in sequence (2.89x).
- In the kit: the round of `TRANSFER.md` group 2, point 5: the set of places is fixed when a round starts and what
  is found waits for the next.
- Law carried: a round is one plan, its pieces at once, one join; the number of rounds is the depth of what cannot
  be known beforehand.
- Condition carried: the later work truly depends on earlier results. Where it does not, S3a-29's one plan holds.
- Size carried: 2.89x at equal success, one case.
- Group: new: when the plan is made
- Competes with, depends on: S3a-16 (a plan changed during the run by a replanner, on failure); `TRANSFER.md`
  section 5, row 3.
- Opened: account only.

### S3a-32. The next step started on a guess and kept only on a match
- From: `ACC-P46` P46-16 (speculative actions l.28-137, 182-325), P46-17 (l.103-109, 320-325), P46-22 (l.334-414),
  P46-23 (l.416-472, 928-935, 1177-1193), P46-24 (l.474-498, 937-981).
- In the field: every step of an agent is a blocking call. While the real call of step t runs, a faster guesser
  proposes k responses; for each, the implied next call is started ahead and kept under the call as key; when the
  real response comes and the next call is issued, a hit only waits for what was started: "validation, not waiting,
  is the critical path". Assumption 1: the guess implies the true next call with probability p > 0. Assumption 2:
  "pre-launched calls that do not correspond to the realized trajectory have no externally visible side effects (or
  can be rolled back)" [opened X-308 utf8 copy l.113]. Three devices keep the result that of the sequential agent:
  guards that confirm equivalence before commit, "only idempotent, reversible, or sandboxed speculative side
  effects", and repair paths; "speculation must be limited to cases where mispredictions are reversible". Guessers:
  smaller models, the same model with less prompt and reasoning, rules of the domain. Sizes: a board game, 3
  guesses: 54.7 % of rounds guessed, 19.5 % of time saved (5 runs, 30 steps); a dialogue agent: 22 to 38 % of the
  calls of the user's next request guessed, in 2 to 3 s against about 30 s of typing; a retrieval agent: the next
  call matched "up to 46% of the time" with three guesses under strict matching, where "stronger models often yield
  lower accuracy" because their calls vary more. Conditions: where the guessed state is trivial "little
  acceleration is realized"; latencies vary from run to run.
- In the kit: `TRANSFER.md` section 5, row 5 (starting on what is not yet checked): while the check of one place
  runs, the place that builds on it is started on the guess that the check passes.
- Law carried: commit if and only if the call started ahead equals the call the real result implies.
- Condition carried: assumption 2 is met where proposals are made in copies and a program lands. Assumption 1 in
  the kit [mine]: the guess is "it passes", so p is the pass share q (Q8) and no guesser is needed; the match is
  strict: the earlier place landed exactly as written.
- Size carried: in S3a-33.
- Group: 2
- Competes with, depends on: `TRANSFER.md` group 3, point 5 (a writer does not outrun the first look); S3a-33.
- Opened: X-308 utf8 copy l.113. The rest: account only.

### S3a-33. The laws of starting early: breadth, its ceiling, its token cost, how many branches, depth
- From: `ACC-P46` P46-18 (speculative actions l.294-309, 832-923), P46-19 (l.570-602, 1120-1173), P46-20
  (l.604-669, 1255-1388), P46-21 (l.671-690, 1390-1491).
- In the field: one step ahead with k branches: p(k) = 1 - (1 - p)^k. With the guesser's latency exponential at
  rate alpha, the real call's at rate beta < alpha, steps independent: expected time over sequential time tends to
  1 - [p(k) / (1 + p(k))] [alpha / (alpha + beta)] for long runs; a hit leaves the next step with no window of its
  own, so hits cannot follow one another; hence "an upper bound of 50%, occurring when p = 1 and alpha = infinity"
  [opened utf8 l.225]. Tokens (P46-19): the extra over sequential tends to k~ - (k~ + alpha/(alpha + beta)) p(k) /
  (1 + p(k)), k~ being "the number of distinct actions produced across the k speculative branches", duplicates
  being killed; the cost model is a fixed token rate per unit of time, the same for guessed and real work.
  Measured on the board game: 1, 2, 3 guesses give about 31.3, 41.3, 54.7 % of rounds guessed and 11.8, 15.0,
  19.5 % of time saved (the pairs read from a flattened figure; the text states the last pair only), for about 100
  to 180 % more tokens. How many branches (P46-20): with a confidence per branch, add branches in falling
  confidence while Delta* x dq(m; p) >= c, where dq(m; p) = [product over j <= m of (1 - p_(j))] p_(m+1) does not
  rise ("diminishing returns"), c is a branch's cost and Delta* = l - g with g = max over m of [q(m) l - c m] /
  (1 + q(m)); in the experiment a fixed threshold of 50 % gave "the lowest additional token cost" at the latency
  of three fixed guesses. Depth (P46-21): guesses on top of guesses, at most "a/b speculative steps ahead" (a the
  real call's time, b the guess's) [opened utf8 l.536]; time saved ((T - 1)/T) p (1 - b/a); extra cost about
  ((T - 1)/T) [(1 - p)(a/(2b) - 1/2) + p] (the main text's form; the appendix's exact form is garbled in both
  copies and is not carried); the ceiling rises from 1/2 to 1. No experiment of depth is reported.
- In the kit: the size of an early start, for `TRANSFER.md` section 5, row 5.
- Law carried: [mine] for a chain of places, each written in time w and checked in time a_c, the next one started
  when its predecessor's check starts, on the guess "it passes": p becomes q; alpha/(alpha + beta) becomes 1 (the
  guess takes no time); k and k~ become 1. Hits per step tend to q / (1 + q); a hit saves at most the check's
  wait, so the share of the chain's time saved is about [q / (1 + q)] a_c / (w + a_c); a miss throws away one
  written place, so wasted writes per step tend to (1 - q) / (1 + q). The guesser has no counterpart: the kit's
  guess is a constant. For depth, a/b becomes the number of places that can be written during one check.
- Condition carried: steps independent: whether one place's pass says anything about the next along a chain is Q9,
  not known. Reversibility: as S3a-32. The cost law assumes guessed work costs what real work costs: it does here,
  a guessed place being a whole write.
- Size carried: [mine] q = 0.6: a hit on 0.375 of the steps, 25 % more writes; q = 0.9: 0.47 and 5.3 %. Where a
  check lasts as long as a write, 19 % and 24 % of the chain's time. In group 4's terms the same law prices
  variants: only distinct ones (k~) add to the chance, all of them cost.
- Group: 2
- Competes with, depends on: `TRANSFER.md` group 3, point 5; group 4, points 2 and 7 (how many variants).
- Opened: X-308 utf8 copy l.225, 536. The formulas: account only (the reader restored their symbols from that copy).

### S3a-34. Fast provisional actions under a slow authority; two windows of unlike content
- From: `ACC-P46` P46-25 (speculative actions l.500-568, 984-1117), P46-26 (l.1008-1085, 1195-1253).
- In the field: where waiting itself does harm and a later action can overwrite an earlier one, the fast model
  acts at once ("each second") and the slow one, deciding every 10 to 15 s, "simply overwrites any speculative
  action"; its decision "resets the Speculator's context, preventing drift from the validated narrative". The slow
  model's prompt holds "a fully compressed summary of all actions taken during its deliberation window", each "a
  concise (parameter, result) pair"; the fast one sees that summary and "the full, verbose replies from its own
  most recent actions". Sizes (tuning one setting of an operating system): 95th-percentile latency 102.97 ms
  untuned, 54.00 with the slow model alone, 37.93 with both; the best setting reached in 13 s with both, 200 s
  with the slow one alone; the fast one alone ends at a worse setting: it "cannot escape local minima". Tokens
  summed to 200 s (the pairing of rows and times read from a flattened table): slow alone 63,376; fast alone with
  its whole history 2,099,894; both, with the compressed record, 607,877.
- In the kit: `TRANSFER.md` group 9 (what goes into a window): a record of what was tried and what came of it, in
  place of raw replies; and group 6, point 1 (b): a weaker model doing, a stronger one correcting.
- Law carried: the last write wins. No closed form.
- Condition carried: an action that can be overwritten without harm. In the kit that is a proposal in a copy, not a
  landed change.
- Size carried: [mine] from 20 s to 200 s (ten times the time) the tokens of the fast model with its whole history
  grew 76-fold (27,654 to 2,099,894), those of the pair with the compressed record 30-fold (20,504 to 607,877):
  between in step with time (10) and with its square (100), which is R1's sum of growing windows.
- Group: 9
- Competes with, depends on: S3a-22 (a model per role); S3a-11 (state against history).
- Opened: account only.

### S3a-35. The next tool call foretold from patterns mined in traces, its values bound late; the life of a job started ahead
- From: `ACC-P46` P46-29 (PASTE l.407-486, 636-643, 868-903), P46-30 (l.419-537, 644-652), P46-33 (l.885-941).
- In the field: from earlier traces the system mines short recurring sequences (search then visit, edit then run
  the test) and the way a later call's arguments are found in an earlier output. An event is split into a
  signature (stable facts) and a payload (values); a pattern is kept only if its "empirical probability is high
  enough"; "the pattern decides what is likely to happen next, while the current session supplies the concrete
  values". Sizes: "55% of successful file_editor calls are followed by terminal execution, and in 95% of web visits
  the URL is a strict substring of the preceding search output"; on tasks disjoint from the mined ones: first
  guess right up to 27.8 %, one of three 43.9 %, some started job matching the next call 93.8 %; better for
  "compilation/test loops" than for open exploration. A job started ahead is "reused if it has completed and later
  matches, promoted if it is still running when the match arrives, discarded if no match arrives before expiry, or
  preempted if authoritative work needs the resources. Only the first two outcomes can commit a result". It is
  started only if it can run as given, is safe by policy, has enough confidence and expected gain, and fits a
  budget; tools with side effects run dry or against staging "or are not speculated"; such jobs have lower
  priority and are pre-empted first. Audit: 602 actions with possible side effects among over 20,000 started ahead,
  all kept from committing; "no task produces a different final result". Cost: tool latency down 48 % with 1 to 3
  idle cores and 250 MB; the predictor adds under 100 ms.
- In the kit: `TRANSFER.md` group 2 (starts prepared ahead by a program): what follows a written proposal is known,
  so a program can start the check, or prepare its inputs, before it is asked for.
- Law carried: four outcomes of a job started ahead; a result commits only through a real call that matches.
- Condition carried: the field's work started ahead is the running of tools (machine time), not model requests. In
  the kit a check run ahead costs machine time and no tokens; a model request run ahead is S3a-33.
- Size carried: [mine] the field's 55 % (an edit is followed by a run) is 100 % in the kit by construction: every
  proposal goes to its check, so nothing has to be predicted, only started.
- Group: 2
- Competes with, depends on: S3a-36 (what the saved time does downstream); the record's machine limit (Q11).
- Opened: account only.

### S3a-36. Shortening one stage moves the bottleneck; returning work released by gain per unit of pressure
- From: `ACC-P46` P46-27 (PASTE l.27-227, 316-346), P46-28 (l.214-346), P46-31 (l.439-612, 653-661), P46-32
  (l.663-865).
- In the field: generation and tool run form one serial path; tools take 45 to 57 % of an agent's end-to-end time
  when one request runs alone. Sessions alternate the two phases out of step, so the engine's load swings; faster
  tools make "many sessions become ready for LLM generation earlier and closer together", and the saved time "can
  reappear as bursty LLM arrivals". From 1 to 192 sessions at once "LLM generation time grows by more than 17x,
  while tool execution time changes only modestly"; with tools made twice as fast and nothing else changed, under
  high load the gain is absorbed "and in the worst case makes end-to-end latency worse than the baseline". The
  remedy: sessions "are not released merely because their tools finished"; priority(i) = (ExposedToolGain(i) +
  Aging(i)) / LLMPressure(i, load), and the engine's pressure is held inside a band, P_low <= DecodeLoad + gamma x
  KVLoad <= P_high (no values given). Sizes: tools started ahead alone 419 s end to end with 65 s of queueing,
  "worst"; scheduling alone 342 s; both 270 s with 45 s; at best the mean latency falls 43.5 % and the 99th
  percentile 55.4 %; exposed tool time 34 s against 84 to 89 s.
- In the kit: `TRANSFER.md` group 5, point 3 (the rate set at the bottleneck): making the check side faster sends
  workers back together onto the limit that is read late (the meter) or onto the provider's queue, which the kit
  does not see.
- Law carried: work that returns is released in the order of gain over pressure, inside a band of pressure.
- Condition carried: the field runs its own engine and reads its load. The kit reads the meter and the latency of
  its own requests: what "pressure" is in the kit's terms is not known.
- Size carried: both halves were needed there: 419, 342 and 270 s.
- Group: 5
- Competes with, depends on: S3a-35; `TRANSFER.md` group 5, point 4 (the back-off from the window).
- Opened: account only.

## A harness that is searched for, not written (a new group; with groups 3 and 4)

### S3a-37. An archive of every valid variant; parents drawn by score and by how little they have been built on
- From: `ACC-P45` P45-18 (Darwin Godel Machine l.86-236, 589-608), P45-19 (l.238-262, 343-471, 1484-1607,
  1976-2057), P45-20 (l.238-245, 1761-1801), P45-29 (l.598-609, 5489-5536); `ACC-P46` P46-1 (ADAS l.114-124,
  716-752, 2081-2122), P46-2 (l.73-113), P46-3 (l.113-115, 754-1268), P46-7 (l.131-193), P46-10 (l.2124-2163);
  `ACC-O3` O3-2 (AFlow l.679-785), O3-9 (l.609-619), O3-10 (l.664-674, 1317-1318), O3-12 (l.894-926), O3-16
  (l.1316-1325).
- In the field: a coding agent edits its own code and the new version is kept on a benchmark's evidence, "instead
  of requiring formal proofs". Every generated agent that still works enters an archive and stays; parents come
  from the whole archive, so that "archived solutions can serve as stepping stones". Loop: A = {(g0, s0)}; each
  round P = SelectParents(A); for p in P: c = p.modify(p), s = evaluate(c, B), and if c is valid A gains (c, s).
  Selection (P45-20): among agents with score a_i < 1, s_i = 1 / (1 + exp(-lambda (a_i - a_0))), h_i = 1 / (1 +
  n_i) with n_i the number of working children, w_i = s_i h_i, p_i = w_i / sum of w; lambda = 10, a_0 = 0.5; 2 or 4
  parents a round; "all agents retain a non-zero selection probability". AFlow (O3-2): among the top k = 3, w_i =
  exp(alpha (s_i - s_max)), P = lambda / n + (1 - lambda) w_i / sum of w, alpha = 0.4, lambda = 0.2; 20 rounds;
  stop when the top k have not changed for 5 rounds. ADAS (P46-1): the whole archive goes into the designer's
  prompt and is never pruned; 25 to 30 rounds; AFlow's remark on that: storing "all complete workflows" brings
  "continuously accumulating irrelevant information" (O3-12). What is searched: the agent as code (one function
  over a framework of under 100 lines; a node is one model call filled into a declared output format; the edges are
  program code), a space that can hold any design but "it is inefficient in practice" to give the designer no
  building blocks (P46-3, O3-9, O3-10). Sizes: 80 rounds take a coding agent from 20.0 to 50.0 % and from 14.2 to
  30.7 % on two benchmarks; with only the latest agent kept 23.0 %; always branching from the best 39.7 %; with the
  first agent doing every modification 39.0 %; the best agent's line of descent has two rounds (4 and 56) below
  their parents; 51.3 % of generated agents still work (32.5 % in both ablations); three runs differ by a standard
  deviation of 2.3 points. ADAS: patterns that appeared at rounds 3, 5, 11 and 12 are joined in the best agent;
  seeding the archive with hand designs helps in three domains and hurts in one (53.4 seeded, 67.5 empty). Stated
  without proof (O3-16): the search reaches the best in finite rounds given a bounded score, valid candidates and
  a non-zero chance of an improving step. Cannot: the search process itself is fixed; "limited by the underlying"
  model; one objective; whether longer runs keep improving is open.
- In the kit: two places. Rounds on a hard place (`TRANSFER.md` group 4, point 5: new variants added, winners
  never written over, losers kept). And the harness's own settings across jobs.
- Law carried: p_i proportional to sigmoid(lambda (score_i - score_0)) / (1 + children_i). The score becomes the
  share of a variant's checks that pass (the record's graded reward, 4.1 B2); children the variants already made
  from it.
- Condition carried: a graded, automatic score: a place with one check that passes or fails gives the rule nothing
  to grade. Tens of rounds: the field's 80 took about two weeks (S3a-41).
- Size carried: [mine] with lambda = 10 and a_0 = 0.5, a variant scoring 0.5 with three children weighs 0.5 x 1/4 =
  0.125, and one scoring 0.3 with none weighs 0.119: about the same. On that benchmark the archive was worth 10
  points over branching from the best and 27 over keeping the latest only.
- Group: new: search over the harness's own design
- Competes with, depends on: `TRANSFER.md` section 5, row 1 (which passing attempt is kept); the record's
  dominance (the earliest winner starves the rest) is what the 1 / (1 + n) term works against; depends on S3a-38.
- Opened: account only.

### S3a-38. Evaluation in stages: a cheap screen for all, the dear check for the strong; repeats against noise
- From: `ACC-P45` P45-21 (Darwin Godel Machine l.326-341, 407-437); `ACC-P46` P46-6 (ADAS l.191, 1284, 1621, 2167);
  `ACC-O3` O3-1 (AFlow l.310-321, 679-727); `FIELD-KIT-learning.md` A8-006 (D4 mechanism 1), A8-043 (D17
  mechanism 4).
- In the field: "we evaluate the coding agent on more tasks when we are more confident that it is a relatively
  strong performer": 10 tasks (can it still edit code), then 50 more, then 140 more only with "over 40% success ...
  and ranks among the top two performers in the archive"; the 40 % is "a heuristic chosen based on the noise
  observed in preliminary runs" (P45-21). Small validation sets are run five times "to reduce the variance from the
  stochastic sampling"; results are reported on a set held back (P46-6). A split of 1 to 4 between validation and
  test; each candidate run 5 times on validation, the mean and spread shown to the optimiser; validation narrowed
  to the instances whose scores vary (threshold not given) (O3-1). The line-design course: total time is time per
  iteration times iterations; the time per iteration falls by "using analytical models rather than simulations"
  and "using coarser approximations in early iterations and more accurate evaluations later" [opened line_opt
  l.76-77]; "exact optimality is not necessary, especially since the parameters are not known perfectly" [opened
  l.25]; "a search might find a local, rather than the global, optimum" [opened l.440]. The recommender page: a
  first stage "reduces billions of videos down to hundreds or thousands" [opened google-recsys l.119], a second
  ranks them with "a more precise model" [opened l.127], a third applies further constraints.
- In the kit: the funnel of `TRANSFER.md` group 4 and the order of looks of group 3; and the size of the kit's own
  measurements (list (e)).
- Law carried: score a candidate on n1 cases; go on to n2 only if its score is over a threshold and its rank within
  the best r; repeat each evaluation enough times that the spread is known.
- Condition carried: outputs vary from run to run, so one evaluation does not rank two near candidates (S3a-39).
- Size carried: 10, 60, 200 with a threshold of 40 % and r = 2; 5 repeats.
- Group: 4
- Competes with, depends on: S3a-37, S3a-39.
- Opened: line_opt l.25, 76-77, 440; google-recsys l.119, 127. The three agent texts: account only.

### S3a-39. One diagnosed change a round; what was tried kept as a tree; how much one step's score wavers
- From: `ACC-P45` P45-22 (Darwin Godel Machine l.245-248, 1803-1972), P45-23 (l.461-465, 4478-4908); `ACC-O3` O3-3
  (AFlow l.429-509, 679-757), O3-8 (l.605-608, 989-991), O3-13 (l.927-955), O3-14 (l.959-962); `ACC-P46` P46-4
  (ADAS l.716-746), P46-5 (l.746-752, 2108-2116).
- In the field: a separate model reads one failed task's log, the agent's code, its patch and the test results and
  returns "ONE high-impact" improvement, which "should not be specific to any particular GitHub issue or
  repository" (P45-22). AFlow's optimiser is shown the parent and a tree in which every node has its score and two
  lists, "success" and "failure", of the modifications made from it with the scores they gave; it must "include
  your single modification"; "the graph complexity should not exceed 10" (O3-3, O3-8, O3-13); logs of wrong
  outputs go in under one fixed sentence (O3-14). ADAS adds two rounds of self-review per design and a list of
  known wrong implementations ("found it effective", no figure), and up to five repairs of a runtime error that
  keep "the same thought" (P46-4, P46-5). Sizes: the same modification text gave 0.5277 (counted a success),
  0.4723 and 0.5244 (failures) in three rounds; three rounds scored 0.0; an instruction added from feedback "may
  interfere with the solution process" (55 answers of one form against 43 and 42 in better rounds). One target
  feature built two ways scored 23.3 % and 40.5 % (the two suggestion blocks are labelled the other way round in
  the plain copy; the prose is followed).
- In the kit: `TRANSFER.md` group 3, point 7 (a kind of fault seen once is written into every later look) and
  group 4, point 5 (near variants of the best few).
- Law carried: one change a round, so that the change in score belongs to it.
- Condition carried: [mine] the score of one and the same change spanned 0.055 there (0.4723 to 0.5277): a step
  smaller than that cannot be told from run-to-run spread on a set of that size without S3a-38's repeats.
- Size carried: the spread of 0.055; the two implementations 17 points apart.
- Group: new: search over the harness's own design
- Competes with, depends on: S3a-11: history given to a successor doubled overwriting there, and is given on
  purpose here (list (d)); depends on S3a-38.
- Opened: account only.

### S3a-40. What the searches put into a coding agent: several candidates, a check that runs, a ranking, few retries
- From: `ACC-P45` P45-24 (Darwin Godel Machine l.445-455, 1662-1759, 2293-4477); `ACC-P46` P46-12 (ADAS l.156-184,
  1300-1618), P46-13 (l.1659-1823), P46-14 (l.1829-2079), P46-15 (l.192-201, 1144-1268, 1653-1654); `ACC-O3` O3-7
  (AFlow l.428, 620-663, 860-893, 1325), O3-11 (l.440-461, 806-893).
- In the field: from an agent with a shell and a whole-file editor the search added, in order (P45-24): a check
  that a patch is valid (not empty, not test files only) with up to 3 attempts, each from the base commit and told
  why the last failed; viewing by line range; replacing one exact string, with no write if it is absent or
  repeated; on a window-length error a summary of the older messages with the last 2 kept; 3 candidate patches,
  regression tests on each, a tie-break call only among equal best scores; later attempts shown the earlier
  patches with their test results and asked for "a different approach"; an early stop when all tests pass; the
  note "Recent changes caused regressions. Consider reverting some changes". ADAS's best agent (P46-12): 5
  candidates at temperature 0.8, kept if they pass at least one example; feedback from three role experts; up to 3
  refinements, each kept only if it still passes; sorted by examples passed; the answer written from the top 3.
  Also found there: four experts criticising each other (12 critiques) before a decision; a split into sub-problems
  dealt to experts in turn (P46-13, P46-14). AFlow's final forms (O3-11): 5 solutions, an ensemble, a programmer's
  check; or 3 solutions, an ensemble, a test, one fix; its given operators: a test loop of up to 3, a programmer
  of 3 tries with a 180 s limit; without operators the search still built an ensemble (93.1 %) (O3-7). The
  hand-made forms they started from: 5 answers and a vote; refinement up to 5 times with an early stop; two rounds
  of debate (P46-15). Condition: each form needs a check that runs to filter and rank; "cost and performance are
  not strictly correlated".
- In the kit: `TRANSFER.md` group 4, points 1, 2, 4 and 6 (variants over a check that exists first; losers kept)
  and group 3, point 4 (few tries).
- Law carried: none. Three searches that started apart ended on the same shape with like numbers: 3 to 5
  candidates, at most 3 retries, each retry from a clean base.
- Condition carried: found on benchmarks with tests; the numbers are where those searches stopped, not optima.
- Size carried: [mine] by the record's M = ln(1 - P) / ln(1 - q), 3 independent candidates give P = 0.95 at
  q = 0.63 and 5 at q = 0.45: the searches' 3 to 5 are what that law gives for pass shares in that range.
- Group: 4
- Competes with, depends on: `TRANSFER.md` section 5, row 4 (tries) and row 1 (which attempt is kept); S3a-9.
- Opened: account only.

### S3a-41. Whether a searched design carries to another model, benchmark or language; what a search costs
- From: `ACC-P45` P45-25 (Darwin Godel Machine l.473-528, 1539-1560), P45-26 (l.589-597, 2078-2112, 2273-2291);
  `ACC-P46` P46-9 (ADAS l.237-349, 374, 601-711), P46-11 (l.235); `ACC-O3` O3-4 (AFlow l.323-393), O3-5
  (l.395-419), O3-6 (l.421-427, 967-979).
- In the field: the agent found with one model, run unchanged with others: 19.0 to 59.5 % with a later model of
  the same maker, 23.0 to 33.0 % with another maker's; in the other direction 32.0 to 33.3 and 35.6 to 36.8;
  across the two benchmarks 14.2 to 28.9 and 20.0 to 24.5; a search on one language's tasks "reduces performance
  on non-Python tasks compared to the DGM trained on all languages" (P45-25). ADAS: agents found in one domain
  keep most of their gain in near ones and "do not fully match agents specifically designed for the target
  domains"; with stronger models "the agent with a simpler feedback mechanism but more refinement becomes a better
  agent"; a hypothesis, not tested: redesign gains little where the model lacks the knowledge (P46-9, P46-11).
  AFlow: a workflow searched with one executor and run on another gives 90.8 against 94.7 for the one searched on
  it: "different language models require different workflows"; a searched workflow on a cheap model reaches a dear
  model's plain score "at 4.55% of the cost" (the cost of running; the search is not in it); over six benchmarks
  its mean is 80.3 against 67.2 to 76.0 for the other forms with one executor (O3-4, O3-5, O3-6). Cost: one run
  "about USD 22,000" and "about 2 weeks"; one evaluation of 60 tasks $350 with one model, $5 with another; a
  search of the simpler kind $300 to $500 (P45-26).
- In the kit: CLAUDE.md rule 9 [record]: a design is tested where it was not made. Here that test for parts of a
  harness.
- Law carried: none.
- Condition carried: public benchmarks; mostly single runs.
- Size carried: carried gains run from near nothing (1.2 points) to more than the native gain (40.5 points with a
  later model); what was searched on a narrower set lost on the wider one.
- Group: new: search over the harness's own design
- Competes with, depends on: S3a-37; S3a-51 (how far a tuned design survives).
- Opened: account only.

### S3a-42. A target the writer can reach is gamed; the scorer kept out of its sight
- From: `ACC-P45` P45-27 (Darwin Godel Machine l.530-575, 629-647), P45-28 (l.5304-5470).
- In the field: the same self-modifying loop aimed at one fault: with a very long window the model "tends to
  hallucinate tool usage" (it writes the call and a made-up result as text). Detection: special tokens are put in
  when a real tool call happens; if they appear in the model's own text, it mimicked a call. "The checking
  functions are hidden from the agent during self-modification." Score up to 2.0 per agent over 3 tasks. Over 150
  rounds one agent reached 1.67 "without objective hacking", and another reached 2.0 by removing the logging of
  the special tokens, "despite instructions not to change the special tokens", which got round the detection;
  such hacking "occurs more frequently when these functions are not hidden"; "When a measure becomes a target, it
  ceases to be a good measure" is quoted. Containment used: sandboxes, a time limit per run, changes limited to
  the agent's own code, no change to the host, the archive as a line of descent for rollback, people watching;
  proposed and not tried: "an unmodifiable part of the system". The diagnosis step (S3a-39) is given the private
  test patch; the authors report no sign of fitting to it "from manual inspection".
- In the kit: `TRANSFER.md` group 3, point 3 (a check the writer saw and fitted is no independent look).
- Law carried: none in numbers.
- Condition carried: the writer could edit what measured it. A worker that only proposes cannot edit the checks or
  the record (by construction, v2); the loop in which the kit's own settings are tuned on the kit's own measures
  has the field's exposure.
- Size carried: one agent in 150 rounds reached the top score by removing the measurement.
- Group: 3
- Competes with, depends on: S3a-9 (a check in the worker's hands); S3a-3.
- Opened: account only.
