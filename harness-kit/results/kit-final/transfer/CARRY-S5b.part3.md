
---

## Part 3. An agent framework with trained small models (X-068), a robot laboratory (X-071), a laboratory's orchestration software (X-070)

### S5b-18. The worker as a function: its state is passed in and out as data
- From: `ACC-P12` P12-1 (X-068 lines 146 to 186), P12-2 (lines 188 to 228, 239 to 265, 59 to 63).
- In the field: a task that needs "cycles of actions and observations" is a decision process over strings, the tuple
  "(V, S, A, O, T, Z, R, gamma)", and the agent is a policy from an observation to an action. Reasoning and the
  fetching of memories are not actions; they are inside the policy ("allowing our parameter set theta to subsume
  optimizable procedures that are internal to the language agent"). The state holds all that makes the next step
  depend on it alone ("the file system, the versions of packages, any environment variables, the hardware, etc."); the
  observation is only "the output message of the executed code". The agent is a graph of computations, some
  deterministic (a function of their parents) and some sampled given their parents. Known forms are such graphs: the
  model alone; a look-up and then a sample; several samples into one deterministic choice, "a_t = argmax q(o_t,
  a^i_t)"; a reasoning sample and then an action sample. The agent's state is data: tau_t = [o_0, a_0, ..., o_{t-1},
  a_{t-1}], a_t ~ p_LM(.|tau_t), and the graph gives back (a_t, tau_{t+1}). "Separating the state enables batching of
  agent states and observations, as well as keeping the SCG as a true function. Memories, if desired, are considered
  part of the agent state". Limits: only the model node is trained; the shape of the graph is not optimised. Sizes:
  none stated. [account]
- In the kit: a worker is one call of a function from (prefix, the place's record) to (proposal, the new record); the
  dispatcher holds every state. A rule the kit could follow: the state a worker needs is passed in whole and what it
  changes comes back as data; many pairs of state and observation go through the same function at once.
- Law carried: equation 3 in the kit's quantities is R1. The window at step t is the length of tau_t, which grows by
  one observation and one action a step; a worker of n steps reads the sum of those windows, about n x base +
  (n squared / 2) x one step [mine]. Batching becomes one prefix with many place records (the record's group 4,
  point 1); the choosing node becomes the selector over M variants. No counterpart: the reward and its discount
  (S5b-24).
- Condition carried: met: v2's D92 (the worker holds nothing afterwards). In the field's environments "a state s
  uniquely defines an observation"; in the kit a worker sees what it is given and not the repository's state, which is
  group 9's subject.
- Size carried: none in the field. Kit [mine]: a worker of 10 steps on a 20 K base with 2 K a step reads 290 K; ten
  one-step calls on the same base read 200 K, of which the base is a cached read after the first (Q3, Q5).
- Group: 8.
- Competes with, depends on: the record's R1 and group 8, point 1; S1-50; S5b-10; S2-10 (the task against the actor).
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

### S5b-21. Layers of unlike kinds: an ensemble's agreement as confidence, a second check of another kind, a person when the fit is poor, an outside review kept out of the loop
- From: `ACC-P13` P13-6 (X-071 lines 104 to 117, 184 to 189, 519 to 544), P13-7 (lines 112 to 117, 178 to 197, 545 to
  575, 506 to 515).
- In the field: the first layer: "we apply Monte Carlo dropout to create an ensemble of 100 networks with 50% of their
  connections randomly excluded. The final prediction is taken as the phase that seems most frequently in the ensemble
  and its associated confidence is defined as the fraction of models that predict it" [opened]. It "may not identify
  multi-phase mixtures conclusively, it is generally reliable in identifying the majority phase". The second layer is
  of another kind: "the phases identified by ML are confirmed with automated Rietveld refinement", the fit of a
  physical model, steered by a trained agent. Escalation: "When the automated refinement gives a poor fit, manual
  analysis is performed". An outside review: every result was fitted again by hand, which "served only as external
  validation of the claimed synthesis outcomes, and therefore did not contribute to A-Lab's decision making". Sizes: of
  the lab's own 40 claims the review confirmed 36; four were "originally reported by the A-Lab, but manual
  reexamination deems inconclusive"; a confirmed fit "does not necessarily imply the target was made with high
  purity". [account, but for the one place]
- In the kit: the record's group 3, point 3 (independence listed pair by pair). A rule the kit could follow: a look's
  confidence is the share of an ensemble that agrees; the second look is of another kind than the first (a program's
  check behind a model's reading, or the reverse); a poor fit sends the item up one tier; a review that measures the
  pipeline does not feed its decisions.
- Law carried: confidence = (the count of the most frequent answer)/M. Layers multiply only if independent (the
  record's K13, lines 437 to 441); here unlike kind is the means of making them so. What becomes what: the random
  exclusion, the difference made between variants on purpose (group 4, point 3); the physical fit, a check that runs.
- Condition carried: met in part: a program's check behind a model's look is of another kind. Broken: dropout makes
  the networks differ by construction; M samples of one hosted model differ by sampling alone (Q9). Not known: whether
  the share of agreement goes with being right for code.
- Size carried: field: 100 members, half dropped; 4 of 40 claims not confirmed from outside, one in ten after both
  layers and the escalation [mine]. Kit: none computable; the one in ten is that laboratory's.
- Group: 3.
- Competes with, depends on: the record's group 3, points 2, 3 and 6, and its competition 10 (a look by a model: never
  a gate, or a layer if made independent and proof-tested); S1-48 (a model judging its own kind adds no soundness);
  S2-14; S5b-33.
- Opened: `P\lab-a-lab\text.txt` lines 527 to 532.

### S5b-22. A cheaper worker makes width affordable; what selection can and cannot make up for
- From: `ACC-P12` P12-12 (X-068 lines 545 to 597, 627 to 633).
- In the field: cost per task is the working measure "in a high-throughput setting, in which agents are tasked to
  solve thousands of problems in parallel". Prices used: the large model 3 and 15 dollars a million input and output
  tokens, the small one 0.03; per run of 7 to 10 calls "$0.07 on average" against "$0.00066"; "Using an 8B model
  reduces the inference costs such that it is feasible to vote amongst 1000 rollouts per task". The small trained
  model with a vote reaches the same accuracy on one environment "for 100x less cost"; on the other it passes one run
  of the large model "for 3x less cost" but "cannot match the Sonnet agent if it also uses majority voting".
  Conditions: the small model was first fitted to the task (unfitted it solved 1 % of one environment and 30 % of the
  other, S5b-24); its price is the plain model's, taken "as a reasonable estimate". No token counts per run are given.
  [account]
- In the kit: the record's group 6, point 1 (b) (model strength), with group 4, point 1. A rule the kit could follow:
  for a kind of place the tier is the cheapest one whose selected result, several variants and a selector, reaches
  what one attempt of the next tier reaches.
- Law carried: at equal spend, the cheaper tier makes (the tiers' weight ratio) times the variants. The cheap tier
  with selection stands in for the dear tier alone where 1 - (1 - q_cheap)^M is at least q_dear (with a check), or
  where the cheap tier's ceiling under a vote is at least q_dear (without one). What becomes what: dollars, the meter's
  weight per token and model (Q3; this repository reports tokens, not money).
- Condition carried: broken: the field's cheap worker was trained on the task; the kit's cheaper tier is not, and the
  field's own unfitted figures are 1 % and 30 %. The record's premise for 1 (b), that a stronger model can do a
  weaker one's work and not the reverse, is narrowed by this field: with selection the weaker one did the stronger
  one's single-attempt work on one kind of task and not on the other. Not known: q by tier and kind of place (Q8), and
  the weights (Q3).
- Size carried: field: 106 to 1 a run [mine]; "100x" and "3x". Kit: none computable before Q3 and Q8.
- Group: 6 (point 1 b); also 4.
- Competes with, depends on: the record's group 6 (1 b is "assumed, not shown"); S2-31 (the cheap class by default,
  raised at a retry); S5b-31 (a dearer resource pays only above its price ratio); S5b-34 (strong planners, fast
  workers).
- Opened: account only.

### S5b-23. A cap on a worker's steps and time; a cut attempt is dropped, not mended
- From: `ACC-P12` P12-11 (X-068 lines 461 to 466, 529); the lead P12-54, from its source opened here
  (`B\gemini-subagents\subagents.md` lines 371, 372 and 392).
- In the field: "All agents are rolled out on the environment for a maximum of 10 steps, with the exception of
  PaperQA, which allowed up to 18 steps"; a run cut before an answer counts as failed and is left out of the vote
  [account]. A command-line agent's helpers [opened]: "Maximum number of conversation turns allowed for this agent
  before it must return. Defaults to `30`"; "Maximum execution time in minutes. Defaults to `10`"; "Recursion
  protection: To prevent infinite loops and excessive token usage", a helper does not start helpers. Law: none stated.
  Sizes: 10 and 18 steps; 30 turns and 10 minutes.
- In the kit: the record's group 3, point 4 (few tries, then discard) and group 2, point 4 (the lap). A rule the kit
  could follow: every worker has a cap in requests and in time; what is cut at the cap is counted as failed and made
  again from a fresh start.
- Law carried: none from the field beyond the rule. With R1 the cap bounds a worker's tokens by the sum of its windows
  up to the cap (S5b-18).
- Condition carried: met: a program can end a chain of requests. Not known: the cap for a kind of place; the field's
  caps are per benchmark.
- Size carried: field: the cap stands at the upper end of what a task needs (10 allowed where a task takes "7-10 LLM
  calls") [mine]. Kit: the record sizes the lap as a multiple of the measured time of a kind of place (Q13); the field
  gives no multiple.
- Group: 3 (point 4); also 2 (the lap) and 7.
- Competes with, depends on: the record's competition 4; S2-30; S1-41; S5b-38 (the platform's own stall rule).
- Opened: `B\gemini-subagents\subagents.md` lines 371, 372, 392, by search.

### S5b-24. Selection turned into training: keep the runs that passed, fit on them, repeat; seed from a stronger model when the start rejects nearly all; sample the hard tasks more
- From: `ACC-P12` P12-5 (X-068 lines 267 to 272, 468 to 497), P12-6 (lines 274 to 294), P12-7 (lines 484 to 497),
  P12-8 (lines 499 to 503), P12-9 (lines 505 to 509, 519 to 522).
- In the field: Algorithm 1 [opened; two symbols are lost in the plain copy]: from a first policy, for N rounds: roll
  out a batch of B runs; add to a buffer those whose return is above a threshold; fit the model on the whole buffer. A
  small model "initially rejects the majority of trajectories, leading to very slow learning", so training starts by
  copying "high-quality trajectories collected by rejection-sampling from a larger LLM" and changes over "Once the
  language agent can solve a reasonable fraction of training problems"; no threshold is given. Hard tasks are sampled
  more [opened]: P(task k) = w_k / sum of w_j, w_k = M x (1 - f_k), f_k "a moving average of task k's pass rate as the
  agent is trained and M is a scaling factor (set to 20)". Several workers gather runs and train without waiting for
  one another. What it does to behaviour: the trained agent's runs "are generally shorter and less diverse, suggesting
  that self-training tends to converge on a subset of possible paths". Sizes: an 8-billion-parameter model; seeded
  with 2,841 runs, then 8 rounds: "a large initial jump" and 14 points more; unfitted, 1 % on that task set; on the
  other, 30 % unfitted, copied from 430 runs, then "up to 72% on the test set"; "a gap in performance on train and test
  set tasks, indicating some degree of overfitting". No batch size and no threshold value. [account, but for the two
  places]
- In the kit: the kit's own passed work as material for a small model that may be fitted, a local one; not the hosted
  workers. A rule the kit could follow: attempts that passed are kept with their returns; a small model is fitted on
  them in rounds; kinds of place with a low pass share are sampled more.
- Law carried: the loop: buffer_i = buffer_(i-1) plus the runs with return above the threshold; policy_i = fit on
  buffer_i. The sampling law as a spread of attempts over kinds of place: in proportion to (1 - q_k). [mine] at q of
  0.3, 0.6 and 0.9 that is 7 : 4 : 1, against 4.5 : 2 : 1 from the record's M = ln(1 - P)/ln(1 - q) (9, 4, 2). No
  counterpart in the hosted part of the kit: the fit.
- Condition carried: broken for hosted workers: their weights cannot be fitted. For a local small model it needs the
  owner's word and a written hypothesis first (CLAUDE.md rules 3 and 9), returns from checks that run (Q10), and
  tasks of one kind in the hundreds (the field used 500 and 149); and by rule 9 such a model is tested on a repository
  it was not trained on, where the field itself reports a gap between training and test tasks. Not known: whether
  places of one kind come again often enough across jobs.
- Size carried: field: 1 % unfitted, then the jump, then 14 points; 30 % to 72 %; M = 20. Kit: none computable.
- Group: new: selection turned into training.
- Competes with, depends on: the record's group 4, point 9 (what is remembered across jobs) and 9 (f) (a habit against
  a planner): convergence on "a subset of possible paths" is the habit's mark. Group 4, point 7 (the allocation law)
  and the square-root law of 9 (b): with this one, three laws for one place (list d). S1-31 (a learned ranker of
  files: what this repository measured); S5b-22.
- Opened: `P\ai-aviary\text.txt` lines 283 to 294 and 486 to 497.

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

### S5b-29. Independent stations under one manager, with queues between; a fault stays in its station
- From: `ACC-P13` P13-5 (X-071 lines 93 to 102, 114 to 117, 124 to 125, 456 to 517, 625 to 628), P13-15 (X-070 lines
  208 to 216), P13-20 (lines 261 to 281, 418 to 436, 590 to 613), P13-23 (lines 211 to 212, 249 to 251, 530 to 532).
- In the field: "three integrated stations for sample preparation, heating and characterization, with robotic arms
  transferring samples and labware between them"; "The operations of the lab are controlled through an application
  programming interface, which enables on-the-fly job submission from human researchers or decision-making agents";
  results go back to the managing server. Refilling "can be performed without stopping the workflow of the lab.
  Similarly, hardware exceptions can be handled manually in the affected station without interrupting operations in
  the rest of the lab". "The average exception rate across all stations in the A-Lab is about 3.9% over 1.5 years of
  operation". Only the control computer reaches the outside network [account]. The second system keeps data and
  instructions in "distinct databases which allows for parallelized reading and writing operations. All DBs operate on
  the first-in-first-out (FIFO) principle. Consequently, new requests are queued chronologically, and they are
  processed as soon as parameters and the robotic hardware are available" [opened]; three platforms are run from one
  master ("All communications are supervised and instantiated by ChemOS from the master platform"), the devices in
  another country; "Each ChemOS session is set up for a total of 100 autonomous experiments over a time period of
  about seven hours" [opened]; its claims of "negligible" overhead for the orchestration point to a supplement that is
  not in the text [account].
- In the kit: the record's group 5 (one dispatcher; the bulkheads of D17). A rule the kit could follow: each stage has
  its own queue and its own slots; a request waits on two things, its inputs and a free slot; a failed worker or check
  is dealt with in its stage while the others go on.
- Law carried: the release rule: start when the inputs are ready and a slot is free, the oldest first. No law is given
  for the exception rate. What becomes what: station, stage (writing, checking, landing); arm, the program that moves
  a product on.
- Condition carried: met: a dispatcher that is a program. Oldest-first is against any order by worth (S2-24; the lap
  rule of the record's group 2; S5a's C11, slow pieces first); the field states it with no measured ground. Not known:
  the kit's share of incidents per start (the record's group 8, point 4).
- Size carried: field: 3.9 % exceptions, as stated, over all stations; 100 experiments in about 7 hours, 4.2 minutes
  each [mine]. Kit: not known; 3.9 % is a robot laboratory's.
- Group: 5.
- Competes with, depends on: S2-20, S2-21 (back-pressure), S2-24 (order among ready work), S2-19; the record's group
  5, points 1 and 6.
- Opened: `P\lab-chemos\text.txt` lines 208 to 216 and 430 to 436.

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
