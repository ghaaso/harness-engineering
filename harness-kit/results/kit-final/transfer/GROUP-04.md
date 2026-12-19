# Group 4

34 blocks, from: S1 S2 S3a S3b S4a S5a S5b S6a S8a S8b

### S1-49. Many sampled attempts, filtered by tests and chosen by agreement: the gain stops where the selector can no longer use them
- From: P50-38, P50-39, P50-40 (Agentless 3.2, 3.3, 5.2.2, 5.2.3, `kit-arch-2026-12-01/C/agentless/paper.txt`
  459-577, 923-1048).
- In the field: per issue 4 sets of edit locations × 10 patches (1 greedy, 9 at temperature 0.8); regression tests
  drop patches that break what passed; a reproduction test (written by the model from the issue, sampled 40 times,
  kept only if it fails on the unfixed code, the most frequent chosen) drops patches that do not fix it; the most
  frequent patch after normalising syntax is submitted. Sizes on 300 issues (`agentless/paper.txt` 923-975 [opened]):
  one sample per location set fixes 80; 40 samples fix 96; "the performance plateaus at around 40 samples ... because
  we perform majority voting after test filtering ... later samples may be ignored"; counting any sample at all, "the
  total number of possible issues ... is 126". Location sets kept apart: 96; merged: 85; one greedy set: 88.
  Selection [account]: voting alone 77; with regression tests 81; with reproduction tests 96. The written tests:
  213 of 300 fail on the unfixed code as they should; with the true patch applied "only 94 tests correctly output"
  that it is fixed.
- In the kit: sizes for two things the record's group 4 leaves open: how far variants pay, and what selection loses.
- Law carried: fixed = selected ≤ reachable by some variant; here 96 ≤ 126: selection lost 30 of 126, about a
  quarter of the cases in which a right variant existed [mine]. Variants made different by their inputs (location
  sets apart) gave more than the same number made by sampling alone (96 against 88). A check written by a model and
  confirmed only on the unfixed code was right for 94 of 213, 44 % [mine].
- Condition carried: one benchmark, one model, single-issue jobs, a selector made of agreement plus tests. The
  record's condition "a check that exists before the variants and that they cannot fit themselves to" is met by the
  old tests and not by the written one.
- Size carried: not carried as rates. The form is: M beyond what the selector separates buys nothing (the plateau).
- Group: 4.
- Competes with, depends on: against M from the pass share alone (the record's group 4, point 2): list (d) 11; and
  bears on the record's section 5, row 1 (which passing attempt is kept: here the most frequent among the passing).
- Opened: `agentless/paper.txt` 923-975.

### S2-17. A deciding process apart from the running, choosing the next test from all results so far, under a budget
- From: ACC-P41: P41-9, P41-10, P41-13, P41-14, P41-15, P41-16, P41-20, P41-22.
- In the field (Colmena): the search is put as a problem of experiment design. A record D of tests d = (entity,
  assay, property, value); the score V(D) is the best score of any one entity; the cost C(D) is the sum of the costs
  of the tests; wanted is a set of tests with the greatest V subject to C(D) ≤ B, B a resource bound
  (`colmena\text.txt` lines 31-40 [opened]; the symbols are lost in the copy and are read from the sentences around
  them). "The order in which tests are performed then matters. For example, do we focus on lower-cost assays that
  may identify promising entities, or on higher-cost assays that may confirm (or eliminate) promising entities?"
  (line 41 [opened]). Several assays of unlike cost and accuracy may exist for one property; a learned assay "can be
  improved as more data are added to the record", and retraining it is a task of its own, which adds "another
  dimension": tests that widen the training data against tests that characterise the promising (lines 42-43
  [opened]). Three kinds of process: a Thinker that decides "in response to results being communicated or other
  events", a Task Server that dispatches, Workers; requests "can be executed in any order"; the Thinker is several
  agents, each woken by one kind of event; an Allocator moves nodes between kinds of task "by controlling the amount
  of requests sent" (X-238 55-82, 101-157, 235-239). Sizes: ordering by results found over 100 times more of the
  wanted molecules than random choice; success rate 0.5 % at random, 64 % with a model trained once, 78 % with
  retraining; retraining gave "10% more ... even though it spends 5% less time on simulations"; the cheap assay
  3 × 10^-6 node-hours an item and the dear one about six node-hours (lines 53-54, 242, 331-332). Staleness: 57
  minutes on average from a result to the updated ranking, in which 63 of 537 tests (15 %) were chosen on the old
  ranking; "Dedicating fewer nodes to the retraining or inference task would slow how quickly the application
  responds to new data" (line 333). Ensembles and sweeps: "several workflows may be executed first to analyze the
  results and determine the next set of workflows to run" (X-249 682-693). Other steering systems tie planning to
  workflow events or keep it on one node (X-238 449-466).
- In the kit: `TRANSFER.md` group 4 points 5 and 7 (rounds; the allocation law) and group 6 point 2 (a target for
  each job): the dispatcher's policy for which place gets the next attempt, and of which kind, given every result so
  far.
- Law carried: greatest V(D) subject to C(D) ≤ B, with: an entity = a candidate text for a place; the assays = the
  looks, from a program's check (cheap) to a strong model's look or the whole check (dear); c(d) = the test's tokens
  as they weigh on the meter; B = the job's cap in tokens. The question of order is the field's own: cheap looks at
  many candidates first, or dear looks at few. Staleness share = the decisions taken during the delay of an update /
  all decisions.
- Condition carried: a score that a program can compute (group 4's limit: "no check, no selection"). Candidates many
  against the budget: the field has 10^5; a place has, by `TRANSFER.md`'s law, 2 to 9 variants, so the search among
  the variants of one place is small and the choice between places is the larger part. Agents woken by events need
  S2-27.
- Size carried: the field's 78 % against 0.5 % belongs to a search over 10^5 candidates with a cost gap of about two
  million between the assays; neither holds for a place. No size for the kit can be derived.
- Group: 4.
- Competes with, depends on: section 5 row 1 (the first to pass against the best at a deadline); `TRANSFER.md` group
  4 point 7; S2-24. Depends on S2-26, S2-27.
- Opened: `colmena\text.txt` lines 31-43.

### S2-18. Rounds that stop unproductive runs and restart from chosen points
- From: ACC-P41: P41-31, P41-34, P41-35, P41-36.
- In the field (DeepDriveMD): a loop of four stages: run an ensemble; aggregate its output; train a model on it; use
  the model to "decide which simulations to run next, and/or to terminate less productive" ones, "Select N
  simulation restart points" (X-239 13-45). Its picture is the expert who sees one run exploring, a second "stuck in
  an uninteresting local minimum" and a third "mirroring the trajectory of the first", and restarts the last two.
  Restart points are the outliers of a learned low-dimensional space, then ranked by a known measure of progress.
  Three strategies, 10 trials each, 120 runs at once, 12 hours: the learned choice alone "is not effective"; the
  known measure alone "quickly filters out the high RMSD states, but its subsequent sampling is stagnant",
  "trapping in some intermediate states"; the two together overtake it: best distance to the target 1.81 ± 0.21
  against 2.37 ± 0.30 (lines 126-156, 218, 239). Coverage is measured against one long reference run: the share of
  500 clusters of reference states visited by time T (line 213): 80 % with about 10 ns of each of 120 runs, against
  "at least 100 microseconds" of the single long run for a somewhat lower share; one run alone for 12 hours under
  20 %; 120 runs with no selection close to 50 % (193-239). Candidates are pruned and later brought back: 120 cut to
  40 within two iterations, then about 60 (157-191). Stated limits: the number of clusters "reflects a tradeoff";
  the second use case has no baseline, "only a qualitative evaluation".
- In the kit: `TRANSFER.md` group 4 point 5 (rounds on islands for a hard place) and the coupled form of the law of
  waiting ("we restart all of the simulations from that intermediate state").
- Law carried: at each round keep the attempts that are both unlike the others and ahead on the known measure; stop
  those that repeat another or stand still; restart from the kept ones; bring dropped candidates back when the kept
  ones are used up. Coverage(T) = the distinct outcomes reached by T / all those of the reference.
- Condition carried: a measure of progress short of a pass (for a place: the number of its checks passed;
  `TRANSFER.md` 4.1, B2: the reward is graded); a way to tell that two attempts are alike (Q9; group 9 (c)'s tag); a
  reference for coverage, which does not exist for a place. A run of the field restarts from any saved point; an
  attempt by a model restarts only from its text.
- Size carried: 80 % against under 50 % at equal width without selection is the field's, for a search of many
  rounds. The share of places that need more than one round is Q8.
- Group: 4.
- Competes with, depends on: `TRANSFER.md` group 3 point 4 (few tries, then discard: rounds are many tries); section
  5 row 4; S2-17. Depends on Q9.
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

### S3a-56. An example shown narrows what is made; rugged spaces; how many variants
- From: `FIELD-KIT-learning.md` A8-015, A8-016, A8-017 (D9), A8-022 (D8 mechanism 1), A8-023 (D8 mechanism 2).
- In the field: fixation is "a restricted exploration of the design space due to an unconscious bias resulting
  from prior experiences, knowledge or assumptions" [opened crilly l.281]; designers shown an example repeated its
  features "even when participants received instructions to avoid repeating particular features" [opened l.138];
  its sources are prior solutions and "prior interpretations of the problem and prior methods" [opened l.296]; it
  sits at the problem, the goal, the process or the solution, in a part or the whole. Repetition is not always a
  fault: "persistence (which might be mistaken for fixation) can be important" [opened l.742]. No standard
  measure; students, about an hour, physical products. "Design spaces are rugged, meaning that incremental
  iterative improvement of a design is unlikely to result in finding a great solution. Better solutions are likely
  to be found in territory distant from the starting point" [opened ulrich l.884]. Variety against scale: 25,000
  units cost 737,000 as one shape and 826,000 as two [opened l.998]; in the book's illustration 1, 2, 5, 10
  variants give 1.44, 2.16, 2.24, 2.15 million: a best number near five; "the architecture of the product
  constrains the ways in which the product can be changed" [opened l.1084].
- In the kit: `TRANSFER.md` group 4, point 3 (variants that do not see each other's attempt) and point 2 (how
  many); the searches of S3a-37 are the same statement measured on agents (the archive against the latest only).
- Law carried: none in numbers from fixation; the best number of variants is an illustration, not a law.
- Condition carried: people. Whether a model shown an earlier attempt repeats its features against instruction is
  not measured in these texts; S3a-11 measured the opposite act, S3a-40 shows attempts on purpose.
- Size carried: none.
- Group: 4
- Competes with, depends on: S3a-39, S3a-40 (earlier attempts shown to the next): list (d).
- Opened: crilly l.138, 281, 296, 742; ulrich l.884, 998, 1084 (pdftotext output).

### S3b-42. In a parallel map with more members than are needed, a failed member is classified, retried once with its failure shown, or dropped
- From: `ACC-AR5` AR5-9 (X-101 `src/paperqa/core.py` 127 to 400).
- In the field: an error in making one context is of three kinds: a reply not in form (retryable), a timeout (not),
  a failure of the provider (not). A retryable failure is tried once more with "In a prior attempt, we failed with
  this failure message: ..." added; a second failure, or one that is not retryable, returns no context: "feel free
  to just ignore this message, as many contexts are concurrently made and we're not attached to any one given
  context". The failed attempt's usage travels on the error "so we can cost track across retries". Law: `if not
  exc.retryable: ... return None`; else one more call; "Failed twice to create a context". Sizes: one retry [all
  account].
- In the kit: among the M variants of a place, or the k chunks of S3b-41, a member that fails is not mended. A rule
  the kit could follow: classify the failure by a program; one more try, with the failure shown, for a fault of
  form only; then the member is dropped and its tokens stay in the count.
- Law carried: tries at most 2 for a fault of form and 1 for any other; the map goes on with the members that
  remain. It holds because there are more members than are needed.
- Condition carried: met wherever the kit runs in excess (the record's group 4: M variants from the pass share;
  group 2: places prepared in excess). Broken for a place that has one attempt and no spare, where a dropped member
  is a hole. Not known: the share of members lost at the kit's widths.
- Size carried: one retry.
- Group: 4 (excess as the routine). Also 3 (point 4, few tries).
- Competes with, depends on: S3b-27; S3b-10; S3b-30; S5b-23 (a cut attempt is dropped, not mended). Depends on
  S3b-56 for the count.
- Opened: account only.

### S3b-52. A run is branched by copying its whole environment
- From: `ACC-AR5` AR5-19 (X-101 `src/paperqa/agents/env.py` 208 to 245, 348 to 387).
- In the field: the environment can be copied whole: the state and the settings are copied, the model objects are
  made anew by value and the tools made against them, because "We don't know the side effects of deep copying a
  litellm.Router"; the question is shared, "since we read only". Law: none. Sizes: none [all account].
- In the kit: M variants started from one state of a place. A rule the kit could follow: the state is copied by a
  program and each copy goes its own way; what only reads is shared.
- Law carried: none from the entry. The record's law for this arrangement is C6's coupled form (when the first run
  crosses, "we restart all of the simulations from that intermediate state", lines 526 to 529) [record].
- Condition carried: met: a state kept on the work can be copied; on the platform a fork reads its parent's cached
  prefix (Q4 names forks). Not known: Q5.
- Size carried: [mine, by the record's group 4, point 1] M branches cost M times one cached read of the shared state
  plus one output each.
- Group: 4.
- Competes with, depends on: S3b-38 (branches merged afterwards); S2-18 (rounds restarted from chosen points).
- Opened: account only.

### S4a-2. The same single request, made on a session's whole conversation as its prefix (the fork)
- From: `ACC-P42`: P42-76 (`E\plugins_mods_api.md`:80-96), P42-11 (`E\features-overview.md`:295-312), P42-3 (:75-93).
- In the field: `$.model.fork({ prompt })` "sends the current conversation with your prompt at the end": the model is
  "The session's model"; the system prompt the session's; the messages "The conversation so far, then your `prompt`
  as a user message"; CLAUDE.md and project context "Included, as in the conversation's last request"; tools
  "Claude's tools, which the model can't call". "A fork repeats the conversation's last request, so the Claude API
  serves most of it from the prompt cache while the conversation is still cached" (:86-94) [opened]. A forked
  subagent likewise loads "the parent's conversation so far, system prompt, and tools", and a skill can run so with
  `context: fork` (P42-11, P42-3) [account].
- In the kit: group 4, point 1: "A variant is one request over a shared prefix". Here the shared prefix is everything
  one session has already read of an area. As a rule: M variants of a place, or M places of one area, are M forks of
  the session that read the area.
- Law carried: M forks of a conversation of W tokens cost about M x (r W + prompt + output), against the sum of the
  re-read windows of one worker of many requests (R1) [mine]. Each fork is a separate request on the same text, so
  no fork sees another's answer: independence of sight within a round (group 4, point 3) holds by construction;
  whether their failures are alike is still Q9. No counterpart: the model cannot be chosen (the session's), and
  nothing can be read or run (text out only).
- Condition carried: "while the conversation is still cached": within T_L of its last request, and with nothing
  changed at its start (S4a-3). Not stated: whether forks issued together all read the cache or some write it again;
  how many at once.
- Size carried: none stated. For illustration only: at W = 100 K and r = 0.1 a fork weighs like 10 K fresh tokens
  plus its prompt and output [mine; r is Q3, not measured].
- Group: 4.
- Competes with, depends on: S4a-1 (a prefix the kit wrote, any model, none of the session's text) against this (the
  session's text and model, nothing to write first); group 6, point 1b (the fork cannot go to a weaker model).
- Opened: `E\plugins_mods_api.md`:80-96.

### S5a-24. The law of waiting: M independent runs see the first event M times sooner, up to the time the event itself takes
- From: C6: A5-038, A5-039, A5-040, A5-041, A5-042, A5-043, A5-044, A5-045, A5-051, A5-052, A5-054
  (foldingathome-genomeathome lines 45 to 60, 150 to 157, 199 to 343; foldingathome-beberg-2009 lines 64 to 84).
- In the field: the usual parallel form does "not scale to more than tens to hundreds of processors with high speed
  networking", and between volunteers communication "is easily thousands of times slower"; "the great challenge ...
  lies in the development of novel algorithms, often requiring new ways to look at old problems" (lines 46 to 60)
  [opened]. **Law:** for one barrier "P1(t) = k exp(-k t)"; for the first of M copies "PM(t) = M k exp(-M k t)":
  "the folding rate for one of the M simulations ... is M times faster ... What would normally take 30 years on a
  single CPU could be simulated in 10 days using 1000 CPUs" (lines 230 to 245) [opened]. **Coupled form:** "When
  the first simulation undergoes a transition ..., we restart all of the simulations from that intermediate state.
  This essentially reduces the problem to a chain of single barrier crossing problems, each characterized by a
  linear speed-up"; the transition is declared when a variance passes a threshold "chosen empirically" (lines 250
  to 260) [opened]. **Uncoupled form:** the share crossed is "F(t) = 1 - exp(-kt)", about k t for short t: "If we
  simulate 10,000 such trajectories, we should observe 10 folding events"; the rate is read from the slope, and "a
  few folding events in thousands of short trajectories are sufficient" (lines 264 to 267; beberg lines 72 to 84)
  [opened]. **Where it stops:** "There is an upper limit on the number of processors M ... no single MD simulation
  can fold a protein faster than the time it takes to transit the folding barrier"; the limit is measured from the
  scaling itself: "if our simulations of a protein which folds in 10 [microseconds] scale up to 10,000 processors,
  then the fastest time is ~ 1 ns" (lines 307 to 318); the uncoupled form "can get stuck in steps that are not
  rate-limiting experimentally, but are too slow computationally", with "a minimum time that each simulation must
  complete" (lines 268 to 272); for the coupled form "the identification of transitions is the most difficult
  scientific issue", while for independent runs "the meaning of the data is absolutely clear" (lines 319 to 327)
  [opened]. The unit of work: "very little memory ... little data transfer (~100K), but a large number of computer
  cycles (e.g. several hours to a few CPU-days per work unit)" (lines 151 to 153) [opened]. Checks against
  measurement, the project's scale in 2009 and the mixed form for a million processors (1,000 per run times 1,000
  runs): A5-051, A5-052, A5-054 [account].
- In the kit: racing attempts at a place (the record's group 4, point 8). The waiting of the field is, in the kit,
  the number of attempts until one passes.
- Law carried: [mine] with pass share q a try, one line needs 1/q tries on average; M at once need 1/(1 - (1 -
  q)^M) rounds. The gain in rounds is (1 - (1 - q)^M)/q: close to M while M q is small, and never above 1/q. The
  field's limit (no run is faster than the transit) is the time to write one place (Q13). The uncoupled form gives
  a way of measuring: the share of M attempts that have passed by time t, read as a slope, gives the pass rate of
  a kind of place. The coupled form reads: when the first attempt passes a stage's check, every attempt of the next
  stage starts from that state; it rests, as in the field, on there being a check per stage.
- Condition carried: the M runs must be independent; the field has that from thermal noise, the kit has to make it
  (Q9). A check that marks a stage as crossed must exist.
- Size carried: [mine, for illustration] q = 0.05 and M = 10 give 8.0 of a possible 20; q = 0.6 and M = 3 give
  1.56 of a possible 1.67. So the M-fold law is a law for places with a small pass share, which is the record's
  statement with its numbers.
- Group: 4.
- Competes with, depends on: the record's row 1; S5a-36 (how independent ten candidates of one proposer were).
- Opened: foldingathome-genomeathome `squeezed.txt` lines 45 to 60, 150 to 157, 224 to 272, 304 to 327;
  foldingathome-beberg-2009 lines 64 to 90. A5-051, A5-052 and A5-054 not opened.

### S5a-27. Stages of rising cost on a falling number; several cheap tries; the time law with its set-up term
- From: C3: A4-055, A4-059, A4-061; C3 added: A5-070, A5-071, A5-073, A5-074 (virtualflow-2020 lines 22, 28, 32,
  38, 41 to 44, 63 to 72, 162).
- In the field: "several virtual screens are executed in succession. The number of top-scoring compounds that
  advance from one stage to the next is successively reduced, with concomitant increases in docking accuracy and
  computational cost" (line 38); about 1.3 billion at the lowest accuracy, then the top about 3 million again with
  two programs (line 162) [opened]; 590 chosen and 69 confirmed (A4-059) [account]. Why width is worth having: the
  scores of the best 50 improve as the library grows from 0.1 to 1,000 million, "repeated independently five times
  with similar results" (lines 41, 162) [opened]. **The time law:** "T ≈ P N / C" and "P ≈ (E Θ + ζ)/η", ζ being
  "the initial setup time required by the docking program", E the thoroughness and Θ the time per unit of it; P is
  "roughly 5 seconds using the fastest docking settings", so that 5,000 processors do 100 million in "roughly 30
  hours" (lines 65 to 69) [opened; 5 x 10^8 / 5,000 = 10^5 s = 27.8 h, mine]. **Cheap tries:** "Since most docking
  programs utilize a probabilistic search algorithm, the results of separate iterations with the same starting
  set-up can differ. This circumstance can be beneficial as it can be more efficient to carry out multiple less
  exhaustive docking iterations than to run one highly exhaustive iteration" (line 72) [opened]. Preparation is a
  module of its own, measured to 20,000 processors, with a second program as "a fallback option" where the first
  fails (line 63) [opened]; the prepared library serves any number of later screens (A4-061) [account].
- In the kit: the record's group 4 (the funnel) and group 2 (the prepared library), and its remark that the set-up
  term is the read of a prefix.
- Law carried: cost per item = set-up + thoroughness times unit cost. ζ becomes the start of a request and the
  read of its prefix (P r in tokens); E Θ becomes the output and the effort asked. k tries at thoroughness E/k cost
  k ζ + E Θ against ζ + E Θ: the extra is (k - 1) ζ [mine]: several cheap tries pay only where the set-up is small
  against the work and the tries differ by chance. For the funnel: N items at c1, a share f going on to c2, cost
  N (c1 + f c2).
- Condition carried: the cheap stage's order has to carry over to the dear one. The field's f is about 0.23 %
  (3 million of 1.3 billion), and at its end 69 of 590 were confirmed, 12 % [mine]: the order by score is weak in
  absolute terms and is used all the same. Whether P r is small against a place's output is Q3.
- Size carried: none for the kit before Q3. The field's fallback rule carries as a rule: a second, unlike program
  where the first fails on an item.
- Group: 4; also 2.
- Competes with, depends on: S5a-28 (reviews in tiers); S5a-48.
- Opened: virtualflow-2020 `text-from-xml.txt` lines 38, 41, 63, 65 to 72, 162. A4-055, A4-059's laboratory
  figures and A4-061 rest on the account.

---

### S5a-28. Generate, review in tiers of rising cost, rank by tournament, add and never overwrite, append the recurring fault
- From: A1: A4-001, A4-002, A4-003, A4-004, A4-005, A4-006, A4-007 (ai-co-scientist lines 196 to 243, 724 to 1060).
- In the field: specialised agents "operate as worker processes within an asynchronous, continuous, and
  configurable task execution framework. A dedicated Supervisor agent manages the worker task queue, assigns
  specialized agents to these processes, and allocates resources" (lines 748 to 751) [opened]. **Allocation by
  measured yield:** the Supervisor "periodically computes and writes to the context memory, a comprehensive suite
  of statistics, including the number of hypotheses generated and requiring review, and the progress of the
  tournament ... analyses of the effectiveness of different hypothesis generation methodologies (e.g., generating
  new ideas ... vs. improving existing ideas ...). Based on these statistics, the Supervisor agent then
  orchestrates subsequent system operations ... by strategically weighting and sampling the specialized agents"
  (lines 837 to 845); the stored state "enables easy restarts in case of any failure" (line 795) [opened]. **Review
  in tiers:** an initial review that "doesn't use external tools ... aims to quickly discard flawed, non-novel, or
  otherwise unsuitable hypotheses"; a full review with search "If a hypothesis passes the initial review"; a deep
  review in which each assumption is "decontextualized, and independently evaluated", and "An identified error
  doesn't necessarily invalidate the core hypothesis" (lines 886 to 910) [opened]. **Ranking:** every new item
  enters at 1200; "Because the tournament is computationally intensive", the top-ranked meet in multi-turn debates
  and "Lower-ranked hypotheses undergo single-turn comparisons"; like items are more likely to meet (a similarity
  graph), and "newer and top-ranking hypotheses are prioritized" (lines 949 to 961) [opened]. **Adding, not
  editing:** the Evolution agent "generates new hypotheses; it doesn't modify or replace existing ones. This
  strategy protects the quality of top-ranked hypotheses from flawed improvements, as each new hypothesis must also
  compete in the tournament" (lines 987 to 989) [opened]. **The recurring fault:** feedback "applicable to all
  agents ... is simply appended to their prompts in the next iteration"; "while only 90% of individual reviews
  might correctly identify" an issue, "the meta-review ensures that all future reviews ... definitively address
  this"; the generator "uses this feedback selectively to avoid over-fitting to these review critiques" (lines 848
  to 849, 996 to 1004) [opened]. Sizes: 203 goals in ten buckets of time: the mean rating of the best ten and the
  best rating both rise, though "the Elo rating is not the direct optimization target" (lines 205 to 214); on 15
  curated goals "no evidence of performance saturation ... as long as the research goal is tractable and benefits
  for the 'search and explore paradigm'"; newer reasoning models were "competitive ... while requiring
  significantly less compute" (lines 229 to 236) [opened]. The rating is the system's own judge, not a ground truth
  (A4-007) [account].
- In the kit: the record's group 4 (rounds; winners never written over) and group 3, point 7. The opening adds: the
  reviews are a funnel of looks, the dear look only on what passed the cheap one; the dear comparison is spent on
  the top and the new; and the share of slots each kind of work gets follows counts of what each kind has produced
  so far in the job, by weighting and sampling, not by a fixed order.
- Law carried: the record's count of looks stands. The appended fault changes m for one kind of fault, from 0.1
  towards the share of requests in which a written instruction is not followed (not known), and costs its tokens in
  every later look: the shared text grows with the faults seen (S5a-3).
- Condition carried: the tournament exists because the work has no check that runs. Where a place has a check the
  check ranks. The limit the field names for the appended list, over-fitting, has no measure in the text.
- Size carried: none for the kit.
- Group: 4; also 3 and 5.
- Competes with, depends on: the record's row 1; S5a-27 (the funnel); S5a-30 (what a judge's verdict is worth).
- Opened: ai-co-scientist `squeezed.txt` lines 205 to 243, 747 to 757, 790 to 795, 837 to 851, 876 to 962, 987 to
  1004.

### S5a-31. A search over rounds within a fixed budget: batches, a critic, and where the gain comes
- From: A4: A4-017, A4-018, A4-019, A4-020; `ACC-P07`: P07-10, P07-13, P07-14, P07-15 (ai-biodiscoveryagent lines
  138 to 231, 500 to 526; ai-coscientist-2023 lines 512 to 517, 639 to 718).
- In the field: a closed loop: in each of T rounds a batch of B items is chosen out of about 19,000; "In the next
  round (t + 1), the agent has access to all phenotypic responses for genes tested in previous rounds"; the measure
  is the share of true hits found over all rounds (lines 143 to 160) [opened]. "At every round, a critic agent
  (which is also an LLM) is prompted to critique the choice of the main agent i.e. it can change some or all the
  genes in the batch" (lines 229 to 231) [opened]. **Where the gain comes:** "Most performance benefits are
  observed in the early stages of experimentation rather than in prolonged rounds" (lines 515 to 516) [opened]. The
  second text [account]: an agent plays a game over a table in which every outcome is known, 20 turns at most (5.2 %
  and 6.9 % of the two spaces); each turn it states a choice with its reason and what it saw the turn before
  (P07-10). With ten known outcomes in the prompt the first guesses are better and no start is poor; "at the
  limit, the models converge to the same" best-so-far value; the per-turn value rises over turns (P07-13). A
  standard optimiser's per-turn value "stays around zero and does not increase", which "may not be indicative"
  since the two balance exploring and using differently; the best-so-far value is the measure for comparing
  (P07-14). Inputs given by name or by structure string perform alike (P07-15).
- In the kit: rounds of variants on a hard place (the record's group 4, point 5), with what earlier rounds showed
  put in the next request, and with examples from earlier jobs in the prompt.
- Law carried: none as a formula. Two measured regularities: the yield of a round falls with the round's number;
  and known cases in the prompt change the start of a search and not its end, within twenty turns.
- Condition carried: a true outcome returned for every item of a batch: in the kit, a check that runs.
- Size carried: the budgets are the field's (20 turns; 5 % to 7 % of a space). For the kit they say where a budget
  of rounds is spent to effect, the first rounds, and nothing about its size.
- Group: 4.
- Competes with, depends on: S5a-53 (the measure of a search against chance); the record's group 4, point 9.
- Opened: ai-biodiscoveryagent `squeezed.txt` lines 138 to 160, 175 to 190, 227 to 231, 513 to 518. The four P07
  entries: account only.

### S5a-32. A search made small: a proposer that ranks, a filter behind it, a cheap look ahead; "done" fixed before the search
- From: B1: A4-021, A4-022, A4-023, A4-024, A4-025, A4-026; `ACC-O4`: O4-3 (plan-segler-mcts lines 9 to 60, 244 to
  290, 735 to 757; plan-retro-star lines 55 to 61, 152 to 174).
- In the field: experts "intuitively rank the most promising transformations highly, and do not even actively
  think about the unreasonable ones"; a proposed step has "no guarantee that it will generalize" (lines 41 to 44)
  [opened]: hence a proposer that ranks and a separate filter. Four phases, repeated: selection, which "balances
  the selection of high-value positions and unexplored positions. If a leaf node is visited for the first time, it
  is directly evaluated by a rollout. If it is visited for the second time, it is expanded"; expansion; rollout,
  in which "actions are sampled from the rollout network recursively, until the state has been deconstructed into
  building blocks or a maximal depth is reached"; update, with "a reward of 1" for solved, "Partial rewards ... if
  some but not all" parts are solved, and -1 for none; "iterated until a time budget or maximal iteration count is
  exceeded" (lines 248 to 269) [opened]. **"Done" is fixed first:** "The building blocks have to be selected before
  the search is started"; 423,731 items; "A researcher may choose different sets ... e.g. first try to find the
  solution ... with molecules on stock in the lab, and afterwards consider additional" ones (lines 281 to 288)
  [opened]. Sizes: a six-step plan in 5.4 s (lines 289 to 290); one search thread, no graphics processor (lines
  740 to 742); in a double-blind test the published plan was preferred in 43.0 % and the program's in 57.0 % of
  128 (p = 0.26), and the program's over the older search in 68.2 % of 129 (lines 750 to 757) [opened]; "almost
  twice as many" solved, "30 times faster" than the older search (A4-022) [account]. Its fault, in the next paper's
  words (O4-3) [account]: each node is the whole set of items still to be made, which "brings the sparsity in the
  variance estimation" and stops the search from using the structure of sub-problems; the rollout is slow and its
  return "could be highly inaccurate"; earlier plans are not reused.
- In the kit: planning a job's cut backwards from the request (the record's group 6 and group 4). As rules: a
  proposer ranks a few candidate cuts; a separate filter throws out those it judges will not work before they
  enter the plan; an unfinished plan is valued by a cheap look ahead; the set of things that count as already
  there (symbols that exist, checks that exist) is fixed before the search, the nearest set tried first and then a
  wider one.
- Law carried: none in numbers; the budget is counted in time or iterations.
- Condition carried: the field's proposer is learned from 12 million recorded steps; the kit has no such record of
  cuts, and a model's request stands in for it. The filter can be a program in the kit (does the named symbol
  exist; does the cut leave a ring).
- Size carried: none for the kit.
- Group: 4; also 6.
- Competes with, depends on: S5a-33 (the form that replaced it); the record's row 11.
- Opened: plan-segler-mcts `squeezed.txt` lines 40 to 47, 244 to 290, 740 to 757. O4-3: account only.

### S5a-36. Several proposers of unlike kinds; agreement as a sign; after the search, too many answers
- From: B3: A5-075, A5-076, A5-077, A5-078, A5-079, A5-080, A5-081, A5-082, A5-083, A5-084, A5-085, A5-086, A5-087,
  A5-088, A5-089, A5-090; C10: A6-019 (plan-askcos lines 151 to 316, 409 to 631; parabricks-bmc-2023 lines 383 to
  388).
- In the field: one or several one-step models propose; "A fast plausibility filter ... removes unlikely
  precursors"; near-identical suggestions are clustered "to return a diverse set" (lines 153 to 161) [opened].
  **Unlike proposers:** four kinds; "Each model may exhibit distinct strengths and failure modes not reflected in
  their quantitative performance on standard benchmark tasks ... when multiple models recommend the same
  precursors, this can be interpreted as a sign of confidence"; they are "queried in sequence and combined results
  are de-duplicated" (lines 243 to 257) [opened]. **Two modes:** in the automatic one searches "can be run for
  thousands of targets through asynchronous requests, albeit at the expense of losing explicit control on the
  direction of expansion" (lines 267 to 271) [opened]; in the interactive one the user decides which node to expand
  and may ban a step from all later searches (A5-077) [account]. The search as built drops the cheap look ahead
  ("we do not use a rollout phase"), scores a step by the proposer's own score times the share of its inputs
  already to be had (1.0 or 0.0 each) plus a term for the less visited, and afterwards "A path enumeration phase
  identifies all synthesis pathways" (lines 574 to 591) [opened]. **After the search:** "a new challenge arises: to
  identify the routes that best satisfy a chemist's goals, not merely to identify any route. It is impractical to
  triage routes manually when the number of suggestions becomes too large"; like plans are grouped; cheap measures
  are computed on all, dear ones "on-request (rather than automatically due to their computational cost)"; "none of
  the aforementioned evaluation criteria is perfect or sufficient on its own"; 200 plans are returned at most by
  default (lines 410 to 438) [opened]. Sizes: a search is held to 5,000 nodes against a catalogue of "a few hundred
  thousand" items (lines 494 to 497) [opened]; published accuracy of one proposer: its first choice right 33 % to
  53 %, one of its first ten 56 % to 85 % (A5-081) [account; the table's rows run together]. A stated trade:
  patterns worked out beforehand and stored, "which speeds up inference at the expense of storage" (lines 601 to
  604) [opened]. Limits [account]: proposers "may recapitulate popular patterns", the free ones can be inventive
  past what is possible; automatic planning fails for some targets "even after these re-runs", and the interactive
  mode is then preferred; "The ideal balance between creativity and conservatism is a matter of personal judgment"
  (A5-085 to A5-087). The service: modules can be switched off; a rebuild into separate services made adding a
  model straightforward (A5-088, A5-089). From another text: combining the calls of several callers "can improve
  accuracy, albeit with a slightly higher type I error" (A6-019) [account].
- In the kit: variants of a place from unlike makers (the record's group 4, point 3), what their agreement is
  worth (point 4), and what to do when several pass (its row 1).
- Law carried: the record's 1 - (1 - q)^M for independent tries. Set against the field's two figures it gives a
  size for dependence [mine]: at q = 0.33 to 0.53, ten independent tries would hold a right one 98 % to 100 % of
  the time; the measured 56 % to 85 % is what about 2 to 2.5 independent tries give (ln(1 - 0.56)/ln(1 - 0.33) =
  2.05; ln(1 - 0.85)/ln(1 - 0.53) = 2.5). Ten candidates of one proposer were worth about two.
- Condition carried: agreement between unlike makers counts where the request fixes one right answer (the record's
  condition). When several pass, choosing among them is a job of its own with the funnel's form: group, measure
  cheaply, measure dearly on request.
- Size carried: about a fifth to a quarter of the nominal number of tries, for one proposer in one field; it is the
  only size for Q9 in this group's accounts, and it is not the kit's. Q9 for the kit is the record's measurement 9.
- Group: 4; also 3.
- Competes with, depends on: the record's row 1; S5a-24; S5a-51 (a second model that filters by score).
- Opened: plan-askcos `squeezed.txt` lines 151 to 166, 240 to 276, 304 to 316, 409 to 438, 493 to 497, 574 to 607.
  The accuracy figures and A5-077, A5-083 to A5-090, A6-019 rest on the account.

---

### S5b-8. Divergences are scored where they occur, not as whole alternatives; what lies close together is grouped by a sweeping window
- From: `ACC-P08` P08-16 (X-074 lines 428 to 477), P08-17 (lines 1206 to 1326), P08-18 (lines 1250 to 1257, 1328 to
  1508), P08-19 (lines 1510 to 1630), P08-20 (lines 1640 to 1695, 1982 to 1984).
- In the field: a small local search space "enables the use of more expensive alignment methods". The usual local
  method lists every whole alternative (h of them) and scores every read against each: creation "approximately
  O(r l_r)", elaboration "O(h max(l_h))", and the bound "comes from stage three, where cost is O(h r l_r max(l_h))"
  [opened; the formula has max(l_h), the sentence after it "min(l_h)"]. The number of alternatives grows with
  variation and with errors: h ~ f_v l_ref + l_ref c epsilon, given "solely as a motivating approximation". The
  rebuilt method tags each k-mer with its position, so that the difference between two paths that share two k-mers is
  read off the path lengths: a substitution or one insertion or deletion in O(n) "for most edits"; only "when two
  edits occur within k positions of each other" a local alignment is run, and only over the stretch that diverges,
  "O(n(d + 1))". The pooled graph of all reads is walked once by a state machine (on the reference; diverged; closed),
  "O(n) runtime cost where n = |V(G)|" against "Omega(h min l_h)" for listing alternatives, and the statistics are
  emitted during the walk, which removes the re-scoring. Conditions: no repeats (the graph has no ring); independent
  paths; overlapping variants force a second walk of shared nodes; a divergence with one loose end is dropped ("We
  concede that this may not be the best approach"). For grouping what was observed: "grouping together alleles by
  start position is not sufficient for correctness"; a join of all against all "would be sufficient for correctness"
  but "would not be performant"; instead each partition is sorted and swept with an open window that takes in what
  overlaps; the sort it needs costs "an unnecessary shuffle". Sizes: orders only. [account, but for the one place]
- In the kit: several places, each with several kept variants (the record's group 4, point 6: M^n whole results from
  n x M writes). A whole alternative is a whole combination of variants; a read is a check; a divergence is one
  place's change against the base. A rule the kit could follow: a variant is checked where it differs, against the
  base, by its own place's checks; a joint check is run only for changes whose reaches lie within one check's reach of
  each other, and over those alone; landed changes are grouped for joint checking by overlap of reach, neither place
  by place only nor all against all.
- Law carried: whole combinations cost h x r x c (h the product of the variants per place, r the checks, c one check)
  against n x M local checks plus one joint check per close pair. "Within k positions" becomes "within one check's
  reach" (a shared test, a shared signature). "No ring" becomes: no ring of dependence among the places (the record's
  section 9, question 5). No counterpart: the position index (the map's edges stand in, the record's lines 906 to
  908); the loose end (a change with nothing on one side, such as a new file).
- Condition carried: met: variants of different places are independent paths when their reaches do not meet (S5b-7).
  Broken: repeats exist in code (look-alike places; the record's E12 and v2's failure mode A12). Not known: the share
  of changes that lie "within k", that is, the share of faults that belong to two places (the record's competition 6).
- Size carried: field: orders, no figures. Kit [mine]: 10 places with 3 kept variants each are 59,049 whole
  combinations against 30 local checks and the joint ones.
- Group: 4 (point 6: kept variants used one swap at a time); also 3 (the fault that belongs to two places).
- Competes with, depends on: the record's competition 6 (batches, pairs, any order): this adds a fourth form, the sweep
  over overlapping reaches, with its own price (an ordering pass). S1-46 (a batch tested as one, a failing test rerun
  against each change); S1-18 (two variants joined by comparing slices).
- Opened: `P\adam-avocado-2015\text.txt` lines 1237 to 1248.

### S5b-20. Many attempts and a selector: with a check that runs the gain goes on; with a vote it stops near nine in ten
- From: `ACC-P12` P12-10 (X-068 lines 296 to 303, 511 to 544, 555 to 586, 623 to 626); `ACC-P13` P13-30 (X-080 line
  584).
- In the field: "There are two common settings: oracle-verified (pass@k) and majority vote (consensus@k) ... if you
  can obtain just one correct answer among k - then it is possible to scale across multiple orders of magnitude.
  Without an oracle verifier, majority voting can be used. Majority voting is simply the consensus response, which
  requires some natural binning of responses. Although oracle verification scales to very large numbers of
  completions, majority voting plateaus more quickly than oracle verification" [opened]. Sizes [opened]: with 32 runs a
  task, "about 20 percentage points of accuracy on both environments"; the model without tools "about a 10 percentage
  point gain (although from a much lower starting accuracy)"; "The biggest gains in accuracy are from 0 to 4 samples,
  but it continues up to 32 samples"; with 945 runs of the small trained model "gains out to 100s of samples, giving a
  final accuracy of 0.89" (0.86 at 32 [account]); the large model with a vote reaches 0.89 and "plateaus at 90%
  accuracy" [account]. Voting "provides more benefit to agents. This is likely due to the fact that environment
  trajectories possess elevated level of stochasticity" [account]. Condition: each environment has fewer than 200
  questions. A second text spends speed on several unlike methods at once: "GPU-acceleration enables researchers to
  rapidly run multiple algorithms for the cost of running a single CPU run. Different variant callers exhibit biases
  ... Combining calls across algorithms can improve accuracy, albeit with a slightly higher type I error"; the two
  rules named for a later comparison are "majority rule versus consensus site calls"; nothing of it is measured there
  [account].
- In the kit: the record's group 4, points 2 and 4: M variants and a selector. A rule the kit could follow: where a
  place has a check that runs, variants are added until one passes; where it has none, variants are put into bins by
  what they do and the largest bin is taken, "unsure" and cut-off left out, and only a handful are made.
- Law carried: with a check, 1 - (1 - q)^M, the record's law. With a vote, accuracy rises to the share of places at
  which the right answer is the most frequent one and no further; the rest are the places where attempts fail alike
  (Q9). What becomes what: a run, a variant; the binning of answers, equal behaviour under tests or equal normalised
  text.
- Condition carried: "natural binning" is broken for code: two right patches differ as text, so a program has to make
  the bins (S1-49 takes the outcomes of tests). Met: variants are cheap where each is one request (group 4, point 1).
  Not known: the ceiling for a kind of place, which is one less the share of places where the most frequent answer is
  wrong.
- Size carried: field: 20 points from 32 runs, most of it by 4; 3 points more from 32 to 945; a ceiling of 0.89 to
  0.90 in both environments. Kit [mine]: were code places to behave alike, a vote beyond about four variants would add
  little and about one place in ten would stay wrong however many were made. It is a thing to measure, not known.
- Group: 4 (points 2 and 4); also 3.
- Competes with, depends on: S1-49 (many sampled attempts, filtered by tests and chosen by agreement: the gain stops
  where the selector can no longer use them); the record's competition 1 (the first to pass or the best at a
  deadline); S5b-21; S5b-22.
- Opened: `P\ai-aviary\text.txt` lines 296 to 303 and 523 to 544.

### S5b-25. Narrowing before the work: a funnel of filters, then a short ranked list walked from the top; precision before recall in what a worker is given
- From: `ACC-P13` P13-2 (X-071 lines 93 to 106, 439 to 491), P13-3 (lines 108 to 117, 182 to 194, 493 to 505, 435 to
  454), P13-33 (X-063 lines 26 to 42, 106 to 124, 178 to 180, 208 to 217); `ACC-P12` P12-4 (X-068 lines 326 to 350,
  1194 to 1227); the leads P12-73 and P12-93, from their source opened here (`B\cognition-swe-grep\swe-grep.txt`).
- In the field: (a) The work list by filters over a computed database: stable or within 10 meV per atom, not known
  from experiment, not in a set mined from "more than 24,000 publications": 432 candidates; stable in air: 146;
  starting materials at hand: 57. The last filter "is done manually in the current version". (b) First proposals by
  likeness: "the cosine similarity between their encoded vectors"; "up to five initial synthesis recipes" for a
  target, "moving down the list of known materials ranked to be most similar"; drawn from 33,343 procedures in 24,304
  publications. 30 of the 36 successes came from these; they "were more likely to succeed when the reference materials
  are highly similar"; yet only 30 % of all recipes gave their target. (c) A proposer as a ranked recommender: "Given
  a molecule object, it will return a sorted list of reaction templates and the probability of each template"; which
  proposer is used changes what is found (55 and 56 of 100, "not a complete overlap"). (d) A question-answering task
  cut into search, "LLM reranking and contextual summarization", an answer "given the top ranked contextual
  summaries", and a declared end; each split has "over 100X the reachable DOIs compared to contained questions". [all
  account] (e) A helper that only retrieves [opened]: "our agent trajectories were often spending >60% of their first
  turn just retrieving context"; "Whereas agentic search can commonly take 10-20 serial turns, we found that we can get
  strong results with only 4 serial turns"; the models "natively issue up to 8 parallel tool calls per turn in a
  maximum of 4 turns (3 turns of exploration and 1 turn for the answer)"; they are scored by "Weighted F1 score of
  files and line ranges vs. the ground truth, aka F-β with β=0.5", because "polluting the context of the main agent
  was more detrimental than leaving some context out, as the agent is typically only a few searches away to recover
  any remaining context"; served at "over 2,800 tokens/second" and "over 650 tokens/second", a vendor's figures for
  its own trained models on special hardware.
- In the kit: locating before writing: from the request to the places, and to what each worker is given. A rule the
  kit could follow: a program's filters first; then a short list ranked by likeness to known cases, walked from the
  top up to a set number; the locating worker makes few turns with many calls each and gives back files and line
  ranges, not prose; what a writer is given is chosen for precision.
- Law carried: turns: locating in t turns of c calls at once stands in for up to t x c turns one after another; by R1
  the window is read again t times, not t x c times. The weighting: F with beta 0.5 counts a wrong inclusion as
  dearer than a miss, on the stated ground that a miss can be recovered by a later search. The ranked walk: up to
  five, ending at the first that passes.
- Condition carried: two conditions pull apart. For what a worker reads, a miss can be recovered only by a worker
  that can search again; a one-request worker cannot, so the helper's ground is broken for the unit of the record's
  group 1 and holds for a worker that loops. For which places have to change, a miss is not safe at all (the record's
  section 9, question 1; S1-11). Likeness holds where like cases exist. Not known: the precision and recall of any
  locator on this repository beyond the ranker measured in S1-31.
- Size carried: field: 432 to 146 to 57; five proposals; 30 of 36 successes from the first stage; 4 turns of 8 calls
  against 10 to 20 turns; over 60 % of a first turn spent retrieving. Kit [mine]: the locating window is read again
  2.5 to 5 times less often at 4 turns than at 10 to 20.
- Group: 4 (the funnel; a proposer that ranks); also 9 (a) and `new: locating`.
- Competes with, depends on: S1-22, S1-23 (narrowing by a model in fixed stages), S1-28, S1-30, S1-31; S1-11 and S1-12
  (every coarser analysis is a superset; each cut trades recall): the clash of aims is in list (d). S5b-9; S5b-26.
- Opened: `B\cognition-swe-grep\swe-grep.txt` lines 39, 63, 72, 76, 82, 83, 109 and 113, by search.

### S5b-26. A loop of two stages with stated thresholds; tries at one target are not independent; one setting shared so that a target's proposals fit one batch
- From: `ACC-P13` P13-1 (X-071 lines 11 to 53, 48 to 122, 338 to 351), P13-4 (lines 440 to 454, 484 to 495), P13-11
  (lines 182 to 186).
- In the field: targets are computed; recipes are proposed from the literature by likeness and run by robots; the
  products are read by models; "When synthesis recipes fail to produce a high target yield, active learning closes the
  loop by proposing improved follow-up recipes". The thresholds [opened]: "If these literature-inspired recipes fail
  to produce >50% yield for their desired targets, the A-Lab continues to experiment using" the active-learning
  algorithm, "until the target is obtained as the majority phase or all synthesis recipes available to the A-Lab are
  exhausted". Sizes: 17 days; 57 targets, each new to the lab; 36 made, 63 %; 353 experiments; 105 of the 353 recipes
  gave their target, "only 30%"; "a rate of >2 additional materials per day". One setting per target: each recipe
  would have its own, but "to maximize the efficiency with which the A-Lab operates, we chose to use one fixed
  temperature for each target ... This allowed all such precursor sets to be batched in a single furnace", the setting
  "calculated by averaging the proposed synthesis temperatures for the top five precursor sets"; four furnaces of up
  to eight samples. A fixed short hold: "many of the samples contain prominent byproducts that likely result from
  incomplete reactions. The A-Lab used a short hold time of 4h during its syntheses, which could be extended". Longer
  or repeated treatment is outside the loop. "we do not observe a clear correlation between decomposition energy and
  whether a material was successfully synthesized". [account, but for the one place]
- In the kit: the record's group 4, point 5 (rounds for a hard place) and group 7, point 3 (where a pass ends). A rule
  the kit could follow: round one is the few nearest known cases at once; a place leaves when a variant passes a
  stated threshold; only the places that failed round one go to the dearer, slower second stage; the loop ends at a
  pass or when the proposals are used up; the variants of one place share one setting where that lets them run as one
  batch.
- Law carried: the record's 1 - (1 - q)^M, set against the field's own counts [mine]: 0.30 a recipe and up to five
  first recipes would give 0.83 were the tries independent; the first stage made 30 of 57, 0.53. Tries at one target
  pass and fail together: the dependence the record names as Q9, seen in another field. The shared setting becomes the
  variants of a place on one prefix (group 4, point 1): the batch is bought by giving each variant a setting that is
  not its own best.
- Condition carried: met: places with tests have a check with a threshold. The field's passing mark is "majority", not
  "pure", and passes carry by-products; the kit's counterpart is the share of passing places that are still wrong
  (Q8's e0). Not known: q by kind of place and how alike tries fail (Q8, Q9).
- Size carried: field: 0.30 a try; 0.53 after the first stage; 0.63 after the second; 6.2 experiments a target [mine];
  32 at once. Kit: the gap between 0.83 and 0.53 is that field's; the kit's own is not known.
- Group: 4 (point 5); also 7 (point 3).
- Competes with, depends on: the record's group 4, point 3 (independence made by other prefixes), against one shared
  prefix for a batch (list d); the record's competition 4; S2-18 (rounds that stop unproductive runs); S5b-27; S5b-30.
- Opened: `P\lab-a-lab\text.txt` lines 115 to 122.

### S5b-27. A shared store of what failed attempts showed on the way: a proposal whose intermediate state is already known is not pursued
- From: `ACC-P13` P13-8 (X-071 lines 196 to 259, 236 to 242, 517 to 556), P13-9 (lines 206 to 210, 244 to 251, 547 to
  553).
- In the field: two premises: reactions "tend to occur between two phases at a time (that is, pairwise)", and
  intermediates that leave little driving force toward the target are avoided. From each run "the algorithm
  determines which pairwise reactions occurred and records them in a database that is referred to throughout all other
  experiments"; later proposals give "priority to sets of precursors containing pairs of phases that are expected to
  form the desired target, while avoiding pairs that form unwanted impurities", ranked by "a maximal thermodynamic
  driving force to form the target". A set is first run low, "to reveal which intermediate phases lead to the
  formation of each impurity", then higher [account]. Pruning [opened]: "This database allows the products of some
  recipes to be inferred, precluding their testing; a recipe that yields an observed set of intermediates (already
  present in the lab's database) need not be pursued at higher temperatures, as the remaining reaction pathway is
  already known ... This can reduce the search space of possible synthesis recipes by up to 80% when many precursor
  sets react to form the same intermediates"; "the algorithm checks whether the low-temperature ... intermediates
  obtained from a given precursor set differ from those obtained with previous (unsuccessful) recipes. If not, then no
  further experiments are proposed for that set of precursors". Sizes: 88 distinct pairwise reactions recorded; routes
  bettered for nine targets, six of them from nothing; in one case a route leaving 77 meV per atom of driving force in
  place of 8, "an approximately 70% increase in the yield" [account].
- In the kit: a ledger of what failed attempts showed on the way, shared by all places of a job. A rule the kit could
  follow: each attempt's intermediate state (the text after its first step; its first failing check) is recorded with
  its outcome; a later attempt that arrives at an equal state is stopped; new variants are drawn to avoid the recorded
  step that led to the failure.
- Law carried: if the outcome from a state depends on the state alone, an attempt that arrives at a state already
  seen adds nothing; the tries needed are bounded by the number of distinct intermediate states, not of proposals; the
  saving is 1 - (distinct states)/(proposals). The premise is the sufficiency of the record's group 8, point 1.
- Condition carried: broken in part: from one state a model does not always go the same way, so "the remaining
  reaction pathway is already known" holds for what a program does from that state (a check) and not for a model's
  continuation (the record's group 3, point 4, counts on a second try from a fresh start). Met: equality of state is
  exact for text (a hash, S5b-13). Not known: how often different variants of a place arrive at equal intermediate
  texts.
- Size carried: field: up to 80 % of the search space; 88 recorded steps from 353 experiments. Kit: none computable.
- Group: 4 (point 5); also `new: invalidation and reuse`.
- Competes with, depends on: S5b-13 (the same broken premise); the record's group 3, point 7 (a kind of fault seen
  once is written into every later look); S1-34 (stop where a redone thing comes out the same); S2-16; S2-18.
- Opened: `P\lab-a-lab\text.txt` lines 204 to 210, 244 to 249 and 547 to 554.

### S5b-30. The next trial chosen from all results so far, against a campaign fixed beforehand; a person as the measuring station
- From: `ACC-P13` P13-17 (X-070 lines 63 to 94, 268 to 281, 364 to 373, 598 to 601), P13-18 (lines 218 to 231, 377 to
  409, 523 to 530, 584 to 588), P13-19 (lines 233 to 245), P13-21 (lines 283 to 373, 462 to 477, 301 to 307, 445 to
  451), P13-22 (lines 482 to 501).
- In the field: "in combinatorial chemistry, experimental campaigns are designed prior to starting the
  experimentation process, whereas the proposed approach has campaigns that adapt at every closed-loop iteration"; the
  planner refines a model with each measurement. Against grids: "parameters evaluated from a grid are correlated,
  which might result in the omission of important features. In addition, grid search based methods require a
  substantial number of evaluations". Sizes: 25 experiments a session; in a search over five parameters 6.809 against
  a target of 7.0 by experiment 10 and 7.001 at experiment 17; in another the target "Within only nine experiments";
  100 experiments in a case of six parameters. Strategies were compared on an emulator of the experiment, a model
  fitted to its data, "averaged over 200 independent executions": the two-stage grid "is outperformed by the random
  search strategy, which can be attributed to the high-dimensional nature of the search space"; one learned planner
  "displays a comparable performance" to random; two do "significantly better". The planner's two modes show in the
  distances between the points it picks (near: use what is known; far: explore). Results are worked up while the run
  goes on. A person can be the measuring station: "A five-star rating system is used as feedback"; with four people
  rating, "we did not observe a strong preference for certain recipes ... The outcome might reflect the subjective
  nature of the objective function". Law: none stated as a formula. [account]
- In the kit: how the variants of a hard place are chosen: all at once from a fixed list, or one after another, each
  from what the earlier ones showed. A rule the kit could follow: for a place that failed its first round, the next
  variant is chosen from all results so far.
- Law carried: none as a formula. In time: choosing one after another takes M times one write and check (Q13); a
  batch of M takes one. The record's rounds (group 4, point 5) lie between. What becomes what: an experiment, a
  variant with its check result; a grid, a fixed list of approaches. No counterpart: the continuous space of settings
  on which the field's planners fit a surface; the variants of a place are not points on such a scale, so the planners
  themselves do not carry, only the trade between batch and sequence.
- Condition carried: broken: a numeric merit over a continuous space. Met: results arrive one by one and a program can
  read them. The person as judge: the loop ran and did not settle when the judges differed, a second case for the
  record's "work whose worth is judgment has no selector" (lines 603 to 605).
- Size carried: field: targets met at trial 9 and 17 of 25; the grid below random over 200 emulated runs in six
  dimensions. Kit: none computable.
- Group: 4 (points 5 and 2); also new: when the plan is made.
- Competes with, depends on: S2-17 (a deciding process apart from the running, choosing the next test from all results
  so far, under a budget); S2-18; S2-25 (a plan fixed before the run, a greedy queue, or assignment that follows what
  the run measures); the record's group 4, point 2 (M at once); S5b-26; S5b-33 (the emulator as a way of measuring).
- Opened: account only.

---

### S5b-32. A backward search that stops at a fixed set of things that count as done: a first answer early, the full search later; its score is not a measure of quality
- From: `ACC-P13` P13-32 (X-063 lines 15 to 19, 94 to 111, 58 to 65), P13-34 (lines 63 to 68, 120 to 136, 166 to 172,
  197 to 208), P13-37 (lines 138 to 149), P13-38 (lines 161 to 170, 275 to 277), P13-39 (lines 197 to 237, 287 to
  288).
- In the field: "a Monte Carlo tree search that recursively breaks down a molecule to purchasable precursors ...
  guided by an artificial neural network policy that suggests possible precursors by utilizing a library of known
  reaction templates". A node is "a set of molecules that can or cannot be broken down further"; a leaf is chosen
  "using upper confidence bound statistics" and expanded from the ranked proposals, "until a terminal state has been
  reached, i.e., a precursor that is purchasable has been found, or the tree has reached a maximum depth"; then the
  score goes back up to the root. It ends "after a fixed number of iterations or a time-limit". Unlike its forerunner
  (S5a's B1) it has no fast filter and one proposer for both phases. The stop set is an abstraction: "a list of
  purchasable compounds, but could also be an abstract collection based on some rules"; it is held in memory, in a
  database, or as a rule. What bounds the result: "route finding capability depends on the stock"; "The other factor
  ... is the template library"; and how hard the target is [account]. One search is serial: "We have not attempted to
  parallelize the code, as the serial execution time is sufficient for our purposes ... For the prediction of multiple
  compounds at the same time, the code can of course be embarrassingly parallelized"; the dear calls are the network
  and the resolving of a template [opened]. The score "reflects the fraction of solved precursors and the number of
  reactions"; it "was designed to support the tree search and is rather indiscriminate with regard to the quality of
  the route" [account]. Sizes: "a solution in less than 10 s and ... a complete search in less than 1 min"; over 100
  targets a first solution after 7.1 s on average and the whole search after 38.7 s [opened; the table's second column
  is shifted in the plain copy]; a stop set of 17,422,831 items; 55 of 100 solved; one more supplier's items gave
  "routes for an additional 10 compounds"; a solved route scores "close to 1.0", an unsolved one "typically less than
  0.8" [account].
- In the kit: planning a job backwards, from the request down to pieces that count as done: places one request can be
  trusted to write, or that a program can make. A rule the kit could follow: the search for a plan gives its first
  whole plan as soon as it has one and goes on only while budget is left; "counts as done" is a set fixed before the
  search and asked through one question; one job's planning runs serially and the planning of many jobs or areas side
  by side; the search's own score orders nodes and is not used as a check of the plan.
- Law carried: the stop set is the terminal test; the budget is in iterations or time; the choice of leaf is by an
  upper confidence rule (no formula is in the text). The first answer comes at 7.1 of 38.7 s, 18 % of the search
  [mine]. A larger stop set raises the share solved (10 more of 100); in the kit the stop set grows with what one
  request can be trusted to write (Q8 by kind of place) and with what programs can make.
- Condition carried: met only after Q8 is measured: before that, which kinds of place count as done is a guess.
  Broken: the field's steps come from a library of known steps; the ways of cutting a coding job are not such a list
  (S1-24's rule table is the nearest thing). The field's limit on its score carries whole.
- Size carried: field: as above. Kit: none computable.
- Group: 4 (a search made small by a proposer that ranks); also 6 (what counts as done is fixed before the search).
- Competes with, depends on: S5a's B1 to B3 (the search with a filter and a look ahead, which this tool leaves out);
  S1-7 (parallelism at the outermost independent level); S1-42; S2-41 (a plan made by levels); the record's
  competition 11 (who draws the borders); S5b-25; S5b-33 (the two tools' overlap).
- Opened: `P\plan-aizynthfinder\text.txt` lines 138 to 149 and 251 to 281.

### S6a-18. The cycle: change in one zone, test in the other against a target that is not used up, most winners go round again
- From: `FIELD-GENETICS.md` B2 item 1 and item 3 (zone traffic), B3 item 3, B10 item 1 (recycling) (A1-015, A1-018,
  A1-033, A1-093); `ora-germinal-centre-A` lines 24 to 41, 187 to 190; `immune-kaiser-bcells` lines 17 to 18, 40;
  `arxiv-qbio-0611046-gc-selection` lines 220 to 268.
- In the field: two zones. In one the cells divide and their receptor genes are changed at a high rate; in the
  other they "have mostly left the cell cycle" and are tested against the target on display (review, lines 27 to
  34). "GC B cells undergo repeated rounds of mutation and selection, through a process of cyclic reentry" (lines
  36 to 37); many die and are cleared (lines 33 to 34) [opened]. The target is held and not used up: the presenting
  cells cannot engulf what they bind, so it "remain[s] on the surface" (B-cells page, line 17), and "The FDCs
  display the same antigens that activated the original B-lymphocyte"; good binders "are selected to survive", the
  others "undergo apoptosis" (line 40) [opened]. Sizes: "up to 50% of GC B cells move from the DZ to the LZ every
  4-6 hours", so the time between a change and its test "is probably very short" (review, lines 188 to 190)
  [opened]. Settings of the simulation (lines 220 to 268) [opened]: one division per 6 hours; a non-silent change
  "with probability 0.5" per division, one step at a time, "wider jumps are excluded"; a testing cell has "a
  lifetime of 10 hours ... within which they need to receive a rescue signal to avoid death"; a bound cell stays
  bound two hours; a selected cell takes 7 hours and then goes round again "with probability 0.8" or leaves as
  output "with probability 0.2", the same whatever its quality (the data "can be reproduced by assuming that this
  probability does not depend on receptor quality"). Law: no formula for the cycle; it is the frame of S6a-19 to
  S6a-25. Condition: a target on display and not consumed; a death path for the unselected; many rounds; a way
  out for output.
- In the kit: rounds for a hard place: near variants of the passing ones are made; each is tested against a check
  that exists before them and that they do not change; most that pass go round again and a share leaves as
  output. The record has the frame as group 4, point 5.
- Law carried [mine]: with a share x of the passing variants leaving per round and 1 − x going round, a passing
  line stays 1/x rounds on average: 5 at the field's 0.2. The record's "keeps the first attempt that passes" is
  x = 1. A change is tested within one round of being made (4 to 6 hours in a reaction of about three weeks): the
  counterpart is that no variant is changed twice between two tests. No counterpart: death as the default costs
  the cell a cell; in the kit a failed variant has cost its tokens once and is dropped by a program.
- Condition carried: a check that exists before the variants and that they cannot fit themselves to (the record's
  group 3, point 3): a choice, and the problem's where no check can be written. That the exit does not depend on
  quality is a setting of the model, not a finding about cells.
- Size carried: 0.8 and 0.2; five rounds; a test within one round. What x does to the faults found later in the
  kit's output is not known (Q8).
- Group: 4 (point 5).
- Competes with, depends on: the first that passes is kept (the record's section 5, row 1); list (d), row 5.
- Opened: `ora-germinal-centre-A` lines 24 to 205; `immune-kaiser-bcells` lines 11 to 40;
  `arxiv-qbio-0611046-gc-selection` lines 220 to 268.

### S6a-19. The reward is graded: a better passer gets more descendants, and the weaker passers are not removed
- From: `FIELD-GENETICS.md` B2 item 2, item 3 (seeding; binding strength rises) and item 4 (permissiveness)
  (A1-016, A1-017, A1-022, A1-023); `ora-germinal-centre-A` lines 74 to 95, 101 to 102, 123 to 150.
- In the field [opened]: cells compete "for T cell help based upon the amounts of antigen that they are able to
  gather"; a better receptor presents more and wins more of "a limiting number of" helpers (lines 124 to 128).
  Law: "the quality and/or quantity of T cell help received ... directly influences their subsequent proliferation
  rates, the rate at which they accrue somatic mutations, and the number of divisions that they will go through
  during their next DZ cycle. While the average number of divisions ... was calculated as being 3, anywhere between
  1 and 6 cycles was deemed possible" (lines 139 to 143). The reviewers: "pathways that preferentially expand high
  affinity cells without their directly repressing lower affinity cells might seem better suited when diversity
  generation is needed" (lines 149 to 150). Sizes: a centre is seeded by "50-200 clones" and "the threshold
  affinity requirement is very low" (lines 101 to 102); the mean binding strength rose between day 8 and day 16,
  and "this did not occur at the expense of retaining low or moderate affinity cells, and it did not cause a
  narrowing of clonal diversity"; "order of magnitude affinity differences" stayed even among close relatives
  (lines 88 to 93); one change was "enriched 20-fold" among cells just selected (lines 133 to 136). The low bar is
  on purpose: centres "should be relatively permissive ... so as to not severely restrict the pool of somatic
  variants from which more complex antibodies can develop" (lines 74 to 76), and the kept variety gives "pools
  ... from which recall or maturation towards similar but different antigens can occur" (lines 77 to 79).
- In the kit: the number of near variants a passing variant gets in the next round follows its score; a variant
  above a low bar stays in the pool whatever the others score.
- Law carried [mine]: descendants per selected variant = 2^d, d from 1 to 6 by its score and 3 on average: 2 to
  64, with 8 on average; the best gets 32 times the least. The share of the next round a variant holds is its 2^d
  over the sum. Nothing is taken from the weak directly; they shrink as a share. In the kit's quantities d is the
  number of doublings of a variant's budget of near variants, and the score is the count of checks passed (the
  record's 4.1, B2). No counterpart: a variant's own rate of change rising with its score.
- Condition carried: needs a score with more than two values; a check that only passes or fails gives d one
  value and the law falls back to S6a-18. Whether a place's checks can be graded is the problem's for some places
  and a choice for others.
- Size carried: 1 to 6 doublings; a low bar; 50 to 200 founders a pool. For the record's small numbers of variants
  (2 to 9 a place) six doublings exceed the pool: the range that fits is 1 to about 3 [mine].
- Group: 4 (points 5 and 7).
- Competes with, depends on: winners expanded and losers dropped (v2's lane 3); the allocation law of the record's
  group 4, point 7 (that one spreads attempts over places; this one over the variants of one place); S6a-21.
- Opened: `ora-germinal-centre-A` lines 24 to 205.

### S6a-20. Islands: pools kept apart take different courses from like starts
- From: `FIELD-GENETICS.md` B2 item 3 (take-over), item 4 (islands) and item 7 (A1-020, A1-024, A1-029);
  `ora-germinal-centre-A` lines 26 to 27, 96 to 121, 151 to 168.
- In the field [opened]: "individual lymphoid organs can contain a few or dozens of these isolated B cell
  clusters" (lines 26 to 27); "Little clonal exchange occurs between GCs" (line 96); "The physical separation of
  individual GCs most likely contributes to the overall diversity of the response by supporting 'islands' of
  clonal evolution" (lines 155 to 156). Their courses differ: "some foci becoming dominated by single clones while
  others remained highly diverse" (lines 104 to 105); where one clone took over it could be fast, ">50% clonally
  dominated by 9 days ... and >80% by day 11" (lines 106 to 107). Chance has a part: "affinity alone was not
  sufficient to cause clonal bursts because identical clones that carried the same affinity conferring mutations
  were also found in non-bursting GCs from the same lymph nodes" (lines 110 to 112). Later the pools meet through
  their product: antibody from one centre "can travel via circulation to reach other GCs" and changes their
  selection (lines 158 to 168); how many output cells one centre makes "is not yet known" (lines 163 to 164). Law:
  none as a formula. Sizes: as quoted; 50 to 200 founders each.
- In the kit: several pools of variants for one place, none seeing the others during the rounds; late, the
  product of one is used as a harder test or as a start in the others.
- Law carried [mine]: with K pools from like starts the outcome is a draw per pool: some settle on one line, some
  stay mixed, and the same variant wins in one pool and not in another. The spread across pools is then itself a
  reading of how much of an outcome is chance: it is the record's Q9 (how alike attempts fail) seen from outside.
  The text gives no formula.
- Condition carried: separation is a choice in the kit (other prefixes, other models; the record's group 4,
  point 3). Whether pools of one model differ at all is Q9, not known.
- Size carried: a few to dozens of pools; 50 to 200 founders; take-over in 9 to 11 days of a reaction of about
  21. For the kit nothing can be computed before Q9.
- Group: 4 (points 3 and 5).
- Competes with, depends on: one pool with every variant before one selector; S6a-23.
- Opened: `ora-germinal-centre-A` lines 24 to 205.

### S6a-24. Pressures that do not select: a scarce place at the test, a target that runs down, the product hiding the target
- From: `FIELD-GENETICS.md` B10 items 2, 3, 4 and 9 (A1-095, A1-096, A1-097, A1-102);
  `arxiv-qbio-0611046-gc-selection` lines 386 to 429, 462 to 565, 625 to 635.
- In the field (the simulation) [opened]: (1) Few places at the display: within the measured range of site
  numbers (48 to 144, line 398) the output is "less than 50% high affinity output cells", "rather low compared to
  other selection mechanisms ... and not robust to changes in the number of accessible sites" (lines 396 to 401).
  (2) A target that is used up: the pressure does rise as it runs out, but "the initial abundance of antigen and
  the inferred low selection pressure ... results in the production of a large number of low affinity output cells
  before antigen consumption can increase the selection pressure" (lines 488 to 491); above 80 portions per site
  consumption never bites, and with less "the GC reaction declines early, before high affinity clones are found"
  (lines 492 to 496); it "does not improve affinity maturation over site competition alone" (lines 519 to 520).
  (3) The product masks the target: the pressure rises early (with 40 portions per site "only 25% of the antigen
  is used ... but free antigen is kept in the limiting regime throughout", lines 545 to 548); "A small
  improvement" (line 541), few output cells, and "not robust to a substantial (10-fold) decrease in the antibody
  production rate, which is more realistic than the rate assumed" (lines 563 to 565; the rate assumed was 100 a
  second per output cell, against a measured most of 2,000 outside the centre, lines 532 to 539). Time course:
  with the rule of S6a-22 the share of good cells rises early; with consumption it rises late (the caption of
  Figure 3, lines 502 to 510). Law: a pressure that comes from a resource running down arrives after the poor
  output has left.
- In the kit: three ways of making a round hard that the field's model found weak: check slots fewer than
  candidates; a budget that shrinks as the job goes on; landed results making the test harder for what follows.
- Law carried [mine]: where output leaves from the first round on (S6a-18), a pressure that grows with time acts
  on the late output only, and the early output has the quality of no selection. The counterpart of (2) is a token
  budget per place that tightens as the window is used; of (1), scarce check slots; of (3), the record's group 3,
  point 7 (a fault seen once is written into every later look), which in the field's model helped a little and
  hung on a rate ten times the realistic one.
- Condition carried: all three are settings of a model with a smooth landscape; none is measured for code.
- Size carried: under 50 % good output for (1), against 60 to 70 % for S6a-22 and S6a-23, in the model. Not
  computable for the kit.
- Group: 4 (touches 3).
- Competes with, depends on: S6a-22, S6a-23; list (d), row 6.
- Opened: `arxiv-qbio-0611046-gc-selection` lines 386 to 607 and 621 to 682.

### S6a-25. Hard targets need several steps through passing intermediates; the disqualified are kept inert
- From: `FIELD-GENETICS.md` B2 item 3 (single-substitution gains; hard targets), item 4 (burst mode) and item 5
  (A1-019, A1-021, A1-027, A1-028); `ora-germinal-centre-A` lines 47 to 76, 118 to 121, 264 to 285.
- In the field [opened]: in the simple test systems "relatively large affinity increases (1-2 log) are conferred
  via just single amino acid substitutions" (lines 49 to 50), and the best variants quickly replace their
  neighbours (lines 47 to 48). Real targets are often not so: cells need "to pass through multiple low or moderate
  affinity intermediate steps en route" (line 60); one protective antibody "needed to accumulate a minimum of
  seven specific mutations in two regions", from a founder whose binding was "below detection" (lines 65 to 68);
  others need "very large numbers" (lines 72 to 73). Hence the low bar of S6a-19 (lines 74 to 76). An idea, not a
  finding: "whether bursting involves a period of clonal expansion without additional somatic hypermutation is an
  appealing idea ... as this might provide a means for increasing a population prior to risking changing the
  specificity further" (lines 118 to 120). The disqualified are kept: cells that bind the body's own material
  stay in the pool switched off and can be "redeem[ed]" by changes away from that binding (lines 266 to 274);
  "about 5%" of human B cells carry one such element (lines 276 to 278); "the majority of unmutated germline
  ancestors" of the hardest-won antibodies are of this kind (lines 282 to 283). Law: none as a formula.
- In the kit: a place whose right form needs several changes that pass the full check only together; and variants
  that fail one disqualifying check.
- Law carried [mine]: if the right form is s changes away and only the whole passes, a selector that keeps
  passers only cannot climb: every intermediate fails. The field's device is a bar low enough for intermediates
  together with S6a-19's graded reward; it needs a check that scores partial progress. At the model's rate of
  S6a-18 (a change with chance 0.5 per division and 3 divisions a round, about 1.5 changes a round) seven
  specific changes take five rounds at the very least; about 9 changes are seen in output cells [account, B10
  item 1]. The idea of the burst reads: copy a winner several times before any copy is changed. The kept
  disqualified read: a variant that fails one disqualifying check is kept, inert, as a start for further change.
- Condition carried: a graded check, as in S6a-19. That the intermediates on the way to a right form score above
  the bar is the smooth-landscape assumption again; not known for code.
- Size carried: one step where it is easy (10 to 100 times better at once); seven or more where it is hard; 5 %
  of the pool held inert.
- Group: 4 (touches 7: the held place).
- Competes with, depends on: selection by pass or fail (the record's group 4, point 4); the record's "winners
  never written over" (its A1) agrees with the idea of the burst.
- Opened: `ora-germinal-centre-A` lines 24 to 205 and 262 to 286.

### S6a-27. A wide standing set, a start only on several independent signals, and a faster second answer
- From: `FIELD-GENETICS.md` B3 items 1, 2, 4 and 5 (A1-031, A1-032, A1-034, A1-035); `ACC-P01-genetics.md` P01-18,
  P01-19, P01-20, P01-22; `immune-kaiser-bcells` lines 11 to 22; `immune-kaiser-memory` lines 4 to 14;
  `immune-kaiser-t4` lines 35 to 40, 76, 91 to 93.
- In the field: (i) The standing set: "the body produces 10^7 or more distinct clones of B-lymphocytes ... there is
  bound to be at least one that has an epitope-binding site able to fit, at least to some degree, any antigen";
  each cell carries "over 100,000 identical molecules" of its one receptor (B-cells page, lines 11 to 12)
  [opened]. Search is by brief contact: unactivated helper cells bind presenting cells "transiently", which
  "allows time ... to sample large numbers" of displayed targets, and those not activated "exit the lymph node ...
  and eventually re-enter the bloodstream" (T4 page, lines 36, 39) [account]. (ii) The start: "The first signal
  ... occurs when BCRs ... bind epitopes ... A second signal is also needed", given by a mark that another system
  has put on the target (B-cells page, line 20) [opened]; and for most targets the cell "must interact with
  effector T4-lymphocytes" (line 15) [opened], which were themselves started separately, by three signals in order
  from one kind of presenting cell: recognition, a second signal "that promotes survival", then signalling
  molecules that drive growth (T4 page, line 39) [account]; other presenting cells "do not activate naive" cells
  (line 76) [account]. (iii) Growth: "a clone of thousands of identical T4-lymphocytes after several days", kept in
  the node until they have matured (T4 page, lines 39 to 40) [account]. (iv) The second answer: "The primary
  response to a new antigen generally peaks at 5-10 days ... the secondary anamnestic response peaks in only 1-3
  days", with more product for longer (memory page, lines 5 to 9) [opened]; memory cells of both kinds come from
  the same activation (T4 page, lines 40, 93) [account]. Limits [opened]: for targets that need no helper "there
  is usually no anamnestic response" (line 12); "Memory is better in preventing systemic infections than ...
  mucosal infections because infections limited to the mucous membranes generally do not provide enough time"
  (line 14). Law: a conjunction of signals from separate sources; no formula.
- In the kit: (i) is the record's group 4, with its finding that the width answers a very small chance per try.
  (ii) The costly growth of a line of work starts only when two signals from separate systems agree and a
  coordinator that was itself started independently on the same target confirms. (iv) A remembered answer to a
  kind of place met before.
- Law carried [mine]: (ii) if the signals err independently with chances f1, f2 and f3, a false start has the
  chance f1 x f2 x f3. The field makes them independent by taking each from another system (the cell's own
  receptor, a mark put on by a second system, a helper started by a third kind of cell): this is the record's
  table of independence (group 3, point 3) with a fixed order. (iv) The second answer peaks at 1 to 3 days
  against 5 to 10: between 1.7 and 10 times sooner, about 4 at the middles. It pays only where the event lasts
  longer than the stored cells need to grow.
- Condition carried: independence of the signals: a choice for signals made by programs, and Q9 for signals from
  one model. For memory: a job long enough for the memory to be loaded and adapted; a job over in minutes is the
  field's failing case. The record's group 4, point 9 holds the opposite risk (the remembered answer holding back
  the fresh one).
- Size carried: two signals and a confirmation; three signals for the confirmer; thousands of copies after
  several days; a second answer about 4 times sooner. The standing set's 10^7 is not needed where the chance per
  try is large [record].
- Group: 4 (touches 3, point 3, and 4, point 9).
- Competes with, depends on: excess starts as the routine (the record's group 4) against a start held until
  signals agree; list (d), row 11.
- Opened: `immune-kaiser-bcells` lines 11 to 40; `immune-kaiser-memory` lines 4 to 14; the T4 page by the account
  only.

### S8a-15. Which of two neighbours goes: the one whose flow has fallen against the other's; its material moves into the one that stays
- From: `ACC-P35`: P35-59 (lines 101 to 134, 1806 to 1809), P35-60 (lines 136 to 145, 501 to 505), P35-62 (lines 161
  to 180, 499 to 526), P35-64 (lines 182 to 200, 489 to 497, 599 to 610, 628 to 1073). `ACC-P36`: P36-41 (lines 109
  to 118), P36-43 (lines 141 to 196), P36-44 (lines 195 to 196, 389 to 390), P36-45 (lines 198 to 204), P36-46
  (lines 206 to 221), P36-47 (lines 223 to 240), P36-48 (lines 249 to 274), P36-49 (lines 276 to 280), P36-51 (lines
  325 to 334, 367 to 374), P36-52 (lines 336 to 383).
- In the field: removal starts with "a blood flow-driven selection of the regressing vascular branch" (P35-60).
  **Law of selection:** "it is not the magnitude but the gradients of blood flow that rule"; the threshold "seems
  variable and depends on relative levels on juxtaposed vessel segments" (P35-62). Sizes: in two computed events
  the removed vessel stood at 0.55 +/- 0.05 and 0.18 +/- 0.02 where the neighbour that stayed stood at 1 +/- 0.2
  and 1; removed vessels of another tissue at 0 to 1 and about 0 (`capillary-pruning-2020` Table 1, lines 385 to
  419) [opened; the rows opened do not show the unit, which the account gives as dyn/cm2]. **Order in time:** the
  two branches start with equal diameter and unequal flow; "a decrease in blood flow occurred before vessel
  stenosis in the pruned segment"; the difference grows "until there was no blood perfusion" (P36-48); flow
  "decreased irreversibly prior to the onset of regression" (P35-62). **What becomes of the loser:** its cells
  "migrate intraluminally from the regressing segment to the higher-flow adjacent vessel" and join it (P35-60);
  "95% of vessel pruning events in the mouse retina were not related to EC apoptosis but through EC rearrangement"
  (P36-43); death "is not essential to vessel pruning and cannot trigger" it (P36-45). Steps: "initial selection,
  stenosis, retraction and resolution" (P36-43), in one of two orders by whether the branch still carries flow
  (P36-46); the cells turn toward the vessel that stays, and show no direction in the one that goes (P36-49). Where:
  a rung "between two parallel primary vessels (H-type)" or one side of "a small local loop (O-type)"; the longer
  segment tends to go (P36-43, P36-44). Time: about 24 h for a segment; removed segments do not pile up (P35-60);
  events "in hours to a few days" (P35-59). Tests by intervention: flow kept through a segment "prevents" its
  removal; flow slowed everywhere blocks removal, which "recovers ... after drug withdrawal"; lower flow also
  leaves "an oversimplified" network (P36-48). The cells read the course in time and the slope in space of the
  signal, "not only its size" (P35-64). Gates: cover by neighbouring cells closes "a plasticity window", and
  without it there is "excessive vessel pruning" (P36-47); a factor made "at newly formed branch points" whose loss
  gives "excessive vessel pruning" (P36-51); a signal that sets "the sensitivity of ECs to shear stress", whose loss
  removes vessels at low flow (P36-52). A whole passing network goes another way: one death blocks the vessel and
  the standstill kills the rest (P36-41) [account]. Conditions: mouse retina and zebrafish; most values are
  computed, on assumed inlet pressures.
- In the kit: two parallel paths on the same places: two units over one set of leaves, two attempts at one place, a
  second start beside the first. As rules: the one whose use has fallen against its neighbour's is removed; what it
  holds goes to the one that stays; a new path is spared the test for a time.
- Law carried: the choice is by the ratio u_a / u_b of two neighbours, not by a level: remove a when the ratio has
  stayed below a threshold; the fall comes first and the removal follows it [mine: the field's rule with flow as
  use]. The loser's material is moved, not dropped and not kept apart. The two gates carry as settings: a time of
  grace at a new branching; a mark of maturity after which a path is no longer tested.
- Condition carried: flow while the test runs. Two paths side by side on the same leaves: a second start (the
  record's group 2) or variants (group 4) give that. Moving the loser's material breaks a condition of the record's
  groups 3 and 4: variants and looks that have not seen one another (list d, 3).
- Size carried: a ratio of 0.18 to 0.55 at removal, from two events; about a day for a removal; 95 % of removals by
  moving. A threshold for the kit has to be measured: the use of parallel paths before one stalls (list e, 7).
- Group: 4 (touches 2).
- Competes with, depends on: the record's group 4, point 6 (losers kept as spares), group 3, point 4 (discard and
  make again), group 2, point 4 (the lap rule: the first to pass is kept and the other cleared) and section 5, row
  1; S8a-14; S8a-16.
- Opened: `tree\vessels\capillary-pruning-2020\text.txt` lines 340 to 489.

### S8b-33. When the need changes: count, add a fixed step, discount, and grow less the more is already held
- From: A9-125 (IR-H, count and discount), A9-126 (IR-H, forgetting), A9-127 (IR-H, when memory pays), A9-128
  (IR-H, locality), A9-139 (IM11).
- In the field: (a model, fitted in one place to data) "each pathogen encounter leads to a fixed increment" of
  the matching cells; the counts start from pseudo-counts that stand for the inherited expectation
  (`mayer2019-pnas` lines 240 to 246) [opened]. **Law:** the growth on a hit is not a constant factor; it is
  (1 + kappa/coverage^(1+alpha))^(1/(1+alpha)) (equation 9, lines 319 to 327) [opened]: on a first meeting
  (1 + 1/theta)^(1/(1+alpha)), observed as 100 to 1,000 times, which implies a sparseness theta of 10^-6 to
  10^-4 and "from ... 0.1 to 1,000" targets present at a time (lines 329 to 334) [opened]; it fits booster data,
  "the larger boosting at small prevaccination titers and ... no increase for large titers, while the
  proportional model predicts constant boosting" (lines 346 to 348) [opened]. Growth by a constant factor (30
  times) "quickly leads to very suboptimal repertoire compositions" as the recurrent takes the store over, and
  "this suboptimality persists, even if ... some global regulation caps" it; "negative feedback ... is very
  important", while "the precise levels of updating do not need to be finely tuned" (lines 387 to 393) [opened].
  **Forgetting:** the discount time is tau_mem = tau_c |theta|/(|n| - 1), the environment's own time scale times
  the prior over what has been counted: "memory should be discounted more quickly when the immune system has
  gathered more information"; at a high rate of meetings tau_mem = tau_c |theta|/lambda (lines 294 to 309)
  [opened]; it "does not matter at young age" and "need not be finely tuned" (lines 393 to 395) [opened].
  **Locality:** changing only the types that match the met target above a threshold "provides protection that
  comes within 1% of the cost achievable by the best global update"; the best update depletes the near
  neighbours of a strengthened type, less so if the need is expected to be smooth (lines 407 to 424) [opened].
  **When it pays:** the environment "must be effectively sparse to be learnable"; "having encountered
  circulating pathogens only once on average can reduce the overall cost of infections by half" (lines 430 to
  435) [opened]. A first response peaks in 5 to 10 days, a second in 1 to 3 (A9-139, round 2) [account].
  Conditions: the environment does not react to the store; updates are instant.
- In the kit: what is remembered from job to job (the record's group 4, point 9). As a rule: a recurrence of a
  kind adds a fixed step to its entry and never multiplies it; the entry is discounted on a time set by how
  fast the code under it changes, and faster the more cases have been gathered; an update touches only entries
  that match the case above a threshold, and thins their near neighbours; a cap on the largest entry is not a
  substitute for the falling step.
- Law carried: fold change on a hit = (1 + kappa/c^(1+alpha))^(1/(1+alpha)), c what the entry already covers;
  discount time = (time over which the area's code changes) x prior/(count - 1).
- Condition carried: few kinds present at a time: not known; it is the share of a job's places and faults that
  are of a kind met before. An environment that does not react to the store: met (the code does not change to
  escape the kit).
- Size carried: for illustration [mine], alpha = 1 and a first hit worth 100 times: the second hit is worth
  1.41 times, the third 1.22. The field's gain from one meeting per kind present: half the cost.
- Group: 4 (point 9) (touches 9 (b))
- Competes with, depends on: S8b-36 (what a remembered entry does to a fresh one); S8b-24 (the standing entry as
  a rate); S8b-18 (how many lessons one read-out holds).
- Opened: `mayer2019-pnas` lines 236 to 246, 292 to 350, 366 to 437.

### S8b-35. Dominance: the one that starts first wins, and it starves the rest through the target they share
- From: A9-114 (IR-D, who starts first), A9-115 (IR-D, Nowak's law), A9-116 (IR-D, the share that dominates),
  A9-117 (IR-D, what cannot be said).
- In the field: "the dominant CTL clones began their numerical expansion earlier than subordinate clones. CTL
  clones double every six to eight hours; thus a one-day advance in clonal activation causes an 8- to 16-fold
  difference"; the winners "were not particularly frequent" beforehand and did not divide faster
  (`frank2002-book` lines 3303 to 3314) [opened]. The losers are not attacked: the fast response "suppressed the
  viral load quickly enough that the weaker-stimulated [cells] did not have time to develop"; "these kinetic
  processes lead to indirect competition", an order that "prior exposure only to B can reverse" (lines 3432 to
  3453) [opened]. **Law** (Nowak): each line grows with the amount of what it matches and dies at its own rate;
  the best-matched one brings the target down to the level at which it just holds itself, and "the most
  efficient predator reduces the prey down to a level where less efficient predators cannot survive" (lines
  3717 to 3743) [opened]. Only about 1 piece in 2,000 of a foreign protein raises a dominant response, "very
  rough" (A9-116); whether dominance comes from more cells or from an earlier start in general "the available
  data cannot distinguish" (A9-117) [account].
- In the kit: several attempts at one place against one check. As a rule the field describes what "the first to
  pass is kept" does: the check that selects is also the thing the winner removes (once it passes, no other
  attempt at that place gets a signal), so what is kept is set by who was ready first, and who is ready first is
  a matter of start time, not of worth.
- Law carried: lead = 2^(head start / doubling time) where attempts multiply; in the kit attempts do not
  multiply, and the lead is all or nothing: the first pass clears the target. The order can be reversed only by
  what was there before the race (a kept spare, a remembered answer).
- Condition carried: one shared target that a pass clears: met wherever a place has one check; not met where
  all attempts present at a deadline are compared (the record's section 5, row 1, the other side).
- Size carried: the field's 8 to 16 times for a day's lead. For the kit: none; the bias it names (toward the
  attempt that finishes first, which is the shorter one) is a thing to measure: faults found later for
  first-passing against later-passing attempts.
- Group: 4 (touches the record's section 5, row 1)
- Competes with, depends on: S8b-34 (a scarce judge among those present); the record's group 4, point 6 (losers
  kept as spares).
- Opened: `frank2002-book` lines 3300 to 3321, 3432 to 3453, 3717 to 3745.

### S8b-36. The order of meeting fixes the answer: a remembered entry holds back a fresh one
- From: A9-118 (IR-E, three patterns), A9-119 (IR-E, how memory holds back), A9-137 (IM9), A9-140 (IM12).
- In the field: three patterns (`frank2002-book` lines 3598 to 3659) [opened]. (a) A second, like variant calls
  up the answer to the first, "with relatively higher specificity for" the first. (b) A variant that "does not
  elicit a response" when met first is answered only through the memory of a like one met before: here memory
  is what makes an answer possible. (c) With two sites, one changed: "a strong response against a constant
  epitope represses the response against the changed epitope". **How:** "it is not known how memory B or T
  cells reduce stimulation of naive clones"; one candidate is indirect, "the rapid response from memory cells
  may keep parasite density below the threshold required to stimulate naive" cells; the other is direct
  repression (lines 3661 to 3670) [opened]. Prior exposure to the weaker site alone reverses the order of
  dominance (A9-137); a near-copy of a target can switch the answer to the original off (A9-119) [account].
  No text gives a size for the loss (A9-140).
- In the kit: a remembered answer (a lesson, a kept solution, an earlier job's edit) met by a case that is like
  the old one and not the same. As a rule, in the three patterns: the old answer is applied and fits the old
  case better than the new; a case too weak to draw fresh work is answered only because a like one is
  remembered; where a job has an unchanged part and a changed part, the remembered answer to the unchanged part
  satisfies the check far enough that the changed part draws no fresh attempt. The indirect candidate is
  S8b-35's law: the remembered answer clears the shared target first.
- Law carried: none in numbers. By the indirect candidate, the holding back is exactly as strong as the check
  is blind to what changed.
- Condition carried: a check that the remembered answer can clear without touching the changed part: met
  whenever the checks were written for the old case.
- Size carried: none in the field. The record holds one figure measured on sessions (overwriting rose from 15 %
  to 30 % of hand-offs when the other's edit history was given).
- Group: 4 (point 9)
- Competes with, depends on: S8b-33 (the falling step and the discount are the model's answer to the same
  trouble); S8b-23 (a frame speeds filing; here the frame misleads).
- Opened: `frank2002-book` lines 3581 to 3670.

### S8b-37. Tested when made: built blindly, checked first by a test that needs nothing from outside, edited before it is discarded
- From: A9-133 (IM5), A9-142 (IM14), P32-1 (`arxiv-1910.13357-antibody-repertoire-least-damage` lines 37 to 69),
  P33-1 (`mit-hst176-b_lymphocytes` lines 20 to 120, 397 to 406), P33-2 (lines 27 to 29, 96 to 100, 407 to 416),
  P33-3 (lines 122 to 165, 417 to 423), P33-4 (lines 125 to 161), P33-5 (lines 166 to 190, 424 to 432).
- In the field: entries are made by random joining, "over 10^8 different genes by reassortment of less than 200"
  segments, so the store matches what it must not as well as what it should: "a trade-off between having a
  large enough shape space ... and yet reducing self-reactivity" (P32-1). **Three tests in order.** First, a test
  of the entry against itself: a new cell goes on only if its own product can be assembled into a check
  receptor that exists "not to respond ... to external clues, but to monitor if the 'right' kind of
  rearrangement has taken place"; "approximately one-third" pass (P33-1); the same signal stops further
  building, so that a cell carries one receptor (P33-2). Second, against the forbidden set: a new cell strongly
  bound by the body's own is "given another chance": it makes a new join that "will delete out and replace the
  previously rearranged" one (P33-3); outright deletion exists, and "the weight of the more recent evidence
  favors" editing (P33-4). Third, a positive test on the way out, where the strength of the signal sets what
  kind of cell it becomes (P33-5). **Sizes:** of about 10^8 cells made a day "only about 10-15% actually make it
  to the periphery" (P33-5); for the other cell line about 80 % die unselected and 50 to 80 % of the rest are
  deleted, "fewer than 1 %" passing both tests (A9-133, round 2 and Frank) [all account]. What the store knows
  is in the tests, not in the maker; the maker's inherited bias is the prior (A9-142).
- In the kit: attempts and stored entries made cheaply and tested at once (the record's group 4). As a rule: the
  tests run in this order: is it well-formed by its own lights (it parses, it builds: nothing outside is
  needed); does it touch what must not be touched; is it of use; an attempt that fails the second gets one
  bounded edit that replaces the offending part and leaves nothing of the old part behind, before it is
  dropped; what passes the first test stops being rebuilt.
- Law carried: attempts made per attempt kept = 1/(product of the pass shares). The field's shares give 3 at the
  first test, 7 to 10 over all for one line, over 100 for the other.
- Condition carried: a self-test that needs no outside input: met for code (a parser, a compiler). A forbidden
  set a program can test: met as far as the base checks reach.
- Size carried: the field's one third, 10 to 15 % and under 1 %. In the kit the pass share per test is Q8 by
  kind of place, not measured.
- Group: 4 (touches 3)
- Competes with, depends on: the record's group 3, point 4 and section 5, row 4 (few tries then discard, against
  mending: the field mends once, at one test only); S8b-38.
- Opened: account only (P33 and P32 are partial readings; nothing beyond them was opened).

### S8b-38. Rewriting in rounds on copies: only the matching part is varied, the target is held, most are lost; and what it costs
- From: A9-135 (IM7), A9-136 (IM8), P33-7 (`mit-hst176-b_lymphocytes` lines 243 to 325, 448 to 453), P33-8 (lines
  329 to 346, 454 to 465), P33-9 (lines 348 to 361, 454 to 457), P33-10 (lines 363 to 375).
- In the field: cells that passed S8b-34 multiply in one zone while the part of their receptor that carries the
  match is varied; in another zone they meet the target held on a surface; "most ... will undergo apoptosis";
  "clones with the highest affinity for antigen are selected and expand" (P33-8). The variation is aimed: it
  "starts from the 5' end of the rearranged V gene" and falls on hotspots of the part being read out, and one of
  its two ways of resolving is "error prone", giving every possible change (P33-9, P33-8). The matched part can
  be kept while the form of the output is swapped, by a deletion that moves it beside another constant part,
  steered by local signals (P33-7). **Sizes:** about 1,500 cells at the start; rounds of 4 to 6 hours over 2 to
  3 weeks; about 90 % go round again; about 1,000 times in binding (A9-135, round 2); one case 30,000 times
  through nine changes; in another system strength at balance did not rise at all and the speed of capture rose
  14 to 50 times: "which quantity improves differs between systems" (A9-135). A mix of variants of the target
  selects for binding to the aggregate (A9-136). **The price:** "approximately 90% of all human lymphomas arise
  from activated B cells", most from cells that went through these rounds (P33-10) [all account].
- In the kit: rounds of near variants of the best attempts at a hard place (the record's group 4, point 5). As a
  rule: only the place's own text is varied and its border with the rest is held; the check is held and not
  used up; what improves over the rounds is whatever the held check measures, and nothing else; a solution once
  matched is put out again in another form by a program without being found again; the rounds are where damage
  outside the place comes from, so the base checks stand over them.
- Law carried: none new in numbers. Gain per round in the field [mine]: 1,000 times over some 84 to 126 rounds
  is about 1.06 to 1.09 a round: many small steps, nine tenths of the survivors going round again.
- Condition carried: a held target that the variants cannot use up or fit themselves to: the record's group 4,
  point 4. A border a program can hold: met where proposals are applied by a program in a copy.
- Size carried: the field's 90 % going round again (the record has 80 % from a model).
- Group: 4
- Competes with, depends on: the record's group 3, point 4 (few tries then discard: here the rounds are of
  fresh near variants on copies, not of tries on one attempt); S8b-37; S8b-39 (the price put into the law).
- Opened: account only.

