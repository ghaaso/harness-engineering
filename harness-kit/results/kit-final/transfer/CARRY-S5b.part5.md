
---

## Part 5. The five lists

### (a) Entries not carried, grouped, each group with its reason

64 entries. The lead files' lists of "Others" and "Not found" are not entries of the account and nothing is taken
from them.

1. **Computations of the field whose law has no quantity to stand on in the kit (3).** P08-14 (a realignment is
   accepted only above a log-odds threshold of 5.0 against the reference: the law is a ratio of likelihoods built from
   base qualities, and the kit has no graded likelihood for a variant; only the shape "the winner has to beat no
   change by a margin" is left, and a shape is not carried). P08-15 (among duplicates the best-scored is kept; the
   score is a sum of base qualities). P08-21 (likelihoods kept as logarithms and sorted before they are summed: the
   numerical care of a long product).
2. **How the system's own code and project are kept; no mechanism of organising work at width (6).** P08-48 (data
   migrated across versions, each migration tested), P08-49 (review and a test suite on every commit), P08-50 (design
   proposals argued in a kept record), P13-36 (two user interfaces, a batch command line and a notebook), P13-41 (the
   code measured by statement counts, branching complexity and Halstead effort: the text joins none of these to
   faults or to time), P13-42 (tests on every commit; the release rhythm). Their figures are in list (b).
3. **Leads whose source is not on disk (28).** Not opened, and so by the brief not carried; nothing was fetched.
   From the lead file P1: P12-31, P12-37, P12-38, P12-39, P12-40, P12-44. From P2: P12-58, P12-59. From P3: P12-61
   (the folder `kit-arch-2026-12-01\A\nextflow-docs` holds three design records, not the page on arrays), P12-71.
   From S1: P12-74, P12-75, P12-78, P12-79 (only model cards are on disk), P12-80 (no primary source exists; the lead
   itself says so), P12-82, P12-83. From S2: P12-84, P12-85, P12-86, P12-87, P12-88, P12-89, P12-90, P12-91 (one
   sentence on effort and the cache was met in another page and is in S5b-38), P12-92, P12-95, P12-96.
4. **Leads whose source is on disk and is read whole in another account of this round (26).** The reading is carried
   by that account's session; the lead is a summary of an abstract or a page and holds nothing the reading lacks.
   Session S3a (`ACC-O3-agents`, `ACC-P46-agents`, `ACC-P48-agents`, the old `FIELD-KIT-agents.md`): P12-32, P12-33,
   P12-34, P12-35, P12-36, P12-41, P12-42, P12-43, P12-56, P12-57, P12-81, P12-97 (of its five sources the one on disk
   is the second of these). Session S4b (`ACC-O7c-agents`): P12-46. Session S2, done, in its blocks on clustering
   (S2-4), the second copy of a slow task (S2-11), the placeholder (S2-12), state set up once (S2-10), the nested
   scheduler (S2-19), the pool's size (S2-22), reuse by a key made from content (S2-28), work placed where its inputs
   are (S2-29) and the lost worker's task (S2-34): P12-60, P12-62, P12-63, P12-64, P12-65, P12-66, P12-67, P12-68,
   P12-69, P12-70, P12-72. Session S1, done, in S1-23, S1-28 and S1-49: P12-76, P12-77.
5. **A lead whose source is on disk, is read by no account, and was not read here (1).** P12-55: the file
   `kit-arch-2026-12-01\B\agent-orchestrator\architecture.md` has 1,451 lines; a search opened eight of them and did
   not meet the lead's statements (failed checks and review comments sent back to the worker that owns the branch).

### (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| one genome through the standard pipeline on one node | about 120 h; the four middle stages over 110 h | X-074 lines 156 to 158, 373 to 375 |
| one genome's data at 60-fold coverage | about 1.4 billion reads, about 600 GB raw, 225 GB compressed | X-074 lines 331 to 337 |
| the same sample in three stores | 234 GB, 112 GB, 185 GB; a smaller one 14.5, 3.6, 11.4 GB | X-074 lines 1867 to 1881 |
| machine prices in the thesis | 6.20 dollars an hour (32 processors, 244 GB); 0.70 (8 processors, 61 GB) | X-074 lines 1805 to 1810 [opened] |
| the workflow engine's rate on one workstation | "roughly 35 000 processes per hour" | X-088 lines 992 to 998 [opened] |
| a runner taken as lost | after two heartbeats missed in a row; the interval is not given | X-088 lines 787 to 788 |
| a stored table of all paths | 226 million rows, 200 GB, at one million nodes | X-088 lines 839 to 841 [opened] |
| a document per entry against a row per fact | 25 times smaller; 1.5 times smaller than the raw files; one query 75 times faster in all, 6.5 in the database | X-088 lines 873 to 886 [opened] |
| the database of that benchmark | 7,318,371 nodes | X-088 lines 853 to 855 |
| the project's own upkeep | 42 migrations per back end; over 1,000 tests on each commit; 47 plugin packages, over 90 codes, about 80 workflows | X-088 lines 653 to 654, 627 to 628, 685 to 687 |
| prices used for two models | 3 and 15 dollars a million input and output tokens; 0.03; a run 0.07 against 0.00066; a person 4 to 12 dollars a question | X-068 lines 588 to 590, 628 to 631 |
| step caps of the agent framework | 10 steps; 18 in one environment | X-068 lines 465 to 466 |
| the worth of outcomes in two environments | right 1, wrong -1, unsure 0.1 | X-068 lines 1219 to 1223 [opened] |
| sizes of its task sets | 7,473 and 1,319; 112,779 with 7,405 for evaluation; 248 (49 held out); 500 and 150; 40 | X-068 lines 315 to 416 |
| the robot laboratory's run | 17 days; 57 targets; 36 made; 353 experiments; 105 recipes gave their target | X-071 lines 15 to 16, 121 to 123, 340, 153 to 154 |
| its exception rate | "about 3.9% over 1.5 years of operation" | X-071 lines 515 to 516 |
| its capacity | four furnaces of up to eight samples; a 4 h hold; an 8-minute scan | X-071 lines 486 to 488, 185, 509 |
| its reading ensemble | 100 networks, half of the connections dropped | X-071 lines 527 to 532 [opened] |
| its knowledge base and store | 33,343 procedures from 24,304 publications; 88 pairwise reactions recorded | X-071 lines 496 to 497, 206 to 208 |
| the laboratory software's sessions | 100 experiments in about seven hours; 25 a session in two cases; 200 emulated runs for a comparison | X-070 lines 433 to 435, 293 to 294, 493 |
| accelerator machines, hourly, as printed | 32.8 dollars for one 8-accelerator type; 12.24 (4) to 24.5 (8) for another; on the second cloud 7.4 (2) to 29.4 (8); processor machines 1.36 and 1.75 | X-080 line 579 [opened] |
| host processors per accelerator | 12, fixed on the clouds; the gain ends after 48 at 8 accelerators (one program) | X-080 line 582 [opened] |
| the ceiling of that software | one system, 8 accelerators | X-080 line 615 |
| agreement of the fast programs with the originals | about 99.5 %, from earlier studies | X-080 line 121 |
| the planning tool | a stop set of 17,422,831 items; 7.1 s to a first solution, 38.7 s for a search; 55 of 100 solved | X-063 lines 166 to 172, 263 to 264 |
| its code, against the other tool's | 1,095 core statements (2,336); complexity 2.2 (3.4); Halstead effort 22.0 (116.8); over 85 % covered by tests | X-063 lines 256 to 259 [opened], 151 |
| the platform's workflow fan-out (documentation, not exercised) | a hold of 5,000 ms; 16 agents at once (1 to 256); 4,096 items a call; 1,000 agents a run; 6 attempts on a stall | `B\cc-docs\workflows.md` lines 354, 365 to 368, 433 [opened] |
| the platform's cache | the match is exact; "There is no per-file or per-segment caching" | `B\cc-docs\prompt-caching.md` line 17 [opened] |
| another vendor's helper defaults | 30 turns; 10 minutes | `B\gemini-subagents\subagents.md` lines 371 to 372 [opened] |
| tokens of a helper system, a vendor's figure | about 4 times a chat for one agent, about 15 times for a system of helpers | `B\anth-research-system\multi-agent-research-system.txt` line 47 [opened] |
| one coding project by 16 sessions | nearly 2,000 sessions; 2 billion input and 140 million output tokens; 100,000 lines | `B\anth-c-compiler\building-c-compiler.txt` lines 40, 115 [opened] |
| a swarm on one code base | about 1,000 commits an hour at the peak; 10 million tool calls in a week; over 70,000 conflicts in one system, under 1,000 in four hours in its successor | `B\cursor-selfdriving\self-driving-codebases.txt` line 158; `B\cursor-swarm-econ\agent-swarm-model-economics.txt` line 182 [opened] |
| a retrieval helper | at most 4 turns of up to 8 calls; served at over 2,800 and over 650 tokens a second | `B\cognition-swe-grep\swe-grep.txt` lines 76, 82 [opened] |

### (c) Statements of `TRANSFER.md` that these accounts contradict or sharpen

| # | its lines | what it says | what these accounts add | block |
|---|---|---|---|---|
| 1 | 277 to 281 | a job with too few pieces balances badly; a two-minute job spent 75 % of its time being scheduled | a second measured case: the shortest stage takes 0m43 at 32 nodes and 1m20 at 128; the whole reaches 76 % of linear from 32 to 128 | S5b-1 |
| 2 | 1161 to 1167 | a shared header spread over every record "at negligible cost", reversed four years on | the condition of "negligible" is named in the 2015 thesis: the store's encoding of repeats; the failure in memory is foreseen there | S5b-5 |
| 3 | 1168 to 1169 | rules of order nobody writes down caused errors found only by rebuilding | its size (5,000 of 180 billion bases), a second stage with corner cases, and two wordings of the cause | S5b-4 |
| 4 | 207, 1315 to 1316 | whether a request reads a prefix another wrote: "assumed yes", read and not exercised | the platform's page states the mechanism for workflow agents: all but the first are held until the first's response begins, at most 5,000 ms. Still not exercised | S5b-38 |
| 5 | 203 | 16 workflow agents by default, settable 1 to 256 | the same at the page's line 365; fewer on fewer processors; 4,096 items a call; 1,000 agents a run | S5b-38 |
| 6 | 725 to 729, 760 | a stronger model can do a weaker one's work and not the reverse ("assumed, not shown") | narrowed: with selection a weaker, trained model did the stronger one's single-attempt work on one kind of task at about a hundredth of the price and could not on another; and a dearer resource pays only above its price ratio | S5b-22, S5b-31 |
| 7 | 563 to 570 | M from the pass share (9, 4, 2); independence is the real requirement and is not known | a measured case in another field: 0.30 a try and up to five tries gave 0.53, not 0.83; two unlike tools both solved 47 items where independence gives 34 | S5b-26, S5b-33 |
| 8 | 571 to 573 | with no check there is only agreement among variants | its sizes: about 20 points, most by four samples, a ceiling of 0.89 to 0.90 out to 945 samples; it needs bins | S5b-20 |
| 9 | 580 to 582, 546 to 549 | two allocation laws (least weighted failure; the square root of frequency) | a third for the same place: attempts in proportion to one less the pass share | S5b-24 |
| 10 | 790 to 791, 820 to 821 | a worker hands back what it does not do right; whether a model can tell is not known | a stated worth for "unsure" (0.1 against plus and minus 1) puts the line at a 0.55 chance of being right; there it was learned by training | S5b-19 |
| 11 | 853 to 859, 868 to 869 | the record has to be sufficient; its facts come from programs | sufficiency by the order of writing (the record first, the run made from it), with the field's own limit; makers kept apart from orchestrators, with cardinalities a program can check | S5b-10, S5b-11 |
| 12 | 741 to 742, 1222 to 1223 | a place equal to one already done is copied | the key takes in the inputs' keys; and the premise ("we already know what the outputs are going to be") fails for a model, so reuse stands for passed results only | S5b-13, S5b-27 |
| 13 | 1230 to 1233 | "waiting is by event" | under polling one internal step moves per interval; three times on 400 chains of three; the same system polled in 2015 | S5b-15 |
| 14 | 645 to 649 | the kit needs well under ten decisions a second | one event-driven engine on a workstation ends about ten processes a second | S5b-15 |
| 15 | 992 to 1003 | every remedy measured to work acts before the write; the sources are preprints with two to eight writers | accounts from practice at 16 and at hundreds of writers, unmeasured in the papers' sense: a lock shared by 20 gave the throughput of 1 to 3; a gate of full correctness made the work serial; decisions recorded with checked references; a known-good reference to spread failures. One of them accepts a steady low error rate inside the run, against lines 464 to 465 | S5b-34, S5b-35 |
| 16 | 230 to 238, 316 to 319 | width is a rate of tokens | a vendor's own figures: a system of helpers at about 15 times a chat's tokens against 4 for one agent; tokens explain 80 % of the variance on one search benchmark | S5b-36 |
| 17 | 603 to 605 | work whose worth is judgment has no selector | a second case: a loop with four people rating did not settle | S5b-30 |
| 18 | 1181 to 1183 | several programs ran fastest on 4 of 8 accelerators; try on a reduced dataset first | the table whole: the best width runs from 2 to 8 by program; one program is slower at 4 and 8 than at 2 | S5b-31 |
| 19 | 542 to 545 | proposers of unlike kinds have unlike strengths | two unlike tools together solve 70 of 100 against 55 and 62 alone | S5b-33 |
| 20 | 889 to 890 | "read only what the computation needs" | its sizes: leaving out 60 % of the bytes gave 1.7, filtering half the items gave 1.3 | S5b-9 |

### (d) New places where two mechanisms compete

Each: the place; the mechanisms with where each holds; what would settle it. Nothing is decided here.

| # | the place | one mechanism | the other | what would settle it |
|---|---|---|---|---|
| 1 | what a worker is given | everything that may matter: an over-report is safe and a miss is not (S1-11; the record's section 9, question 1) | chosen for precision: a wrong inclusion costs more than a miss (S5b-25) | whether the worker can search again (a worker that loops) or cannot (one request); reads of what was not given, by kind of worker (the record's measurement 14) |
| 2 | the variants of one place | one shared prefix or setting, so that they run as one batch (S5b-26; the record's group 4, point 1) | different prefixes, so that they fail differently (the record's group 4, point 3) | how alike variants fail with and without a shared prefix (Q9), and what a second prefix weighs (Q3) |
| 3 | how attempts are spread over kinds of place | in proportion to one less the pass share (S5b-24) | by ln(1 - P)/ln(1 - q) (the record), or by the square root of frequency (9 b) | the pass share by kind, and which loss is counted: a place left failed, or tokens |
| 4 | accuracy inside the run | a needed accuracy per place before it lands (the record's group 3; S5b-21) | a steady low error rate with a clean-up at the end (S5b-34) | whether a fault landed in one place makes other workers fail or pile onto it, and whose tree the run works in |
| 5 | the claim on a task | a lock by file (S5b-35: it served 16 with whole tasks; S5b-38: the platform's task list) | no shared claim: tasks handed out from above (S5b-34: locks failed at 20), or a dispatcher that is a program (the record's group 5) | how long a claim is held against how often the shared file is touched; with a program handing out, the question does not arise |
| 6 | reachability | stored for every pair (S5b-14, the 2015 form) | computed at the question (the 2020 form; S1-13) | rows per node on the repository's own map; questions asked per edge changed |
| 7 | after a failure with the same inputs | no second run: the key or the intermediate state is already known (S5b-13, S5b-27) | a second try from a fresh start (the record's group 3, point 4) | how often a second try on equal inputs passes where the first failed (Q8 counted by tries) |
| 8 | how the variants of a hard place are chosen | one after another, each from all results so far (S5b-30; S2-17) | M at once (the record's group 4, point 2), or rounds between the two (S5b-26 took a batch first and a sequence after) | the time of one write and check (Q13) against what a later variant gains from an earlier failure |
| 9 | waiting on a batch | the next step when all of this step have finished (S5b-16, S5b-36) | the next task as each one finishes (S2-8; the record's group 1, point 3) | the spread of times within a batch (the record's measurement 12) |
| 10 | a decision several pieces lean on | every worker sees every other's whole trace (S5b-37) | a recorded decision that pieces point at through a checked reference (S5b-34), or the neighbour's side as fixed text written first (the record's group 1) | tokens per worker for each; whether a program can check such a reference in the repository's language |
| 11 | the tier for a kind of place | the cheaper tier with several variants and a selector (S5b-22) | the dearer tier once, where its fold is above its price ratio (S5b-31) | the pass share by tier and kind (Q8), the weights (Q3), and whether the place has a check that runs |
| 12 | how landed changes are checked together | a sweep that groups changes whose reaches overlap (S5b-8) | the record's competition 6: batches, pairs, or any order | the share of faults that belong to two places; the cost of the ordering pass |
| 13 | order among ready work | the oldest first (S5b-29) | by worth, by lap, or the slow ones first (S2-24; the record's group 2; S5a's C11) | the spread of times by kind of place |

### (e) What would have to be measured, cheapest first

By a program on what is already on disk, with no model and no tokens:
1. Rows of all-pairs reachability per node on the repository's own map, and the length of its chains (S5b-14).
2. The largest set of places whose reaches meet, on past jobs (S5b-7; the record's measurement 15).
3. The shares of the kinds of content (bodies, signatures, comments, tests) in the repository's text, in tokens
   (S5b-9).
4. How often equal request keys come again, within and across past jobs (S5b-13).
5. From past transcripts: hand-overs of a product through a window, per job and by kind (S5b-3); wakes of waiting
   sessions times their windows (S5b-15).

Small runs, each needing the owner's word:
6. The four weights of the meter (Q3), the record's first measurement; it sizes S5b-5, S5b-22 and S5b-31.
7. Whether the helpers of one workflow fan-out read the first helper's prefix: the cached-read count of the later
   helpers' first requests, with the hold on and off (S5b-38; Q5; v2's test step 1).
8. The time to hand out one request and to read one prefix (S5b-1; Q13).

On real places:
9. The pass share by kind of place and tier, and by number of tries, with the estimate of S5b-6 (Q8); it sizes
   S5b-22, S5b-26 and S5b-32.
10. How alike tries at one place fail: M variants, the table of joint outcomes, once on a shared prefix and once on
    different ones (Q9; S5b-20, S5b-26; competition 2).
11. The ceiling of a vote: the share of places whose most frequent variant, binned by behaviour, is wrong (S5b-20).
12. Whether a worker's "unsure" goes with being wrong (S5b-19).
13. Time against width for each kind of place, on a small sample; check slots per writer where the gain ends
    (S5b-31).
14. The share of failed places whose cause lies in the request, the map or the plan (S5b-28).
15. Faults found later per landed place, among places whose checks passed (S5b-4, S5b-21).
16. The spread between runs of the kit on one job (S5b-33).

### What this file does not hold

- The sources of the twelve leads that are carried were opened by search at the lines named and were not read whole.
- 28 leads have no source on disk and one source on disk was not read (list a, groups 3 and 5).
- What the texts put into supplements that are not on disk: the laboratory software's S1 File (its overhead figures
  and the detail of every case), the robot laboratory's supplementary notes (its control software and its
  active-learning detail), the accelerator study's Table S1 (the figures its text quotes for the newer machines).
- The old account's entries for these systems (C4 and C10 of `FIELD-PUBLISHED-SYSTEMS.md`) are S5a's and were met
  here only by search.
- No laboratory procedure was read for or written; the platform's safety check stopped nothing in this session.
