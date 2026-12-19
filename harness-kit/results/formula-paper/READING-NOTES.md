# Reading notes: the closest papers, read in full (stage A, part 3; 11 December 2026)

Kind analyse, Opus. Brief: `briefs/A3-POSITION.md`; the owner's words, `OWNER-WORDS.md`, outrank it. These notes are the
record behind `POSITION.md`. Page numbers are the printed page where the text shows one (ARIA: LNCS 165 to 186),
otherwise the page of the PDF. Every arXiv text below carries its own stamp, title and authors as the collectors cite
them (checked from the first lines of each text file, 11 December). I fetched nothing: every text is the collectors'
(sources and sizes in `COLLECT-MODELS.md` and `COLLECT-PIPELINES.md`).

## The choice (by mechanism, not by reported gain)

Models and laws of pipeline time:
1. ARIA (Verma, Cherkasova, Campbell; Middleware 2011). The classical rival: phases added, each bounded on slots by
   the greedy makespan theorem.
2. Language Model Teams as Distributed Systems (Mieczkowski et al.; arXiv 2603.12229v2). The one test found of
   Amdahl's law, with p from work and span, on the wall-clock of LLM coding teams.
3. Toward Reliable Design of LLM-Enabled Agentic Workflows (Yang, Zhu; arXiv 2605.23929v1). The composition rules (sum,
   maximum, loop count, product of reliabilities) written for LLM workflows.
4. SquidAgent (Lin et al.; arXiv 2610.08647v1; NeurIPS 2026 by its footer). A serial-against-parallel criterion for
   each layer, with the overheads a serial agent does not pay, against Claude Code. Also a pipeline.

Coding pipelines that report against one agent:
5. When Parallelism Pays Off, "Co-Coder" (Yang, Nie et al.; arXiv 2606.00953v1). Partitions a dependency graph with a
   communication-to-computation trade-off.
6. CAID (Geng, Neubig; arXiv 2603.21489v2). A manager's plan, engineers in worktrees, merges gated by tests: the
   nearest mechanism to the kit.
7. CodeCRDT (Pugachev; arXiv 2510.18893v1). Parallel against sequential with 50 runs a mode: the spread and the
   inflation of work.
8. When Sub-Agents Work in Parallel (Li et al.; arXiv 2610.10263v1). 354 tasks, long ones among them, concurrency on
   against off in three shipped agents.
9. When Are Parallel Subagents Effective for Coding? (Lyu, Yin, Zhang; arXiv 2611.33893v1). Repository construction,
   runs up to 20 hours of agent time.

Code changes:
10. Herzig, Zeller, The Impact of Tangled Code Changes (MSR 2013).
11. Riehle, Kolassa, Salim, Developer Belief vs. Reality: The Case of the Commit Size Distribution (arXiv 1408.4644).

Passed over. LLMCompiler (ICML 2024): plan first and a parallel executor, but function calls, not coding, and no model
of time (the collector's reading; not read by me). Model-Native Computing Architecture (2606.00288): a survey of
Amdahl-type heuristics, 407 K characters; the collector quotes it calling them "not ... validated scaling laws"; not
read by me, so not used. Tutoring latency (2604.24110): a fork-join maximum with measured tails, not coding. Towards a
Science of Scaling Agent Systems (2512.08296): fits quality, not time. Astraea, SAGA, HexAgent, LAMaS, LAWA, the
rolling-horizon CP-SAT scheduler: they schedule or reshape graphs; none predicts time against a serial baseline.
CooperBench: the cost of two writers on one repository, no wall-clock. The fine-grained tangling study (2011.06244):
Herzig and Zeller chosen as the original. SWE-bench and SWE-GPU-Bench: sizes of benchmark patches. CodePlan and the two
Google migration reports: no parallel side, no wall-clock against an agent. METR's time horizons: human hours, no
parallel split. Not fetched by anyone, cited from knowledge only and marked so where used: Graham 1966 and 1969, Garey
and Graham 1975, Brent 1974, Valiant's BSP 1990, Nelson and Tantawi 1988, Gunther's universal scalability law,
Denning and Buzen's operational laws 1978.

## 1. ARIA: Verma, Cherkasova, Campbell, "Resource Provisioning Framework for MapReduce Jobs with Performance Goals", Middleware 2011, LNCS 7049, pp. 165-186

Read: all 22 pages. (The ICAC 2011 "ARIA" paper is its reference 20 and was not had.)

Mechanism. A job is phases in sequence: map, first shuffle, typical shuffle, reduce. A phase of n tasks on k slots
under greedy assignment lies between n x avg/k and (n - 1) x avg/k + max (the Makespan Theorem, p. 172, credited in
footnote 3 to "the classic papers on scheduling", Graham 1966). The job's lower and upper bounds are the sums of the
phase bounds (Eqs. 5 and 6, p. 173); the prediction used is their average. Task durations come from a "job profile"
(minimum, mean, maximum a phase; selectivities) read from the job tracker's logs (pp. 170-171); shuffle and reduce
durations are scaled to a new data size by linear regression on at least two small runs, and "the lines do not pass
through the origin" (p. 179). A failure model adds a failed worker's tasks to the remaining phases (pp. 174-176).

Tested. A 66-node Hadoop cluster (64 workers, one map and one reduce slot each), four applications, profiles from
three small trials (p. 179). Profile figures move under 10 % across slot counts and across 10 repeats (p. 178). The
average of the bounds is "within 10% of the measured times" (abstract, p. 165; p. 180). Allocations sized on the
average miss their deadline by 2 to 7 %; on the upper bound they finish up to 40 % early (pp. 181-182). Runs with a
killed worker stay inside the predicted bounds (Fig. 9, p. 182). Limits it names: the start-up overhead of extra waves
is not modelled (footnote 1, p. 169); accuracy depends on network contention, absent on the testbed (p. 185).

What it can do for us. It is the published form of "phases added, each between a lower and an upper bound on slots",
with inputs measured once as a profile and carried to other sizes and slot counts; and the precedent that a systems
venue accepted a bounds model checked within 10 % on four jobs of one cluster. The rule of thumb it refutes (a quarter
of the slots, four times the time: 200 s at 64 x 64 against 570 s at 16 x 16, p. 170) is the same kind of claim as our
refuted "one fixed time a place".

What it cannot. (1) One resource a phase, and phases separated by barriers by construction: no bound for a phase in
which each task uses two resources (a lane to write and look, a slot to check) that overlap across tasks. Its sum is our
upper bound A + B + L only for a build with barriers. Counterexample: on f1 as built, with a barrier in each wave, the
sum of the three demands gave 163.7 min against 161.8 measured, and ARIA's form fits; for the design without a barrier
the same counts give 82 to 164 min and ARIA's sum sits at the top. (2) No precedence inside a phase: "+ max" is one slow
task, not a chain of d levels. (3) No rounds: a failure reruns one worker's tasks; nothing is accepted all or none.
(4) No other program as the baseline: it predicts the job's own time at other slot counts, never a speed-up against a
different program. (5) No front that grows with the job.

Where ours differs, term by term. Phases added: the same, an identity in both. The writing of a round: ARIA bounds a
phase on one resource; ours bounds one phase on two resources and a chain, max(A, B, L) to A + B + L; A and B are
ARIA's lower bound with visits counted (n v t / p), and L takes the place of ARIA's "+ max". Rounds from the share left:
absent. Front: absent. Serial baseline: absent. Visits: ARIA has one visit a task, tasks counted from the data's
splits; ours measured visits a place. Scaling with size: ARIA's regression with an intercept on small runs is the same
move as our power form for the plan request, and ARIA checks the extrapolation upward from small runs, which our plan
request (fitted up to 352 places) has not had.

## 2. Yang, Zhu, "Toward Reliable Design of LLM-Enabled Agentic Workflows: Optimizing Latency-Reliability-Cost Tradeoffs", arXiv 2605.23929v1, 21 April 2026

Read: the whole text, a two-page extended abstract ("Copyright is held by author/owner(s)"; no venue stated).

Mechanism. An agent's latency is an infrastructure delay plus reasoning and output tokens over their rates (Eq. 1,
p. 1). Composition (section 2.3, p. 2): a sequence adds expected latencies and multiplies reliabilities; a parallel pair
costs E[max(T_i, T_j)], with reliability rho_i rho_j if both are needed and 1 - (1 - rho_i)(1 - rho_j) if either will
do; a feedback loop of K iterations costs K(E[T_i] + E[T_j]), with reliability (rho_i rho_j)^K. An agent's reliability
in its tokens is an assumed exponential form (Eq. 2). The result is a water-filling token allocation (Proposition 1).

Tested. Nothing measured: a numerical illustration with five agents and a budget of 12,000 tokens (section 4, p. 2).

What it can do for us. It writes, for LLM workflows, the blocks our formula is built from: phases added, a maximum
over parallel branches, a product for the chance that every part succeeds, a loop count times a round. It states its
independence assumption as ours does ("assuming independent failures across agents", section 3, p. 2).

What it cannot. No limited resource: parallel branches run at once whatever their number, so no lanes, slots or
queueing; K is a free input, not derived from failures; no baseline; nothing measured. Counterexample: f1's 1,377
checks on 4 slots took 82 of the 162 minutes of writing; by its parallel rule the writing of 352 parallel places is the
maximum of 352 place times, about one place. Its redundant-branch reliability assumes independence; three models
writing one place failed together on 33 of 92 places against 6.5 expected if independent (KIT-RESULTS, result 1).

Where ours differs. Phases added: the same. Writing: theirs E[max] over unconstrained branches; ours max(A, B, L) to
A + B + L on two limited resources. Rounds: theirs a fixed K; ours a round fails with chance 1 - (1 - phi)^n and r(n)
places are written again, so the rounds grow with the job. Front, serial baseline, visits: absent. The product of
reliabilities is the law behind our (1 - phi)^n: that part of ours is not new.

## 3. Mieczkowski, Collins, Sucholutsky, Velez, Griffiths, "Language Model Teams as Distributed Systems", arXiv 2603.12229v2, 7 December 2026, preprint

Read: all 25 pages, main text, methods and the supplement.

Mechanism. Amdahl's law S(s) = 1 / ((1 - p) + p/s), with p from the dependency graph by work and span: for |V|
unit-cost subtasks and a critical path l, p = 1 - l/|V| (p. 6). Speed-up is measured as T(1)/T(N): the same harness with
one agent against N (p. 6).

Tested. Three coding domains of 20 subtasks, each one Python function in its own file with a pytest suite; three
dependency structures (p = 0.9 with a chain of 2; 0.5 with a chain of 10; 0.2 with a chain of 16); teams of 1 to 5;
four base models; 5 repeats a condition in Experiments 1 and 2, 15 in Experiment 3; at most 60 rounds; timed-out runs
excluded and repeated (pp. 17-18). Completion is self-reported: "the system did not independently verify test passage"
(p. 17). A mixed-effects model of speed-up on N, p and N x p (p. 6). Slopes of speed-up on team size: 0.269 for parallel
tasks, 0.019 (not significant) for mixed, -0.076 for serial, "worse than what Amdahl's Law alone anticipates" (p. 6).
Sonnet 4.6 3.35x against a 3.57x bound at N = 5; the other models 1.57x, 1.14x, 1.36x (p. 6). Self-claiming teams median
0.85x against 1.26x preassigned (p. 7). A coordinator agent that keeps chains intact runs at 1.06x the oracle's time,
0.69x without its first assignment round; a split chain 126 s against 59 s (p. 10). Serial tasks: token multiplier 4.84x
against speed-up 0.73x (p. 11). Claude Code agent teams on Opus 4.6, 60 runs: about 1.4x at p = 0.9 and slower than one
agent on mixed and serial tasks (p. 18). Run times quoted: 38 to 191 s (p. 10).

What it can do for us. The reviewer's first rival, and the only test found of a classical scaling law on the
wall-clock of LLM coding: a bound from the dependency graph, with the shortfalls from it measured and traced to idle
rounds, failures and spread (pp. 19-21). Its p = 1 - l/|V| is our chain term L against our lane term A with unit costs;
our formula reduces to it when the checks cost nothing, every place gets one visit, the front is nil and the baseline is
the same harness on one lane.

What it cannot. (1) Its baseline is the same system with one agent, not a plain session; our notes call that the named
sin (notes 5.4). Our measured b, 1.5 to 10 s a place, is 6 to 30 times below one pass of the kit; no T(1) of the kit
shows that. (2) No front, no checks with their own slots, no rounds of acceptance. (3) Unit-cost subtasks, runs of one
to three minutes: no job near an hour. (4) It has no term for a speed-up below one; the decline on serial tasks lies
outside Amdahl, and the authors name Gunther's universal scalability law as future work (p. 12). Counterexample: f1,
352 places in few levels, p near 0.99, gives a bound near 14 at 16 lanes; against the plain session the kit measured 0.06.

Where ours differs. Phases added: theirs one phase. Writing: theirs the serial fraction plus work over agents; ours
max(A, B, L) to A + B + L. Rounds: none (timeouts excluded, not modelled). Front: the coordinator's assignment round is
measured and set apart (p. 10), not modelled. Serial baseline: T(1) of the same harness. Visits: idle rounds and test
calls are counted (20 against 4 test calls a round, p. 9) as diagnostics, not as inputs.

## 4. Lin, Ye, Yao, Fang, Han, Liu, "SquidAgent: Parallelize Wisely, Coordinate Efficiently", arXiv 2610.08647v1, 6 October 2026; NeurIPS 2026 by its footer (p. 1)

Read: all 37 pages, appendices included (the rubrics of pp. 28-37 hold no figure of time).

Mechanism. A plan is a DAG cut into topological layers. For a layer the serial cost is the sum of its subtasks' times;
the parallel cost is the slowest subtask plus a re-exploration cost (workers rebuilding the orchestrator's context) plus
an alignment cost (reconciling their outputs) (Eqs. 2-4, p. 5). Because a model estimates durations badly, every term
is measured in predicted output tokens (Eqs. 5-7). Workers are forked from the orchestrator's session, so
re-exploration is taken as nil, and a convention block written before each parallel layer turns alignment into an
upfront cost (Eq. 8, p. 6). A layer runs in parallel when the serial-to-parallel ratio exceeds a margin, 1.9 (Eq. 10,
pp. 6 and 8), chosen by a sweep on one task (Fig. 2b, p. 9). Proposition 1 (p. 25): a bounded error in the ratio can
change the decision only within that error of the margin.

Tested. Nine tasks designed by the authors and built from nothing: six heavy (8 to 27 files of 300 to 900 lines), three
medium (6 to 10 files of 150 to 600 lines), code and documents (p. 8; prompts pp. 17-20). One model, Sonnet 4.6.
Baselines: Claude Code run as `claude -p` with no added instructions, and six multi-agent frameworks (p. 8). Measures:
wall time from the first call to the last deliverable; words delivered over wall time; quality by Opus 4.6 against 21 to
37 yes-or-no rubric items a task (pp. 8 and 28). The number of runs a task is not stated; the spreads in the tables are
over the nine tasks. Figures: Claude Code 529 to 2,297 s, mean 1,232 s; SquidAgent 147 to 1,022 s, mean 483 s (Table 6,
p. 20); "a 2.6x mean wall-time speedup over Claude Code" (p. 1); words delivered 18,023 against 18,787 (Table 7, p. 20);
quality 97.1 against 98.2 % (Table 2, p. 8). Predicted against observed for 59 subtasks: Spearman 0.77 for output
tokens, 0.16 for wall-clock (Table 4, p. 10); estimates "can differ from actual output by 2-5x" (p. 27). Without the
scheduler throughput falls 32.1 % on four tasks (p. 9). Three outside tasks: 386 s to 260 s, 1.48x (Table 11, p. 27).

What it can do for us. The closest published statement of our break-even: parallel work pays only when the time saved
by concurrency exceeds overheads a serial agent does not pay, and it is judged against a plain Claude Code session. Its
re-exploration cost is our front and the shared text each request rereads; its alignment cost is our looks, whole
checks and rounds. Its serial choice for a tightly coupled layer (MathRef's appendices, ratio 1.45, serial; p. 20) is the
design move our regions of loss imply.

What it cannot. (1) It is a decision rule, not a predictor of a job's time: no total is predicted and set against the
measured one; the only checks are rank correlations of token estimates and a scatter of 14 layer ratios (Fig. 2a, p. 9).
(2) Tokens stand for time, and the paper says the proxy "does not directly capture latency from tool execution" (p. 5,
p. 27); its jobs have no build or test check at all, and quality is judged by a model. On f1 the check slots carried 82
of the 162 minutes of writing: a token criterion misses half the writing. (3) Workers are unlimited within a layer: no
lanes, no slots. (4) No rounds: nothing is rejected and written again. (5) Its serial cost is the sum of the same
subtasks, so the serial agent is assumed to spend on a subtask what a worker spends. Counterexample: on f1 the plain
session spent 1.9 s a place, a third of a tool step a place, against 40 to 60 s for one pass of the kit; given f1's 352
independent places the criterion would choose parallel with a ratio in the hundreds, and the kit as built measured
0.06 against the session. (6) Jobs built from nothing that take the plain session 9 to 38 minutes (Table 6), not
changes to an existing repository; none of an hour.

Where ours differs. Phases added: theirs layers added, each serial or parallel; ours a front plus rounds. Writing: theirs
the slowest subtask plus alignment; ours max(A, B, L) to A + B + L on lanes and slots. Rounds: absent. Front: their plan
enters the cost only as the convention block; ours scan plus h plan(n), measured. Serial baseline: theirs the sum of the
subtask estimates inside the decision, while the measured baseline is Claude Code itself; ours a + b n measured on the
plain session by kind of job. Visits: absent.

## 5. Yang, Nie, Chandra, Gannutin, Lin, Chaudhuri, "When Parallelism Pays Off: Cohesion-Aware Task Partitioning for Multi-Agent Coding" (Co-Coder), arXiv 2606.00953v1, 31 May 2026, marked "Preprint"

Read: all 15 pages with the appendices (Table 4 is garbled in the text; its columns cannot be matched to projects).

Mechanism. A job is a weighted dependency graph: a vertex weight w_i, "the expected wall-clock time an agent spends
working on it in isolation", and an edge weight c_ij, the cost of passing context when two dependent files go to
different agents (p. 3). A partition into groups, one agent a group, adds serialization edges inside each group; the
computation cost is the critical path W(P) of that DAG (Eq. 1), the communication cost the sum of the cut edges C(P)
(Eq. 2), and the objective T(P) = W(P) + lambda C(P) (Eq. 3, p. 4), "the direct analogue of the
communication-to-computation cost studied in classical distributed task scheduling". In use w_i is a file's interface
size "as a proxy for generation latency" and c_ij a scaled count of shared symbols (pp. 4 and 13). Hubs are isolated,
the rest clustered by Infomap; a list scheduler without barriers runs the groups (p. 6). Afterwards a leader runs the
tests and sends failures back to the owning groups, at most 10 repair iterations (p. 6; Table 3, p. 13).

Tested. 28 projects generated from specifications: DevEval's Python subset, 10 projects of 3.1 files and 243 lines on
average; CodeProjectEval, 18 projects of 11.9 files and 2,371 lines (p. 6). gpt-5-mini for every method; three runs a
project, means reported; latency "from pipeline start to the completion of the final agent, excluding testing" (p. 6).
Baselines: a sequential single agent on the same SDK, file-based parallel, and Claude Code agent teams through a proxy
to the same model (p. 7). DevEval: sequential 800 s, Co-Coder 442 s, agent teams 536 s; tests passed 56.8, 68.1, 54.1 %
(Table 1, p. 7). CodeProjectEval: sequential 2,756 s, Co-Coder 1,315 s, agent teams 680 s, file-based 1,771 s; passed
20.1, 34.1, 16.3, 23.3 % (Table 2, p. 8). Sequential times a project run from about 5 minutes to about 2 hours (Tables 1
and 2). Edge density against the gain in tests passed: Pearson 0.65 over 16 projects (p. 8). Named limits: a project
coupled almost everywhere yields one group and sequential speed; Python only (p. 9).

What it can do for us. The published law for the kind in coding that is closest to a coupling term: critical path plus
a weighted cut, the partition being the designer's choice; and evidence, on 28 projects with three runs each, that a
planned, dependency-aware split can beat a sequential agent on time and tests together. Its repair loop sends back only
the failing groups: the design form of our r(n) (only the places a need touches are written again).

What it cannot. (1) T(P) chooses a partition; it does not predict time: lambda and the weight scale are set, not fitted
to time; w_i is an interface size, not a measured time; no predicted time is set against a measured one. (2) Latency
excludes testing, so the resource our formula finds binding on codebases with slow checks is outside its clock; no
check slots. (3) The front (a blueprint call and up to three refinements) and the repairs are in the run, not in T(P).
(4) The baseline is a sequential agent on the same SDK and a small model, not a plain coding session; on CodeProjectEval
it passes 20.1 % of tests, so the times compared are times of mostly failing runs. Counterexample: Claude Code agent
teams is fastest on CodeProjectEval (680 s, a quarter of the sequential time) and passes the fewest tests (16.3 %); a
time law alone ranks it best. Time has to be compared on jobs handed back (the kit handed back 5 of 8, stock 8 of 8).

Where ours differs. Phases added: not written (one execution phase; blueprint and repairs outside T(P)); ours a front
plus rounds. Writing: W(P) is a critical path with each group serialized, the analogue of our max(A, L) with one lane a
group; no slots. Rounds: in the system (up to 10 repairs), not in the formula. Front: absent. Serial baseline: a
sequential agent run three times a project; ours a + b n by kind of job. Visits: absent. Coupling: theirs an explicit
cut cost lambda C(P); ours carries coupling only through d (levels), phi (places left) and r(n) (places written again),
with no term for context passed between writers.

## 7. Pugachev, "CodeCRDT: Observation-Driven Coordination for Multi-Agent LLM Code Generation", arXiv 2510.18893v1, 18 October 2025

Read: the whole text (no printed page numbers; sections and tables cited). Read before CAID, numbered as in the choice.

Mechanism. An outliner writes a skeleton with TODO placeholders; up to five agents claim TODOs through a shared CRDT
document and fill them; an evaluator scores the result (sections 3.4 to 4.1). Its time claims are measurements without
a model, apart from a table of "speculative projections beyond N=5" (Table 6) and named overheads, O(N x U) for
observing updates (sections 4.2, 7.2).

Tested. Six TypeScript/React tasks "<100 LOC", 50 runs a mode (parallel, sequential), 600 runs, Claude Sonnet 4.5;
response time from the prompt to the evaluator's end; quality scored by the same model; 13.8 % of times removed as
outliers (sections 5.2 to 5.4). Mean response 60.92 s sequential against 68.90 s parallel, +13.1 % (Table 3); by task,
from 21.1 % faster (Tic-Tac-Toe, 45.5 to 35.9 s) to 39.4 % slower (Visualizer, 66.4 to 92.6 s) (Table 4); the three most
coupled tasks produced 82 to 189 % more code in parallel and were the slowest (Table 5); per 1,000 characters, parallel
was faster on 5 of 6 tasks (Table 7); "temp=0 but ±21.57 s variance remains" (section 5.4); semantic conflicts 5 to
10 % in a sample of 60 runs (section 4.3).

What it can do for us. Two things a formula of the kind must carry: (1) parallel writers do more work than a serial
writer on the same job (82 to 189 % more code on coupled tasks), so the work of a place differs between the two
programs; (2) the spread between runs of one job is large beside the effect (about 22 s on 61 s means), which is why it
took 50 runs a mode to tell 13 % apart. It is the only published run count found that puts an interval on a
parallel-against-serial ratio for one job.

What it cannot. Jobs of about a minute and under 100 lines; no build, no test, no rounds, no front beyond the outline;
the baseline is its own system in sequential mode; nothing predicted. Counterexample to its own reading: time per
character makes the parallel side look faster on 5 of 6 tasks, but the owner's measure is time to a finished job, by
which the coupled tasks were 29 to 39 % slower.

Where ours differs. Phases, writing, rounds, front, visits: none modelled. Serial baseline: the same system in
sequential mode. What it adds: the kit's work a place (its visits and the seconds of a write) and the session's b have
to be measured on the same jobs, which our pairs do; a model that takes one from the other would miss the inflation.

## 6. Geng, Neubig, "Effective Strategies for Asynchronous Software Engineering Agents" (CAID), arXiv 2603.21489v2, 8 July 2026

Read: the main text and references (lines 1 to 854 of 1,481). Not read: the prompt appendix, the t-tests (Appendix C)
and the failure examples (Appendix D); the window ceiling was reached.

Mechanism. A manager builds a dependency graph of the repository, splits the work into at most N groups and delegates
ready units; engineers work at once in their own git worktrees, run the tests that touch their files and commit; the
manager merges, updates the graph and reassigns; a final review closes (section 2, pp. 2-3). A round is "a complete
cycle of delegation, implementation, and dependency update" (p. 3). No model of time.

Tested. Commit0-Lite (Python libraries from a skeleton and a test suite) and PaperBench Code-Dev (judged by gpt-5-mini)
(p. 3); OpenHands SDK; three models; a single agent capped at 100 iterations against a manager with 2 engineers
(PaperBench) or 4 (Commit0), 2 implementation rounds (p. 4). Claude Sonnet 4.5: PaperBench score 57.2 to 63.3, runtime
1,803.5 to 2,080.4 s, cost 3.3 to 6.5; Commit0-Lite 53.1 to 59.1, runtime 692.6 to 1,583.2 s, cost 1.9 to 8.1 (Table 2,
p. 4; the table is garbled in the text and was matched by the sentence "Claude 4.5 improves from 53.1% to 59.1%"). On
every row CAID's runtime is above the single agent's. 8 engineers do worse than 4 on Commit0 (p. 5). Prompts that push
for speed: 1,908.6 s at 54.0 % against 3,689.1 s at 60.2 % with a manager's review each round (p. 6). The authors:
"wall-clock runtime is not substantially reduced despite parallel execution ... integration remains sequential and
test-gated, limiting end-to-end acceleration" (p. 7).

What it can do for us. The nearest published mechanism to the kit (a plan, writers in isolation, a test gate on every
merge, rounds), judged by real test suites, and a measured case in which the planned parallel system is slower than one
agent on the same jobs: the losing side our formula has to predict. Its own diagnosis is our slot term B and our rounds.

What it cannot. No model of time; runs a repository not stated in the part read; jobs that take the single agent 12 to
42 minutes on average (Table 2), none of an hour; the baseline is an OpenHands agent with an iteration cap, not a plain
coding session; its gains are in accuracy, which our formula does not model.

Where ours differs. Every term of ours is absent as a formula; as a system it has each: a front (exploration and
delegation before any engineer starts, Fig. 4, p. 5), lanes (engineers), slots (each engineer's tests), rounds, a serial
merge. It is a case a paper about our pipeline could test the formula on.

## State at the window ceiling (checkpoint, written before POSITION.md)

The session's window reached its checkpoint line after these readings. Read in full: 1, 2, 3, 4, 5, 7. Read in part:
6 (main text). Not read in full: 8, 9, 10, 11. For those four, only the passages holding the figures that POSITION.md
quotes were located by search in their own text (below) to check that each exists as the collectors cite it; they are
marked "passage checked, not read in full" wherever used, and no conclusion of POSITION.md rests on them alone.
