# Group new: search over the harness's own design

3 blocks, from: S3a

### S3a-37. An archive of every valid variant; parents drawn by score and by how little they have been built on
- From: `ACC-P45` P45-18 (Darwin Godel Machine l.86-236, 589-608), P45-19 (l.238-262, 343-471, 1484-1607,
  1976-2057), P45-20 (l.238-245, 1761-1801), P45-29 (l.598-609, 5489-5536); `ACC-P46` P46-1 (ADAS l.114-124,
  716-752, 2081-2122), P46-2 (l.73-113), P46-3 (l.113-115, 754-1268), P46-7 (l.131-193), P46-10 (l.2124-2163);
  `ACC-O3` O3-2 (AFlow l.679-785), O3-9 (l.609-619), O3-10 (l.664-674, 1317-1318), O3-12 (l.894-926), O3-16
  (l.1316-1325).
- In the field: a coding agent edits its own code and the new version is kept on a benchmark's evidence, "instead
  of requiring formal proofs". Every generated agent that still works enters an archive and stays; parents come
  from the whole archive, so that "archived solutions can serve as stepping stones". Loop: A = {(g0, s0)}; each
  round P = SelectParents(A); for p in P: c = p.modify(p), s = evaluate(c, B), and if c is valid A gains (c, s).
  Selection (P45-20): among agents with score a_i < 1, s_i = 1 / (1 + exp(-lambda (a_i - a_0))), h_i = 1 / (1 +
  n_i) with n_i the number of working children, w_i = s_i h_i, p_i = w_i / sum of w; lambda = 10, a_0 = 0.5; 2 or 4
  parents a round; "all agents retain a non-zero selection probability". AFlow (O3-2): among the top k = 3, w_i =
  exp(alpha (s_i - s_max)), P = lambda / n + (1 - lambda) w_i / sum of w, alpha = 0.4, lambda = 0.2; 20 rounds;
  stop when the top k have not changed for 5 rounds. ADAS (P46-1): the whole archive goes into the designer's
  prompt and is never pruned; 25 to 30 rounds; AFlow's remark on that: storing "all complete workflows" brings
  "continuously accumulating irrelevant information" (O3-12). What is searched: the agent as code (one function
  over a framework of under 100 lines; a node is one model call filled into a declared output format; the edges are
  program code), a space that can hold any design but "it is inefficient in practice" to give the designer no
  building blocks (P46-3, O3-9, O3-10). Sizes: 80 rounds take a coding agent from 20.0 to 50.0 % and from 14.2 to
  30.7 % on two benchmarks; with only the latest agent kept 23.0 %; always branching from the best 39.7 %; with the
  first agent doing every modification 39.0 %; the best agent's line of descent has two rounds (4 and 56) below
  their parents; 51.3 % of generated agents still work (32.5 % in both ablations); three runs differ by a standard
  deviation of 2.3 points. ADAS: patterns that appeared at rounds 3, 5, 11 and 12 are joined in the best agent;
  seeding the archive with hand designs helps in three domains and hurts in one (53.4 seeded, 67.5 empty). Stated
  without proof (O3-16): the search reaches the best in finite rounds given a bounded score, valid candidates and
  a non-zero chance of an improving step. Cannot: the search process itself is fixed; "limited by the underlying"
  model; one objective; whether longer runs keep improving is open.
- In the kit: two places. Rounds on a hard place (`TRANSFER.md` group 4, point 5: new variants added, winners
  never written over, losers kept). And the harness's own settings across jobs.
- Law carried: p_i proportional to sigmoid(lambda (score_i - score_0)) / (1 + children_i). The score becomes the
  share of a variant's checks that pass (the record's graded reward, 4.1 B2); children the variants already made
  from it.
- Condition carried: a graded, automatic score: a place with one check that passes or fails gives the rule nothing
  to grade. Tens of rounds: the field's 80 took about two weeks (S3a-41).
- Size carried: [mine] with lambda = 10 and a_0 = 0.5, a variant scoring 0.5 with three children weighs 0.5 x 1/4 =
  0.125, and one scoring 0.3 with none weighs 0.119: about the same. On that benchmark the archive was worth 10
  points over branching from the best and 27 over keeping the latest only.
- Group: new: search over the harness's own design
- Competes with, depends on: `TRANSFER.md` section 5, row 1 (which passing attempt is kept); the record's
  dominance (the earliest winner starves the rest) is what the 1 / (1 + n) term works against; depends on S3a-38.
- Opened: account only.

### S3a-39. One diagnosed change a round; what was tried kept as a tree; how much one step's score wavers
- From: `ACC-P45` P45-22 (Darwin Godel Machine l.245-248, 1803-1972), P45-23 (l.461-465, 4478-4908); `ACC-O3` O3-3
  (AFlow l.429-509, 679-757), O3-8 (l.605-608, 989-991), O3-13 (l.927-955), O3-14 (l.959-962); `ACC-P46` P46-4
  (ADAS l.716-746), P46-5 (l.746-752, 2108-2116).
- In the field: a separate model reads one failed task's log, the agent's code, its patch and the test results and
  returns "ONE high-impact" improvement, which "should not be specific to any particular GitHub issue or
  repository" (P45-22). AFlow's optimiser is shown the parent and a tree in which every node has its score and two
  lists, "success" and "failure", of the modifications made from it with the scores they gave; it must "include
  your single modification"; "the graph complexity should not exceed 10" (O3-3, O3-8, O3-13); logs of wrong
  outputs go in under one fixed sentence (O3-14). ADAS adds two rounds of self-review per design and a list of
  known wrong implementations ("found it effective", no figure), and up to five repairs of a runtime error that
  keep "the same thought" (P46-4, P46-5). Sizes: the same modification text gave 0.5277 (counted a success),
  0.4723 and 0.5244 (failures) in three rounds; three rounds scored 0.0; an instruction added from feedback "may
  interfere with the solution process" (55 answers of one form against 43 and 42 in better rounds). One target
  feature built two ways scored 23.3 % and 40.5 % (the two suggestion blocks are labelled the other way round in
  the plain copy; the prose is followed).
- In the kit: `TRANSFER.md` group 3, point 7 (a kind of fault seen once is written into every later look) and
  group 4, point 5 (near variants of the best few).
- Law carried: one change a round, so that the change in score belongs to it.
- Condition carried: [mine] the score of one and the same change spanned 0.055 there (0.4723 to 0.5277): a step
  smaller than that cannot be told from run-to-run spread on a set of that size without S3a-38's repeats.
- Size carried: the spread of 0.055; the two implementations 17 points apart.
- Group: new: search over the harness's own design
- Competes with, depends on: S3a-11: history given to a successor doubled overwriting there, and is given on
  purpose here (list (d)); depends on S3a-38.
- Opened: account only.

### S3a-41. Whether a searched design carries to another model, benchmark or language; what a search costs
- From: `ACC-P45` P45-25 (Darwin Godel Machine l.473-528, 1539-1560), P45-26 (l.589-597, 2078-2112, 2273-2291);
  `ACC-P46` P46-9 (ADAS l.237-349, 374, 601-711), P46-11 (l.235); `ACC-O3` O3-4 (AFlow l.323-393), O3-5
  (l.395-419), O3-6 (l.421-427, 967-979).
- In the field: the agent found with one model, run unchanged with others: 19.0 to 59.5 % with a later model of
  the same maker, 23.0 to 33.0 % with another maker's; in the other direction 32.0 to 33.3 and 35.6 to 36.8;
  across the two benchmarks 14.2 to 28.9 and 20.0 to 24.5; a search on one language's tasks "reduces performance
  on non-Python tasks compared to the DGM trained on all languages" (P45-25). ADAS: agents found in one domain
  keep most of their gain in near ones and "do not fully match agents specifically designed for the target
  domains"; with stronger models "the agent with a simpler feedback mechanism but more refinement becomes a better
  agent"; a hypothesis, not tested: redesign gains little where the model lacks the knowledge (P46-9, P46-11).
  AFlow: a workflow searched with one executor and run on another gives 90.8 against 94.7 for the one searched on
  it: "different language models require different workflows"; a searched workflow on a cheap model reaches a dear
  model's plain score "at 4.55% of the cost" (the cost of running; the search is not in it); over six benchmarks
  its mean is 80.3 against 67.2 to 76.0 for the other forms with one executor (O3-4, O3-5, O3-6). Cost: one run
  "about USD 22,000" and "about 2 weeks"; one evaluation of 60 tasks $350 with one model, $5 with another; a
  search of the simpler kind $300 to $500 (P45-26).
- In the kit: CLAUDE.md rule 9 [record]: a design is tested where it was not made. Here that test for parts of a
  harness.
- Law carried: none.
- Condition carried: public benchmarks; mostly single runs.
- Size carried: carried gains run from near nothing (1.2 points) to more than the native gain (40.5 points with a
  later model); what was searched on a narrower set lost on the wider one.
- Group: new: search over the harness's own design
- Competes with, depends on: S3a-37; S3a-51 (how far a tuned design survives).
- Opened: account only.

