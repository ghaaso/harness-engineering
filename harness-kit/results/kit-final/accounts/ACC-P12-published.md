# ACC-P12: published, engineered systems (reader P12, step 2 of the kit's final-design round, 10 December 2026)

Field: published, engineered systems. Existing account: `research-tree/build/units/kit-redo/FIELD-PUBLISHED-SYSTEMS.md`
(its head read, lines 1 to 60; searched for `aviary`, `aiida`, `kit-speed`, `prior/`, `P5`: only `ai-aviary` occurs, at
line 183, in the list "On disk and not read by this session"; there is no entry for either system). Every entry below is
therefore new. Each text in its own terms; nothing is carried over to any design. Places are line ranges of the plain
copy named in the table.

| id | key | plain copy | lines | lines read | entries |
|---|---|---|---|---|---|
| X-068 | ai-aviary | `research-runs/kit-redo-2026-12-07/published-systems/ai-aviary/text.txt` | 1383 | 1 to 1383 (all; 674 to 1188 are the reference list) | 13 (P12-1 to P12-13) |
| X-087 | aiida-2015 | `research-runs/kit-redo-2026-12-07/published-systems/aiida-2015/text.txt` | 1482 | 1 to 1482 (all; 1227 to 1253 acknowledgements, 1363 to 1482 the reference list) | 17 (P12-14 to P12-30) |
| X-110 | P5 | `harness-engineering/research-tree/build/units/kit-speed/prior/` (P1.md, P2.md, P3.md, S1.md, S2.md) | 628 (P1 154, P2 163, P3 92, S1 98, S2 121) | all 628 | 67 (P12-31 to P12-97); second-hand: page summaries by a small model, leads only, not readings of the sources |

Note on the plain copy of X-068: it is not UTF-8; Greek letters and arrows were lost in extraction (they show as
replacement characters). Symbols below are written out by name (pi_theta, epsilon, tau) where the text's own symbol is
unreadable; the reading of each is given from the surrounding words.

---

# X-068. Aviary (Narayanan and others, FutureHouse, arXiv 2412.21154v1, December 2024)

## P12-1. The task cast as a language decision process (X-068 ai-aviary)
- What it is: a task that needs "cycles of actions and observations" is defined as a partially observable Markov decision
  process whose action and observation spaces are natural-language strings; the agent is a policy from observation to
  action. Actions are only interactions with the external environment; reasoning and memory retrieval are not actions but
  part of the policy's parameters ("allowing our parameter set theta to subsume optimizable procedures that are internal to
  the language agent such as memory retrieval and internal reasoning", lines 175 to 178). The state holds everything that
  makes the transition Markov ("the file system, the versions of packages, any environment variables, the hardware, etc."),
  but the observation is only "the output message of the executed code" (lines 182 to 186).
- Law: an LDP is the tuple "(V, S, A, O, T, Z, R, gamma)": V a non-empty alphabet, S the state space, A a subset of V* the
  action space, T(s'|s,a) the transition function, R(s,a) the reward function, O a subset of V* the observation space,
  Z(o|s) the observation function, gamma in [0,1] the discount factor (lines 150 to 155). The solution is a policy
  pi_theta: O to A (line 170). In every environment used, "a state s uniquely defines an observation o", so Z is omitted /
  "Z = 1" (lines 161 to 163, 182 to 183).
- Sizes: V is "the set of unicode characters, since Aviary is implemented in Python 3" (line 157).
- Conditions: the authors "do not expect to obtain the globally optimal theta"; the goal is "to optimize theta in a direction
  that improves pi over time" (lines 178 to 180).
- Cannot do: no global optimum is sought (lines 178 to 180).
- Depends on: P12-2 (the policy is written as a computation graph).
- Place: section 3.1, lines 146 to 186.

## P12-2. The agent as a stochastic computation graph, with the agent state kept outside it (X-068 ai-aviary)
- What it is: an agent is a directed acyclic graph whose nodes are computations and whose edges are arguments; a
  deterministic node is a function of its parents' outputs, a stochastic node samples from a distribution conditioned on
  them. A policy is such a graph with a string in (observation) and a string out (action). Known architectures are graphs of
  this kind: (a) the language model alone (one stochastic node); (b) retrieval-augmented generation (a deterministic
  retrieval node, then a stochastic sampling node); (c) rejection sampling (several stochastic sample nodes into one
  deterministic selection node, "a_t = argmax q(o_t, a^i_t)"); (d) ReAct (a stochastic reasoning node then a stochastic
  action node) (lines 204 to 217, 239 to 265). The agent state (the conversation so far, memories) is passed in and out as
  data: "Separating the state enables batching of agent states and observations, as well as keeping the SCG as a true
  function. Memories, if desired, are considered part of the agent state, and their retrieval is incorporated in the SCG"
  (lines 226 to 228).
- Law: deterministic node "o(v) = f_v({o(w) | w in parents(v)})" (eq. 1, line 196); stochastic node "o(u) ~ p_u( . |
  {o(w) | w in parents(v)})" (eq. 2, line 200); agent state of a multi-turn conversation "tau_t = [o_0, a_0, ..., a_{t-1},
  o_{t-1}]", "a_t ~ p_LM(.|tau_t)" (eq. 3, lines 222 to 224); the graph's output is the tuple "(a_t, tau_{t+1})" (line 226).
  Inputs are constant nodes; outputs are leaf nodes (line 202).
- Sizes: none stated.
- Conditions: the training methods of P12-4 and P12-5 "do not optimize the SCG graph directly, instead we optimize only the
  language model node in the SCG" (lines 233 to 234). The framework lets "LLM weights, prompts, memories, or LLM sampling
  parameters like temperature" be trained (lines 62 to 63).
- Cannot do: in this work the graph's structure is not optimised, only the language model node (lines 233 to 234).
- Depends on: P12-1.
- Place: section 3.2, lines 188 to 228; Figure 2, lines 239 to 265; Figure 1 caption, lines 59 to 63.

## P12-3. The environment as typed tools, a reward table and a declared transition kind (X-068 ai-aviary)
- What it is: each environment is a set of tools the agent calls by name with typed arguments, a reward per outcome, and a
  statement whether the transition is deterministic. Existing datasets are recast "as parametrizable tools manipulating an
  environment state" (lines 136 to 137). Some environments give the agent an explicit way to abstain or to declare
  completeness: PaperQA has "complete(has_successful_answer: bool) - Terminate using the last proposed answer, with the
  argument declaring if the answer addressed all parts of the question" (lines 215 to 217; also lines 335 to 336), and the
  multiple-choice tasks include an option "Insufficient information to answer this question" (lines 1203, 1276). The tools
  are not fitted to the benchmark's conventions: "SeqQA questions assume 1-indexing, but the tools are 0-indexed and thus the
  language agent needs to learn to convert" (lines 378 to 381).
- Law: reward tables (the table in the plain copy is interleaved; read from the labels and values in order):
  PaperQA and molecular cloning: correct answer 1, incorrect answer -1, unsure answer 0.1 (lines 1219 to 1223; 1339 to
  1343); HotpotQA: "1 correct answer, 0 otherwise" (lines 1242 to 1243); GSM8K: correct answer 1, invalid tool call -1,
  otherwise 0 (lines 1258 to 1263); protein stability: "1 Rosetta ddG < 0, 0 otherwise" (lines 1378 to 1379). Transition:
  PaperQA "Nondeterministic, due to the stochastic nature of LLM prompting within both the gather_evidence and gen_answer
  tools" (lines 1225 to 1226); the others "Deterministic" (lines 1245, 1265, 1345, 1381).
- Sizes: five environments, three scientific (lines 30 to 32, 648 to 649). GSM8K: 7,473 training and 1,319 test questions,
  a calculator tool (lines 315 to 316). HotpotQA: 112,779 question-answer pairs, evaluation on 7,405 (lines 321 to 322).
  LitQA2: 248 questions, 199 public, 49 held out as test; the 199 split 80%-20% into 149 training and 40 evaluation (lines
  338 to 340). SeqQA: 150 test questions, 10 on RNA omitted; 500 training questions (lines 376 to 377). Protein stability:
  40 proteins from the megascale dataset, scored by the Rosetta cart_ddg protocol (lines 414 to 416); the task asks for "at
  least 3 mutations and a maximum of 7" (line 1349). Molecular cloning tool list: 21 named tools (lines 1283 to 1334);
  protein: 7 tools (lines 1354 to 1376); PaperQA: 4 tools (lines 1208 to 1217); HotpotQA: 3 (lines 1234 to 1240); GSM8K: 2
  (lines 1256 to 1257). Package versions named: paper-qa==5.6.1 (line 1227), aviary.gsm8k==0.11.0, aviary.hotpotqa==0.11.0
  (lines 1246, 1266).
- Conditions: "SeqQA is solvable with only a subset of the tools, and the tools have not been engineered specifically for the
  conventions of SeqQA" (lines 378 to 379). The environments "are complex pieces of software, with dozens of dependencies
  that all have specific versions", one reason comparisons are not exactly matched (lines 634 to 636).
- Cannot do: the authors focus "on tasks with benchmarks that are easy to evaluate" (lines 603 to 605).
- Depends on: P12-1.
- Place: section 4, lines 308 to 416; Appendix A, Table A1, lines 1190 to 1383.

## P12-4. A retrieval pipeline cut into search, rerank-and-summarise, answer, complete (X-068 ai-aviary)
- What it is: the PaperQA environment cuts literature question answering into four tool steps: a full-text semantic search
  over a local index; "gather_evidence(question)" which performs "LLM reranking and contextual summarization given a question
  on paper_search results"; "gen_answer()" which answers "given the top ranked contextual summaries"; and "complete" which
  ends the episode (lines 1208 to 1217). The search was moved onto local storage ("local storage containing a set of PDF,
  text, and HTML files using tantivy"); the citation traversal tool was left out in that setting (lines 332 to 335). The
  index is built so that retrieval must be learned: results of earlier run logs were binned per question and combined per
  split (lines 344 to 347).
- Law: none stated.
- Sizes: 18,955 DOIs in the training split, 5,457 in evaluation, 5,519 in test; "Each split has over 100X the reachable DOIs
  compared to contained questions so agents face a learnable retrieval task" (lines 346 to 349). PaperQA rollouts allowed up
  to 18 steps (lines 465 to 466).
- Conditions: only DOIs are distributed, "not the parsed text used by the environment index", because of copyright (lines
  349 to 350).
- Cannot do: citation traversal omitted in the local setting (line 335).
- Depends on: P12-3.
- Place: section 4.3, lines 326 to 350; Table A1, lines 1194 to 1227.

## P12-5. Behaviour cloning to seed, then a switch to expert iteration (X-068 ai-aviary)
- What it is: a small model cannot at first produce successful trajectories, so "expert iteration initially rejects the
  majority of trajectories, leading to very slow learning". Training therefore starts with behaviour cloning on
  "high-quality trajectories collected by rejection-sampling from a larger LLM", and switches to expert iteration "Once the
  language agent can solve a reasonable fraction of training problems" (lines 469 to 472; also lines 270 to 272).
- Law: the switch rule is qualitative ("a reasonable fraction", line 472); no threshold is given.
- Sizes: base model Llama-3.1-8B-Instruct on Nvidia A100 GPUs (line 473). SeqQA: seeded with 2841 valid trajectories, then 8
  expert-iteration epochs; behaviour cloning gives "a large initial jump", online learning a further 14% (absolute) (lines
  479 to 481). Untrained 8B agent solves 1% of SeqQA (lines 502 to 503). LitQA2: untrained agent 30% accuracy; behaviour
  cloning on 430 trajectories; expert iteration then reaches up to 72% on the test set (lines 485 to 486, 497).
- Conditions: "a gap in performance on train and test set tasks, indicating some degree of overfitting" (lines 481 to 482).
- Cannot do: none stated.
- Depends on: P12-6.
- Place: sections 3.3 and 5.1, lines 267 to 272, 468 to 497.

## P12-6. Expert iteration with rejection sampling: keep only trajectories above a return threshold (X-068 ai-aviary)
- What it is: in each round a batch of trajectories is rolled out from the current policy; only those whose return exceeds a
  threshold are kept ("the rejection sampling step"); they are appended to a trajectory buffer and the model is fine-tuned on
  the whole buffer with cross-entropy loss (lines 274 to 281). Outcome supervision is "similar to rejection-sampled expert
  iteration"; process supervision "still selects high-reward trajectories, but also focuses on the individual steps" (lines
  68 to 70).
- Law: Algorithm 1 (lines 283 to 294): inputs "initial policy pi_0, iteration rounds N, batch size B, return threshold
  epsilon, trajectory buffer D_0"; for i = 1..N: "T_i <- rollout(pi_{i-1})"; "D_i <- D_{i-1} union {(tau_i^(j), R_i^(j)) |
  tau_i^(j) in T_i, R_i^(j) > epsilon, j = 1, ..., B}"; "pi_i <- SFT(D_i)". (The threshold symbol is lost in the plain copy;
  read as epsilon from "return threshold".)
- Sizes: see P12-5. No value of B or of the threshold is given.
- Conditions: the buffer may start empty or from demonstrations "generated by a human expert or a stronger LLM" (lines 276
  to 277). Fails to start when nearly every trajectory is rejected (lines 469 to 471).
- Cannot do: none stated.
- Depends on: P12-3 (the reward gives the return).
- Place: section 3.3, lines 274 to 294.

## P12-7. Sampling tasks by difficulty during training (X-068 ai-aviary)
- What it is: "Because some LitQA2 problems are easier than others, we want to focus training on difficult tasks", so during
  expert iteration each task is sampled with a weight that grows as its pass rate falls (lines 486 to 488).
- Law: eq. 4, "P(task k) = w_k / sum_j w_j ; w_k = M . (1 - f_k^pass)" where "f_k^pass is a moving average of task k's pass
  rate as the agent is trained and M is a scaling factor" (lines 490 to 495).
- Sizes: M "set to 20" (line 493). Result: "a small improvement beyond behavior cloning, up to 72% on the test set" (line
  497).
- Conditions: used on LitQA2 only (lines 484 to 497).
- Cannot do: none stated.
- Depends on: P12-6.
- Place: section 5.1, lines 484 to 497.

## P12-8. Many workers collecting trajectories and training asynchronously (X-068 ai-aviary)
- What it is: "These experiments use multiple workers to asynchronously collect trajectories and train the model, so
  GPU-hours measures the total time spent sampling and training" (lines 500 to 502).
- Law: none stated.
- Sizes: number of workers not stated; time is reported in GPU-hours (Figure 4, line 502).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P12-6.
- Place: Figure 4 caption, lines 499 to 503.

## P12-9. Self-training narrows the paths the agent takes (X-068 ai-aviary)
- What it is: the demonstration trajectories (all correct) "heavily feature assembly simulations and are relatively long".
  The trained agent, cloned from them, "through online learning discovered significantly different ways to solve SeqQA
  tasks. Its trajectories are generally shorter and less diverse, suggesting that self-training tends to converge on a subset
  of possible paths" (lines 505 to 509). Figure 5 draws tool categories as boxes and consecutive actions as edges (lines 519
  to 522).
- Law: none stated.
- Sizes: SeqQA tasks "require 7-10 LLM calls (Figure 5)" (line 628).
- Conditions: observed on SeqQA (lines 505 to 509).
- Cannot do: none stated.
- Depends on: P12-5, P12-6.
- Place: section 5.1, lines 505 to 509; Figure 5, lines 519 to 522.

## P12-10. Inference-time scaling: oracle-verified pass@k against majority vote consensus@k (X-068 ai-aviary)
- What it is: several trajectories are sampled for one task and one answer is chosen. With an oracle verifier (pass@k) "if
  you can obtain just one correct answer among k - then it is possible to scale across multiple orders of magnitude". Without
  one, majority voting takes "the consensus response, which requires some natural binning of responses" (lines 296 to 301).
  Unsure and truncated trajectories ("the agent did not submit an answer") are left out of the vote (lines 302 to 303, 529
  to 530). Protein stability uses pass@k "as in protein engineering one typically tests a batch and only keep the most
  successful" (lines 443 to 444). Majority voting "benefits all agents and non-agentic LLMs tested, though it provides more
  benefit to agents. This is likely due to the fact that environment trajectories possess elevated level of stochasticity
  relative to a completion sampled from a non-agentic LLM" (lines 623 to 625).
- Law: "majority voting plateaus more quickly than oracle verification" (lines 301 to 302, citing [116]).
- Sizes: 32 trajectories sampled per task for majority voting (line 442); pass@16 for protein stability (line 458). Gains
  "about 20 percentage points of accuracy on both environments"; the LLM without tools about 10 percentage points "from a much
  lower starting accuracy" (lines 525 to 527); the agent's gain ">0.2" (line 581). "The biggest gains in accuracy are from 0
  to 4 samples, but it continues up to 32 samples" (lines 530 to 531). SeqQA: 945 rollouts; "gains out to 100s of samples,
  giving a final accuracy of 0.89" (lines 541 to 542); inset "from 0.86 to 0.89 from 32 to 945 samples" (lines 579 to 580).
  LitQA2: the Sonnet agent with voting 0.89 on test against 0.67 previously reported (lines 533 to 534); it "plateaus at 90%
  accuracy" (line 583). The 8B agent matches human and previous best "at only one sample", exceeds them at three (lines 535
  to 536). Example vote on one LitQA2 question: counts up to 21 across Option 1, Option 2, Unsure, Failed (lines 563 to 569).
  Error bars by bootstrap resampling (line 586).
- Conditions: "These two environments are less than 200 unique questions, so the trend may continue if we have a larger set
  of unique questions" (lines 531 to 532). Evaluated "on test splits that we neither trained on nor should be in frontier LLM
  training corpus" (lines 514 to 524). Majority voting needs answers that can be binned (line 301); used on the
  multiple-choice environments (lines 513 to 514).
- Cannot do: the 8B agent "cannot match the Sonnet agent if it also uses majority voting on more than one sample" on LitQA2
  (lines 536 to 537).
- Depends on: P12-3 (the unsure option and the failed state).
- Place: section 3.3 "Inference Compute Scaling", lines 296 to 303; section 5.2, lines 511 to 544; Figure 6, lines 555 to
  586; section 6, lines 623 to 626.

## P12-11. Step caps on every rollout (X-068 ai-aviary)
- What it is: rollouts are cut at a maximum number of steps; a trajectory cut before an answer counts as truncated/failed and
  is dropped from the vote ("hitting max allowable steps", line 529).
- Law: none stated.
- Sizes: "All agents are rolled out on the environment for a maximum of 10 steps, with the exception of PaperQA, which
  allowed up to 18 steps" (lines 465 to 466).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P12-10.
- Place: Figure 3 caption, lines 461 to 466; line 529.

## P12-12. Inference cost per task, and the width it makes possible (X-068 ai-aviary)
- What it is: cost per task is reported as the practical measure "especially relevant in a high-throughput setting, in which
  agents are tasked to solve thousands of problems in parallel" (lines 546 to 548). A cheaper model makes very wide voting
  possible: "Using an 8B model reduces the inference costs such that it is feasible to vote amongst 1000 rollouts per task"
  (line 627).
- Law: none stated (prices times tokens).
- Sizes: prices used: Claude 3.5 Sonnet "$3/1M input tokens and $15/1M output tokens"; Llama-3.1-8B "$0.03/1M input and
  output tokens" (lines 588 to 590). Majority voting with the Sonnet agent "requires O($1) per task"; the same SeqQA accuracy
  with the 8B agent "for 100x less cost"; on LitQA2 the 8B agent's voting exceeds single-rollout Sonnet "for 3x less cost"
  (lines 595 to 597). Per SeqQA trajectory: 7 to 10 LLM calls, "$0.07 on average per trajectory" with Sonnet and "$0.00066
  per trajectory" with the 8B agent; human PhD contractors "between $4 and $12 per question" (lines 628 to 631). No token
  counts per trajectory are given.
- Conditions: the 8B price "refers to inference of the vanilla model, we use it as a reasonable estimate for serving a
  EI-trained model" (lines 590 to 592). "While this was not achievable for LitQA2" (line 596).
- Cannot do: none stated.
- Depends on: P12-10, P12-5.
- Place: section 5.3, lines 545 to 597; section 6, lines 627 to 633.

## P12-13. Held-out splits against training-data contamination (X-068 ai-aviary)
- What it is: test sets are chosen so that no model could have seen them: SeqQA test questions "have not been previously
  released, but are created using the same procedure" (lines 375 to 376); "We used splits that were impossible to have been
  scraped in training data. One reason we took this precaution is that websites have re-hosted the LitQA2 benchmark without
  the canary string, so that it is plausibly now in LLM pre-training corpuses" (lines 637 to 639).
- Law: none stated.
- Sizes: see P12-3 (49 held-out LitQA2; 150 SeqQA test).
- Conditions: "The comparisons are not exactly matched between humans and other previous reported results on benchmarks"
  (lines 634 to 635); humans "do not have access to the same tools" (line 640).
- Cannot do: "Ultimately, the test of these language agents is their ability to make novel scientific discoveries and not
  getting high scores on benchmarks" (lines 642 to 644). GSM8K: agents with tools did not improve over zero-shot; the
  authors hypothesise a sequence of calculator calls "is out-of-distribution" (lines 448 to 451); zero-shot 89% against
  Anthropic's 96.5% attributed to chain-of-thought prompting not used (lines 463 to 465).
- Depends on: P12-3.
- Place: sections 4.4, 5.2 and 6, lines 375 to 377, 513 to 515, 634 to 644; Figure 3 caption, lines 461 to 466.

---

# X-087. AiiDA (Pizzi, Cepellotti, Sabatini, Marzari, Kozinsky, arXiv 1504.01163v2, September 2015)

Plain copy: `research-runs/kit-redo-2026-12-07/published-systems/aiida-2015/text.txt`, 1482 lines, read 1 to 1482 (lines
1227 to 1253 acknowledgements, 1363 to 1482 the reference list). Not UTF-8; symbols such as the Angstrom sign and the
"times" sign are lost in extraction.

## P12-14. Automation coupled tightly to storage: the record is written first, the run is made from it (X-087 aiida-2015)
- What it is: "Full reproducibility of calculations requires a tight coupling of automation and storage. Decoupling these two
  aspects leaves the researcher with the error-prone task of manually uploading calculation inputs and outputs to a suitable
  repository, with the additional risk of providing incomplete information. Instead, if the repository is populated first by
  the user with all the information needed to run the simulation, the process of creating the input files and running the
  calculation can be automated and easily repeated. The resulting repositories are therefore necessarily consistent"
  (lines 134 to 146). Each Calculation plugin "contains the code needed to generate the software-specific input files
  starting from the information stored in the AiiDA database" (lines 738 to 740). The paper names four pillars, the ADES
  model: Automation, Data, Environment, Sharing (lines 110 to 111, 115 to 281).
- Law: none stated beyond the quoted rule.
- Sizes: high-throughput screening "requires to automate the computational engines in order to run thousands of simulations
  or more" (lines 65 to 66); screening or parameter sweeps "involving thousands of calculations or more. Running and managing
  them one by one is not feasible" (lines 148 to 151). Context figure: "12 out of the top-100 most cited papers in the entire
  scientific literature worldwide deal with quantum simulations using density-functional theory" (lines 56 to 57).
- Conditions: the main obstacle to shared data is named as effort: researchers "do not have the ability or the time to easily
  collect their own data, convert these to another format, filter and upload them" (lines 83 to 85); "only after having a
  locally deployed automation infrastructure like AiiDA it becomes feasible to populate public repositories efficiently and
  in a uniform format" (lines 983 to 986).
- Cannot do: none stated.
- Depends on: P12-18 (the provenance graph), P12-15 (the daemon).
- Place: sections 1 and 2, lines 68 to 100, 121 to 155; section 6.2, lines 738 to 740; section 7, lines 983 to 986.

## P12-15. A background daemon drives each calculation through a stored state machine (X-087 aiida-2015)
- What it is: a background process "handles the interaction with HPC clusters" and "takes care of all automation tasks"; it
  keeps running when the user logs out; internally "it uses celery and supervisor to manage asynchronous tasks" (lines 321
  to 327). Its "fundamental role" is the life cycle of single calculations, in three main tasks "1) submission of a new job to
  a remote computer, 2) verification of the remote job scheduler state, and 3) retrieval and parsing of the results after a
  job completion. These steps are run independently" (lines 329 to 333). The state is an attribute in the database, "constantly
  updated by the daemon", so the user follows a calculation without connecting to the remote machine (lines 338 to 349).
- Law: state sequence (lines 349 to 361): every calculation starts NEW; "calc.submit()" sets TOSUBMIT; the daemon, on
  discovering a TOSUBMIT calculation, submits it and sets WITHSCHEDULER; "Periodically, the daemon checks the remote scheduler
  state of WITHSCHEDULER calculations and, at job completion, the relevant files are automatically retrieved, parsed and saved";
  the end state is FINISHED, "or FAILED if the parser detects that the calculation did not complete correctly". Transition
  states SUBMITTING, RETRIEVING, PARSING; failure states per stage SUBMISSIONFAILED, RETRIEVALFAILED, PARSINGFAILED.
  Workflows and workflow steps carry states too (RUNNING, FINISHED, ...), the daemon handling "submission of each calculation,
  step advancement, script loading, error reporting" (lines 885 to 889).
- Sizes: the polling period is not stated ("Periodically", line 353).
- Conditions: the daemon must be started (verdi offers "starting/stopping the daemon", line 796).
- Cannot do: none stated.
- Depends on: P12-16 (transports and schedulers), P12-18.
- Place: section 4.1, lines 319 to 361; Figure 2, lines 342 to 347; section 6.4, lines 885 to 889.

## P12-16. Calculations on one machine grouped into one remote connection (X-087 aiida-2015)
- What it is: "If several calculations are running on the same machine, they are grouped in order to open only one remote
  connection and avoid to overload the remote cluster" (lines 334 to 336).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P12-15.
- Place: section 4.1, lines 334 to 336.

## P12-17. One abstract API for transports and schedulers, with a plugin per kind (X-087 aiida-2015)
- What it is: the steps of remote work ("job preparation, submission, status check, and results retrieval") "are repetitive
  and independent of the specific simulation tool. Therefore, remote management tasks can be abstracted into an Application
  Programming Interface (API) and automated" (lines 125 to 132). Generic job attributes "valid for any scheduler (wall clock
  time, maximum required memory, name of the output files, ...) are stored in a common format" (lines 371 to 372); a scheduler
  plugin converts them "to the specific headers to be written at the top of the scheduler submission file" and says how to
  submit a job and read its state (lines 379 to 382). The transport API lists "connection open and close, file upload and
  download, file list, command execution" (lines 388 to 391). The plugins for a computer are "specified only once, when user
  configures for the first time a new remote computer" (lines 400 to 402). The plugin approach applies equally to codes and
  data types: "A plugin is simply a python module file ... sitting in an appropriate folder; AiiDA automatically detects the
  new module and uses it" (lines 728 to 731, 786 to 788).
- Law: none stated.
- Sizes: scheduler plugins provided: Torque, PBS Professional, SLURM, SGE or its forks (lines 383 to 384); transport plugins:
  local (Python os and shutil) and ssh (SFTP for files, paramiko) (lines 391 to 398). Inspiration named: Open Grid Forum,
  DRMAA, SAGA, UNICORE, gc3pie (lines 375 to 378).
- Conditions: the local transport is "to be used if AiiDA is installed on the same cluster on which calculations will be
  executed" (lines 392 to 393).
- Cannot do: none stated.
- Depends on: P12-15.
- Place: section 2 "Remote management", lines 125 to 132; section 4.2, lines 363 to 402; section 6.2, lines 725 to 788.

## P12-18. Provenance as a directed acyclic graph in which every change of data is a calculation node (X-087 aiida-2015)
- What it is: "any calculation acts as a function ..., performing some manipulation on a set of input data to produce new data
  as output" (lines 409 to 411). Calculation and Data are nodes joined by "directional and labeled links"; "Direct links
  between Data nodes are not allowed: any operation (even a simple copy) converting data objects to other data objects is a
  function and must thus be represented by an intermediate Calculation node" (lines 413 to 418). A third node kind, Code, is
  the executable; each Calculation has a set of Data nodes and a Code node as input (lines 418 to 421). Output Data can feed new
  calculations, so the graph chains initial data to final results "through all the intermediate steps" (lines 421 to 456).
  Link labels distinguish the different inputs of one calculation (lines 512 to 514). Partly inspired by the Open Provenance
  Model (lines 407 to 409). The automatic storage of provenance during execution "provides an implicit documentation of the
  logic behind the results" (lines 231 to 232).
- Law: "The graph is acyclic because links represent a causal connection, and therefore a loop is not allowed" (lines 456 to
  457).
- Sizes: Figure 3 example: inputs a structure (diamond, alat = 3.5), parameters (cutoff = 50Ry), code (pw.x on a named
  machine), a pseudopotential, k-points (MP grid 6x6x6); calculation walltime = 1h; outputs parameters (energy = -8Ry) and a
  structure (alat = 3.7) (lines 427 to 452).
- Conditions: "a final relaxed crystal structure is of limited use without knowing how it was obtained" (lines 179 to 181).
- Cannot do: none stated.
- Depends on: P12-19 (how the graph is stored).
- Place: section 2 "Provenance", lines 175 to 183; section 5.1, lines 404 to 457; Figure 3, lines 427 to 452.

## P12-19. The graph stored as three tables: nodes, links, and typed key-value attributes (X-087 aiida-2015)
- What it is: storing one file per node and one file of links "is clearly not efficient for querying, because in the absence
  of a suitable indexing system every search requires disk access to each file" (lines 468 to 472). AiiDA uses a SQL database:
  DbNode (integer PK, UUID, a "type" string, label, creation and modification time, owner), DbLink (input PK, output PK, a
  label), DbAttribute (one row per attribute of a node) (lines 499 to 550). DbAttribute is a modified Entity-Attribute-Value
  table with "one column for each of the basic datatypes that we want to consider: boolean values, integers, reals, strings and
  date/times", plus a datatype column; "in exchange of a few bytes of extra information for each attribute, queries become
  efficient" and the schema need not change for a new attribute (lines 1274 to 1290). Lists and dictionaries are stored flat:
  a reserved separator (a dot) joins names; a parent entry of type dict or list stores the number of elements, "useful both for
  consistency checks and to be able to efficiently filter dictionaries of a given length"; this extends to any depth (lines
  1293 to 1333). Other tables: DbUser, DbGroup, DbComputer, DbAuthInfo, DbWorkflow, DbWorkflowData, DbWorkflowStep, DbPath
  (lines 584 to 600).
- Law: the alternative of storing a list as a JSON string makes a search for a value inside it "a task with O(n) complexity
  and, moreover, with a quite large prefactor because each string must be deserialized" (lines 1300 to 1305). "The final
  choice of the backend depends on a tradeoff between usability, storage speed and size, and query efficiency" (lines 1271 to
  1273); "the database must be suitably configured for the specific type of data and queries that are most likely expected"
  (lines 472 to 474).
- Sizes: five value columns plus a datatype column (lines 1279 to 1282). Backends: MySQL and PostgreSQL fully supported;
  SQLite "not suited for multiple concurrent accesses, and its usage is limited to testing purposes" (lines 480 to 496).
  Figure 5 example rows: num_cpus 48, queue_name "private", energy -13.736229 (lines 518 to 532).
- Conditions: the flat list model "is efficient for storing and querying small lists, should not be used for large arrays"
  (lines 1333 to 1337). The choice of SQL was made "After benchmarking different solutions" (lines 479 to 481; Appendix A.1);
  no benchmark figures are given.
- Cannot do: SQL columns are fixed at schema creation, "a strong limitation for applications that require a variable set of
  properties", which the EAV table works around (lines 1262 to 1265).
- Depends on: P12-18.
- Place: section 5.2, lines 459 to 600; Figures 4 and 5, lines 485 to 536; Appendix A.1, lines 1255 to 1337.

## P12-20. Stored nodes are immutable; a separate table holds what the user may change; a sandbox before storing (X-087 aiida-2015)
- What it is: "we enforce that attributes cannot be modified after the respective node has been permanently stored (for
  example, we do not want the number of CPUs of a calculation to be changed after the calculation has been stored and
  executed)" (lines 567 to 572). User tags for search go into DbExtra, "identical to the DbAttribute table", "not used
  internally by AiiDA, and is at complete disposal of the user" (lines 573 to 578). Before storing, a Node can be built and used
  "by keeping the files in a temporary sandbox folder, and the attributes in memory" - useful "to test the generation of the
  input files by AiiDA without the need to store test data in the database. Only after the node.store() call, all the data is
  permanently stored ... and no further modifications are allowed"; links are cached the same way (lines 706 to 716).
- Law: none stated beyond the rule quoted.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P12-19.
- Place: section 5.2, lines 567 to 578; section 6.1, lines 706 to 716.

## P12-21. A transitive-closure table, kept up to date by triggers, for path queries over the provenance (X-087 aiida-2015)
- What it is: a query specific to graphs is "given two nodes, to determine the existence of a path connecting them"; it matters
  because "the number of intermediate steps (i.e., Calculation nodes) between a structure data node and the final result can be
  large and not even predictable (e.g., if multiple restarts are required" (lines 609 to 616). Instead of a graph database with
  its own query language, AiiDA keeps in SQL a table DbPath that "lists the 'paths', i.e., all pair of nodes ('parent' and
  'child') that are connected together in the graph through a chain of links", "automatically updated every time a link is
  added, updated or removed ... by means of database triggers" for SQLite, MySQL and PostgreSQL (lines 618 to 639). Node
  methods give all parents and children through it (lines 721 to 723).
- Law: update on a new link A to B (Appendix A.2, lines 1349 to 1361): query the closure for all parents of A and children of
  B; add paths "A to B; each parent of A to B; A to each child of B; and each parent of A to each child of B". Each path row also
  stores the PKs of the three path rows used to make it (parent of A to A, A to B, B to its child), which "guarantee the
  possibility of implementing an efficient algorithm to update the transitive closure table not only on creation of new links,
  but also in the case of link removal: without them, the whole table would need to be regenerated from scratch at every
  deletion". Inspired by Dong, Libkin, Su, Wong [41] (line 639).
- Sizes: "The size of the table can in general become very large; however, in Material Science applications, we typically do
  not have a single dense graph where all nodes are interconnected; instead, one often creates many small graphs ... This means
  that the size of the DbPath table will remain roughly linear in the number of nodes in the graph" (lines 642 to 647).
- Conditions: holds for many small sparse graphs (lines 643 to 647); costs extra disk space (lines 641 to 642). Chosen "After
  benchmarking ... as a good compromise between storage and query efficiency" (lines 647 to 649); figures not given.
- Cannot do: a single dense interconnected graph would make the table "very large" (lines 642 to 644).
- Depends on: P12-18, P12-19.
- Place: section 5.3, lines 602 to 649; Figure 6, lines 624 to 630; section 6.1, lines 721 to 723; Appendix A.2, lines 1339 to
  1361.

## P12-22. Database for what is queried, files for what is large; a file-keeping policy that still records what was deleted (X-087 aiida-2015)
- What it is: attributes in the database buy query speed "at the price of disk space ... and of efficiency in regular operations
  (retrieving a large list from the database is slower than retrieving a file containing the same list). For large matrices,
  therefore, a threshold exists above which the advantages of faster query speed are not justified anymore" (lines 652 to
  660). Large data whose single entries are rarely queried go to files; "This is especially appropriate when the data should
  be used as an input to another calculation and a fast read access is required" (lines 660 to 665). Every new node gets its own
  subfolder in a file repository (lines 667 to 671). The choice is made per Data or Calculation subclass (lines 673 to 677):
  ArrayData stores arrays as compressed numpy files with name and size as queryable attributes; ParameterData stores every
  key/value as an attribute and no files; RemoteData is a placeholder holding only the absolute path of a remote folder "to keep
  the full data provenance, for instance if a calculation is restarted using the content of that remote folder"; FolderData
  stores files permanently (lines 749 to 773). File-keeping policy: "much of the data is required only temporarily (e.g., for
  checkpointing) and can be discarded"; "a code-dependent file-storage policy (optionally customizable by the user) must be
  adopted to categorize each output file. Anyhow, the existence of intermediate files should be recorded, so that the logical
  flow of calculations is persisted even when restart files are deleted. If the platform ensures reproducibility of
  calculations, it is straightforward to regenerate the intermediate files" (lines 160 to 170). For "ultimate
  reproducibility", store "reference virtual machines or Docker images with the code executables" (lines 171 to 173).
- Law: the threshold rule above (lines 659 to 660); its value is not stated.
- Sizes: none stated.
- Conditions: StructureData keeps coordinates as attributes, "(For very large structures, a different data model may be more
  efficient.)" (lines 775 to 779).
- Cannot do: none stated.
- Depends on: P12-19, P12-14.
- Place: section 2 "Storage", lines 160 to 173; section 5.4, lines 651 to 677; section 6.2, lines 749 to 784.

## P12-23. Workflows: steps in sequence, the calculations of a step in parallel, the next step released when all have finished (X-087 aiida-2015)
- What it is: "A workflow specifies a dependency tree between calculation steps, that may not be defined at the start, but
  depend on intermediate results (e.g., an iterative convergence with an unpredictable number of iterations). Therefore, the
  infrastructure should automatically generate dependent calculations only when their inputs are available from earlier steps,
  evaluating dependencies at run-time" (lines 222 to 228). In AiiDA: "workflows are subdivided into a number of steps. One or
  more calculations can be associated to each step; these are considered to be independent and are launched in parallel.
  Instead, different steps are executed sequentially ... each 'parent' step must specify the step to be executed next. The
  execution of the 'child' step is delayed until all calculations associated to the parent have completed ... dependency
  relationships are defined only between steps. Dependencies between calculations are implicit" (lines 841 to 849). A step may
  run any Python, to convert a parent's outputs into new inputs (lines 851 to 855). "a step can define itself as the next step
  to be executed, providing support for loops (even conditional ones, where the number of iterations depends on the
  calculations results)" (lines 855 to 857). Implementation: a Workflow class; steps are methods marked "@step";
  "self.next()" takes the name of the following step; "The name is stored in the database, and the corresponding method is
  executed by the daemon only when all calculations and subworkflows of the current step have finished" (lines 875 to 883).
- Law: the barrier rule quoted above (lines 846 to 847, 881 to 883).
- Sizes: none stated.
- Conditions: use cases named: "parameter convergence, restarts in molecular dynamics simulations, multi-scale simulations,
  data-mining analysis", results of one code as inputs to others (lines 828 to 830).
- Cannot do: none stated.
- Depends on: P12-15 (the daemon advances steps), P12-24.
- Place: section 2 "Scientific workflows", lines 219 to 232; section 6.4, lines 824 to 889.

## P12-24. Sub-workflows: a workflow reused whole inside the step of another (X-087 aiida-2015)
- What it is: "within each step, the user can associate not only calculations, but also subworkflows. The advantage is the
  possibility to reuse existing workflows that perform specific tasks, so as to develop only missing features" (lines 859 to
  864). Example: workflow "A" runs one DFT calculation "implementing code-specific restart and recover routines in order to make
  sure convergence is achieved"; workflow "B" (equation of state at several volumes) reuses "A" as a subworkflow; "B" can be a
  subworkflow of "C" that compares equations of state at different levels of approximation (lines 864 to 871). "The
  combination of parallel and serial execution, conditional loops, and modularity, makes the workflows general enough to support
  any algorithm" (lines 871 to 873).
- Law: none stated.
- Sizes: three levels in the example (lines 864 to 871).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P12-23.
- Place: section 6.4, lines 859 to 873.

## P12-25. Errors recognised and remedied automatically: a restart sub-workflow relaunches a crashed calculation with other parameters (X-087 aiida-2015)
- What it is: at high throughput "The infrastructure must be able to deal with potential errors arising during the
  computations, trying to automatically recognize and remedy these whenever possible" (lines 153 to 155). In the CMST workflow
  "An automatic restart procedure is implemented as a subworkflow to automatically relaunch any calculation that crashed using
  different numerical parameters ... (e.g. using a different initial guess for the wavefunctions or a different convergence
  algorithm)" (lines 1077 to 1080). The parser decides FAILED "if the parser detects that the calculation did not complete
  correctly" (lines 357 to 358). Long-term aim: delegate to AiiDA "dealing with code-specific errors or restarts" (lines 894 to
  896).
- Law: none stated.
- Sizes: none stated.
- Conditions: the remedies are code-specific, written in the workflow (lines 864 to 866, 894 to 896).
- Cannot do: none stated.
- Depends on: P12-24, P12-15.
- Place: section 2, lines 148 to 155; section 9.1, lines 1077 to 1080; section 6.4, lines 864 to 866, 891 to 896.

## P12-26. Finding and re-running everything that used a faulty input, through the provenance (X-087 aiida-2015)
- What it is: verification and validation tests are automated as workflows, run "with minimal user intervention, as soon as a
  new pseudopotential file (or family of pseudopotentials) is available. If a pseudopotential is discovered to be inaccurate,
  one can easily find and flag all calculations that were performed with it. One can then easily run again all affected
  calculations with an improved pseudopotential with minimal effort, since each calculation stored in AiiDA is reproducible and
  the provenance of the data is available" (lines 1063 to 1070). Recording "the code performance and the data accuracy" when
  benchmarking several versions of a code serves "to detect code errors and bypass bottlenecks" (lines 1089 to 1093).
- Law: none stated.
- Sizes: the CMST workflow uses "the 15-point protocol": it refines the lattice parameter a0 "by fitting a Birch-Murnaghan
  equation of state to 15 calculations performed at different volumes" (lines 1073 to 1077). It reproduced published results
  for one pseudopotential family and computed the same for another using cutoffs "40 Ry for the wavefunctions and 200 Ry for the
  charge density", "a shifted 32x32x32 k-mesh" and smearing "of 2 mRy" (lines 1081 to 1086). Table 1: 30 elemental solids, FCC,
  BCC and SC structures; a0 in Angstrom, B0 in GPa, energy differences in eV (lines 1107 to 1177; the table's columns are
  interleaved in the plain copy).
- Conditions: needs every calculation reproducible and its provenance stored (lines 1069 to 1070).
- Cannot do: none stated.
- Depends on: P12-18, P12-21, P12-23, P12-25.
- Place: section 9.1, lines 1060 to 1086; section 9.2, lines 1088 to 1097; Table 1, lines 1107 to 1177.

## P12-27. Queries by type, attribute and linked-node attribute, over an unknown number of links (X-087 aiida-2015)
- What it is: a Python QueryTool states a query "in a high-level format": filter by node type, by an attribute or DbExtra value,
  "or to filter by a specific attribute in one of the linked nodes"; queries "can also take advantage of the transitive closure
  table, setting filters on attributes of nodes connected to the one of interest by an unknown number of intermediate links
  (e.g., if the result of the calculation was obtained after an unknown number of restarts)" (lines 902 to 912). Example: all
  crystal structures with iron and oxygen and cell volume above X, used as input to a sequence of calculations with codes Y and
  Z to obtain the phonon band structure, whose lowest phonon frequency is positive, with the LDA functional (lines 913 to 923).
  Requirement stated: "It must be possible to efficiently query any attribute (number, string, list, dictionary, . . . )
  associated to a graph node. Queries that traverse the graph to assess causal relationships between nodes must also be
  possible. A graph database backend is not required if the requirements above are satisfied" (lines 195 to 200).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P12-19, P12-21.
- Place: section 2 "Database", lines 185 to 200; section 6.5, lines 898 to 925.

## P12-28. Local private instances, partial export and import, and identity by UUID (X-087 aiida-2015)
- What it is: each user or group installs "their own local AiiDA instance"; its data "remain private"; a portion of the database
  can be exported to a file and imported into another instance, so several groups "may contribute to a common repository ...
  while retaining their private portions" (lines 954 to 963). To avoid conflicts each node gets a UUID "as soon as it is locally
  created", because the auto-incrementing integer PK "is not preserved when a node is transferred to a different database"
  (lines 963 to 969). "at import time, it is only verified whether a node with the same UUID already exists before including its
  contents in the database" (lines 974 to 976). Results can be shared "by exchanging just the UUID of the nodes stored on the
  public repository, rather than sending actual scripts or files" (lines 978 to 979). Exporters send "the computed structures as
  well as the full tree of calculations that generated them" (lines 1190 to 1192).
- Law: RFC 4122 UUIDs: "the probability that two different UUIDs generated in different space and time locations can be assumed
  to be zero" (lines 971 to 973).
- Sizes: none stated.
- Conditions: data access policies: private by default, sharing "with minimal effort, when desired" (lines 252 to 256).
- Cannot do: "The standardization of the formats produced by different codes ... is outside the scope of the AiiDA project"
  (lines 988 to 990).
- Depends on: P12-18, P12-19.
- Place: section 7, lines 948 to 1008; section 9.4, lines 1183 to 1192.

## P12-29. Common formats by hub and spoke, and common data classes shared across codes (X-087 aiida-2015)
- What it is: "Even when multiple standards exist, a hub-and-spoke configuration can be envisaged, where each new code has the
  task to provide the data in an established format"; ontologies (names, physical units, meaning of stored quantities) "are
  field-specific and their definition must be community-driven" (lines 263 to 271). Results from different codes "often require
  the same post-processing or visualization algorithms. These data types ... should be stored in the same common format"
  (lines 234 to 245). AiiDA ships "default" plugins for common data structures, "which can be seamlessly reused in different
  codes", with importers and exporters; workflows common to many codes can be written "even before a standardization of data
  formats takes place" (lines 991 to 999). A common API for importers and exporters of crystal structures, with plugins for
  ICSD, COD, MPOD and TCOD (lines 1004 to 1008). Repository pipelines: "If formats and ontologies are established, the platform
  must simply convert the data and its provenance in the specified format" (lines 275 to 281).
- Law: none stated.
- Sizes: none stated.
- Conditions: depends on formats and ontologies being established (lines 277 to 279).
- Cannot do: standardisation itself is outside the project's scope (lines 988 to 990).
- Depends on: P12-17 (plugins).
- Place: section 2 "Data analytics", "Standardization", "Repository pipelines", lines 234 to 281; section 7, lines 988 to
  1008.

## P12-30. Duplicate inputs caught by checksum; inputs chosen by family (X-087 aiida-2015)
- What it is: on upload, pseudopotentials "are parsed to discover to which element they correspond, and an attribute is added
  for later querying. Moreover, the MD5 checksum of the file is calculated and stored, to avoid to store twice the same
  pseudopotential in the database" (lines 1035 to 1039). A command groups all files of a folder into a "family"; at run time
  AiiDA is asked "to simply select the appropriate pseudopotentials from a family, rather than manually selecting the
  pseudopotentials one by one" (lines 1039 to 1044). Earlier runs made outside the system can be imported (a PwImmigrant class,
  lines 1022 to 1024).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P12-19.
- Place: section 8, lines 1022 to 1044.

Also in X-087 and not written as separate entries (no cause and effect of how work is organised beyond the above): the user
interfaces (command-line tool with completion and inline help, scripts, an interactive shell; lines 790 to 822); the
documentation built from docstrings and a unit-test suite "covering the different components" (lines 927 to 946); the codes
supported at first (Quantum ESPRESSO executables, codtools, GPAW and through ASE further codes; lines 1010 to 1052); the
example applications of functional development and of ABO3 perovskite screening in the quasi-harmonic approximation (lines
1088 to 1104, 1179 to 1181).

---

# X-110. P5: the leads of the earlier round, `research-tree/build/units/kit-speed/prior/` (1 December 2026)

Five files, read whole: `P1.md` 154 lines, `P2.md` 163, `P3.md` 92, `S1.md` 98, `S2.md` 121 (628 lines). What they are, in
their own words: every file opens "collected from page summaries by a small model, not from readings; leads only.
Conclusions once drawn from this file were withdrawn" (P1.md line 3, P2.md 3, P3.md 3, S1.md 3, S2.md 3). Each entry in them
is marked "from a summary" (a fetch tool's summary of an abstract or a web page) unless a phrase is in quotation marks, which
are the source's words as the summary relayed them (P1.md 5 to 9; P2.md 7; P3.md 5 to 6; S1.md 5; S2.md 5). No figure of
gain was kept by their collector. So every entry below is a second-hand account of a mechanism, at two removes from the
source; the law, sizes and conditions are what the lead file states, with its place, and are not checked against the
sources. One entry per mechanism the files describe; the one-line names in each file's "Others" list are given at the end of
the file's part as a list, because the files give only a title or a snippet line for them.

## From P1.md: running agent steps in parallel or ahead of time

## P12-31. Out-of-order speculative execution of agent actions while a slow tool runs (X-110 P5, P1 TomasuLLM)
- What it is: while a long tool (compiler, test suite, repository command) runs, the agent drafts future actions; each runs
  ahead in an isolated copy-on-write sandbox; dependencies and effects are traced; "results commit in original trajectory
  order only after validation against committed state"; borrowed from out-of-order CPUs (P1.md 16 to 18).
- Law: "the speedup scales with tool latency, so little for fast tools" (the abstract, as relayed; P1.md 19 to 20).
- Sizes: none stated.
- Conditions: assumes (the collector's inference) future actions predictable enough and effects isolable and traceable
  (P1.md 22).
- Cannot do: "the no-false-accept result is empirical over audited records, not a guarantee" (P1.md 20 to 21).
- Depends on: none in the file.
- Place: P1.md lines 13 to 23 (arXiv 2609.38201; abstract only).

## P12-32. One-step lossless speculation of a slow actor's response (X-110 P5, P1 Speculative Actions)
- What it is: the slow authoritative actor issues the real call and returns a future; a fast speculator guesses the response
  (top-k); for each guess the next state is computed and the next call launched early into a cache; on arrival the real
  response is compared; "a match commits that branch, a miss discards all and goes on sequentially" (P1.md 29 to 31).
- Law: lossless "when side effects are none or reversible" (P1.md 32).
- Sizes: none stated (repository: 13 commits, P1.md 27).
- Conditions: the analysis "assumes exponential latencies, independent draws, negligible transition time; a non-zero chance
  the guess is right; pre-launched calls reversible" (P1.md 36 to 37).
- Cannot do: one step only ("multi-step left as future work"); wrong guesses waste calls and tokens, "cost grows with
  guesses"; strict matching counts synonyms or reordered parameters as misses; irreversible actions need rollback; the lossy
  variant (last-write-wins) "settled in a poor local optimum and its token use grew fast" (P1.md 32 to 35).
- Depends on: none in the file.
- Place: P1.md lines 25 to 37 (arXiv 2510.04371; from a summary of the HTML page).

## P12-33. Tool calls predicted from recurring patterns and run while the model generates (X-110 P5, P1 PASTE)
- What it is: concrete future tool invocations are predicted "from recurring tool-call patterns" and run while the model is
  still generating; results are kept isolated until the model confirms; speculative tools and model sessions are scheduled
  jointly "so the GPU does not become the bottleneck" (P1.md 43 to 45).
- Law: none stated. Sizes: none stated.
- Conditions: assumes recurring, predictable call patterns and results safe to hold isolated (P1.md 46).
- Cannot do: limits "not stated on the page"; the search snippet and the abstract "gave different headline numbers" (P1.md 46
  to 48).
- Depends on: none in the file.
- Place: P1.md lines 39 to 48 (arXiv 2603.18897; abstract only).

## P12-34. A planner's dependency graph of calls, dispatched as soon as inputs exist (X-110 P5, P1 LLMCompiler)
- What it is: (1) a planner turns the query into tasks with dependencies (a graph); (2) a task-fetching unit hands a task to
  the executor "as soon as its inputs exist"; (3) ready tasks run in parallel; (4) results can return to the planner for
  replanning. A `--stream` option sends tasks on "immediately after their generation"; otherwise the executor waits for the
  whole plan (P1.md 54 to 58). The same system is described again in S1.md 62 to 65 (see P12-81).
- Law: none stated. Sizes: repository 53 commits (P1.md 52 to 53).
- Conditions: "calls are side-effect-light function calls with clean data dependencies" (P1.md 62).
- Cannot do: (inferred by the collector) a step whose arguments depend on a result the planner cannot name in advance needs
  another planning round; prompts tuned for one older model family; logging not supported for one serving engine (P1.md 59
  to 61).
- Depends on: none in the file.
- Place: P1.md lines 50 to 62 (arXiv 2312.04511).

## P12-35. A manager's dependency-aware plan, one isolated work tree per subtask, merge with test verification (X-110 P5, P1 CAID)
- What it is: "a central manager builds a dependency-aware plan; delegates subtasks to agents; each works in its own isolated
  workspace (git worktree); work is committed on branches; integration by git merge with executable test verification"
  (P1.md 66 to 67).
- Law: none stated. Sizes: none stated.
- Conditions: (inferred) subtasks with dependencies nameable up front; tests exist; a git repository (P1.md 69).
- Cannot do: "the page says nothing on cost, latency or conflict resolution" (P1.md 68 to 69).
- Depends on: none in the file.
- Place: P1.md lines 64 to 69 (arXiv 2603.21489; abstract only).

## P12-36. One shared workspace with versioned reads and optimistic write admission (X-110 P5, P1 STORM)
- What it is: a manager splits work into sub-tasks "with disjoint primary file sets"; all workers share one workspace; every
  read returns the file's version; "a write is accepted only if every file read still has the same version (optimistic
  concurrency)"; a rejected write returns current content, a diff and the stale dependencies; "a short reservation stops
  repeat clashes"; workers leave intent comments; only the manager commits and runs tests (P1.md 75 to 78).
- Law: the admission rule quoted above. Sizes: repository 11 commits; needs Python 3.12, Docker (P1.md 73 to 74).
- Conditions: fails on "small self-contained repositories (decomposition overhead; one agent far better), and tasks with
  disjoint files (plain work trees better); more workers on overlapping decompositions add contention; one agent stays
  cheaper"; assumes the manager can partition the work well (P1.md 81 to 83).
- Cannot do: writes through the shell are not mediated; concurrent shell commands not serialised; "file-level granularity
  gives false rejections and hot files"; "semantic errors that compose badly pass the check" (P1.md 79 to 80).
- Depends on: none in the file.
- Place: P1.md lines 71 to 83 (arXiv 2605.20563).

## P12-37. Asynchronous function calls with an interrupt into the generating model (X-110 P5, P1 AsyncLM)
- What it is: the model keeps generating after issuing a call; several calls run at once; when one returns "an interrupt
  notifies the model in flight, by an in-context protocol"; the model is fine-tuned for the interrupt format and the engine
  modified (P1.md 87 to 89). A related 2026 paper claims the same "with no model change and no change to the standard call
  protocol" (snippet only; P1.md 91 to 93).
- Law: none stated. Sizes: none stated.
- Conditions: needs a model that can be fine-tuned and interrupted (P1.md 90).
- Cannot do: (inferred) work with a hosted model that cannot be fine-tuned or interrupted; "Page discusses no failure cases"
  (P1.md 90).
- Depends on: none in the file.
- Place: P1.md lines 85 to 93 (arXiv 2412.07017; arXiv 2605.15077).

## P12-38. A tool started on partial decoded output, fed piece by piece (X-110 P5, P1 Conveyor)
- What it is: a tool plugin declares the token pattern that starts a call; a shared parser watches decoded tokens; on the
  indicator the tool starts in a separate process and receives completed data pieces by pipe; "the tool waits for a complete
  unit before running" (P1.md 98 to 100).
- Law: "gain depends on tool time against decoding time (light tools gain nothing; the bound is the longer of the two)"
  (P1.md 102 to 103).
- Sizes: each tool needs a plugin "(20 to 40 lines)"; repository 80 commits (P1.md 97, 103).
- Conditions: the next generation depends on the tool result; "test workloads synthetic, small open models" (P1.md 104).
- Cannot do: tools needing the whole input before starting; variable-latency internet tools are noisy (P1.md 101 to 103).
- Depends on: none in the file.
- Place: P1.md lines 95 to 104 (arXiv 2406.00059).

## P12-39. Cache eviction and prefetch by steps-to-execution in an agent step graph (X-110 P5, P1 KVFlow)
- What it is: the workflow is an "agent step graph"; each agent gets a steps-to-execution value; eviction drops the agents
  "furthest from running (dynamic suffixes first) instead of least recently used"; evicted fixed-prompt cache is kept in host
  memory; while one agent runs, the cache for the next agents is loaded back in background threads (P1.md 109 to 111).
- Law: the eviction order quoted above. Sizes: none stated.
- Conditions: "the agent graph is known in advance and agents' fixed prompts are shared"; only for a self-hosted serving
  engine (P1.md 114 to 115).
- Cannot do: "prefetch can still stall when the transfer outlasts the previous agent (high concurrency, bus contention)"; the
  fixed versus dynamic prompt boundary "must be marked or guessed"; "gains shrink with long outputs"; out of scope when GPU
  memory is exhausted (P1.md 112 to 114).
- Depends on: none in the file.
- Place: P1.md lines 106 to 115 (arXiv 2507.07400).

## P12-40. Named semantic variables let the server see call-to-call data flow (X-110 P5, P1 Parrot)
- What it is: calls are annotated with named input and output variables; the service does data-flow analysis; "dependent
  calls are scheduled together without a client round trip; calls with a shared prefix are grouped" (P1.md 121 to 123). Named
  again in S1.md line 83.
- Law: none stated. Sizes: repository 264 commits; "research prototype, not actively maintained" (P1.md 119 to 120).
- Conditions: needs its own serving engine (P1.md 123 to 124).
- Cannot do: (inferred) help when application code hides dependencies from the service (P1.md 123).
- Depends on: none in the file.
- Place: P1.md lines 117 to 124 (arXiv 2405.19888).

## P12-41. Declared, versioned intents admitted by a deterministic control plane (X-110 P5, P1 Claim Plane)
- What it is: "each worker declares a versioned intent (base commit, resources, operations) before writing; a deterministic
  control plane admits compatible intents, serialises overlaps, fails closed; an undeclared write triggers re-admission"
  (P1.md 127).
- Law: none stated. Sizes: "Evaluated on six pairs only; the author says too small to compare" (P1.md 127).
- Conditions: "Assumes accurate declared intents" (P1.md 127).
- Cannot do: see sizes.
- Depends on: none in the file.
- Place: P1.md line 127 (arXiv 2607.21909; abstract only).

## P12-42. Patches that pass alone and fail together; a message describing the concurrent change (X-110 P5, P1 Passes Alone, Fails Together)
- What it is: patches pass alone but break once combined "when one changes an interface another relies on"; "a message
  describing the finished concurrent change recovered most failures in constructed tasks" (P1.md 128).
- Law: none stated. Sizes: none stated.
- Conditions: "the authors say constructed rates do not estimate real frequency" (P1.md 128).
- Cannot do: see conditions.
- Depends on: none in the file.
- Place: P1.md line 128 (arXiv 2609.25396; abstract only).

## P12-43. Parallel agents without an orchestrator on a shared codebase (X-110 P5, P1 ParallACT)
- What it is: "parallel agents without an orchestrator do worse than one agent given both tasks, worst when tasks conflict;
  telling them a peer exists does not help; a channel helps little and costs tokens" (P1.md 129).
- Law: none stated. Sizes: none stated.
- Conditions: worst when tasks conflict (P1.md 129).
- Cannot do: none stated.
- Depends on: none in the file.
- Place: P1.md line 129 (arXiv 2611.00314; abstract only).

## P12-44. A small drafter runs mined macros on a snapshot; commit only on a match (X-110 P5, P1 Speculative Macro Commit)
- What it is: "a small drafter runs predicted chains on an environment snapshot; macros mined from past traces; commit only
  if the big model's next call matches the drafter's first" (P1.md 130).
- Law: the commit rule quoted. Sizes: none stated.
- Conditions: "Assumes snapshots and recurring patterns" (P1.md 130).
- Cannot do: "the abstract states a small loss in task completion on one benchmark" (P1.md 130).
- Depends on: none in the file.
- Place: P1.md line 130 (arXiv 2609.03236; abstract only).

P1.md "Others, one line each" (lines 132 to 143), search snippets only: KVCOMM (cache reuse for the same text under different
agent prefixes by correcting an offset; training-free); PrefillShare (several task models share one prefill and cache; decode
parts need fine-tuning); DroidSpeak (cache reuse across models of one architecture, recomputing selected layers); TokenDance,
GraniKV (titles only); PBKV, CacheScout (prediction-based cache eviction); Speculate with Memory and Nichols et al.
(speculation with memory of past trajectories); Speculative Interaction Agents; Second Thought (reasoning in parallel while
acting); Revisable by Design (streaming execution with revision alongside); Task-Decoupled Planning; SGLang RadixAttention
(prefix-tree cache keyed on token sequence). P1.md "Not found" (lines 145 to 154): no published method measuring or cutting a
helper's minutes before its first write; none for helpers of one job slow together; none grouping short pieces into one helper
session ("only workflow engines (part P3) address this"); none saying when a piece is too short to hand out; no reuse of
finished agent work keyed by inputs; no full text read.

## From P2.md: tools in use

## P12-45. A script-run fan-out with results held outside the conversation, prefix-sharing hold, and positional replay (X-110 P5, P2 Claude Code dynamic workflows)
- What it is: a model-written JavaScript script runs in a runtime separate from the conversation; `agent()` starts one helper,
  `pipeline()` one per item, `parallel()` a set; "Intermediate results stay in script variables, so the coordinating session's
  context holds only the final answer"; the runtime records each helper's result; "relaunching the script replays helpers in
  start order and returns saved results for completed ones" (P2.md 17). Matching helpers in one fan-out: Claude Code "holds
  all but the first until the first agent's response begins, then releases the held agents together so their first requests
  read the shared prefix instead of each processing it uncached" (P2.md 18).
- Law: replay identity "is by prompt text and start order" (P2.md 21); quoted: "If a script starts A, B, C, and D in that order
  and B is **Failed**, relaunching returns A from cache and runs B, C, and D again" (P2.md 20).
- Sizes: hold capped by default at 5000 ms; cache 5 minutes unless set to 1h; up to 16 concurrent helpers by default (fewer
  with fewer CPUs); 4,096 items per call; 1,000 helpers per run; a stalled helper restarted from the same prompt up to five
  times (P2.md 18 to 20).
- Conditions: the hold applies to helpers sharing "model, effort, type, tools, schema and directory" (P2.md 18).
- Cannot do: no mid-run user input; the script has no file or shell access; a stalled restart "starts without the stalled
  attempt's transcript. Files the stalled attempt already changed stay changed, and the tokens it spent stay in the run's
  total"; reordering helpers reruns everything after (P2.md 20 to 21).
- Depends on: none in the file.
- Place: P2.md lines 13 to 22 (vendor documentation; page text).

## P12-46. What a fresh helper loads at start; fork against fresh; worktree isolation (X-110 P5, P2 Claude Code subagents)
- What it is: a non-fork helper starts with "its own system prompt plus environment details, the delegation prompt, the whole
  CLAUDE.md hierarchy, a git status snapshot and any preloaded skills; conversation history does not carry over. A fork
  inherits the parent's conversation instead" (P2.md 28). `isolation: worktree` runs a helper in a temporary worktree
  "branched from the default branch, not from the parent's HEAD"; background sessions run as processes under a supervisor;
  an idle unattached session "about an hour" is stopped and resumes from disk (P2.md 28).
- Law: none stated.
- Sizes: nesting up to three layers by default; "when 20 subagents are running in a session, spawning another with the Agent
  tool fails with `Concurrent subagent limit reached`"; no cap on the session total (P2.md 29).
- Conditions: page text for `agents`; summaries for the other two pages, "each cut off; last 14 K and 46 K characters unread"
  (P2.md 27).
- Cannot do: a non-fork helper cannot see files the parent already read; "forks and subagents multiply token use";
  "nothing on these pages describes a warm helper kept ready" (P2.md 30 to 31).
- Depends on: none in the file.
- Place: P2.md lines 24 to 32.

## P12-47. A shared task list with file-locked self-claiming and hooks that can reject completion (X-110 P5, P2 Claude Code agent teams)
- What it is: a lead spawns teammates, each a full session; they share a task list (pending, in progress, completed;
  dependencies shown as blocked) and a mailbox of JSON files per agent; teammates "self-claim the next unassigned, unblocked
  task"; "Task claiming uses file locking to prevent race conditions"; hooks `TeammateIdle`, `TaskCreated`, `TaskCompleted`
  "can reject with exit code 2 and send feedback" (P2.md 38). A teammate takes several tasks in turn, "so the start-up is paid
  once per teammate, not once per task" (P2.md 39).
- Law: sizing advice quoted: "Too small: coordination overhead exceeds the benefit" (P2.md 40).
- Sizes: "5-6 tasks per teammate"; cache five minutes unless set to an hour; "about 7 times the tokens of a standard session
  when teammates run in plan mode" (P2.md 39 to 40).
- Conditions: experimental, off by default (P2.md 36); assumes file-disjoint pieces nameable in advance, sizes chosen by the
  lead's judgement (P2.md 41).
- Cannot do: no resumption of in-process teammates; "Task status can lag: teammates sometimes fail to mark tasks as completed,
  which blocks dependent tasks"; one team per session; no nested teams; "Two teammates editing the same file leads to
  overwrites"; no worktree isolation (P2.md 40).
- Depends on: none in the file.
- Place: P2.md lines 34 to 42 (page text).

## P12-48. Recursive planners and one-task workers with hand-off reports; the forms that failed (X-110 P5, P2 Cursor long-running coding)
- What it is: planners explore and create tasks and may spawn sub-planners recursively; workers each take one task on their
  own repository copy and send "a handoff report to the planner that requested it"; planners decide again on the reports
  (P2.md 48). Failed forms reported: shared lock files ("Twenty agents slowed to the throughput of two or three"); optimistic
  concurrency; a flat structure of equal agents ("they took small safe changes"); a central integrator (a bottleneck,
  removed); a rigid pipeline ("limited by its slowest worker"); requiring full correctness before each commit ("serialised the
  work, so a steady low error rate is accepted and a final cleanup pass makes the branch green"); disk input and output of
  hundreds of agents compiling at once (P2.md 49).
- Law: none stated. Sizes: the lock figure "Twenty ... two or three" (P2.md 49).
- Conditions: one large machine, work measured in days, a large task list (P2.md 51).
- Cannot do: "not perfectly efficient"; agents run too long and need periodic fresh starts; planners do not yet wake when
  their tasks finish; "agents followed flawed instructions faithfully" (P2.md 50).
- Depends on: none in the file.
- Place: P2.md lines 44 to 52 (from a summary).

## P12-49. Strong-model planners and fast-model workers, with coordination aids (X-110 P5, P2 Cursor agent swarm economics)
- What it is: planners on a stronger model split and delegate; workers on a faster, cheaper model do leaf tasks; "A planner
  never implements and a worker never plans"; the authors suspect narrow context per role "more than parallelism" is what
  helps. Coordination: a purpose-built version control system; shared design documents "with compile-checked references to
  stop planners contradicting each other"; a neutral agent for merge conflicts; layered review "by reviewers with different
  inputs and models"; "a line-budgeted shared memory file injected into every agent at start" (P2.md 58).
- Law: none stated. Sizes: none stated.
- Conditions: one project (one database rebuilt from its documentation, graded on one test suite); the agents own the whole
  code base (P2.md 59 to 60).
- Cannot do: pairing matrix incomplete; scores at a moment mislead; "the swarm is probabilistic at every step" (P2.md 59).
- Depends on: none in the file.
- Place: P2.md lines 54 to 61 (from a summary).

## P12-50. Restart loop, file-written task locks, sampled fast test runs, and an oracle to spread failures (X-110 P5, P2 parallel Claudes C compiler)
- What it is: a bash loop restarts a session with the same prompt whenever one ends; each agent in its own container with a
  shared bare repository; clone, work, pull, merge, push, remove the lock; "Claude takes a "lock" on a task by writing a text
  file to current_tasks/"; a double claim is resolved by git sync making the second choose another; no coordinating agent.
  Test output kept short with errors tagged for grep; because the model "can't tell time and, left alone, will happily spend
  hours running tests", a `--fast` option runs "a deterministic random 1% or 10% sample per agent that differs across
  containers, so the whole suite is covered over time" (P2.md 67). On the kernel build "Every agent would hit the same bug, fix
  that bug, and then overwrite each other's changes"; fix: "a reference compiler as an oracle for most files so agents hit
  different failures"; later regressions led to a stricter CI (P2.md 68).
- Law: none stated. Sizes: 1% or 10% sample (P2.md 67).
- Conditions: "many independent failing tests, so work is easy to split; a cheap oracle exists" (P2.md 69).
- Cannot do: see the same-bug collision (P2.md 68).
- Depends on: none in the file.
- Place: P2.md lines 63 to 70 (from a summary).

## P12-51. A lead launching subagents in synchronous batches, with effort-scaling rules in the prompt (X-110 P5, P2 Anthropic research system)
- What it is: a lead agent launches subagents at once; each calls tools in parallel; effort-scaling rules are in the prompt
  (one agent for a simple lookup; several for comparisons; many for broad research) "because early versions spawned far too
  many helpers for simple queries" (P2.md 76). Quoted: "Currently, our lead agents execute subagents synchronously, waiting
  for each set of subagents to complete before proceeding" - so the lead cannot steer, helpers cannot coordinate, "one slow
  search stalls the batch" (P2.md 77).
- Law: none stated. Sizes: 3 to 5 subagents at once; each 3 or more tools in parallel (P2.md 76).
- Conditions: read-only research tasks; "most coding tasks involve fewer truly parallelizable tasks than research"; poor fit
  where all agents must share one context (P2.md 77 to 78).
- Cannot do: asynchronous execution is future work "with the problems of result coordination, state consistency and error
  propagation" (P2.md 77).
- Depends on: none in the file.
- Place: P2.md lines 72 to 79 (from a summary).

## P12-52. Share full traces; conflicting implicit decisions break the whole (X-110 P5, P2 Cognition)
- What it is: Principle 1 "Share context, and share full agent traces, not just individual messages"; Principle 2 "Actions
  carry implicit decisions, and conflicting decisions carry bad results". Failure case: two helpers on two parts of one
  picture assume different styles and the parts do not fit; copying the original task to each does not fix it. Alternative:
  one linear agent, with a separate model compressing long history (hard to get right) (P2.md 85).
- Law: the two principles quoted. Sizes: none stated.
- Conditions: the argument concerns helpers that write parts of one whole; the counter-case is parts with no shared decisions
  (P2.md 86).
- Cannot do: none stated.
- Depends on: none in the file.
- Place: P2.md lines 81 to 87 (from a summary).

## P12-53. Helpers spawned only on request, inheriting sandbox, approvals and model (X-110 P5, P2 Codex subagents)
- What it is: the main agent spawns specialised agents in parallel and collects results in one reply, "only when the user asks
  for subagents or parallel work, or when applicable AGENTS.md or skill instructions request delegation"; a helper inherits
  the parent's sandbox, approvals, provider, MCP servers, and model and effort if none set; concurrency is the setting
  `agents.max_concurrent_threads_per_session` (P2.md 93).
- Law: none stated. Sizes: no default given ("Codex chooses the default") (P2.md 93).
- Conditions: recommended for read-heavy work; "parallel writes cause conflicts and coordination overhead"; "Subagent
  workflows consume more tokens than comparable single-agent runs" (P2.md 94).
- Cannot do: in non-interactive runs an action needing a fresh approval fails to the parent; the sidebar cannot stop or steer
  one helper (P2.md 94). Not covered: nesting depth, history passed (P2.md 95).
- Depends on: none in the file.
- Place: P2.md lines 89 to 95 (from a summary).

## P12-54. A helper exposed as a tool, with a tool allow-list and turn and time defaults (X-110 P5, P2 Gemini CLI subagents)
- What it is: a subagent is a tool of the same name with its own context loop; a `tools` list limits it, else it inherits all;
  "They cannot call other subagents, even with the `*` tool wildcard" (P2.md 101).
- Law: none stated. Sizes: defaults 30 turns, 10 minutes (P2.md 101).
- Conditions: whether helpers run in parallel is not stated on the docs page; the launch post (snippets) warns against parallel
  helpers for heavy code edits and that "parallel requests reach usage limits sooner" (P2.md 102).
- Cannot do: no nesting (P2.md 101).
- Depends on: none in the file.
- Place: P2.md lines 97 to 102.

## P12-55. One agent, branch and worktree per task; failures routed back to the owning worker (X-110 P5, P2 Agent Orchestrator)
- What it is: "It plans the work, starts a worker for each piece in its own worktree"; "Failed checks, review comments, and
  merge conflicts go back to the worker that owns the branch until the PR is approved"; a reviewer agent can read pull
  requests first; a daemon in a desktop app (P2.md 108).
- Law: none stated. Sizes: repository 948,107 KB; about 15.4 thousand stars (P2.md 106).
- Conditions: one task is one pull request (P2.md 110).
- Cannot do: no documented concurrency or resource limits; remote hosts experimental; sessions stay on their machine;
  sign-in needs a person (P2.md 109).
- Depends on: none in the file.
- Place: P2.md lines 104 to 111.

## P12-56. Dependency-sorted issues in parallel worktrees, with three nested retry loops and fixed caps (X-110 P5, P2 SWE-AF)
- What it is: architecture generated and reviewed before coding; planners decompose into a dependency graph; "Issues are
  dependency-sorted and run in parallel across isolated worktrees"; per issue coder, tester and reviewer passes; a synthesiser
  decides fix, approve or block. Loops: inner (coder retries with feedback), middle (an advisor retries differently, splits the
  work, or "accepts with recorded debt"), outer (escalation replans the remaining graph) (P2.md 117).
- Law: none stated beyond the caps.
- Sizes: config defaults "5 coding iterations per issue, 2 advisor calls, 2 replans per build, 2700 s timeout per agent, 150
  turns per agent, 4 concurrent issue writers, 2 CI fix cycles after the pull request" (P2.md 118); 337 commits (P2.md 115).
- Conditions: issue-sized units; caps are fixed numbers (P2.md 119).
- Cannot do: none stated.
- Depends on: none in the file.
- Place: P2.md lines 113 to 120.

## P12-57. A router scheduling one task at a time to idle workers, resumable from durable task branches (X-110 P5, P2 Codeswarm)
- What it is: a planner swarm turns a spec into a task graph, with a final integration task appended; the router "schedules
  one task at a time to idle worker nodes"; each task on its own branch in a per-worker checkout; resume "reconciles the
  router's state against durable task branches": assigned tasks recovered or reset, failed tasks optionally retried, worker
  swarms replaced; a resume preview exists (P2.md 126).
- Law: none stated. Sizes: 4 stars, 223 commits (P2.md 124).
- Conditions: Codex needs workspace-write with no approval gate "or execution becomes inconsistent"; non-Linux recovery needs a
  fresh per-worker heartbeat (P2.md 127).
- Cannot do: none stated.
- Depends on: none in the file.
- Place: P2.md lines 122 to 128.

## P12-58. A lead delegating to long-lived container workers with their own memory (X-110 P5, P2 agent-swarm)
- What it is: a lead takes work from chat, trackers, email or an API and delegates to workers (Claude Code or Codex) in separate
  Docker containers; "each worker keeps an identity and memory in its own volume across sessions; deferred tasks can wake on
  an outcome or deadline" (P2.md 134).
- Law: none stated. Sizes: host at least 4 vCPU, 8 GB memory, 40 GB free disk; sample deployment 1 lead and 11 workers; 4,241
  commits (P2.md 132, 135).
- Conditions: none stated.
- Cannot do: dispatch mechanics not described; no concurrency or task limits stated (P2.md 134 to 135).
- Depends on: none in the file.
- Place: P2.md lines 130 to 136.

## P12-59. One worktree and one terminal session per agent; overlap detection that warns; a merge queue (X-110 P5, P2 Claude Squad and Open Orchestrator)
- What it is: Claude Squad makes "one tmux session and one git worktree per agent" (P2.md 140). Open Orchestrator: `owt new`
  makes the worktree, installs dependencies, copies the environment file and starts the tool; a conflict guard "detects file
  overlap between parallel worktrees in real time" but warns, does not block; merging is two-phase with a queue that suggests a
  merge order; it "supervises agents rather than acting as one" (P2.md 141).
- Law: none stated. Sizes: Claude Squad 3,440 KB, about 8.9 thousand stars (P2.md 140); Open Orchestrator 5 stars, 259 commits
  (P2.md 141).
- Conditions: neither decomposes work or starts any helper on its own (P2.md 142); the dependency-install step "is a stated
  part of a worktree's start-up cost" in the second (P2.md 142).
- Cannot do: Claude Squad: no maximum session count stated; known start failure "timed out waiting for tmux session" (P2.md
  140).
- Depends on: none in the file.
- Place: P2.md lines 138 to 142.

P2.md "Others, by name" (lines 146 to 154): Vibe Kanban (a workspace with branch, terminal and dev server per agent; sunsetting);
Open SWE (manager, planner, programmer, reviewer roles; not read); Agency-Code, swarm-git, Garth, Baton (listing only);
Conductor, Warp's guide (not read); Claude Code `/batch` (splits one change into "5 to 30 worktree-isolated helpers"; "a
packaged use of subagents and worktrees, not a separate coordination style"); cross-session messaging (not read); OpenHands,
Aider, Devin, Copilot coding agent, Jules, Amp (not searched). P2.md "Not found" (lines 156 to 163): no page states or measures
a helper's time before its first file write; no tool groups short pieces into one helper's turn or keeps a pool of ready
helpers except agent teams and agent-swarm; no per-piece test against one final test beyond SWE-AF and the sampled fast run; no
reuse of a finished piece by content except positional replay and resume from branches.

## From P3.md: genetics workflow engines and scientific workflow systems

## P12-60. Task clustering at plan time: many short jobs merged into one submitted job (X-110 P5, P3 Pegasus)
- What it is: "at planning time, jobs are merged into one submitted job so the per-job overhead ("60 seconds or more") is paid
  once". Horizontal: same-type jobs at one workflow level. Label: jobs sharing a user label, topologically sorted.
  Runtime-based: group so a cluster's total runtime stays under a user maximum, or aim for a fixed number of clusters
  (`clusters.num` overrides `clusters.size`). A clustered job runs its members in sequence on one node (`pegasus-cluster`) or
  over nodes by a master and workers (`pegasus-mpi-cluster`, per-task cpu, memory, priority) (P3.md 15).
- Law: "pays off only when tasks are short against the start cost"; the runtime-based rule (total under a maximum) (P3.md 15
  to 16).
- Sizes: per-job overhead "60 seconds or more"; the docs advise jobs of "at least 10 minutes" (P3.md 15 to 16); repository
  371799 KB (P3.md 14).
- Conditions: "Fails when runtimes differ widely (short and long jobs end up together, so the cluster is as slow as its longest
  member). Label clustering trusts the user's labels"; assumes a planner that knows the whole DAG and task types before running,
  tasks of one type interchangeable (P3.md 16 to 17).
- Cannot do: see conditions.
- Depends on: none in the file.
- Place: P3.md lines 12 to 17 (docs; Singh, Su, Vahi, Deelman et al. 2008).

## P12-61. Tasks of one process submitted as one array job (X-110 P5, P3 Nextflow `array`)
- What it is: the engine collects tasks of one process and submits them as one array job; each child runs as an independent
  job; leftover tasks go as a partial array, "by default ... only when the process has no more tasks", or earlier on
  `executor.arrayTimeout` (P3.md 22).
- Law: none stated.
- Sizes: supported executors AWS Batch, Google Cloud Batch, LSF, PBS, PBS Pro, SGE, SLURM (P3.md 23); repository 79438 KB
  (P3.md 21).
- Conditions: cpus, memory, time, queue "must be identical across the array"; a scheduler with array support (P3.md 23 to 24).
- Cannot do: "Retried tasks are submitted individually", so a failed task leaves the batch; "Batching delays the first task
  until the batch fills or times out" (P3.md 23).
- Depends on: none in the file.
- Place: P3.md lines 19 to 24.

## P12-62. Pilot jobs and late binding: one placeholder job holds cores, an agent pulls tasks onto them (X-110 P5, P3 RADICAL-Pilot)
- What it is: "a placeholder job (the pilot) is submitted once to the batch scheduler; when active, an agent on the allocation
  pulls tasks from a queue (a database) and starts them on cores the pilot holds, with no further scheduler visit. Tasks bind
  to a pilot early or late (once a pilot is active)" (P3.md 29).
- Law: none stated.
- Sizes: "some launch methods cap concurrent launches near 100 or by connection counts"; "RP Agent does not weak scale with
  pilot larger than 8192 cores" (P3.md 30); repository 135635 KB (P3.md 28).
- Conditions: a long allocation held while tasks arrive; tasks are executables with declared cores; "a database must be
  reachable from both sides" (P3.md 30 to 31). "the cost removed is a scheduler wait, not a model start" (P3.md 31).
- Cannot do: "launch rate is bounded by the launch method (one process per task loads the filesystem and network ...)"; the
  agent's scheduler "contends on a lock" (P3.md 30).
- Depends on: none in the file.
- Place: P3.md lines 26 to 31 (arXiv 1512.08194, 1801.01843, 2103.00091; "the paper's own limits").

## P12-63. Elastic blocks of node managers whose workers pull tasks (X-110 P5, P3 Parsl HighThroughputExecutor)
- What it is: "a placeholder block job is submitted through a provider (submit, status, cancel); a manager on each node starts
  worker processes that pull tasks; blocks are added or removed as tasks queue (min, init, max blocks). Tasks run on the pilot
  "without interfacing with the batch scheduler"" (P3.md 36).
- Law: none stated ("exact scaling rules not read", P3.md 37).
- Sizes: repository 26519 KB (P3.md 35).
- Conditions: Python functions as tasks; long-lived workers in which imports can be reused (P3.md 38).
- Cannot do: "Not found: a stated rule for tasks shorter than the dispatch round trip" (P3.md 37).
- Depends on: none in the file.
- Place: P3.md lines 33 to 38 (from search summaries).

## P12-64. Content-named file caches shared between workers, and warm library tasks called by name (X-110 P5, P3 TaskVine and Work Queue)
- What it is: a manager declares files and tasks; workers "cache files by a name computed from content and metadata, and share
  cached files between workers (peer transfer, on by default)". "Library tasks" are started once on a worker and keep running;
  "function calls" invoke code by name inside the running library, "so imports and loaded state are not paid per call
  (stateful mode shares setup results)". Tasks declare cores, memory, disk; categories group similar tasks; "the manager can
  disconnect workers that run tasks much slower than average" (P3.md 43).
- Law: none stated.
- Sizes: stdout capped at 1 GB; forgotten workers exit after fifteen minutes; release 7.17 in May 2026 (P3.md 42, 44).
- Conditions: "the same function is called many times, so a warm library pays back; state held in the library is safe to share
  between calls" (P3.md 45).
- Cannot do: "resources are whole integers, so a worker cannot run more concurrent tasks than cores"; no encryption or
  authentication by default; "retries unlimited unless set" (P3.md 44).
- Depends on: none in the file.
- Place: P3.md lines 40 to 45.

## P12-65. A server spreading many small tasks over a few scheduler blocks (X-110 P5, P3 HyperQueue)
- What it is: "a server asks the cluster scheduler for a few blocks; each block runs a worker; many small tasks go to the
  server, which spreads them over workers. The cluster scheduler sees few jobs instead of thousands"; usable as a Nextflow
  backend (P3.md 50).
- Law: none stated. Sizes: repository 31708 KB (P3.md 49).
- Conditions: the server must not run on a login node; its directory on a shared filesystem; tasks fit within a node (P3.md 51
  to 52).
- Cannot do: "very many short interpreted-language tasks (Python, R) still stress the filesystem through repeated interpreter
  start-ups" (P3.md 51).
- Depends on: none in the file.
- Place: P3.md lines 47 to 52 (a site's usage page).

## P12-66. A nested scheduler instance inside one large allocation (X-110 P5, P3 Flux)
- What it is: "a large allocation is obtained from the system scheduler; inside it a nested Flux instance acts as its own
  resource manager and scheduler with its own policy, so fine-grained scheduling of many short jobs is done locally, not by
  the central scheduler. Instances nest and can pass resources to children" (P3.md 57). The argument: "one central scheduler is
  the bottleneck" (P3.md 58).
- Law: none stated. Sizes: none stated.
- Conditions: an allocation that can be sub-divided; jobs describable as resource requests (P3.md 59).
- Cannot do: "not read"; whether a nested instance's own start-up is bounded was not seen (P3.md 58).
- Depends on: none in the file.
- Place: P3.md lines 54 to 59 (from a search summary).

## P12-67. Rule groups: connected jobs submitted as one, resources summed in parallel and maximised in series (X-110 P5, P3 Snakemake grouping)
- What it is: rules in a named group; "directly connected jobs of a group become one cluster submission"; `--group-components
  group=5` joins 5 connected components per group (P3.md 64).
- Law: "Resources are summed across parallel jobs and maximised across serial ones; for runtime the reverse; when limits are
  reached, "parallel job layers that exceed the constraints will be stacked in series"" (P3.md 64).
- Sizes: 5 components in the example (P3.md 64); repository 97825 KB (P3.md 63).
- Conditions: stated use "attaching short-running downstream jobs to long running upstream jobs" (P3.md 64); the DAG is known
  before the run (P3.md 67).
- Cannot do: "When executing locally, group definitions are ignored"; groups do not join disconnected parts by default; the
  best grouping "will be dependent on the specifics of the underlying computing platform" (P3.md 65).
- Depends on: none in the file.
- Place: P3.md lines 61 to 65.

## P12-68. Rerun decided by timestamps and checksums of inputs (X-110 P5, P3 Snakemake rerun rules)
- What it is: "a job reruns when an input is newer than an output; small files are compared by checksum; `ancient` marks an
  input whose time is ignored; outputs made by changed code can be listed" (P3.md 66).
- Law: the rerun rule quoted. Sizes: none stated.
- Conditions: from a summary of the rules page (P3.md 66).
- Cannot do: none stated.
- Depends on: none in the file.
- Place: P3.md line 66.

## P12-69. Reuse of finished work by a hash of everything a task reads (X-110 P5, P3 Nextflow resume, Cromwell call caching)
- What it is: Nextflow hashes "session ID, task name, container image, environment, task inputs, the script, referenced
  variables and bundled scripts; for input files, the full path, modified time and size. Same hash on `-resume` means the
  earlier output is reused." Cromwell: a call is a hit if it has "the exact same command and exact same inputs" (plus Docker,
  ContinueOnReturnCode, FailOnStderr); memory, cpu, disks ignored; kept in a database; off by default (P3.md 72).
- Law: equal hash, reuse (P3.md 72).
- Sizes: Cromwell 5,827 commits (P3.md 71).
- Conditions: "a task is a pure function of the listed inputs" (P3.md 74).
- Cannot do: Nextflow misses when timestamps change (shared file systems report them inconsistently); a lenient mode drops the
  timestamp "and then misses same-size edits"; renaming a process or changing session ID invalidates; non-deterministic channel
  merges vary the hash. Cromwell: output contents not verified; deleted files make a hit fail; a floating image tag can change
  under a hit; a failed copy blacklists the hit (P3.md 73).
- Depends on: none in the file.
- Place: P3.md lines 69 to 74.

## P12-70. A leader walks the job graph; job state in a store with atomic updates; jobs sharing files placed together (X-110 P5, P3 Toil)
- What it is: "a leader walks the job graph and gives ready jobs to a batch system, which runs a short-lived worker process per
  job; job state lives in a job store with atomic updates so a run resumes after leader or worker failure; successive jobs that
  share files are placed on one node and a local cache avoids repeated transfers; the worker deletes a finished job with no
  successors to cut leader load" (P3.md 79).
- Law: none stated. Sizes: none stated.
- Conditions: a worker process per job, "so the start cost per job remains" (P3.md 80).
- Cannot do: retry policy not seen (P3.md 80).
- Depends on: none in the file.
- Place: P3.md lines 76 to 80 (from search summaries; Vivian et al. 2017).

## P12-71. Job arrays, with tasks of a few minutes grouped in one array element (X-110 P5, P3 Slurm)
- What it is: "one submission, many near-identical tasks; HPC site guides advise grouping tasks of a few minutes inside one
  array element" (P3.md 83).
- Law: none stated. Sizes: "a few minutes" (P3.md 83).
- Conditions: near-identical tasks (P3.md 83). Cannot do: none stated. Depends on: none in the file.
- Place: P3.md line 83.

## P12-72. Straggler mitigation by duplicate execution (X-110 P5, P3 speculative execution in Hadoop and Spark)
- What it is: "run a backup copy of a slow task, take the first to finish" (P3.md 84).
- Law: none stated.
- Sizes: "fixed thresholds (such as 50% over average) waste work" (P3.md 84).
- Conditions: "costs resources, needs early detection" (P3.md 84).
- Cannot do: see sizes. Depends on: none in the file.
- Place: P3.md line 84 (Wang, Joshi, Wornell, arXiv 1503.03128; from a search summary).

P3.md "Others, by name" (line 85): Makeflow, Galaxy, cwltool, Arvados, miniwdl, FireWorks, Dask, Ray, Parsl with CWL, named and
not read. P3.md "Not found" (lines 87 to 92): no workflow-engine source on tasks of one run slow together beyond straggler
replication; no stated threshold in Nextflow or Snakemake for "task shorter than start cost" ("Pegasus gives 10 minutes; others
leave it to the user"); "Anything that applies warm workers to non-deterministic, stateful work such as an AI session; every
entry assumes repeatable programs as tasks".

## From S1.md: fewer model turns

## P12-73. A small retrieval-only model with wide parallel tool calls and a fixed turn cap, returning files and line ranges (X-110 P5, S1 SWE-grep)
- What it is: a separate small model, "trained by multi-turn reinforcement learning, does only retrieval"; "a maximum of 4
  turns (3 turns of exploration and 1 turn for the answer)", up to 8 tool calls at once per exploration turn (grep, read,
  glob), tools multithreaded over an index; returns files and line ranges, not prose; reward is F1 over files and lines
  "weighted to precision because "polluting the main agent's context" was judged worse than missing some" (S1.md 11).
- Law: reward F1 over files and lines, precision-weighted (S1.md 11).
- Sizes: 4 turns, 8 parallel calls (S1.md 11); "the 10 to 20 serial look-up turns of agentic search become 3 turns plus the
  main agent's one consumption turn"; "agents spent over 60% of the first turn on retrieval (vendor statement)" (S1.md 12); 650
  and 2,800 tokens/s for the two sizes on Cerebras (S1.md 14).
- Conditions: needs training and fast inference hardware (S1.md 14).
- Cannot do: "fixed turn budget (authors list variable length as future work); small models duplicated calls when pushed to max
  parallelism; training unstable; precision bias loses recall"; the latency comparison "not meant to be an extremely rigorous
  benchmark" (S1.md 13).
- Depends on: none in the file.
- Place: S1.md lines 9 to 15 (from a summary, with quoted phrases).

## P12-74. A script calls the tools in a sandbox; only the final output returns to the model (X-110 P5, S1 programmatic tool calling)
- What it is: "the model writes one script in a sandbox container; the script calls tools (marked `allowed_callers`) in loops,
  filters results, and only the final output returns to the model" - "rather than requiring round trips through the model for
  each tool call"; tool servers as a code API in a directory tree (S1.md 19).
- Law: none stated. Sizes: "20 look-ups = 20 round trips without it" (docs example); pending calls time out "after about 4
  minutes" (S1.md 20 to 21).
- Conditions: needs the API's code-execution tool and a supporting model (S1.md 22).
- Cannot do: quoted: "Strictly sequential workflows where each call depends on Claude reasoning over the previous result,
  because the script cannot skip the model round trip"; on a few small calls "container and script overhead can exceed the
  savings"; MCP-connector tools, computer use and browser use cannot be called this way; `tool_choice` cannot force it (S1.md
  21).
- Depends on: none in the file.
- Place: S1.md lines 17 to 22 (the docs page in full text; the engineering post from a summary).

## P12-75. Executable code as the action, so control flow and several calls fit in one action (X-110 P5, S1 CodeAct)
- What it is: "the action is a block of executable Python, not one JSON tool call; control flow, loops and composing several
  calls happen inside one action; errors come back as the next observation" (S1.md 26).
- Law: none stated. Sizes: none kept (S1.md 27).
- Conditions: a code interpreter and a model that writes code well; the paper also fine-tuned models (S1.md 28).
- Cannot do: "sequences that need model judgment between steps still need turns" (S1.md 28).
- Depends on: none in the file.
- Place: S1.md lines 24 to 29 (from a summary).

## P12-76. A fixed pipeline with no agent loop: localise hierarchically, generate several patches, select by tests (X-110 P5, S1 Agentless)
- What it is: "Fixed stages: localise hierarchically (file, then class or function, then lines) from the issue and a repository
  tree, generate several patches in one call each, select by regression and reproduction tests. The model never chooses the
  next action"; each stage is one call or parallel calls (S1.md 33 to 34).
- Law: none stated. Sizes: none stated.
- Conditions: the issue text must contain localisation clues; a repository tree dump; no training (S1.md 35 to 36).
- Cannot do: "recall is capped by the file-selection stage"; it "does not allow LLMs to autonomously decide future actions"
  (S1.md 35).
- Depends on: none in the file.
- Place: S1.md lines 31 to 36 (from a summary).

## P12-77. A repository map: definitions and references ranked by personalised PageRank into a token budget (X-110 P5, S1 Aider repo map)
- What it is: "parse files with tree-sitter into definitions and references; build a graph over files or symbols; rank with
  PageRank personalised on the files in the chat; render the top-ranked signatures into a token budget (binary search on count)"
  (S1.md 40).
- Law: personalised PageRank; binary search on count to fit the budget (S1.md 40).
- Sizes: index built "at start (seconds)" (S1.md 42).
- Conditions: details "not confirmed from the code" (S1.md 39, 95).
- Cannot do: "shows signatures, not bodies, so reading turns remain; ranking by references misses names the issue states in
  words; map size trades against prompt length; languages need query files" (S1.md 41).
- Depends on: none in the file.
- Place: S1.md lines 38 to 42; 95.

## P12-78. A code graph with search and traversal tools returning multi-hop neighbours in one call (X-110 P5, S1 LocAgent)
- What it is: the repository is parsed into "a directed heterogeneous graph (files, classes, functions; edges for imports,
  calls, inheritance, containment), index with BM25 on names and contents"; tools search an entity and traverse from a node "so
  one call returns multi-hop neighbours that would otherwise take several grep and read turns" (S1.md 46).
- Law: none stated. Sizes: graph built "seconds per repository" (S1.md 48).
- Conditions: the paper fine-tuned a model (S1.md 47).
- Cannot do: "dynamic dispatch, reflection and generated code are not edges; still an agent loop" (S1.md 47).
- Depends on: none in the file.
- Place: S1.md lines 44 to 48 (from a summary).

## P12-79. Retrieve by embedding, rerank once, before any agent starts (X-110 P5, S1 SweRank)
- What it is: "a trained bi-encoder embeds the issue and every function, file or module in the repository; nearest items are
  retrieved; an LLM reranks the short list in one call. Output: ranked places to edit, no loop"; SweRank+ adds an iterative agent
  (S1.md 52).
- Law: none stated. Sizes: embedding cost "grows with size" (S1.md 53).
- Conditions: the issue must describe the problem "in words close to the code" (S1.md 53).
- Cannot do: "a multi-hop target not named anywhere is missed" (S1.md 53).
- Depends on: none in the file.
- Place: S1.md lines 50 to 54 (from a summary).

## P12-80. Forked children sharing the parent's cached prefix byte for byte (X-110 P5, S1 forked copies)
- What it is: a child "gets the parent's system prompt, tools and conversation, byte-identical, so its first request reads the
  parent's cache; each fork differs only in its last directive and does a different part" (S1.md 58).
- Law: none stated. Sizes: none stated.
- Conditions: evidence from reverse-engineering write-ups only; "version claims conflict" (S1.md 57, 98).
- Cannot do: "each fork still runs its own turns; the parent's long context is carried by each child (cache read cost and time
  per turn grow with it); forks cannot be nested or be background with inheritance per the issue; cache time-out between calls
  loses the prefix" (S1.md 59).
- Depends on: none in the file.
- Place: S1.md lines 56 to 60.

## P12-81. A planner's dependency graph of calls, dispatched as soon as inputs exist (X-110 P5, S1 LLMCompiler)
- Same mechanism as P12-34; S1.md adds: the plan uses "variables for earlier outputs"; "a final model call joins"; "a plan of N
  independent look-ups = 1 plan turn plus 1 join turn"; "plan quality bounds it"; "Native parallel tool calls in the model API
  reach part of this with no plan graph" (S1.md 64 to 65).
- Law: N independent look-ups cost 1 plan turn plus 1 join turn (S1.md 65). Sizes: none further.
- Conditions: calls known before results arrive (S1.md 65). Cannot do: look-ups whose next query depends on a result need a
  re-plan (S1.md 65). Depends on: P12-34.
- Place: S1.md lines 62 to 65.

## P12-82. Outline first, points expanded in parallel; in code, interfaces first and files in parallel (X-110 P5, S1 Skeleton-of-Thought)
- What it is: "one call writes a 3 to 10 point outline (3 to 5 words each); each point is expanded by its own call, in parallel
  ...; outputs concatenated. Works because decoding is memory-bandwidth-bound so more sequences in a batch cost little per
  token". Code form: CodeTeam gives each file to one agent "with explicit interface specifications" (S1.md 68 to 69).
- Law: none stated beyond the bandwidth reason (S1.md 68).
- Sizes: 3 to 10 points, 3 to 5 words each (S1.md 68). CodeCRDT (from a snippet): "up to 21.1% faster on some tasks and up to
  39.4% slower on others, with 82 to 189% more code produced" (S1.md 69).
- Conditions: "points must be independent"; "only coupled tasks showed coordination cost"; needs an interface step before the
  fan-out (S1.md 68 to 70).
- Cannot do: "fails when files are coupled or interfaces are not fixed first"; "interface mismatches still need reconciliation
  after" (S1.md 69).
- Depends on: none in the file.
- Place: S1.md lines 67 to 70 (arXiv 2307.15337, 2606.22082, 2604.00491; from summaries).

## P12-83. The repository, or a ranked part, in one long cached context (X-110 P5, S1 long context)
- What it is: "put all files (or the top ranked) in one cached prefix so a look-up turn is replaced by attention" (S1.md 74).
- Law: none stated. Sizes: none stated.
- Conditions: "code reasoning accuracy drops when the target code is mid-context; function-level recall is good, line-level
  recall poor"; "longer windows alone do not solve retrieval and grounding; graph indexes help multi-hop (author claim)" (S1.md
  73).
- Cannot do: "fails in the middle of long contexts, for line-level detail, for repositories larger than the window, and each
  turn's time grows with prompt length even when cached" (S1.md 74).
- Depends on: none in the file.
- Place: S1.md lines 72 to 74 (arXiv 2505.13353, 2603.26567; from summaries).

S1.md "Others by name" (lines 76 to 84): native parallel tool calls in one turn ("removes turns only when calls are independent");
SWE-agent (compact search and open commands; early turns dominated by localising and reproducing); "Understanding Code Agent
Behaviour": "35 to 40% of failed runs on one benchmark never touched the right files, and they are no shorter"; TRAJEVAL
("over-exploration in search and read stages across thousands of runs; read-stage precision low"); NINJA, SpIDER (titles);
Parrot (see P12-40); M1-Parallel ("several agent teams in parallel, stop at the first to finish"). S1.md "Not found" (lines 86 to
92) and "Where the code would matter" (lines 94 to 98): no general measurement of turns removed; no independent replication of the
fast searcher; no study of interface-first parallel writing on real repositories; no official documentation of forked subagents;
no source on predicting edit files from commit history or co-change before the agent starts (one query only).

## From S2.md: faster turns and faster writes

## P12-84. The unchanged file as the draft for speculative decoding of a whole-file rewrite (X-110 P5, S2 Cursor speculative edits)
- What it is: a frontier model plans the edit as a sketch; a small fine-tuned apply model rewrites the whole file; the system
  "speculate[s] on future tokens using a deterministic algorithm rather than a draft model" (the original file as draft); the
  big model verifies many draft tokens in one pass, "so unchanged stretches cost about one pass per many tokens, and decoding
  drops to normal speed only where the output diverges" (S2.md 13). Reasons quoted for rewrite over diffs: "Diffs force the
  model to think in fewer tokens"; models have "likely seen more full-files of code than diffs"; weak at line numbers (S2.md 14).
- Law: output "equivalent to a full-file-rewrite" (S2.md 15).
- Sizes: files "up to about 400 lines evaluated" (S2.md 16).
- Conditions: needs "a strong prior on the draft tokens"; control of the model server and a fine-tuned model (S2.md 16 to 17).
- Cannot do: "can't be built into Anthropic's models"; synthetic training data "lower quality"; long files not yet ("Naive linear
  scaling of RoPE position ids works poorly"); the LLM judge "likely bias[es] towards outputs of Claude models"; how the draft
  realigns after an insert or deletion is not given (S2.md 16, 120).
- Depends on: none in the file.
- Place: S2.md lines 11 to 17; 120 (quoted from the fetched page).

## P12-85. A caller-supplied prediction verified in parallel as the draft (X-110 P5, S2 predicted outputs)
- What it is: "the caller sends the expected output (e.g. the current file) as a "prediction"; the server verifies prediction
  tokens in parallel (speculative decoding with the prediction as draft), keeping them while they match the model's own choice"
  (S2.md 21).
- Law: none stated. Sizes: none stated (models named: gpt-4o/4.1 families; codestral-2501, mistral-large-2411; S2.md 23).
- Conditions: output largely equals the prediction; Fireworks advises temperature 0 and states quality is not affected (S2.md
  22).
- Cannot do: help when output diverges ("large or heavily changed files benefit less"); "a developer thread measured modest
  gains"; limited to named models; Claude support not found (S2.md 23).
- Depends on: none in the file.
- Place: S2.md lines 19 to 24 (from a summary).

## P12-86. Copy the original until the first mismatch, draft from there, resume copying at a matched prefix (X-110 P5, S2 EfficientEdit)
- What it is: "(1) original code is a free draft; one target-model pass checks it against greedy output; the first mismatch
  marks an edit location; (2) from there a small draft model proposes tokens, verified by an entropy-aware rule (strict top-1
  where the target is confident, top-tau where uncertain); (3) prefix matching finds where generated text lines up with the
  original again, and copying resumes" (S2.md 28). Reason: "plain speculative decoding helps little for edits, since most output
  is a copy and the draft model is wasted there" (S2.md 29).
- Law: the entropy-aware acceptance rule (S2.md 28).
- Sizes: a LoRA-tuned draft model "(about 20K samples)" (S2.md 31).
- Conditions: access to target token distributions (S2.md 31).
- Cannot do: Python benchmarks only; "speedup weak when reused code is fragmented"; one model returned code unchanged, "which
  looks like high reuse"; hardware-dependent (S2.md 30).
- Depends on: none in the file.
- Place: S2.md lines 26 to 31; 118 (arXiv 2506.02780; from a summary).

## P12-87. Prompt lookup: an n-gram of the last tokens found in the prompt proposes the draft (X-110 P5, S2 prompt lookup decoding)
- What it is: "find the last few generated tokens as an n-gram in the prompt; propose the tokens that followed there as the
  draft; target verifies in one pass. No draft model, no training" (S2.md 35).
- Law: none stated. Sizes: none stated.
- Conditions: tasks whose output copies the input; control of the decoding loop (S2.md 36 to 37); "the exact matching and the
  rejection handling are details that decide whether it helps" (S2.md 119).
- Cannot do: "help novel text; original form proposes one candidate per step"; it "wins at high request rates, small-model
  drafting can lose to plain decoding at moderate rates" (S2.md 36).
- Depends on: none in the file.
- Place: S2.md lines 33 to 37; 119 (from a summary).

## P12-88. The edit format sets the output tokens a change costs (X-110 P5, S2 edit formats)
- What it is: "Whole file: output equals file length, robust, slow. Search/replace: the model quotes old text and gives new
  text, output scales with the change plus the quoted anchor. Unified diff: similar, with hunks"; unified diff "reduced "lazy"
  elisions in one model" (S2.md 41).
- Law: tokens cut "roughly in proportion to change size over file size" (S2.md 42).
- Sizes: none stated.
- Conditions: "the best format depends on the model and the task (find/replace for localised changes, whole file for
  restructuring)"; one study: search/replace suits larger models, structured diffs smaller ones (S2.md 42).
- Cannot do: "survive anchor mismatch (a one-whitespace difference fails the edit)" (S2.md 42).
- Depends on: none in the file.
- Place: S2.md lines 39 to 43 (from summaries).

## P12-89. A small merge model turns a sketch with placeholders into the full file (X-110 P5, S2 Morph Fast Apply)
- What it is: input "the original file, an edit snippet marked with "// ... existing code ..." style placeholders, and an
  instruction"; a small merge model with speculative decoding outputs the merged file; "The main model writes only the sketch"
  (S2.md 47).
- Law: none stated. Sizes: a stated 7B model; "a stated order of ten thousand tokens a second (vendor figure ... unverified)"
  (S2.md 47 to 48).
- Conditions: a vendor API call ("data leaves the machine") (S2.md 49).
- Cannot do: "guarantee correctness of the merge where the sketch is ambiguous"; long files limited by the merge model (S2.md
  48).
- Depends on: none in the file.
- Place: S2.md lines 45 to 49 (vendor pages; from a summary).

## P12-90. The same model on a faster inference configuration (X-110 P5, S2 fast mode)
- What it is: quoted: "Fast mode runs the same model with a faster inference configuration. There is no change to intelligence or
  capabilities" (S2.md 53).
- Law: "Speed benefits are focused on output tokens per second (OTPS), not time to first token (TTFT)" (S2.md 53).
- Sizes: "Up to 2.5x higher output tokens per second" (S2.md 53).
- Conditions: premium pricing; separate rate and ramp limits; not with Batch API or Priority Tier; short list of models;
  "Falling back from fast to standard speed results in a prompt cache miss. Requests at different speeds do not share cached
  prefixes" (S2.md 53).
- Cannot do: "shorten TTFT or the prefill, or remove turns; a rate-limit 429 at fast speed forces a retry or a cache-cold
  fallback" (S2.md 54).
- Depends on: none in the file.
- Place: S2.md lines 51 to 55 (quoted from the fetched page).

## P12-91. Effort as one setting over all tokens of a response (X-110 P5, S2 effort and thinking controls)
- What it is: quoted: effort "affects all tokens in the response, including: text responses and explanations; tool calls and
  function arguments; thinking"; "Lower effort also means fewer and terser tool calls"; lower levels "combine multiple operations
  into fewer tool calls... Proceed directly to action without preamble"; "low" is described for "subagents"; for one model "In
  long agent prompts, the model is more likely to skip a search, stop early, or skip a check at low"; "Follow-up requests that
  only process tool results can still skip thinking at any level"; one model offers thinking only "between_tools" (S2.md 59).
- Law: changing top-level effort between requests "can invalidate all or part of the prompt cache"; a per-message change keeps
  it on supported models (S2.md 59).
- Sizes: none stated.
- Conditions: no cache break only if effort is held constant or changed per message (S2.md 60).
- Cannot do: "be tuned blindly (skipped checks at low ...)"; one forum anecdote, "not a study" (S2.md 60).
- Depends on: none in the file.
- Place: S2.md lines 57 to 61 (quoted from the fetched page).

## P12-92. Model, inference and harness co-designed; per-step harness overhead becomes the limit once decoding is fast (X-110 P5, S2 SWE-1.5)
- What it is: served on special hardware "with "an optimized draft model for faster speculative decoding" and "a custom request
  priority system for smoother end-to-end agent sessions""; trained by end-to-end RL; quoted: "With a model running at up to
  950 tok/s, previously negligible system delays emerged as dominant bottlenecks"; they "rewrote critical components including
  lint checking and command execution pipelines", saving "up to 2s" per step (S2.md 65 to 66).
- Law: once decoding is fast, per-step harness overhead "becomes the limit; it must be removed step by step" (S2.md 67).
- Sizes: up to 950 tok/s; up to 2 s per step (S2.md 66).
- Conditions: own model and serving hardware (S2.md 68).
- Cannot do: none stated.
- Depends on: none in the file.
- Place: S2.md lines 63 to 68 (vendor blog, quoted from the fetched page).

## P12-93. A small retrieval-only model with wide parallel tool calls and a fixed turn cap (X-110 P5, S2 SWE-grep)
- Same mechanism as P12-73; S2.md adds the stated reason for parallel calls: each turn adds "an additional prefill, an extra
  network roundtrip, and decoding overhead"; the vendor says many models support parallel calls "technically" but are hard to
  make use them well (S2.md 72 to 73).
- Law: none further. Sizes: 2,800 tok/s for the mini model, "a property of their serving" (S2.md 73). Conditions: RL training
  and a fast serving stack (S2.md 73). Cannot do: none further. Depends on: P12-73.
- Place: S2.md lines 70 to 74.

## P12-94. Time to first token as network plus queue plus prefill; the prefix cache and what breaks it (X-110 P5, S2 prompt cache)
- What it is: caching "stores attention state of an exact token prefix so prefill is skipped; one differing token invalidates
  the cache from that point; a timestamp near the top of a prompt is a common miss; the first request is cold; routing by a
  session id sends requests to the instance that holds the cache" (S2.md 78).
- Law: "TTFT = network + queue + prefill; prefill grows with prompt length" (S2.md 78).
- Sizes: one self-hosted measurement "462 to 39 ms on a ~3 K-token prompt", "a property of that setup only"; "gains grow with
  prefix length" (one roundup) (S2.md 79).
- Conditions: a byte-stable prefix; effort, speed or model unchanged mid-session; calls close in time (S2.md 80).
- Cannot do: "remove network or queue time; reasoning models add thinking time before the first visible token" (S2.md 79).
- Depends on: P12-90, P12-91 (they break the cache).
- Place: S2.md lines 76 to 80 (arXiv 2601.06007 and others; from a summary).

## P12-95. A diffusion language model refining a block of tokens in parallel (X-110 P5, S2 Mercury)
- What it is: a transformer "trained to predict several tokens in parallel, refining a whole block coarse to fine, instead of
  one token per pass"; aim: latency of completion, editing and agentic coding (S2.md 84).
- Law: "parallel decoding of dependent tokens loses quality" (ParallelBench, as relayed; S2.md 85).
- Sizes: none stated.
- Conditions: vendor-only; no repository (S2.md 85).
- Cannot do: "a third party could not control or inspect its parallel decoding" (S2.md 85).
- Depends on: none in the file.
- Place: S2.md lines 82 to 86 (arXiv 2506.17298; from a summary).

## P12-96. Cascades and routing: a small model first, the large one after a timeout or a failed check (X-110 P5, S2 model choice per step)
- What it is: "a small model tries first and the large one takes over after a timeout or a failed check"; Local-Splitter argues
  "a substantial fraction of coding-agent traffic is structurally trivial"; task-level choice picks the tier before generation
  (S2.md 90).
- Law: none stated; "one paper states a plain timeout cascade rivals a learned router" (S2.md 91).
- Sizes: none stated.
- Conditions: these papers "target cost, not time"; "A failed small attempt adds time" (S2.md 91).
- Cannot do: "Which steps are mechanical is not given by these sources" (S2.md 92).
- Depends on: none in the file.
- Place: S2.md lines 88 to 92 (arXiv 2611.24324, 2604.12301, 2604.07494; from a summary).

## P12-97. Where agent time goes: the model against tool split depends on the workload (X-110 P5, S2 measurements)
- What it is: "in sessions with both model and tool calls the model is the large share in one production study, while in
  local-bash coding benchmarks tool execution is large"; "Short tool batches are "almost completely shadowed by LLM execution""
  ; "Sandbox start-up is small once; per-call start-up of about a second adds up"; one paper "blames the strictly sequential run
  of model then tool" (S2.md 96).
- Law: none stated.
- Sizes: tool execution "about 39 percent on average in one study, 60 percent in another"; per-call start-up "about a second"
  (S2.md 96).
- Conditions: "the split depends on the workload" (S2.md 96).
- Cannot do: none stated.
- Depends on: none in the file.
- Place: S2.md lines 94 to 97 (arXiv 2608.00101, 2603.18897, 2607.23933, 2608.15127, 2609.19947; from summaries).

S2.md "Others by name" (lines 99 to 107): per-message effort change keeps the cache; the Aider unified-diff laziness result;
Qoder's write-up ("model speed affects only part of a task; context preparation, repeated model requests, tool calls and network
remain"); Codex fast mode or Spark ("same model 1.5x faster, or a separate small model on special hardware above 1,000
tokens/s"); lookahead decoding (named); WarpGrep (named); cua-speedrun ("harness differences changed time at equal effort"). S2.md
"Not found" (lines 109 to 115): no primary write-up of Cursor Composer's speed; no source showing an end-to-end cut by a large
factor from the edit step alone; no predicted outputs or speculative edits on Claude models; no study sorting agent steps into
mechanical and not with a measured quality loss; no controlled time-to-first-token data with a long cached prompt on a hosted
coding model.
