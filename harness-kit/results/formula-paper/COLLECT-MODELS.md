# Collected: published models and laws for the time of pipelines of model requests (stage A, part 1)

Collector: Sonnet helper, 11 December 2026. Brief: `briefs/A1-COLLECT-MODELS.md`. Owner's words read first (`OWNER-WORDS.md`): both the pipeline-as-published and the law-for-the-kind are in scope.
Method note: search results are summaries; every paper marked "text had" was downloaded and its text extracted. Quotes are from those texts. Page numbers were not kept by `pdftotext -layout` across the files, so each quote gives the section and the line number in the extracted `paper.txt`. Entries marked "not fetched" are catalogued from my own knowledge or from a search summary and their references must be checked by the analyst before citing.
Root of all downloads: `C:/Users/User/Documents/projects/research-runs/formula-paper-2026-12-11/models/`

## 1. Download list (source URL, size in bytes, text path under the root)

| dir | source URL | bytes (PDF) | text |
|---|---|---|---|
| squidagent | https://arxiv.org/pdf/2610.08647 | 847478 | squidagent/paper.txt |
| lm-teams-distsys | https://arxiv.org/pdf/2603.12229 | 2926329 | lm-teams-distsys/paper.txt |
| aria-middleware | https://link.springer.com/content/pdf/10.1007/978-3-642-25821-3_9.pdf (Middleware 2011 chapter; opened without sign-in, redirect to a storage copy) | 393457 | aria-middleware/paper.txt |
| reliable-workflows | https://arxiv.org/pdf/2605.23929 | 731440 | reliable-workflows/paper.txt |
| llmcompiler | https://arxiv.org/pdf/2312.04511 | 1020527 | llmcompiler/paper.txt |
| science-scaling-agents | https://arxiv.org/pdf/2512.08296 | 3441951 | science-scaling-agents/paper.txt |
| model-native-amdahl | https://arxiv.org/pdf/2606.00288 | 11981140 | model-native-amdahl/paper.txt |
| tutoring-latency | https://arxiv.org/pdf/2604.24110 | 929302 | tutoring-latency/paper.txt |
| agentic-serving-char | https://arxiv.org/pdf/2608.15127 | 1985231 | agentic-serving-char/paper.txt |
| lamas | https://arxiv.org/pdf/2601.10560 | 3467121 | lamas/paper.txt |
| lawa | https://arxiv.org/pdf/2610.14481 | 1904717 | lawa/paper.txt |
| astraea | https://arxiv.org/pdf/2512.14142 | 527201 | astraea/paper.txt |
| hexagent | https://arxiv.org/pdf/2605.16637 | 806760 | hexagent/paper.txt |
| saga | https://arxiv.org/pdf/2605.00528 | 645011 | saga/paper.txt |
| parallel-subagents-repo | https://arxiv.org/pdf/2611.33893 | 1247690 | parallel-subagents-repo/paper.txt |
| parallelism-gain (CodeCRDT) | https://arxiv.org/pdf/2510.18893 | 1022649 | parallelism-gain/paper.txt |
| rolling-horizon-cpsat | https://arxiv.org/pdf/2611.40366 | 616073 | rolling-horizon-cpsat/paper.txt |

17 files had (15 is the brief's cap for "closest"; the last two to four are lighter reads, fetched cheaply). Not had: see section 4.

## 2. Catalogue, closest first

Closeness 1 to 3 (3 = closest) by mechanism only: phases added; a bound for each phase; two kinds of resource; rounds or retries; a measured serial baseline.

### 2.1 Lin, Ye, Yao, Fang, Han, Liu. "SquidAgent: Parallelize Wisely, Coordinate Efficiently". arXiv 2610.08647v1, 6 Oct 2026, preprint. https://arxiv.org/abs/2610.08647
- Kind: model of LLM pipelines (decision criterion for parallelising a layer of a plan).
- Mechanism: a layer of an orchestrator's plan is run in parallel only when its predicted parallel cost (critical path plus a re-exploration cost plus an alignment cost) is lower than the serial cost. Costs are written in wall-clock time in principle; the authors found LLMs poorly calibrated at predicting time and use a proxy (tokens). Quote (abstract, line 16 ff.): "a layer should be parallelized only when its critical-path cost, plus re-exploration and alignment overheads, is lower than the corresponding serial cost."
- Predicts or bounds: parallel versus serial choice per layer; from critical-path length, re-exploration and alignment overheads.
- Tested on: nine evaluation tasks, a serial Claude Code baseline ("2.6x mean wall-time speedup over Claude Code", line 35). Error of the cost prediction itself not read in detail; the analyst should check whether the criterion is validated as a predictor of time or only used as a decision rule.
- Closeness 3: has a measured serial baseline (plain session), overheads that a plain session avoids (comparable to our start plus seconds a place), and a critical-path term. No two resource kinds, no rounds or retries as far as read.

### 2.2 Mieczkowski, Collins, Sucholutsky, Velez, Griffiths. "Language Model Teams as Distributed Systems". arXiv 2603.12229v2, Dec 2026 revision, preprint (Princeton and others). https://arxiv.org/abs/2603.12229
- Kind: scalability law applied (Amdahl, work-span, universal scalability law named) to LLM teams.
- Mechanism: Amdahl speedup S(s) = 1/((1-p) + p/s) with p recovered from the task dependency graph by work-span analysis: "for a dependency graph with |V| unit-cost subtasks and critical-path length L, the serial fraction is L/|V|, yielding p-hat = 1 - L/|V|" (section "Amdahl's Law predicts scalability in LLM teams", line ~325). Measured speedup defined as T(1)/T(N).
- Predicts: speedup against team size N from task parallelisability; tested as a mixed-effects model of speedup on N, p and N x p.
- Tested on: a collaborative coding platform, tasks of three parallelisability levels (highly parallel, mixed, serial), several base models, wall-clock completion time. Result as stated: team size helps for parallel tasks (slope 0.269), nothing for mixed (0.019), negative for serial (-0.076, "worse than what Amdahl's Law alone anticipates, which is that speedup will plateau, not decline"). Best case "3.35x observed vs. a 3.57x bound at N = 5"; other models fell short of the bound. Error measured against the bound, not a fitted formula.
- Closeness 3: the one paper that tests an Amdahl or work-span law on wall-clock coding by LLM agents against a one-agent baseline. Single parallel phase, no waves on slots, no checks, no rounds. The counter-example for our formula (a decline with N) is in it.

### 2.3 Verma, Cherkasova, Campbell. "ARIA: Automatic Resource Inference and Allocation for MapReduce Environments" (ICAC 2011); text had is the Middleware 2011 chapter "Resource Provisioning Framework for MapReduce Jobs with Performance Goals", LNCS 7049, pp. 165-186. https://link.springer.com/chapter/10.1007/978-3-642-25821-3_9
- Kind: classical rival (job time as phases of waves of tasks on slots).
- Mechanism: Makespan Theorem for greedy assignment of n tasks to k slots: "at least n x avg/k and at most (n-1) x avg/k + max" (section 4.1, line ~426); bounds are useful "when max << n x avg/k". The job time is the sum of the phase bounds: map, first shuffle, typical shuffle, reduce (Eqs 5 and 6, lines ~509 ff.). Footnote 3 credits "the classic papers on scheduling" for the makespan idea.
- Predicts: lower and upper bound and an average of completion time of a job from per-phase task count, mean and max duration, slot count; inverted to size slots for a deadline.
- Tested on: a 66-node Hadoop cluster, job profiles from earlier runs; "within 10% of the measured times" (abstract). Secondary summary elsewhere gave 10 to 17 %, taken from a citation, not checked.
- Closeness 3: the exact form a reviewer will hold against a phases-with-slot-bounds formula: phases added, a list-scheduling bound per phase. No second resource, no retries, no serial single-session baseline.

### 2.4 Yang, Zhu. "Toward Reliable Design of LLM-Enabled Agentic Workflows: Optimizing Latency-Reliability-Cost Tradeoffs". arXiv 2605.23929v1, 21 Apr 2026, preprint (NYU). https://arxiv.org/abs/2605.23929
- Kind: model of LLM pipelines (analytic).
- Mechanism: sequential workflow latency is the sum of agent expected latencies, "E[Tseq] = sum E[Tk]"; a parallel pair costs "E[max(Ti, Tj)]"; a feedback loop of K iterations costs "E[Tfb] = K(E[Ti] + E[Tj])" (section 2, lines ~65-125). Reliability multiplies for needed-all branches. Output: a water-filling token allocation and shadow prices.
- Predicts: expected latency, reliability and cost of workflow graphs from per-agent rates and token counts.
- Tested on: analytical and numerical illustration only as far as read (25 K characters of text); I found no measured runs. Analyst should confirm.
- Closeness 2: phases added, max of parallel branches, retry loops with K. No slots, no two kinds of resource, no measured baseline.

### 2.5 Kim, Moon, Tabrizi, Lee, Mahoney, Keutzer, Gholami. "An LLM Compiler for Parallel Function Calling". ICML 2024 (PMLR 235). arXiv 2312.04511. https://proceedings.mlr.press/v235/kim24y.html
- Kind: model of LLM pipelines (system, planner plus executor of a task graph); the nearest published system to "a plan written first, then parallel work".
- Mechanism: a Function Calling Planner emits a dependency graph; a Task Fetching Unit dispatches ready tasks; an Executor runs them in parallel; a feedback loop to the planner for replanning. It gives no closed-form time formula in the text I grepped (only measured latency). Latency reported against ReAct (sequential) as a ratio.
- Predicts: none stated as a formula. What it was tested on: HotpotQA, Movie Recommendation, ParallelQA, WebShop; measured latency ratio to ReAct.
- Closeness 2: same architecture (plan first, parallel executor, serial baseline) but no model of time. Useful as the system reference, not as a formula rival.
- Note: its gain figures are not a reason to rank it; the speedup depends on how parallel the task is, as the paper itself shows (1.8x for a 2-way question).

### 2.6 Kim et al. (Google, MIT). "Towards a Science of Scaling Agent Systems". arXiv 2512.08296 (v1 Dec 2025, revised to v3 Apr 2026). https://arxiv.org/abs/2512.08296
- Kind: scalability law applied (empirical scaling principles for agents).
- Mechanism: a fitted predictive model of task score as a function of coordination architecture, model capability and measurable task and system factors; not a time model. 180 configurations, three model families, four benchmarks. Reported fit changed between versions (cross-validated R^2 0.513 in v1; 0.373 later), so cite a version.
- Predicts: accuracy and best coordination strategy, not wall-clock.
- Closeness 1: the venue-visible "scaling laws of multi-agent systems" paper, but it is about quality, not time. Cited to show the kind of claim a reviewer has already seen.

### 2.7 Lin, Pao, Zhan, Zheng. "Model-Native Computing Architecture". arXiv 2606.00288v3, 24 Jun 2026, preprint (survey with design heuristics). https://arxiv.org/abs/2606.00288
- Kind: scalability law applied (Amdahl-style heuristics with an orchestration-efficiency term).
- Mechanism: three heuristics "isomorphic to Amdahl's Law" (section 7). Honest about status: "these are not novel mathematical discoveries, nor validated scaling laws" and "predict-then-measure validation as the central open task" (line ~2295 ff.). The heuristic I is S = 1/((1-H) + H/gamma) for a cache hit rate H.
- Predicts: order-of-magnitude speedups from fractions. Tested on: nothing; illustrations with published numbers.
- Closeness 1: states the open task that our formula would answer (validated predict-then-measure for Amdahl-type laws on LLM systems). Gap evidence for the claim of novelty.

### 2.8 Tutoring system latency (author list in the text file). "Latency and Cost of Multi-Agent Intelligent Tutoring at Scale". arXiv 2604.24110, 2026, preprint. https://arxiv.org/abs/2604.24110
- Kind: model of LLM pipelines (latency as the maximum of parallel draws plus serial synthesiser).
- Mechanism: end-to-end latency "dominated by max(Lv, Lg, Lc) +" the serial step (line ~127); variance of one call grows through the maximum of three parallel calls ("parallel-phase maximum effect"); latency by throughput tier and concurrency level, cost model per student.
- Tested on: a controlled benchmark of 100 queries at 11 concurrency levels per tier, plus a corpus capture.
- Closeness 2: a fork-join maximum for model requests with measured tails; no retries, no slots.

### 2.9 Pugachev. "CodeCRDT: Observation-Driven Coordination for Multi-Agent LLM Code Generation". arXiv 2510.18893v1, Oct 2025, preprint. https://arxiv.org/abs/2510.18893
- Kind: measurement, parallel coding agents versus serial. Result stated: "up to 21.1% speedup on some tasks but ... up to 39.4% slowdown on others", 600 trials, 6 tasks. Slowdowns attributed to code volume inflation (82 to 189 %), latency variability, coordination overhead, "that current measurements cannot isolate".
- Closeness 2: gives the counter-evidence (slowdowns) and the inflation of work term a formula must carry. No formula.

### 2.10 Lyu, Yin, Zhang. "When Are Parallel Subagents Effective for Coding? An Empirical Study on Repository Construction". arXiv 2611.33893v1, 25 Nov 2026, preprint (UIUC). https://arxiv.org/abs/2611.33893
- Kind: measurement of parallel coding subagents against a single agent at equal time and equal cost. Stated: "raise the share of hidden tests passed by only about 1 to 5 percentage points, at up to 3.8 times the cost".
- Closeness 2: a serial-session baseline on coding work at equal wall-clock; no time formula. Quality not time is its measure.

### 2.11 Astraea (state-aware scheduling of LLM agents). arXiv 2512.14142, Dec 2025. https://arxiv.org/abs/2512.14142
- Kind: serving and scheduling of multi-step agent jobs. Claims the scheduling problem over a whole job completion time (JCT) is NP-hard; a prototype on a serving engine; "reduces average JCT by up to 25.5%". No closed-form job time law read.
- Closeness 1: minimises JCT of multi-segment agent jobs; no formula for our phases.

### 2.12 HexAgent (arXiv 2605.16637) and SAGA (arXiv 2605.00528). Preprints 2026.
- HexAgent: models a workflow as an online-revealed DAG and keeps a running estimate of the "standalone completion time" implied by the revealed subgraph (line ~86), used to rank ready calls. SAGA: scheduler for coding and browser agents, task completion time against a serving baseline; model-size scaling "discussed qualitatively", Llama-3-70B only (line ~236).
- Closeness 1 each: critical-path estimate used inside a scheduler, not a published validated formula.

### 2.13 Characterisation: "From LLM Inference to Agentic Workloads: Characterization and Implications for Serving Systems". arXiv 2608.15127, Aug 2026. https://arxiv.org/abs/2608.15127
- Finding (summary, line ~26 and section 4): non-LLM components (sandboxes, retrieval, environments) dominate the critical path in about half the applications studied; model-only optimisation shows diminishing returns. Measurements, no formula.
- Closeness 2: supports a model with two kinds of resource (model lanes and program slots).

### 2.14 LAMaS (arXiv 2601.10560) and LAWA (arXiv 2610.14481). Preprints 2026.
- LAMaS: parallel multi-agent workflow search that shortens "the longest chain of dependent agent calls" (critical-path length, reported 38 to 46 % shorter); LAWA: makespan-guided graph editing. Both optimise the graph, not predict time.
- Closeness 1 each.

### 2.15 Rolling-horizon CP-SAT scheduling for LLM agent fleets. arXiv 2611.40366, Nov 2026. https://arxiv.org/abs/2611.40366
- Formulates tasks as optional intervals with precedence, concurrency and per-minute rate limits as cumulative constraints; re-solves on drift (a retry-like loop). 20 held-out random workflows in a simulator, so a simulated, not measured, test.
- Closeness 1: resource-constrained list-scheduling relative with rate-limit as a second resource; simulation only.

### 2.16 Not fetched: classical rivals (from my own knowledge; check each reference before citing)
Each is the statement a reviewer will cite. None had the text; none could be checked here.
- Graham, "Bounds for certain multiprocessing anomalies", Bell System Technical Journal 1966; and "Bounds on multiprocessing timing anomalies", SIAM J. Applied Math 1969. List scheduling: makespan at most (2 - 1/m) times optimal; the bound the ARIA theorem restates. Closeness 3 for the bound per phase.
- Eager, Zahorjan, Lazowska, "Speedup versus efficiency in parallel systems", IEEE Trans. Computers 1989 (bounds on speedup from average parallelism). Closeness 2.
- Valiant, "A bridging model for parallel computation", CACM 1990 (BSP: superstep cost w + g*h + l, summed over supersteps). Closeness 3: rounds with a barrier.
- Blumofe, Leiserson, "Scheduling multithreaded computations by work stealing", JACM 1999 (T_p at most T_1/p + O(T_inf)); Brent 1974 (the work and span bound). Closeness 2.
- Nelson, Tantawi, "Approximate analysis of fork/join synchronization in parallel queues", IEEE Trans. Computers 1988 (maximum-based upper bound, harmonic number for exponential service). Confirmed to exist by a search summary only. Closeness 2.
- Dean, Barroso, "The tail at scale", CACM 2013 (stragglers, hedged requests). Closeness 2 for re-execution.
- Zaharia et al., "Improving MapReduce performance in heterogeneous environments" (LATE), OSDI 2008; Ananthanarayanan et al. (Mantri, OSDI 2010; Dolly, NSDI 2013): straggler handling. Closeness 1 to 2.
- Fox, Brewer, "Harvest, yield and scalable tolerant systems", HotOS 1999 (yield). Closeness 1.
- Amdahl 1967; Gustafson, "Reevaluating Amdahl's law", CACM 1988; Gunther's universal scalability law (book "Guerrilla Capacity Planning", 2007). My search for the universal scalability law applied to LLM agents returned no source (see section 4).
- Lazowska, Zahorjan, Graham, Sevcik, "Quantitative System Performance" (1984), operational laws (textbook, teaching).
- Herodotou, "Starfish: a self-tuning system for big data analytics", CIDR 2011 (cost-based what-if model of MapReduce jobs). Closeness 2.

## 3. Venues for the claim "a law for pipelines of model requests"

Dates are as the call for papers states them where I opened it; otherwise from an aggregator and marked so. Today is 11 Dec 2026. A "next deadline after 11 Dec 2026" that I could not read from the official page is marked.

| venue | next deadline after 11 Dec 2026 | page limit and artifact | accepted papers of this kind (from sections 1-3 of the brief) |
|---|---|---|---|
| ACM SIGMETRICS 2027 (Atlanta, 7 to 11 June 2027, per aggregator) | winter cycle: paper 11 Jan 2027, abstract 4 Jan 2027, AoE, from an aggregator only. Official page https://www.sigmetrics.org/sigmetrics2027/pages/cfp.html answered with a bot check ("Please wait while your request is being verified"): not had, not got round. | not had | none identified |
| ICPE 2027 (Gothenburg, 24 to 28 May 2027), https://icpe2027.spec.org/ | Research and Industry tracks: the official dates page shows two pairs, abstract "November 9, 2026" then "November 16, 2026"; paper "November 16, 2026" then "November 23, 2026" (the page does not say which is current; either is already past on 11 Dec). After that: Artifact track 4 Feb 2027; Emerging Research Track paper 1 Feb 2027; Data Challenge 31 Jan 2027; Poster and Demo 8 Feb 2027; notification Research 25 Jan 2027. Source https://icpe2027.spec.org/important-dates/ | Research paper page limit is on a separate page I did not read. Artifact track exists ("sharing software, data, benchmarks, traces, and other reusable research artifacts"). Call topics include "explanatory and predictive models ... model validation, calibration, transfer, and generalization across workloads" and "measurement and evaluation of AI/ML systems, LLM inference pipelines, and agentic workflows" (https://icpe2027.spec.org/call-for-contributions/). | none identified in this pass |
| MLSys 2027 (Bellevue, 21 to 25 June 2027) | the 2027 paper deadline was 30 Oct 2026 (aggregator and the official site's listing, one hour apart in time of day); passed. The 2028 call is not yet published; last edition's call: https://mlsys.org/Conferences/2026/CallForPapers | not read | none identified |
| ICML 2027 (Rio de Janeiro, 31 July to 6 Aug 2027) | abstract 14 Jan 2027, full paper 22 Jan 2027, 11:59 PM AoE, "extensions will not be granted" (from the search summary of https://icml.cc/Conferences/2027/CallForPapers; page itself not opened) | not read | the closest ICML paper is LLMCompiler (ICML 2024) |
| OSDI 2027 | abstract registration 1 Dec 2026, full paper 8 Dec 2026, 5:59 pm EST: both passed. No second cycle on the page. https://www.usenix.org/conference/osdi27/call-for-papers | 12 pages single-spaced plus references; accepted 14 pages. No artifact evaluation mentioned on the page. "Systems for machine learning" is a topic; papers applying systems techniques to ML must "spell out the new systems challenges the setting creates". Coding-agent use must be disclosed. | none identified |
| EuroSys 2027 (Rabat, April 2027) | official call not found. Aggregators: abstract 17 Sep 2026, paper 24 Sep 2026: passed. No spring cycle found. | not read | none identified |
| IFIP Performance, MASCOTS, USENIX ATC, NSDI, NeurIPS, ICLR, COLM | not looked up: tool calls ran out. COLM search returned only the 2026 cycle (abstract 26 Mar 2026, paper 31 Mar 2026), no 2027 call. NSDI '27 and ICLR 2027 call pages were seen in search results but not opened (https://www.usenix.org/node/316923, https://iclr.cc/Conferences/2027/CallForPapers). | | |

"Papers of this kind accepted" is the weakest column: from this pass, the published LLM-pipeline timing work is almost all arXiv preprints, and the one venue paper that is a task-graph system is LLMCompiler at ICML 2024. ARIA appeared at ICAC 2011 and Middleware 2011, a systems venue, which is the precedent for a phases-and-slots formula being accepted by performance and systems venues. SAGA, Astraea and HexAgent were not checked for venue.

## 4. Searches run, and what was not located

Searches (generic words only; no name of ours in any):
1. "LLM compiler parallel function calling planner executor latency speedup"
2. "Amdahl's law multi-agent LLM systems speedup scaling"
3. "scheduling multi-step LLM agent workflows serving job completion time critical path"
4. "performance model MapReduce job completion time waves of tasks makespan bounds list scheduling"
5. "towards a science of scaling agent systems quantitative scaling principles"
6. "ARIA automatic resource inference and allocation for MapReduce environments paper pdf"
7. "agentic workflow latency analytical model parallel agents work span critical path LLM"
8. "universal scalability law LLM inference agents contention coherency"
9. "SIGMETRICS 2027 call for papers deadline"
10. "MLSys 2027 call for papers submission deadline"
11. "Verma Cherkasova Campbell ARIA MapReduce makespan lower upper bound pdf HP Labs technical report"
12. "ICPE 2027 International Conference on Performance Engineering call for papers deadline"
13. "COLM 2027 call for papers deadline OR ICML 2027 call for papers deadline OR EuroSys 2027 deadline"
14. "EuroSys 2027 call for papers submission deadlines"
15. "ICML 2027 call for papers abstract deadline full paper deadline"
16. "fork-join queueing response time bound synchronization parallel tasks stragglers analytical model Nelson Tantawi"
17. "LLM coding agents parallel subagents wall-clock time speedup analytical model rounds build and test"
Page fetches: SIGMETRICS call (bot check), ICPE call and dates, OSDI '27 call.

Not located:
- Any paper applying Gunther's universal scalability law to LLM agents or serving (search 8: none).
- Any published formula that combines, for LLM coding pipelines, rounds, two resource kinds (model lanes and program slots) and a failure round with a serial single-session baseline (search 17: none). The nearest are SquidAgent (criterion, serial baseline), Language Model Teams as Distributed Systems (Amdahl tested on wall-clock), ARIA (phase bounds) and the reliable-workflows paper (retry loop K). This is a statement of what these searches did not find, not a proof of novelty: the analyst should repeat with other words (job-shop, "pipeline stall", "tail latency of agent fleets", CI build critical path).
- BSP, Graham, Tail at Scale, Nelson-Tantawi, LATE, Mantri, Starfish original texts: not fetched.
- Official SIGMETRICS, EuroSys, NeurIPS, ICLR, COLM, NSDI, IFIP Performance, MASCOTS, ATC calls: not had (bot check or not looked up). The next-deadline column for these is not established.
- Page limits for ICPE, SIGMETRICS, MLSys, ICML.
- Error figures for SquidAgent's criterion and for the reliable-workflows paper's measured part were not read; the analyst reads them.

DONE
