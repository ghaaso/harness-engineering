# The published, engineered systems: what each does, with its law, its sizes and its conditions

Fetch session 1 of the kit's redo round, 7 December 2026. Each system in its own terms only. Nothing here is
carried over to the kit: that is the next session's work. Places are line numbers of `squeezed.txt` (the extracted
text with blank lines and runs of spaces removed) in the source's folder under
`C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\published-systems\`. How much of each text was
read is in `SOURCES-INDEX.md`. A figure is the paper's own claim about its own system, under the paper's own
conditions; none was checked here, and none is a comparison this session makes.

Three groups: (A) AI research systems published for biology and chemistry; (B) programs that plan a chemical
synthesis by search; (C) systems that do genome analysis and molecular computing in parallel at large width.

## A. AI research systems published for biology and chemistry

### A1. A multi-agent hypothesis system with a tournament (folder `ai-co-scientist`; Google, 2025)

1. **What it does, step by step.** A scientist states a research goal in words. The goal is parsed into a "research
   plan configuration" (preferences, constraints, the criteria by which a hypothesis is judged). A Supervisor agent
   creates a task queue and assigns six kinds of specialised agent to worker processes, which run "continuously and
   asynchronously" (lines 747 to 757, 790 to 795):
   - Generation: makes initial hypotheses (literature search, simulated debates, chains of testable assumptions).
   - Reflection: reviews each hypothesis in tiers: an initial review without tools "to quickly discard flawed,
     non-novel, or otherwise unsuitable hypotheses"; a full review with search only for those that pass; a deep
     verification that breaks the hypothesis into assumptions and sub-assumptions, each "decontextualized, and
     independently evaluated"; an observation review; a step-wise simulation review; a recurrent review that adapts
     to what the tournament has shown (lines 876 to 931).
   - Ranking: an Elo tournament. Every new hypothesis enters at 1200. Top-ranked hypotheses are compared pairwise in
     multi-turn debates; "lower-ranked hypotheses undergo single-turn comparisons". Matches are chosen so that
     similar hypotheses meet each other, and newer and top-ranking ones play first (lines 937 to 962).
   - Proximity: computes a similarity graph over hypotheses, used to pair matches and to remove duplicates.
   - Evolution: makes new hypotheses from top-ranked ones (grounding, combination, simplification, divergent ones).
     **It "generates new hypotheses; it doesn't modify or replace existing ones"**, so that a flawed improvement
     cannot damage a top-ranked item: "each new hypothesis must also compete in the tournament" (lines 987 to 991).
   - Meta-review: reads all reviews and debates, extracts recurring faults, and its critique "is simply appended to
     [the other agents'] prompts in the next iteration": feedback without training (lines 846 to 851, 992 to 1004).
   The Supervisor "periodically computes and writes to the context memory" statistics (hypotheses made and waiting
   for review, tournament progress, how effective generating new ideas is against improving existing ones) and
   from them decides what runs next "by strategically weighting and sampling the specialized agents for execution
   via the worker processes" (lines 837 to 845). The stored state "enables easy restarts in case of any failure".
2. **The law it follows.** Quality is bought with compute spent on generate, review, compare, refine, in a loop;
   the ranking, not any single agent, decides what survives. The paper's claim: quality (by its own Elo measure)
   rises with time spent and "no evidence of performance saturation" was seen (lines 239 to 243).
3. **Sizes and conditions.** 203 research goals; hypotheses split into ten time buckets, the average Elo of the top
   ten and the best Elo both rise across buckets (lines 205 to 219). On 15 expert-curated goals it passed other
   models and the experts' own "best guess" by Elo after iteration (lines 221 to 243). Eleven goals rated by
   experts: preference rank 2.36 of 4, novelty 3.64 and impact 3.09 of 5 (lines 300 to 304). The meta-review's
   illustration: "only 90% of individual reviews" may catch a given fault; the meta-review makes every later
   review address it (lines 996 to 1000). Expert time per study: under one hour to state the goal, about three
   hours to review the result (lines 1045 to 1052). Conditions: Elo is "auto-evaluated and not based on independent
   ground truth" (line 271); the goal must be "tractable" and of the "search and explore" kind (lines 241 to 243).
   No count of workers, of hypotheses per run or of tokens is given in the part read.
4. **What it depends on.** A judge that can compare two items; a store of state outside the agents; items that can
   be compared pairwise and are independent of each other; a long context window (the meta-review is appended).
5. **What it cannot do.** It "does not perform or analyze experiments" (another paper's words about it, `ai-kosmos`
   line 62). Its measure of improvement is its own judge. The tournament "is computationally intensive", which is
   why low-ranked items get the cheap comparison (line 951).
6. **Place.** `ai-co-scientist/squeezed.txt`, Methods, lines 724 to 1060; the scaling section, lines 196 to 243.

### A2. Cycles of parallel agents sharing a structured world model (folder `ai-kosmos`; Edison Scientific, 2025)

1. **What it does.** Given an objective and a dataset, it runs "iterative cycles of parallel data analysis,
   literature search, and hypothesis generation". "At each cycle, Kosmos launches several parallel instances of two
   general-purpose ... agents, a data analysis agent and a literature search agent, with each instance assigned to a
   specific task". After the cycle it "updates the world model with summaries of the task outputs", then "queries
   the world model to propose literature search and data analysis tasks to be completed in the next cycle". At the
   end it writes three or four reports in which every statement cites a notebook or a paper (lines 66 to 76, 85 to
   96).
2. **The law.** The world model is what carries information between agents and between cycles; the agents
   themselves share nothing directly. The paper names this as "the core advancement": "the use of a structured
   world model to manage the output of a large number of agents running in parallel", a "context management
   strategy" that lets it "run for eight times as many iterations than existing systems" (lines 85 to 92).
3. **Sizes and conditions.** Up to ten tasks per cycle; runs of up to 12 hours and 20 cycles; per run on average 166
   data-analysis rollouts and 36 literature rollouts ("200 agent rollouts"), 42,000 lines of code executed, 1,500
   papers read; "a 9.8x increase in code generation compared to" its predecessor (lines 15 to 19, 68 to 73).
   Accuracy of 102 statements checked by experts: 79.4 % overall; 85.5 % of statements from data analysis, 82.1 %
   from literature, **57.9 % of synthesis statements** (lines 156 to 159). Output against run length: experts
   judged that expert-equivalent time "roughly doubl[ed] from cycle 5 to cycle 20" and that the number of valuable
   findings rose with cycles (lines 166 to 175); the abstract says findings scale linearly with cycles "tested up
   to 20 cycles" (line 24). One report holds 3 to 4 discovery narratives, each of about 25 claims resting on 8 to
   9 agent trajectories (lines 997 to 999).
4. **What it depends on.** Tasks that are independent within a cycle; outputs that can be summarised into the
   shared model; a dataset that is "clearly labeled, well-formatted, and properly normalized" (lines 980 to 983).
5. **What it cannot do** (the paper's limits, lines 988 to 1012). Statements that interpret are right 57 % of the
   time; it conflates "statistically significant results with scientifically valuable ones". "There exists no
   automated method to reliably evaluate if a claim is accurate, novel, and significant": finding the valuable
   discoveries among its output "is a time-intensive process that relies on human scientists". Runs are stochastic
   and "may not consistently converge on the same discoveries"; directions are "sensitive to the phrasing" of the
   objective; no human steering between cycles; datasets up to about 5 GB.
6. **Place.** `ai-kosmos/squeezed.txt`, lines 54 to 189 and 960 to 1018. The seven case studies (lines 190 to 959)
   were not read.

### A3. A fixed workflow of literature agents and an analysis agent, ranked by a judged tournament (folder `ai-robin`; FutureHouse, 2025)

1. **What it does.** For a named disease it asks general questions and sends each to a literature agent; from the
   reports it names 10 candidate mechanisms; for each, a second report; "an LLM judge" compares reports pairwise
   and the comparisons give a ranking; later rounds take in analysed experimental data (lines 123 to 130).
2. **The law.** Ranking by pairwise comparison: with 25 or fewer items "all possible pairs were compared in a round
   robin"; above 25, "300 pairwise comparisons were randomly selected"; strengths estimated with the
   Bradley-Terry-Luce model (lines 371 to 376).
3. **Sizes and conditions.** The judge's top ten matched the experts' top ten in 7.25 of 10 on average, "more than
   double that expected from random selection". **Given the identical pair again, the judge chose the same item in
   88 % of comparisons; human experts in 61 %** (lines 381 to 386). The judge's prompt was itself made from expert
   comparisons (lines 377 to 380).
4. **What it depends on.** A judge aligned to experts beforehand; items that can be compared in pairs.
5. **What it cannot do.** The authors found the agent "almost always called tools in the same order, leading to a
   deterministic workflow", and replaced the agent by a fixed notebook "to improve stability" (lines 367 to 370).
   Another paper's words about it: it "has limited context sharing between its agents" (`ai-kosmos` line 58). The
   analysis agent is "heavily reliant on prompt engineering by domain experts" (lines 352 to 354).
6. **Place.** `ai-robin/squeezed.txt`, lines 80 to 132 and 329 to 400. The laboratory results were not read.

### A4. One agent choosing batches over rounds, with a critic (folder `ai-biodiscoveryagent`; Stanford, ICLR 2025)

1. **What it does.** A closed loop over T rounds: in each round the agent picks a batch of B items out of about
   19,000 to be tested; the results of every earlier round are in the next prompt; the aim is to find as many hits
   as possible over all rounds (lines 138 to 160, 175 to 183). Each response has fixed parts (reflection, research
   plan, solution). When results outgrow the context they are summarised. A second model, the critic, may change
   some or all of the batch at every round (lines 227 to 231).
2. **The law.** Sequential batched selection: breadth per round is B, depth is T, and what is learned in a round
   steers the next. Measured as the share of all true hits found (lines 156 to 160).
3. **Sizes and conditions.** 9 models tried; price per token used as the stand-in for model size (lines 184 to
   190). The paper's own limit: "Most performance benefits are observed in the early stages of experimentation
   rather than in prolonged rounds" (lines 515 to 517). The results tables were not read.
4. **What it depends on.** Prior knowledge in the model (it "solv[es] the cold start problem"); an outside process
   that returns a true result for every item of the batch.
5. **What it cannot do.** Gains fade in later rounds; performance varies with how well the literature covers the
   case (lines 514 to 517).
6. **Place.** `ai-biodiscoveryagent/squeezed.txt`, lines 138 to 231 and 500 to 526.

## B. Programs that plan a synthesis by search (the engineered form of planning backwards)

Read for the search and its sizes only. No reaction content is recorded.

### B1. Tree search guided by three learned networks (folder `plan-segler-mcts`; Segler, Preuss and Waller, 2017)

1. **What it does.** The plan is a tree grown backwards from the target: a target is transformed "recursively ...
   into increasingly simpler precursor compounds until a set of readily available starting materials is obtained"
   (lines 12 to 15). Four phases are repeated until a time or iteration budget ends (lines 244 to 266):
   selection (walk from the root to a leaf, balancing "high-value positions and unexplored positions"; a leaf
   visited for the first time is evaluated by a rollout, on the second visit it is expanded); expansion (a policy
   network proposes the few most promising steps and a second "in-scope" filter network throws out steps it
   judges would not work); rollout (a cheap third network plays the position out to building blocks or a maximum
   depth); update (reward 1 for solved, partial reward if some parts are solved, -1 for none; the reward is written
   back up the tree). The plan is then read off by following the highest-value step from the root.
2. **The law.** A human "out of thousands of known transformations ... rank[s] the most promising transformations
   highly, and do[es] not even actively think about the unreasonable ones" (lines 43 to 45): the search is made
   small by a proposer that ranks, not by enumerating. A proposed step has "no guarantee that it will generalize"
   (lines 45 to 47): hence the separate filter between proposal and tree. Depth is evaluated cheaply (rollout) so
   that breadth can be spent only where a quick look says it pays.
3. **Sizes and conditions.** Networks trained on 12 million published reactions; the system "solves almost twice
   as many molecules and is 30 times faster" than best-first search with a hand-coded cost (lines 19 to 22). Stop
   set: 423,731 molecules, fixed "before the search is started" (lines 281 to 285). An example six-step route found
   in 5.4 s (line 289). Run on "a 24-core commodity cluster node using a single search thread", no GPU (lines 740
   to 742). Blind test, 45 postgraduate chemists: in 128 paired tests the published route was preferred in 43.0 %
   and the program's in 57.0 % (not distinguishable, p = 0.26); against the older search the program was preferred
   in 68.2 % of 129 (lines 746 to 757). Train before 2015, test on targets first reported after 2014.
4. **What it depends on.** A fixed set of things that count as "already available" (the stop rule); a very large
   record of past steps to learn the proposer from; a cheap evaluator of an unfinished position.
5. **What it cannot do.** Each tree node "corresponds to a set of molecules instead of single molecule", which
   makes its value hard to estimate and stops the search "from exploiting the structure of subproblems"; and it
   cannot use plans found earlier (the next paper's criticism, `plan-retro-star` lines 55 to 60 and the lines after).
6. **Place.** `plan-segler-mcts/squeezed.txt`, lines 9 to 60, 244 to 290, 735 to 757.

### B2. Best-first search over an AND-OR tree with a learned cost-to-go (folder `plan-retro-star`; Chen and others, ICML 2020)

1. **What it does.** Keeps the search as an AND-OR tree: a target can be made by any one of several steps (OR),
   and a step needs all of its inputs (AND). A network trained on earlier plans estimates the remaining cost of
   each open item; the search always expands the item on the cheapest estimated whole plan (lines 13 to 18).
2. **The law.** With sub-targets as nodes of their own, a sub-problem solved once is solved for every plan that
   contains it; with a cost estimate that does not overestimate, best-first search "guarantees the optimal
   solution" (line 100 region). The space: a route can run to "60 or even more" steps and "each molecule could be
   synthesized by hundreds of different possible reactants" (lines 22 to 26).
3. **Sizes and conditions.** Under a budget of 500 calls to the one-step proposer it "solves 31% more test
   molecules than the second best method"; 50 of its solutions are shorter than the experts' routes and 112 cheaper
   (lines 398 to 402). The budget is counted in proposer calls, the costly operation.
4. **What it depends on.** Earlier solved plans to learn the estimate from; a one-step proposer.
5. **What it cannot do.** It ranks by an estimated cost; "the ambiguous definition of 'good synthesis routes'" is
   named as the field's open problem of measurement (lines 28 to 36).
6. **Place.** `plan-retro-star/squeezed.txt`, lines 9 to 60, 95 to 111, 398 to 402. The algorithm section and the
   appendices were not read (the two-column text came through interleaved).

On disk and not read by this session: `plan-aizynthfinder` (an open tool of the B1 kind), `plan-askcos` (an open
suite; its tree builder and its service architecture), `ai-crispr-gpt`, `ai-chemcrow`, `ai-coscientist-2023`,
`ai-el-agente`, `ai-aviary`, `ai-paperqa2`, `lab-chemos`, `lab-a-lab`. See `SOURCES-INDEX.md`.

## C. Systems that do genome analysis and molecular computing in parallel at large width

These are what his words of 1 December point at: "parallel performance engineering ... already done and published
for genetic engineering". Places are line numbers of `text-from-xml.txt` in the source's folder (one paragraph per
line; made by this session from the open-access full text).

### C1. Balanced regional parallelisation of a five-step analysis (folder `churchill-2015`; Kelly and others, Genome Biology 2015, CC BY)

1. **The job.** From raw reads of one human genome (about 1 billion short reads at 30-fold coverage, 100
   gigabases) to the list of differences from the reference. Five sequential steps: align the reads; remove
   duplicate reads; realign locally; recalibrate the quality scores; call the differences (line 19). Run serially
   it "can take days" (line 21).
2. **What only the first step gives for free.** Alignment "is considered to be an embarrassingly parallel process":
   the reads "can in theory be mapped ... independently of one another". "The remaining steps ... are not
   embarrassingly parallel by nature" (line 66).
3. **The three ways of dividing, compared** (lines 25 to 28, 53 to 54).
   - By chromosome (24 natural units): at most 24 workers can ever be used, and the load is unbalanced because
     the largest unit is about 5 times the smallest (line 66). It also "breaks correspondence between read pairs
     that are not mapped to the same chromosome", which degrades the result (line 49).
   - Scatter-gather: the work is spread over sub-chromosomal intervals for some steps, but everything is merged
     into one file before duplicate removal and again after two later steps. "These three lengthy single-threaded
     processes counteract the savings"; average processor use "is less than 30% throughout the run" (line 53).
   - Balanced regions (this system): the genome is cut "evenly" into regions "with fixed boundaries", as many as
     wanted, all the same size, and **every step after alignment runs independently per region** (line 67).
4. **How the dependencies between regions were removed** (lines 23, 48 to 50, 68 to 89). "By carefully exploring
   interdependencies among different subtasks" (line 44), "nearly all inter-process dependencies in the workflow
   have been removed, including elimination of two major merge points".
   - **Items that span a boundary get a region of their own.** Read pairs whose two ends fall in different regions
     are moved to "an artificial chromosome", processed there as one more region (duplicates removed with both
     ends together), and only then split and merged back into their home regions. This "allows for parallelized
     deduplication without the need for a costly merge step" (lines 49, 78 to 82).
   - **Borders overlap.** Each region carries a 3-kilobase overlap of its neighbour as a "buffer zone", so that
     nothing at a border is missed; a finding made twice in an overlap is assigned to the region that owns its
     position "based solely on the location ... relative to the fixed subregion boundaries", and the duplicate
     dropped (lines 72, 89).
   - **A statistic that needs the whole sample is gathered in parts and applied in parts.** Each region computes
     its table; the tables are merged into one for the whole sample; the correction is then applied "in parallel
     to each subregion, producing identical results to recalibration applied to a single merged" file (lines 50,
     87). The merge is of small tables, not of the data.
5. **Determinism as a design requirement** (lines 46, 70). "A parallel program is deterministic if, for a given
   input, every execution of the program produces identical externally visible output"; here "regardless of the
   scale of parallelization the final result is identical". It names where non-determinism enters elsewhere: the
   underlying tool's own multithreading and its default sampling-down of the data; this system uses neither.
6. **Sizes and conditions.**
   - Processor use on one 48-core server: 92 % against 46 % (by chromosome) and 30 % (scatter-gather); "twice as
     fast" as the first, "four times faster" than the second, "10 times faster than a naïve serial implementation
     with in-built multithreading enabled" (line 25).
   - Across machines: more than 13-fold speed-up from 8 to 192 cores, "closely match[ing] that predicted by
     Amdahl's law"; the other two gained 2-fold from 8 to 24 cores and reached "a maximal 3-fold plateau at 48
     cores" (lines 28, 30). One genome in three hours on 192 cores; under 1 hour 50 minutes on 768 cores (line 28).
   - A second comparison on 32 cores: 94 % use against 57 %; with 16 machines the whole analysis in 104 minutes,
     the last step in 24 minutes (lines 35 to 38).
   - Population scale: 1,088 samples, start to finish, "in less than 7 days using 400" cloud machines, about
     $12,000; an average of 9 minutes per genome, "five times faster" than a 61-genome run on a supercomputer
     that averaged 50 minutes, "using one-third of the compute resources" (lines 40, 61).
   - Accuracy against a reference set: sensitivity 99.7 %, accuracy 99.9988 %, the highest of the three compared;
     the scatter-gather pipeline had a slightly lower false-discovery rate (0.39 %) but missed about 20,000
     validated findings (line 31).
   - Tuning: "increasing [the number of regions] to twice the number of cores available ... leads to improved load
     balancing"; smaller input pieces for the first step (1 million reads against 4 million) align faster "due to
     better load balancing"; many single-threaded instances are used instead of one multithreaded one (lines 72,
     75). A region of 3 million letters would give 1,000 parallel processes (line 72).
7. **What limits it** (lines 52, 55). Scaling is "only limited by the need for a few synchronization points and the
   inherently serial steps (for example, deduplication cannot start until all [input] pairs have been aligned)".
   Memory: there "may not be enough memory available to process as many segments as cores are available" (line
   69). It relies on a shared file system for inputs, intermediates and outputs: "a possible performance
   bottleneck".
8. **What it cannot do.** It does not find large rearrangements (it only sets aside the boundary-spanning pairs for
   that purpose) (line 49). The comparison pipelines' authors had themselves stated that parallelising the
   cross-unit step "was not possible" in their design (line 49).
9. **Place.** `churchill-2015/text-from-xml.txt`, read whole (the body is lines 12 to 101). Its five supplementary
   figures (the division scheme drawn) are not on disk.

### C2. The same pipeline cast as map, sort, reduce (folder `halvade-2015`; Decap and others, Bioinformatics 2015, CC BY-NC)

1. **What it does** (lines 28, 33 to 46). "read mapping is parallel by read ... variant calling is conceptually
   parallel by chromosomal region." Map phase: the input is cut into chunks; one map task per chunk aligns its
   reads with an unmodified existing tool. Between the phases the framework sorts all results by position and
   groups them by region, in parallel: this "effectively replace[s] the sorting ... typically performed by" the
   tools. Reduce phase: one task per region runs the preparation and calling tools on that region's sorted data.
   A light second job merges the per-region results.
2. **Tasks far outnumber workers** (lines 41, 45). "the number of map tasks ≫ the number of mappers"; "the number
   of reduce tasks ≫ the number of reducers": 1,552 input chunks and 1,261 regions for 59 or 64 parallel workers
   (lines 88 to 89). A task is preferably run on the machine that already holds its input chunk (line 41).
3. **Boundary items are duplicated, not specially housed** (lines 42, 46). A read or pair that spans two regions is
   sent to both; a finding called twice at an interface is named uniquely or the better one kept; "such
   overlapping variants are rarely observed".
4. **The law of task size** (lines 70, 105). "Very few, large chunks will lead to a high per-task runtime but an
   unevenly balanced workload, whereas many little files will result in a large task scheduling and tool
   initialization overhead. After extensive testing ... a file size of ~60 MB leads to the lowest runtime", which
   also fits one storage block held whole on one machine. Regions of 2.5 million letters.
5. **The law of instances against threads** (lines 67 to 69, 92). The tools' own multithreading scales badly: on a
   16-core machine the best module gained 10-fold from 16 threads, "one module exhibiting no speedup at all";
   most scale well only to 4 or 8 threads. "It is thus more beneficial to start multiple instances ... each
   instance using only a limited number of threads": four instances of 6 or 8 cores per machine. On one 24-core
   machine this alone gives 2.5-fold (about 48 hours against about 120). The number of instances is bounded by
   memory.
6. **Sizes and conditions** (lines 27, 74 to 100).
   - One genome (1.5 billion reads, 50-fold): over 12 days on one core (172 h aligning, 35 h preparing, 80 h
     calling); about 5 days with the tools' multithreading on 24 cores (a factor of roughly 2.5 only).
   - On 15 machines (354 cores, 59 tasks at once): 2 h 39 min; 18.11-fold over one machine's 3 tasks, "a parallel
     efficiency of 92.1%"; about 45-fold over the multithreaded single machine. On a cloud cluster of 16 machines
     (512 cores, 64 tasks): 2 h 44 min, 14.16-fold over 4 tasks, efficiency 88.5 %; cost about $111.
   - **Small jobs balance worse:** the smaller exome job has only 225 map and 469 reduce tasks; efficiency about
     90 % on 8 machines "drops to ~70% when using 16" (line 100).
   - Agreement with a sequential run of the same pipeline: 99 % of findings identical; "almost all the 1% different
     variants have a very low" score (line 106).
   - The preparation of the input (decompress, interleave, cut, recompress, copy) took about 1.5 h and "can ...
     overlap with the generation of the sequence data itself" (lines 38, 88).
7. **What it depends on.** Tools that can be run unmodified on a part of the data and give nearly the same result
   as on the whole ("Certain tools ... produce slightly different results when they operate on only part of the
   data", line 106); a framework that sorts and groups between the phases; data kept local to the worker.
8. **What it cannot do.** Unlike C1 it is not exactly identical to the sequential run (99 %). Changing the second
   phase's tools "will require modification to the source code" because their formats are not standard (line 104).
9. **Place.** `halvade-2015/text-from-xml.txt`, read whole (the body is lines 16 to 107).

### C3. A billion independent tasks: scaling "without bounds" by removing communication (folder `virtualflow-2020`; Gorgulla and others, Nature 2020, author manuscript)

1. **The job.** Score each of more than a billion candidate molecules against one target by a docking program
   (about 15 to 30 seconds each), keep the best. "Screening one billion compounds on a single processor core ...
   would take 475 years"; with 10,000 cores, "approximately two weeks" (line 24).
2. **The law.** Scaling "was effectively linear ... These results meet theoretical expectations since there is no
   direct communication between the processes running in parallel, which is key to perfect scaling behaviour
   without bounds" (line 36). Why more width is worth having here: "the more compounds that are screened, (a) the
   lower the rate of false positives, and (b) the more favourable the quality of the lead compounds"; the score of
   the top 50 rose as the screened subset went from 0.1 to 1, 10 and 100 million (lines 22, 41).
3. **Where the scaling would have broken, and the fix** (line 59). The one shared thing is the task list. "most
   cluster file systems are too slow to work off a single simple task list": changes take seconds to be seen by
   other jobs, so "file locking mechanisms do not prevent these clashes"; and the standard remedy, a master
   process or direct communication, "in most cases ... results in sub-linear scaling behaviour, which normally
   worsens as more and more parallel running processes become involved". Their mechanism:
   - the list holds **collections** of items, not items;
   - it is read **once per batch job**, by a "workload balancer" that hands collections to all the queues of that
     job, "tak[ing] into account the length of each collection";
   - worked figures: 10 jobs of 100 machines of 24 cores, one week: "the central task list needs to be accessed
     only 10 times per week to feed a total of 24,000 parallel running queues"; about 483,840,000 items processed;
     accesses to the list cut "by a factor of 48,384,000" against one access per item;
   - two back-ups for a collision: arriving jobs are spread out in time and stalled until the current balancer is
     done; and a damaged list is restored from an automatic copy.
4. **Four levels of parallel structure** (line 57): an instance submits many jobs; a job has several steps; a step
   runs any number of queues; a queue runs the external program on its items, which may itself be multithreaded.
5. **Stages of rising cost on a falling number** (lines 38, 42 to 44). "several virtual screens are executed in
   succession. The number of top-scoring compounds that advance from one stage to the next is successively
   reduced, with concomitant increases in ... accuracy and computational cost." Here: 1.3 billion scored cheaply;
   the top about 3 million re-scored with a more flexible model, two programs and two replicas each; 590 chosen
   for the laboratory, of which 69 were confirmed by the stricter binding test.
6. **Requirements it sets for itself** (line 23): scale linearly with processors; handle billions of files; keep
   input and output load low; "run robustly (e.g., skip incorrectly encoded ligands, resist temporary I/O
   problems, and resume following unexpected termination)"; run on any cluster; be usable by non-specialists.
   Preparation of the items is a separate module and "a one-time effort": the prepared library serves any number
   of later screens (lines 28, 32).
7. **Sizes and conditions.** Linear scaling measured on 18,000 mixed cores, on up to 30,000 cores, and on a cloud
   "with up to 160,000 CPUs"; a billion items "will take ~15 hours" at 160,000 (line 36). The real screen of 1.3
   billion took "around four weeks, using on average approximately 8,000 cores on a heterogeneous" cluster (line
   40). Condition: every item is independent of every other, and nothing is produced that another task needs.
8. **What it cannot do.** The independence is the whole of it: the method applies where tasks share nothing. The
   quality of a score is the docking program's; the paper's laboratory stage confirmed 69 of 590.
9. **Place.** `virtualflow-2020/text-from-xml.txt`, lines 1 to 60 (the main text and the first three Methods
   sections: parallelisation, workload balancing). Not read: the Methods on reduction of input and output load
   and after (lines 60 to 164). The laboratory results (lines 43 to 48) were passed over.

### What the three have in common, in their own words (no carrying-over)

- All three get their width by **making the tasks independent first** ("carefully exploring interdependencies",
  C1; "there is no direct communication between the processes", C3), and report that what remains serial or
  shared (merge points, synchronisation points, a task list, a shared file system) is what bounds them.
- All three use **far more tasks than workers** (regions at twice the cores, C1; 1,552 and 1,261 tasks for about
  60 workers, C2; collections handed out in bulk, C3) and treat task size as a tuned quantity.
- C1 and C2 both find **many small single instances better than one large multithreaded one**.
- C1 and C2 differ on the boundary: a separate home for boundary items and an exact result (C1), or duplication
  and a 99 % match (C2).

Sought by helper D and not on disk when this session closed: the map-reduce toolkit paper of 2010 (the open
archive answered with a server error), the cluster-computing genomics formats report, the joint-calling paper for
tens of thousands of samples, the workflow engine of the 20,000-sample recompute, the volunteer-computing papers,
the two computational-chemistry workflow systems, and the table of repositories with sizes. Helper D had not
handed back at close; see `FETCH-STATE.md`.

## C, continued: entries of the reading successor (7 December 2026, after the window reset)

Helper D handed back after the lines above were written; its texts are on disk. The entries below were read by the
successor session itself. Places are line numbers of `squeezed.txt` in the source's folder (made by that session
from `text.txt`: blank lines and runs of spaces removed). Two of the PDFs are in two columns and the extracted text
runs the columns together line by line; the quoted words are as they stand in the paper, rejoined.

### C4. The read-processing stages rebuilt on a cluster engine: no global header, a schema as the one interface, the stages chained in memory (folders `adam-2013`, `nothaft-sigmod-2015`; Massie, Nothaft and others, Berkeley; technical report 2013, SIGMOD 2015)

1. **The job.** The stages between alignment and calling: sort the reads by position, mark duplicate reads,
   recalibrate the quality scores, realign locally. In the standard toolkit on one high-coverage genome these
   took 13 h, 9 h and 32 h, with 8 h of calling, 62 h in all (report, lines 140 to 147); the whole pipeline is
   measured at 90 to 130 hours end to end, and once alignment and calling had been made 5 to 10 times faster by
   others, "the pre-processing stages [are] the performance bottleneck": about 35 hours on one large machine
   (paper, lines 368 to 379).
2. **Where the time went before, in the authors' analysis.**
   - Each stage "read[s] in a SAM/BAM file, perform[s] a bit of processing, and write[s] the data to disk as a new
     SAM/BAM file": "performance is limited by disk bandwidth" (report, lines 194 to 198).
   - The file format has one central header: it "is difficult to use in multiprocessing environments due to its
     use of a centralized header"; the existing cluster adaptation "notes that it's scalability is limited to ...
     less than eight machines" (report, lines 105 to 110).
   - The toolkit uses map-reduce "as a programming abstraction, it does not use map-reduce as an execution
     strategy. To run [it] across a cluster, organizations use workflow management systems for sharding and
     persisting intermediate data, and managing failures and retries. This ad hoc approach is a source of
     inefficiency during execution: since the execution system cannot pipeline jobs together, iterative stages
     ... must spill to disk and become bottlenecked by I/O" (paper, lines 132 to 144).
   - Running unmodified older tools under a cluster framework "does achieve speedups, but does not attack
     overhead. High overhead occurs due to duplicated loading of indices and poor broadcast performance" (paper,
     lines 146 to 151).
   - Reordering the stages to cut data movement is not open: "reversing the order of realignment and base quality
     score recalibration will change the inferred quality score distribution" (paper, lines 153 to 161).
3. **What it does instead.**
   - **The stages are chained in memory.** One file is read at the start and one written at the end: "The four read
     processing stages can then be chained together, eliminating three long writes to disk and an additional
     three long reads from disk. The stages themselves cannot be performed in parallel, but the operations inside
     each stage are data parallel" (report, lines 199 to 205; lines 534 to 543).
   - **No global information in the file.** "We remove the file header ... and instead distribute these values
     across all of the records stored. This dissemination eliminates global information and makes the file much
     simpler to distribute across machines"; the header "can be reproduced from every single record"; because the
     store keeps repeated values once, this "has a negligible cost in terms of file size" (report, lines 329 to
     338). The paper's name for it: "a denormalized schema to achieve O(1) parallel access to metadata" (paper,
     line 97).
   - **Storage cut evenly into independent groups when it is written.** The store "writes data to disk in
     regularly sized row groups", which "allows parallelism across rows by enabling the columnar store to be split
     into independent groups of reads" (report, lines 337 to 341), "without consulting metadata or checking for a
     file split" (paper, lines 723 to 725). Measured: 116 partitions, mean 105 MB, standard deviation 7.4 MB, one
     partition outside 105 to 110 MB (paper, lines 659 to 663). The older adaptation "must guess the proper
     partitioning when splitting files": on 16 machines with 1 GB each, imbalances of one split size (128 MB) "can
     lead to 40% differences in loading between nodes" (report, lines 595 to 607).
   - **A schema as the single interface ("narrow waist").** Seven layers (physical storage, data distribution,
     materialised data, schema, evidence access, presentation, application); everything above the schema is
     independent of everything below it (report, lines 210 to 243; paper, lines 170 to 205). The authors call
     the explicit schema "the greatest contribution" (report, lines 289 to 291).
   - **Read only what the computation needs.** Projection (read some fields only) and predicate pushdown (read the
     fields the filter needs, then the whole record only if it passes) (report, lines 294 to 322, 616 to 626).
   - **Shared structures are not modified in parallel.** "Instead of having data structures that are modified in
     parallel, we restructure our algorithms so that we only touch data structures from a single thread, and then
     merge structures in a reduce phase" (paper, lines 420 to 428). The recalibration table is such an aggregate:
     table plus read, table plus table (report, lines 942 to 955).
   - **Nothing large is sent to every worker.** The older algorithms "require the reference genome to be present
     on all nodes"; here the needed part of it is carried inside each read, which "allows us to avoid broadcasting
     the reference, and provides O(1) lookup" (paper, lines 409 to 418).
   - **Work that would pile on one worker is spread at random.** Stragglers "occur due to a large amount of reads
     that either do not associate to a realignment target, or that are unaligned"; these are "manually
     randomiz[ed]" over the partitions (paper, lines 430 to 437, 592 to 595).
   - **Joins along the coordinate.** Data "localized to a single genomic region ... can be processed independently
     from the data localized to a different region, as long as the regions are far enough apart" (paper, lines
     465 to 469). Two joins: one sends the set of non-overlapping hulls to every worker; the other repartitions
     and sorts both sides, and "replicate[s] keys that cross partition boundaries into both partitions" (paper,
     lines 454 to 457, 481 to 518). For local realignment, targets are merged until "no two targets overlap", so
     that every read belongs to "either one or zero" targets and is realigned once (report, lines 1000 to 1006).
4. **The law it states about layout rules.** A rule about the order of data on disk that tools rely on and nobody
   writes down ("stack smashing") buys speed and costs correctness: such invariants "are rarely made explicit,
   which can lead to functional errors when composing multiple tools into a pipeline and necessitate slow
   sorting stages" (paper, lines 71 to 80). Found by rebuilding without the rule: the standard duplicate marker
   "mishandles" pairs whose ends lie on different chromosomes because its traversal "is restricted to processing
   linearly sorted alignments" (paper, lines 341 to 348); and the standard recalibration differs from the rebuilt
   one in 5,000 of 180 billion bases (under 0.0001 %), "an error in the [standard tool] caused by a sort order
   invariant" (paper, lines 381 to 395).
5. **Sizes and conditions.**
   - 2013 report, one 60-fold genome (250 GB): sort 17 h 44 min with the standard single-threaded tool on one
     machine; 8 h 56 min rebuilt on the same machine; 33 min on 32 machines; 21 min on 100 machines. Duplicate
     marking 20 h 6 min against 29 min on 100 machines. A count of flags 25 min 24 s against 46 s on 32 machines
     (lines 750 to 790). The report's summary: "50x speedup on a 100 node computing cluster" (lines 62 to 67).
   - Where the 33 minutes went: the sort itself 1 min 37 s, the mapping 1 min 48 s, "the remainder of the time,
     29 min 25 secs, was spent writing the results"; 1,586 tasks (report, lines 759 to 765).
   - The number of tasks is a tuned quantity: on the 32 machines, 500-way parallelism took 47 min 10 s and 48-way
     32 min 38 s, because "32 CPUs contend for access to the two disks in each" machine (report, lines 786 to 810).
   - 2015 paper, the four stages and the flag count: on one machine "within 7% of the state of the art";
     "superlinear speedup when increasing the cluster size by 8-16x, and near linear speedup" to 128 machines and
     1,024 cores; 28 times faster overall and 63 % cheaper ($214.39 against $78.92 for the run) (lines 530 to
     542, 565 to 587). It is dearer than the best single-machine tool for the sort and the duplicate marking and
     cheaper for the rest (lines 569 to 574).
   - **A small job gets slower with more machines.** The flag count "executes in two minutes on a single node ...
     When running on the 128 machine cluster, approximately 75% of the runtime was spent scheduling and
     broadcasting the task to be run" (paper, lines 597 to 604).
   - Reading less: 8 times faster with the smallest projection, 2 times with a modest one (report, lines 609 to
     615); 1.7 times by leaving out the one field that holds 60 % of the bytes, 1.3 times by a filter that passes
     half the records, up to 4.4 times combined (paper, lines 683 to 716). Pushdown against filtering afterwards:
     1.0 when nothing is filtered, about 1.6 when 87.5 % is (report, lines 657 to 665). Files 25 % smaller than
     the standard compressed format; the format that drops data reaches 2 times (paper, lines 648 to 676).
   - The same architecture on an astronomy image mosaic: 2.8, 5.7 and 8.9 times faster than the message-passing
     program on 1, 4 and 16 machines; the older program "is bound by contention when trying to write all output
     to a single file in a shared file system" and reads every input whole to use "a small portion" (paper, lines
     413 to 429, 596 to 611, 626 to 633).
6. **What it depends on.** An engine that keeps data in memory between stages and re-creates lost parts; operations
   inside a stage that are data parallel; records that carry their own metadata; a store that keeps a repeated
   value once.
7. **What it cannot do, with the case.** The stages stay in sequence. Writing is the weak side of the store: in the
   test "we write the same amount of data as we read", and writing took most of the wall time (paper, lines 545
   to 556; report, lines 759 to 765). Pushdown does not pay when very little is wanted: then "accessing the data
   as a flat file with a predicate is likely not the most efficient access pattern", an index is (report, lines
   641 to 650). The repeated metadata that costs nothing on disk makes data "consume significantly more space in
   memory than on disk" (paper, lines 751 to 757). In 2013 two of the four stages were "not yet ... fully
   validated for correctness" (report, lines 840 to 844). Keeping every stage's output would allow redoing from a
   stage; the chained form gives that up: the trade "makes sense if the cost of keeping data on disk and
   reloading it later is lower than the cost of recomputing" (report, lines 557 to 563).
8. **Place.** `adam-2013/squeezed.txt`, lines 1 to 1180 (the whole report with its three appendices; the reference
   list was not read). `nothaft-sigmod-2015/squeezed.txt`, lines 1 to 796 (the whole body). Not read: the paper's
   appendices B to E, which follow its reference list (the schemas, the distributed algorithm for the hulls, the
   set-up of the experiments), and the two longer texts by the same group (`adam-avocado-2015`,
   `nothaft-thesis-2017`).

### C5. A workflow engine at 20,000 samples on machines that can be taken away (folder `toil-2017`; Vivian and others, Nature Biotechnology 2017, a letter; author manuscript)

1. **The job.** One script computes expression values for 19,952 samples of four studies, 108 terabytes (lines
   313 to 322).
2. **What it does** (lines 241 to 287). A workflow is a set of jobs with dependencies between their inputs and
   outputs; it may be declared beforehand or "generated dynamically, so that jobs can define further jobs during
   execution". A leader hands jobs to workers. "To reduce pressure on the leader, workers can decide whether they
   are capable of running jobs immediately downstream to their assigned task (in terms of resource requirements
   and workflow dependencies)." Intermediate files and checkpoints live in a "job store" outside the workers.
   "successive jobs that share files are scheduled on a single node, and caching prevents the need for repeated
   transfers from the job store." Each job states its need of cores, memory and local storage. Services (a
   database, a cluster engine) can be started and ended inside a workflow.
3. **The law it relies on.** "workflows can be resumed after any combination of leader and worker failures. This
   robustness enables workflows to use low-cost machines that can be terminated by the provider at short notice"
   (lines 280 to 285): the ability to lose any worker at any time is what is exchanged for price.
4. **Sizes and conditions.** About 32,000 cores; 90 hours of wall time; 368,000 jobs; 1,325,936 core hours; $1.30
   per sample; "an estimated 30-fold reduction in cost, and a similar reduction in time" against the earlier
   standard workflow; 98 % agreement with the earlier pipeline's values at gene level (lines 323 to 327). 99 % of
   the samples were done in under 4 days (lines 226 to 228). The interruptible machines "lowered the cost ...
   2.5-fold, despite encountering over 2,000 premature terminations"; twice every worker was terminated and
   restarted (lines 283 to 285, 300 to 302). Cost per sample rose slightly at 32,000 cores because the engine's
   own demand moved the market price (lines 297 to 300). The data were placed in the same region as the machines
   "to provide optimal bandwidth when scaling to thousands of simultaneous jobs" (lines 343 to 345). The earlier
   pipeline, one sample per machine, would have cost about $800,000; this run cost $26,071, "through the use of
   efficient algorithms ... and Toil": the two causes are not separated (lines 348 to 352).
5. **What it depends on.** Jobs that can be run again from the stored state; a store that outlives every machine;
   samples independent of each other.
6. **What it cannot do.** The letter gives no account of the leader's own limit, of the caching or of the
   scheduling; these are in nine supplementary notes that are not on disk. Workflows of this kind "are I/O bound"
   (line 276).
7. **Place.** `toil-2017/squeezed.txt`, lines 203 to 355 (the whole letter; lines 1 to 202 are the archive page's
   frame and the author list).

### C6. Volunteer computing: hundreds of thousands of unreliable machines on slow links, and a calculation re-posed so that they need not talk to each other (folders `foldingathome-genomeathome`, `foldingathome-beberg-2009`; Larson, Snow, Shirts, Pande, a review of about 2002; Beberg and others 2009)

1. **The problem as the field states it.** The process of interest takes microseconds to seconds; one processor
   simulates about a nanosecond a day: "it would require decades on the fastest modern CPUs" (review, lines 199
   to 209). The usual way of using many processors on one simulation "do[es] not scale to more than tens to
   hundreds of processors with high speed networking", and between volunteers' machines communication "is easily
   thousands of times slower, in both bandwidth and latency" (review, lines 47 to 60). "Just as having 1000
   assistants does not necessarily mean that work will be done 1000 times faster, it is often very difficult to
   subdivide large computational tasks into many smaller independent jobs ... the great challenge ... lies in the
   development of novel algorithms, often requiring new ways to look at old problems" (review, lines 45 to 53).
2. **The law that makes many short runs worth one long one** (review, lines 224 to 252). For a process that waits
   in one basin for a rare fluctuation over a single barrier, the waiting time is exponential, P1(t) = k exp(-kt).
   Run M copies and wait for the first to cross: PM(t) = M k exp(-M k t). "the folding rate for one of the M
   simulations in the ensemble to fold is M times faster than the folding rate for a single simulation. What
   would normally take 30 years on a single CPU could be simulated in 10 days using 1000 CPUs."
   - **Coupled form ("ensemble dynamics"), for several barriers in a row.** "When the first simulation undergoes a
     transition (for example, to an intermediate state), we restart all of the simulations from that intermediate
     state. This essentially reduces the problem to a chain of single barrier crossing problems, each
     characterized by a linear speed-up." In practice each machine runs one 100-picosecond "generation" and
     returns one number (the variance of the energy); if it passes a threshold the server "resets all other
     processors to the newly reported coordinates"; hundreds of generations are run (review, lines 253 to 260,
     338 to 343).
   - **Uncoupled form.** M independent runs; the share that has crossed by time t is F(t) = 1 - exp(-kt), about kt
     for short t. With 1/k = 10 microseconds, one run in a thousand of 10 nanoseconds should cross; "If we
     simulate 10,000 such trajectories, we should observe 10 folding events" (review, lines 261 to 268); the
     rate is read from the slope of the crossed share against time, and "a few folding events in thousands of
     short trajectories are sufficient" (2009, lines 72 to 84). "The distributed parallelism ... is not used to
     speed individual calculations but rather to obtain hundreds or thousands of parallel simulations", a
     statistical sample of which "most do not" fold (2009, lines 64 to 70).
3. **Where the law stops** (review, lines 304 to 327). "There is an upper limit on the number of processors M ...
     no single MD simulation can fold a protein faster than the time it takes to transit the folding barrier."
   With M = 10^10 the protein would not fold in one step. The method assumes that the crossing itself takes
   nanoseconds while the waiting takes microseconds, and the limit can be measured from the scaling: "if our
   simulations of a protein which folds in 10 [microseconds] scale up to 10,000 processors, then the fastest time
   is ~ 1 ns". The uncoupled form "can get stuck in steps that are not rate-limiting experimentally, but are too
   slow computationally", and has "a minimum time that each simulation must complete", which "will greatly impact
   the scalability" (lines 268 to 272). The coupled form speeds the way back as much as the way forward and does
   not avoid traps, only leaves them sooner (lines 284 to 289); and it rests on detecting the transition: where
   that fails, runs "linger in metastable states", and "the identification of transitions is the most difficult
   scientific issue". For independent runs "the meaning of the data is absolutely clear".
4. **The unit of work** (review, lines 150 to 157). "An ideal calculation requires very little memory ... and
   little data transfer (~100K), but a large number of computer cycles (e.g. several hours to a few CPU-days per
   work unit)." Calculations that "on the surface appear to be unsuited ... with algorithmic advances, such as new
   server-side methods, can be rendered amenable".
5. **The system around it** (2009, lines 104 to 221).
   - A client asks an **assignment server** (the one address built into every client; "the global scheduler and
     load-balancer") for a **work server**; gets a work unit from it; fetches the signed computing core the unit
     names; returns the result to the same work server. Assignment weighs which results are most time-critical,
     "which results need the most CPUs", and the client's reliability, bandwidth, memory and version.
   - The work server "generate[s] work units ... and ... accept[s], store[s], log[s], and analyze[s] completed
     work"; where earlier results decide later work, "this planning represents a majority of the computation
     done by a server".
   - **Checkpointing inside the core.** A volunteer's machine "may crash or be turned off at any time. Since work
     units can run for days, checkpointing reduces the amount of work that is lost to several minutes"; adding it
     "is the most significant part of making code that is designed to run on a single system run in a
     distributed system" (lines 128 to 139).
   - **Collection servers**, "the only major architectural addition" in eight years: when a work server is down
     the client returns its result there and asks a live server for more, so clients keep working, and "When the
     server returns, it is not flooded with requests from waiting clients" (lines 198 to 221).
   - The client and the computing core are separate, so the core is replaced without reinstalling (lines 104 to
     108, 163 to 168). Results are signed so that altered data is detected (review, lines 131 to 140).
   - **Results steer the next work.** Each element of the rate matrix between states "can be efficiently tested
     for its impact on the uncertainty of an eigenvalue of interest. This calculation therefore predicts what
     additional simulations would be required"; run, estimate, propose, rebuild, "until the uncertainty is
     reduced to acceptable levels"; the costly regrouping of states is redone "more sparingly" (2009, lines 64
     to 90).
6. **Sizes and conditions.**
   - About 2002: more than 40,000 participants, 10,000 processor-years in about 12 months (review, lines 216 to
     219). On a 100-processor cluster, one microsecond of simulation a week (lines 276 to 283).
   - Checked against measurement: a helix-forming polymer, predicted time constant 10 ns, the same distribution
     of crossing times as ordinary single runs and agreement with experiment; a 20-unit helix 50 plus or minus
     50 ns against about 150 ns measured; a 16-unit hairpin 4.7 plus or minus 2 microseconds against 6 measured,
     folded in more than 20 independent simulations (review, lines 344 to 358, 379 to 381).
   - A second project of the same kind (designing sequences for known shapes; a few processor-hours each, each
     from a random start): over 3,000 processors for 62 days gave 187,342 sequences for 253 shapes (review, lines
     445 to 468).
   - February 2009: about 400,000 active machines, about 4,800 teraflops in the paper's own conservative count
     ("in the range of 5 PetaFLOPS sustained"), 70 work servers, hundreds of active projects, more than 350
     terabytes stored; "100-1000x what could be done locally" (2009, lines 14, 160 to 164, 214 to 219, 254 to
     257, 293 to 305: the table's columns run together in the extracted text; only its totals are taken).
7. **What it depends on.** A process whose long time is waiting, not doing; runs that are statistically
   independent; a server that can turn very many short results into the next batch; volunteers (the papers give
   pages to recognition, statistics and trust: lines 225 to 308 of the 2009 paper).
8. **What it cannot do, with the case.** Beyond the limit of item 3: "scaling to more clients is now limited by the
   backend rather than the algorithms employed": the servers that "handle, store, and post-process" the results
   (2009, lines 371 to 378). The data become the problem: a run "produc[es] an enormous set of data (easily
   hundreds of gigabytes) and shifts the focus from accurately reproducing reality to gaining new insight"
   (review, lines 105 to 111). A million tightly linked processors on one simulation would leave "0.01 to 0.001
   atoms per processor"; the review's answer is a hybrid: 1,000 processors per run and 1,000 runs (lines 503 to
   517). Machines are "somewhat unreliable even when running at factory specifications", and errors that corrupt
   memory can go unnoticed (2009, lines 391 to 395 and 336 to 339: one passage, on the planned checking layer,
   split by a column break).
9. **Place.** `foldingathome-genomeathome/squeezed.txt`, lines 1 to 598 (all; the figures themselves are not in
   the text). `foldingathome-beberg-2009/squeezed.txt`, lines 1 to 399 (all).

### C7. Many short independent runs combined into one model of the long-time behaviour (folders `msm-chodera-noe-2014`, `msm-schwantes-2014`; two reviews of 2014)

1. **What is built.** Two objects: a division of the space of configurations into n disjoint states, and a matrix
   of conditional probabilities of going from state i to state j within a fixed interval, the lag time:
   P_ij(tau) = Prob(x at t + tau is in S_j, given x at t is in S_i) (Chodera and Noe, lines 76 to 80).
2. **The law.** The matrix holds only conditional probabilities, "which can be computed from short trajectories of
   length ~ tau, usually orders of magnitude shorter than the longest relaxation timescales"; yet the long-run
   distribution over states follows from it (pi P = pi), and the slow time scales from its eigenvalues,
   t_i = -tau / ln |lambda_i(tau)|. The model "correctly recovers the equilibrium thermodynamic and kinetic
   properties of the system, even if the short trajectories used to construct it were not initiated from
   equilibrium" (lines 84 to 88). So: "While this cluster cannot simulate one long millisecond trajectory in
   three months, MSMs allow the use of these [short] trajectories to describe phenomenon on the millisecond
   timescale" (Schwantes, lines 294 to 303).
3. **The two errors and their trade** (Chodera and Noe, lines 104 to 107, 121; Schwantes, lines 109 to 145).
   - Systematic: too coarse a division, or too short a lag, **always underestimates** the slow time scales (a
     variational principle: the estimate is exact only when the true slow modes are used as the basis); the error
     falls only as 1/tau.
   - Statistical: "a fine partitioning will minimize approximation error, [but] the limited quantity of trajectory
     data means that fine partitionings will increase statistical error".
   - Where fineness is needed: a good division "finely partitions phase space particularly in the regions where
     the dominant eigenfunctions change rapidly, such as transition regions or energy barriers. Unfortunately,
     these barrier regions are precisely the areas that are most poorly sampled."
   - The aim changed: not states that last longest, but the smallest error in the slow modes. In a two-well case,
     adding divisions near the top of the barrier "will reduce the discrete state lifetimes but actually increase
     the approximation accuracy" (Chodera and Noe, lines 96 to 98).
   - Merging fine states into a few afterwards "will degrade the approximation quality ... and potentially lead to
     vastly underestimated timescales" (lines 117 to 119); the other review "discourage[s] its use", because the
     fine model it rests on "is purposely estimated subject to large statistical errors" (Schwantes, lines 172 to
     184).
4. **How the pieces are joined.** Counts of transitions are pooled over all runs; the matrix "is only estimated
   over the largest connected subset of states"; the uncertainty is carried by sampling all matrices consistent
   with the counts (Chodera and Noe, lines 113 to 114). Coordinates are first reduced to the slowest-changing
   combinations, so that fast, irrelevant motion does not multiply the states (Schwantes, lines 130 to 142; the
   case: a small molecule free in water makes "many unbound states" that only add error, lines 148 to 165).
5. **Runs in waves, each wave started from the model of the last.** "The starting conformations for the second and
   third wave were selected by uniformly sampling states from an MSM built on the previous waves ... this
   technique provides a framework for efficiently covering all of phase space with many, relatively short
   simulations" (Schwantes, lines 236 to 243).
6. **Sizes and conditions.** Over 2 milliseconds in total from "tens of thousands of individual MD trajectories,
   each with a mean length of 10 ns", where "no individual MD trajectory traversed the full activation pathway"
   (Schwantes, lines 221 to 234); 100 microseconds over hundreds of runs none longer than 500 ns (lines 208 to
   212); over 30 milliseconds in total for one small protein (Chodera and Noe, line 129). 100 graphics
   processors give 10 microseconds a day in total, a millisecond in three months (Schwantes, lines 297 to 300).
   Fine models of folding use "tens of thousands of small states" (lines 161 to 165). "collecting many short
   trajectories is substantially easier than generating a few long trajectories" (lines 232 to 234).
7. **What it depends on.** Dynamics that forget their past within the lag time once the state is known; runs that
   between them connect the states; a division into states; a system that is reversible and has one long-run
   distribution (Schwantes, lines 47 to 49).
8. **What it cannot do.** The division into states "is not a solved problem ... no consensus has emerged ...
   these clustering schemes rest on heuristic foundations"; even the number of states is hard to choose
   (Schwantes, lines 88 to 108, 131 to 145). Steering the sampling automatically: "an automatic and unsupervised
   realization of such an adaptive sampling procedure that works reliably for complex biomolecular systems
   remains elusive" (Chodera and Noe, lines 150 to 151). And raw computing power alone gives "anecdotal
   observations": "quantitative analysis has increasingly become a limiting factor" (Chodera and Noe, line 128;
   Schwantes, lines 44 to 46).
9. **Place.** `msm-chodera-noe-2014/squeezed.txt`, lines 71 to 159 (the whole review; long lines, one paragraph
   each). `msm-schwantes-2014/squeezed.txt`, lines 1 to 282 (the whole text; two columns run together).

### C3, added: the rest of the screening platform's Methods (folder `virtualflow-2020`, `text-from-xml.txt`)

1. **Input and output load is the second shared thing** (line 61). "The limit of the I/O capacities of a cluster can
   be easily reached if many small processes that individually handle their I/O and use the shared file system
   are running in parallel ... and can easily lead to crashing the cluster file system." The platform does "most
   I/O operations on the local temporary file systems of the computing nodes" (memory-backed drives); "The final
   output files are then stored in batches at large time intervals on the permanent cluster file system."
2. **The time law** (lines 65 to 69). T is about P N / C: time per item times number of items over number of
   processors. P is about (E theta + zeta) / eta: a fixed set-up time per item (zeta) plus thoroughness (E) times
   the time per unit of thoroughness (theta), over relative processor speed. Typical first stage: P about 5
   seconds at the fastest setting; 5,000 processors screen 100 million items in about 30 hours.
3. **Several cheap tries in place of one thorough one** (lines 71 to 72). Time is linear in the thoroughness
   setting. Because the search inside each item is probabilistic, "the results of separate iterations with the
   same starting set-up can differ. This circumstance can be beneficial as it can be more efficient to carry out
   multiple less exhaustive docking iterations than to run one highly exhaustive iteration"; the platform runs
   "multiple replicas per docking scenario". In the reported screen: stage 1 at the lowest thoroughness; stage 2
   with a more flexible model, two programs and two replicas each (lines 78 to 79, 162).
4. **The hierarchy drawn** (line 124). Machines hold cores; the cluster's own manager runs jobs over several
   machines; a job runs job steps; a job step runs queues, "often ... on each CPU core one queue". "The
   hierarchical multi-organization is required to allow [it] to run on any type of cluster, from the largest
   supercomputers (which often require that a single job employs multiple nodes) to very small clusters". The
   central list of collections is "distributed among the queues (into local task lists) by a workload balancer at
   the beginning of each job"; a job "automatically start[s] successive jobs" when it ends.
5. **Sizes added.** The preparation module was measured up to 20,000 cores (line 63). Where a preparation step
   fails with the first program, a second program is the fallback (line 63). An earlier screening program "was
   shown to exhibit near-linear scaling only up to 256 cores" (line 130). The scores of the best 50 improve with
   the size of the library from 0.1 to 1,000 million, the sampling repeated five times (line 162). The platform
   is "mainly written in Bash", which "has essentially no computational overhead" (line 118).
6. **Place.** Lines 60 to 79, 117 to 131, 157 to 162. With the first entry this is the whole paper except lines 80
   to 116 (the laboratory assays), which were passed over.

## B, continued: a planning suite as deployed (entry of the reading successor)

### B3. An open suite around the one-step proposer: several proposers at once, an interactive and an automatic mode, and ranking of what the search returns (folder `plan-askcos`; Tu, Coley and others, MIT, preprint of January 2025)

Read for the search and the organisation only. No reaction content is recorded; the sections on recommending
conditions and predicting outcomes (lines 317 to 408) were passed over.

1. **The core** (lines 151 to 166). Given a target, one or several one-step models propose candidate precursors;
   "A fast plausibility filter" (the in-scope filter of B1) "removes unlikely precursors"; the rest are re-ranked
   by whether they can be bought and by complexity; then optional steps: near-identical suggestions are clustered
   "to return a diverse set"; validity checks; automatic flags for steps with a known kind of ambiguity.
2. **Several proposers of different kinds, combined** (lines 240 to 265). Four kinds of one-step model (ranking of
   known patterns; two kinds of free generation; retrieval by likeness to precedents). "Each model may exhibit
   distinct strengths and failure modes not reflected in their quantitative performance on standard benchmark
   tasks ... when multiple models recommend the same precursors, this can be interpreted as a sign of
   confidence in that recommendation." They are "queried in sequence and combined results are de-duplicated";
   where several agree, their supporting records are merged.
3. **Two modes** (lines 230 to 237, 267 to 276, 304 to 316).
   - Interactive: after each expansion "it is up to the user to decide which molecule node(s) to expand
     further"; the user may add their own precursor or ban one from all later searches.
   - Automatic (the Tree Builder): "more convenient, particularly when there are many target molecules ...
     searches can be run for thousands of targets through asynchronous requests, albeit at the expense of losing
     explicit control on the direction of expansion." Each round: select a node, expand it one step, add the new
     hypothetical steps; stop when a route is found in which every starting material can be bought, or at a
     limit.
4. **The search as built** (lines 574 to 591, 605 to 607). Two algorithms can be chosen: tree search with an
   upper confidence bound, and the best-first search of B2. The first differs from B1: "we do not use a rollout
   phase". A node's score is an exploitation term (the proposer's own score for the step times the average
   buyability of its children: 1.0 if buyable, 0.0 if not) plus a weighted exploration term from the visit
   counts of the node and of its parent (the typeset formula is broken in the extracted text). The loop is
   select, expand, update; afterwards "A path enumeration phase identifies all synthesis pathways in the search
   tree"; optionally the search ends at the first viable pathway.
5. **After the search: too many answers** (lines 409 to 438). "a new challenge arises: to identify the routes that
   best satisfy a chemist's goals, not merely to identify any route. It is impractical to triage routes manually
   when the number of suggestions becomes too large." Similar routes are grouped; then scored by cheap measures
   (step count, longest linear sequence, cost of starting materials) and by dearer learned ones, which are
   computed "on-request (rather than automatically due to their computational cost)". "none of the
   aforementioned evaluation criteria is perfect or sufficient on its own". 200 routes are returned by default.
6. **Sizes and conditions.** Published first-choice accuracy of the one-step models on two standard sets: between
   about 33 % and 53 %; within the first ten: between about 56 % and 85 % (Table 1, lines 277 to 293; the rows
   run together in the extracted text, so only the range is taken). A search is limited to 5,000 chemical nodes
   in the tree and stops against a catalogue of "a few hundred thousand" buyable items (lines 493 to 497). One
   use: 222 thousand candidates narrowed to 15.7 thousand by the one-step module alone (lines 471 to 473). No
   success rate and no timing is given in the body: routes "are found for many of the targets"; the case study
   is in a supplement that is not on disk.
7. **What it depends on.** A large record of past steps; a fixed catalogue that defines "done"; for traceability,
   proposers that work from recorded patterns: their suggestions "can be traced back to reaction precedents and
   are therefore somewhat explainable" (lines 198 to 200).
8. **What it cannot do, with the case** (lines 465 to 517). The tools "aim to assist and not replace expert
   chemists"; the models "may recapitulate popular patterns and trends in data ... without understanding the
   underlying physical sciences"; the free-generation proposers "can be creative but to the extent of being
   alchemical, e.g., by inappropriately adding atoms". Automatic planning fails for some targets "even after
   these re-runs" with manual edits; the interactive mode is "particularly well-received ... when automatic tree
   search fails". "The ideal balance between creativity and conservatism is a matter of personal judgment."
   Judging the separation steps a route needs "remains elusive" (lines 424 to 425).
9. **The service design.** Modules are reached through a web page or programmatic endpoints; a deployment can
   switch modules off "to save computational resources" and run behind a firewall (lines 518 to 525). "a major
   backend refactor in late-2023, in which a microservice-based architecture was formalized" made adding a model
   straightforward (lines 529 to 537): its description is in a supplementary section that is not on disk. One
   stated trade: patterns extracted beforehand and stored, "which speeds up inference at the expense of storage"
   (lines 601 to 604).
10. **Place.** `plan-askcos/squeezed.txt`, lines 1 to 316 and 409 to 631. Not read: lines 317 to 408; the
    supplementary sections; `plan-aizynthfinder`.

## C, continued: entries of the third reader (8 December 2026; the systems outside the ranked list)

Read by this session itself (Opus). Places are line numbers of `text.txt` in each source's folder (the extracted
text as it was landed; no new reading text was stored beside it). Where a range is given it runs from the first to
the last line of the passage. The two PMC pages begin with the archive's frame and author list; the PDF texts of
two-column papers run the columns together, and tables come through with their columns mixed: where that is so,
only the figures that could be assigned without doubt are taken, and the entry says so.

### C8. A framework that fixes the access patterns and leaves the analysis to a map and a reduce (folder `gatk-2010`; McKenna and others, Genome Research 2010; archive page)

1. **The contract** (lines 115 to 117). "MapReduce divides computations into two separate steps; in the first, the
   larger problem is subdivided into many discrete independent pieces, which are fed to the map function; this is
   followed by the reduce function, joining the map results back into a final product." Calls made at each place
   in the genome independently (finding and typing single-letter variants) sit at the map; calls that gather over
   many places (peak finding over piles of reads) sit at the reduce. The framework is split into **traversals**,
   which divide and prepare the data, and **walkers** (the analysis), which supply only the map and the reduce.
2. **A small fixed set of access patterns** (lines 117 to 127). "Since many analysis methods ... have similar
   access patterns, the GATK can provide a small but nearly comprehensive set of traversal types that satisfy the
   data access needs of the majority of analysis tools. The small number of these traversal types, shared among
   many tools, enables the core ... team to optimize each traversal for correctness, stability, CPU performance,
   and memory footprint and in many cases allows them to automatically parallelize calculations." Two in use: by
   each read (each read passed "once and only once", with the reference letters it covers), and by each place
   (all reads covering one place, the reference letter there and all annotations ordered by place; "the most
   commonly used"). Patterns over several places at once are "not implemented ... with a concomitant increase in
   memory requirements" (line 127).
3. **Shards** (lines 128 to 130). The data are cut into "multikilobase-size pieces ... 'shards'. Exact shard sizes
   are calculated by the GATK engine and are based on the underlying storage characteristics of the BAM and the
   demands on the system." Each shard carries everything for its stretch: reference, annotations, reads. "The
   sharding system is agnostic to the underlying file system or overarching execution manager."
4. **Three forms of parallel work** (lines 131 to 137). (a) The user names intervals (for instance one per
   chromosome) and sends each to its own instance on a cluster scheduler. (b) Automatic shared-memory work on one
   machine: a walker that implements a tree-reduce (merge two reduce results) lets the engine run several
   traversal-and-walker instances and merge their results; "the GATK is able to ensure correct serial reassembly
   of the results from multiple threads in reference-based order." (c) Input files merged on the fly without
   changing them, with the origin of each read kept (line 133).
5. **Sizes and conditions.** A depth-of-coverage tool in 83 lines of code; a simple genotyper in 57 lines (lines
   145, 155). The genotyper on one chromosome of one deep-coverage sample: 863 minutes on one processor for about
   247 million places (line 155); with 12 processors "only slightly more than one-twelfth the time"; with the
   distributed form, gains in elapsed time "out to 50 processors" (lines 159 to 160). Accuracy of that simple
   genotyper: 315,202 variants on the chromosome, 81.70 % in the public catalogue against an expected 90 %
   (many false calls), 99.76 % agreement overall and 99.84 % at the reference panel's sites (line 163). Shared
   memory runs on one 16-processor server with 128 GB (line 137).
6. **What it depends on.** Input sorted by place and indexed; calculations that are independent per place or per
   read, or whose results can be merged two at a time in order.
7. **What it cannot do, with the case.** The traversals do not cover patterns over several places (mate pairs,
   rearrangements across places) without extra memory and look-ahead (lines 127, 130). The paper itself uses map
   and reduce as an interface, not as the execution: C4 item 2 quotes the later critique that the toolkit "does
   not use map-reduce as an execution strategy".
8. **Place.** Lines 103 to 164 (abstract to discussion); lines 1 to 102 are the archive's frame and the authors.

### C9. The same toolkit's cluster tools, deployed and timed by an outside group (folder `gatk-spark-2018`; Tucci, Cala, Steyn, Missier, preprint 2018)

1. **The split-and-merge pattern and its condition** (lines 54 to 59). The usual way: cut the input so that many
   copies of a program run, one per piece, "with a merge step at the end. Clearly, this split-and-merge pattern only
   works when the data chunks can be processed independently of one another." The cluster versions instead hand
   parallelism to the cluster engine and its file system (lines 59 to 65).
2. **A hybrid pipeline** (lines 164 to 190). Only three pre-processing tools existed in the cluster form; the rest
   were wrapped with the engine's "pipe" (each partition passed through a shell command), which works "but not
   efficiently, as pipelining across the steps requires the content of intermediate [datasets] to be written out
   to files and then be read back in". For N samples: one pre-processing run per sample, then one joint discovery
   and one refinement over the batch. The joint step "must process the entire batch of samples, with no parallelism
   available", but its time "is negligible compared to that of pre-processing" (lines 176 to 181).
3. **What stays central** (lines 289 to 315). The programs not ported "cannot be distributed": the first step and
   everything after pre-processing run on the master's machine, so its time is "linear in the number of samples";
   outputs must be moved from the cluster file system back to a local one and back again. "Spark tools appear to be
   designed in isolation, without attempting to eliminate intermediate data passing through HDFS reads and
   writes." The reference had to be copied to every worker's local disk (lines 284 to 289).
4. **Sizes and conditions** (lines 315 to 471). Six exomes, 10.8 to 15.9 GB compressed, mean 13.5 GB; identical
   machines of 8 cores and 55 GB. Share of pre-processing time: alignment with duplicate marking 38 %, quality
   recalibration 11 %, calling 39 %; the rest of the pipeline 12 %. Time per GB nearly the same across settings:
   19.3 against 18.4 min/GB (alignment), 5.6 against 5.3, 20.2 against 19.1 (calling); "no indication that these
   four settings are critical". Adding cores to one machine gave "a nearly ideal speedup" up to 16 cores and no gain
   beyond (32 cores: 175 min). Adding machines: 2 machines of 8 cores, 229 min; 1 machine of 16 cores, 165 min;
   4 of 8, 168 min: scaling out "incurs an overhead that makes it less efficient than scaling up". A closed
   commercial service did the same steps in 77 min against the best 446 min here, at about 18.61 against an
   estimated 28 (pounds) for the six samples.
5. **What it cannot do.** The authors call the result preliminary (beta tools; one library fault made calling on
   16 cores "unusually long", lines 416 to 421) and not "economically competitive" for clinical use (lines 484 to
   491).
6. **Place.** Lines 1 to 491 (the whole paper before the acknowledgements); the figure lines 345 to 409 are axis
   labels.

### C10. One analysis moved onto graphics processors: where width pays and where it does not (folder `parabricks-bmc-2023`; O'Connell and others, BMC Bioinformatics 2023, CC BY; the folder `parabricks-pmc10230726` is the same paper as an archive page and was not read twice)

1. **What is measured** (lines 532 to 618). Six calling pipelines (two for inherited variants, four for tumour
   variants) on one reference sample at 30-fold coverage, each run once on a 32-core machine and with 2, 4 and 8
   graphics processors on two clouds and one on-site cluster. A pipeline is "well optimized for GPUs" if it saves
   both time and cost against the processor-only run (line 532).
2. **Sizes** (lines 22 to 41, 131 to 375). Inherited-variant callers: the main caller from 36 h to 33 min (cloud
   one), 35 min (cloud two), 24 min (on-site), up to 65 times faster; it "scaled linearly with the number of GPUs".
   Tumour callers: speed-ups between 3.7 and 56.8 times by caller and platform, and **not monotone in width**:
   several ran fastest on 4 processors rather than 8, and for one, 8 was "barely faster than using only 2"
   (lines 148 to 153, 450 to 480). Cost: savings up to 63 % to 80 % for the well-fitted callers; for the poorly
   fitted ones the run cost more than on processors (under $9 a sample against up to $30; under $14.5 against up
   to $75), because "the difference in runtimes was not sufficient to offset the extra GPU cost" (lines 333 to
   346). "because the somatic callers did not scale with additional GPUs, the greatest increase in acceleration
   (and thus cost savings) was observed with 2 GPUs" (lines 351 to 356).
3. **A measure of value per width** (lines 430 to 440): "a cost ratio metric by dividing the cost of the workflow by
   the xSpeedup"; the best ratio was 8 processors for the inherited-variant callers and usually 2 to 4 for the
   tumour callers.
4. **Other limits found.** The suite runs on one 8-processor machine only, though the cluster had 48 (lines 676 to
   689); adding host processors shortened runs up to 48 and then "plateaued" (lines 368 to 383); on-site was faster
   than the clouds, which the authors put down to the link between processors and host (lines 515 to 522). Their
   two guesses for the 4-against-8 result: a coded limit of 4, or the message layer "overloaded by adding
   additional GPUs"; untested (lines 473 to 480).
5. **Conditions.** Synthetic tumour data (198 inserted variants), which "could be artifacts of our somatic variant
   sampling design" (lines 440 to 447, 578); one final run recorded per configuration, three on-site; prices of one
   region at the time.
6. **What it states as its rule.** "benchmarking algorithms with a reduced dataset is important before scaling up
   to an entire study" (lines 527 to 532). Combining calls from several callers "can improve accuracy, albeit with
   a slightly higher type I error" (lines 383 to 388).
7. **Place.** Lines 1 to 698 (the whole paper before the acknowledgements); the table at lines 153 to 308 came
   through with its columns mixed, and only figures restated in the text are taken.

### C11. Cutting the slow pieces finer and running them first (folder `adshcspark-2019`; Xiao, Wu, Dong, BMC Bioinformatics 2019, CC BY; archive page)

1. **The fault it addresses** (lines 87 to 88). In the main caller "the most time-consuming step ... PairHMM ...
   takes up to 70% of the total time" (13 % assembly, 17 % traversal and typing). "computation skew ... though the
   size of input file is the same, the running time ... is still significantly different", which "easily causes
   long tail tasks and leads to poor scalability". Cutting by chromosome is unbalanced by length; cutting into equal
   sizes "does not solve the problem of computation skew" (line 104).
2. **The law it uses** (lines 108 to 111). The engine starts "the next task in the task queue ... when there is an
   idle core"; therefore "if the number of data blocks is reasonable and there is no obvious long tail task, the
   whole program is generally load balanced". The aim: find the slow blocks, cut only them, "keep the rest in their
   original partitions".
3. **Predicting the slow blocks cheaply** (lines 111 to 141). The cost of the slow step is O(N x M x R x H)
   (reads, candidate haplotypes, their lengths); computing it needs the first two steps, "at least 20%" more time.
   Instead, one scan of the input counts per block: the span covered, the number of records, the summed lengths of
   insertions and deletions. A block is flagged if it is in any of four tails: the 5 % narrowest span, the 7 %
   widest, the 5 % fewest records, the 7 % most insertions and deletions. "we do not consider priorities among
   above rules": any one flags it.
4. **Recall over precision** (lines 156 to 233). Measured first: the slowest 5 % of blocks take 16.9 % of all time.
   Flagged about 15 % of blocks (84 of 543; 147 of 1,028; 76 of 475; 303 of 2,002); recall of the true slowest 5 %:
   96.4 %, 100 %, 100 %, 99.0 %; precision about 33 %. "we give priority to a high recall rate while allowing a
   certain precision ratio to be sacrificed": cutting a block that was not slow "does not affect the final running
   time much".
5. **Overlaps at the cuts for accuracy** (lines 145, 233 to 245). Because a call at one place depends on reads
   near it, adjacent blocks share a margin. Agreement with the single-machine caller: 99.97 % to 99.99 % with no
   margin; highest at a 512 KB margin and unchanged at 1,024 KB (for instance 99.9828 % to 99.9835 % on the first
   set).
6. **How fine to cut, and when sorting alone suffices** (lines 290 to 361). On one node (32 threads) "only
   sorted" (slow blocks first, not cut) was best: many blocks per thread, so the long tail is absorbed, and
   "excessive blocks will lead to extra scheduling overhead". On 6 nodes (192 threads) cutting each slow block into
   6 and running them first was best: first set 18.4 min against 33.9 min with no preparation and 27.3 min sorted
   only. "Too few segments could not avoid long tail tasks and excessive segments will cause extra overhead."
7. **Sizes and conditions** (lines 153 to 156, 284, 362 to 395). Six nodes, two 8-core processors and 64 GB each,
   1 Gb/s network; four genome files of 59 to 250 GB, 475 to 2,002 blocks of 128 MB. The preparing scan stops
   gaining at 8 threads a node because the network is full (about 120 MB/s). Calling scales about linearly to 96
   threads, then slowly (16 physical cores a node). On one node with 32 threads: 83.8 min against 326.5 min for
   the original multi-threaded caller, whose speed-up stays near 4 after 8 threads. On 6 nodes: 20.7 min at 192
   threads against 28.7 for another cluster caller; the toolkit's own cluster caller ran out of memory above 96
   threads (59.6 min there against 25.0).
8. **What it depends on.** A cheap signal that ranks blocks by cost; a scheduler that pulls tasks in a given order;
   a margin at each cut. The rule thresholds were set on one set and checked on three others of the same kind of
   data (line 194).
9. **Place.** Lines 73 to 430 (abstract to conclusion); lines 1 to 72 are the frame.

### C4, added: the same system four years on, from the author's dissertation (folder `nothaft-thesis-2017`; Nothaft, PhD dissertation, Berkeley 2017; and the appendices of `nothaft-sigmod-2015`)

Places are line numbers of `nothaft-thesis-2017/text.txt`. Read: chapter 1 (lines 292 to 556), chapters 3 to 6
(lines 1005 to 2573), chapters 8 and 9 (lines 2995 to 3379), section 10.1 (lines 3384 to 3517), section 10.3 and
chapter 11 (lines 3610 to 3947). Not read: chapter 2 (background, lines 540 to 1004), chapter 7 (the calling
algorithms, lines 2574 to 2994), section 10.2, the appendices (schemas, commands).

1. **Why the work can be spread at all** (lines 460 to 474). "most genomic analysis tasks map naturally to a
   share-nothing computing architecture": they either "lack data dependencies (unaligned reads, or analyses that
   look at a single genomic locus), or have well defined spatial communication patterns (process data overlapping a
   given locus). These computations can typically be paralellized with minimal communication." Demand: the number
   of genomes sequenced doubles "approximately every seven months", about four times the rate of the transistor law
   (lines 455 to 460).
2. **What breaks the usual "scatter-gather"** (lines 1118 to 1180). Cutting the genome into many equal contiguous
   ranges and processing each alone has three faults: "Due to bias caused by repeated sequences in the genome, we
   cannot achieve optimal load balance with a partitioner that naively partitions the genome into uniformly sized
   ranges"; it needs storage with cheap ranged access into files; and it cannot do work that needs "an all-reduce
   over the data" (the quality recalibration, genome-wide learning). Files are costly to split without an index: a
   splitter must scan for the first valid record after each cut; a high-coverage genome at 128 MB blocks has 500 to
   1,500 splits; one library "does not always pick valid positions to begin reading", and stricter record checks
   brought "the number of false positive record start positions to 0". Output is written through one stream:
   "Serialized I/O creates contention at both ends of the tool"; one efficient tool "is unable to scale beyond 32
   cores".
3. **Hidden ordering rules as a source of error** (lines 1064 to 1118, 1448 to 1455, 2250 to 2290). Tools speed
   themselves up by requiring a sort order or grouping on disk ("stack smashing"); these rules "are rarely explicit
   and vary from tool to tool, pipelines assembled from disparate tools can be brittle". Two cases found: the
   standard duplicate marker and the standard recalibrator "incorrectly process reads ... whose insert size violates
   undocumented invariants that are internal to each tool"; the duplicate marker mishandles pairs whose two reads
   align to different chromosomes because its traversal "is restricted to processing linearly sorted alignments".
   Concordance of the rewritten recalibrator with the standard: "only 5000 of the 180B bases (< 0.0001%) ...
   differ", traced to the standard tool mishandling overlapping pairs (lines 2288 to 2290).
4. **The seven-layer stack with a schema as its waist, as it held up** (lines 1298 to 1420, 1512 to 1603). The
   model borrowed from the network stack: its success "can largely be attributed to the 'narrow waist' ... a new
   protocol ... only needed to implement a single interface". In practice layers 1 and 2 and layers 5 and 6 were
   merged. A lesson on the level of an interface: "If the APIs are specified at too low of a level of abstraction,
   then the implementations of each layer will leak through ... too high ... programmers ... cannot meaningfully
   reason about the performance and semantics of the code" (lines 1512 to 1518). Convenience classes that lazily
   cached costly values were withdrawn from the public interface: it was "very difficult to reason about when a
   state had been calculated, and thus what the performance of a call ... would be" (lines 1580 to 1597).
5. **The reversal on metadata in every record** (lines 1616 to 1626, 1755 to 1790). C4 records the 2013 choice to
   spread the header's values over every record. Four years on: the metadata take "less than 5% of space on disk",
   but a deserialiser may "replicate a string per field per record": "a dataset that was 200GB on disk would balloon
   into more than 5TB in memory ... after the first shuffle". This forced "a major refactor" (about a year and a
   half, lines 3703 to 3705) in which metadata are kept beside the dataset, not in each record; the author's long
   term view: a database for metadata. Nesting one record inside another made range queries "approximately an order
   of magnitude" slower (lines 1688 to 1690).
6. **A converter as one small function per field** (lines 1705 to 1736). Each function converts one field and has
   no shared state, so "any two functions that independently pass their directed tests can be called in a chain
   correctly"; projection falls out by dropping functions.
7. **The region join** (lines 1792 to 1866). Data are tied to places on a one-dimensional coordinate, which "become
   the basis on which data processing is parallelized". Two forms: broadcast (sort the left side, gather it, build
   a search structure, send it to every worker, look up each right record) and shuffle (repartition both sides to
   the same ranges and sort; walk the two in step with a buffer of right records that may still match, pruned as the
   left advances; records that cross a range boundary are copied into both ranges). The broadcast structure went
   from a tree (too costly to serialise) to a flat sorted array with the longest region's length kept, searched by
   bisection and then forward over that length: "inexpensive to (de)serialize"; O(log n) only in the best case.
8. **Maximal non-overlapping regions in parallel** (lines 2427 to 2490; the paper's appendix C, `nothaft-sigmod-2015`
   squeezed lines 1026 to 1060). Each candidate becomes a one-element sorted set; the sets are sorted and folded with
   a merge that only compares the last region of the first set with the first of the second and recurses, so the
   global answer comes from local merges without a sort-and-scan on one machine. The same set serves as the index
   that maps reads to targets and to define partitioning for a join. The paper's other appendices are its schemas
   (B), availability (D) and setup (E), with the reference list run through them.
9. **Running unmodified single-machine tools in parallel ("pipe")** (lines 2052 to 2232). The user gives the command,
   the files each worker needs and the settings; the system reads the reference metadata, cuts aligned data into
   contiguous blocks of the genome (unaligned data are not repartitioned), starts one subprocess per block, streams
   the block in through a formatter on its own thread and reads the output back as an iterator ("pulling", which
   limits what is held in memory). Reference files are copied to each machine; the tools' many index files (seven
   for one aligner, four for another) are expanded from a base path. "This approach is general but not universal":
   it cannot serve tools "that require an all-reduce" (quantification tools, global normalisation) (lines 2085 to
   2092). Cutting by range in the query layer frees it from the file format and from shared file systems, where
   range reads into files are hard on object stores (lines 2197 to 2204). In the author's account this "quick hack"
   became "a significant selling point" (lines 3774 to 3780).
10. **Making an aggregate cheap** (lines 2297 to 2410). The recalibration table is built by mapping each base to a
    (key, count, errors) pair and reducing by key, without mutable shared objects; the estimate per key is (errors
    + 1) / (observations + 2), a binomial with a flat Beta(1, 1) prior. Fixing the covariates at two (from a generic
    set) shrank the key, raised cache hits and doubled the speed of creating covariates; inverting the table once
    per key, not once per base, made each lookup a hash lookup.
11. **Sizes and conditions.**
    - Accuracy on the reference sample against a truth set (lines 3007 to 3066): substitutions recall 99.9 % / 99.6
      % (standard caller / this one), precision 99.0 % / 99.0 %; insertions and deletions recall 99.2 % / 96.1 %,
      precision 98.6 % / 95.3 %; single-node time 35 h 49 min against 7 h 11 min, plus 6 h 36 min for this system's
      realigner (13 h 47 min in all). (The table came through with rows run together; the assignment follows the
      text's own reading that the standard caller is more accurate on insertions and deletions and about 5 times
      slower.) Whole pipeline: a 60-fold genome end to end "in under an hour, at a cost of <$15" in a cloud (lines
      360 to 366, 505 to 510).
    - Strong scaling (lines 3069 to 3105): one to 32 executors on one genome, which "maxes out at a paralellism of
      935 tasks"; "most of the algorithms ... scale linearly", except the recalibration, where "The broadcast
      introduces a serial step that runs for several minutes, as the multiple gigabyte mask table is broadcast to all
      of the nodes". Against the toolkit's cluster forms: 1.4 times (recalibration), 1.1 times (duplicates); input
      grouped by fragment removes one shuffle from duplicate marking (also lines 1653 to 1655: "reduce the cost of
      duplicate marking by 50%").
    - Storage (lines 3111 to 3160): reads 20 % smaller than the binary standard (the reference-based format 43 %, at
      2 to 3 times slower encoding); annotations 20 %, coverage 45 % smaller; variants about 10 % larger than
      compressed text.
    - **The cohort recompute** (lines 3163 to 3379): 270 genomes at about 40-fold coverage on 55 nodes (two 8-core
      processors, 256 GB, four disks each, 1 Gb/s network); nine days in all, "an average elapsed processing time of
      48 minutes per sample". Alignment had the lowest disk use (CPU-bound, "our only shuffle-free phase"); the
      coverage step left cores idle because its jobs were short (under 5 minutes a sample): "our resource
      utilization is limited by scheduling". Joint calling failed in its first two forms: discovered variants grow
      fast with cohort size (after about ten samples each new sample adds about fifty thousand), so they could no
      longer be broadcast, and the shuffle form suffered "an unacceptably large performance penalty due to skew in
      the reads". The per-base output was 10.8 TB (about 40 GB a sample). A single-pass joint step wrote a 17 TB
      shuffle that then failed on read with time-outs; split into three jobs with the middle one run per sample, the
      shuffle fell to about 500 GB and the run completed. "it seems less than ideal as a workflow".
12. **What the author says went wrong, in his words** (lines 3689 to 3907). Schema memory bloat made the stages
    "unstable unless we provided ADAM with an extremely large amount of memory"; a query pattern that put all reads
    at one place into one partition "caused failures when we encountered data with pathologically high coverage"
    and forced a six-month rewrite of the caller. The scope was widened before the first kernels were hardened: "the
    biggest barrier to adoption ... was that we failed to deliver concrete wins that users could deploy early on";
    "We would have benefited from reducing our scope down even further". Export back to the standard formats came
    only in 2016 and an end-to-end pipeline in early 2017. Tying the implementation to one serialisation library
    "burned us in the long run": the memory cost of a record "would vary by up to an order of magnitude" between
    disk and wire. An interface that made users name an indexed file or a storage predicate "precluded us from
    optimizing the query execution". Performance faults, not errors, were the hard ones to find: "many issues with
    work imbalance are due to pathological regions in the genome where a repeat or a section of low-complexity
    sequence cause several orders of magnitude increased coverage" (lines 3484 to 3515). Over 90,000 lines from more
    than 75 contributors, but "a core cast of 3-5 contributors" at any time (lines 3676, 3921 to 3923).
13. **Planned, not measured** (lines 3406 to 3462, 3610 to 3654). Keeping knowledge that data are already sorted, so
    a join can skip its shuffle: boundary records moved by a first pass to the end of the previous partition instead
    of being copied; sorted and unsorted forms as separate types, so a method offers its fast path only where order
    is known. Hardware: a library of the pre-processing stages for programmable chips with "a 2-10x performance
    improvement" over the cluster library (stated, no conditions given).
14. **What it depends on.** Work that is local in the genome's coordinate or can be merged by key; a cluster engine
    that pipelines stages in memory; reference files present on every worker; for joint steps, a way round the
    growth of shared data with the number of samples.

### C12. A workflow system for millions of medium jobs over years: workers pull from one database, jobs change the graph as they run, failures are found by a heartbeat (folder `fireworks-2015`; Jain and others, Concurrency and Computation 2015, author manuscript)

1. **The kind of work** (lines 50 to 77). "high-throughput" computing: "the sheer number of calculations" grows,
   not the cost of each, and "jobs are continuously added over long time frames". One project uses "tens of
   millions of total CPU-hours per year", each calculation about 100 to 1,000 CPU-hours. The problems named:
   millions of jobs with dependencies over long periods across several machines; "failure tracking, recovery, and
   provenance are paramount"; supercomputing centres built "for executing small numbers of massively parallel
   simulations rather than very large numbers of smaller tasks"; and decisions on parameters that "must often be
   made algorithmically without explicit human intervention".
2. **One store, workers that pull** (lines 106 to 141, 205 to 217). A database (the "LaunchPad") holds every
   workflow as a document; workers ("FireWorkers") "request jobs" from it: (i) pull a job, (ii) make a folder,
   (iii) run its tasks, (iv) update the state of the job and its dependants. "Each execution ... completes a single
   step in the workflow." The coupling is weak, so the same job runs on any worker ("write-once, execute-anywhere").
   Every item can be queried, and queries feed commands: "rerun all Fireworks with a particular parameter range" or
   "rerun all failed jobs that were updated in the last 3 days" (lines 212 to 217, 1005 to 1012), so that "one can
   maintain and update workflows fluidly over the course of years".
3. **The workflow** (lines 141 to 205). A directed acyclic graph of jobs; each job a sequence of tasks (single
   functions) and a document of inputs; the graph document "contains no control logic"; control comes from what a
   task returns. A worker may name categories or a query to restrict what it pulls (lines 225 to 240).
4. **Jobs that change the graph while it runs** (lines 326 to 390). A task returns an action: pass data to the
   children; modify their inputs; cancel the children (restartable); skip the rest of this job; store data; add new
   workflows (with cancelling, a branch); or a **detour**: insert further workflows before the original children,
   "to handle an exception and implement a 'self-healing' workflow". So "the user need not define the full Workflow
   at the time of creation". The authors' reason against fixed graphs: they "constrain the user to workflows that
   can be fully defined at the time of creation" (lines 920 to 937).
5. **Three kinds of failure and how each is found** (lines 286 to 326). "built on the premise that jobs will fail
   for myriad reasons". Soft (the task raises an error): the job is marked failed with its trace stored, to be
   searched, fixed and rerun with its dependants. Hard (the machine or memory dies without warning): a separate
   thread sends a **heartbeat**; a job whose heartbeat stops is a "lost run", to be marked failed or rerun. Queue
   loss (an operator flushes the queue): jobs stuck longer than a set period (for instance several weeks) are
   resubmitted. Failure rate of the codes run "with standard settings over arbitrary materials and molecules":
   about 10 % (lines 927 to 930).
6. **Duplicate detection by equality of the job document** (lines 448 to 495). Before running, a job looks for
   another with the same input document; if one has completed or is running, it is not run: its launch data and
   full output are copied, its actions applied: "completely simulated running of the duplicated Firework without
   applying any additional computing". Condition: "provided that the jobs are themselves deterministic". Equality
   can be loosened by user code (numerical tolerance, ignoring metadata). Against dependency on files: it needs no
   "static and well-planned organization of output files over time" (lines 954 to 968). Several users at several
   institutions can submit without checking what was already computed (lines 949 to 954).
7. **Packing many small jobs into one allocation** (lines 390 to 442). Centres limit queued jobs ("usually less
   than a dozen") and set minimum sizes. The pull step is run in N processes at once (one per core, or one per node
   with the parallel launcher placing each job on its own node); one proxy process alone talks to the database so
   that "approximately 100 processes are currently supported without issue".
8. **Provenance kept by default** (lines 495 to 521): the tasks, their parameters, the full input, machine, times
   and error traces; earlier launches are archived on a rerun. Not kept: the versions of the code ("by no means
   complete"). Output files: the first or last lines of chosen files are relayed to the store with the heartbeat,
   so failed jobs can be read from one place; "By pinging more frequently, one can get more frequent updates ...
   with a penalty of increasing database traffic" (lines 562 to 581).
9. **Sizes and conditions.**
   - Overhead per job, empty jobs, 200 to 1,000 jobs a workflow (lines 603 to 661): "always significantly less than 1
     second"; under 0.2 s with several workflows in the store; with one workflow it grows about linearly with size,
     because a workflow-level lock makes workers wait; an earlier O(N squared) growth was removed by loading jobs
     just in time and caching state in the workflow. More workers help one workflow "only when the workflow itself
     contains inherent parallelism".
   - Throughput ceiling with one database node (lines 661 to 715): saturates at 5 to 6.5 jobs a second (300 to 400 a
     minute); packing adds about 20 %. Rule of thumb: utilisation stays high "when the level of concurrency is kept
     at or below the number of seconds per task" (100 concurrent 100-second tasks); over 99 % efficiency for 100 s
     tasks under 1,000 jobs a workflow at low concurrency; "likely not appropriate" for 1-second tasks. Typical use:
     jobs of 600 to 360,000 s on about 50 CPUs, concurrency 50 to about 2,000.
   - In production (lines 726 to 905): one project, over 165,000 workflows and 1.1 million jobs, over 40 million
     CPU-hours, near daily for about 1.5 years; another, over 10 million CPU-hours; in all over 50 million
     (line 19). One workflow: one 250 CPU-hour step, then 24 runs added by the first step's action and run in
     parallel (about 300 CPU-hours each, 250 at once of 48 cores), a fit that waits for all 24, consistency checks,
     and an automatic resubmission with other parameters for those that fail a check; over 1,200 materials. A
     detour fixes a known calculation fault (an "imaginary frequency") by rule, where by hand it meant reading output
     files: impossible "with tens or hundreds of thousands of molecules that involve thousands of such failures";
     error statistics from the store "prioritize the most egregious failures" (lines 819 to 853). Weeks-long
     simulations under 8-hour wall times: each job checkpoints before its limit and adds its own continuation; by
     hand, 4 temperatures x 3 restarts a day x 7 days at 5 minutes each is 7 hours of a person per system
     (lines 855 to 888).
10. **What it depends on.** A network path from every worker to the one database (an offline mode passes jobs and
    results through files via a node that has the path, lines 581 to 603); deterministic jobs for duplicate
    detection; jobs long against the overhead.
11. **What it cannot do, with the case.** The throughput ceiling above (one database node; scaling it "may
    provide a path"); "the major limitation" in practice is pull from a central database through strict network
    security (lines 1028 to 1035); control logic needs code in one language; data movement is explicit, never
    automatic (lines 1042 to 1056); matching jobs to resources is "explicit and less flexible" than a matchmaking
    service (lines 233 to 240); the web front end only reports.
12. **Place.** `fireworks-2015/text.txt`, lines 1 to 1158 (the whole paper with its code examples; the reference
    list begins at line 1159).

## C, continued: entries of the fourth reader (8 December 2026; the source archives of the parallel systems)

Places are paths inside each archive under `research-runs\kit-redo-2026-12-07\published-systems\repos\<name>\<name>.zip`
(print a file with `unzip -p <zip> <path>`), with the function or class and, where given, the line numbers of the
file as stored. Only the files where each system's architecture lives were read; each entry names them. The code is
the default branch as downloaded on 7 December 2026, not the version the papers describe; where code and paper
differ, the entry says so.

### C12, added: the workflow system's code (archive `fireworks`; files `fireworks-main/fireworks/core/rocket_launcher.py`, `core/rocket.py`, `features/multi_launcher.py`, `features/dupefinder.py` whole; `core/launchpad.py` and `core/firework.py` in the parts named; `fw_config.py` the constants)

1. **The worker loop** (`core/rocket_launcher.py`, `rapidfire`). A worker repeats: ask the store whether a job
   matching its own query is ready (`run_exists`); if so make a fresh dated folder and run one job in it; if
   another is ready at once, pull it without asking again; else wait 0.15 s "for DB to refresh in case we have a
   dynamic WF". When nothing is ready it stops if nothing can become ready (`future_run_exists`), else sleeps
   (default 60 s, `RAPIDFIRE_SLEEP_SECS`) and asks again; a limit on launches, loops or seconds ends it. The worker
   holds no state between jobs; empty folders of jobs that never ran are removed.
2. **Taking a job is one atomic write** (`core/launchpad.py` `_get_a_fw_to_run`, lines 1118 to 1196; `checkout_fw`,
   lines 1475 to 1551). One find-and-update on the job collection: state READY plus the worker's own query, sorted by
   priority (descending) then, if set, by creation time (FIFO or FILO), sets state RESERVED; two workers cannot take
   the same job. A job that cannot be decoded (its code is missing) is marked failed with its trace and the search
   goes on to the next, so one bad job does not stop the queue. Then a "launch" record (one per attempt: folder,
   worker, host, state history, trackers) is written, the job set to RUNNING, and the workflow refreshed. A prior
   reservation of the same job is reused rather than a second launch made, because "adding a new Launch is
   problematic from a duplicate run standpoint". The job and launch documents are kept as they were, so that a
   failure while recording the result restores them (`restore_backup_data`).
3. **The state of a job is a rank, and a job's state is its best attempt** (`core/firework.py` `STATE_RANKS`, lines
   234 to 246; `Workflow.refresh`, lines 1103 to 1170). Ranks: ARCHIVED -2, FIZZLED (failed) -1, DEFUSED 0, PAUSED 0,
   WAITING 1, READY 2, RESERVED 3, RUNNING 4, COMPLETED 5. A job is WAITING while any parent is not COMPLETED (or not
   FIZZLED, for a child that declares it accepts failed parents; it then receives the failed parents' documents);
   otherwise its state is that of its highest-ranked attempt, READY if none. When a job's state changes to
   COMPLETED its returned action is applied, and on COMPLETED or FIZZLED each child is refreshed in turn
   (recursion down the graph). The workflow's own state (lines 851 to 891): COMPLETED when every leaf is; FIZZLED
   when a failed job is a leaf or has a child not accepting failed parents; else RUNNING if any job ran.
4. **The actions a job may return** (`core/firework.py` `FWAction`, lines 122 to 175; `apply_action`, lines 892 to
   991; `append_wf`, lines 1019 to 1101). stored data (kept, no effect on control); exit (skip the rest of this job's
   tasks); update or modify the children's inputs, to the direct children or (`propagate`) down to the leaves,
   each child once in a diamond; defuse the children or the whole unfinished workflow; detours, then appended
   workflows with extra parents, then additions. A detour may be added only while every child of the job is still
   WAITING or below ("else the DETOUR is not well defined"); the new jobs carry negative ids until stored, inherit the
   job's children at their leaves, and start WAITING; a duplicated id among the new jobs is an error. Within one job,
   each task's returned changes are applied to the next task's input at once (`core/rocket.py`, the task loop), and
   a task written in another language returns its action as a file in the folder.
5. **The heartbeat and the three timeouts** (`core/rocket.py` `ping_launch`, `start_ping_launch`; `fw_config.py`
   lines 52 to 61). A separate thread touches the launch's state history every `PING_TIME_SECS` = 3,600 s while the
   main thread lives; a final ping is sent at the end. A run is "lost" when RUNNING and not touched for
   `RUN_EXPIRATION_SECS` = 4 x 3,600 s (`detect_lostruns`, lines 1308 to 1462): its job is lost only if every one of
   its attempts is lost or the others are all failed or archived; lost runs may be marked failed and rerun, with an
   optional window on run time (a run that is too short or too long). A RESERVED job not started within
   `RESERVATION_EXPIRATION_SECS` = 14 days has its reservation cancelled (`detect_unreserved`, lines 1267 to 1295).
   The same pass finds the inconsistent case, an attempt already COMPLETED or FIZZLED whose job is still RUNNING
   (the result was written but the graph not updated), and refreshes those workflows. The checker runs when called
   (`maintain`, every 120 s when run without end); nothing in the store runs it by itself.
6. **Checkpoint inside a job** (`core/rocket.py`, the task loop; `Rocket.update_checkpoint`). Before each task the
   task's number and the accumulated stored data and input changes are written to the launch with the ping; a rerun
   in recovery mode starts from that task in the old folder or a copy of it (`_recovery`).
7. **One lock per workflow, waited for with growing pauses** (`core/launchpad.py` `WFLock`, lines 89 to 140;
   `_refresh_wf`, lines 1819 to 1847). Every refresh of a workflow takes a lock field on its document by atomic
   find-and-update; a waiter sleeps ctr/10 s plus up to 0.01 s at random, ctr = 1, 2, 3 ..., and gives up after
   `WFLOCK_EXPIRATION_SECS` = 300 s: by default it raises, and the worker logs that the job "reached final state ...
   but couldn't complete the database update" and names the command that refreshes it by hand (`core/rocket.py`,
   the `LockedWorkflowError` branch); forcing the lock is a setting (`WFLOCK_EXPIRATION_KILL`). An error in the
   refresh other than the lock marks the job and the workflow FIZZLED and raises.
8. **Duplicates found by a query the job carries** (`features/dupefinder.py` whole; `core/launchpad.py`
   `_steal_launches`, lines 1879 to 1926; `_check_fw_for_uniqueness`, lines 1101 to 1116). Only a job that carries a
   duplicate finder is checked, at check-out. The finder gives a database query narrowing the candidates and,
   optionally, a pairwise check ("might slow FireWorks performance somewhat, so it is best to do as much as possible
   within the query method"); for each match the new job takes over the other's attempts, is stored, and its
   workflow refreshed; the search then moves to the next ready job. In `checkout_fw`, a launch set RUNNING also sets
   RUNNING every other job that shares that launch.
9. **Many jobs in one allocation** (`features/multi_launcher.py`, whole). N worker processes are started, 0.15 s
   apart; nodes are split evenly among them (an error if the node count does not divide). They reach the store
   through one shared server process holding the only connection; one thread pings, every `PING_TIME_SECS`, the
   launch of every live worker process (a process found dead is struck off). When a worker runs out of jobs while
   others still run, it sleeps and tries again, and stands down when less than 3 % of its time limit is left.
10. **Sizes and conditions in the code.** The constants above are defaults in `fw_config.py`, each overridable by a
    settings file. The paper's ping example (C12 item 8) and its 4-hour detection rest on these values.
11. **What it depends on.** The atomicity of single-document find-and-update in the store (items 2, 7); a clock
    that each worker and the checker agree on (timestamps are compared as text, `detect_lostruns`); the checker being
    run by someone.
12. **What it cannot do, with the case.** A lock not obtained in 300 s leaves a finished job's result recorded but
    the graph not advanced, until a refresh by hand or the inconsistency pass (items 5, 7). A lost run is found only
    after 4 h by default. Detours cannot be added once a child is READY or later (item 4). Duplicate detection runs
    only for jobs that carry a finder and only at check-out (item 8).
13. **Not read.** The queue adapter that submits workers to batch queues (`fireworks/queue/`), the web front end,
    the command-line tools, `core/fworker.py`, the user task library, the rest of `launchpad.py` (add, delete,
    pause, archive, offline recovery) and the tests.

### C5, added: the workflow engine's code (archive `toil`; files `toil-master/src/toil/leader.py` lines 261 to 1466 and 1493 to 1716; `job.py` `setupJobAfterFailure` and `remainingTryCount` (lines 1442 to 1545); `worker.py` `nextChainable` (lines 87 to about 170); `jobStores/fileJobStore.py` `update_job`; `options/common.py` the defaults named)

1. **One leader, many workers, one job store** (`leader.py`, module note; `Leader.run`, `innerLoop`, lines 974 to
   1057). The leader alone decides what runs; workers run jobs handed to them by a batch system (grid engines,
   Slurm, LSF, Kubernetes, a cloud batch service, one machine) and write results to the job store; the leader
   learns of an end only through the batch system's update and then re-reads the job from the store. The loop runs
   while any of four is non-empty: update messages, jobs waiting out a back-off, jobs issued, services. Each pass:
   handle updated jobs (one update per job per pass; a second, conflicting status in the same pass is logged and
   dropped: "This probably shouldn't happen, but does because the scheduler is not correct somehow"), reissue jobs
   whose back-off has passed, handle services, then wait up to 2 s for one update from the batch system; when none
   came, look for lost jobs and, throttled, for deadlock; check a kill flag in the store. At the end it checks that
   every count is empty and raises if not.
2. **What a ready job becomes** (`_process_ready_job`, lines 635 to 772). In order: a job whose children failed is
   handled as such (item 5); a job with a body, or that ended non-zero, is run (again) if it has tries left, else
   failed; a job with services not started hands them to the service manager; a job with successors issues them; a
   job whose successors ended stops its services; an empty job is deleted (with a note that a failure to delete
   would loop forever, a known open case).
3. **A successor with several predecessors waits for all** (lines 434 to 520). Each predecessor that finishes is
   added to the successor's finished set; the successor runs when the set's size equals its number of predecessors;
   more finished than possible raises. A job's successors are counted on issue; issuing the same job's successors
   twice raises.
4. **Tries, back-off and growing the request** (`job.py` `setupJobAfterFailure`, lines 1442 to 1528; `options/common.py`).
   Default `--retryCount` 1 (so a job is tried twice). After a failure: one try is charged, except a loss of the
   machine (exit reason LOST) when unlimited retries for pre-emptible machines are switched on; memory is doubled if
   the batch system said the memory limit was hit and the flag is set; wall time doubled likewise for a time limit;
   memory and disk raised to the defaults if below them. A failed job with tries left waits a back-off (default first
   wait 2 s, factor 3 per retry) in a time-ordered heap before it is issued again (`_process_waiting_jobs`).
5. **A failed subtree and the checkpoint job** (`_processFailedSuccessors`, lines 571 to 633; `_handledFailedSuccessor`,
   lines 394 to 432). A predecessor whose successor failed is marked; it waits until all its other successors have
   returned; then, if it is a checkpoint job with more than one try left, the whole job is issued again ("restarted
   as a checkpoint after the total failure of jobs in its subtree"; "> 1 rather than > 0" because the job itself
   succeeded once without being charged); otherwise it is failed totally, which fails what depends on it.
6. **The worker's result must be seen in the store** (`process_finished_job_description`, lines 1493 to 1716). After a
   batch job ends with 0 the leader waits up to `--jobStoreTimeout` (default 30 s) for a new version of the job in
   the store; none seen means the job is failed with exit reason PARTITION. A job the store no longer has is a
   finished job ("a stale read from e.g. a non-POSIX-compliant filesystem gave us a false positive"). Logs left by a
   failed worker in the store, or by the batch system on disk, are relayed; the job is reset for failure and its
   new state committed to the store before it is handled again.
7. **Missing and over-long jobs** (`_processLostJobs`, `reissueOverLongJobs`, `reissueMissingJobs`, lines 954 to 972
   and 1380 to 1456). Only when no update arrived in a pass and `--rescueJobsFrequency` (default 60 s) has passed:
   jobs running longer than `--maxJobDuration` (default: no limit; ignored above about 16 weeks) are killed and
   handled as finished; a job the leader issued but the batch system no longer lists is counted missing once per
   check and killed and reissued at the third (`killAfterNTimesMissing=3`); a job the batch system runs that the
   leader did not issue raises. While any is missing the next check comes 60 s later.
8. **Deadlock among services** (`checkForDeadlocks`, lines 1058 to 1144). Services are long-lived jobs other jobs
   use. When every running batch job is a running service and no job waits, the leader warns, and raises after
   `--deadlockWait` (default 60 s) of the same set ("Cluster may be too small").
9. **A worker runs a chain of jobs without returning** (`worker.py` `nextChainable`). After a job, the worker runs
   its successor itself only if: there is exactly one successor; the job has no services and is not a checkpoint;
   the successor needs no more memory, cores or disk than the job, has the same pre-emptibility, and has one
   predecessor. Otherwise it returns to the leader.
10. **The job record is replaced atomically** (`jobStores/fileJobStore.py` `update_job`). The record is written to a
    `.new` file that must not exist ("an existing .new file indicates multiple simultaneous attempts to update the
    job, which will lose updates") and renamed over the old one, relying on the file system's atomic rename.
11. **What it depends on.** A batch system that reports each end with an exit status and reason; a store visible to
    every worker (a worker that cannot reach it exits with a code the leader names, `_gatherUpdatedJobs`); for the
    file store, an atomic rename.
12. **What it cannot do, with the case.** A loss is found only when nothing else happens in a pass and at the third
    check (item 7); a store read that is stale reports a finished job as unfinished or the reverse (item 6); an
    empty job whose deletion keeps failing loops forever (item 2, in the code's own note); conflicting updates in one
    pass are dropped, not resolved (item 1).
13. **Not read.** The batch-system adapters, the service manager, the cluster scaler, the cloud job stores, the
    rest of `job.py` (the user-facing job, promises, the job graph), `processTotallyFailedJob`, and the language
    front ends.

### C3, added (code): the screening platform's work distribution (archive `VFVS`; files `VFVS-vfvs-1/tools/templates/all.ctrl` (the parameters, without those of the docking itself), `tools/helpers/prepare-todolists.sh` whole, `tools/helpers/continue-jobline.sh` whole, `tools/templates/template1.slurm.sh` lines 100 to 200 and 295 to 340, `tools/templates/one-queue.sh` lines 87 to 135, 202 to 420)

1. **Three levels of worker and one shared file of work** (`all.ctrl`; `template1.slurm.sh`, lines 295 to 320). A
   "jobline" is a chain of batch jobs; each job holds `steps_per_job` steps (one per node, started with a pause
   between them), each step `queues_per_step` queues (defaults: 1 step, 8 queues, 8 CPUs a step, 1 CPU a queue).
   The work is a central to-do list of "collections" (a name and the number of molecules in it), split at
   preparation into pieces of `central_todo_list_splitting_size` (default 10,000; "recommended if the total
   number of splitted todo lists stays below 10000"). Each queue has its own to-do file, a "current" file (the
   collection in hand) and its results go to "done" storage.
2. **Taking work: hide the central file by renaming it** (`prepare-todolists.sh`, the loop "Hiding the to-do.all
   list"). A job that wants work waits until the central file has not been changed for a random 3 to 10 s
   (`dispersion_time_min`, `_max`: "when two jobs arrive at the same time at the central task list, the random
   waiting time will disperse their access"), then renames `todo.all` to `todo.all.locked`; the rename succeeds for
   one job only. While it holds the file a background command touches a marker every second. A job that fails to
   rename sleeps 10 to 30 s at random and tries again, up to 1,000 times, after which the error response applies.
   If the locked file has not been touched for 300 s, its holder is taken as dead and the waiter goes to the next
   piece of the list (`next_todo_list2`). The holder copies the list to fast local memory, keeps a backup copy per
   jobline, and on exit (any exit, by a trap) writes what is left back and renames it to `todo.all`.
3. **Refilling by molecule count, not collection count** (same file, the loop "for each refilling step"). Each
   queue's to-do is topped up in rounds to `ligands_todo_per_queue`, in steps of `ligands_per_refilling_step`,
   adding whole collections from the head of the list until the queue's count of molecules reaches the step's
   limit; the queues are served in turn within each round, so all queues are filled to about the same number of
   molecules. When the current piece is empty the next numbered piece is taken. A malformed head line
   ("Binary file ... matches", "very few times") is skipped by moving on to the next piece; a count that is not a
   number is re-read once after 1 s, then the job exits with failure.
4. **A jobline renews itself** (`template1.slurm.sh`; `continue-jobline.sh`). The batch system sends a signal 300 s
   before the wall time (`--signal=10@300`); `minimum_time_remaining` (default 10 min) is the margin under which no
   new collection is started. When its steps end, the job checks a stop flag in the control file and whether any
   collection is left anywhere (central list, its queues' to-do and current files; tried 5 times, 1 s apart, "maybe
   the files where just shortly inaccessible"); if work remains, it rewrites its own job file with the next job
   number (jobline 7, job 7.3 becomes 7.4) and submits it. Default wall time 7 days. Control files may hold
   different settings for ranges of joblines, read at each new job, so settings can be changed while the run goes
   on; some ("Should not be changed during runtime") may not.
5. **Within a queue: one collection at a time, one molecule at a time, failures recorded per molecule**
   (`one-queue.sh`, `next_ligand_collection`, `update_ligand_list_start` and `_end`, `error_response_*`). A queue
   takes the head collection of its to-do file and removes it from that file; it unpacks the collection into local
   temporary storage, clearing any half-finished leftovers of the same collection first; for each molecule it marks
   the molecule "processing" in the collection's list, and at the end "succeeded" or "failed" with the reason
   (docking failed, the docking program failed, an element the program does not handle, bad coordinates) and the
   time taken in ms; a failure of one molecule does not stop the collection. Replicas of the same docking are
   summarised per molecule as average and best score. The signals for time limit and termination end the queue
   cleanly (`end_queue`), and on exit the temporary folders are removed.
6. **Errors: a chosen response** (`all.ctrl` `error_response`, `error_sensitivity`). `ignore`, `next_job` (end this
   job, start a new one) or `fail` (end the jobline); `high` sensitivity stops on any unset variable or broken
   pipe, "Not recommended for production runs". Log keeping is a setting; compressed logs "might get lost (in
   particular during crashes)".
7. **Output grouped to spare the shared file system** (`all.ctrl` `outputfiles_level`). Per collection as
   compressed archives in folders by tranche: "Less I/O on the shared cluster file system" and "No risk of
   output-file clashes when two queues want to store completed collections"; per tranche: fewer files.
8. **What it depends on.** A shared file system on which rename is atomic and change times are visible to every
   node; clocks in step (ages of files are compared with each node's own time); a batch system that sends the
   warning signal.
9. **What it cannot do, with the case.** A holder that is alive but stalled for over 300 s loses the central file to
   a waiter, who then works from the next piece while the stalled holder may later write its copy back (the code's
   own commented-out clean-up weighs which copy to keep by line count and is disabled; the live clean-up writes
   the holder's copy back). The rename is the only exclusion: no record says which job took which collection
   centrally, only each queue's own files do.
10. **Not read.** The docking calls themselves and the scoring (left out on purpose), the cloud batch variant
    (`vf_aws_*`), the report tool (`vf_report.sh`), the other batch-system templates (they differ in directives).

### C6, added (code): the volunteer client's work unit (archive `fah-client-bastet`; file `fah-client-bastet-*/src/fah/client/Unit.cpp` (38,770 bytes) lines 275 to 400, 430 to 505, 555 to 575, 995 to 1070; the rest of the file and the other 25 source files not read)

1. **A unit is a state machine stepped by events** (`Unit::next`, lines about 440 to 501). States in order: ASSIGN,
   DOWNLOAD, CORE (get the computing program), RUN, UPLOAD, DUMP, DONE. Each step first checks expiry: a unit past
   its deadline in any state but ASSIGN, DUMP and DONE is deleted ("Unit expired, deleting"); the deadline is the
   time of the request plus the deadline the assignment gave, measured from the request time "to account for
   potential client/AS clock offset" (`getDeadline`). Then pause, then a running core is watched, then a unit still
   waiting out a back-off is re-triggered at its time; otherwise the state's action runs, and any error goes to
   `retry`.
2. **Retry with doubling waits, and a fixed list of alternative receivers** (`Unit::retry`, lines 1013 to 1060).
   On a failed upload, the other collection servers the unit carries are tried in turn, 5 s apart
   (`csRetryDelay`), before a retry is counted. Then the wait is 2 to the power min(9, retries) seconds (2 s up to
   512 s). Allowed: under 10 retries in general; without limit while getting an assignment; up to 50 for upload
   and later states. Beyond that the unit is failed and removed ("Too many retries ..., failing WU"). If even the
   retry step fails, a unit goes to DUMP (report that it is being given up), and a unit already dumping is removed.
3. **Giving a unit up is reported** (`dumpWU`, lines 388 to 400). Before the work has started (ASSIGN, DOWNLOAD) a
   dumped unit is simply removed; once the core has been fetched or later (CORE, RUN, UPLOAD) it goes to DUMP, which
   sends a dump report to the server before removal (`dump`, line 1300).
4. **A stalled core is told apart from a slow one** (`isStalled`, lines 560 to 570). Cores report progress about
   every 1 % of the run; a stall is declared when no progress came for 10 times that interval (a tenth of the
   estimated run time), bounded below by 10 min and above by 1 h; run time excludes detected suspend of the
   machine, "so this does not trip on a sleeping machine". A recovery counts only if progress passes the point
   where it stalled. A running core is interrupted only after 5 s of run, to let it install its interrupt
   handlers; a core asked to stop is seen through to exit even if the reason has cleared.
5. **Estimates the client keeps** (lines 275 to 330). Run time: the server's estimate if given; else time per
   unit of progress so far; else 0.2 x the assignment's timeout (1 day if none). Progress between reports is
   extrapolated, at most 1 % past the last report. Credit for a unit returned before the timeout is multiplied by
   sqrt(0.75 x deadline / elapsed) when that is above 1 (elapsed = now - request time + the estimated time left);
   none after the timeout ("No bonus after timeout").
6. **What it depends on.** The assignment carries its own timeout, deadline and list of receivers; the core
   reports progress; the server accepts a dump report.
7. **What it cannot do, with the case.** A unit past its deadline is deleted whatever its progress (item 1); a
   machine that reports no progress for up to 1 h is not yet called stalled (item 4).
