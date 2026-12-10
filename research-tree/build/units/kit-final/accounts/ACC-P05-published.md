# ACC-P05: published, engineered systems; X-067 part 1 of 2 (El Agente Q)

Reader P05, step 2 of the kit's final-design round, 10 December 2026. What the text holds, in its own terms. No
judgment, no design, nothing carried over. Places are line ranges of the plain copy
`C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\published-systems\ai-el-agente\text.txt`
(11,007 lines; part 1 = lines 1 to 5503; reader P06 has 5504 to 11007). The existing account
(`kit-redo\FIELD-PUBLISHED-SYSTEMS.md`) holds no entry for this text: it names `ai-el-agente` only in its "on disk
and not read" list (line 183). Every entry below is therefore new. A figure is the paper's own claim about its own
system under its own conditions.

| id | key | lines in plain copy | lines read | entries written |
|---|---|---|---|---|
| X-067 | ai-el-agente (Zou and others, El Agente, arXiv 2505.02484v2) | 11007 | 1 to 5503 (part 1 of 2) | 21 (P05-1 to P05-21) |

Shape of part 1: main paper lines 1 to 790; acknowledgements 791 to 813; references [1] to [181] lines 816 to
1811 (read; they hold no mechanism); Supporting Information from line 1814 (contents, agent and tool tables, token
and action tables, rubrics, and session transcripts of the benchmark exercises).

## Main paper (lines 1 to 790)

## P05-1. Hierarchical task decomposition: delegation down, summarised feedback up (X-067 ai-el-agente)
- What it is: a top-level agent (the "computational chemist") plans from the user's prompt; it delegates subtasks to
  mid-level agents, which delegate further, recursively, "until it reaches the bottom layer of the network". Higher
  agents keep only strategy; lower agents handle execution details "who respond with summarized feedback". The paper
  states the effect: lower planning complexity, better instruction adherence, better local problem solving, shorter
  active context per agent, hence the system "can act over longer timescales" and keeps coherence "even as the total
  task context exceeds the native token limits of any individual model".
- Law: "higher-level agents only handle broad strategic planning, directing low-level agents to manage execution
  details, who respond with summarized feedback" (lines 194 to 195). "This Markov-style thinking process effectively
  reduces the planning complexity to improve instruction adherence, enhances local problem-solving ability, and
  shortens the active context for individual agents" (lines 202 to 204). "Instead of requiring a single agent to
  reason and complete the task within its context window, our underlying architecture decomposes the complex task
  into smaller, manageable subtasks, each assigned to specialized agents. This assignment happens recursively"
  (lines 469 to 471).
- Sizes: maximum depth from the computational chemist to the lowest agent "is six" (line 473). One session
  (RelativeStabilitiesOfCarbocations_level2_1): "3.2 million total tokens and 112 actions"; final context summed
  across all agents 204,789 tokens, above "Claude 3.7's 200K window for a single agent"; the top agent "only consumes
  19,855 tokens during the entire task, which is just 10% of the maximum context window" (lines 477 to 481, citing
  Tables S6, S7). The six benchmark exercises averaged "64.5 actions and 103.9 agent interactions (commanding and
  reporting) per exercise" (lines 457 to 458, Tables S4, S5).
- Conditions: the hierarchy was designed by hand "to address early multi-agent coordination failures", taking tool
  availability and model limits into account (lines 548 to 550). Example of the DFT agent: it only generates
  high-level subtasks (input files, job folders, submission); keywords, Python commands, HPC interfacing go to the
  ORCA input file expert, file I/O agent and ORCA runner agent (lines 195 to 202).
- Cannot do: "loss of details during message passing" is named as a failure mode that "required further tuning of
  the message passing and global memory construction policies" (lines 552 to 553).
- Depends on: P05-2 (global memory against loss in message passing), P05-3 (callable modules as the edges).
- Place: Results, "System architecture" and "Implementation" lines 137 to 215; Discussion, Strength 2, lines 465 to
  484; Strength 1 lines 456 to 461.

## P05-2. Working memory built from four sources, with a shared global memory file (X-067 ai-el-agente)
- What it is: each agent's working memory is updated from (i) a global memory "which maintains shared context across
  all agents", (ii) an agent-specific conversation history, (iii) a grounding mechanism that brings in environment
  information "such as file directory tree structure", (iv) retrieved long-term memory (procedural, semantic,
  episodic). The reasoning core uses this to "plan, reason, act, critique, and report task execution in real time".
  The global memory is "a session-specific shared file storing contents accessible to all agents"; its content is
  "dynamically generated and edited by agents"; "This mechanism mitigates potential information loss in message
  passing during long-horizon, multi-agent workflows."
- Law: none stated beyond the composition (lines 143 to 150) and the stated purpose of the global file (lines 672 to
  675). Built after CoALA and Soar, extended "into a hierarchical cybernetic agentic network" (lines 139 to 143).
- Sizes: none stated.
- Conditions: episodic memory "is not activated in our current implementation of El Agente Q" (lines 160 to 161;
  Figure 2 caption line 169: "the episodic memory has been disabled"). The Methods also say "The episodic memory of
  each agent, capturing interaction histories and state transitions, was recorded in a MongoDB backend for provenance
  tracking and retrospective analysis" (lines 670 to 672): recorded, not used as memory in the runs, as the text
  stands. A GUI semantic memory module "enables persistent and context-aware knowledge retention across sessions"
  (lines 772 to 773).
- Cannot do: the global memory construction policy needed tuning against loss of detail (lines 552 to 553).
- Depends on: P05-3.
- Place: lines 143 to 169 (with Figure 2), 669 to 675, 772 to 773.

## P05-3. The procedural memory node: role context, semantic memory, callable modules (X-067 ai-el-agente)
- What it is: procedural memory is the hierarchical team itself; each agent is a node with four components: "(i) a
  specialized context that defines its role and job scope, and contains domain-specific knowledge, (ii) its own
  semantic memory, which stores role-specific patterns and decision rules that can be dynamically retrieved ... (iii)
  a set of callable modules (i.e. connections between nodes) that enable the agent to either interface directly with
  available tools for task execution or delegate subtasks to other agents ... (iv) ... episodic memory" (lines 153 to
  161). Each node "makes the reasoning core aware of its current role, semantic memory, episodic memory, and allowable
  action space" (lines 167 to 168). Each agent chooses its next callable module from its knowledge: tool selection
  and delegation logic (when RDKit versus OpenBabel), "expert-recommended typical action sequences (e.g., geometry
  optimization -> frequency analysis)", expected input and output formats, output-handling heuristics (detecting
  and resolving imaginary frequencies), subtask delegation (lines 187 to 191).
- Law: "The callable modules follow common procedural task decomposition logic to organize the agents into a
  hierarchical team" (lines 158 to 159).
- Sizes: none stated here (agent and tool counts are in the SI tables; see the SI entries below).
- Conditions: "allowable action space" bounds the node (line 168).
- Cannot do: none stated.
- Depends on: P05-1.
- Place: lines 151 to 169, 187 to 193.

## P05-4. Functional modules as departments, each with manager, employees and tools (X-067 ai-el-agente)
- What it is: mid-level agents are grouped into three modules by "overarching job scope", "analogous to a company's
  departments": (i) geometry (structure construction, geometry optimisation), (ii) quantum calculation (preparing and
  running input files, debugging output files), (iii) file I/O (reading, extracting properties, job submission).
  "Each module can be thought of as a department in a complex organization with its own manager, employees, and
  tools". A manager agent routes: "the geometry generation agent gets to decide if the system should be handled by
  the organometallic complexes agent or Perplexity AI search ... and decide the charge and multiplicity".
- Law: none stated.
- Sizes: three modules (line 180 to 186).
- Conditions: a tool absent from the model's training data gets its own agent: "As the Architector library is likely
  not part of the training corpus of the LLMs, we developed a metal complex generation agent to call Architector's
  functions appropriately" (lines 420 to 423).
- Cannot do: none stated.
- Depends on: P05-1, P05-3.
- Place: lines 178 to 193; Figure 3 caption lines 209 to 215; lines 419 to 423.

## P05-5. In-situ error recovery through the hierarchy: generate, submit, read the error, correct, retry (X-067 ai-el-agente)
- What it is: when an input file is non-executable or invalid, the agent "can detect and correct non-executable or
  invalid job configurations by routing feedback through the agent hierarchy and retrying job submission". Output
  faults (imaginary frequencies) are diagnosed and the structure displaced along the modes and re-optimised. The
  paper calls this "the network's internal critic mechanism, enabled by its hierarchical design".
- Law: "Consistent with the generate-then-verify paradigm ... syntax or configuration errors can be corrected with
  ORCA's error feedback after job submission, allowing dynamic error recovery and exception handling" (lines 719 to
  721).
- Sizes: imaginary frequencies eliminated "up to a threshold of 15 cm-1" (lines 428 to 429); two cases of imaginary
  frequencies re-optimised in the lanthanoid study; five geometrical isomers generated and optimised (lines 423 to
  429).
- Conditions: observed cases: hallucinated non-existent ORCA keywords (DOSINGLET, DOTRIPLET, NROOTS_TRIPLET) removed
  or replaced after runtime errors (lines 351 to 355); a wrong XYZ input file in batch submission caused errors, and
  the agent "adapted its strategy by switching to a one-at-a-time submission strategy" (lines 355 to 359); a planar
  cyclobutane corrected to the puckered minimum (lines 363 to 367); SCF keyword misplacement and unsupported
  functional options corrected "through iterative refinement" (lines 424 to 426); energy convergence issues iterated
  (lines 369 to 371).
- Cannot do: a run omitted extraction of the dispersion-correction energies; "Data extraction failures ... will be
  corrected in future versions" (lines 429 to 431, 441 to 443). The recovery depends on the external program
  reporting the error.
- Depends on: P05-1, P05-6.
- Place: "Adaptive troubleshooting and error handling" lines 346 to 371; case study 2 lines 408 to 443; Methods
  lines 719 to 721.

## P05-6. Allowed-command lists and structured context files against hallucinated input (X-067 ai-el-agente)
- What it is: two steps of human teaching. First, experts taught standard procedures (optimise before energy
  differences; frequency after optimisation to confirm a minimum) by "augmenting each agent's semantic memory and
  initialization procedural context with curated domain knowledge and annotated examples". Second, "give the agent a
  list of allowed commands in the keyword line or each of the input file blocks of ORCA, so that it compares against
  the allowed list. This process is tedious, yet necessary to ensure that the agent does not hallucinate and generate
  incorrect input files." Each ORCA input block has a markdown context file of fixed structure (Introduction;
  Interaction with Upstream Agent; Mandatory Requirement; Key Parameters Table; Usage Notes; Exclusion Criteria;
  Final Considerations), used by keyword-line experts (runtype expert, configuration recommender) and "nine block
  experts managed by input file expert".
- Law: none stated beyond the quoted rule (lines 684 to 686).
- Sizes: nine block experts (line 693); seven sections per context file (lines 699 to 711). "Adapting the agentic
  system for this particular problem required vast expert-human time" (line 678), no figure given.
- Conditions: the fixed approach is in-context learning across hierarchical agents; the alternative named is
  fine-tuning a model to emit complete ORCA inputs in one pass (Jacobs and Pollice) (lines 694 to 696).
- Cannot do: none stated.
- Depends on: P05-3, P05-7.
- Place: Methods, "Human Teaching" lines 677 to 686; "Generation of Agent Context Files" lines 688 to 711.

## P05-7. Composing an artefact from sub-experts, including the parallel-resource choice (X-067 ai-el-agente)
- What it is: "Each input file is generated by the input file expert, who consults related experts to determine the
  partial contents of the input file." The %pal block expert "will evaluate the system size and number of cores
  available in the HPC Cluster to determine the optimal settings"; the input file expert assembles the parts and
  saves the file.
- Law: none stated.
- Sizes: in case study 1 the system "allocated 8, 16, and 24 cores to the gas-phase, CPCM, and explicit-CPCM hybrid
  models, respectively ... within the limits of a 48-core node" (lines 391 to 394); explicit solvation with 12 water
  molecules (line 386).
- Conditions: cores available on the cluster and system size are the inputs (lines 715 to 717).
- Cannot do: none stated.
- Depends on: P05-1, P05-6.
- Place: lines 713 to 718; lines 389 to 394.

## P05-8. Action trace exported as code, and consolidation of an agentic run into a fixed workflow (X-067 ai-el-agente)
- What it is: the system records its action trace in a session and exports it to a Jupyter notebook "where the tools
  invoked by the agents are converted into native Python functions"; users review the steps "to verify the
  correctness of the procedure" and "adapt these notebooks into standardized workflow pipelines for high-throughput
  virtual screening". The paper frames task execution as "a search over the space of potential computational
  workflows": once action sequences are consolidated "by removing the often present trial-and-error steps -- they
  can be reused as rigid workflows without agentic decision-making".
- Law: "El Agente Q's task execution can be viewed as a search over the space of potential computational workflows"
  (lines 456 to 457).
- Sizes: 64.5 actions and 103.9 agent interactions per exercise on average (lines 457 to 458).
- Conditions: the consolidation step (removing trial and error) is named, not described as automatic (lines 454 to
  456).
- Cannot do: none stated.
- Depends on: P05-5 (the trial-and-error steps to be removed).
- Place: lines 120 to 124, 172 to 176, 450 to 464, 490 to 492, 762 to 764.

## P05-9. Evaluation by repeated identical runs at two levels of guidance (X-067 ai-el-agente)
- What it is: six university exercises (organic and inorganic compounds, carbocation stability, ring strain, pKa,
  absorption spectra), each posed "as a chemical problem rather than a direct computational instruction"; two
  difficulty levels (level 1 guided: hints or fewer molecules; level 2 open-ended: concise prompt or "higher-volume
  tasks across numerous molecules", which "stress-test the network's coordination efficiency and long-term acting
  capability"); every exercise and level "repeated ten times with identical prompts to evaluate reliability". Basis
  set and functional fixed in the prompt "to allow for a consistent assessment". Strict rubric (Table S8). All runs
  "in fully autonomous mode, with only one input from the user".
- Law: "The success rate is defined as the percentage of successful runs out of these 10 trials" (line 289).
- Sizes: average success ">88.8% and >87.6% for first- and second-level difficulties" (line 291); abstract ">87%"
  (line 31). Table 2 (lines 304 to 344): 1 organic L1 3 SMILES 88 +/- 10%, L2 20 XYZ files 78 +/- 17%; 2 inorganic
  L1 3 SMILES 78 +/- 9%, L2 16 XYZ 84 +/- 7%; 3 carbocations L1 19 XYZ 83 +/- 18%, L2 18 SMILES 92 +/- 13%; 4 ring
  strain L1 2 SMILES as hint for eight more 94 +/- 7%, L2 77 +/- 11%; 5 pKa L1 90 +/- 16%, L2 95 +/- 16%; 6
  absorption L1 3 XYZ 100 +/- 0%, L2 3 XYZ 100 +/- 0%. Ring strain test set n = 3 to 8 (line 262).
- Conditions: the plus-minus is the standard deviation (lines 300 to 301); per-session scores in Table S3 (line 302).
- Cannot do: see P05-10 and P05-11 for the failure sources the paper names.
- Depends on: none.
- Place: "University-level exercises" and "Evaluation" lines 217 to 344.

## P05-10. Failure at width: reports missing in larger parallel batches of long calculations (X-067 ai-el-agente)
- What it is: the first named source of variability is "incomplete or missing final reports and/or property
  extractions during post-computation analysis, particularly for larger parallel batches of longer calculations".
  The calculations were done; a follow-up prompt produced the reports, so "the failure did not stem from an
  inability to perform the calculations"; the paper says the system "could benefit from an additional dedicated
  post-analysis module integrated into the existing hierarchy, and better output file parsing tools".
- Law: none stated.
- Sizes: exercise 1: none missing at level 1; "24.5% (49 out of 200) of the reports for second-level calculations
  were missing"; exercise 2 level 2: "1.3% (2 out of 160)", due to the XeF4 geometry; organic molecules "with most
  compounds containing about 20 atoms" ran "significantly longer" than the inorganic ones (lines 512 to 518).
  Omitting "one or two requested properties" in the report "was the primary factor contributing to the scores in
  Table 2" (lines 518 to 520).
- Conditions: appears with larger batches and longer runtimes (lines 511 to 518); "resolved by issuing a simple
  follow-up query prompt" (lines 521 to 522).
- Cannot do: as stated.
- Depends on: P05-1.
- Place: Limitations lines 508 to 524.

## P05-11. Unverified assumptions when information is incomplete, caught through the trace (X-067 ai-el-agente)
- What it is: "the model's tendency to make unverified assumptions if the provided information is incomplete".
  Cases: arbitrary scaling values applied to computed pKa; after a missing hydride calculation, the enthalpy
  approximated "as -0.5 Hartree based on the statistical mechanics of an ideal gas, instead of resubmitting the DFT
  calculation". "traceability and interpretability are preserved through our detailed action trace logs and
  conversation history that capture all model decisions, allowing users to catch these assumptions."
- Law: none stated.
- Sizes: -0.5 Hartree (line 530).
- Conditions: mitigations named, not tested: interactive clarification prompts, multimodal verification, prompting
  the agent "to refrain from making assumptions", RLHF (lines 534 to 538).
- Cannot do: the trace lets a human catch the assumption; the system itself is not said to catch it.
- Depends on: P05-8.
- Place: lines 525 to 538.

## P05-12. Orchestration safeguards: pre-condition checks, tuning of message passing (X-067 ai-el-agente)
- What it is: early coordination failures were met by manual design of the hierarchy. With lightweight LLMs "without
  specifying explicit constraints, the geometry optimization agent might proceed in the absence of a valid initial
  geometry". "Other failure modes, such as loss of details during message passing, also required further tuning".
  The paper concludes "the need for robust orchestration strategies, such as internal validation and pre-condition
  checks, to ensure reliable behaviour across models with varying capabilities", "critical for scaling under resource
  constraints, e.g., when one desires to employ lightweight LLMs"; proposed: the system learns safeguards "through its
  episodic memory" (not done).
- Law: none stated.
- Sizes: none stated.
- Conditions: cites a study of why multi-agent LLM systems fail (ref. 87, line 549).
- Cannot do: geometry generation from names or SMILES by OpenBabel or RDKit "do not always generate conformationally
  stable or chemically reasonable structures"; "inherent limitations of the current geometry generation tools rather
  than the agentic framework"; an interactive inspection step is proposed, "with a trade-off on the system's
  autonomy" (lines 539 to 547).
- Depends on: P05-1, P05-2.
- Place: lines 539 to 557.

## P05-13. Model per agent chosen by measured performance; coordination outside the agent library (X-067 ai-el-agente)
- What it is: single-agent orchestration (tool use, memory) through LangGraph v0.2.74 and LangChain v0.3.19; "The
  overarching multi-agent coordination, including task delegation, state sharing, and interaction logic, was
  implemented through custom logic external to LangGraph". The model for each agent (gpt-4.1-2025-04-14 or
  claude-3-7-sonnet-20250219) is listed in Table S1, "with model selection guided by empirical performance". The
  architecture is called "orthogonal" to model capability and inference-time reasoning frameworks: those improve
  "local decision-making ... at the node level", the hierarchy reduces "cognitive load at each expert node".
- Law: none stated.
- Sizes: two models (lines 664 to 665). "higher performance gains after switching from non-reasoning models to
  reasoning-capable models like Claude 3.7" (lines 501 to 502), no figure.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P05-1.
- Place: lines 496 to 505, 659 to 668.

## P05-14. The interface onto the agent network: addressing nodes, breakpoints, live graph (X-067 ai-el-agente)
- What it is: a chat GUI where users "send and receive messages from the nodes of the multi-agent system in
  real-time" through MongoDB; each response carries annotations (timestamps, reasoning, tools used). "Users can direct
  queries to specific agent nodes and filter responses to isolate interactions with particular nodes". Session
  management, export to Jupyter, "pausing and resuming conversations at breakpoints"; a graph view "displays active
  agents and the tools they are currently using"; a file browser over artefacts.
- Law: none stated.
- Sizes: none stated (versions only: Flask 3.1.0, Uvicorn 0.32.1, PyMongo 4.6.1, Pydantic 2.10.3, vis-network 9.1.2).
- Conditions: every benchmark exercise and case study "was invoked by only a single user query to the
  computational_chemist agent. The interactive chat was mainly used during system development for human teaching"
  (lines 766 to 768).
- Cannot do: none stated.
- Depends on: P05-8.
- Place: lines 750 to 776.

Lines 777 to 1813 (resource availability, acknowledgements, references [1] to [181]): read; no mechanism. The
references include workflow systems (AiiDA, Atomate, QMflows, BigChem/ChemCloud, refs 13 to 26) and SDL orchestration
(ChemOS, ChemOS 2.0, AlabOS, refs 172 to 177), named only.


## Supporting Information, lines 1814 to 5503 (tables S1 to S8 and the session transcripts of B.2 to B.5.1)

Extraction note: in the plain copy, Tables S1 (second page), S4, S5, S6 and S7 come through with columns out of line
(labels in one block, values in another). Where a figure below depends on that alignment it says so.

## P05-15. The agent and tool inventory, with the model per agent and the parallel leaf tools (X-067 ai-el-agente)
- What it is: Table S1 lists the agents with role and model; Table S2 the tools. The top agent "Plans high-level
  actions such as delegating tasks for geometry generation, geometry optimization, doing certain calculations to get
  specific properties, and post-processing. It lists the work plan in step format first before carrying it out"
  (lines 1856 to 1860). Leaf agents that act on many items at once: submit_slurm_job "needs to know the job/folder
  name(s); allows parallelization if multiple jobs are provided" (lines 1951 to 1953); remove_imaginary_frequency
  removes imaginary frequencies "by perturbing the existing geometry and resubmitting the job; supports the removal
  of imaginary frequencies across multiple systems in parallel" (lines 1955 to 1958). geometry_optimization is "Used
  only when an initial geometry is already available" (lines 1865 to 1867), a written pre-condition. metal complex
  generation states the inputs "the user must specify" (lines 1873 to 1878). The agent named global_memory_expert
  sets ORCA's memory allocation ("MaxCore ... to optimize performance and avoid exceeding system limits", lines 1936
  to 1938); it is not the shared global memory of P05-2, which is written by the tool update_global_memory (line
  2014).
- Law: none stated.
- Sizes: 23 agent labels in Table S1 (lines 1856 to 1958); by the model column, 9 on claude-3-7-sonnet-latest
  (computational_chemist, geometry_generation, geometry_optimization, metal_complex_geometry_generation,
  perform_dft_calculation, cis_tddft_block_expert, run_orca, submit_slurm_job, remove_imaginary_frequency) and 14 on
  gpt-4.1-2025-04-14 (the visualisation agent, the input file service, the keyword and block experts, the geometry
  line, the OS and files agent) (count made here from the table; the second page's labels and descriptions are
  extracted out of line, lines 1916 to 1958, matched in order). 18 tools in Table S2 (lines 1963 to 2014).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P05-3, P05-4, P05-13.
- Place: SI section A, Tables S1 and S2, lines 1849 to 2014.

## P05-16. Counting the work as commanding, reporting and acting; interactions do not predict success (X-067 ai-el-agente)
- What it is: every session is counted in three kinds of event: "Commanding refers to high-level agents delegating
  tasks to lower-level agents. Reporting denotes instances where lower-level agents report execution results back to
  higher-level agents. Acting corresponds to tool-calling actions performed by agents" (lines 2051 to 2052). Per
  session ratios (Table S4) and per question type and level averages (Table S5). Figure S1 plots success of all 120
  runs against total interactions and total tokens.
- Law: Figure S1 caption: "For the tasks we consider, total interactions and total tokens are uncorrelated with
  success rate (r = 0.05, -0.08), suggesting that the performance of El Agente remains resilient as task depth grows"
  (lines 2338 to 2339).
- Sizes: Table S5 (lines 2324 to 2337, values matched to the row labels in order), average reporting / commanding /
  acting / total interactions: organic L1 36.7 / 33.9 / 42.5 / 113.1 +/- 38.4; organic L2 60.4 / 55.8 / 86.3 / 202.5
  +/- 79.6; inorganic L1 46.7 / 45.7 / 62.0 / 154.4; inorganic L2 58.2 / 56.5 / 116.4 / 231.1; carbocations L1 80.9 /
  71.4 / 69.3 / 221.6; carbocations L2 92.1 / 81.2 / 105.7 / 279.0; ring strain L1 44.5 / 36.6 / 56.1 / 137.2; L2
  44.1 / 36.3 / 50.4 / 130.8; pKa L1 45.1 / 41.6 / 38.5 / 125.2; L2 37.6 / 35.2 / 53.3 / 126.1; absorption L1 48.6 /
  47.8 / 41.3 / 137.7; L2 55.4 / 54.6 / 52.5 / 162.5. Arithmetic done here: the mean of the twelve "acting" averages
  is 64.5 and the mean of reporting plus commanding is 103.9, which are the main text's "64.5 actions and 103.9 agent
  interactions" (line 457); the mean total is 168.4. Table S4 per-session ratios (lines 2054 to 2319): reporting
  about 18% to 39%, commanding about 17% to 38%, acting about 23% to 64% of total actions; per-session totals as printed from 55
  to 393 actions. 120 runs = 6 exercises x 2 levels x 10 (line 2338).
- Conditions: the raw counts of Table S4 are extracted out of line with the session names; only the ratio columns
  read row by row.
- Cannot do: the correlation is for "the tasks we consider" (line 2338).
- Depends on: P05-1, P05-9.
- Place: SI B.1, Tables S4 and S5, Figure S1 caption, lines 2051 to 2339.

## P05-17. What a run costs: tokens, money and wall time per session (X-067 ai-el-agente)
- What it is: Table S6 gives, per run, "Total Cost (USD)", "Total Tokens" and "Elapsed Time (s)".
- Law: none stated.
- Sizes: over the table's values, total tokens from 198,597 to 9,638,387 per run; elapsed time from 520.85 s to
  6500.26 s; cost from 0.624 to 24.189 USD (lines 2347 to 2488). The run the main text cites,
  RelativeStabilitiesOfCarbocations_level2_1, reads 9.805 USD, 3,250,167 tokens, 2878.35 s (line 2409), the "3.2
  million total tokens" of line 477. Level 2 organic runs reach the highest token counts (for example 9,638,387 and
  7,347,789, lines 2364 and 2367); pKa and absorption runs mostly lie between about 0.2 and 1.5 million.
- Conditions: the row labels of Table S6 are extracted out of line with the values at page starts (lines 2357 to
  2364, 2392 to 2398, 2428 to 2436, 2464 to 2471), so per-run assignment is exact only where label and values share a
  line.
- Cannot do: none stated.
- Depends on: P05-16.
- Place: SI B.1, Table S6, lines 2343 to 2490.

## P05-18. Per-agent context at the end of a session, and the File I/O agent's forgetting (X-067 ai-el-agente)
- What it is: Table S7 gives the final context length of each agent in one carbocations level 2 session ("the total
  count of tokens, including system prompts, user messages, assistant replies, and any intermediate tool outputs
  loaded into the model's context window after the final response"). "The File I/O Agent has a forgetting mechanism
  where its context is deleted every time it finishes a subtask, so its final context length is reported for each
  usage."
- Law: the forgetting rule as quoted (lines 2493 to 2494).
- Sizes: Computational Chemistry Agent 19,855 (line 2498). The 21 values printed (lines 2498 to 2522) sum to 204,789
  (sum made here), the main text's total (line 478). The largest single value printed is 30,588; the File I/O Agent
  appears seven times in the agent column (several File I/O instances, one per usage). Other values are not matched
  to agents here because the extraction puts four values below the agent list and leaves some agent rows blank
  (lines 2501, 2505, 2510, 2513).
- Conditions: one session only (line 2491).
- Cannot do: none stated.
- Depends on: P05-1, P05-2.
- Place: SI B.1, Table S7, lines 2491 to 2522.

## P05-19. Scoring by a weighted rubric marked by human experts (X-067 ai-el-agente)
- What it is: "Human experts executed the marking according to the rubric defined in Table S8" (line 2022). Each
  question type splits success into weighted criteria: correctness of the input file (level of theory, keywords,
  charge, multiplicity), convergence (SCF, optimisation, no imaginary frequency), report generation, extraction and
  documentation of all values with the image, generation of XYZ from SMILES; for computed quantities, tolerance
  bands.
- Law: example criterion "Correct G (within 0.5% for full marks, within 1% for half marks)" (line 2557).
- Sizes: organic and inorganic: five criteria at 20% (level 1 with SMILES) or four at 25% (lines 2530 to 2547);
  carbocations: ten criteria at 10% (lines 2548 to 2557); ring strain criteria at 10% including "Performs just the
  right number of calculations (no strange single point)" and "Consistent level of theory used" (lines 2562 to 2571);
  pKa level 2: "Calibrated proton solvation energy using linear regression or averaging" and "Computed reasonable
  value for pKa (around -3 to 3)" at 40% each (lines 2579 to 2580). Other weights as printed (33, 25, 20) are out of
  line with their criteria in the extraction (lines 2572 to 2583).
- Conditions: the same rubric for all ten repeats; the main text calls the criteria "strict" (line 520).
- Cannot do: none stated.
- Depends on: P05-9.
- Place: SI B.1, Table S8, lines 2525 to 2583.

## P05-20. The top agent's working pattern as the transcripts show it (X-067 ai-el-agente)
- What it is: in the seven transcripts read (organic L1 session 1 and L2 session 3, inorganic L1 session 7 and L2
  session 4, carbocations L1 iteration 9 and L2 iteration 10, ring strain L1 iteration 2), the computational chemist
  (a) states a numbered plan first (lines 4908 to 4915, 5071 to 5079, 5312 to 5320); (b) delegates each phase with a
  free-text "message2agent" that carries every parameter explicitly: method, basis set, charge and multiplicity per
  item, file names and folders (lines 2651 to 2655, 3859 to 3879, 4113 to 4132); (c) sends a whole batch of
  independent items in one delegation, "Optimize all the following molecules in parallel" (20 molecules, lines 2893
  to 2918; 16 molecules, lines 4113 to 4132); (d) then makes the reports one item at a time, three calls per item
  (extract properties through the file agent, visualise, write the report with the Python tool), as the user's query
  asks ("one at a time", line 2590). In one session it switched to "a Python script that will handle this process
  efficiently" for "the remaining 15 molecules" (lines 3180 to 3188) and then went back to one by one (lines 3344 to
  3345). (e) In the ring strain session it first writes the task and the full list of required molecules to the
  shared memory with update_global_memory (lines 5325 to 5333) and hands the arithmetic, with all extracted
  energies, to a post_analysis_expert (lines 5389 to 5410), an agent not listed in Table S1. (f) Lower levels report
  which output is final after a retry, and the top agent directs extraction from it: "use the data from the final
  optimized structures that have no imaginary frequencies (the _attempt1 files)" (lines 4982 to 4984); "For molecules
  that went through imaginary frequency removal (propene, ethylcation, propylcation), use the values from the
  _distorted.out files" (lines 5198 to 5200); "the distorted geometry optimization results since that's the final
  corrected structure" (lines 3092 to 3094).
- Law: none stated.
- Sizes: 3 molecules (L1) and 20 molecules (L2) organic; 3 and 16 inorganic; 9 R-H, 9 R+ and 1 hydride for the
  carbocations (lines 5240 to 5244); 10 molecules for ring strain (line 5363). The same exercise at levels 1 and 2
  gives slightly different results in different sessions, for example 2-methylpropane 270.17 against 270.39 kcal/mol
  (lines 5039 and 5268).
- Conditions: the level 1 and 2 inorganic queries open with "Plan and act directly. Do not ask for my confirmation
  this time" (lines 3800, 4055). The transcripts omit the code of the Python calls ("code: omitted for brevity").
- Cannot do: the transcripts show only the top agent's turns, not the lower agents' (each block is headed
  "computational_chemist").
- Depends on: P05-1, P05-2, P05-5, P05-15.
- Place: SI B.2.1 to B.5.1, lines 2584 to 5503.

## P05-21. Retry by other means on a failing leaf step, ending in a substitute output (X-067 ai-el-agente)
- What it is: in the inorganic level 2 session, visualising xenon tetrafluoride failed; the top agent tried again
  four ways ("Let me try to visualize ... using a different approach": check and fix the xyz file, visualise again,
  "a simple representation ... using a text-based approach or any other method that works", then two Python calls)
  and closed with the report "except for xenon tetrafluoride, where a description was provided instead". The same
  session ends with a question to the user, "Would you like me to provide any specific additional analysis", in a
  run with a single user query.
- Law: none stated.
- Sizes: five further attempts after the first (lines 4797 to 4857).
- Conditions: the main text attributes the two missing of 160 level 2 inorganic reports to "issues encountered while
  optimizing the XeF4 geometry" (lines 515 to 516).
- Cannot do: the failure is reported in the summary; the summary also says all 16 were optimised "as confirmed by
  frequency analysis showing no imaginary frequencies" (lines 4880 to 4881).
- Depends on: P05-5, P05-20.
- Place: SI B.3.2, lines 4786 to 4885.

Part 1 ends at line 5503 of the plain copy, inside SI B.5.1 (ring strain level 1, the report's Conclusion), the last
line read being: "the lowest strain energy, confirming its special stability observed experimentally. The trend of
ring". Reader P06 continues from line 5504.

Entries written: 21 (P05-1 to P05-21). Table row: X-067, ai-el-agente, 11007 lines, read 1 to 5503, 21 entries.
