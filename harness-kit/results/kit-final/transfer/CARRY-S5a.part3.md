
---

## Part 3. The research systems of the old account, and the planners

### S5a-28. Generate, review in tiers of rising cost, rank by tournament, add and never overwrite, append the recurring fault
- From: A1: A4-001, A4-002, A4-003, A4-004, A4-005, A4-006, A4-007 (ai-co-scientist lines 196 to 243, 724 to 1060).
- In the field: specialised agents "operate as worker processes within an asynchronous, continuous, and
  configurable task execution framework. A dedicated Supervisor agent manages the worker task queue, assigns
  specialized agents to these processes, and allocates resources" (lines 748 to 751) [opened]. **Allocation by
  measured yield:** the Supervisor "periodically computes and writes to the context memory, a comprehensive suite
  of statistics, including the number of hypotheses generated and requiring review, and the progress of the
  tournament ... analyses of the effectiveness of different hypothesis generation methodologies (e.g., generating
  new ideas ... vs. improving existing ideas ...). Based on these statistics, the Supervisor agent then
  orchestrates subsequent system operations ... by strategically weighting and sampling the specialized agents"
  (lines 837 to 845); the stored state "enables easy restarts in case of any failure" (line 795) [opened]. **Review
  in tiers:** an initial review that "doesn't use external tools ... aims to quickly discard flawed, non-novel, or
  otherwise unsuitable hypotheses"; a full review with search "If a hypothesis passes the initial review"; a deep
  review in which each assumption is "decontextualized, and independently evaluated", and "An identified error
  doesn't necessarily invalidate the core hypothesis" (lines 886 to 910) [opened]. **Ranking:** every new item
  enters at 1200; "Because the tournament is computationally intensive", the top-ranked meet in multi-turn debates
  and "Lower-ranked hypotheses undergo single-turn comparisons"; like items are more likely to meet (a similarity
  graph), and "newer and top-ranking hypotheses are prioritized" (lines 949 to 961) [opened]. **Adding, not
  editing:** the Evolution agent "generates new hypotheses; it doesn't modify or replace existing ones. This
  strategy protects the quality of top-ranked hypotheses from flawed improvements, as each new hypothesis must also
  compete in the tournament" (lines 987 to 989) [opened]. **The recurring fault:** feedback "applicable to all
  agents ... is simply appended to their prompts in the next iteration"; "while only 90% of individual reviews
  might correctly identify" an issue, "the meta-review ensures that all future reviews ... definitively address
  this"; the generator "uses this feedback selectively to avoid over-fitting to these review critiques" (lines 848
  to 849, 996 to 1004) [opened]. Sizes: 203 goals in ten buckets of time: the mean rating of the best ten and the
  best rating both rise, though "the Elo rating is not the direct optimization target" (lines 205 to 214); on 15
  curated goals "no evidence of performance saturation ... as long as the research goal is tractable and benefits
  for the 'search and explore paradigm'"; newer reasoning models were "competitive ... while requiring
  significantly less compute" (lines 229 to 236) [opened]. The rating is the system's own judge, not a ground truth
  (A4-007) [account].
- In the kit: the record's group 4 (rounds; winners never written over) and group 3, point 7. The opening adds: the
  reviews are a funnel of looks, the dear look only on what passed the cheap one; the dear comparison is spent on
  the top and the new; and the share of slots each kind of work gets follows counts of what each kind has produced
  so far in the job, by weighting and sampling, not by a fixed order.
- Law carried: the record's count of looks stands. The appended fault changes m for one kind of fault, from 0.1
  towards the share of requests in which a written instruction is not followed (not known), and costs its tokens in
  every later look: the shared text grows with the faults seen (S5a-3).
- Condition carried: the tournament exists because the work has no check that runs. Where a place has a check the
  check ranks. The limit the field names for the appended list, over-fitting, has no measure in the text.
- Size carried: none for the kit.
- Group: 4; also 3 and 5.
- Competes with, depends on: the record's row 1; S5a-27 (the funnel); S5a-30 (what a judge's verdict is worth).
- Opened: ai-co-scientist `squeezed.txt` lines 205 to 243, 747 to 757, 790 to 795, 837 to 851, 876 to 962, 987 to
  1004.

### S5a-29. Parallel agents per cycle that share only a structured world model
- From: A2: A4-008, A4-009, A4-010, A4-011, A4-012 (ai-kosmos lines 15 to 24, 54 to 189, 960 to 1018).
- In the field: "The core advancement ... is the use of a structured world model to manage the output of a large
  number of agents running in parallel"; "In each cycle, Kosmos executes up to ten literature search and analysis
  tasks, and subsequently updates the world model with summaries of the task outputs. Kosmos then queries the
  world model to propose literature search and data analysis tasks to be completed in the next cycle. This context
  management strategy allows Kosmos to explore many different research avenues simultaneously, and run for eight
  times as many iterations than existing systems" (lines 85 to 92) [opened]. Each statement of a report cites a
  notebook or a publication (lines 93 to 95) [opened]. Sizes: per run 166 analysis and 36 literature runs of an
  agent, 42,000 lines of code, 1,500 papers, "a 9.8x increase in code generation" over the predecessor (lines 71 to
  73) [opened]. **Accuracy by kind of statement:** 79.4 % overall; "85.5% of the data analysis-based statements
  were reproducible, 82.1% of literature review-based statements were validated with primary sources, and 57.9% of
  synthesis statements were accurate" (lines 156 to 159) [opened]. **Output against length:** expert-equivalent
  time "roughly doubling from cycle 5 to cycle 20" (lines 169 to 170), while the abstract has valuable findings
  scaling "linearly with Kosmos cycles (tested up to 20 cycles)" (lines 23 to 24) [opened]. Limits: "only 57%
  accurate in statements that required interpretation of results"; "there exists no automated method to reliably
  evaluate if a claim is accurate, novel, and significant"; a report holds 3 to 4 narratives of 25 claims each on 8
  to 9 trajectories; "multiple independent runs may not consistently converge on the same discoveries"; directions
  "sensitive to the phrasing"; no steering between cycles (lines 993 to 1011) [opened].
- In the kit: the record's group 8. The opening adds two things. The tasks of a cycle are fixed when the cycle
  starts and new ones are proposed only between cycles: an agent system on the "held for the next round" side of
  the record's row 3. And the width of a round is small: at most ten.
- Law carried: what passes between workers is what the record holds and nothing else. By kind: a statement that
  comes from one task is right 82 % to 86 % of the time, one made by combining tasks 57.9 %.
- Condition carried: tasks independent within a cycle; outputs that can be summarised into the shared model. The
  summary is made by a model, which the record's group 8, point 6 sets apart from facts made by programs.
- Size carried: the two measures of output disagree: four times the cycles gave about twice the expert-equivalent
  time by one, a linear count of findings by the other [mine]. Nothing is computed for the kit.
- Group: 8; also new: when the plan is made.
- Competes with, depends on: S5a-17 (plans changed while running); S5a-26; S5a-38.
- Opened: ai-kosmos `squeezed.txt` lines 15 to 24, 58 to 96, 156 to 175, 980 to 1012.

### S5a-30. A judged ranking and its repeatability; steps that never vary are a program
- From: A3: A4-013, A4-014, A4-015, A4-016 (ai-robin lines 123 to 130, 367 to 386).
- In the field: [all account; the text is the one on which the platform's safety check stopped reader O4, and it
  was not opened here] a fixed workflow in which a model judge compares reports in pairs and the comparisons give a
  ranking. With 25 or fewer items "all possible pairs were compared in a round robin"; above 25, "300 pairwise
  comparisons were randomly selected"; strengths by the Bradley-Terry-Luce model. The judge's first ten matched the
  experts' first ten in 7.25 of 10 on average. Given the identical pair again, the judge chose the same item in 88 %
  of comparisons, human experts in 61 %. The judge's prompt was itself made from expert comparisons. The agent
  "almost always called tools in the same order, leading to a deterministic workflow", and was replaced by a fixed
  notebook "to improve stability".
- In the kit: a look by a model used to choose among variants (the record's group 3 and its row 1), and the
  record's remark that steps which come out the same every time are a program.
- Law carried: ranking M items by all pairs takes M (M - 1)/2 comparisons (300 at 25, which is the field's cap)
  [mine]; for five variants of a place, ten looks, against one run of a check per variant.
- Condition carried: the pairwise judge is the field's selector because no check runs there.
- Size carried: the 88 % is the account's figure for how often one model look repeats itself on such pairs: at
  least 12 in 100 verdicts turn on something other than the pair. Not opened; a choice that leans on it needs lines
  381 to 386 opened first.
- Group: 3; also 4 and 9 (f).
- Competes with, depends on: S5a-28; S5a-44 (a run consolidated into a fixed workflow).
- Opened: not opened (see the first line of "In the field").

### S5a-31. A search over rounds within a fixed budget: batches, a critic, and where the gain comes
- From: A4: A4-017, A4-018, A4-019, A4-020; `ACC-P07`: P07-10, P07-13, P07-14, P07-15 (ai-biodiscoveryagent lines
  138 to 231, 500 to 526; ai-coscientist-2023 lines 512 to 517, 639 to 718).
- In the field: a closed loop: in each of T rounds a batch of B items is chosen out of about 19,000; "In the next
  round (t + 1), the agent has access to all phenotypic responses for genes tested in previous rounds"; the measure
  is the share of true hits found over all rounds (lines 143 to 160) [opened]. "At every round, a critic agent
  (which is also an LLM) is prompted to critique the choice of the main agent i.e. it can change some or all the
  genes in the batch" (lines 229 to 231) [opened]. **Where the gain comes:** "Most performance benefits are
  observed in the early stages of experimentation rather than in prolonged rounds" (lines 515 to 516) [opened]. The
  second text [account]: an agent plays a game over a table in which every outcome is known, 20 turns at most (5.2 %
  and 6.9 % of the two spaces); each turn it states a choice with its reason and what it saw the turn before
  (P07-10). With ten known outcomes in the prompt the first guesses are better and no start is poor; "at the
  limit, the models converge to the same" best-so-far value; the per-turn value rises over turns (P07-13). A
  standard optimiser's per-turn value "stays around zero and does not increase", which "may not be indicative"
  since the two balance exploring and using differently; the best-so-far value is the measure for comparing
  (P07-14). Inputs given by name or by structure string perform alike (P07-15).
- In the kit: rounds of variants on a hard place (the record's group 4, point 5), with what earlier rounds showed
  put in the next request, and with examples from earlier jobs in the prompt.
- Law carried: none as a formula. Two measured regularities: the yield of a round falls with the round's number;
  and known cases in the prompt change the start of a search and not its end, within twenty turns.
- Condition carried: a true outcome returned for every item of a batch: in the kit, a check that runs.
- Size carried: the budgets are the field's (20 turns; 5 % to 7 % of a space). For the kit they say where a budget
  of rounds is spent to effect, the first rounds, and nothing about its size.
- Group: 4.
- Competes with, depends on: S5a-53 (the measure of a search against chance); the record's group 4, point 9.
- Opened: ai-biodiscoveryagent `squeezed.txt` lines 138 to 160, 175 to 190, 227 to 231, 513 to 518. The four P07
  entries: account only.

### S5a-32. A search made small: a proposer that ranks, a filter behind it, a cheap look ahead; "done" fixed before the search
- From: B1: A4-021, A4-022, A4-023, A4-024, A4-025, A4-026; `ACC-O4`: O4-3 (plan-segler-mcts lines 9 to 60, 244 to
  290, 735 to 757; plan-retro-star lines 55 to 61, 152 to 174).
- In the field: experts "intuitively rank the most promising transformations highly, and do not even actively
  think about the unreasonable ones"; a proposed step has "no guarantee that it will generalize" (lines 41 to 44)
  [opened]: hence a proposer that ranks and a separate filter. Four phases, repeated: selection, which "balances
  the selection of high-value positions and unexplored positions. If a leaf node is visited for the first time, it
  is directly evaluated by a rollout. If it is visited for the second time, it is expanded"; expansion; rollout,
  in which "actions are sampled from the rollout network recursively, until the state has been deconstructed into
  building blocks or a maximal depth is reached"; update, with "a reward of 1" for solved, "Partial rewards ... if
  some but not all" parts are solved, and -1 for none; "iterated until a time budget or maximal iteration count is
  exceeded" (lines 248 to 269) [opened]. **"Done" is fixed first:** "The building blocks have to be selected before
  the search is started"; 423,731 items; "A researcher may choose different sets ... e.g. first try to find the
  solution ... with molecules on stock in the lab, and afterwards consider additional" ones (lines 281 to 288)
  [opened]. Sizes: a six-step plan in 5.4 s (lines 289 to 290); one search thread, no graphics processor (lines
  740 to 742); in a double-blind test the published plan was preferred in 43.0 % and the program's in 57.0 % of
  128 (p = 0.26), and the program's over the older search in 68.2 % of 129 (lines 750 to 757) [opened]; "almost
  twice as many" solved, "30 times faster" than the older search (A4-022) [account]. Its fault, in the next paper's
  words (O4-3) [account]: each node is the whole set of items still to be made, which "brings the sparsity in the
  variance estimation" and stops the search from using the structure of sub-problems; the rollout is slow and its
  return "could be highly inaccurate"; earlier plans are not reused.
- In the kit: planning a job's cut backwards from the request (the record's group 6 and group 4). As rules: a
  proposer ranks a few candidate cuts; a separate filter throws out those it judges will not work before they
  enter the plan; an unfinished plan is valued by a cheap look ahead; the set of things that count as already
  there (symbols that exist, checks that exist) is fixed before the search, the nearest set tried first and then a
  wider one.
- Law carried: none in numbers; the budget is counted in time or iterations.
- Condition carried: the field's proposer is learned from 12 million recorded steps; the kit has no such record of
  cuts, and a model's request stands in for it. The filter can be a program in the kit (does the named symbol
  exist; does the cut leave a ring).
- Size carried: none for the kit.
- Group: 4; also 6.
- Competes with, depends on: S5a-33 (the form that replaced it); the record's row 11.
- Opened: plan-segler-mcts `squeezed.txt` lines 40 to 47, 244 to 290, 740 to 757. O4-3: account only.

### S5a-33. The plan as an AND-OR tree: one costly call per step, chosen by cost so far plus estimated cost to come
- From: B2: A4-027, A4-028, A4-029, A4-030; `ACC-O4`: O4-1, O4-2, O4-4, O4-5, O4-8, O4-9, O4-12 (plan-retro-star
  lines 9 to 60, 63 to 339, 573 to 627).
- In the field: [the O4 entries on the account; two places opened] the planner calls a one-step proposer that, for
  one item, returns at most k ways of making it with their inputs and costs (k = 50); one call takes about 0.3 s
  and "> 99% of running time" (lines 393 to 395) [opened]. An item is an OR node (any one way will do), a way is an
  AND node (it needs all its inputs); a sub-problem solved once serves every plan that holds it. **The loop:**
  pick the unexpanded item whose best whole plan is estimated cheapest, expand it with a single call, update.
  **Law:** "Vt(m|T) = gt(m|T) + ht(m|T)": the cost of the steps already in the tree on the plan through m, plus
  the estimated cost of every sibling input that the ways on that path still need (O4-5). **The guarantee:** if the
  cost to come is never overestimated, the search returns a best plan, provided it halts when "the total costs of a
  found route is no larger than" the least value on the frontier; with cost as a negative log-likelihood, zero is
  such a bound; in practice it returns at the first plan found (O4-8). The earlier form counted the leaves to be
  proved and disproved and was built "for the speed of a proof, not necessarily the overall solution quality"
  (O4-2). Searched as a tree where the space is a graph, it "may possibly find sub-optimal solution due to the
  repetition in state representation" (O4-9). Sizes: a hard limit of 500 calls; over seven searches, success 86.84
  %, 79.47 % (the same search with the estimate set to zero), 53.68 %, 55.26 %, 35.79 %, 33.68 %, 22.63 %, at
  156.58, 208.58, 289.42, 279.67, 365.21, 370.51 and 388.15 calls (Table 1, lines 352 to 354) [opened]. **On task
  planning** (tasks as OR nodes, methods as AND nodes needing a sequence of sub-tasks; synthetic): success within
  15, 20, 25, 30 and 35 expansions .67, .91, .96, .98, 1.0 with the learned estimate, .50, .86, .95, .98, .99
  without, .02, .33, .74, .93, .97 for the leaf-counting search, whose plans cost 1.5 times the best on average and
  3.9 at worst (O4-12). The field's open problem: "the ambiguous definition of 'good synthesis routes'" (A4-030).
- In the kit: a job's plan as pieces (several ways of doing a piece) and ways (a way needs all its sub-pieces): O4-12
  states that mapping itself. The costly call is a model's request that proposes ways of cutting one open piece.
  As rules: a sub-piece planned once serves every plan that holds it; the next piece to plan is the one on the
  cheapest estimated whole plan; the budget is counted in planning requests.
- Law carried: V = g + h. g: the requests or tokens already committed on the plan through this piece. h: the
  estimate for every piece that plan still leaves open. h = 0 is allowed and keeps the guarantee.
- Condition carried: a cost per way known when it is proposed: in the kit an estimate of tokens per kind of place
  (Q7, not measured). The record's caution on stacked estimates (group 6, point 5) meets a search that runs with no
  estimate at all.
- Size carried: by the field's table the tree's form with no estimate solves 79 % where the other forms solve 23 %
  to 55 %, and the estimate adds 7 points; these are its field's. For the kit one size can be set beside them: a
  planning request takes on the order of a minute where the field's call takes 0.3 s, so the 15 to 35 expansions of
  the task-planning case are 15 to 35 minutes in one line [mine, for illustration], and 500 are out of reach.
- Group: 6; also 4 and new: when the plan is made.
- Competes with, depends on: the record's row 11 (a planner's turns against a program's cut); S5a-34; S5a-35.
- Opened: plan-retro-star `squeezed.txt` lines 350 to 358, 393 to 395. All else: account only.

### S5a-34. An update that stops where the change dies
- From: `ACC-O4`: O4-6 (plan-retro-star lines 270 to 305, 524 to 572).
- In the field: [account] after an expansion the new nodes get values; the change is carried up the path of
  ancestors and into sibling sub-trees, and "it immediately stops when the influence of the expansion vanishes".
  Siblings share one value, stored once in their parent, which allows "a O(1) delta update ... avoiding a direct
  computation which may require O(k) or O(depth(T)) summations". In the worst case an expansion touches every open
  item; in fact only those "on the current best synthesis solution".
- In the kit: when a place lands or fails, which estimates, summaries and prefixes are made again. As a rule: walk
  upward from the changed node, make each node's value again, and stop at the first node whose value does not
  change; a value shared by siblings is kept once at their parent.
- Law carried: the cost of an update is the depth of the tree at worst and constant where the change dies at once.
- Condition carried: needs values that are sums or minima over children, so that "unchanged" can be told. A
  summary written by a model has no such test of sameness other than equal text.
- Size carried: none.
- Group: `new: invalidation and reuse`; also 9 (a).
- Competes with, depends on: S5a-23; the record's group 9 (a) (summaries of changed nodes only are remade).
- Opened: account only.

### S5a-35. The estimate learned beforehand from solved plans, and what it buys in costly calls
- From: `ACC-O4`: O4-7, O4-10, O4-11 (plan-retro-star lines 289 to 469).
- In the field: [account; the table opened] the estimate of what an item will still cost is learned before any
  search from plans built out of past records (299,202 training plans), by two losses: fit the known best cost, and
  keep the way actually used ahead of the other proposed ways by a margin, "to ensure [it] has higher priority for
  expansion than its alternatives even if the value estimates have tolerable noise". The test set keeps only plans
  whose every step is within the proposer's first 50 and drops the targets an easy planner solves in a fixed time:
  189 plans. **What it buys:** 86.84 % against 79.47 % solved, at 156.58 against 208.58 calls (lines 352 to 354)
  [opened]: a quarter fewer calls [mine]; put into the other tree search in place of its rollout: 35.79 % against
  33.68 %; into the leaf-counting search: no gain. The table's row of plans cheaper than the expert's holds six
  figures for seven searches in the plain copy (line 357) [opened]: its assignment is not known.
- In the kit: an estimate of what a piece will still cost, learned from the records of earlier jobs.
- Law carried: the margin loss: what was used is kept ahead of what was not by a fixed amount, so that noise in the
  estimate does not reorder them.
- Condition carried: broken twice. The kit has no store of solved plans yet. And fitting a model is training,
  which under CLAUDE.md rules 3 and 9 needs the owner's word and a written hypothesis first. The counterpart that
  needs no training is a table of measured tokens per kind of place, kept by a program.
- Size carried: the field's: a quarter fewer costly calls and 7 points of success.
- Group: new: selection turned into training; also 6 and new: measuring the result (the way the test set is cut).
- Competes with, depends on: S5a-33; S5a-54.
- Opened: plan-retro-star lines 350 to 358.

### S5a-36. Several proposers of unlike kinds; agreement as a sign; after the search, too many answers
- From: B3: A5-075, A5-076, A5-077, A5-078, A5-079, A5-080, A5-081, A5-082, A5-083, A5-084, A5-085, A5-086, A5-087,
  A5-088, A5-089, A5-090; C10: A6-019 (plan-askcos lines 151 to 316, 409 to 631; parabricks-bmc-2023 lines 383 to
  388).
- In the field: one or several one-step models propose; "A fast plausibility filter ... removes unlikely
  precursors"; near-identical suggestions are clustered "to return a diverse set" (lines 153 to 161) [opened].
  **Unlike proposers:** four kinds; "Each model may exhibit distinct strengths and failure modes not reflected in
  their quantitative performance on standard benchmark tasks ... when multiple models recommend the same
  precursors, this can be interpreted as a sign of confidence"; they are "queried in sequence and combined results
  are de-duplicated" (lines 243 to 257) [opened]. **Two modes:** in the automatic one searches "can be run for
  thousands of targets through asynchronous requests, albeit at the expense of losing explicit control on the
  direction of expansion" (lines 267 to 271) [opened]; in the interactive one the user decides which node to expand
  and may ban a step from all later searches (A5-077) [account]. The search as built drops the cheap look ahead
  ("we do not use a rollout phase"), scores a step by the proposer's own score times the share of its inputs
  already to be had (1.0 or 0.0 each) plus a term for the less visited, and afterwards "A path enumeration phase
  identifies all synthesis pathways" (lines 574 to 591) [opened]. **After the search:** "a new challenge arises: to
  identify the routes that best satisfy a chemist's goals, not merely to identify any route. It is impractical to
  triage routes manually when the number of suggestions becomes too large"; like plans are grouped; cheap measures
  are computed on all, dear ones "on-request (rather than automatically due to their computational cost)"; "none of
  the aforementioned evaluation criteria is perfect or sufficient on its own"; 200 plans are returned at most by
  default (lines 410 to 438) [opened]. Sizes: a search is held to 5,000 nodes against a catalogue of "a few hundred
  thousand" items (lines 494 to 497) [opened]; published accuracy of one proposer: its first choice right 33 % to
  53 %, one of its first ten 56 % to 85 % (A5-081) [account; the table's rows run together]. A stated trade:
  patterns worked out beforehand and stored, "which speeds up inference at the expense of storage" (lines 601 to
  604) [opened]. Limits [account]: proposers "may recapitulate popular patterns", the free ones can be inventive
  past what is possible; automatic planning fails for some targets "even after these re-runs", and the interactive
  mode is then preferred; "The ideal balance between creativity and conservatism is a matter of personal judgment"
  (A5-085 to A5-087). The service: modules can be switched off; a rebuild into separate services made adding a
  model straightforward (A5-088, A5-089). From another text: combining the calls of several callers "can improve
  accuracy, albeit with a slightly higher type I error" (A6-019) [account].
- In the kit: variants of a place from unlike makers (the record's group 4, point 3), what their agreement is
  worth (point 4), and what to do when several pass (its row 1).
- Law carried: the record's 1 - (1 - q)^M for independent tries. Set against the field's two figures it gives a
  size for dependence [mine]: at q = 0.33 to 0.53, ten independent tries would hold a right one 98 % to 100 % of
  the time; the measured 56 % to 85 % is what about 2 to 2.5 independent tries give (ln(1 - 0.56)/ln(1 - 0.33) =
  2.05; ln(1 - 0.85)/ln(1 - 0.53) = 2.5). Ten candidates of one proposer were worth about two.
- Condition carried: agreement between unlike makers counts where the request fixes one right answer (the record's
  condition). When several pass, choosing among them is a job of its own with the funnel's form: group, measure
  cheaply, measure dearly on request.
- Size carried: about a fifth to a quarter of the nominal number of tries, for one proposer in one field; it is the
  only size for Q9 in this group's accounts, and it is not the kit's. Q9 for the kit is the record's measurement 9.
- Group: 4; also 3.
- Competes with, depends on: the record's row 1; S5a-24; S5a-51 (a second model that filters by score).
- Opened: plan-askcos `squeezed.txt` lines 151 to 166, 240 to 276, 304 to 316, 409 to 438, 493 to 497, 574 to 607.
  The accuracy figures and A5-077, A5-083 to A5-090, A6-019 rest on the account.
