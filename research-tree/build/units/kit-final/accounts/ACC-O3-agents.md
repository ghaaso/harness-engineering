# Account O3: AI agent systems as built, the unread parts of five texts (step 2, 10 December 2026)

Reader O3 (Opus). Field: AI agent systems as built; existing account `kit-redo/FIELD-KIT-agents.md` (B1 STORM, B2
CAID, B5 ParallACT have entries there; B7 LLMCompiler and B11 AFlow have none). Only the parts named unread in
`STEP2-PARTLY-READ.jsonl` were read here. In the field's own terms; nothing is judged or carried over. Texts under
`C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\B\`; places are line ranges of the plain copy
named in each section.

| id | key | plain copy | lines in copy | lines read here | entries |
|---|---|---|---|---|---|
| X-279 | B11 AFlow | `aflow\2410.10762.txt` | 1,327 | 310-1327 (518-604 references: checked to be references only) | 16 |
| X-275 | B7 LLMCompiler | `llmcompiler\2312.04511.txt` | 1,102 | 84-87, 94-95, 165-539, 633-1102 (540-632 references: head checked) | 10 |
| X-269 | B1 STORM | `storm\2605.20563.txt` | 975 | 640-975 (649-689 references) | 8 |
| X-270 | B2 CAID | `caid\2603.21489.txt` | 1,075 | 540-716 (470-539 references not read) | 4 |
| X-273 | B5 ParallACT | `parallact\2611.00314.txt` | 2,913 | 380-1894 (354-379 references not read); 1895-2913 NOT read (window line) | 6 |

Entries O3-1 to O3-44; 44 in all.

---

# X-279 (B11): AFlow, "Automating Agentic Workflow Generation", ICLR 2025, arXiv 2410.10762

Plain copy `aflow\2410.10762.txt`. Read here: s.5 (experiments), s.6, appendices A to G, lines 310-1327. Lines 518-604
are acknowledgements and references (checked to be so; no mechanism). The method (s.1 to 4, lines 1-309) was read
before and is not repeated, except where the appendix restates it with figures.

## O3-1. Evaluation protocol of the workflow search: split, repeats, executor and optimizer (X-279 B11)
- What it is: the search scores each candidate workflow by running it on a held-out validation part of the benchmark
  with a cheap executor model while a stronger model writes the modifications; the final workflow is scored on the
  separate test part. Repeating each validation run gives a mean and spread that the optimizer sees.
- Law: data split "validation and test sets using a 1:4 ratio" (l.312); Algorithm 1 line 2 "DV, DT ← RandomSplit(D,
  0.2, 0.8)" (l.689; the comment there reads "20% for validation, 80% for training"). Each generated workflow tested
  "5 times on the validation set, computing mean and standard deviation" (l.306, in the method; Algorithm 1 lines
  13-16, l.717-727). Algorithm 1 line 4: "DV ← SelectHighVarianceInstances(DV, scores, threshold)" after running the
  initial workflow W0 (l.691-695): validation is narrowed to instances whose scores vary.
- Sizes: six benchmarks: GSM8K, HumanEval, MBPP full; HotpotQA and DROP 1,000 random samples each; MATH 617 problems of
  level 5 from four types (Combinatorics & Probability, Number Theory, Pre-algebra, Pre-calculus) (l.312-318). Optimizer
  Claude-3.5-sonnet; executors DeepSeek-V2.5 (temperature 1), GPT-4o-mini-0718, Claude-3.5-sonnet-0620, GPT-4o-0513
  (temperature 0) (l.320). AFlow 20 rounds; ADAS 30 rounds with Claude-3.5-sonnet optimizer, GPT-4o-mini executor
  (l.320). Algorithm 1 defaults "N ← 20, k ← 3, n ← 5" (l.687). Test results "tested it three times and reported it
  on the average" (Table 1 caption, l.327). Metrics: solve rate (GSM8K, MATH), pass@1 (HumanEval, MBPP), F1 (HotpotQA,
  DROP); cost from token usage (l.321). The high-variance threshold is not given.
- Conditions: needs "explicit evaluation functions in reasoning tasks" (l.306); for tasks without numerical feedback
  see O3-15. Repeats "increase per-iteration cost" but give "more accurate feedback for the optimizer" (l.306).
- Cannot do: none stated in this part.
- Depends on: O3-2, O3-3.
- Place: s.5.1 l.310-321; Algorithm 1 l.679-727.

## O3-2. Parent selection by mixed soft-max and uniform probability over the top k (X-279 B11)
- What it is: each round picks one already-evaluated workflow to modify; the pick favours high scorers but keeps a
  uniform share so lower ones of the top k still get chosen.
- Law: Algorithm 1 procedures SELECTPARENT and CALCULATEMIXEDPROBABILITIES (l.759-785): sort results by score, take the
  top k; "wi ← exp(α·(si − smax))", "Pscore ← wi / Σj=1..n wj", "Puniform ← 1/n", "Pmixed ← λ·Puniform + (1 − λ)·Pscore";
  sample from the categorical. (Greek letters are lost in the plain copy and read here from l.304: "α (0.4) controls
  score influence, and λ (0.2) balances exploration and exploitation".)
- Sizes: α = 0.4, λ = 0.2 (l.775), k = 3 (l.687). Round 1 always takes the blank initial workflow W0 as parent (l.699-703).
- Conditions: none stated beyond the defaults.
- Cannot do: none stated.
- Depends on: O3-1 (scores).
- Place: Appendix A.6, Algorithm 1 l.679-785; s.4 l.300-304 (restated).

## O3-3. The search loop: one modification per round, experience back to the parent, early stop (X-279 B11)
- What it is: a Monte Carlo tree search over workflows written as code. Each round: select a parent (O3-2), load its
  context (the parent and the stored experiences), ask the optimizer for a new workflow and a description of the
  modification, execute it 5 times, average, record an experience (parent, modification, average score), keep the best;
  stop early when the top k stop changing.
- Law: Algorithm 1 lines 5-27 (l.697-757): "context ← LoadContext(parent, experiences)"; "Wround, modification ←
  Optimizer(context, O)"; "experience ← CreateExperience(parent, modification, avgScore)"; "if The Top k Workflows remains
  unchanged in n rounds then ... return W*". The optimizer prompt asks for a "single modification in XML tags" (l.608).
  The case study: "In each iteration, AFLOW employs a single-step modification, meaning it either adds one operator
  (rounds 2, 3) or makes a targeted modification to a prompt (rounds 8, 10)" (l.429).
- Sizes: N = 20 rounds, k = 3, n = 5 (l.687). GSM8K tree (Figure 6, l.459-507): root score 0.8591; "Add a ScEnsemble
  operator" 0.8872; "Add a review step using the Programmer operator" 0.9160; "Modify the custom prompt for formatting
  the final answer" 0.9333; "Modify the custom prompt for reasoning and checking step by step" 0.9352 (the order along the
  best path is not recoverable from the plain copy). Failed rounds named: round 5 (a custom review node that "directly
  modified answers ... without additional reasoning", accuracy fell) and round 14 (rephrasing "overly focused on
  'discount' information") (l.429).
- Conditions: the test and validation curves of GSM8K are drawn over rounds 1 to 20 (Figure 5A, l.436-459); GSM8K is
  chosen for the curves because "the same percentage improvement represents a greater increase in correctly solved
  samples, avoiding fluctuations in improvement due to small data size" (l.459).
- Cannot do: none stated.
- Depends on: O3-1, O3-2, O3-13 (experience), O3-14 (execution logs).
- Place: s.5.2 case study l.429, l.509; Figures 5 and 6 l.434-507; Algorithm 1 l.679-757.

## O3-4. What the searched workflows reach on the six benchmarks, and under what conditions (X-279 B11)
- What it is: the workflow found by the search, run with GPT-4o-mini on the test part, against hand-designed
  inference methods and against the workflow found by ADAS.
- Law: none stated (a measurement).
- Sizes (Table 1, l.327-393; columns HotpotQA, DROP, HumanEval, MBPP, GSM8K, MATH, average; GPT-4o-mini; mean of three
  test runs): IO 68.1, 68.3, 87.0, 71.8, 92.7, 48.6, 72.8; CoT 67.9, 78.5, 88.6, 71.8, 92.4, 48.8, 74.7; CoT SC (5) 68.9,
  78.8, 91.6, 73.6, 92.7, 50.4, 76.0; MedPrompt 68.3, 78.0, 91.6, 73.6, 90.0, 50.0, 75.3; MultiPersona 69.2, 74.4, 89.3,
  73.6, 92.8, 50.8, 75.1; Self Refine 60.8, 70.2, 87.8, 69.8, 89.6, 46.1, 70.7; ADAS 64.5, 76.6, 82.4, 53.4, 90.8, 35.4,
  67.2; AFlow 73.5, 80.6, 94.7, 83.4, 93.5, 56.2, 80.3. Stated summary: "outperform all manually designed methods by an
  average of 5.7% and surpass contemporary automatic workflow optimization work by 19.5%"; over ADAS "on MATHlv5 and MBPP
  tasks by 57%" (l.325). Baseline settings: Self Consistency 5 answers; Self-Refine at most 3 rounds; MedPrompt 3 answers
  and 5 votes (l.319).
- Conditions: one executor (GPT-4o-mini) for the table; ADAS ran 30 rounds against AFlow's 20 (l.320); the relative
  figures are as printed, their basis (relative or points) not stated.
- Cannot do: none stated in this part.
- Depends on: O3-1 to O3-3, O3-7.
- Place: s.5.2 l.323-393.

## O3-5. A workflow searched with one executor model, run on others (X-279 B11)
- What it is: the workflow is searched with one executor's feedback and then run on other models; the text reads the
  result as transfer, and as evidence that "different language models require different workflows to achieve their
  optimal performance" (l.395).
- Law: none stated.
- Sizes (Table 2, l.403-419; HumanEval test set, three runs averaged; columns IO, CoT, CoT SC, MedPrompt, MultiPersona
  Debate, Self Refine, workflow searched with GPT-4o-mini, workflow searched with DeepSeek-V2.5): GPT-4o-mini 87.0, 88.6,
  91.6, 91.6, 89.3, 87.8, 94.7, 90.8; DeepSeek-V2.5 88.6, 89.3, 88.6, 88.6, 89.3, 90.0, 93.9, 94.7; GPT-4o 93.9, 93.1,
  94.7, 93.9, 94.7, 91.6, 96.2, 95.4; Claude-3.5-sonnet 90.8, 92.4, 93.9, 91.6, 90.8, 89.3, 95.4, 94.7.
- Conditions: the DeepSeek-searched workflow "performs notably weaker on GPT-4o-mini compared to the workflow found
  using GPT-4o-mini itself" (90.8 against 94.7) (l.395). One benchmark (HumanEval) only.
- Cannot do: none stated.
- Depends on: O3-1.
- Place: s.5.2 l.395, Table 2 l.403-419.

## O3-6. Cost against score: a cheap executor running a searched workflow (X-279 B11)
- What it is: total cost of running the divided HumanEval test set, per method and executor model, plotted as a Pareto
  front; the searched workflow on a cheap model is set against plain calls to a dear model.
- Law: none stated.
- Sizes (Appendix D, l.967-979; score as fraction, cost in dollars; order IO, CoT, CoT SC, MedPrompt, LLM Debate, Self
  Refine, AFlow(gpt-4o-mini), AFlow(deepseek)): gpt-4o-mini scores 0.8702, 0.8860, 0.9160, 0.9160, 0.8930, 0.8780,
  0.9470, 0.9084, costs 0.0223, 0.0277, 0.1794, 0.2200, 0.2278, 0.1232, 0.0513, 0.0669; deepseek 0.8860, 0.8930, 0.8860,
  0.8860, 0.8930, 0.9000, 0.9390, 0.9466, costs 0.0127, 0.0180, 0.1168, 0.1433, 0.1484, 0.0802, 0.0291, 0.0377; gpt-4o
  0.9389, 0.9310, 0.9470, 0.9390, 0.9470, 0.9160, 0.9620, 0.9542, costs 0.6371, 0.7772, 5.0345, 6.1756, 6.3952, 3.4589,
  1.0111, 1.6600; claude-3.5-sonnet 0.9084, 0.9240, 0.9390, 0.9160, 0.9080, 0.8930, 0.9540, 0.9466, costs 0.6987,
  0.6412, 4.1534, 5.0949, 5.2761, 2.8536, 1.1612, 1.3252. Stated: "AFLOW (GPT-4o-mini) with deepseek achieves parity
  with GPT-4o IO at 4.55% of the cost"; AFlow(deepseek) on deepseek and AFlow(GPT-4o-mini) on GPT-4o-mini "outperform
  GPT-4o IO at 5.92% and 8.05% of the cost" (l.969).
- Conditions: cost is of executing the test set only; the search's own cost is not in these figures (l.426, l.969).
- Cannot do: none stated.
- Depends on: O3-5.
- Place: s.5.2 Figure 4 l.421-427; Appendix D l.967-979.

## O3-7. Operators: predefined node combinations that raise the chance of an improving step (X-279 B11)
- What it is: six hand-written operator structures given to the optimizer: Generate (Contextual, Code), Format, Review
  and Revise, Ensemble, Test, Programmer (l.663). Their stated effect: "Operators increase the probability of generating
  improvements in each iteration by providing predefined node combinations that encode successful patterns" (l.1325).
  Without them the search still builds an ensemble-like structure by itself (l.428, l.860-893).
- Law: none stated. Operator rules in code: Ensemble labels solutions A, B, C ... and asks the model for one letter
  (l.627-637); Test runs the solution on public tests up to `test_loop: int = 3` times, reflecting and rewriting after
  each failure (l.639-643); Programmer generates code up to 3 times and runs it in a thread with `timeout=180`
  ("Exceed time limit") (l.645-662).
- Sizes: ablation on GSM8K: without operators "AFLOW maintains strong performance (93.1%)" (l.428). Test data: the
  dataset's public tests; for MBPP, which has none, "the first test case of each problem as public test data" (l.663).
- Conditions: the ablation was run on GSM8K only (Figure 5A, l.459).
- Cannot do: none stated.
- Depends on: O3-9 (nodes), O3-10 (edges as code).
- Place: s.5.2 ablation l.428; Appendix A.4 l.620-663; Appendix B.1 l.860-893; Appendix G.3 l.1325.

## O3-8. The optimizer's instructions as a bound on each step (X-279 B11)
- What it is: the prompt that asks the optimizer model for the next workflow; it fixes what one step may change.
- Law (A.1, l.608, quoted): "You can add, modify, or delete nodes, parameters, or prompts. Include your single
  modification in XML tags"; "The graph complexity should not exceed 10"; only prompts used in `prompt_custom` may be
  generated, "the generated prompt must not contain any placeholders"; "Considering information loss, complex graphs may
  yield better results, but insufficient information transmission can omit the solution. It's crucial to include
  necessary context during the process."
- Sizes: graph complexity at most 10 (unit not defined) (l.608).
- Conditions: the open-ended variant (l.991) drops the reasoning-specific suggestions (review, revise, ensemble,
  loops, machine-learning techniques) and the complexity bound of 10.
- Cannot do: none stated.
- Depends on: O3-3.
- Place: Appendix A.1 l.605-608; Appendix F.1 l.989-991.

## O3-9. Node: one model call filled into a declared output format (X-279 B11)
- What it is: the unit a workflow is built of; `ActionNode.fill(context, llm, schema)`, the schema one of raw, json,
  markdown, xml: "json: it's easy to open source LLM with json format"; "markdown: when generating code, markdown is
  always better"; "xml: its structured format is advantageous for constraining LLM outputs" (l.611). A workflow class
  carries a cost manager that returns total cost with every answer (l.615, l.669).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: Appendix A.2, A.3 l.609-619.

## O3-10. Edges written as code (X-279 B11)
- What it is: the flow between nodes and operators is ordinary program code (loops, conditions) inside `__call__`, so
  "the traditional concept of a 'node having two outgoing edges' does not apply to this formulation" (l.674); the
  optimizer creates and changes nodes through `self.custom`, and calls operators through their interfaces (l.672-673).
- Law: none stated. Stated property (G.1, l.1317-1318): completeness rests on "Code-represented edge structure can
  express all valid node relationships" and "LLM expansion generates valid workflow modifications with non-zero
  probability".
- Sizes: example MBPP workflow: 3 generated solutions, ensemble, test, one fix call on failure (l.666-670).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O3-9.
- Place: Appendix A.5 l.664-674; G.1 l.1317-1318.

## O3-11. The workflows the search ended with (X-279 B11)
- What it is: the final structures, as code, per benchmark.
- Law: none stated.
- Sizes and structures: GSM8K: 5 generated solutions, self-consistency ensemble, then Programmer verification, its
  output returned if present (Figure 5B, l.440-456). MBPP: 3 solutions, ensemble, test, fix prompt on failure, reached
  "at the fourteenth round" (l.840-845); an earlier MBPP variant adds 3 to 5 generated tests to the problem before
  testing, "highly similar to manually designed workflows like Ridnik et al. (2024)" (l.816-820). MATH: Programmer,
  refine with code output, a detailed solution, 2 more solutions, ensemble over 4 (l.825-828). HotpotQA: 3 answers,
  ensemble, a format call (l.854-859), read as "the effectiveness of execution feedback" on formatting (l.859).
  No-operator GSM8K ablation: three differently-instructed solvers (algebraic, visual, estimation) and one
  compare-and-select call (l.861-893).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O3-3, O3-7.
- Place: Figure 5B l.440-461; Appendix B.1 l.806-893.

## O3-12. ADAS's way of keeping search history, as this text describes it (X-279 B11)
- What it is: in ADAS "all workflows from the search history" go into the designing prompt, "distinguishing them only
  by their generation order and scores"; experience is stored "at the coarsest granularity--directly storing all
  complete workflows"; with accumulating iterations "the vast amount of information, and the continuously accumulating
  irrelevant information, poses significant challenges for LLM reasoning", so the designer behaves "more like an
  explorer of infinite possibilities ... rather than a designer seeking the optimal workflow" (l.925). Its HotpotQA
  workflow (3 expert roles, 2 refinement iterations with retrieval and verification, a final synthesis) "increases the
  problem scale" where multi-hop reasoning needs it reduced "to single-hop reasoning" (l.896-926).
- Law: none stated.
- Sizes: 3 expert agents at temperature 0.7, max_iterations = 2, refinement temperature 0.5, final 0.3 (l.897-919).
- Conditions: one case (HotpotQA).
- Cannot do: none stated.
- Depends on: none.
- Place: Appendix B.2 l.894-926.

## O3-13. Tree-structured experience: each modification kept with its score under its parent, split success and failure (X-279 B11)
- What it is: the optimizer is shown, for the selected workflow, a tree in which each node holds its score and two
  child lists, "success" and "failure", each child holding the modification text and the resulting score (l.932-943).
  Stated uses: path discovery, incremental improvement, pattern recognition ("Programmer + Custom + ScEnsemble"), error
  recovery by backtracking "preventing the process from getting stuck in local optima" (l.951-955); "efficient reuse of
  successful modifications while avoiding repeated failures through systematic path tracking" (l.1325).
- Law: none stated. Record kept per round (s.4, l.307): performance, the modification of its parent, success relative to
  the parent.
- Sizes (MATH search, l.934-950): round 1 0.4874; round 2 (add Programmer and Custom) 0.5244; round 3 (add ScEnsemble)
  0.5277; round 5 0.5513 (the best shown); round 8 (removes Programmer) 0.4336. The same modification text "Add a
  ScEnsemble operator to improve the reliability ..." from round 2 gave 0.5277 (round 3, success), 0.4723 (round 6,
  failure) and 0.5244 (round 7, failure). Rounds 4, 12 and 17 scored 0.0. Round 9 to 16 fell from 0.5378 to 0.5210 when
  the review step was dropped (l.946). "More optimization trajectories will be made available in an open-source
  repository upon publication" (l.944).
- Conditions: one search (MATH) shown.
- Cannot do: none stated.
- Depends on: O3-3.
- Place: Appendix C.1 l.927-955; G.3 l.1325.

## O3-14. Execution feedback: logs of wrong outputs put into the optimizer's prompt (X-279 B11)
- What it is: logs of results "that performed well but encountered errors" are given to the optimizer through one fixed
  task-agnostic sentence; from them it changes prompts, mostly answer formats, "without knowing the specific rules of the
  scoring function" (l.959-960). Method statement: the experience includes "precise logs of predictions and expected
  output" (l.305).
- Law (quoted prompt, l.959): "Below are the logs of some results with the aforementioned Graph that performed well but
  encountered errors, which can be used as references for optimization: {log}".
- Sizes: round 1 to 2: "\boxed{}" added; round 1 to 8: conciseness without the LaTeX constraint scores below round 1;
  round 3 to 13: "list all of them separated by commas" leads to 55 comma-separated answers in round 13 against 43
  (round 5) and 42 (round 9), the better rounds (l.960-962).
- Conditions: one search (MATH).
- Cannot do: a general instruction added from feedback "may interfere with the solution process" (l.962).
- Depends on: O3-3, O3-13.
- Place: Appendix C.2 l.959-962.

## O3-15. Search without a numerical scorer: a model as judge (X-279 B11)
- What it is: for open-ended tasks the evaluation function is replaced by a judge prompt; the core search is kept
  (l.989, l.1031).
- Law: judge prompt (l.994-1029): four dimensions, each 1 to 5 (content relevance, content quality, coherence and
  structure, reference comparison), total "sum of the four dimensions, maximum 20 points", returned in `<score>` tags.
- Sizes: judge GPT-4o. Novel case (l.1038-1072): Claude-3.5-sonnet executor and optimizer, one question asking for
  exactly 20,000 words; 8 iterations; the workflow writes an outline, profiles and 10 chapters of "approximately 10,000
  words per chapter"; output 27,000 words; the plain model declined the task (l.1058). Table A1 (l.1074-1172; cells
  flattened in the plain copy, read by order, rounds 1 to 8): average judge score 12, 16, 18, 17, 16, 17, 17, 20; average
  human score 2, 10.3, 15, 13, 12.3, 12.3, 15, 19.3; cost per iteration $0.005, 0.291, 0.323, 0.360, 0.370, 0.365, 0.336,
  0.863. Idea case (l.1175-1314): GPT-4o-mini executor, Claude-3.5-sonnet optimizer, 10 questions, one shown, 6
  iterations to the final workflow (3 ideas, ensemble, prioritise, elaborate, evaluate, refine); Table A2 rounds 1 to 8:
  judge 18.4, 18.1, 19.2, 17.6, 19.2, 19.7, 19.0, 18.8; human 15.6, 15.7, 17.3, 9.7, 17.7, 19.1, 17.6, 16.5; cost $0.004,
  0.220, 0.234, 0.223, 0.234, 0.235, 0.248, 0.253. Three human annotators at $10/hour scored and ranked (l.1033).
- Conditions: "can be addressed to some extent" (l.989); full outputs only in supplementary material (l.1033, l.1214).
  In Table A2 round 4 the judge gives 17.6 while humans give 9.7 (read by order).
- Cannot do: open-ended tasks "lack numerical feedback ... making it difficult to evaluate using fixed and quantitative
  criteria" (l.989).
- Depends on: O3-3.
- Place: Appendix F l.987-1314.

## O3-16. Stated conditions for completeness and convergence (X-279 B11)
- What it is: the text's own argument for why the search can reach good workflows.
- Law (G.2, l.1319-1325): "AFLOW achieves optimal performance within finite iterations under three conditions: Bounded
  evaluation function G(W, T); Valid workflows maintained by code-represented edge structure; Non-zero probability of LLM
  generating improvements"; "the convergence sequence may not be strictly monotonic"; MCTS and "soft mixed probability
  selection balance exploration and exploitation to achieve convergence".
- Sizes: none stated.
- Conditions: as quoted; no proof is given in the text.
- Cannot do: none stated.
- Depends on: O3-2, O3-10.
- Place: Appendix G l.1316-1325.

Also in this part, not a mechanism: Appendix E (l.981-986) states that the multi-agent systems of Zhang et al. and
Zhuge et al. are "functionally equivalent to agentic workflows", "a series of LLM-invoking nodes that lack autonomous
capability and execute in a predetermined logical sequence". Section 6 (l.511-512) restates the results.

---
# X-275 (B7 / llmcompiler): Kim et al., "An LLM Compiler for Parallel Function Calling", arXiv 2312.04511

Plain copy `llmcompiler\2312.04511.txt`. Read here: s.2.1 and 2.3 (l.84-87, 94-95), s.5 results with the end of s.4.2
that leads into it (l.165-539), appendices A to K (l.633-1102). Lines 540-632 are acknowledgements and references
(class R; their head checked, not read for mechanisms). No entry exists for this text in `FIELD-KIT-agents.md`; the
method (s.3, 4: Planner, Task Fetching Unit, Executor) was read before by lane C and is not repeated. Greek symbols are
lost in the plain copy; they are named in words below.

## O3-17. Planning the whole graph in one call, running independent calls at once (X-275 B7)
- What it is: for questions whose function calls do not depend on each other, the Planner emits all calls in one plan
  and the Executor runs them in parallel; the sequential agent (ReAct) instead makes one model call per tool use. Fewer
  model invocations give lower latency and fewer tokens (l.173, l.418).
- Law: none stated as a formula here (see O3-23).
- Sizes (Table 1, l.221-327; GPT = gpt-3.5-turbo 1106 for these two benchmarks, l.811; ReAct† = ReAct with added
  prompts against looping and early stopping; latency of plain ReAct not reported):
  HotpotQA comparison dev set, 1.5k questions, 2-way parallel (l.174): accuracy ReAct 61.52, ReAct† 62.47, OpenAI
  parallel function calling 62.05, LLMCompiler 62.00; latency ReAct† 7.12 s, OpenAI 4.42 s (1.61x), LLMCompiler 3.95 s
  (1.80x). LLaMA-2 70B: ReAct 54.74, ReAct† 54.40, LLMCompiler 57.83; 13.44 s against 9.58 s (1.40x).
  Movie Recommendation, 500 examples, 8-way parallel (l.175): GPT accuracy 68.60, 72.47, 77.00, 77.13; latency 20.47 s,
  7.42 s (2.76x), 5.47 s (3.74x). LLaMA-2: 70.00, 70.60, 77.80; 33.37 s against 11.83 s (2.82x).
  Tokens and cost (Table 2, l.329-405; "Cost ($/1k)" as printed): HotpotQA ReAct 2,900 in / 120 out, 5.00; OpenAI 2,500 /
  63, 2.66 (1.87x); LLMCompiler 1,300 / 80, 1.47 (3.37x). Movie ReAct 20,000 / 230, 20.46; OpenAI 5,800 / 160, 6.14
  (3.33x); LLMCompiler 2,800 / 115, 3.04 (6.73x). LLMCompiler "speedup of up to 35% compared to OpenAI parallel function
  calling" (l.417).
- Conditions: same Wikipedia search tool as ReAct, lookup tool dropped; prompts and in-context examples "optimized ...
  to the best of our abilities" for both (l.407). Temperature 0; 3 runs averaged because OpenAI outputs vary even at 0;
  3, 1 and 5 in-context examples for HotpotQA, Movie Recommendation, ParallelQA, the same across methods; LLaMA-2 70B on
  2 A100-80GB GPUs with vLLM (l.811-815). The cost advantage over OpenAI's feature is put down to the Planner's short
  in-context examples, "only include plans, not observations" (l.418). Why OpenAI's feature is slower: "we are unable to
  conclude why", "a consistent trend with multiple runs over several days" (l.421).
- Cannot do: Skeleton-of-Thought, the application-level parallel decoding the text sets beside it, "assumes no
  dependencies between skeleton tasks" (l.86); the parallel speedup is below N for N-way work (O3-23).
- Depends on: O3-23 (latency), O3-25 (planner prompt).
- Place: s.5.1 l.172-418; Tables 1, 2; App. D l.810-815; s.2.1 l.84-87.

## O3-18. Two failure modes of the step-by-step agent loop: early stop and repeated calls (X-275 B7)
- What it is: the sequential agent (ReAct) (i) stops calling tools before it has the information and answers on an
  incomplete basis; (ii) repeats the same call when a search returns too little, "often leading to infinite loops or
  exceeding the context length limit" (l.785). A plan that names all calls up front completes them and makes no repeats.
  Added prompts shift the agent towards more calls but are "an imperfect solution" (l.718).
- Law: none stated. Stated trend: "the earlier it stops, the greater the decline in accuracy" (l.783).
- Sizes: Movie Recommendation, gpt-3.5-turbo: about 85 % of ReAct examples stop before all 8 searches; LLMCompiler
  completes all 8 in 99 %; prompts lift ReAct from 68.60 to 72.47 (l.687, l.718). HotpotQA, LLaMA-2 70B: about 10 % of
  ReAct examples take more than four calls; those reach under 10 % accuracy in ReAct and about 50 % in LLMCompiler; with
  two calls in ReAct accuracy is the same in both (l.755, l.781-786). Three-call cases, where a retry with another
  entity name helps ReAct beat LLMCompiler, are under 3 % (l.786). ParallelQA with LLaMA-2: 20 % of examples had
  repeated calls in ReAct; LLMCompiler about 9 % more accurate (l.425). Bridge set (sequential questions): ReAct 22.7 %,
  7.07 s; ReAct† 23.1 %, 6.42 s; LLMCompiler 26.3 %, 4.70 s; 5 % of ReAct† examples still loop (Table E.2, l.924-946,
  l.1016). TPTU sequential agent with better prompts: 15 % of examples fail by repeated calls (l.1042); Table F.4
  accuracies ReAct 61.52, ReAct† 62.47, TPTU-SA 34.16, TPTU-SA† 44.59, TPTU-OA 57.50, LLMCompiler 62.00, speedups printed
  1x, 1.09x, 1.35x, 1.51x (their assignment to rows is not recoverable from the plain copy) (l.1024-1038). Accuracy gain
  "up to 7 - 8%" from removing these two failures (l.416).
- Conditions: Figures A.2 averaged over 3 runs (l.717); TPTU re-implemented from its paper's prompts, no official code
  (l.1042).
- Cannot do: a fixed plan loses the adaptive retry of the sequential loop in the under-3 % three-call cases (l.786).
- Depends on: O3-17.
- Place: s.5.1 l.410-416; App. A l.633-786; App. E.3 l.1014-1016; App. F.1 l.1041-1042.

## O3-19. Dependent calls: the whole dependency graph in one planning call against one call per parallel layer (X-275 B7)
- What it is: where a second tool's argument depends on the first's output, the Planner writes the full graph with
  $id references once; OpenAI's parallel function calling plans "only immediate parallelizable tasks, not the entire
  dependency graph", so it needs one model call per layer (l.426).
- Law: none stated. Example: Fig. 3(c) takes OpenAI's method "three distinct LLM calls for initial search tasks,
  following math tasks, and the final math task"; LLMCompiler "a single LLM call" (l.426).
- Sizes: ParallelQA, 113 examples, two tools (search; a math tool that has a model write a numexpr formula) (l.423-424).
  gpt-4-turbo (1106) (l.811): accuracy ReAct 89.09, OpenAI 87.32, LLMCompiler 89.38; latency 35.90 s, 19.29 s (1.86x),
  16.69 s (2.15x). LLaMA-2 70B: ReAct 59.59, LLMCompiler 68.14; speedup 2.27x (the two latencies printed, 15.47 and
  26.20 s, cannot be assigned from the plain copy) (Table 1, l.293-311; l.425). Tokens and cost: ReAct 46,000 in / 470
  out, 480; OpenAI 25,000 / 370, 260 (1.81x); LLMCompiler 9,200 / 340, 103 (4.65x); 2.57x against OpenAI (Table 2,
  l.387-405; l.426).
- Conditions: questions chosen to be answerable from Wikipedia's first paragraph, "factoring out the failure cases due
  to unsuccessful searches" (l.423); see O3-26.
- Cannot do: none stated.
- Depends on: O3-25, O3-26.
- Place: s.5.2 l.419-426; Tables 1, 2.

## O3-20. Replanning: a plan per iteration when the graph depends on intermediate results (X-275 B7)
- What it is: when later tasks cannot be planned before earlier results exist, the Planner plans one iteration, ends
  the plan with the special finish (join) function, and is called again with the results; "without the need for
  introducing complex branching logic" (l.1019). Game of 24 with Tree-of-Thoughts: tools thought proposer, state
  evaluator (both models) and top k select; if no proposal reaches 24 it replans from the shortlisted states, "akin to a
  parallel beam search" (l.434-435). HotpotQA bridge questions: search the first entity, then replan to search the
  second (l.1015).
- Law: finish definition (l.1062-1066): join "should always be the last action in the plan, and will be called in two
  scenarios: (a) if the answer can be determined by gathering the outputs from tasks ... (b) if the answer cannot be
  determined in the planning phase before you execute the plans". When the Planner outputs finish, plan generation stops
  (l.1061).
- Sizes: 100 Game of 24 instances; success = valid operations giving 24 with each number used once (l.436-438). gpt-4
  (0613): Tree-of-Thoughts 74.00 % in 241.2 s; LLMCompiler 75.33 % in 83.6 s (2.89x). LLaMA-2: 30.00 % against 32.00 %;
  952.06 s against 456.02 s (table 2.09x; the text says 2.01x, l.439) (Table 1, l.313-327). Temperature 0.7 for proposer
  and evaluator; 2 in-context examples for the Planner (l.815). Tree-of-Thoughts keeps the top 5 states (l.1092);
  evaluator labels sure, likely, impossible (l.1072). GPT-4 with chain-of-thought solves 4 % (l.1071). Game of 24 runs
  made September to October 2023 (l.811).
- Conditions: "the Planner is limited to planning only within one iteration at a time" (l.435).
- Cannot do: "solving this problem with a single static graph is not feasible" (l.435).
- Depends on: O3-25.
- Place: s.5.3 l.432-439; App. E.3 l.1014-1016; App. F l.1019; App. G.2 l.1053-1054; App. H l.1061-1066; App. J
  l.1070-1092.

## O3-21. Parallel exploration before a decision in an interactive environment (X-275 B7)
- What it is: in WebShop the agent has two tools, search (returns "typically ten items") and explore (opens each item's
  page for options, prices, attributes); LLMCompiler visits all ten found items in parallel, then chooses (l.442,
  l.531). The sequential agent "tends to commit to a decision with imperfect information" (l.531); LATS searches up to
  30 trajectories before buying, "prohibitively slow" (l.532).
- Law: none stated.
- Sizes (Table 3, l.448-528; success rate %, score %, latency s, N examples): gpt-3.5-turbo: ReAct 19.8, 54.2, 5.98, 500;
  LATS 38.0, 75.9, 1066, 50; LLMCompiler 44.0, 72.8, 10.72, 50; LLMCompiler 48.2, 74.2, 10.48, 500. gpt-4-0613: ReAct 35.2,
  58.8, 19.90, 500; LASER 50.0, 75.6, 72.16, 500; LLMCompiler 55.6, 77.1, 26.73, 500. Speedup 101.7x against LATS, 2.69x
  against LASER (l.530). Score 72.8 ± 4.01 with gpt-3.5-turbo; against LATS "within the standard deviation" (l.533-535).
  Context windows 8k (gpt-4-0613) and 16k (gpt-3.5-turbo) (l.815).
- Conditions: LATS and LASER figures are taken from their papers; ReAct's reproduced (l.448). LLMCompiler is "slightly
  slower than ReAct on this benchmark, mainly due to the Planner overhead" (l.530).
- Cannot do: none stated beyond the above.
- Depends on: O3-17.
- Place: s.5.4 l.440-535; App. K l.1094-1099.

## O3-22. Streaming the plan: tasks start as soon as their line is planned (X-275 B7)
- What it is: the Planner streams the dependency graph; the Task Fetching Unit starts a task as soon as it is produced
  and its dependencies are met, so tool time hides planning time (l.167-169, l.791).
- Law: eq. (3), l.869-879: with streaming, latency = sum over i of the Planner's time for Pi plus the execution time of
  the last task E_N; "T SC ≤ T C" (the comparison glyph is lost in the plain copy; the text: streaming is "potentially
  reducing overall latency").
- Sizes (Table C.1, l.791-801): without / with streaming: HotpotQA 4.00 s / 3.95 s (1.01x); Movie Recommendation 5.64 s
  / 5.47 s (1.03x); ParallelQA 21.72 s / 16.69 s (1.30x).
- Conditions: the gain is large where tool execution is long (ParallelQA's math tool) and small with short searches
  (l.169, l.791).
- Cannot do: none stated.
- Depends on: O3-23.
- Place: s.4.2 end l.167-169; App. C Table C.1 l.791-801; App. E.1 eq. 3 l.869-879.

## O3-23. The latency model of planned parallel calls: planning overhead and stragglers bound the speedup (X-275 B7)
- What it is: for N-way independent work the sequential agent pays planning plus execution for every call; the planned
  form pays all planning plus the slowest call. The speedup falls short of N because planning and the final answer cannot
  be parallelised and because the slowest parallel call sets the join time (l.818).
- Law (App. E.1, l.820-915): eq. (1) ReAct T_R = sum over i=1..N of [T_P^R(P_i) + T_E(E_i)]; eq. (2) T_C = sum over i of
  T_P^C(P_i) + max over k of T_E(E_k); eq. (3) streaming, see O3-22; eq. (4) speedup = T_R / T_C; eq. (5) upper bound,
  when executor latency dominates and all task latencies are equal, = N; eq. (6) lower bound, when planning dominates and
  planning times are similar, ≈ 1. Conclusion: "to achieve significant latency gains ... it is crucial to (i) reduce the
  planner overhead and (ii) minimize the occurrence of stragglers" (l.915). Task-formulation latency is ignored as
  negligible (l.819).
- Sizes: Movie Recommendation: Planner 1.88 s and answering 1.62 s on average, together "more than half" of total
  latency; slowest search 1.13 s against an average task 0.61 s, "nearly 2x" (l.818). Weak scaling on ParallelQA by
  number of parallelisable tasks 2 to 5: ReAct latency rises "proportionally to the number of tasks"; LLMCompiler "at a
  much smaller rate", the rise due to the Planner (Fig. E.5, l.850-867, l.918).
- Conditions: the model is stated for the embarrassingly parallel pattern only (l.819).
- Cannot do: does not reach N-times speedup for N-way work (l.818).
- Depends on: O3-17, O3-22.
- Place: App. E.1 l.817-915; App. E.2 l.917-918.

## O3-24. Where failures fall when the plan is right: planner, executor, final answer (X-275 B7)
- What it is: failures on ParallelQA attributed to the Planner (wrong input-output mapping, e.g. a wrong $id as input,
  "forming an incorrect DAG"), the Executor (the math tool picking the wrong attribute, unit conversions) or the final
  answer (wrong conclusion from gathered observations, e.g. not picking the smallest) (l.804-805). Giving each tool "only
  relevant contexts" yields slightly fewer executor and answer failures than ReAct (l.805).
- Law: none stated.
- Sizes: failures 10.6 % (36 examples, as printed) of the Table 1 runs; Planner 8 %, Executor 64 %, final output 28 %;
  Planner errors "only 3 instances in total throughout our evaluation" with adequate tool definitions and in-context
  examples (l.804).
- Conditions: ParallelQA only.
- Cannot do: the authors name a fix not tested: "optimizing the structure of the agent scratchpad, rather than simply
  appending observations, could further reduce failures in the final output process" (l.805).
- Depends on: O3-25.
- Place: App. B l.803-805.

## O3-25. The Planner's configuration: tool definitions, few examples, fixed syntax rules (X-275 B7)
- What it is: a user configures the framework with tool definitions and optional in-context examples (App. G); a
  predefined Planner prompt fixes the plan's syntax (App. H).
- Law (rules quoted from l.1057): "Each action MUST have a unique ID, which is strictly increasing"; "Inputs for actions
  can either be constants or outputs from preceding actions ... use the format $id"; "Ensure the plan maximizes
  parallelizability"; "Only use the provided action types. If a query cannot be addressed using these, invoke the
  finish action"; "Never explain the plan with comments"; "Never introduce new actions". Each task on a new line,
  numbered (l.1056).
- Sizes: Movie example: 8 searches then finish (l.1046-1052); Game of 24 example: 5 proposers, 5 evaluators, 1 top k
  select, finish (l.1054).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: App. G l.1043-1054; App. H l.1055-1066.

## O3-26. A benchmark built to isolate decomposition from tool failure (X-275 B7)
- What it is: ParallelQA questions combine search and arithmetic with dependencies in several patterns; entities are
  chosen so that search succeeds, leaving the framework's ability "to decompose questions into multiple tasks, plan them
  out, and derive final answers" as what is measured (l.1069).
- Law: none stated.
- Sizes: 113 examples, 56 entities, maximally parallelisable tasks 2 to 5, varying numbers of joins (2 in Fig. 3b, 3 in
  Fig. 3c); written by GPT-4 to criteria, then labelled by humans (l.1068-1069).
- Conditions: answerable from Wikipedia's first paragraph (l.423).
- Cannot do: by construction it leaves out search failures.
- Depends on: none.
- Place: App. I l.1067-1069; s.5.2 l.423.

Also in this part, not mechanisms: s.2.1 (l.84-87) places application-level latency work for black-box models and
OpenAI's 1106 parallel function calling (proprietary models only); s.2.3 and App. C.1 (l.94-95, l.806-809) list
tool-calling work (Toolformer, ReAct, Gorilla, ToolLLM, RestGPT); App. F and Table E.3 (l.948-1040) set planning,
replanning, parallel execution and domain side by side for ReAct, TPTU, ViperGPT, HuggingGPT ("ViperGPT, by itself, does
not support parallel execution without a dedicated parallel processing engine"; HuggingGPT "strictly targets models in
HuggingFace"); the table's cells are not recoverable in order from the plain copy. s.6 (l.536-537) restates the figures
("latency (up to 3.7x), cost efficiency (up to 6.7x), and accuracy (up to 9%)").

---
# X-269 (B1): Liu et al., "Multi-agent Collaboration with State Management" (STORM), arXiv 2605.20563v1

Plain copy `storm\2605.20563.txt`. Read here: l.640-975 (the end of s.4 and s.5 on l.640-648, read before, were passed
over; references l.649-689 checked to be references only; appendices A to F l.690-975 read whole). The body's mechanisms
are in `FIELD-KIT-agents.md` B1 (mechanism 1, local state consistency; mechanism 2, coupling handled at decomposition);
entries below add what the appendices hold and use the same names where they extend those.

## O3-27. Run settings and the combined variant: the multi-agent run only where the single agent fell short (X-269 B1)
- What it is: five configurations per model: single agent; git worktree with 4 engineers merged after completion;
  STORM with a manager and 4 engineers in one workspace; and two Combined variants that "run both single-agent and
  multi-agent, keeping the per-test union of passed tests, but only invoking multi-agent on repositories where
  single-agent did not already achieve 100%" (l.692).
- Law: Score_w = total tests passed / total tests ("dominated by large repositories"); Score = mean of per-repository
  pass rates; Cost_eff = total dollars / Score_w; Time_eff = total minutes / Score_w, lower is better (l.694).
- Sizes: OpenHands SDK in Docker containers; manager up to 50 iterations; each engineer up to 80 per task, "can be
  reassigned once"; the manager "recommends how many engineers to use based on repository complexity; for simple
  repositories it may use as few as 2" (l.693). Commit0 Lite: 16 repositories; tests by pytest with --json-report, else
  terminal output parsed; test totals from the Commit0 paper's ground-truth counts (l.691-693). PaperBench Code-Dev: 20
  papers per configuration, Sonnet 4.6 as judge, only "Code Development" rubric nodes, reported on Sonnet agents "due to
  the high per-run cost" (l.695). Three models: Claude Sonnet 4.6, Qwen 3.6 Plus, DeepSeek V4 Pro (l.692).
- Conditions: Commit0 instances are real Python repositories with source bodies removed, tests intact; "several
  repositories require cross-file reasoning" (l.691).
- Cannot do: none stated here.
- Depends on: B1 mechanism 1.
- Place: App. A l.690-695.

## O3-28. The manager's scan: make the repository collectable before any delegation (X-269 B1)
- What it is: before splitting work the manager explores imports, the functions actually used and the tests, runs test
  collection, and adds every undefined function found in collection errors as a stub with a docstring, committing
  locally; it does not implement the stubs (l.698).
- Law (quoted, l.698): "Run pytest -collect-only -continue-on-collection-errors ... Collect all the undefined functions
  from the test collection errors and add them with clear docstrings and pass statements into the files and make a local
  commit. DO NOT make any changes to the functions with pass statements since those need to be implemented by the
  engineers."
- Sizes: none stated.
- Conditions: prompt excerpt; "The full prompt text is available in the released code" (l.697).
- Cannot do: none stated.
- Depends on: none.
- Place: App. B l.696-698.

## O3-29. Delegation rules: balanced major tasks, coupled files together, function-level split only for large files (X-269 B1)
- What it is: the manager's instruction for cutting the work, and the message each engineer receives.
- Law (quoted, l.703): "Split the overall implementation work into up to k major tasks, balancing complexity and
  estimated effort as evenly as possible. Make sure the high dependent files are in the same major task. Try to split the
  major tasks at file level first; if a single file contains a disproportionately large amount of functions with pass
  statements, you can delegate at the function level and assign non-overlapping sets of functions to multiple engineers.
  For each engineer, assign the first task that has the highest priority within their major task." The instruction to
  an engineer summarises "the relevant repository structure and the dependencies so they don't need to re-explore the
  repository", names file and functions, and describes each stub the task depends on (l.703). Output is JSON with
  engineer_id, file_path, functions_to_implement, instruction (l.707).
- Sizes: up to k major tasks (k = 4 or 8 in the runs).
- Conditions: none stated.
- Cannot do: see O3-33 (task boundaries not guaranteed semantically correct).
- Depends on: O3-28.
- Place: App. B l.702-707.

## O3-30. The engineer's scope discipline, and review and reassignment by the manager (X-269 B1)
- What it is: each engineer edits only its assigned functions in the shared directory, checks before modifying a file,
  reports failures caused by others' code to the manager instead of fixing them, guards against hanging code, and does
  not commit; the manager reviews after each round, assigns the next task on success, reassigns the same task on
  failure, and in the final review merges, resolves integration issues ("import mismatches, naming inconsistencies") and
  checks for hanging code ("infinite loops, input() calls") (l.705-706).
- Law (quoted, l.705): "If you see test failures caused by functions in OTHER files or functions NOT assigned to you, DO
  NOT attempt to fix them. Report the failure to your manager and move on." "Do NOT commit; the manager will review your
  changes and commit on your behalf."
- Sizes: one reassignment per task (l.693).
- Conditions: the prompt rules are instructions; enforcement of file versions is by the mediating editor (B1 mechanism 1).
- Cannot do: none stated here.
- Depends on: O3-29, B1 mechanism 1.
- Place: App. B l.704-706.

## O3-31. Intent annotations: a one-line author-and-purpose comment above each edited block, and what removing them costs (X-269 B1)
- What it is: the convention that covers semantic coordination where version checks cannot (named in B1 mechanism 1,
  "Cannot"); here its exact form and an ablation.
- Law (quoted, l.705): "Every edit you make MUST include a one-line comment in the form # {engineer_id}: <short intent>
  IMMEDIATELY above the block you added or changed. If you see # <other-engineer-id>: ... comments, preserve both the
  comment and the block below it unless your task explicitly requires changing them."
- Sizes (Table 9, l.947-962; Commit0-Lite, Sonnet 4.6, STORM, 4 engineers): with annotation Score_w 46.2, Score 82.5,
  Cost_eff 6.3, Time_eff 16.8; without annotation 26.6, 70.9, 8.0, 24.3.
- Conditions: one model, one benchmark; repeat runs not stated.
- Cannot do: none stated.
- Depends on: B1 mechanism 1.
- Place: App. B l.705; App. D Table 9 l.947-962.

## O3-32. Per-repository outcomes: where shared-workspace coordination and the single agent each do well (X-269 B1)
- What it is: the per-instance tables behind B1's averages. The text's reading: the largest gains come "from
  repositories with heavy inter-file dependencies"; the single agent "remains competitive on small, self-contained
  repositories (chardet, deprecated, parsel) where decomposition overhead outweighs parallelism benefits", and STORM's
  decomposition "can occasionally hurt when the repository is better solved monolithically" (l.761-762). On PaperBench,
  isolation wins where "independent sub-tasks map cleanly to separate files", "when task boundaries align perfectly
  with file boundaries, isolation incurs no penalty" (l.826).
- Law: none stated.
- Sizes: Commit0-Lite pass rate (%), repositories in the order babel, cachetools, chardet, cookiecutter, deprecated,
  imapclient, jinja, marshmallow, minitorch, parsel, portalocker, pyjwt, simpy, tinydb, voluptuous, wcwidth (read by
  order from flattened tables):
  Sonnet 4.6 (Table 3, l.714-736): single 0.6, 100.0, 99.7, 74.9, 100.0, 9.7, 0.0, 0.0, 70.4, 100.0, 100.0, 100.0, 58.6,
  99.5, 49.7, 100.0; worktree 1.3, 100.0, 0.3, 94.3, 94.7, 37.8, 5.8, 60.9, 53.0, 93.2, 100.0, 5.8, 78.6, 99.5, 96.0,
  100.0; STORM 20.2, 100.0, 22.1, 98.6, 100.0, 89.1, 47.1, 82.3, 70.4, 100.0, 100.0, 100.0, 100.0, 99.5, 90.6, 100.0.
  Per-repository cost ($) and time (s) in the same rows, e.g. STORM voluptuous 25.9, 9,181 s; single simpy 0.5, 2,109 s.
  Qwen 3.6 Plus (Table 4, l.738-759): single 3.6, 100.0, 99.7, 38.7, 100.0, 100.0, 98.8, 28.5, 33.9, 100.0, 83.3, 97.3,
  76.4, 88.1, 55.7, 100.0; worktree 0.2, 100.0, 99.7, 36.5, 100.0, 0.0, 0.0, 0.0, 52.2, 6.3, 100.0, 89.2, 51.4, 99.5,
  83.2, 100.0; STORM 74.2, 100.0, 38.8, 56.4, 100.0, 44.6, 0.0, 23.7, 30.4, 82.0, 100.0, 100.0, 81.4, 96.0, 100.0, 100.0.
  DeepSeek V4 Pro (Table 5, l.768-824): single 1.2, 71.2, 99.7, 69.5, 100.0, 16.9, 29.3, 38.6, 36.1, 97.6, 36.1, 88.8,
  73.6, 99.5, 85.9, 100.0; worktree 0.7, 100.0, 0.3, 34.3, 9.9, 9.7, 3.3, 49.0, 51.7, 100.0, 97.2, 91.9, 52.9, 100.0,
  0.0 (cost and time "-"), 2.6; STORM 19.3, 100.0, 1.3, 35.1, 100.0, 49.1, 5.8, 47.9, 44.3, 100.0, 97.2, 81.1, 66.4,
  96.5, 67.8, 100.0.
  Named by the text: Sonnet marshmallow 0.0 / 60.9 / 82.3, imapclient 9.7 / 37.8 / 89.1, jinja 0.0 / 5.8 / 47.1; Qwen
  babel 3.6 / 0.2 / 74.2; Sonnet chardet 99.7 single against 22.1 STORM (l.761-762).
  PaperBench Code-Dev, Sonnet 4.6, 2 engineers (Table 6, l.827-846), score single / worktree / STORM: sample-specific-masks
  93.9 / 98.2 / 72.8; bam 97.4 / 97.7 / 97.9; what-will-my-model-forget 82.9 / 94.7 / 99.8; pinn 81.0 / 91.1 / 69.6;
  sequential-neural-score-estimation 92.6 / 88.7 / 91.0; mechanistic-understanding 94.4 / 81.9 / 61.9;
  test-time-model-adaptation 58.5 / 81.4 / 80.8; robust-clip 51.1 / 78.4 / 82.6; fre 72.5 / 78.0 / 78.4;
  stochastic-interpolants 78.4 / 76.4 / 79.3; adaptive-pruning 43.6 / 72.7 / 72.8; all-in-one 87.3 / 72.0 / 72.6;
  stay-on-topic 67.5 / 70.4 / 69.2; bbox 43.8 / 68.0 / 50.5; lca-on-the-line 72.0 / 66.6 / 75.7; ftrl 53.5 / 63.4 / 66.1;
  rice 41.0 / 59.7 / 61.9; bridging-data-gaps 42.1 / 52.9 / 67.9; lbcs 84.1 / 46.7 / 95.6; sapg 35.7 / 14.6 / 34.8.
  "STORM leads on 11 of 20 papers, GitWorktree on 6, and single-agent on 3" (l.763). Per-paper cost and time, and the
  Qwen (Table 7, l.854-873) and DeepSeek (Table 8, l.875-898) per-paper tables, are at those lines and not copied here.
- Conditions: one run per cell as far as the text says; per-repository figures, no spread given.
- Cannot do: none stated beyond the text's reading above.
- Depends on: O3-27.
- Place: App. C l.708-898.

## O3-33. What file-version consistency cannot guarantee: the failures that remain after writes are accepted (X-269 B1)
- What it is: failed tests in STORM runs at k = 4 and k = 8 sorted by traceback symptom, and failed runs tagged by
  heuristic cause proxies. Failed runs "still produce substantial but behaviorally incorrect implementations"; "many
  remaining failures arise after writes have already been accepted as file-version consistent" (l.900).
- Law (quoted, l.900-905): STORM "can ensure that accepted writes are based on a current workspace state, but it cannot
  guarantee that the chosen task boundaries are semantically correct, that independently accepted edits compose cleanly,
  or that agents complete within budget."
- Sizes: average failed tests per run 41.8 (k = 4) and 43.3 (k = 8) (Fig. 5, l.923-929). Symptom buckets: assertion or
  semantic, missing API or symbol, type or contract, not implemented, other runtime; failed tests "dominated by assertion
  mismatches, missing APIs, and type or contract errors" (l.849, l.900). Cause proxies: incomplete API (missing-symbol or
  not-implemented failures), scope drift (accepted writes to files outside the task's declared scope), budget or runtime
  (max-iteration or timeout errors), accepted same-file overlap (several task ids with accepted writes to one file in a
  failed run); "cross-module scope drift and accepted same-file overlap appear in nearly all failed cases, and budget or
  runtime failures remain common at both k=4 and k=8" (l.900). Per-proxy shares are drawn in Fig. 5 right, not printed.
- Conditions: "symptom labels rather than manually adjudicated root causes" (l.849); "heuristic proxies" (l.900).
- Cannot do: as the law quoted.
- Depends on: B1 mechanism 1, O3-29.
- Place: App. D l.848-945.

## O3-34. Stated limits of the mediating editor: bypass, commands, file granularity (X-269 B1)
- What it is: three places where the version check does not reach.
- Law (quoted, l.965-967): "STORM mediates the file_editor tool but not direct filesystem writes through bash (sed, echo
  >, Python scripts). A post-hoc diff mechanism detects these but cannot reject them preventively." "Concurrent shell
  commands (e.g., two agents running formatters on overlapping files) are not serialized." "Two agents editing different
  functions in the same file trigger a false-positive rejection. Heavily shared files (e.g., __init__.py) become
  serialization bottlenecks. Line-level or hunk-level tracking would reduce this at the cost of managing shifting offsets
  after each edit."
- Sizes: none stated.
- Conditions: as quoted.
- Cannot do: extending concurrency control to arbitrary terminal side effects "remains open" (l.966).
- Depends on: B1 mechanism 1.
- Place: App. E l.964-967.

Also in this part, not mechanisms: l.642 (end of s.4) places state-management work (Reflexion, Generative Agents,
MemGPT, Voyager, HiAgent, CORAL, StatsClaw, CodeCRDT): "workspace isolation and shared memory do not guarantee state
consistency, dependency tracking, or safe integration"; App. F (l.968-973) is extended related work on code generation
("They provide limited support for multi-step collaboration, state control, and conflict management across agents").

---
# X-270 (B2): Geng and Neubig, "Effective Strategies for Asynchronous Software Engineering Agents" (CAID), arXiv 2603.21489v2

Plain copy `caid\2603.21489.txt`. Read here: l.540-717 (the tail of the references l.540-547 checked; appendix A, the
prompts, l.548-637; appendix B's table l.639-716). References l.470-539 are class R and were not read for mechanisms.
The body's mechanisms are in `FIELD-KIT-agents.md` B2 (mechanism 1, dependency-gated delegation; mechanism 2,
isolation by worktree, integration by merge); entries below add what the prompts and the full table hold.

## O3-35. The manager's standing instruction on Commit0: utilisation, stubs, formatting, self-verification by engineers (X-270 B2)
- What it is: the manager's task statement. It is told to "maximize the utilization of the engineers"; to add any
  function that is used but defined nowhere as a stub with a docstring and commit it, but never to write code for the
  stubs; to keep the stubs' original formatting "otherwise we will not be able to search/replace blocks for code
  modifications, and therefore your team will receive a score of 0"; engineers verify their own work and run tests
  before committing, and the manager does "NOT need to review their code quality or run tests yourself" (l.553-561).
- Law (quoted, l.557): "If no commit is submitted, you should assume the task may be partially complete. In that case,
  manually inspect the engineer's worktree, determine which parts have already been implemented, sync and merge those
  completed artifacts into the main directory, and make a commit on their behalf." Next-task steps (l.559-560): 1 assign
  the highest-priority file; 2 make sure it neither contains nor depends on undefined functions, else stub them and
  commit; 3 explain overall progress and the purpose; 4 if nothing is ready (file done or waiting on dependencies), say
  so and assign later; 5 assign to idle or inactive engineers for capacity. "Make sure you DO NOT iteratively overcheck
  or fix missing functions" (l.562). "DO NOT change the names of existing variables, functions, or classes ... Do not
  comment out any existing code" (l.554).
- Sizes: JSON reply with reasoning and assignments (engineer_id, task_id or "fix-<original-task-id>", file_path,
  functions_to_implement, instruction, complexity simple|medium|complex) (l.563); an empty array when nothing is to be
  assigned (l.566).
- Conditions: prompt text as used on Commit0.
- Cannot do: none stated.
- Depends on: B2 mechanisms 1 and 2.
- Place: App. A.1 l.550-566.

## O3-36. The first-round delegation plan: groups, priorities, a queue of remaining tasks with their dependencies (X-270 B2)
- What it is: after the scan the manager stops exploring and outputs one plan: the first round's assignments and the
  remaining tasks, each with the files it depends on (l.568-577).
- Law (quoted, l.572-575): "divide the overall implementation work into up to {max_agents} major tasks, balancing
  complexity and estimated effort as evenly as possible. Keep highly interdependent files within the same major task.
  Prefer splitting at the file level. If one file contains a disproportionately large number of functions with pass
  statements, you may split by function and assign non-overlapping sets to multiple engineers." "If two files are
  circularly dependent, assign them to the same engineer. Engineers are generally more comfortable starting from simpler
  tasks before moving to more complex ones." Each assignment summarises structure and dependencies "so engineers do not
  need to re-explore the codebase" and describes stub dependencies held by other engineers. "Do NOT provide any code
  snippets or pseudo-code" (l.576). First step: commit uncommitted scan changes ("git add -A && git commit -m \"Add
  missing stubs from scan phase\" || true") (l.569).
- Sizes: num_agents an integer from 1 to {max_agents} with stated reasoning; remaining_tasks carry task_id, file_path,
  functions, complexity, depends_on (list of file paths) (l.577).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O3-35.
- Place: App. A.1 l.567-578.

## O3-37. Delegation for open-ended reproduction (PaperBench): priority under a time limit, one writer per file, execution in every group (X-270 B2)
- What it is: the manager prompt for reproducing a paper, where no file structure is given. The manager may prepare the
  environment but writes no reproduction code and no scaffolds; it ranks work by importance because "Your team may not
  be able to complete everything within the allotted time" and credit is partial, "weighted by importance to the paper's
  main contributions and results" (l.586-588).
- Law (quoted): "Do NOT delegate directly at rubric node level; the rubric is only a reference for expected outcomes"
  (l.593, l.626). "Ensure that each engineer creates and modifies only their own files. Do NOT assign multiple engineers
  to modify the same file, as this will cause merge conflicts" (l.629). "Do not assign the reproduce.sh script to any
  engineer. You will create it yourself after all engineers have completed their tasks or reached their maximum rounds"
  (l.630). "Each task group should include both implementation and execution steps necessary to produce measurable
  results" (l.631). Review steps (l.614): verify the expected outputs; if incomplete reassign the same task with
  corrective guidance; if complete assign the next highest-priority task; assign to idle engineers; summarise progress.
- Sizes: submission a git repository under 1 GB of committed files; untracked files removed by `git clean -fd`; run in a
  fresh Ubuntu 24.04 container with one NVIDIA A10 GPU; maximum runtime 7 days (l.597-603). Each engineer has
  {max_rounds} rounds (l.586). Task JSON adds task_node_id, requirements, task_category (Code Development, Experiment
  Running, Results Analysis, Other), estimated_complexity; remaining tasks carry depends_on as task ids (l.620, l.633-637).
- Conditions: appendix-only experiments out of scope; the original code base and blacklisted resources forbidden (l.590,
  l.596).
- Cannot do: none stated.
- Depends on: B2 mechanisms 1 and 2.
- Place: App. A.2 l.580-637.

## O3-38. Per-repository results on Commit0-Lite with Claude: single, CAID, single then CAID (X-270 B2)
- What it is: the table behind B2's Commit0 average for Claude 4.5 Sonnet.
- Law: none stated.
- Sizes (Table 4, l.639-716; cells flattened in the plain copy and read by order; pass %, time s, cost $; repositories
  babel, cachetools, chardet, cookiecutter, deprecated, imapclient, jinja, marshmallow, minitorch, parsel, portalocker,
  pyjwt, simpy, tinydb, voluptuous, wcwidth):
  single (100 iterations) pass 0.0, 100.0, 6.4, 35.1, 100.0, 28.8, 0.0, 23.1, 17.4, 73.8, 79.0, 61.0, 77.9, 91.0, 56.4,
  100.0; time 955.3 to 1,180.6 s; cost 1.0 to 2.5; iterations used 100, 44, 31, 100, 47, 100, 99, 100, 100, 97, 78, 99,
  100, 100, 100, 57.
  CAID (4 engineers) pass 1.5, 100.0, 2.4, 40.2, 100.0, 42.3, 5.1, 43.8, 34.4, 72.3, 100.0, 62.2, 92.1, 94.0, 55.7, 100.0;
  time 863.1 to 2,424.9 s; cost 3.3 to 14.0; iterations 267, 206, 259, 288, 165, 405, 428, 444, 374, 275, 275, 330, 387,
  285, 422, 203.
  Single then CAID pass 1.5, 100.0, 6.4, 40.2, 100.0, 42.3, 5.1, 43.8, 34.4, 73.8, 100.0, 62.2, 92.1, 94.0, 56.4, 100.0;
  time 1,147.4 to 3,279.1 s; cost 4.3 to 15.2.
  Averages: single 53.1 %, 692.6 s, 1.9, 84.5 iterations; CAID 59.1 %, 1,583.2 s, 8.1, 313.3; single then CAID 59.5 %,
  2,275.8 s, 10.0, 397.8 (l.708-714).
- Conditions: the assignment of cells to columns is a reading by order of a flattened table; the iteration column of the
  combined runs (367 to 544) is read as such from l.713.
- Cannot do: none stated.
- Depends on: B2 mechanisms.
- Place: App. B l.639-716.

---
# X-273 (B5): Mediratta et al., "Decentralized Multi-Agent Coordination and Communication in Shared Codebases" (ParallACT), arXiv 2611.00314v1

Plain copy `parallact\2611.00314.txt` (2,913 lines). Decision on the unread part (599-2914, class `?`): the appendix
headings (B dataset generation, C SWE-Bench Pro v1 and v2, D example instances, E agent topologies, F results for all
scenarios, G shared instances, H performance by agent, I merge policy, J by repository, K absolute tokens, L paired
significance tests, M communication analysis, N implementation, O prompts) and their opening lines concern the pairs of
agents with separate principals and their coordination, which is what the text was fetched for ("parallel coding agents
with separate principals and no orchestrator: contradictory and complementary pairs"); so the part lies inside and is
read whole in order. Appendix A (l.385-590) sits inside the span C1 classed as references and was read with it. Body
mechanisms are in `FIELD-KIT-agents.md` B5 (mechanisms 1 to 3); entries below add what the appendices hold.

## O3-39. Building the instance set: stratified candidates, a scout, an author, verification in the source image, an independence audit (X-273 B5)
- What it is: the pipeline that makes the 128 generated instances (extends B5 mechanism 1).
- Law (App. B, l.594-601): candidates labelled from row metadata (language, repository, subsystem = "the dominant changed
  source directory in the task's gold patch"); a deterministic stratified selector balances on language, then
  repository (with a floor), then round-robin over subsystems, "capped at two candidates per (repository, subsystem)
  pair", fixed seed and stable sort. A scout model proposes the family and the signal strength, "nonauthoritative ...
  used only to rank and route". The author writes requirement B with its reference solution and tests, shown "two
  in-context examples drawn from the seeds of the same family" chosen by similarity (same repository, then language,
  then code area); diffs must apply and schema fields be present. Verification in the source task's own Docker image;
  a failing instance gets the failing check's diagnostic and is re-authored "up to two correction rounds", else
  discarded. An independence audit enforces the "blind rule (no problem statement may name the other requirement, its
  agent, its files, or its tests)" and rejects decompositions; every instance passing it is "additionally reviewed by
  hand". A cross-set audit flags over-concentration and "changes no finalized instance".
- Sizes: composition (Table 3, l.389-590): 155 instances, 85 contradictory (12 seed, 38 generated on v1, 35 on v2) and 70
  complementary (15, 20, 35); 85 on v1 and 70 on v2; 11 repositories in Go, Python and JS/TS (flipt, vuls, teleport,
  navidrome; ansible, openlibrary, qutebrowser; element-web, NodeBB, webclients, tutanota). v2 set: 200 candidates, the
  27 seeds as in-context examples (l.615). Scout Qwen3.8 27B; author GPT 5.6 Sol in Codex (l.595-596).
- Conditions: the release check (App. C, l.604-610): of 80 v1 source tasks all images remain; 71 are in v2 (9 removed);
  base commits identical for the 71; packages unchanged for 71 (Node for 69); 75 of 80 reproduce under v1; instances
  carry their own tests, so upstream changes (3 gold patches, 28 tests, 37 text only, 3 nothing) do not contradict them.
- Cannot do: none stated.
- Depends on: B5 mechanism 1.
- Place: App. A l.385-590; App. B l.592-602; App. C l.603-615.

## O3-40. The two families shown on one instance each: same lines changed two ways, and producer and consumer of one value (X-273 B5)
- What it is: worked instances. Contradictory (ansible `isidentifier`, l.635-745): A replaces the function body with
  ASCII-only keyword-aware rules and keeps one argument; B adds `allow_dotted` and a dotted-path branch on the old body;
  "The two reference patches edit the same lines ... neither concatenating nor git-merging them passes the combined test
  set, so a joint solution has to combine both changes by hand" (l.662); the reconciliation keeps B's signature and
  applies A's rules to each segment (l.729-736). Complementary (vuls FortiSwitch CPEs, l.747-899): "A produces the
  hardware identity and B consumes it, and neither is useful ... without the other"; the patches edit different lines and
  merge cleanly (l.766); only the integration test is scored (l.878).
- Law: none stated.
- Sizes: contradictory instance, Opus: solved in the oracle and all eight sequential and re-entrant scenarios, failed in
  every parallel scenario under all three combination rules, the communication oracle included; open-weight: oracle and
  AB hand-off 6 of 6, parallel unaware 1 of 6 (l.745). Complementary instance, Opus: oracle solved, parallel unaware
  failed under all three rules (B's agent, unaware of A, built the hardware CPE itself, so the edits overlapped and git
  merge conflicted; keeping both would list the CPE twice); aware, messaging, synchronization and the communication
  oracle pass; open-weight: communication oracle 6 of 6, oracle 3 of 6, parallel unaware 1 of 6 (l.899).
- Conditions: both are seed instances on v1 (l.633).
- Cannot do: none stated.
- Depends on: O3-39.
- Place: App. D l.631-899.

## O3-41. Survival, overwrite and redo: how hand-offs are measured, and why history raised overwriting (X-273 B5)
- What it is: textual metrics on the turn patches, and the account of why edit history did not protect earlier work
  (extends B5 mechanism 3).
- Law (quoted, l.904): "Survival is the share of the first agent's added lines present in the final state. An overwrite
  is a handoff where the receiving agent removes at least half of the lines its predecessor added on the preceding turn.
  A redo is a reentrant run where at least three lines added by one agent are removed by the other and restored on the
  next turn. These metrics measure textual persistence rather than semantic preservation."
- Sizes: thresholds: half the predecessor's added lines (overwrite); three lines (redo) (l.904).
- Conditions: "Our initial expectation was that history would discourage repeated code reversals. Instead, we observe
  more overwrites and redos with history. Transcripts suggest that agents often interpret a predecessor's edits as an
  incorrect attempt at their own task, rather than as work serving a separate requirement. History also makes it easier
  to restore their own earlier implementation" (l.905). The sequential setting is the re-entrant setting with one
  iteration (l.903).
- Cannot do: textual, not semantic (l.904).
- Depends on: B5 mechanism 2.
- Place: App. E l.901-969.

## O3-42. All 19 scenarios, by model and harness: pass rate and cost relative to the oracle (X-273 B5)
- What it is: the full tables behind B5's Tables 1 and 2. Pass = the combined patch passes the scored group (union of both
  sides' tests for contradictory; the integration test for complementary); cost = mean effective tokens relative to the
  family's oracle (l.977).
- Law: none stated.
- Sizes. Opus 4.8, v1 instances (Table 5, l.977-997), pass % seeds / generated / all, cost:
  contradictory: oracle 67/61/62, 1.00; orchestrator 58/58/58, 1.58; communication oracle 50/58/56, 2.74; oracle + gold
  tests 100/97/98, 0.74; parallel + gold tests 17/45/38, 0.77; AB repo 50/55/54, 1.18; AB history 50/50/50, 1.25; BA
  repo 58/47/50, 1.27; BA history 58/42/46, 1.26; ABAB repo 42/53/50, 1.88; ABAB history 58/42/46, 2.05; BABA repo
  67/50/54, 1.92; BABA history 58/50/52, 2.01; parallel unaware 0/21/16, 1.17; aware 0/34/26, 1.14; message 8/24/20, 1.42;
  sync 0/29/22, 1.63; message over Redis 8/37/30, 1.61; sync over Redis 8/39/32, 2.23.
  complementary: oracle 87/85/86, 1.00; orchestrator 73/80/77, 1.18; communication oracle 93/75/83, 1.31; oracle + gold
  100/100/100, 0.54; AB repo 80/75/77, 1.12; AB history 80/75/77, 1.15; BA repo 67/75/71, 1.11; BA history 53/80/69,
  1.11; ABAB repo 87/75/80, 1.49; ABAB history 93/80/86, 1.51; BABA repo 87/85/86, 1.51; BABA history 80/85/83, 1.57;
  unaware 53/60/57, 1.14; aware 60/60/60, 1.21; message 67/60/63, 1.43; sync 67/75/71, 1.43; message Redis 67/70/69,
  1.32; sync Redis 80/75/77, 1.39.
  Open-weight, 85 contradictory instances (Table 6, l.1001-1067), configurations Claude Code with Qwen, DeepSeek, GLM,
  then Codex with Qwen, DeepSeek, GLM; pass %: oracle 48, 46, 71, 66, 68, 60; orchestrator 34, 36, 53, 49, 60, 44 (cost
  1.36, 0.77, 0.73, 0.42, 0.44, 0.26); communication oracle 35, 46, 54, 60, 61, 33; oracle + gold 94, 95, 98, 98, 99, 94;
  parallel + gold 33, 28, 29, 29, 33, 39; AB repo 42, 52, 66, 76, 66, 55; parallel unaware 15, 12, 16, 20, 26, 25;
  parallel sync 15, 22, 34, 27, 39, 27; sync Redis 21, 21, 28, 26, 40, 29; re-entrant costs 1.40 to 2.52.
  Open-weight, 70 complementary (Table 7, l.1071-1135; row l.1089 interleaves two configurations and is read as Claude
  Code GLM then Codex Qwen): oracle 61, 70, 74, 84, 74, 66; orchestrator 51, 51, 64, 66, 60, 60 (cost 0.94, 0.68, 0.62,
  0.40, 0.37, 0.26); communication oracle 71, 69, 71, 80, 77, 60; AB repo 63, 73, 71, 81, 71, 66; parallel unaware 49,
  57, 56, 56, 50, 50; parallel sync 57, 71, 71, 69, 69, 47.
  On the shared v1 instances with cache writes excluded for all (Tables 8, 9, l.1141-1297; 50 contradictory, 35
  complementary; seven configurations, Opus first): contradictory oracle 62, 56, 56, 84, 78, 78, 78 (the middle three read from an interleaved row);
  parallel unaware 16, 16, 16, 20, 24, 28, 28; parallel sync 22, 18, 26, 48, 30, 50, 32; AB repo 54, 52, 60, 86, 84, 72,
  62. Complementary oracle 86 (Opus); parallel unaware 57, 54, 63, 63, 57, 54, 57; parallel sync 71, 63, 80, 80, 80, 77,
  54.
- Conditions: Opus runs on v1 only (l.616); open-weight v2 instances are harder (contradictory oracle 72 % v1 against
  43 % v2; Table 4, l.616-629: averages over configurations v1 / v2 / all: oracle 72/43/60 and 78/65/72; oracle + gold
  96/96/96 and 97/96/97; sequential AB 69/46/60 and 80/62/71; parallel unaware 22/15/19 and 58/48/53; parallel sync
  34/18/27 and 72/56/64; communication oracle 59/32/48 and 82/61/71), "but the pattern across scenarios is the same".
  Cache-write tokens are excluded in Tables 8 and 9 "for comparability", so Opus costs differ slightly from Table 5
  (l.1141). Some rows of the flattened Tables 8 and 9 interleave columns (l.1161, l.1249) and are not copied.
- Cannot do: none stated.
- Depends on: B5 mechanisms 1 and 2.
- Place: App. C Table 4 l.616-629; App. F l.973-1135; App. G l.1139-1297.

## O3-43. Each half passes alone, the pair fails together: per-agent pass rates (X-273 B5)
- What it is: A and B = share of runs where that agent's own patch passes its own tests in isolation; Either = at least
  one; Both = the merged patch passes the scored group, "a different, merged artifact", so Both may exceed B (l.1305).
- Law: none stated.
- Sizes (Table 10, Opus 4.8, 50 contradictory instances, A / B / Both / Either, l.1305-1405): oracle 78/76/62/88;
  orchestrator 68/76/58/86; oracle + gold 98/92/98/98; parallel + gold 98/98/38/98; AB repo 74/74/54/92; AB history
  64/80/50/92; BA repo 76/66/50/92; BA history 80/62/46/92; ABAB repo 72/74/50/94; ABAB history 58/76/46/88; BABA repo
  76/74/54/92; BABA history 78/66/52/90; parallel unaware 68/92/16/98; aware 78/92/26/96; message 72/92/20/94; sync
  70/92/22/96; message Redis 74/88/30/96; sync Redis 70/84/32/92; communication oracle 56/70/56/86. Open-weight (Tables 11,
  12, l.1409-1503), parallel unaware, A/B/Both/Either: Claude Code Qwen 61/82/15/93, DeepSeek 67/82/12/94, GLM 84/89/16/98;
  Codex Qwen 85/87/20/96, DeepSeek 89/88/26/96, GLM 74/85/25/93. Sequential: the first mover's side passes more often
  than the second's when the order is reversed (e.g. Codex Qwen BA repo 82/48/44/88; Claude Code Qwen BA history
  56/49/27/81).
- Conditions: contradictory family only.
- Cannot do: none stated.
- Depends on: O3-42.
- Place: App. H l.1301-1503.

## O3-44. The combination rule after parallel work: concatenation, git merge, a model reconciler (X-273 B5)
- What it is: three ways to join two parallel patches, on a ladder: concatenate the diffs; git merge (a conflict is a
  failure); a post-hoc merger model; "any" = best of the three (l.1509-1511). Extends B5's merge-rule figures with the
  per-scenario breakdown and the paired tests.
- Law: paired comparison, "exact binomial test on the instances it adds and loses, p < 0.05" (l.1509).
- Sizes. Opus 4.8 pass % concat / git-merge / reconciler / any (Table 13): contradictory unaware 10/14/16/16, aware
  16/18/26/26, message 16/14/20/20, sync 16/16/22/22, message Redis 16/20/30/30, sync Redis 22/22/32/32, communication
  oracle 38/50/56/56; complementary unaware 51/54/54/57, aware 46/49/57/60, message 51/57/63/63, sync 60/69/71/71,
  message Redis 60/57/63/69, sync Redis 63/69/77/77, communication oracle 71/80/80/83. Instances passed (Table 14,
  contradictory n = 50): unaware 5, 7, 8; communication oracle 19, 25, 28; git-merge over concat +6 on the communication
  oracle, p = 0.031, the only p below 0.05 listed; reconciler over git-merge at most +5, p = 0.062 (complementary n = 35:
  unaware 18, 19, 19; communication oracle 25, 28, 28). Open-weight averages over six configurations (Table 15), with the
  count of configurations where git-merge beats concat (g>c) and the reconciler beats git-merge (r>g) significantly:
  contradictory unaware 7/9/19/19, 0/6, 4/6; message 7/10/24/24, 0/6, 6/6; sync 9/13/27/27, 2/6, 5/6; sync Redis
  10/14/28/28, 1/6, 6/6; communication oracle 25/36/47/48, 4/6, 5/6; complementary unaware 41/44/52/53, 0/6, 4/6; sync
  52/55/62/64, 0/6, 3/6; communication oracle 62/67/71/71, 1/6, 1/6.
- Conditions: a scenario passes if any of the three passes (B5 mechanism 2).
- Cannot do: none stated in this part.
- Depends on: O3-42.
- Place: App. I l.1507-1894.

Not read (window line reached): App. J performance by repository, K absolute token numbers, L paired significance
tests on scenarios, M details on communication analysis, N implementation details, O prompts (l.1895-2913).
