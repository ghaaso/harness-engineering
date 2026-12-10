# Account P46: AI agent systems as built (kit final design, step 2)

Reader P46. Field: AI agent systems as built (existing account `kit-redo/FIELD-KIT-agents.md`; none of the three
texts below is in it: a search for ADAS, 2408.08435, B8, B18, speculative, PASTE, 2510.04371, 2603.18897 found
nothing). In the texts' own terms only; nothing judged or carried over. Places are line ranges of the plain copies:

- X-276a: `research-runs\kit-arch-2026-12-01\B\adas\2408.08435.txt` (paper, pdftotext copy, Windows-1252 bytes)
- X-276b: `research-runs\kit-arch-2026-12-01\B\adas\project.txt` (project page)
- X-308: `research-runs\kit-redo-2026-12-07\kit\B-agents\speculative-actions\text.txt`
- X-309: `research-runs\kit-redo-2026-12-07\kit\B-agents\speculative-paste\text.txt`

| id | key | lines in plain copy | lines read | entries |
|---|---|---|---|---|
| X-276 | B8 (ADAS, Hu, Lu, Clune, ICLR 2025, arXiv 2408.08435v2) | 2170 paper + 279 project page | 1-2170 and 1-279 (all) | P46-1 to P46-15 |
| X-308 | B18 (speculative actions; Ye et al., arXiv 2510.04371v2) | 1493 (plus UTF-8 copy 1460 for formulas) | 1-1493 (all) | P46-16 to P46-26 |
| X-309 | B18 (PASTE; Sui et al., arXiv 2603.18897v3) | 1084 (plus UTF-8 copy 1183 for formulas) | 1-1084 (all) | P46-27 to P46-33 |

Notes on X-276 before the entries. The project page (X-276b) holds no figure or mechanism beyond the paper: it repeats
the TL;DR (55-59), the code of four discovered agents (69-239), and the captions of figures 2 and 3 and tables 1 and 5
(250-261). Its captions place the agents differently from the paper's appendix G: the page puts the Multi-Step Peer
Review agent and the Divide and Conquer agent under "Science QA" (174, 210) and the Verified Multimodal agent under
"Math" (241); appendix G of the paper says the first two "were discovered during the search in the Reading
Comprehension domain (GPQA)" (X-276a 1661), though GPQA is the paper's Science domain (195, 1630). Recorded as the
texts give it.

## P46-1. Meta Agent Search: a meta agent programs new agents from an ever-growing archive (X-276, B8)
- What it is: a foundation model acting as "meta agent" writes a new agentic system in code, conditioned on an archive
  of all earlier designs with their scores; the new agent is evaluated on validation data and added to the archive with
  its metrics; the next iteration conditions on the larger archive. "(1) The archive is (optionally) initialized with
  baseline agents ... (2) Conditioned on the archive, the meta agent designs a new agent by generating a high-level
  description of the new idea ... and then implementing it in code. The design then undergoes two self-reflection ...
  steps ... to ensure it is novel. (3) The generated agent is evaluated using validation data from the target domain.
  If errors occur during evaluation, the meta agent performs a self-reflection step to refine the design, repeating
  this process up to five times if necessary. (4) Finally, the agent is added to the archive along with its evaluation
  metrics, and the process continues ... until the maximum number of iterations is reached" (116-123).
- Law: Algorithm 1 (2084-2122): "Input: Target domain validation data, maximum iterations N ... Initialize archive A
  with baseline agents ... for i = 1 to N do: Design Step ... (a) Outputs design reasoning (b) Implements the design in
  code (c) Performs two self-reflection steps to ensure novelty and correctness; Evaluation Step ... (a) If the agent
  produces errors during evaluation, refine the design up to 5 iterations (b) Re-run the evaluation after each
  refinement; Update Step: Add the refined agent and its evaluation metrics to the archive A ... Return: Final archive
  A". The quantity maximised: "we calculate the performance (e.g., success rate or F1 score) as the metrics for the meta
  agent to maximize" (124). The archive is not pruned or selected in the text: every evaluated agent is added (123,
  2118); the whole archive goes into the main prompt, "initialized with baselines, updated at every iteration" (725).
- Sizes: iterations N = 25 on ARC (191); N = 30 on each of DROP, MGSM, MMLU, GPQA (195). Two self-reflection rounds per
  design (735, 2106). Up to five error-repair rounds (746, 2112). One new agent per iteration (2092-2118). Framework
  given to the meta agent "within 100 lines of code" (115), "fewer than 100 lines of code (excluding comments)" (756).
  Cost per run: about $500 (ARC), about $300 (a reasoning-domain run) in API costs (2166).
- Conditions: identical implementation in every domain, "with the only variation being task-specific descriptive text
  included in the prompt" (127). Search runs "independently within each domain" (195). Meta agent "gpt-4o-2024-05-13";
  discovered agents and baselines evaluated with "gpt-3.5-turbo-0125" (1284, 1621).
- Cannot do: "we only evaluate Meta Agent Search on single-step QA tasks" (375-376); one objective only, "(i.e.,
  performance)", not cost, latency or robustness (367-368); "the design of the search algorithm is relatively simple,
  focusing solely on exploring interesting new designs" (379-380); "we targeted only one domain during the search"
  (382).
- Depends on: P46-2, P46-3, P46-4, P46-5, P46-6.
- Place: s.3 (114-124); fig. 1 caption (60); appendix B (716-752); appendix H (2081-2122).

## P46-2. ADAS as an optimisation: search space, search algorithm, evaluation function (X-276, B8)
- What it is: the field is framed as an optimisation with three parts. The search space "defines which agentic systems
  can be represented and thus discovered" (107-108); the search algorithm "defines how ADAS algorithms explore the search
  space" and must weigh exploration against exploitation, "quickly discover high-performance agentic systems and avoid
  remaining stuck in a local optimum" (109-110); the evaluation function "defines how to evaluate a candidate agent on
  those objectives", e.g. "performance, cost, latency, or safety" (111-112).
- Law: "Automated Design of Agentic Systems (ADAS) involves using a search algorithm to discover agentic systems across a
  search space that optimize an evaluation function" (101-102).
- Sizes: none stated.
- Conditions: a search space limits what can be found: PromptBreeder "mutate[s] only the text prompts of an agent ...
  agents that have a different workflow than the predefined one can not be represented" (108). Existing search
  algorithms named: reinforcement learning (GPT-Swarm), a foundation model generating solutions iteratively
  (PromptBreeder) (110). Existing evaluation: accuracy on validation data (112).
- Cannot do: none stated.
- Depends on: none.
- Place: s.2, fig. 2 (73-113).

## P46-3. Code as the search space: the agent is one `forward` function over a small framework (X-276, B8)
- What it is: the whole agentic system (prompts, tool calls, workflow, control flow) is written as Python code; the
  meta agent writes only a `forward(self, taskInfo)` that "takes in the information of the task and outputs the
  agent's response" (115), using a framework that supplies a model-query module and prompt formatting. "Given that most
  programming languages ... are Turing Complete, searching within a code space theoretically enables an ADAS algorithm
  to discover any possible agentic systems" (64). Reasons the text gives for code over graphs or networks: readable
  code ("better interpretability ... making debugging easier"), it can build on existing frameworks (LangChain, RAG,
  search tools), and FMs bring coding priors; "search algorithms in custom search spaces, such as graphs, may be much
  less efficient due to the absence of these priors" (113).
- Law: framework (Code 1, 758-1142): every piece of information is a namedtuple `Info(name, author, content,
  iteration_idx)` (762); `FM_Module(output_fields, name, role='helpful assistant', model='gpt-3.5-turbo-0125',
  temperature=0.5)` (892-894) builds the prompt "by concatenating all input Info objects into a structured format,
  with each Info titled by its metadata" (756) and asks for a JSON reply with the named fields (768-772); calls retry
  on rate-limit errors with exponential backoff (`@backoff.on_exception(backoff.expo, openai.RateLimitError)`, 782).
- Sizes: framework under 100 lines (756). Against prompt-only search (OPRO, "Prompt Optimization"), table 1 (test,
  GPT-3.5): Reading Comprehension F1 69.1 ± 0.9 vs Meta Agent Search 79.4 ± 0.8; Math 30.6 ± 3.2 vs 53.4 ± 3.5;
  Multi-task 67.6 ± 3.2 vs 69.6 ± 3.2; Science 32.9 ± 3.2 vs 34.6 ± 3.2 (229-233). Best hand-designed per domain:
  Reading 65.8 ± 0.9 (Role Assignment), Math 39.0 ± 3.4 (LLM Debate), Multi-task 65.9 ± 3.2 (COT-SC), Science 31.6 ±
  3.2 (Self-Refine) (217-225). Headline gains stated: "F1 scores ... by 13.6/100 and accuracy rates by 14.4%" (235).
- Conditions: "it is inefficient in practice to avoid providing the meta agent any basic functions such as FM query
  APIs or existing tools" (115); "Although we can theoretically allow any components ... to be programmed from scratch
  ... it is not efficient in practice" (377-378). On ARC the agent must write code for the transformation rule; two tool
  functions are provided, one testing generated code on the example grids, one applying it to the test grid (191,
  1271-1284).
- Cannot do: other work that learns workflows as graphs or networks keeps components such as tool use fixed (353-357);
  the text claims code covers all designs, not that the search finds them.
- Depends on: P46-1.
- Place: s.2 last paragraph (113); s.3 (115); appendix C (754-1268); table 1 (203-233).

## P46-4. Two rounds of self-reflection on each new design, with a list of known wrong implementations (X-276, B8)
- What it is: after the meta agent's first proposal it is prompted twice more on its own output: round 1 checks
  "Interestingness" against the archive ("Compare the proposal and the architectures in the archive CAREFULLY,
  including their actual differences in the implementation"), "Implementation Mistakes" and "Improvement" (737-743);
  round 2: "Using the tips in '## WRONG Implementation examples' section, further revise the code" (745). The main
  prompt carries a collected list of "common mistakes that the meta agent may make ... We found it effective in
  improving the quality of the generated code" (727, 734). Output is a JSON object with keys "thought" (insights,
  overall idea, implementation steps), "name", "code" (729-730); system prompt "Make sure to return in a WELL-FORMED
  JSON object" (719).
- Law: none stated beyond the prompts.
- Sizes: two reflection rounds (735). No measured effect of the reflection or the mistake list is given ("found it
  effective", 727, without a figure).
- Conditions: the novelty check is the meta agent's own judgment against the archive in its prompt (738).
- Cannot do: none stated.
- Depends on: P46-1.
- Place: appendix B (716-746).

## P46-5. Runtime-error repair loop before evaluation counts (X-276, B8)
- What it is: when the generated agent throws an error during evaluation, the error text is fed back with "Carefully
  consider where you went wrong ... try to debug the current code to implement the same thought", and evaluation is
  re-run (751-752, 2110-2116).
- Law: "This process is repeated up to five times if errors persist" (746).
- Sizes: up to 5 repairs (746, 2112).
- Conditions: the repair keeps "the same thought" (the design idea) and changes only code (752).
- Cannot do: the text does not say what happens to an agent still failing after five repairs.
- Depends on: P46-1.
- Place: appendix B (746-752); appendix H (2108-2116).

## P46-6. Evaluation by score on a held-back validation set, repeated to damp sampling noise (X-276, B8)
- What it is: the fitness of a candidate agent is its accuracy (or F1) on a validation sample of the target domain;
  reported results are on a separate held-out test set; evaluation is repeated where sets are small "to reduce the
  variance from the stochastic sampling of FMs" (191).
- Law: ARC accuracy by "Exact Match between the reference solution and the predicted answer" (1284). Tables report
  "test accuracy and the 95% bootstrap confidence interval"; entries are bolded when "median falls within the 95%
  confidence interval of the highest-performing treatment" (203).
- Sizes: ARC: questions with grids up to 5 x 5 from "Public Training Set (Easy)", validation 20, test 60, each evaluated
  five times (191). GPQA diamond: validation 32, test 166, evaluated five times; other domains: validation 128, test 800,
  evaluated once, "to maintain a consistent total number of evaluations" (1621). DROP one-shot, others zero-shot (1621).
- Conditions: "To reduce costs during search and evaluation, we sample subsets of data from each domain" (1621).
- Cannot do: "this approach is both expensive and misses a lot of information"; detailed running logs with "failure and
  success modes" are not used (382, 2167); tasks without ground-truth answers are not covered (382).
- Depends on: none.
- Place: s.4.1 setup (191); appendix D (1284); appendix E (1621); appendix J (2167).

## P46-7. Stepping stones: later designs combine earlier archive entries that did not score at once (X-276, B8)
- What it is: designs in the archive serve as stepping stones; ideas that did not raise the score when they appeared
  are combined later into better agents, "resembling crossover in evolution via LLMs" (193).
- Law: none stated.
- Sizes: on ARC, the pattern "uses multiple COTs to generate possible answers, refines them, and finally ensembles the
  best answers" emerged at iteration 3 and was reused afterwards; diverse feedback, trait experts (efficiency,
  simplicity), and simulated human-like feedback emerged at iterations 5, 11 and 12, and the best agent combines all
  three (193). Figure 3a plots held-out test accuracy against iteration 1 to 25 (axis 0 to 14 %), median of five
  evaluations with 95 % bootstrap interval (131-184); no per-iteration numbers are given in the text.
- Conditions: shown on one ARC run (193).
- Cannot do: none stated.
- Depends on: P46-1.
- Place: s.4.1 results (193); fig. 3 (131-184).

## P46-8. Split of model roles: a strong model designs, a cheaper model runs the designed agents (X-276, B8)
- What it is: the meta agent uses GPT-4 ("gpt-4o-2024-05-13"), while discovered agents and baselines are evaluated
  with GPT-3.5 ("gpt-3.5-turbo-0125") "to reduce compute cost" (191, 1284, 1621). The evaluation calls dominate cost.
- Law: none stated.
- Sizes: "A single run of search and evaluation on ARC ... costs approximately $500 USD in OpenAI API costs, while a run
  within the reasoning and problem-solving domains ... costs about $300 USD. The primary expense comes from querying the
  'gpt-3.5-turbo-0125' model during the evaluation of discovered agents" (2166-2167). "gpt-4o-mini" is "less than
  one-third the price ... and offers better performance, suggesting that we could achieve improved results ... at just
  one-third of the cost" (2167; an expectation, not a run).
- Conditions: none stated.
- Cannot do: token counts are not given; cost is in dollars only (2166).
- Depends on: P46-6.
- Place: appendix J (2165-2167).

## P46-9. Transfer of discovered agents across domains and across models (X-276, B8)
- What it is: the top 3 agents found on one domain or with one model are run unchanged on others.
- Law: none stated.
- Sizes: MGSM top 3 (Dynamic Role-Playing Architecture; Structured Multimodal Feedback Loop; Interactive Multimodal
  Feedback Loop): MGSM 53.4 / 50.2 / 47.4; GSM8K 69.5 / 64.5 / 64.9 (best baseline 43.6, LLM Debate); GSM-Hard 31.2 /
  30.1 / 27.6 (best baseline 18.0) (table 2, 249-275); SVAMP 81.5 / 82.6 / 80.6 (best baseline 78.5); ASDiv 91.8 / 89.9
  / 89.8 (best baseline 89.2) (table 4, 605-645). Beyond math: MMLU 62.4 / 67.0 / 64.8 (baselines 63.5 to 65.9); DROP F1
  70.4 / 70.4 / 71.9 (baselines 59.2 to 65.8); GPQA 28.6 / 28.7 / 29.9 (baselines 26.9 to 31.6) (table 5, 647-709).
  Stated gains: "25.9% on GSM8K and 13.2% on GSM-Hard" (244). ARC top 3 searched with GPT-3.5 (Structured Feedback and
  Ensemble; Hierarchical Committee Reinforcement; Dynamic Memory and Refinement): GPT-3.5 13.7 / 13.3 / 12.7;
  Claude-Haiku 5.0 / 8.3 / 9.7; GPT-4 30.0 / 32.3 / 37.0; Claude-Sonnet 38.7 / 39.7 / 48.3; baselines best per model
  8.0 (LLM Debate, GPT-3.5), 7.0, 23.0, 39.3 (Self-Refine, Sonnet) (table 3, 297-349; column assignment of the baseline
  rows read from the flattened table, 314-334). Models: "gpt-4o-2024-05-13", "claude-3-haiku-20240307",
  "claude-3-5-sonnet-20240620" (604).
- Conditions: transferred math agents "do not fully match agents specifically designed for the target domains" but
  "outperform (in Reading Comprehension and Multi-task) or match (in Science)" baselines (711). With GPT-3.5 the best
  ARC agent has "a complex feedback mechanism, but when we transfer to other advanced models, the agent with a simpler
  feedback mechanism but more refinement becomes a better agent"; the authors read this as GPT-3.5 having "worse
  capability in evaluating and refining" (374).
- Cannot do: none stated.
- Depends on: P46-1.
- Place: s.4.3 (237-289); table 3 (297-349); s.6 (374); appendix A (601-711).

## P46-10. Seeding the archive with hand-designed agents versus starting empty (X-276, B8)
- What it is: the archive is either seeded with the baselines (standard) or left empty; the seed changes where search
  goes.
- Law: none stated.
- Sizes: table 6 (2133-2163), empty / seeded: Reading F1 73.9 ± 0.9 / 79.4 ± 0.8; Math 67.5 ± 3.3 / 53.4 ± 3.5;
  Multi-task 68.5 ± 3.3 / 69.6 ± 3.2; Science 32.7 ± 3.2 / 34.6 ± 3.2 (values read from the flattened rows 2159-2163 in
  the order of the column headings).
- Conditions: "incorporating initial solutions generally leads to better performance, except in the math domain, where
  starting without initialization yields superior results" (2133); the authors' hypothesis: no predefined patterns
  "encouraged a broader and more diverse exploration of reasoning strategies within the limited number of iterations"
  (2131).
- Cannot do: the conditions under which an empty start wins are left open (2132).
- Depends on: P46-1.
- Place: appendix I (2124-2163).

## P46-11. Gains from the agent's design are bounded by what the model knows (X-276, B8)
- What it is: stated as a hypothesis: where the model lacks the knowledge (Science, Multi-task), redesigning the agent
  improves little; where it has it (Reading, Math), errors "could mainly be hallucinations or calculation mistakes,
  which can be mitigated through well-designed agentic systems" (235).
- Law: none stated.
- Sizes: gap over best baseline: Reading +13.6 F1, Math +14.4 points, Multi-task and Science "smaller" (235; table 1).
- Conditions: hypothesis only (235: "We hypothesize").
- Cannot do: not tested in the text.
- Depends on: P46-3.
- Place: s.4.2 results (235).

## P46-12. Discovered pattern: many candidates, filtered by test, critiqued, refined, top-3 joined (X-276, B8)
- What it is: the best ARC agent ("Structured Feedback and Ensemble Agent"): generate candidate programs in parallel;
  keep only those passing at least one example; collect human-like feedback and three role experts' feedback on each;
  refine each with the merged feedback, re-testing after each refinement and keeping a refinement only if it passes at
  least one example; sort by examples passed; a final module reads the top 3 and writes the answer.
- Law: Code 3 (1302-1618): `num_candidates = 5`, temperature 0.8 (1322-1328); filter `if len(correct_examples) > 0`
  (1356); experts `['Efficiency Expert', 'Readability Expert', 'Simplicity Expert']` at temperature 0.6 (1422-1430);
  `max_refinement_iterations = 3` at temperature 0.5 (1480-1486); feedback merged by `' '.join(set(combined_feedback.
  split()))` "# Avoid redundancy" (1512-1514); `sorted_solutions[:3]` (1572); final decision temperature 0.1 (1586-1588).
  Figure 3b draws it as "5 COTs ... Ensemble Top-3 Answers ... Refinement 3 times" (158-181).
- Sizes: 13.7 ± 3.9 % on ARC with GPT-3.5, 38.7 ± 5.5 % with Claude-Sonnet (table 3, 343-349).
- Conditions: needs an executable check (the example grids) to filter and rank (1271-1284).
- Cannot do: none stated.
- Depends on: P46-1 (it is an output of it).
- Place: fig. 3b (156-184); appendix D Code 3 (1300-1618); project page 69-132.

## P46-13. Discovered pattern: cross-critique among role experts before a joining decision (X-276, B8)
- What it is: "Multi-Step Peer Review Agent": four role modules (Physics, Chemistry, Biology Expert, Science Generalist)
  answer; each answer is critiqued by the three critics of the other roles; each expert refines with the critiques it
  got; a final decision module at temperature 0.1 reads all refined answers.
- Law: Code 4 (1663-1823): `for i ... for j ... if i != j: critic_modules[j]([...all_answer[i][0]])` (1755-1775).
- Sizes: 4 experts, 4 x 3 = 12 critiques, one refinement each, one join (1699-1815). No score is given for this agent
  alone.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P46-1.
- Place: appendix G (1659-1823); project page 138-172.

## P46-14. Discovered pattern: decompose, give sub-problems to experts round-robin, integrate (X-276, B8)
- What it is: "Divide and Conquer Agent": a decomposition module lists sub-problems (split on newlines); each goes to one
  of four role experts in turn (`specialized_experts[i % len(specialized_experts)]`); an integration module at
  temperature 0.1 joins the sub-solutions. A third shown agent ("Verified Multimodal Agent", MGSM) makes a visual
  representation of the problem, has a verification module check and correct it, then solves with chain of thought
  using the verified representation (1969-2079).
- Law: Code 5 (1829-1967); Code 6 (1969-2079).
- Sizes: 4 experts (1863-1867); sub-problem count set by the decomposer's output lines (1911-1913). No scores given for
  these agents alone.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P46-1.
- Place: appendix G (1829-2079); project page 178-239.

## P46-15. The hand-designed baselines as the paper sizes them (X-276, B8)
- What it is: the seven baselines, all re-implemented in the same framework (192): COT; COT-SC (parallel answers then
  ensemble); Self-Refine (critic then refine, early stop); LLM Debate (role-assigned debaters); Quality-Diversity
  (simplified Intelligent Go-Explore, diverse answers ensembled); Step-back Abstraction; Role Assignment (one call picks
  a role, a second answers in it) (192, 201, 1654).
- Law: Self-Refine, Code 2: critic returns `correct`; loop breaks when `correct.content == 'True'` (1222-1242).
- Sizes: COT-SC "N = 5 answers" by "majority voting or an FM query"; Self-Refine "up to five refinement iterations, with
  an early stop if the critic deems the answer correct" (`N_max = 5`, 1204); LLM Debate "two rounds"; Quality-Diversity
  "three iterations" (1654). Scores: table 1 (217-225).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: s.4.1 baselines (192); s.4.2 baselines (201); appendix C Code 2 (1144-1268); appendix F (1653-1654).

Also in X-276, not a mechanism of how work is organised: safety measures, "containerized execution of all generated
code in secure, isolated environments, thorough manual inspections ... and clear warnings in our codebase" (359); the
future-work list (higher-order ADAS, online continual learning, multi-objective search with NSGA-II, richer evaluation
from running logs, generalist search across domains) (362-384); related work (291-357); references (393-548).


# X-308. Speculative Actions (Ye, Ahuja, Liargkovas, Lu, Kaffes, Peng; arXiv 2510.04371v2, 23 Apr 2026)

Read whole: `text.txt` lines 1-1493 (body 1-702, references 708-829, appendices A to C.4 832-1493). The plain copy lost
the Greek letters and summation signs of the formulas; they were recovered from a second copy made with
`pdftotext -enc UTF-8` into `kit-final\accounts\plain\X-308-specactions-utf8.txt` (1460 lines). Places are given in
`text.txt` lines; where a formula is quoted from the UTF-8 copy its line there is given as "u" plus the line.

## P46-16. Speculative actions: a fast Speculator guesses the next API response so the next call starts early (X-308, B18)
- What it is: every agent step (LLM call, tool or MCP call, human reply) is modelled as a blocking API call. While the
  Actor's real call for step t runs, a faster Speculator guesses k possible responses; for each guess the system computes
  the implied next state and pre-launches the implied next API call, storing the pending result in a cache keyed by the
  call. When the real response arrives and the policy issues the next call, a cache hit skips the invocation and only
  awaits the pre-launched result. "committing only when predictions match" (19); "validation, not waiting, is the
  critical path ... an as-if-sequential, lossless interface with parallel, opportunistic internals" (90-92).
- Law: policy (h_t, q_t) <- pi(s_t) (196); async call returns a future, `await` blocks (200-205); cache C: (h, q) ->
  pending action (204). Algorithm 1 (249-292): "if (h_t, q_t) in C then [cache hit] a_t <- await(C[(h_t, q_t)]) ...
  continue"; else "Actor: Issue real request (returns future)"; "Speculator: {a^_t(i)} i=1..k <- await(g^(s_t, (h_t,
  q_t)))  [Actor and speculator run in parallel]"; for each i: s^_{t+1}(i) <- f(s_t, a^_t(i)); (h^_{t+1}(i),
  q^_{t+1}(i)) <- pi(s^_{t+1}(i)); "Pre-launch" and "Cache speculative pending actions"; then "Wait for resolved a_t
  from Actor". Assumption 1: the guess implies the true next call "with probability p > 0" (232-234). Assumption 2:
  "Multiple API calls can be launched concurrently, and pre-launched calls that do not correspond to the realized
  trajectory have no externally visible side effects (or can be rolled back)" (238-240).
- Sizes: headline "up to 55% next-action prediction accuracy, translating into up to 20% latency reductions" (21-23,
  128-129). Agent run times quoted as motivation (table 1, 40-45): OS tasks 10-20 min, deep research 5-30 min, data
  pipeline 30-45 min, Kaggle chess game 1 hour.
- Conditions: Assumption 2 "is satisfied under modest traffic for many external APIs (e.g., web search, OpenAI LLM
  queries, email lookups). For self-hosted LLMs, concurrent calls also incur only minimal additional cost due to
  continuous batching" (242-244). Speculators named: "smaller LLMs, same LLM with reduced prompts and reasoning steps,
  and domain heuristics" (99-101). Results are "achieved with a simple single-step speculation" (129-130).
- Cannot do: Algorithm 1 "is only a simple demonstration"; multi-step and adaptive (confidence-weighted, beam-like)
  speculation are named as extensions (311-318).
- Depends on: P46-17.
- Place: s.1 (28-137); s.2 (182-325); fig. 1 (59-83).

## P46-17. Losslessness by guards, safety envelopes and repair paths; speculation only where wrong guesses can be undone (X-308, B18)
- What it is: the final outcome must equal that of a strictly sequential agent. Three devices: "(a) semantic guards
  (actors confirm equivalence of state transitions before commit), (b) safety envelopes (only idempotent, reversible, or
  sandboxed speculative side effects), and (c) repair paths (rollback or compensating actions when a guess is
  rejected)" (103-107). Wrong branches are discarded and execution proceeds as usual (91, 380-383).
- Law: "speculation must be limited to cases where mispredictions are reversible, via forking, snapshot restoration, or
  roll-forward repair (e.g., refund/replace)" (324-325).
- Sizes: none stated.
- Conditions: natural and cheap in "web search, pre-checkout shopping carts, and OS-level operations in a sandbox"
  (107-109); rollback "trivial" in chess, overwrite "easy" in OS tuning (321-322).
- Cannot do: "many systems involve irreversible or externally visible effects (e.g., deleting records, placing orders),
  where naive speculation is harmful" (322-324).
- Depends on: P46-16.
- Place: s.1 (103-109); s.2 "Side effects and safety" (320-325).

## P46-18. Expected latency of one-step breadth speculation and its 50 % ceiling (X-308, B18)
- What it is: closed form for the ratio of expected runtime with Algorithm 1 to sequential runtime, under exponential
  latencies; a hit at step t makes step t+1 a cached step with no speculation window of its own, so hits cannot occur in
  consecutive rounds.
- Law: Proposition 1 (294-306; u196-223): speculator latency Exp(alpha), real call Exp(beta), beta < alpha, guesses
  independent; with p(k) = 1 - (1 - p)^k "the probability of at least one of the k speculations hit" (306),
  E[Ts]/E[Tseq] = 1 - (1/T)(alpha/(alpha+beta)) [ (T-1)p(k)/(1+p(k)) + p(k)^2/(1+p(k))^2 - (p(k)^2/(1+p(k))^2)
  (-p(k))^(T-1) ], which tends as T -> infinity to 1 - (p(k)/(1+p(k))) (alpha/(alpha+beta)). Proof (832-923): time
  saved per hit E[(B - A)+] = alpha/(beta(alpha+beta)) (853-857); expected hits S_n = p(k)(1 + S_{n-2}) + (1 -
  p(k))S_{n-1}, S_0 = 0, S_1 = p(k) (865-870), solved S_n = p(k) n/(1+p(k)) + (p(k)^2/(1+p(k))^2)(1 - (-p(k))^n)
  (906-908); E[Tseq] = T/beta (837).
- Sizes: "the end-to-end latency reduction has an upper bound of 50%, occurring when p = 1 and alpha = infinity" (308-309).
- Conditions: independence across steps; transition f and parameter construction pi negligible (294-297).
- Cannot do: the ceiling holds for single-step speculation; "This can be further improved by the multi-step extension"
  (309).
- Depends on: P46-16.
- Place: s.2 Proposition 1 (294-309); appendix A (832-923).

## P46-19. Breadth k: more branches raise the hit probability and the token cost; duplicate guesses are killed (X-308, B18)
- What it is: launching k branches per step raises p(k) = 1 - (1 - p)^k; cost rises with the number of distinct
  branches; the cost and latency expressions are both governed by p(k), so k can be tuned offline from an estimate of
  p(k) (598-602).
- Law: Theorem 3 (582-596; u423-447): E[Mspec - Mseq]/E[Mseq] = k~ - (1/T)(k~ + alpha/(alpha+beta)) [ (T-1)p(k)/(1+p(k))
  + p(k)^2/(1+p(k))^2 - (p(k)^2/(1+p(k))^2)(-p(k))^(T-1) ], tending to k~ - (k~ + alpha/(alpha+beta)) p(k)/(1+p(k)),
  where "k~ denote[s] the number of distinct actions produced across the k speculative branches ... in which case we kill
  the duplicated speculation processes" (585, 595-596). Cost model: "fixed token per unit time and fixed per token cost"
  (573); "c denote[s] the cost per unit time for both speculation and real API work" (1131). Proof (1160-1173): Mseq
  about T/beta, Mspec about (T/beta)(k~ + 1) - S_{T-1}(k~ + 1/(alpha+beta)), because each hit (i) leaves the cached next
  step without a speculation window and (ii) overlaps generation with execution (1169-1171). Theorem 5 restates
  Proposition 1 and Theorem 3 together (1138-1158).
- Sizes: chess (fig. 2, 336-354, 403-406; 5 runs, 30 steps): 1, 2, 3 predictions give prediction accuracy about 31.3 %,
  41.3 %, 54.7 % and time saved about 11.8 %, 15.0 %, 19.5 % (pairing of the figure's labels read from the flattened
  figure; the text states only "using 3 predictions yields an average time saving of 19.5% with an average prediction
  accuracy of 54.7%", 405-406). Figure 6 (606-631): extra tokens used about 100 % to 180 % against time spent about 75 %
  to 95 % of sequential for 1, 2, 3 speculations and target steps 20, 30, 40, 50; "this non-linear dependence on k in the
  cost increase ratio" (601-602).
- Conditions: same as P46-18.
- Cannot do: none stated.
- Depends on: P46-18.
- Place: s.5.1 (570-602); appendix C.1 (1120-1173); fig. 6 (606-631).

## P46-20. Confidence-aware selective speculation: launch branches in falling confidence while the marginal hit gain beats the cost (X-308, B18)
- What it is: if each branch comes with a confidence estimate ("from intrinsic model logits, or from a separately-trained
  auxiliary predictor", 608-609), choose at each window how many of the top branches to launch. The problem is a two-mode
  dynamic programme (speculation window, or a cached step that collects the latency gain).
- Law: objective max sum_t (r * latency - c * cost) (626-631); latency gain l = r(a - b) > 0, a and b the fixed actor and
  speculator latencies (633-635); q(m; p) = 1 - prod_{j=1..m}(1 - p_(j)), p_(1) >= ... >= p_(k) (637-638). Theorem 4
  (640-655; u515-524): m*_t(p) in argmax over m in {0..k} of {q(m; p) Delta_t - c m}; "Delta_T = 0, Delta_{1:T-1} = l -
  E max_m {q(m; P) Delta_{t+1} - c m}"; stationary case: Delta_t collapse to Delta*, "branches are added greedily in
  descending confidence order while Delta* · delta q(m; p) >= c". Bellman equations V_t(1) = l + V_{t+1}(0), V_t(0) = E
  max_m [-c m + q V_{t+1}(1) + (1 - q) V_{t+1}(0)] (1295-1302). Corollary 6 (1333-1388): optimal average reward g = max_m
  [q-bar(m) l - c m]/(1 + q-bar(m)); Delta* = l - g; marginal gain delta q(m; p) = prod_{j=1..m}(1 - p_(j)) p_(m+1),
  nonincreasing in m ("diminishing returns"), hence a greedy stopping rule (1369-1388).
- Sizes: runtime "simply sorts confidences and adds branches greedily, requiring O(k) computation per step" (661-662).
  Empirical (chess): continue only with branches whose predicted accuracy "exceeds 50%"; "achieves the lowest additional
  token cost while providing greater latency reduction than naively launching 1 or 2 speculations per step" (664-669);
  figure 6 caption: "lowest cost at latency comparable to three fixed predictions" (626-631).
- Conditions: accuracy vectors drawn independently across epochs from a known distribution that may vary in time
  (1267-1268); Delta* is estimated offline under stationarity (661).
- Cannot do: the experiment uses "a simple constant-threshold approximation of the stationary rule" (664), not the full
  policy.
- Depends on: P46-19.
- Place: s.5.2 (604-669); appendix C.3 (1255-1388).

## P46-21. Depth-focused speculation: chained guesses, bounded at a/b steps ahead (X-308, B18)
- What it is: whenever a speculative or real call returns, launch one new real call and one speculation on top of that
  branch; when a real result contradicts a guess, all its descendants are discarded (1403-1406). Branch count stays
  bounded: "the system can run at most a/b speculative steps ahead ... does not scale with the horizon T" (676-680).
- Law: Theorem 7 (1412-1426; main text 682-690), real latency fixed a, speculative b < a: E[Tseq - Tspec]/E[Tseq] =
  ((T-1)/T) p (1 - b/a); cost E[Mspec - Mseq]/E[Mseq] about ((T-1)/T)[(1 - p)(a/(2b) - 1/2) + p] (main-text form, 682-683;
  the appendix's exact expression, 1420-1426 and 1479-1482, is garbled in both plain copies). Per-step tokens on a miss
  a + (a - b) + (a - 2b) + ... + (a - floor(a/b) b); on a hit a + floor(a/b) b (1460-1475).
- Sizes: "depth speculation improves the latency coefficient from p/(1+p) to p, increasing the theoretical speedup ceiling
  from 1/2 to 1" (685-688); cost highest-order term "(1 - p)(a/2b - 1/2)" (688-690, 1490).
- Conditions: deterministic latencies a, b (1409-1410); "Analyzing the optimal policy in this full space is highly
  non-trivial" (1393-1394); breadth and depth are analysed as two extremes only (1397-1401).
- Cannot do: no experiment of depth speculation is reported; the mixed breadth-and-depth policy is not solved (1392-1394).
- Depends on: P46-16.
- Place: s.5.3 (671-690); appendix C.4 (1390-1491).

## P46-22. Turn-based play: the waiting player analyses replies to the opponent's predicted moves (X-308, B18)
- What it is: while player P reasons, player Q's Speculator predicts P's top-k moves "ordered by confidence"; Q launches
  an analysis for each; on P's move, a match commits that branch and terminates the others, a miss discards all and Q
  computes normally (359-386). "This pipeline is lossless: the final trajectory remains identical to non-speculative
  play" (385-386).
- Law: time saved = (Tseq - Ts)/Tseq; prediction accuracy = "fraction of rounds in which any speculative prediction
  matches the actual move" (398-401).
- Sizes: Actor GPT-5 high reasoning effort; Speculator GPT-5 low reasoning effort with a move-prediction system prompt
  (388-394); "using the same model for both Speculator and Actor, but with different prompts, maximizes prediction
  accuracy while keeping speculation fast" (388-389). TextArena (356). 5 runs, 30 steps; 3 predictions: 19.5 % time
  saved, 54.7 % accuracy (403-406).
- Conditions: "if the resulting position is trivial, little acceleration is realized; large gains occur only when
  predictions lead to positions requiring deep analysis"; API latency is stochastic under backend load, so "measured
  latency reductions ... are not perfectly reproducible" (408-414).
- Cannot do: none stated.
- Depends on: P46-16.
- Place: s.3.1 (334-414).

## P46-23. Dialogue agent: predict the user's next request and pre-run its API calls while the user types (X-308, B18)
- What it is: state = conversation history; the Speculator predicts (1) the user's next query and (2) the API calls and
  parameters it will need, including how many (k is predicted, not fixed) (429-439). Several speculator models may run
  in parallel and pool their candidate calls (448-453). On the true utterance the Actor validates: "correct predictions
  are committed immediately (eliminating latency), while incorrect ones are discarded without affecting correctness"
  (456-458).
- Law: "APIs prediction accuracy, defined as the fraction of speculative API calls that match the ground-truth APIs
  required to resolve the user's query" (460-463).
- Sizes: tau-bench retail; "115 tasks with 15 APIs (7 write, 8 read-only)" (930-935). Speculators gpt-5-nano, gpt-5-mini,
  gpt-5, gemini-2.5-flash with reasoning budgets 1024/2048/4096 tokens (441-445). "between 22% and 38% of API calls are
  correctly predicted"; stronger models and the multi-model pool score higher (467-469). Low-budget models speculate "in
  only 2-3 seconds ... well below the average user typing time of about 30 seconds (assuming 40 words per minute)";
  "in roughly one third of turns, the agent can respond faster" (469-472). At the typing-time line the multi-model
  setting reaches "approximately 34% prediction accuracy" (1179-1183).
- Conditions: the speculation window is the user's typing time (469-472); time cost = time to first token + output time
  (1179-1180).
- Cannot do: the text measures prediction accuracy, not end-to-end latency, in this environment (460-472).
- Depends on: P46-16, P46-17.
- Place: s.3.2 (416-472); appendix B.1 (928-935); appendix C.2.1 (1177-1193).

## P46-24. Retrieval agent: guess the tool's result, reason ahead on it, match the next call strictly (X-308, B18)
- What it is: a ReAct agent on HotpotQA calls Search(), Lookup(), Finish() against Wikipedia; the Speculator predicts the
  API response, the Actor reasons on each predicted state and chooses the next call; a branch counts only if the next
  call equals the one made under the true response (940-962).
- Law: strict match "only when h^_{t+1} = h_{t+1} and q^_{t+1} = q_{t+1} ... even minor parameter differences (synonyms,
  word order) count as mismatches" (959-962).
- Sizes: Speculators GPT-5-nano, GPT-4.1-nano, Gemini-2.5-flash; k in {1, 3} (964-966); Actor gemini-2.5-flash (fig. 4,
  489-492). "up to 46% of the time with top-3 prediction"; accuracy "improves significantly from top-1 to top-3"
  (490-496, 970-973).
- Conditions: "stronger models often yield lower accuracy, as their more diverse and context-specific queries ... are
  penalized under strict matching. In contrast, weaker models tend to produce simpler, more predictable outputs"
  (976-981).
- Cannot do: none stated.
- Depends on: P46-16.
- Place: s.3.3 (474-498); appendix B.2 (937-981).

## P46-25. Lossy speculation in a control loop: fast provisional actions, overwritten by the slow Actor (last write wins) (X-308, B18)
- What it is: where waiting itself does harm, the Speculator applies provisional actions at once and the Actor's later
  decision "simply overwrites any speculative action, removing the need for complex rollbacks" (502-508). The Actor's
  decision "resets the Speculator's context, preventing drift from the validated narrative" (538-540).
- Law: last-write-wins (506-507). Speculator proposes "each second"; Actor every 10-15 s (537-538).
- Sizes: tuning Linux CFS min_granularity, range 0.05 ms to 50 ms, default 3 ms (513, 1000-1006); sysbench cpu, 16
  threads on two cores, 2 x Xeon Silver 4114, 192 GB, Linux 5.15 (988-993). p95 latency over a 20-second recovery:
  untuned 102.97 ms, Actor-only 54.00 ms, Actor + Speculator 37.93 ms (519-532, 548-552). Convergence to the optimum
  (0.2 ms) in "10-15 s" joint versus "200 s" Actor-only (554-557); 13 s joint, 20 s Speculator-only, 200 s Actor-only
  (1248-1250). Speculator-only ends worse: 0.55 ms, 36.24 ms latency, versus 0.2 ms, 30.26 ms joint (559-561). Cost:
  Actor-only 2.18 cents at 200 s; joint 0.17 cents at 13 s (563-565). Perturbation to 10 ms: joint corrects "within a
  second", Actor-only waits "over 10 seconds" (1090-1117).
- Conditions: needs a setting where losslessness is not required and the last action can overwrite (502-508); "cost and
  latency can actually both decrease" there (135-136).
- Cannot do: "Without the Actor's deeper reasoning, it [Speculator-only] cannot escape local minima" (561).
- Depends on: P46-26.
- Place: s.4 (500-568); appendix B.3 (984-1117).

## P46-26. Two contexts: the slow Actor reads a compressed log of the fast agent's steps, the fast agent reads that plus its own recent raw replies (X-308, B18)
- What it is: in the joint system the Actor's prompt holds "a fully compressed summary of all actions taken during its
  deliberation window", each Speculator action "a concise (parameter, result) pair"; the Speculator sees "the same
  compressed history from the last Actor cycle, supplemented by the full, verbose replies from its own most recent
  actions" (1014-1021). Baselines get full uncompressed history (1010-1013). Effect: Actor prompt size stays "relatively
  stable compared to a linear growth of uncompressed history"; the cost difference is "driven primarily by the number of
  Speculator calls, rather than an explosion in context size per call" (1237-1243).
- Law: none stated.
- Sizes: table of cumulative tokens / cents (1213-1233), Actor-only, Speculator-only, joint total: base prompt 744/0.02,
  690/0.01, 1,434/0.03; 13 s 1,216/0.05, 14,973/0.18, 12,135/0.17; 20 s 2,211/0.09, 27,654/0.34, 20,504/0.31; 30 s
  3,631/0.15, 45,768/0.57, 32,459/0.48; 60 s 8,581/0.35, 205,794/2.24, 84,568/1.18; 120 s 26,398/0.96, 778,253/8.12,
  261,855/3.53; 200 s 63,376/2.18, 2,099,894/21.5, 607,877/7.83 (row-to-time pairing read from the flattened table).
  Prompt templates: Speculator context "compressed history for calls 1-10 and the raw Speculator responses for
  iterations 11-18"; Actor context "compressed history for calls 1-10" plus results of calls 11-19 (1056-1079).
- Conditions: growth is bounded here because tuning stops at convergence (1246-1251).
- Cannot do: "truncating the context to a fixed window or disabling exploration after convergence ... are left for
  future work" (1251-1253).
- Depends on: P46-25.
- Place: appendix B.3.1 (1008-1021); B.3.2 (1023-1085); C.2.2 (1195-1253).

Also in X-308, not a mechanism: related work on speculative decoding, speculative planning (Hua et al. 2024 depth along
one branch; Guan et al. 2025 online RL choosing speculation depth), and speculation in systems (Tomasulo; thread-level
speculation; out-of-order shell scripts) (139-179); references (708-829).

# X-309. PASTE: Parallelizing Tool Execution and LLM Generation for Low-Latency Agent Serving (Sui et al., arXiv 2603.18897v3, 16 Jun 2026)

Read whole: `text.txt` lines 1-1084 (body 1-959, references 961-1084). The plain copy is a two-column layout whose
columns are interleaved line by line; places below are the lines where the quoted words stand. Two formulas lost their
symbols there and were checked in `kit-final\accounts\plain\X-309-paste-utf8.txt` (made with `pdftotext -enc UTF-8`,
1183 lines; "u" plus line). The fetched row notes that the title differs between versions of the manifest; the text's
own title is the one above (1-2).

## P46-27. The serialized LLM-tool loop puts tool time on the task's critical path (X-309, B18 PASTE)
- What it is: an agent's steps are semantically sequential, and serving systems realise this as a physically serialized
  path: "the LLM generates, emits a tool call, waits for the tool result, and then resumes generation", so generation
  and tool execution "form a single critical path" and the serving objective becomes task-level end-to-end latency,
  not token latency (41-61, 193-205). Existing LLM and agent serving systems "treat a tool call as an external waiting
  interval between two LLM requests" and cannot pace sessions before they re-enter the engine (132-150, 316-330).
- Law: none stated.
- Sizes: one request at a time, no queueing, Qwen-DeepResearch-30B on 8 x A100-80G: "tool execution accounts for
  45%-57% of agent E2E latency" across deep research, coding and AI-for-science agents (207-220; fig. 3, 177-191).
- Conditions: measured "under the most favorable serving condition" (209-211).
- Cannot do: none stated.
- Depends on: none.
- Place: s.1 (27-143); s.2.1-2.2 (151-227); s.2.5 (316-346).

## P46-28. Shortening tool waits alone shifts the bottleneck to the load-sensitive LLM engine (phase imbalance) (X-309, B18 PASTE)
- What it is: sessions alternate tool and LLM phases out of step with each other, so decode batch size and GPU load
  swing between under-use and overload (291-298; fig. 6). Faster tools make "many sessions become ready for LLM
  generation earlier and closer together, increasing active batch size", and the saved tool time "can reappear as bursty
  LLM arrivals" (145-150, 300-314, 326-331).
- Law: none stated.
- Sizes: from 1 to 192 concurrent sessions "LLM generation time grows by more than 17x, while tool execution time
  changes only modestly" (323-326; fig. 5 shows Tasks = 1, 32, 64, 196, 261-289). Controlled test: tools made 2x faster
  with the LLM scheduler unchanged; "under high load, the extra returning workload slows LLM generation enough to absorb
  the tool-side gain, and in the worst case makes end-to-end latency worse than the baseline" (305-311). GPU load bands
  in fig. 6: < 40 %, 40-70 %, > 70 % overload (268-270). KV-cache management does not help in the regime where "SM
  utilization and compute pressure are high, while GPU memory utilization is not full" (336-346).
- Conditions: high concurrency (309, 853-857).
- Cannot do: none stated.
- Depends on: P46-27.
- Place: s.2.4 (214-314); s.2.5 (316-346).

## P46-29. Pattern Analyzer: mined control-flow patterns plus argument mappers, bound late to the live session's values (X-309, B18 PASTE)
- What it is: from prior traces PASTE mines recurring short sub-workflows (search then visit, edit then run test, grep
  then file_editor) and the implicit data flow by which a later call's arguments are found in an earlier output (47-61,
  244-252). Each event is split into a signature (stable control-flow facts, tool type, success or failure, "excluding
  volatile natural-language content") and a payload (values that may flow into arguments) (415-423). A prediction record
  holds "a recent event context, a future tool target, an argument mapper, and an empirical confidence" (424-430). Online,
  the suffix of a session's signature stream is matched against the pool and the mapper is applied to current payloads:
  "This is late binding: the pattern decides what is likely to happen next, while the current session supplies the
  concrete values" (454-461). "a search-visit pattern predicts that a web-fetch call is likely, but the concrete URL is
  copied from the current search output rather than guessed" (415-417).
- Law: pool built in two passes: mine recurring contexts over signatures; infer "simple argument mappers, such as field
  lookup in structured tool output, choosing an indexed result with fallback, or lightweight string normalization"
  (439-446). Each candidate pattern is validated against historical traces and kept only if "empirical probability is
  high enough for speculation"; operator-supplied or offline patterns pass the same validation (448-453). Only fully
  instantiated predictions are forwarded; if only the tool or coarse parameters are known, "at most a preparation hint"
  (476-479, 641-643). Several matching patterns are all emitted; arbitration is left to the scheduler (479-483). The
  analyzer never writes to authoritative session state (483-486).
- Sizes: "55% of successful file_editor calls are followed by terminal execution, and in 95% of web visits the URL is a
  strict substring of the preceding search output" (57-61, 254-256). Fig. 4: tool calls with arguments derived from prior
  outputs dominate and are latency-heavy (196-212). Prediction quality (fig. 18): "up to 27.8% Top-1 accuracy, 43.9%
  Top-3 recall, and 93.8% overall hit rate"; overall hit rate is "the probability that any speculatively executed
  prediction matches the next tool actually invoked" (868-892). Patterns mined from historical tasks, evaluated on "a
  disjoint set of new tasks (no train/test overlap)" (681-684).
- Conditions: "Accuracy is higher for structured tool sequences (e.g., compilation/test loops) and lower for open-ended
  exploration patterns typical of broad research tasks" (892-896). Overall hit rate is high even with low Top-1 because
  several candidates run, more when the system is lightly loaded (885-888).
- Cannot do: the same pattern "can imply different arguments in different sessions, and wrong arguments waste
  speculative work" (96-104, 297-305).
- Depends on: P46-30 (it forwards to it).
- Place: s.3.3.1 (407-417); s.4.1 (407-486, right column); s.5 (636-643); s.6.7 (868-903).

## P46-30. Speculation lifecycle: isolated until an authoritative call matches; reuse, promotion, discard, preemption (X-309, B18 PASTE)
- What it is: agent-issued calls go on the authoritative path as before; predicted calls go on a speculative path
  through the same executor interface; their results stay outside session state "until the LLM confirms the invocation"
  (491-507). On the LLM's call PASTE compares canonicalized tool name and arguments: a completed match is reused, an
  in-flight match is "promoted to authoritative execution and becomes non-preemptible", otherwise the call runs normally
  (503-515). "The commit boundary in the figure is crossed only by an authoritative invocation ... a wrong prediction can
  waste bounded work, but it cannot expose an unconfirmed result to the agent, change the session history, or change the
  final state" (525-535; fig. 8).
- Law: four outcomes per speculative job: "reused if it has completed and later matches ..., promoted if it is still
  running when the match arrives, discarded if no match arrives before expiry, or preempted if authoritative work needs
  the resources. Only the first two outcomes can commit a result" (517-529). Admission (537-552, 465-471): predictions
  are first deduplicated at invocation level; a candidate is launched only if it passes four checks: executable (name and
  arguments known and canonicalizable), policy-safe (side-effect-free or a safe speculative variant exists), enough
  confidence and expected exposed-tool-time benefit, and room in the speculative budget. Levels (472-479): "Fully
  parameterized, side-effect-free tools may run end to end. Partial predictions are limited to preparation work such as
  warm-up or dependency loading. Tools with side effects require an explicit safe-speculation policy or a non-mutating
  transformed execution, such as dry-run execution or execution against staging resources; otherwise they are not
  speculated." Order: "greedily favors higher expected utility per unit resource, combining prediction confidence, tool
  time likely to be hidden, resource demand, and expected duration" (479-483). Non-interference: authoritative calls keep
  normal priority; speculative jobs use "bounded or opportunistic capacity", lower priority, preempted first and
  lowest-utility first (484-501). The scheduler reports completions, reuses, promotions, discards, preemptions and tool
  time saved to the co-scheduler (531-537).
- Sizes: none stated for the lifecycle itself; see P46-33 for overhead and audit figures.
- Conditions: same tool interface for both paths, "existing tools require no API changes" (644-652).
- Cannot do: none stated.
- Depends on: P46-29.
- Place: s.3.3.2 (419-437); s.4.2 (488-537); fig. 8 (465-474); s.5 (644-652).

## P46-31. LLM-Tool Co-Scheduler: release returning sessions by preserved gain per unit of LLM pressure, inside a pressure band (X-309, B18 PASTE)
- What it is: a separate scheduler on the LLM side that decides which ready LLM turns enter the serving engine, using
  tool-side signals. Sessions are "not released merely because their tools finished; they are released when doing so
  preserves expected exposed-tool-time gain at acceptable LLM pressure" (580-585). It tracks each session's place in the
  chain (cold, active foreground, returning from a tool, likely to expose another tool wait) (611-616). Fig. 9 shows the
  effect: native schedules overshoot and undershoot the optimal GPU load; co-scheduled timelines hide tool waits behind
  other sessions' LLM work (557-605).
- Law: pre-engine admission releases ready work when concurrency is low and "softly gates new cold sessions once the
  engine has enough running work" (625-630, 557-560); ranking "priority(i) = (ExposedToolGain(i) + Aging(i)) /
  LLMPressure(i, load)" (563-564; u651). ExposedToolGain = realized gain (a completed or promoted result ready now) plus
  future gain (reaching the next predictable tool wait early enough to hide it); LLMPressure includes "predicted LLM
  service time, current queue and batch pressure, context length, and KV/cache pressure"; Aging is "a small fairness
  term" (567-580). In-engine load shaping: "EnginePressure(B) = DecodeLoad(B) + gamma · KVLoad(B)" kept within "P_low <=
  EnginePressure(B) <= P_high" (586-605; u682, u687).
- Sizes: none stated for gamma, P_low, P_high.
- Conditions: implemented as a Python start-up hook in an unmodified vLLM server; task context rides on request metadata
  (session progress, tool-wait information, token estimates); it changes only "which ready turns enter the engine"
  (653-661). Whole prototype: "5k lines of TypeScript for agent-side integration and 2k lines of Python for vLLM-side
  integration" (621-623).
- Cannot do: none stated.
- Depends on: P46-28, P46-30.
- Place: s.3.3.3 (439-450); s.4.3 (539-612); s.5 (653-661).

## P46-32. Measured effect: both halves are needed; tool speculation alone is worst (X-309, B18 PASTE)
- What it is: evaluation against LLM-side baselines (vLLM, Agentix) and tool-side baselines (ORION, SpecFaaS), and two
  ablations (663-675, 839-865).
- Law: none stated.
- Sizes: set-up: 4 nodes, 96 vCPUs (AMD EPYC 7V13), 512 GB and 8 A100-80GB each, 32 GPUs, vLLM, Qwen-DeepResearch-30B
  (deep research) and Qwen3-30B-A3B (coding and science) (634-646, 678-681); agents VirtualLab, Qwen Deep Research,
  gemini-cli (686-694, 648-650); benchmarks DeepResearchBench, SWE-bench, ScholarQA (650-654); arrivals replay a production Azure Functions
  trace (671-675). End to end: average latency down "by up to 43.5%", p99 "by up to 55.4%" (730-735). Tool side: average
  tool latency down "by up to 55.2%", p99 "by up to 60.6%"; average tool speedup "1.71x over ORION and 1.83x over SpecFaaS";
  "97% above 1x" per request, worst cases "close to parity" (766-780). Time breakdown: exposed tool time 34 s against 84-89
  s; LLM-side time 186 s against 226-249 s; "roughly 60% less exposed tool time and 18%-25% less LLM-side time" (830-836).
  Scalability: at each concurrency at least 1.27x over vLLM and 1.24x over Agentix; pooled 1.50x and 1.30x (859-863).
  Ablation: Tool-Only E2E 419 s with LLM queueing 65 s ("worst"); LLM-Only (first-come-first-served admission, no
  speculation) 342 s; full PASTE 270 s, queueing 45 s; "cutting E2E latency by 21.1%-35.6% and queueing time by
  13.5%-30.8%" (852-865).
- Conditions: same hardware, timeouts, retry policy and resource budgets for all systems (672-680). "Improvements are
  largest for tool-heavy tasks ... but remain non-negative for more LLM-dominated tasks" (784-792). Under rising
  concurrency "tool-side acceleration has limited impact ... while LLM queueing dominates" (853-857).
- Cannot do: none stated.
- Depends on: P46-29, P46-30, P46-31.
- Place: s.6.1-6.6 (663-865).

## P46-33. Side-effect containment and the cost of speculation (X-309, B18 PASTE)
- What it is: an audit of speculative executions for (i) actions that would have had external side effects, (ii)
  whether they were stopped from committing, (iii) any divergence of final outputs from authoritative-only runs
  (907-920); and the extra resources speculation uses (923-941).
- Law: none stated.
- Sizes: "PASTE detects 602 potentially side-effecting speculative actions among over 20,000 speculative actions and
  prevents them from committing. No task produces a different final result" (913-917). "At a moderate speculation budget,
  PASTE reduces tool execution latency by 48% using 1-3 otherwise idle CPU cores and 250 MB of additional memory"; per
  second of latency saved "0.02 core-seconds of CPU, 2.6 MB of memory, and 0.9 MB of network bandwidth" (926-936). "The
  pattern predictor and scheduling policy add less than 100 ms of latency overhead" (890-891).
- Conditions: containment is "by policy and sandboxing" (918-920); waste "bounded by explicit budgets" (885-887,
  901-903).
- Cannot do: none stated.
- Depends on: P46-30.
- Place: s.6.8 (905-920); s.6.9 (923-941, 885-891).

Also in X-309, not a mechanism: related work on LLM and agentic serving, tool and runtime acceleration (serverless cold
starts, caching, data passing), and earlier speculation (SpecFaaS; speculative actions, X-308, cited as [52]; speculative
tool calls [33]; search-agent speculation [16]), which "struggle to (i) infer the concrete, context-dependent arguments
... and (ii) manage the correctness and side-effect risks" (897-946); references (961-1084).
