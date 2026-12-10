
## Lists

## (a) Entries not carried

27 entries, in five groups, each with its reason.

1. **The map's "not read" rows of the two old accounts (12): A8-073 to A8-084.** They record what an account's
   reader did not read, or how the account was written; none holds a mechanism. Three of the unread parts have been
   read since (A8-080 the STORM appendices, A8-082 the CAID appendices, A8-083 the ParallACT appendices: by the new
   account `ACC-O3` and, for the last text's lines 1895 to 2913, by this session) and are carried from there. Still
   unread: A8-081 (Claim Plane's section 9 on neighbouring systems), A8-073 (the paper on re-entrant lines, not
   had), A8-074 and A8-075 (the rest of one book; another's reference lists), A8-077 (the recommender's model
   pages, not on disk). A8-076 says that the fixation review gives no way to tell a limit of the framing from a
   limit of the problem. A8-078, A8-079 and A8-084 are notes on lost Greek letters, items owed and unchecked figures.
2. **Laws of linear loops stated in the frequency domain (6): A8-028 (the conservation of sensitivity), A8-030
   (the maximum-modulus limits), A8-031 (rules for placing poles), A8-035 (how large a perturbation a loop
   survives), A8-036 (how model error reaches performance), A8-037 (trade-offs among six transfer functions).**
   Each is a law of a loop written as a transfer function, with sensitivity, poles and zeros defined. The kit has
   no loop written so; to carry them now would be a likeness. They become usable the day a controller on the meter
   is modelled as such a loop; their laws and sizes stand in `FIELD-KIT-learning.md` lines 384 to 501.
3. **Steps and lists for the designer, without law or size (3): A8-018 (twenty concepts related to fixation, whose
   relations "have not been investigated"), A8-024 (the core of design literacy: "few if any immutable and
   agreed-upon laws of design" [opened ulrich l.1101]), A8-039 (the six-step design spiral and how to phrase a
   design question).** They are the designer's method, used in `TRANSFER.md` section 1; nothing in them is a part
   or a quantity of the kit.
4. **Descriptions and proposals the text itself did not test (2): P45-16 (how three systems of the data set are
   built; no law or size beyond what S3a-13 carries), P45-17 (remedies "named but not tested": clearer prompts,
   voting, confidence thresholds, memory management; the tested ones are in S3a-14).**
5. **Set-up details of one product (4): P48-32 (its two operating modes), P48-38 (where execution approval is
   asked), P48-41 (how a worker's instruction files are layered), P48-42 (its own test suite).** A project's
   README; no law, condition or size for the kit.

Outside the count, not read by anyone: GPTSwarm (X-277: the PDF on disk is cut short and gives no text); lines 4909
to 5303 of the Darwin Godel Machine text (code of two editors); the reference lists of the five agent papers.

## (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| tokens of one coding run, one agent holding two requirements (Opus 4.8, contradictory family; thousands) | fresh 1.4; written to cache 37.7; read from cache 854.8; output 14.6; effective 197.6 | X-273 table 18, l.2223-2263 [opened; read by order, each row checked against the cost formula] |
| the same, complementary family | 0.1; 72.4; 2,525.4; 26.7; 458.4 | the same table |
| the same, orchestrator with two sub-agents (contradictory) | 1.7; 84.1; 980.2; 25.6; 312.0 | the same table |
| the same, two agents side by side, unaware | 2.3; 50.5; 966.2; 16.4; 231.6 | the same table |
| the same, in turn AB; ABAB | 2.4; 51.1; 969.0; 16.6; 233.3 and 4.8; 83.6; 1,506.4; 26.6; 372.0 | the same table |
| the weights of that study's one cost number | input 1, cache-write 1, cache-read 0.1, output 5 | parallact l.185 [opened] |
| the harness of those runs | Claude Code 2.1.269, Opus 4.8, high effort, 1M window | X-273 l.2817 [opened]; A8-066 |
| a receive that waits | up to 90 s | X-273 l.2898 [opened] |
| cost against writers allowed (2, 4, 8), shared workspace | $199, $292, $429; elapsed time about constant (13 h over 16 repositories) | storm l.445 [opened] |
| the hold given to a refused writer | up to 30 s | storm l.200 [opened] |
| one run of a self-improving search | about USD 22,000, about 2 weeks; 60 tasks cost $350 or $5 by model | P45-26 |
| one run of the simpler design search | $300 to $500 | P46-1, P46-8 |
| a model judge over traces | $1.8 a trace on average; traces of over 15,000 lines | P45-3, P45-1 |
| one build of a 22-role system | 400 to 500 and more agent calls | P48-1 |
| planner and final answer in an eight-way question | 1.88 s and 1.62 s; a search 0.61 s on average, the slowest 1.13 s | O3-23 |
| tools' share of an agent's end-to-end time | 45 to 57 % | P46-27 |
| a pattern predictor's overhead | under 100 ms | P46-33 |
| a guess against a person typing | 2 to 3 s against about 30 s | P46-23 |
| chance that all of k servers are busy (load A, servers k, chance) | (20, 30, 0.025), (100, 117, 0.064), (500, 527, 0.158), (1000, 1029, 0.262) | Q1-27 |
| states of 49 stations with 24 states each | 24^49 | Q1-11 |

## (c) Statements of `TRANSFER.md` that these accounts contradict or sharpen

| # | `TRANSFER.md` | what these accounts say |
|---|---|---|
| 1 | line 208 (Q6: "for a worker that writes code: not known") | Sharpened. Table 18 of X-273 counts coding runs of others: tokens re-read over tokens taken in (fresh plus written) are 854.8 / 39.1 = 22 for one agent on the contradictory family, 2,525.4 / 72.5 = 35 on the complementary, 980.2 / 85.8 = 11 for the orchestrator, 966.2 / 52.8 = 18 for two side by side [mine, from list (b)]. Another harness version and other tasks; inside the record's 13 to 39. |
| 2 | line 205 (Q3: "not known") | Sharpened. A weighting in use elsewhere: 1, 1, 0.1, 5 after one model's prices (S3a-28). A first guess; the meter's own weights stay unmeasured. |
| 3 | lines 970-972 ("82.5 against 63.8 ... and 66.4") | Confirmed at storm l.22 and l.452 [opened], and sharpened: these are means per repository; by tests passed the three are 46.2, 24.6, 20.7. Without the one-line intent comments the same system gives 70.9 and 26.6 (O3-31): part of the gain belongs to that convention. On small self-contained repositories one agent stays ahead (O3-32). |
| 4 | line 983 ("conflicts fall from 67% to 18% of runs") | The source disagrees with itself: its body prints 67 % to 18 % (l.334), its appendix M 65 % to 15 % (l.2791) [both opened]. |
| 5 | lines 981-985, 994 (talk does not carry) | Sharpened with the cause and the sizes (S3a-10): "ill-timing rather than unwillingness"; 21 to 23 % of messages read before the first edit; agreements more frequent under set sync points (72 % against 46 %); runs with an agreement pass more often (36 % against 24 %). |
| 6 | lines 992-994 ("Every remedy that was measured to work acts before the write ... None acts after") | Sharpened. Three remedies at or after the write have measured, smaller effects: the version check at the write (S3a-1); sync points over a queue against unaware work, 16 to 32 with p = 0.039, at 2.23 times the tokens (S3a-8); a reconciler on open-weight models, 9 to 19, significant in 4 of 6 (S3a-12). The largest effects remain before the write: one hand (62), an owner named (29 to 61), the neighbour's change described (98 %). |
| 7 | lines 999-1000 ("a model that resolves the merge passed 16 %"; the merger session marked as the weak path) | Sharpened. The resolver of that study is a model of half a billion parameters (X-273 l.2803 [opened]). The 16 % does not measure a join made by a session of the working model. |
| 8 | lines 336-338 ("none of the measured systems has C1's three devices") | Sharpened. Two have the first device in small: undefined functions committed as stubs before any delegation (O3-28, O3-35), and coupled files packed into one assignment with their users after it (A8-048). B4's description of the finished neighbour is the second device's margin. |
| 9 | lines 477-483 (few tries; the shares a and b) | No text of this group counts faults found later by the number of tries. The built systems allow 3 to 5 tries with a stuck window (S3a-16, S3a-40); one and the same change scored 0.47 to 0.53 over three rounds (S3a-39), so one try's outcome is a noisy sign. |
| 10 | lines 563-567 and 580-582 (the number of variants; the allocation law) | Sharpened by a cost side (S3a-33): only distinct branches add to the chance and all are paid; a stopping rule adds branches in falling confidence while the marginal chance times the gain covers a branch's cost. |
| 11 | line 1296 (section 5, row 5: an early start "only where the look returns before the next write builds on it") | A law is at hand (S3a-33): one step ahead, hits per step q / (1 + q), the saving bounded by the check's share of the chain, wasted writes (1 - q) / (1 + q) [mine]. |
| 12 | lines 497-498 and 1301 (a look by a model as a layer) | Measured agreement of model judges with people: kappa 0.77 and recall 0.77 over failure kinds; 90 % and kappa 0.67 over conversations; one round at 17.6 where people gave 9.7 (S3a-15). |
| 13 | lines 645-649 (one dispatcher holds; the centre does not bind) | Not contradicted. Sharpened by S3a-36: when one stage is made faster the returning workers bunch onto the next limit, and the order of their release becomes a control of its own. |
| 14 | lines 1257-1258 (B1 to B5 "→ group 10 (the whole of it)") | Fourteen mechanisms of that account had not reached the record: A8-047, 049, 052, 053, 055 to 059, 061 to 064, 068. They are carried in S3a-2 to S3a-8. Of the learning bank, 29: carried in S3a-38 and S3a-43 to S3a-56, or listed in (a). |
| 15 | lines 782-783 (the returning item "cannot wait in the queue for itself", Zukerman lines 15054 to 15056) | Not contradicted; the words were not found in that copy by this session's search (a line break may hide them). The load law itself was opened at l.15066 and l.15236. |
| 16 | lines 1261-1262 (D1, D2: a fixed number of tries "is outside the model") | Confirmed and widened (S3a-43): the queue forms also need Poisson arrivals and exponential service, which the kit's rounds and near-constant checks do not give; the load law r / (1 - f) needs none of it. |

## (d) New places where two mechanisms compete

| # | the place | the mechanisms | what would settle it |
|---|---|---|---|
| 1 | when a writer's reads are tested | before the write, on declared reach (S3a-6); at the write, on the versions read (S3a-1); after it, by merge and tests (S3a-5) | on the same jobs: the share of work refused at each point, and the tokens spent on work later refused |
| 2 | when a unit may start | all of a level, then a barrier of gates (S3a-4, P48-10); each unit as soon as its inputs have landed (S3a-4, A8-059) | the time pieces stand waiting at the barrier, against the faults the per-level gates catch |
| 3 | the piece's own check | in the worker's hands while it works (S3a-9); kept from the writer so that it stays an independent look (the record's group 3, point 3; S3a-42) | faults found later per landed place, and tokens, under each |
| 4 | what a remake is given | nothing of the earlier attempt (the record's reset; S3a-56); the earlier attempts with their test results (S3a-40); a tree of what was tried and how it scored (S3a-39); another's path (S3a-11: overwriting doubled) | pass share and later faults of remakes of the same requirement under each form |
| 5 | after a failed try | the same again; one or two tries, then discard (the record); a changed strategy or scope chosen by an advisor (S3a-16); a branch from a lower-scoring kept variant (S3a-37) | faults found later and tokens per landed place, by the path a place took |
| 6 | how many looks a place gets | a count computed from e0 and m (the record); a flag a planner sets from its reading of risk (S3a-18) | whether the planner's flag picks the places where later faults fall |
| 7 | who makes the plan, and when | a chain of planner models (S3a-21); one planning request for the whole graph (S3a-29); rounds, each planned from the last one's results (S3a-31); a program's cut (the record) | the share of a job's dependencies that cannot be known before the work; planning time against the slowest piece |
| 8 | slots of one kind | one pool (S3a-45: saves ((N - 1) / N)(1 - rho)); a partition per area (S3a-53) | how often one area's runaway holds slots, against the saving given up |
| 9 | spare writes | spent on the next place, started on a guess (S3a-32, S3a-33); spent on the same place as a second start (the record's lap rule) | q, and the spread of times per kind of place |
| 10 | two coupled changes | one hand; an orchestrating session with a helper for each (S3a-8: 1.18 to 1.58 times the tokens, no gain); in turn; one-request workers under a program (not measured there) | the fourth form measured on such pairs |
| 11 | which variant is kept | the first to pass (the record's row 1); every valid one in an archive, parents drawn by score and by few children (S3a-37) | whether a place's checks grade (a share passed) or only pass and fail |

## (e) What would have to be measured, cheapest first

1. **From the map alone, no model.** On real jobs: the number of disjoint pieces a cut gives, and the share of
   pieces whose reach meets another's at widths 2, 4 and 8 (S3a-2, S3a-6).
2. **From transcripts already on disk, no new run.** Tokens by kind per coding session (fresh, written, re-read,
   output), to set beside table 18 (S3a-8, S3a-28, list (c) row 1); the share of requests in a session that repeat
   an earlier call (S3a-30).
3. **The meter's delay.** The kit's own count of tokens per answer against the meter's reading over time: tau, and
   whether the own count can stand in for it (S3a-50, S3a-54).
4. **The time of one check and of one write per kind of place** (a_c and w): sizes S3a-33, S3a-44 and S3a-45.
5. **The spread of one setting's score over repeats** on the kit's own test jobs, before any two settings are
   compared (S3a-38, S3a-39).
6. **q with and without the piece's check in the worker's hands**, and the faults found later under each (S3a-9;
   list (d) row 3).
7. **A look told the outcome against a look not told**, on planted faults (S3a-55); a remake shown the failed
   attempt against one shown nothing (S3a-56; list (d) row 4).
8. **Whether one place's pass says anything about the next along a chain** (the independence S3a-33 needs; Q9).
9. **The share of proposals refused at landing for a stale read**, against how many proposals shared that read
   (S3a-1).
10. **Faults that belong to two places**: what fails joined and not alone, on the same checks (S3a-7).
