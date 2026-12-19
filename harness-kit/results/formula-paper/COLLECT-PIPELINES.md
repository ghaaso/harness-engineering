# Collected: published coding pipelines of this kind, long jobs, studies of code changes, venues (stage A, part 2)

Collected 2026-12-11. Page numbers are PDF page indices of the fetched file (page 1 = first page of the PDF). The figures are
quoted as the text extraction shows them; where a table came out garbled, that is said. Nothing here was read in full by the
collector: for each paper, the abstract and the passages located by search words were read. The Opus analyst reads the closest ones in full.

Root of the texts: `C:/Users/User/Documents/projects/research-runs/formula-paper-2026-12-11/pipelines/<name>/paper.pdf` and `paper.txt`.

## 1. Download list (source URL, size in bytes, text path under the root)

| name | source URL | bytes | text |
|---|---|---|---|
| squidagent | https://arxiv.org/pdf/2610.08647 | 847478 | squidagent/paper.txt |
| parallel-subagents-repo | https://arxiv.org/pdf/2611.33893 | 1247690 | parallel-subagents-repo/paper.txt |
| dynamic-concurrency | https://arxiv.org/pdf/2610.10263 | 1044551 | dynamic-concurrency/paper.txt |
| caid-2603 | https://arxiv.org/pdf/2603.21489 | 3324961 | caid-2603/paper.txt |
| arxiv-2606-00953 (Co-Coder) | https://arxiv.org/pdf/2606.00953 | 637075 | arxiv-2606-00953/paper.txt |
| arxiv-2510-18893 (CodeCRDT) | https://arxiv.org/pdf/2510.18893 | 1022649 | arxiv-2510-18893/paper.txt |
| opt-sequential-parallel | https://arxiv.org/pdf/2507.08944 | 740531 | opt-sequential-parallel/paper.txt |
| cooperbench-2601.13295 | https://arxiv.org/pdf/2601.13295 | 4727424 | cooperbench-2601.13295/paper.txt |
| codeplan | https://arxiv.org/pdf/2309.12499 | 2177115 | codeplan/paper.txt |
| google-migrations-2025 | https://arxiv.org/pdf/2504.09691 | 1352068 | google-migrations-2025/paper.txt |
| google-migrations-2024 | https://arxiv.org/pdf/2501.06972 | 1505561 | google-migrations-2024/paper.txt |
| metr-long-tasks | https://arxiv.org/pdf/2503.14499 | 6195770 | metr-long-tasks/paper.txt |
| swe-bench | https://arxiv.org/pdf/2310.06770 | 4533722 | swe-bench/paper.txt |
| swe-gpu-bench | https://arxiv.org/pdf/2611.41278 | 782043 | swe-gpu-bench/paper.txt |
| herzig-tangled | https://www.st.cs.uni-saarland.de/publications/files/herzig-msr-2013.pdf | 1636170 | herzig-tangled/paper.txt |
| tangling-finegrained | https://arxiv.org/pdf/2011.06244 | 898845 | tangling-finegrained/paper.txt |
| commit-size-dist | https://arxiv.org/pdf/1408.4644 | 1315936 | commit-size-dist/paper.txt |
| change-coupling-gerosa | https://www.ime.usp.br/~gerosa/papers/changecoupling.pdf | 1083815 | change-coupling-gerosa/paper.txt |

18 papers fetched (the size is that of the file downloaded; no separate HEAD request was made). Folder `commit-size-large/` was made and is empty. Conference pages
(HTML, used for section 6) were saved in the scratchpad only, not in the root.

Note on dates: the 2610/2611-numbered papers are preprints dated October and November 2026 in their own headers. Their venue is
as stated on the page; none of them states acceptance except SquidAgent (NeurIPS 2026 footer, p3 of the text).

## 2. Pipelines, closest first

Closeness: 3 = a plan first, many requests side by side, against one agent on wall-clock time; 2 = two of the three; 1 = one.
A reported gain is not a reason for the rank.

**P1. SquidAgent: Parallelize Wisely, Coordinate Efficiently.** Lin, Ye, Yao, Fang, Han, Liu. Footer "40th Conference on Neural Information Processing Systems
(NeurIPS 2026)"; arXiv 2610.08647, 6 Oct 2026. https://arxiv.org/abs/2610.08647
- Does: one planning step estimates token budgets per subtask in a task DAG; a deterministic scheduler decides per layer whether to parallelize
  (rule: critical-path cost plus re-exploration plus alignment cost below serial cost, p1); workers are forked from the orchestrator's session; a
  pre-generated shared convention block replaces after-the-fact reconciliation. A plan first: yes. Side by side: yes. Checks: a rubric scored by a model (quality table, p8); no build-and-test gate seen.
- Reports: "2.2x mean throughput improvement and a 2.6x mean wall-time speedup over Claude Code" (p1), "across all nine evaluation tasks" (p3). It states that
  existing parallel systems "often run slower than a single-agent baseline" (p1). Throughput is a deliverable-count rate divided by wall time (p8, Table 1:
  SquidAgent 38.1 vs Claude Code 17.2 overall).
- Jobs: nine designed tasks, "Heavy tasks contain 8-27 files with 300-900 lines per file", "Medium tasks 6-10 files with 150-600 lines per file" (p8): a game, a shop
  app, a compression toolkit, slide decks, documentation. Not real repository changes; tasks are generated artefacts from scratch. Absolute wall times and the
  number of runs per task: not located in the passages read (appendix has "three planning runs" for one sensitivity table, p26).
- Wall-clock reported: yes (ratio; absolute times to be checked by the analyst). Closeness 3. Caveat for the owner's size test: tasks are small by his standard (a person's hour or less is likely; not stated).

**P2. When Parallelism Pays Off: Cohesion-Aware Task Partitioning for Multi-Agent Coding (Co-Coder).** Yang, Nie, Chandra, Gannutin, Lin, Chaudhuri. arXiv 2606.00953,
31 May 2026, marked "Preprint"; a NeurIPS 2026 virtual-site poster page for the title appeared in search (https://neurips.cc/virtual/2026/poster/148594; not checked). https://arxiv.org/abs/2606.00953
- Does: builds a dependency graph by static analysis, isolates hub files, partitions by community detection, runs the partition with a dependency-aware scheduler.
  Formalises orchestration as graph partitioning with a communication-to-computation trade-off (p1-2). Plan first: yes (graph and partition). Side by side: yes.
- Reports: "Across 28 real-world tasks on DevEval and CodeProjectEval ... lifting pass rate by up to 14.0%, achieving up to a 2.10x wall-clock speedup, and reducing API cost
  by up to 35%, with the largest gains on the most dependency-dense projects" (abstract p1); a 1.81x speedup with pass rate 56.8% to 68.1% is quoted at p2 for one setting.
  It says Claude Code with Agent Teams "achieves the fastest wall-clock time but falls below the sequential" pass rate (p2). Baselines: sequential, file-based parallel, Claude Code with Agent Teams.
- Jobs: 28 repository-level project tasks from two benchmarks; file counts and hours not extracted. Runs per task: not located.
- Wall-clock reported: yes. Closeness 3. The only one found that gives a dependency-graph law (coupling raises cost) for the same kind of pipeline: relevant to the "law for a kind".

**P3. Effective Strategies for Asynchronous Software Engineering Agents (CAID).** Geng, Neubig (Carnegie Mellon). arXiv 2603.21489 v2, 8 Jul 2026. https://arxiv.org/abs/2603.21489
- Does: a manager builds a dependency-aware plan, engineers run concurrently in isolated git worktrees, each self-verifies with tests and commits, the manager merges
  with test gating and reassigns; a final review (p1, Figure 1). 2 engineers on PaperBench, 4 on Commit0 (text lines 232-235).
- Reports (Table 2, text-extraction garbled; reading checked against the sentence "Claude 4.5 improves from 53.1% to 59.1%"): Claude Sonnet 4.5 on PaperBench single agent 57.2 score / 1803.5 runtime / 3.3 cost,
  CAID 63.3 / 2080.4 / 6.5; on Commit0-Lite single 53.1 / 692.6 / 1.9, CAID 59.1 / 1583.2 / 8.1 (runtime unit assumed seconds; not stated in the lines read). So on this table the multi-agent run is
  slower in wall-clock and dearer, and the gain is in accuracy. The paper's own claim is accuracy: "25.6% absolute on paper reproduction tasks (PaperBench) and 14.7% on Python library development tasks (Commit0)" (abstract p1).
- Jobs: Commit0-Lite (libraries from scratch, e.g. tinydb, minitorch, jinja) and PaperBench; hours or lines per task not extracted. Runs: one-sided t-tests in Appendix C; counts not located.
- Wall-clock reported: yes, and it does not favour the multi-agent run. Closeness 3. Directly the failure case the formula has to predict.

**P4. When Sub-Agents Work in Parallel: Promises and Pitfalls of Dynamic Concurrency in Long-Horizon Coding Tasks.** Li, Li, Jiang, Lou. arXiv 2610.10263, 7 Oct 2026 (ACM format, venue not stated). https://arxiv.org/abs/2610.10263
- A measurement of native sub-agents (Codex, Claude Code, Kimi Code), concurrency on versus off, not a new pipeline. Main agent decides whether to spawn sub-agents.
- Reports: 354 tasks, 2,124 executions, "$20,780.02" (p6). "Mean runtime increases for all three agents overall and in 14 of the 15 agent-benchmark combinations ... Claude Code takes 27.8 minutes per SWE-bench Verified task under
  concurrency, compared with 17.5 minutes under sequential execution" (p9). Token use "1.41-3.31 times" sequential (abstract). Of 366 cases solved in both modes, concurrent was faster in 102 (27.9%), and at least 20% faster in 46 (12.6%) (p10).
  "Dynamic concurrency benefits most on long-horizon tasks" (abstract); gains in test pass grow with expected implementation size (Finding 1, p9).
- Jobs: RepoZero, ProgramBench, NL2Repo, LoopsBench (long) plus SWE-bench Verified (short); sampled 25% / 20%; ground-truth sizes up to a mean of 26.8K lines for LoopsBench (p6, Figure 3). One run per cell as the cell count (354 x 3 x 2) shows.
- Wall-clock reported: yes. Closeness 2 (no plan-first pipeline of ours kind; but the best large measurement of side-by-side against one agent on wall-clock, with long jobs).

**P5. When Are Parallel Subagents Effective for Coding? An Empirical Study on Repository Construction.** Lyu, Yin, Zhang (UIUC). arXiv 2611.33893, 25 Nov 2026. https://arxiv.org/abs/2611.33893
- Single coding agent versus a main agent delegating to parallel subagents on NL2Repo and ProgramBench repository construction.
- Reports: on random tasks "1 to 5 percentage points" more hidden tests passed "at up to 3.8 times the cost" (abstract p1); cost 2.6 to 3.8 times (p3); at equal time the multi-agent setup is ahead, at equal cost the single agent is higher except in extended runs of up to 20 hours of agent time where Multi overtakes late (p3). Multi-agent code is more modular.
- Wall-clock as a stated headline figure: not located (time-budget framing, "equal time" comparisons). Closeness 2. Notable for jobs up to 20 hours of agent time.

**P6. CodeCRDT: Observation-Driven Coordination for Multi-Agent LLM Code Generation.** Pugachev. arXiv 2510.18893, 18 Oct 2025. https://arxiv.org/abs/2510.18893
- Agents coordinate through a shared state with conflict-free replicated data types, no message passing.
- Reports: "600 trials (6 tasks, 50 runs per mode) using Claude Sonnet 4.5 ... up to 21.1% speedup on some tasks but incurs up to 39.4% slowdown on others (p<0.001)"; slowdowns tied to code volume inflation (82-189% for complex tasks) (abstract p1). Wall-clock: yes, with run counts. Plan first: no. Closeness 2.

**P7. CooperBench: Why Coding Agents Cannot Be Your Teammates Yet.** Khatua et al. (Stanford, SAP Labs US). arXiv 2601.13295 v2, 26 Jan 2026. https://arxiv.org/abs/2601.13295
- Benchmark of over 600 collaborative tasks over 12 libraries in 4 languages; two agents each get a feature in the same repository. "agents achieve on average 30% lower success rates when working together compared to performing both tasks individually" (p1). No wall-clock. No plan. Closeness 1 (evidence on coupling cost between parallel writers).

**P8. Migrating Code At Scale With LLMs At Google.** arXiv 2504.09691, April 2025 (venue per search: not confirmed). https://arxiv.org/abs/2504.09691
- A real, large migration: a discovery step finds locations (with dependency analysis), an LLM edits, validation by builds and tests, humans review. Not parallel agents; the unit of work is many file edits.
- Reports: "twelve months", 39 migrations, 595 code changes, 93,574 edits, "estimated a 50% reduction on the total time spent on the migration" (abstract p1, developer-estimated, with 3 developers). Time is a developer estimate, not measured wall-clock against an agent. Closeness 1; the best real-jobs size evidence.

**P9. How is Google using AI for internal code migrations?** arXiv 2501.06972, Jan 2025. https://arxiv.org/abs/2501.06972
- Experience report of migrations (IDs of Google Ads: "thousands of files", p4); success defined as AI saving at least 50% of time (p3-4). Closeness 1.

**P10. CodePlan: Repository-level Coding using LLMs and Planning.** Bairi et al., arXiv 2309.12499 (published at FSE 2024 per the search result summary; not confirmed from the page). https://arxiv.org/abs/2309.12499
- Plan graph (DAG) plus incremental dependency analysis and change may-impact analysis; each edit is one LLM call with context; an external check (build) returns errors that seed the next round. Sequential in the text read; no wall-clock against an agent located.
- Jobs: "inter-dependent changes to many files (between 2-97 files)" (abstract p1); Table 2 (p14): files in repository 91 to 168 for the C# set, "Number of files changed" 47 and 97 for the two internal repositories, 21, 2, 23 for the others. Closeness 1 (plan first and a check loop; nothing side by side, no wall-clock).

**P11. Optimizing Sequential Multi-Step Tasks with Parallel LLM Agents.** Zhang, Zhu, Bansal, Fourney, Mozannar, Gerrits (Microsoft). arXiv 2507.08944, 11 Jul 2025. https://arxiv.org/abs/2507.08944
- Runs several agent teams concurrently on the same task. Search summary states "up to 2.2x speedup"; not confirmed from the text. General multi-step tasks, not repository coding. Closeness 1.

**Catalogued without fetching (named inside fetched papers; their details not checked):** MetaGPT (role-based workflow), AFlow (workflow search), Flow (git-based orchestration with parallel workers in isolated worktrees), MacNet (DAG of agents), AgentConductor, SeqCV (sequential with cross-model verification): these are the baselines SquidAgent compares with (p8). Also named in other places but not searched here: ChatDev, Agentless, Self-organized agents, LLMCompiler. A blog experiment from search results (single agent about 30 minutes, orchestrator 16 minutes) is a blog, not catalogued as a source.

## 3. Long jobs

- **METR, Measuring AI Ability to Complete Long Software Tasks** (arXiv 2503.14499; NeurIPS 2025 per the search result). Time horizon = human task length an AI completes at 50% success. Task suites: a subset of HCAST (97 software tasks, "ranging from 1 minute to 30 hours", p4), RE-Bench (7 tasks, "all eight hours long", p4), plus 66 novel short tasks; human baselines totalling 2,529 hours (p4); "standalone economically relevant projects take around one hour; by eight hours tasks ..." (p4). Examples with their human times: "munge data 56 minutes", "cuda backtesting 8 hours" (p4). Horizon doubling "approximately every seven months" (abstract p1). Gives the human-hour scale of jobs; does not give agent wall-clock or parallel splits.
- **Dynamic concurrency study (P4)**: long-horizon benchmarks sized by reference output, up to a mean of 26.8K lines (LoopsBench), versus short SWE-bench Verified tasks (p6, Figure 3); an agent task of 17.5 minutes on SWE-bench Verified for Claude Code (p9). Gains grow with size.
- **Parallel subagents study (P5)**: runs "until a large time budget runs out", up to 20 hours of agent time (p3). Current agents "rarely complete such tasks" (p2).
- **SquidAgent (P1)**: task sizes in files and lines (section P1), no hours.
- Not located: a published measure that maps a job's human hours to how many files it touches and how much of it is independent. That link is what the formula needs.

## 4. Code changes

- **SWE-bench** (arXiv 2310.06770): per task average "1.7 files, 3.0 functions, and 32.8 lines (added or removed)" (p3); maxima 31 files and 5,888 lines (p4). Means; micro-averaged.
- **SWE-GPU-Bench** (arXiv 2611.41278): "the median gold patch changes 80 lines in 3 files, while the largest gold patches reach 3,227 lines and 62 files" (p15, Table 6 with P25 to P99). A GPU-software benchmark, so not transferable.
- **Herzig and Zeller, The Impact of Tangled Code Changes** (MSR 2013): "more than 7,000 change sets" classified manually in five open-source projects; "up to 15% of all bug fixing change sets" are tangled; "on average at least 16.6% of all source files" are wrongly linked to bug reports (abstract p1). It says that tangling makes "all changes to all modules appear related", the link to co-change noise.
- **Fine-grained data set and analysis of tangling in bug fixing commits** (arXiv 2011.06244; EMSE 2021 per search result): "between 17% and 32% of all changes in bug fixing commits" are tangled, rising to "66% to 87%" when only production-code files are considered; about 11% of lines hard to label (abstract p5). Kirinuki et al. (as cited): tangled changes are mostly logging, precondition checks, refactorings (p6).
- **Developer Belief vs. Reality: The Case of the Commit Size Distribution** (arXiv 1408.4644): commit sizes in source lines, large sample of open source and SAP closed-source projects; "1-3 lines of code are the most common commit size" (abstract p1), size distribution strictly falling (p?, text line 219). The 90th percentile values were not extracted.
- **Oliva and Gerosa, Change Coupling between Software Artifacts** (book chapter): method and survey of why artifacts co-change, how transactions (commits) define coupling. Survey chapter, no single figure taken; the search summary added that a method-level study found coupling is rarely found when 20 or more methods co-change in one commit (second-hand, not checked in the chapter).
- **CodePlan Table 2 (p14)**: the changed-file counts for migrations (2 to 97 files).
- **CooperBench (P7)**: when two features touch the same repository, success falls on average by 30% (p1): a measure of how coupling hurts parallel writers.
- Read from search results only, not fetched: median 20 changed lines per pull request (a multi-language study, arXiv 2203.05045); median 2 files per pull request across eras in a 33,228-pull-request vLLM and SGLang study (arXiv 2608.13884); SWE-bench Lite filter rules (one file, at most 3 hunks). Not checked against the texts.
- What these say together: typical changes are small (1.7 files mean for SWE-bench, median 2 to 3 files elsewhere), with a long tail (31 to 62 files; migrations 2 to 97 files, and thousands of files in a Google migration); 15% to 32% of bug-fix commits mix concerns. Dependence between places is studied as co-change (commits as transactions) and, in the pipeline papers, as a dependency graph (P2, P3). Not located: a distribution of how many mutually independent groups a large change splits into.

## 5. Next paper dates and venues (as the venues' own pages state them, read 2026-12-11)

| venue | next deadline after 11 Dec 2026 | page limit | artifact | pipelines of this kind accepted (named) |
|---|---|---|---|---|
| ISSTA 2027 (Singapore, 7-10 Sep 2027) | abstract 8 Jan 2027, full paper 11 Jan 2027 (home page https://conf.researchr.org/home/issta-2027; a third-party site agreed on 11 Jan, others gave 8 Jan) | not located | not located | none located |
| ASE 2027 (El Paso, 24-28 Oct 2027) | research papers 10 Mar 2027 (https://conf.researchr.org/dates/ase-2027); the 2027 call text is not yet posted | ASE 2026 call: 10 pages plus 2 for references; artifact link or explanation; mandatory data availability statement (https://conf.researchr.org/track/ase-2026/ase-2026-research-track) | as for 2026 | none located |
| FSE 2027 (Shenzhen, 12-16 Jul 2027) | research papers closed (extended to 3 Oct 2026); FSE 2027 industry papers 23 Jan 2027, education 29 Jan 2027 (via search; not read from the page); FSE 2028 call not posted. Last edition's page: https://conf.researchr.org/track/fse-2027/fse-2027-papers | 18 pages text and figures plus 4 references (same page) | data-availability section | none located |
| ICSE 2027 (Dublin, 25 Apr - 1 May 2027) | research track closed (submission 30 Jun 2026, notification 20 Oct 2026); ICSE 2028 call not posted. Page: https://conf.researchr.org/track/icse-2027/icse-2027-research-track. Artifact evaluation registration 22 Jan 2027, submission 29 Jan 2027 (via search) | 10 pages plus 2 for references | artifact made available to the committee or explained | none located |
| MSR 2027 (Dublin, 26-27 Apr 2027) | technical papers closed (23 Oct 2026); MSR 2028 not posted. https://conf.researchr.org/dates/msr-2027 | not located | not located | none located |
| ICML 2027 (Rio de Janeiro, 31 Jul - 6 Aug 2027) | abstract 14 Jan 2027, full paper 22 Jan 2027 (https://icml.cc/Conferences/2027/CallForPapers, via search) | not located | not located | NeurIPS 2026, not ICML, hosted SquidAgent and apparently Co-Coder (from the page footer and a poster page) |
| COLM 2027 | not posted; last edition abstracts 26 Mar 2026, papers 31 Mar 2026 (search result) | not located | not located | none located |
| TOSEM, TSE, EMSE | rolling; calls not read | not located | not located | the tangling study in section 4 appeared in EMSE (search result) |

Pipelines of this kind seen in venues, from what was read: SquidAgent (NeurIPS 2026 footer). CodePlan at FSE 2024 and the Google migration reports at industry tracks are from the search result and memory, not confirmed on the venue's page. None of the 2027 pages was searched for its list of accepted papers.

## 6. Searches run (the words) and what was not located

1. multi-agent LLM parallel coding agents planner workers repository wall-clock time speedup versus single agent
2. LLM large-scale automated code migration industrial experience files changed arXiv
3. empirical study tangled code changes commit size distribution files lines large commits co-change
4. measuring AI ability to complete long tasks time horizon software tasks human hours
5. repository-level code editing planning dependency graph LLM multi-file changes
6. parallel subagents coding agents long-horizon tasks hours build library from scratch multi-agent versus single agent benchmark
7. SWE-bench gold patch size files lines hunks distribution; commit size pull request size empirical study median files changed
8. ICSE 2027 call for papers research track deadline page limit artifact
9. FSE 2027 research papers call for papers submission deadline page limit
10. ASE 2027 call for papers research track submission deadline
11. ISSTA 2027 call for papers deadlines; MSR 2027 technical papers deadline
12. ICML 2027 call for papers submission deadline; COLM 2027 deadline
13. empirical study logical coupling co-change files per commit mining version history change impact how many files modified together

Not located or not done:
- Absolute wall-clock numbers and number of runs per task for SquidAgent and Co-Coder (not in the passages read).
- Any pipeline report that measures jobs of an hour or more of a single plain session, with wall-clock, against one agent and with a plan-first parallel pipeline of our kind. The closest long-job measures are P4 and P5 and they are native sub-agents, not planned pipelines; P4 finds more time, not less.
- Page limits and artifact rules for ISSTA 2027, MSR, ICML, the journals; ICSE/FSE/MSR 2028 calls (not yet posted).
- Distribution of commit and pull request size with percentiles (90th percentile in 1408.4644 not extracted); the co-change chapter's figures not extracted; ICSE-venue lists of accepted pipeline papers.
- Papers not fetched: MetaGPT, ChatDev, Agentless, Flow, AFlow and the others listed in section 2; Anthropic or other vendor engineering posts on long parallel jobs (blogs, not searched).
- Search used no word of ours; no request carried a project name, path, identifier or code.

DONE
