# Where the research stands: the formula and the pipeline placed (stage A, part 3; 11 December 2026)

Kind analyse, Opus. Brief: `briefs/A3-POSITION.md`; the owner's words, `OWNER-WORDS.md`, outrank it. The record behind
every line: `READING-NOTES.md` (one block a paper, figures with pages). The formula placed is
`docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md` (not passed by him).

**Standing.** Eleven papers chosen by mechanism. Read in full by me: ARIA, Language Model Teams as Distributed Systems,
Yang and Zhu, SquidAgent, Co-Coder, CodeCRDT. Read in part: CAID (main text). Not read in full (the window's checkpoint
line came first): the sub-agent concurrency study (2610.10263), the parallel-subagents study (2611.33893), Herzig and
Zeller, the commit-size study; for these only the passages holding the figures quoted here were found in their own
text, and they are marked "passage". Every arXiv text carries its own stamp, title and authors as cited. No figure
below rests on a collector's summary alone. Nothing was fitted here; the rivals are named, not fitted.

## The answer

1. **The laws in the formula are not new; their joining and the measured baseline are.** Phases added, a bound on
   slots, a product for "every part passes", visits times service, the bottleneck limit: each is published (ARIA,
   Graham, Yang and Zhu, operational analysis). Not found in anything read: a time model of an LLM coding pipeline with
   two limited resources (model lanes and check slots) and a chain inside one round, bounded between the largest demand
   and their sum; rounds that grow with the job from the share of places left; and, above all, the serial baseline as
   a different program, a plain session measured as a start plus seconds a place by kind of job. Every paper read
   compares the parallel system with itself on one agent, or measures a plain session without modelling it.
2. **The rivals a reviewer will raise**: Amdahl with p from work and span (the one tested on LLM coding), Graham and
   work-span bounds, ARIA's summed phase bounds, BSP supersteps, the universal scalability law, fork-join maxima,
   SquidAgent's per-layer criterion, Co-Coder's critical path plus cut, a fitted curve, a simulation. None can say
   where the pipeline loses to a plain session that does a place in 1.5 to 10 s; most cannot go below a speed-up of 1.
3. **What published pipelines report against one agent**: up to 2 to 2.6 times on wall time on jobs built from
   nothing that take the single agent 9 to 46 minutes on average (SquidAgent against Claude Code; Co-Coder against its
   own sequential agent, testing left off the clock), and slower than one agent where a test gate and merges are in
   the loop (CAID; the native sub-agent study, passage) or where writers are coupled (CodeCRDT, up to 39 % slower). No
   paper read measures jobs that take a plain session an hour or more, as changes to existing repositories, against a
   plain session, to a finished job checked by the repository's tests. That gap is the opening, and the bar.
4. **Venues.** The pipeline with its formula: software engineering (ASE 2027, 10 March 2027) or NeurIPS 2027 (where
   SquidAgent appeared; its 2027 dates not looked up). The formula as a law for the kind: performance venues (ICPE 2027
   Emerging Research track, 1 February 2027; SIGMETRICS 2027, 11 January 2027, from an aggregator only). Either needs
   20 or more jobs, three runs each, real tests as judge, a plain Claude Code session and agent teams as baselines, and
   for the law an error per job far below our present factor 1.4 to 1.75 (ARIA's precedent: within 10 %).
5. **Not known**: whether any planned pipeline beats a plain session on hour-long changes at all (our own formula gives
   1.1 to 2.5 at 1,000 places for the best kind only); b for kinds of job beyond five jobs; whether the formula fits a
   pipeline other than ours; the published long-job figures read only as passages.

## 1. Is the formula new, and in what part? Term by term

| term of ours | already published: who, in what form | what is not published | weight for a paper |
|---|---|---|---|
| phases added (front + rounds of writing and whole check) | ARIA: job bounds are sums of phase bounds (Eqs. 5-6, p. 173); Yang and Zhu: a sequence adds expected latencies (p. 2); BSP: superstep costs summed (knowledge only) | nothing | an identity; cite, do not claim |
| a round's writing between max(A, B, L) and A + B + L | one resource: Graham's list scheduling, n avg/k to (n-1) avg/k + max (as ARIA restates it, p. 172); Co-Coder runs a barrier-free list scheduler and cites Graham (p. 6); Brent's work-span bound (knowledge only). Several kinds of resource: the scheduling literature on resource-constrained list scheduling (Garey and Graham 1975, knowledge only, not checked) | in LLM pipelines: the check slots as a second resource. SquidAgent's proxy "does not directly capture latency from tool execution" (p. 5); Co-Coder's latency is "excluding testing" (p. 6); LM Teams has no slots | the mathematics is textbook; the application is new, and it is what f1 needs (82 of 162 min on the slots) |
| rounds: a round fails with 1 - (1 - phi)^n; r(n) places written again | product of reliabilities under independence: Yang and Zhu (p. 2); loops as a fixed count K (ibid.); yield of a system (notes 6.2) | the number of rounds of an LLM coding pipeline derived from phi and n, with the rework r(n) as an input. CAID (2 rounds) and Co-Coder (up to 10 repairs of failing groups) run rounds and do not model them | new in application; rests on four failure events and on independence, which our own variants contradict (33 of 92 together) |
| the front: a scan that does not shrink, a plan request 17.1 n^0.55 s | ARIA scales phase durations by regression with an intercept from small runs (p. 179); LM Teams measures the coordinator's assignment round apart (1.06x the oracle, 0.69x without it; p. 10) | a measured law of a planner's time against job size; no paper read has one | a fit on eight runs over two orders of size: the weakest term to publish |
| the serial baseline a + b n, b by kind of job | nobody models it. LM Teams' T(1) is the same harness with one agent; CodeCRDT, Co-Coder and CAID use their own sequential agent; SquidAgent measures Claude Code's total and, inside its criterion, takes the serial cost as the sum of the workers' own subtask costs (Eq. 2, p. 5) | a plain session as another program whose seconds a place (1.5 to 10 s) are 6 to 30 times below one pass of the pipeline (40 to 60 s) | the empirical core of any paper; also the least known input |
| visits of writes, checks and looks as inputs | the forced flow law of operational analysis (Denning and Buzen; Lazowska et al.; notes 1.2); LM Teams counts test calls (20 against 4 a round, p. 9) as diagnostics; CodeCRDT measures the inflation of work (82 to 189 % more code, Table 5) | visits as measured inputs of an LLM pipeline's time | a law, not a claim; the counts are the data |
| the limit b / u, the break-even size, the lanes p* the slots can feed | bottleneck analysis: the busiest centre sets the limit (notes 2.2, 2.3); SquidAgent's criterion is a break-even per layer (Eq. 4, p. 5) | the limit read against a different program's rate; the break-even of a whole job against a plain session | the form a performance reviewer will accept; its numbers are ours |

So the claim that can be made is narrow and strong: a composition of textbook laws, the first (in what was read)
written for an LLM coding pipeline with checks, rounds and a front, set against a measured plain session, and tested
by predicting before measuring. The claim that cannot be made: a new law of parallel speed-up.

## 2. The rivals a reviewer will set against it (named, not fitted; another helper fits them to our eight runs)

1. **Amdahl with p from work and span** (Mieczkowski et al., the only test found on LLM coding wall-clock). Can say:
   the ceiling from the chain fraction, p = 1 - l/|V|. Cannot say: a speed-up below 1 (their serial tasks declined,
   "worse than what Amdahl's Law alone anticipates", p. 6), nor anything against a different program. On f1 it gives a
   ceiling near 14 at 16 lanes; the kit measured 0.06 against the session.
2. **Graham's list-scheduling and Brent's work-span bound**, T at most W/p + L. Can say: our formula with one resource.
   Cannot see the slots, the front or the rounds.
3. **ARIA's summed phase bounds**. Can say: the as-built kit, which had a barrier inside each wave (the sum of the
   three demands matched f1, 163.7 against 161.8 min). Cannot say: a build without barriers (82 to 164 min for the same
   counts), rounds, or the baseline. It is the precedent for accepting a bounds model at a systems venue.
4. **BSP** (Valiant 1990; knowledge only). Can say: rounds with barriers as summed supersteps. Cannot derive the
   number of rounds from failures.
5. **The universal scalability law** (Gunther; named by LM Teams as future work, p. 12). Can say: a speed-up that falls
   as writers are added, from contention and coherence terms. Cannot say which resource binds, and its two numbers are
   fitted to one system against itself at one writer; with eight runs it is a curve, not a mechanism.
6. **Fork-join maxima** (Nelson and Tantawi 1988, knowledge only). Can say: the cost of a barrier grows with the
   number of parallel tasks through the largest of their times. Our chain term carries this only as "the slow write".
7. **SquidAgent's criterion**. Can say: parallel pays only when the saved time exceeds overheads a serial agent does
   not pay. Cannot predict a total, and its token proxy leaves checks out.
8. **Co-Coder's W(P) + lambda C(P)**. Can say: coupling between writers costs, and a partition can trade chain against
   cut. Cannot predict time (lambda set, weights from interface size); testing is off its clock.
9. **Yang and Zhu's composition**. Can say: sum, maximum, loops, products. Has no limited resource.
10. **A fitted curve** of time against places. In the hypothesis's own test it misses left-out jobs by 1.5 to 3.7
    (section 6) and says nothing of a changed pipeline.
11. **A discrete-event simulation or a closed queueing network** of lanes and slots. Can place each build between the
    bounds given distributions. Explains nothing alone; the right check of where a barrier-free build falls.

What a reviewer will write: "the bound is Graham's, the yield is a product, the limit is bottleneck analysis; what is
new?" The answer has to be the measured part: the plain session's seconds a place, the slots binding, the rounds
growing with size, and predictions written before the runs.

## 3. What published pipelines report against one agent, and the bar for jobs of an hour or more

| paper | baseline | jobs | time | other |
|---|---|---|---|---|
| SquidAgent (NeurIPS 2026) | Claude Code, `claude -p` | 9 designed, built from nothing; Claude Code 529 to 2,297 s, mean 1,232 s (Table 6, p. 20); runs a task not stated | 2.6x mean wall time (p. 1); mean 483 s | quality by an LLM rubric 98.2 against 97.1 % (p. 8); no tests |
| Co-Coder (preprint) | own sequential agent (gpt-5-mini) | 28 projects, 3 runs each; sequential means 800 s and 2,756 s (pp. 7-8) | 1.81x and 2.10x, "excluding testing" (p. 6) | tests passed 56.8 to 68.1 % and 20.1 to 34.1 %; Claude Code agent teams fastest (680 s) and lowest (16.3 %) |
| CAID (preprint) | single OpenHands agent | Commit0-Lite, PaperBench; single agent 693 to 2,525 s (Table 2, p. 4) | slower on every row (Sonnet 4.5: 693 to 1,583 s) | +6 to +26 points accuracy; cost 2 to 4 times |
| CodeCRDT (preprint) | own sequential mode | 6 tasks under 100 lines, 50 runs a mode | -21 % to +39 % by task, +13 % overall (Tables 3-4) | 82 to 189 % more code on coupled tasks |
| LM Teams (preprint) | same harness, one agent | 20 one-function subtasks, runs of 38 to 191 s | at best 3.35x against a 3.57x bound; median 0.85x self-claiming (pp. 6-7) | Claude Code teams on Opus 4.6: about 1.4x at best (p. 18) |
| sub-agent concurrency study (passage) | the same agents with concurrency off | 354 tasks, 2,124 executions, long-horizon benchmarks | not located by me (the collector quotes 27.8 against 17.5 min on SWE-bench Verified) | tokens 1.41 to 3.31 times sequential (its lines 19, 157) |
| parallel-subagents study (passage) | a single agent | repository construction, budgets up to 20 hours of agent time (line 171) | equal-time framing | +1 to +5 points at 2.6 to 3.8 times the cost; at equal cost the single agent scores higher (lines 16, 152) |

What this means for a paper about our pipeline. No planned pipeline has been shown, in what was read, to beat a plain
session on jobs that take that session an hour or more, as changes to an existing repository, judged by its tests.
The reported gains (2 to 2.6 times) come from jobs built from nothing, of 9 to 46 minutes, with checks absent or off the
clock; where checks and merges are in the loop, the parallel side was slower. So the bar is: a wall-time ratio above 1,
and near 2 to stand beside those claims, against plain Claude Code (and Claude Code agent teams), on 20 or more jobs of
an hour or more on several repositories, three runs each (CodeCRDT's spread of about 22 s on 61 s shows one run is
not enough), with the repositories' own tests passing at least as often, tokens reported, and each job's prediction by
the formula written before its run. By our own formula the kit as designed meets that bar only for places that need
thought with quick checks, at 50 lanes: 1.68 (1.10 to 2.52) at 1,000 places; at 350 places 1.32 (0.83 to 2.14); every
other kind stays under 1. An hour of plain session is about 360 to 2,400 places at b = 1.5 to 10 s; of the 900 counted
changes 2.1 % have 100 places or more. The formula is the part of the work that already stands out; the pipeline does
not yet.

## 4. Venues, by framing, and what a paper there has to show

Dates are from the collectors' catalogues (read from the venues' pages unless marked); today is 11 December 2026.

**Framing 1: the pipeline, with the formula as the part that explains and predicts it.**
- ASE 2027 research track: 10 March 2027; the 2026 call gave 10 pages plus 2 of references, an artifact link or a
  reason, a data availability statement. ISSTA 2027 (11 January 2027) and ICML 2027 (abstract 14, paper 22 January
  2027) are too close for runs not yet made. FSE 2027 industry track 23 January 2027 (via search). NeurIPS 2027: the
  home of SquidAgent (footer, p. 1); dates not looked up.
- What the accepted or preprint papers of this kind show (read): SquidAgent, 9 tasks, 7 baselines including plain
  Claude Code, wall time and output, a quality rubric, an ablation of each part (p. 9), a sensitivity sweep of its one
  margin and a transfer test on 3 outside tasks (p. 27). Co-Coder, 28 projects with 3 runs each, 3 baselines including
  Claude Code agent teams, tests passed, time and cost per project (Tables 1-2). CAID, 2 benchmarks, 3 models, the
  number of engineers varied (Fig. 3). So a paper here needs: 20 to 30 jobs, 3 runs, plain Claude Code and agent teams
  as baselines, tests as the judge, time, tokens and jobs finished; an ablation of each part of the pipeline; and the
  formula's predictions per job beside the measurements, which none of them has and which is the distinctive part.

**Framing 2: the formula as a law for the whole kind of pipeline.**
- ICPE 2027: research papers closed (November 2026); Emerging Research track 1 February 2027; Artifact track
  4 February 2027; its call names "explanatory and predictive models ... validation, calibration, transfer" and
  "agentic workflows". SIGMETRICS 2027 winter cycle, 11 January 2027 (aggregator only; the official page was not had).
  MASCOTS, IFIP Performance: not looked up. Page limits of these: not had.
- What the accepted paper of this kind shows (ARIA, Middleware 2011): inputs measured from logs as a profile and
  carried to other sizes and resource counts; bounds that hold and a prediction within 10 % on four jobs of one
  cluster (pp. 165, 180); a use of the model (sizing for a deadline, missing by 2 to 7 %, pp. 181-182); a failure
  model checked against killed workers (p. 182). A law for the kind must in addition be checked on pipelines other than
  ours: CAID, Co-Coder and SquidAgent publish their code (each names its repository), but none publishes the counts the
  formula needs (lanes, slots, visits, rounds), so they would have to be run again with logging.
- The error to report: per job, as a factor, with the jobs left out named (as the hypothesis does). Ours is 1.37 given
  a run's counts and 1.75 from places alone, on five jobs; ARIA's is 10 %; LM Teams reports the shortfall from a bound.
  A law claim needs the error well below the spread between two runs of one job (1.29 for the kit, 1.83 for the
  session) or must be stated as bounds with the measured position between them.

## 5. What is still not known, and what was not had

Not known after this reading:
- Whether any planned pipeline beats a plain session on hour-long changes to existing repositories. Nothing read
  measures it; the closest long-job studies (concurrency on against off; parallel subagents) found more tokens and no
  clear time gain, and were read only as passages.
- b, the plain session's seconds a place, for kinds of job beyond our five jobs; no paper models it, so there is no
  published value to borrow.
- How a planner's time grows with the job beyond 352 places; no paper measures it.
- Whether failures are independent across places at the scale of hundreds (our variants failed together); no paper
  models rounds.
- Whether the formula fits any pipeline but ours; the published systems do not report the counts it needs.
- How many real changes take a plain session an hour: Herzig and Zeller (passage: up to 15 % of bug-fix change sets
  tangled; at least 16.6 % of files wrongly linked) and the commit-size study (passage: 1 to 3 lines the most common
  commit) say large changes are rare and mixed, but give no hours.

Not had: full readings of 2610.10263, 2611.33893, Herzig and Zeller, the commit-size study (window's checkpoint line);
CAID's appendices with its t-tests; the classical texts (Graham 1966 and 1969, Garey and Graham 1975, Brent, BSP,
Nelson and Tantawi, Gunther, Denning and Buzen), cited from knowledge and marked so; the dates and page limits of
NeurIPS 2027, MASCOTS and IFIP Performance, and the page limits of ICPE and SIGMETRICS; lists of accepted papers for
2027. No search or request was made by this session.

DONE
