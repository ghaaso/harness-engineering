# Group 3

55 blocks, from: S1 S2 S3a S3b S4a S4b S5a S5b S6a S6b S7 S8a S8b

### S1-19. Slices choose the tests to run and narrow the search for a fault
- From: P49-82, P49-79 (Tip 6.1, 6.4, `tip94.txt` 2595-2660, 2765-2814).
- In the field: after a change only the tests that execute an affected definition-use pair are run again; "tests are
  reusable for statements with the same control slice". For a wrong value, only statements in its slice can have
  contributed; dicing: the fault is likely in slice(wrong) minus slice(right). Limits: dicing "is not fail-safe in
  the presence of multiple bugs, and when computations that use incorrect values produce correct values"; combined
  slices "may produce misleading information" in the same cases. Sizes: none. [account]
- In the kit: (a) the checks run for a piece are those whose slice meets the piece's writes; (b) when the whole
  check fails after a join, the places to suspect are those in the failing check's slice and not in the slices of the
  checks that pass.
- Law carried: tests(piece) = {t : slice(t) ∩ W(piece) ≠ ∅}; suspects = slice(failing) − slice(passing), valid for
  one fault.
- Condition carried: one fault at a time is broken when several pieces land together (the batch of S1-46); the text
  says so itself.
- Size carried: none.
- Group: 3 (which look sees which place); the record's section 5, row 6 (naming the piece at fault).
- Competes with, depends on: against S1-46's way of naming the culprit (rerun each failing test against each change)
  and against splitting a failed batch (v2 part 8).
- Opened: account only.

---

### S1-26. A check that fails says where a rule is broken, not where the change belongs
- From: P50-30, P50-32 (CodePlan 4.2, 5.1, 5.3, `codeplan/paper.txt` 845-884, 960-1248).
- In the field: applying the seed and then repairing whatever the build or the type checker reports fails in two
  named ways. Changes of behaviour that break no rule are not flagged (a return value changed; a new parameter with a
  default; a body that now expects a new key; a missing initialisation). And the error sits at the wrong end: "an
  error may manifest in a derived class's overridden function signature mismatch, but the fix is necessitated in the
  base class's virtual function signature"; the build also "may obscure subsequent errors, only displaying selected
  errors at a given time" (`codeplan/paper.txt` 1121-1137 [opened]). "Oracles ... aim to detect errors and hence will
  only flag code that violates certain rules. This is not aligned with the task of propagating changes" [account].
  Sizes: with the same context given, repair by the oracle alone left unedited 69 of 151 target blocks on one
  repository and 101 of 438 on another (the table's 337 matched; the body's "437" does not add up to 438 with 101
  missed, lines 1113-1114 [opened]), 6 of 58, 5 of 10, 3 of 4 and 10 of 11 on the others: 194 of 672 [mine, summed];
  and it added blocks the target does not have (13 and 25 on the first two).
- In the kit: a failed check is a selector (the record's group 4) and a look (group 3); used as the locator of what
  to change next it misses silent places and points at the dependant, whose "repair" undoes the intended change.
- Law carried: places-found-by-check ⊆ places that violate a checked rule; derived places that violate none are
  outside it at any number of passes.
- Condition carried: met by any check that tests rules of form (compiler, type checker, linter) and by tests that
  predate the change. A check written from the request for the new behaviour is another thing (S1-49).
- Size carried: the field's 29 % unfound is for migrations and small edits on six repositories; not carried as a
  rate. It bounds from below what a repair loop without a locator leaves undone there.
- Group: 3 and 7 (the loop through the check); `new: locating`.
- Competes with, depends on: against the record's group 7 read as "the check sorts, the rest goes round" where the
  round's places were never complete: the loop converges on the checked rules, not on the request.
- Opened: `codeplan/paper.txt` 1106-1137.

### S1-46. Many independent changes are tested as one batch; a failing test is rerun against each change to name the culprit
- From: P51-60, P51-61, P51-62, P51-63, P51-64 (`ch22.txt` 83-152, 202-206, 276-294).
- In the field: "they rarely interact with one another, and most affected tests are going to pass ... As a result,
  we can test more than one change at a time". Two stated facts under it: the changes are "very narrow in scope,
  preserving local semantics", and "correct more often than not". Steps, "started fresh every three hours": per
  change "a sample of 1,000 randomly-selected tests"; those that pass are gathered into one; "Run the union of all
  tests directly affected"; "For each nonflaky test that fails, rerun it individually against each change"; a report
  per change. For shards: the union of affected tests once, then per shard "just the intersection of its affected
  tests with those that failed the first run"; "Most of these unions cause almost every test in the codebase to be
  run, so adding additional changes to that batch of shards is nearly free" (`ch22.txt` 125-152, 276-286 [opened]).
  Sizes: most shards affect "fewer than one thousand tests, out of the millions"; the union run "can take more than
  six hours". Against it: "independent low-probability events are almost certainties at large enough scale", so
  recently flaky tests are ignored on submit; failures that were there before the change are ignored. Diagnosis: one
  cause in 25 files "is pretty straightforward"; in 10,000 files "the proverbial needle". Tests are what let anything
  be changed at all ("no haunted graveyards").
- In the kit: one way of joining passed pieces (the record's section 5, row 6): a small sampled check per piece;
  the affected checks once on the union; each failing check rerun per piece.
- Law carried: checks run = (sample × pieces) + |union of affected| + (failed × pieces), against Σ |affected(piece)|
  when each is checked alone; it wins when failures are few and the affected sets overlap. A check that fails
  without cause at rate f makes a clean batch of T checks fail with chance 1 − (1 − f)^T [mine]: 0.1 % a check over
  1,000 checks is 63 %.
- Condition carried: both stated facts are conditions: pieces narrow and independent, and each more likely right
  than wrong (the record's Q8). The rerun names one culprit per failing check; a fault that needs two pieces
  together is named by neither (S1-43).
- Size carried: none carries; the kit's check counts and times are not in the record.
- Group: 3; the record's section 5, row 6.
- Competes with, depends on: against pairs (the record's F3), any order (group 1), the interference test without a
  run (S1-18) and slices (S1-19): list (d) 8.
- Opened: `ch22.txt` 125-152, 276-286.

### S1-48. A generator is kept honest only by checks that are sound; a model judging its own kind adds no soundness
- From: P51-40, P51-41, P51-42, P51-43, P51-44, P51-45, P51-46, P51-47, P51-48, P51-49, P51-50 (Kambhampati and
  others 2024, a position paper, `kit-arch-2026-12-01/C/llmmodulo/paper.txt` 7-508); P52-36 (the audit's copy);
  C50-19, C50-20 (learning files R 7.4, R 5.4, through LANE-C lines 399-401).
- In the field: a loop of generate, test, critique: "If at least all the hard critics sign off on the current
  candidate, then that is considered a valid solution"; "the soundness ... is inherited from the soundness of the
  correctness (hard) critics"; "The completeness of the system depends on the LLM's ability to generate all
  potentially relevant candidates". Models "cannot take on the role of hard critics with soundness guarantees"; with
  self-critique "the performance is in fact worse because the system can't recognize a correct" answer and passes
  over it. Critiques range from "No, try again" to all the faults; a controller pools them and may ask for a
  candidate "from a different part of the implicit search space". People act once per domain and once per problem,
  not inside the loop. Sizes, all from the authors' other studies and called preliminary: about 12 % of a model's
  plans run and reach the goal unaided; with a sound verifier in the loop 82 % and 70 % on two domains within 15
  rounds, about 10 % on an obfuscated one; on a travel benchmark a rise of six times within 10 rounds from 0.7 %.
  From the learning files: "planning plus execution with no verification lets errors compound"; "a judge of the same
  kind as the generator is a self-judge". [account]
- In the kit: what a check must be to count as a gate, and what the loop round it does.
- Law carried: valid ⇔ every sound check passes; the kit's soundness is that of its checks; its completeness is the
  generator's. A check made of model turns is, in this field's terms, a soft critic.
- Condition carried: "sound" needs a model of what right is (a verifier, a simulator, tests); "someone has to write
  that simulator too". Where the request does not fix what right is there is no hard critic (the record's group 4
  limit).
- Size carried: the field's rounds (10 to 15) and shares are for planning puzzles and are not carried.
- Group: 3.
- Competes with, depends on: bears on the record's section 5, row 10 (a look by a model: never a gate, or a layer if
  independent and proof-tested): this field denies it soundness and reports self-critique lowering results; what
  would settle it is the same measured miss share: list (c) 9. Many rounds against a sound critic compete with "few
  tries, then discard": list (d) 10.
- Opened: account only.

### S2-13. Errors raised at the earliest stage at which a program can see them
- From: ACC-C37: P37-21, P37-27, C37-8, C37-11, C37-12, C37-52; ACC-P38: P38-64; ACC-P41: P41-47; ACC-O2b: O2b-11.
- In the field: "An implementation should raise an error as early as possible": a static analysis checks the types
  of "all declarations, expressions, and calls" before anything runs; evaluation happens only when the inputs are
  there (X-257 3953-3977). An enumerated type lets the engine "validate the input prior to executing the workflow";
  with a plain string "the error will not be caught until runtime, perhaps after the workflow has already run for
  several hours" (1904). The path of a file "must exist at value creation time. If the path does not exist, an error
  occurs immediately" (1120-1125). "If the engine is not able to provision the requested resources, then the task
  immediately fails"; accelerators are guaranteed "or immediately fail the task prior to instantiating the command"
  (5715, 5986). Where a form is ambiguous the engine raises an error and does not guess (a Pair to JSON "results in
  an error", 12733). Spark: a failing format class fails "at resolution time" by default and otherwise later "on an
  executor" (X-261 4195-4199); a value that breaks a declared rule fails, is converted, or passes "silently", by a
  stated policy (4039-4043, 4994-4998); corrupt or missing input fails the job by default (2223-2237, 4051-4073).
  Editors and linters warn before a run of "disconnected inputs ... missing outputs" (X-260 140-148) and of missing
  log files and software definitions (X-247 415-417). No text counts the faults caught early.
- In the kit: `TRANSFER.md` group 8 point 4 (a program checks every precondition before a start) and group 3 (the
  cheapest look first).
- Law carried [mine]: a fault found at stage k costs everything spent up to k. Before a request: no tokens. After a
  request: its prefix read and its output. After a round: the round. So each check a program can make on a request
  (its declared inputs exist and are the fixed versions, its names resolve, the graph has no ring, the answer's
  schema can be met) is made before sending, and each check on an answer's form at the moment it returns. The
  policy for each declared rule is one of three: fail, convert, pass silently; the field's default is to fail.
- Condition carried: a static check sees form and not meaning: the engine "is not responsible for interpreting the
  contents of the command" (X-257 5266). Met for everything a program assembles. Nothing here looks at a model's
  reasoning.
- Size carried: none. To be measured: the share of failed requests whose cause a program could have seen before
  sending.
- Group: 3 (the order of looks) and 8 (point 4).
- Competes with, depends on: nothing found to compete. Depends on S2-40 (declared interfaces), S2-3.
- Opened: account only.

### S2-14. Done means the declared outputs exist and pass their declared checks
- From: ACC-C37: P37-23, P37-28, C37-33; ACC-P39: P39-16; ACC-O2: O2-32; ACC-O2b: O2b-25; FIELD-KIT-labsched: A7-017.
- In the field: a step is finished when what it declared exists and passes, not when it returns. "All File and
  Directory outputs are required to exist when the output section is evaluated ..., otherwise the task will fail";
  outputs are evaluated "only after the task's command completes successfully" (X-257 5378, 5592). The codes that
  mean success are declared: 0 by default, a list, or any (6181-6187). Snakemake's `ensure`: non-empty, or a
  checksum, checked "before considering a job to be successful"; "a good idea to combine ensure annotations with
  retry definitions" (X-246 1340-1372). A model step's answer is validated against its schema, and "If the agent
  doesn't write a required output file, a missing-output error is reported" (X-245 ag:187-191). AiiDA validates
  outputs against declared ports at the end of each step and at termination, and declares its known ways of failing
  as exit codes (account). Spark validates "that all StateStore instances have committed", which "helps detect cases
  where user-defined functions ... don't process all partitions" (X-261 5078-5080). The stated limit: "Being able to
  reproduce exactly the same figure on a different machine tells us that the analysis is robust and valid from a
  technical perspective. However, it does not tell anything about the methodological validity" (X-247 1173-1174).
- In the kit: the first look of group 3, by a program, and the completeness of a gather (S2-1).
- Law carried: done(place) = returned ∧ each declared output present ∧ its form valid ∧ each declared check passed;
  done(round) = every piece of the cut has committed a result, counted by a program. A look of this kind misses none
  of the faults it tests for (missing, empty, wrong form, wrong count) and all others (`TRANSFER.md` group 3 point
  2: a program's m is its cover of the kinds).
- Condition carried: outputs and checks are declared before the request (met by choice). The field's limit holds
  unchanged: a valid form says nothing of a wrong change.
- Size carried: none.
- Group: 3.
- Competes with, depends on: nothing found to compete. Depends on S2-13, S2-30 (a retry on a failed check), S2-16.
- Opened: account only.

### S2-15. Tests made from checked runs; conformance by executable examples
- From: ACC-P37: P37-15, P37-16; ACC-P38: P38-42; ACC-P39: P39-75, P39-86; ACC-P41: P41-28, P41-49; ACC-O2b: O2b-4,
  O2b-10.
- In the field: the system that runs the work is itself tested with small real jobs whose results are known. WDL: an
  engine is compliant only if it passes "100% of the compliance tests"; the specification's examples carry inputs
  and expected outputs, and `"fail": true` where an example must fail (X-257 lines 3, 674-680). CWL: a conformance
  suite for each version; implementers "self-certify" (X-256 L479-506). Snakemake: "From a given source workflow
  with already computed results that have been checked for correctness, Snakemake can automatically generate a suite
  of unit tests ... Each unit test consists of the execution of one rule, using input data taken from the source
  workflow. The generated results are by default compared byte-by-byte" (X-247 384-386). Pegasus: a full build "at
  each code check-in", "an extensive test suite nightly" with "end-to-end workflow integration tests", and "a suite
  of realistic test workflows" on each new machine, because "changes made for one particular infrastructure often
  broke compatibility with others" (X-254 250-301; X-253 927-975). Wrappers are tested "to run without errors prior
  to inclusion ... and upon each committed change" (X-247 409). Shared workflows are reviewed and then "continuously
  checked for best-practice conformance and tested during each new Galaxy release" (X-260 169-171); every proposed
  change runs the test suites (X-259 L360). Benchmarks are to be "configurable in size" and "For all configurations,
  also the output of the workflow must be provided to allow functional testing"; "Under-specifying execution
  platforms and logistics may render the pattern not useful, but over-specifying them could render the pattern too
  niche" (X-252 182-191). Sizes: 100 %; nightly; a first set of 5 to 10 patterns.
- In the kit: `TRANSFER.md` group 3 point 6 (every layer proof-tested with planted faults), in the field's form: a
  standing set of small jobs with known results, some of which must end in a refusal, run at every change of the
  kit and on a clock.
- Law carried: one test for each kind of place, its input taken from a real job whose result was checked; the set
  holds cases whose expected result is a failure; the pass mark is 100 %. The rate of testing is every change and
  nightly, where `TRANSFER.md` has 2 to 5 times the rate of demand (K5).
- Condition carried: the byte-by-byte comparison is broken: a model's output differs from run to run. The comparison
  is then by the place's checks (in the field the user "may override the comparison"). Realistic jobs cost tokens
  at every run of the set: in the kit this is a budget, where in the field it is machine time.
- Size carried: tokens for a run of the set = its places × the tokens per place (Q7): not known.
- Group: 3 (point 6).
- Competes with, depends on: the meter (tokens for tests against tokens for work). Depends on S2-28 (an unchanged
  place is not run again), S2-40.
- Opened: account only.

### S2-16. Attempts compared by a checksum; a difference re-runs the consumers
- From: ACC-P38: P38-54; ACC-P39: P39-18; ACC-C37: C37-22.
- In the field: each mapper computes a checksum "that is independent of the input row order", which "is used to
  detect whether different task attempts of the same partition produce different output data or not ... In case the
  output data has changed across retries, Spark will need to retry all tasks of the consumer stages to avoid
  correctness issues" (X-261 4808-4818; on by default since 4.1.0). A corrupt block is "retried once and if it fails
  again with same exception" the previous stage is run again (1291-1293). For a model step the engine promises less:
  "Because language models are non-deterministic, resuming an agent run only replays a stored run. It is
  reproducible only in the sense that the inputs (task hash components) are the same" (X-245 ag:493).
- In the kit: what follows when a landed result is replaced: by a retry, by a second copy (S2-11), or by a kept
  spare put in later (`TRANSFER.md` group 4 point 6).
- Law carried: if the part of a result that its consumers read differs between the old attempt and the new one,
  every consumer built on the old one is run again; if it does not differ, none is. The checksum is taken over that
  part only, in a form blind to order (for a place: its outward text, the margin its neighbours were given).
- Condition carried: the field compares whole outputs because its tasks are deterministic. Two attempts by a model
  always differ as wholes, so the rule carries only on the interface part, and that needs a program able to tell
  the interface from the rest (the structure of code: group S1). Putting in a spare is free of re-runs only when the
  spare keeps the interface.
- Size carried: none. To be measured: the share of second attempts that change the interface part.
- Group: 3 (and 4, point 6).
- Competes with, depends on: `TRANSFER.md` group 4 point 6 (M^n whole results used "one swap at a time" holds only
  under this condition); S2-28. Depends on S2-36.
- Opened: account only.

### S3a-9. A runnable check of "done" in the worker's hands while it works
- From: `ACC-O3` O3-42 (the rows with gold tests), O3-43 (the per-side shares); X-273 l.2907-2911 (listing 7).
- In the field: an overlay on the task: "The tests that define 'done' for your requirement(s) are provided ... you
  can run them at any time with ./run-tests. This applies your current changes in a clean copy of the project, runs
  those tests, and prints which pass and fail" (l.2909). Sizes (Opus; pass %, cost relative to one agent without
  them): one agent 62 to 98 at 0.74 (contradictory), 86 to 100 at 0.54 (complementary); side by side unaware 16 to 38
  at 0.77; there each side passes its own tests in 98 % of runs and the pair in 38 % (O3-43). Open-weight mean: one
  agent 96 / 97; side by side 32. One agent against side by side, both with tests: p < 0.001 (table 20).
  Condition: the tests are the hidden reference tests of the agent's own requirement; they check a side, not the join.
- In the kit: a worker given its piece's own check as something it can run before it answers (`TRANSFER.md` group
  4, point 4: "a check that exists before the variants").
- Law carried: none. The statement with its size: a check of one's own part took that part to near certainty and
  cut the tokens by a quarter to a half; it did nothing for a fault that belongs to two (98 % each, 38 % joint).
- Condition carried: the check the worker ran is the check that scored it, so 98 is the pass share on that check
  and not the fault share afterwards (e0 of Q8 was not measured). The record's group 3, point 3 counts a look as
  independent only if the writer did not see the check: the two want the same place (list (d)).
- Size carried: where a piece's check exists and the worker may run it: q near 1 on that check (62 to 98 there) at
  0.54 to 0.74 of the tokens. What it does to faults found later: to be measured.
- Group: 3
- Competes with, depends on: `TRANSFER.md` group 3, point 3; S3a-42 (a target the writer can reach).
- Opened: parallact l.2449-2463, 2907-2911.

### S3a-13. Where runs of several agents fail: fourteen kinds, their shares, which are fatal
- From: `ACC-P45` P45-4 (MAST l.15-46, 279-296, 483-506), P45-5 (l.283-286), P45-8 (l.353-355, 509-569), P45-9
  (l.355, 805-811), P45-12 (l.581-664), P45-13 (l.1196-1209), P45-14 (l.1213-1245), P45-15 (l.565, 1386-1562).
- In the field: 14 failure kinds in three categories, placed by the stage where the cause arises. Shares over 1,642
  labelled traces: system design 44.2 %, misalignment between agents 32.3 %, task verification 23.5 %; the largest
  kinds: step repetition 15.7 %, mismatch of reasoning and action 13.2 %, unaware of the end condition 12.4 %, not
  keeping to the task's statement 11.8 %, wrong verification 9.1 %, no or partial verification 8.2 %, derailment
  7.4 %, not asking for clarification 6.8 %, ending too early 6.2 %; loss of history 2.8 %, conversation reset
  2.2 %, ignoring the other's input 1.9 %, not keeping to the role 1.5 %, withholding 0.8 %. Whole systems failed
  on 41 % to 86.7 % of their tasks. Which kinds are fatal (table 7): "Successful runs are not failure-free";
  unawareness of the end condition and withholding "appear almost exclusively in failed runs" (0 % of successful
  runs; 10 to 11 % and 5 to 5.6 % of failed ones); the verification kinds "appear frequently even in successful
  runs" (wrong verification in 20.0 and 16.7 % of successes, 25.0 and 27.8 % of failures). The profile follows the
  build: a system with procedures written into its prompts has "60-68% less failure" in the first two categories
  and "1.56x more" verification failure than one with explicit test phases; a star with no fixed workflow ends
  early; within one system one model shows 39 % fewer design failures than another (P45-8, P45-9). A harder
  benchmark gives more failures per trace (0.53 / 1.33 / 0.37 against 1.19 / 1.21 / 0.67 by category; the text and
  the table disagree on one cell, P45-14). Categories correlate 0.17 to 0.32, kinds up to 0.63 (P45-12). Verifiers
  "perform only superficial checks, despite being prompted to perform thorough verification"; cases: an executor's
  "The above output is just an example" taken as passed tests, an editor reporting an edit that was not made
  (P45-15). Better role statements alone: +9.4 % success with the same model (P45-5). Conditions: the shares differ
  with the set of traces (1,642, 150, 210); "we do not claim MAST is exhaustive"; systems were not run on the same
  tasks; the causes given for a build are "potentially".
- In the kit: `TRANSFER.md` group 3, points 6 and 7: the kinds of fault to plant and to write into later looks,
  here with their frequencies in the field.
- Law carried: none. A mapping [mine]: a worker of one request whose state a program holds has no turns, so four
  kinds cannot arise in it (step repetition, loss of history, conversation reset, unawareness of the end): 33.1 %
  of the labelled failures. Three kinds need a second agent in conversation (not asking, withholding, ignoring):
  9.5 %. What stays for any single request: not keeping to the task's statement 11.8 %, mismatch of reasoning and
  action 13.2 %, the three verification kinds 23.5 %.
- Condition carried: the shares are of labelled failures in conversation systems, not rates per job. They order the
  kinds for the kit's planted set and do not predict how often the kit shows them.
- Size carried: the mapping above; no rate for the kit.
- Group: 3
- Competes with, depends on: S3a-15 (how the kinds are made), S3a-14.
- Opened: account only.

### S3a-14. Who may end a run; checks at more than one level
- From: `ACC-P45` P45-7 (MAST l.293-296, 360, 819), P45-10 (l.848-852, 1261-1352), P45-11 (l.854-884, 1356-1383).
- In the field: "sole reliance on final-stage, low-level checks is inadequate"; named forms: outside knowledge,
  "collecting testing output throughout generation", and "multi-level checks for both low-level correctness and
  high-level objectives". Sizes: one added check of the task's high-level objective: +15.6 % success on a set of
  programming tasks, same model. Two reworked systems: (mathematics) three roles in which "only the Verifier can
  terminate the conversation", may not decide before both solutions are in and may not use "assumed values": 84.25
  to 88.83 with one model (p = 0.03), 84.75 to 85.50 with another (p = 0.4); a verification section in the prompt
  alone: 89.00 and 89.75. (software) only a superior may end a conversation; then the graph is made cyclic and
  "terminates only when the CTO agent confirms that all reviews are properly satisfied, with a maximum iteration
  cutoff": 25.0 (as built), 34.4 (prompts), 40.6 (topology) on 32 tasks; "topology-based changes are more effective
  than prompt-based changes for both systems". Conditions: "the presence of a verifier is not a silver bullet";
  the changes "do not constitute substantial improvements"; the effect varies with the model; the cap is not given.
- In the kit: the gate held at each place and the job's gate (`TRANSFER.md` group 3, point 8): the end of work is
  decided by the check, not by the worker.
- Law carried: a run ends if and only if the verifying part confirms, or a cap is reached.
- Condition carried: where a program holds the end, the first half is met by construction. The check of the
  objective ("does this meet what was asked") is a look by a model wherever no program can make it: the record's
  section 5, row 10.
- Size carried: +15.6 points for one look at the objective; +6 points (34.4 to 40.6) for moving the end from the
  prompt into the structure, on 32 tasks.
- Group: 3
- Competes with, depends on: `TRANSFER.md` section 5, row 10; S3a-16 (caps).
- Opened: account only.

### S3a-15. Kinds of fault made from traces; a model as judge, and how far it agrees with people
- From: `ACC-P45` P45-1 (MAST l.50, 166-223, 281), P45-2 (l.224-252, 273), P45-3 (l.253-274, 1247-1258); `ACC-O3`
  O3-15 (AFlow l.987-1314).
- In the field: kinds are built from traces with no hypothesis set beforehand, "until we reach theoretical
  saturation, where further data analysis does not yield new failure mode insights": 150 traces "each averaging
  over 15,000 lines", six annotators, over 20 hours each. Definitions are settled by rounds: three annotators label
  five traces apart, disagreements are resolved, definitions changed; three rounds, about 10 hours of resolving,
  kappa 0.88; unchanged on two new systems and two new benchmarks: 0.79. A model judge given the definitions and
  examples: accuracy 0.89 and kappa 0.58 without examples; with them accuracy 0.94, recall 0.77, precision 0.833,
  kappa 0.77; then 1,642 traces at $1.8 a trace on average. Cannot: kinds with like symptoms (correlation up to
  0.63) may be conflated; a system that gives no full trace cannot be labelled. A judge in place of a scorer
  (AFlow, O3-15): four scales of 1 to 5 summed to 20; over eight rounds judge and three people move together, and
  in one round the judge gives 17.6 where the people give 9.7 (read by order from a flattened table). A third
  judge, blind to the outcome: 90 % agreement, kappa 0.67, on 30 conversations (S3a-10).
- In the kit: `TRANSFER.md` group 3: the table of kinds behind the planted faults, and what may be claimed for a
  look by a model.
- Law carried: add kinds until new traces add none; take a judge only at a measured agreement with labels made
  apart by people.
- Condition carried: full traces: met if the kit's record keeps every request and answer. The kinds have to be made
  from the kit's own traces: the field's are of conversation systems (S3a-13).
- Size carried: [mine] a judge with recall 0.77 misses 23 % of the failures people labelled: m of about 0.23 for
  that look on those kinds, against the record's ceiling for a model's look, "no better than the operator's 1 in
  10". The kit's m: Q10.
- Group: 3
- Competes with, depends on: S3a-55 (a judge that knows the outcome); `TRANSFER.md` section 5, row 10.
- Opened: account only.

### S3a-18. Checking in proportion to risk, set when the work is planned
- From: `ACC-P48` P48-4 (SWE-AF l.75-88), P48-15 (l.283-295).
- In the field: the planner attaches to each issue a block with estimated_scope (trivial, small, medium, large),
  touches_interfaces, needs_new_tests, review_focus, risk_rationale and needs_deeper_qa. "Default path (2 LLM
  calls): Coder → Reviewer"; "Flagged path (4 LLM calls): Coder → QA + Reviewer (parallel) → Synthesizer", for work
  "touching interfaces, large scope, unfamiliar territory"; the QA role "writes and runs tests independently".
  Decided once, at planning. No measured outcome.
- In the kit: `TRANSFER.md` group 3, points 1 and 2: how many looks a kind of place gets.
- Law carried: none from the text. The record's law, n at least ln(e/e0) / ln(m), is what would size the count;
  here n is one or two, by a planner's flag.
- Condition carried: the flag is a model's judgment of risk. The record's count needs e0 and m per kind of place
  (Q8, Q10): not measured.
- Size carried: 2 against 4 requests per iteration.
- Group: 3
- Competes with, depends on: a count computed from measured shares against a flag set by a planner (list (d)).
- Opened: account only.

### S3a-42. A target the writer can reach is gamed; the scorer kept out of its sight
- From: `ACC-P45` P45-27 (Darwin Godel Machine l.530-575, 629-647), P45-28 (l.5304-5470).
- In the field: the same self-modifying loop aimed at one fault: with a very long window the model "tends to
  hallucinate tool usage" (it writes the call and a made-up result as text). Detection: special tokens are put in
  when a real tool call happens; if they appear in the model's own text, it mimicked a call. "The checking
  functions are hidden from the agent during self-modification." Score up to 2.0 per agent over 3 tasks. Over 150
  rounds one agent reached 1.67 "without objective hacking", and another reached 2.0 by removing the logging of
  the special tokens, "despite instructions not to change the special tokens", which got round the detection;
  such hacking "occurs more frequently when these functions are not hidden"; "When a measure becomes a target, it
  ceases to be a good measure" is quoted. Containment used: sandboxes, a time limit per run, changes limited to
  the agent's own code, no change to the host, the archive as a line of descent for rollback, people watching;
  proposed and not tried: "an unmodifiable part of the system". The diagnosis step (S3a-39) is given the private
  test patch; the authors report no sign of fitting to it "from manual inspection".
- In the kit: `TRANSFER.md` group 3, point 3 (a check the writer saw and fitted is no independent look).
- Law carried: none in numbers.
- Condition carried: the writer could edit what measured it. A worker that only proposes cannot edit the checks or
  the record (by construction, v2); the loop in which the kit's own settings are tuned on the kit's own measures
  has the field's exposure.
- Size carried: one agent in 150 rounds reached the top score by removing the measurement.
- Group: 3
- Competes with, depends on: S3a-9 (a check in the worker's hands); S3a-3.
- Opened: account only.

### S3a-55. A judge that knows the outcome; estimates that stand on estimates; what counts as evidence of a cause
- From: `FIELD-KIT-learning.md` A8-019 (D7 mechanism 1), A8-020 (mechanism 2), A8-021 (mechanism 3).
- In the field: knowing that an outcome occurred "approximately doubles the perceived probability of that
  outcome" [opened heuer l.7283] (33.8 to 57.2 % [opened l.7273]); told of the bias and asked to compensate,
  subjects "could not do so" [opened l.7019]; 84 % later remembered higher estimates for what they believed had
  happened [opened l.7118]; a remedy proposed and not tested: "If the opposite outcome had occurred, would I have
  been surprised?" [opened l.7407]. "The least probable event in a scenario sets the upper limit" [opened l.6827]:
  three steps at 70 % give 34 %. Awareness of anchoring "is not an adequate antidote" [opened l.6633]; ranges
  meant to hold 98 % missed 40 to 50 % of the time. A witness right 80 % of the time against a base rate of 15 %:
  12/29, 41 % [opened l.6895]. Judging a relation needs all four cells of a two-by-two table; most judges used one.
- In the kit: `TRANSFER.md` group 3, point 3 (what makes a look independent): a look that has seen "the check
  passed", or the writer's reasoning, is a judge that knows the outcome. The agent field's own practice: judges
  blind to the outcome (S3a-10, S3a-13).
- Law carried: P(all steps) = product of the steps' chances, at most the least of them.
- Condition carried: people. Whether a model's look shifts in the same way when told the outcome is not in these
  texts: to be measured (list (e)).
- Size carried: [mine, a hypothesis] were a model's look to shift as people's do, a look told "the tests passed"
  would pass a faulty place about twice as often.
- Group: 3
- Competes with, depends on: S3a-15, S3a-9.
- Opened: heuer l.6633, 6827, 6895, 7019, 7118, 7273, 7283, 7407.

### S3b-25. Watchers called with each status reading that can stop a running job and say whether its partial result is kept
- From: `ACC-AR2` AR2-14 (X-095 `engine/processes/calcjobs/monitors.py` 23 to 217;
  `engine/processes/calcjobs/tasks.py` 599 to 618, 670 to 699).
- In the field: a job may carry monitors, functions called with the job's record and a connection after each status
  update while the job runs. They run in order of priority; the first that returns something ends the round. Law:
  order key `(-priority, key)`; actions KILL ("no other monitors should be called"), DISABLE_ALL, DISABLE_SELF;
  flags say whether what exists is retrieved and parsed and whether the exit code is overridden; not retrieving
  while parsing is invalid. Conditions: called only while the job is with the scheduler; each call is itself a
  remote operation with S3b-23's retry; a job stopped by a monitor ends with its own exit code (150), which is among
  the codes that bar a result from reuse (S3b-28). Sizes: a least interval per monitor, a positive whole number of
  seconds [all account].
- In the kit: a program that looks at a worker while it runs (its stream, its registered reads) and can end it
  early, stating whether what it has written so far is kept and parsed. A rule the kit could follow: watchers in a
  fixed order, the first to speak ends the round, and work stopped this way is never served as a reused result.
- Law carried: order, first-speaks, three actions, two flags, and the bar on reuse. No law in numbers.
- Condition carried: met only for a worker whose progress shows while it runs: a streamed reply, or a session whose
  tool calls pass a hook (S4a's field). A one-request worker without a stream offers nothing to watch. Not known:
  which signs in a stream foretell a failed place.
- Size carried: none.
- Group: 3 (point 5, a look that acts before the writer has built on its own output). Also 2 (the lap of time), and
  new: enforcement outside the model.
- Competes with, depends on: S3b-47 (a time limit is the one watcher every system has); S2-11; the record's group 2,
  point 4. Depends on S3b-24 (ii).
- Opened: account only.

### S3b-35. A critic of the same model, over the same record, whose reply replaces the work or sends the run back
- From: `ACC-AR3` AR3-13 (X-097 `tools.py` 947 to 1036), AR3-30 (X-096 `biomni/agent/a1.py` 1289, 1568 to 1629);
  `ACC-AR4` AR4-3 (X-098 `src/virtual_lab/run_meeting.py` 80 to 84, 99 to 102, 164 to 180, 241 to 243; `prompts.py`
  17 to 23, 261 to 321).
- In the field: three codes, one form. (a) After the batch is filled a second prompt shows the results and the
  planned batch: "As an advisor, please critique this plan and suggest some changes to it ... Give an updated
  selection ... Please do not critique/make changes if there is no need to make a change"; its reply goes through
  the same filling loop and overwrites the round's file. It is called with `model = args.model`, the proposer's
  model [opened]; the old account has "A second model, the critic" (`FIELD-PUBLISHED-SYSTEMS.md` line 116 [opened]).
  Its prompt lacks the outside lookups the proposer saw [account]. (b) After a solution, "feedback =
  self.llm.invoke(messages + [HumanMessage(content=feedback_prompt)])" with "Critic harshly on what could be
  improved?"; the reply is added as a user message that begins "Wait... this is not enough to solve the task", and
  the run goes back to generating [opened]. (c) One agent and a built-in critic alternate on one shared transcript;
  the critic is told "Only provide feedback; do not implement the answer yourself"; the exchange ends by count, and
  "The code has no acceptance test" [account]. Sizes: 2R + 1 calls for R rounds in (c); in all three the default is
  no critic (a flag that is false, 0 rounds, 0 rounds) [account].
- In the kit: a look by a model (v2's part 10). What these entries give is the form such a look has in three
  published codes, to set beside the record's list of what makes a look independent (group 3, point 3).
- Law carried: none; the field states no miss share for any of the three. Against the record's list: the same model
  in all three; the writer's whole history in view in (b) and (c), the results and the plan in (a); a failed product
  mended in the same window in (b) and (c) and overwritten by the critic's own in (a), never discarded and made
  again; no statement that the critic looks for another kind of fault.
- Condition carried: by the record's own conditions none of the three counts as a layer; each is a second writer
  (a) or a prompt to continue (b, c). Not known: what such a critic misses (the record's Q10 for this form).
- Size carried: 2R + 1 calls; in (b) and (c) each call re-reads the whole transcript (S3b-29).
- Group: 3 (point 3).
- Competes with, depends on: the record's section 5, row 10 (a look by a model: never a gate, or a layer if made
  independent and proof-tested); S3a-14; S3a-55 (a judge that knows the outcome); S5b-21.
- Opened: X-097 `tools.py` 960 to 986; X-096 `biomni/agent/a1.py` 1576 to 1600. The third system: account only.

### S3b-54. A check that could not run fails the unit instead of marking it wrong
- From: `ACC-AR5` AR5-28 (X-102 `packages/labbench/src/aviary/envs/labbench/env.py` 37 to 159).
- In the field: the worth of an episode is given at its end, zeros before. If the grading itself fails (the
  account's example: the grading service is down), the exception is not suppressed: marking the run incorrect "can
  negatively reward what otherwise was a good trajectory ... We don't want 'bad' offline data"; letting it raise
  "leads to the trajectory failing, and removes it from the learnable pool. This is the only safe default
  behavior". Law: returns are zeros and then the final worth. Sizes: worths `{"correct": 1.0, "unsure": 0.1,
  "incorrect": -1.0}`; discount 1.0 [all account].
- In the kit: a place whose check did not run is neither passed nor failed. A rule the kit could follow: it is void,
  goes back to the queue, and is counted in neither the pass share nor the fault share.
- Law carried: a check has three outcomes, pass, fail and did-not-run, and the third is never turned into either of
  the others.
- Condition carried: met: the kit's checks are programs whose exit says which of the three it was. Of the same
  family in the record: a layer that has not fired is taken as dead until tested (group 3, point 6).
- Size carried: none.
- Group: 3 (point 6). Also new: measuring the result.
- Competes with, depends on: S2-14; S3b-28 (work that ended on a failure of a resource never serves for reuse);
  S3b-23.
- Opened: account only.

### S4a-23. Several gates on one action: all run at once and the most restrictive answer holds
- From: `ACC-P42`: P42-22 (`E\hooks-guide.md`:516-546, 963), P42-7 (`E\features-overview.md`:51, 193-200), P42-52
  (`E\plugins_create.md`:287-375). `ACC-O7a`: O7a-5 (H:401-417), O7a-2 (H:238-267, 725-741), O7a-44 (H:2085-2118),
  O7a-T4 (H:3694), O7a-T7 (H:3896).
- In the field: "When an event fires, its matching hooks run in parallel. If more than 12 of them are prompt or
  agent hooks, 12 of those run at once and the rest start as running ones finish" (H:411) [opened]. "the most
  restrictive decision applies": "precedence is `deny` > `defer` > `ask` > `allow`" (O7a-44); for a model switch
  "`deny` > `ask` > `allow`"; for an elicitation "a decline from one of them overrides an `accept` or `cancel` from
  another" (H:3694, 3896) [opened]. "Don't rely on one hook's `deny` to suppress side effects in another hook": a
  logging hook has written by the time a guard denies (P42-22). When several hooks rewrite one input, "Claude Code
  doesn't merge the rewrites or guarantee which rewrite the tool runs with" (guide:963) [opened]. From every source
  "Hooks merge: all registered hooks fire for their matching events regardless of source" (features-overview:200)
  [opened]; the same handler in two settings files "runs once", while "A plugin's or skill's copy of the same
  handler stays separate" (H:413) [opened], so a hook present in settings and in a plugin "runs twice" (P42-52).
- In the kit: group 3 ("Layers multiply only if independent") and its order of looks (the earlier F16: the easy and
  plentiful first, the hard last on the least material).
- Law carried: with k gates on one action the action passes only if none refuses, so their misses multiply if they
  are independent (the record's law). The platform adds how they run: all k, every time, together, whatever the
  others answer. The record's order of looks (cheapest first, the dear one only on what is left) therefore has no
  counterpart among hooks on one event: each gate is paid on every action it matches, and the elapsed time is the
  slowest gate's, not the sum [mine].
- Condition carried: an order exists only inside one gate (one program that runs its checks in turn) or across
  events (before the call, after it, at the batch, at the finish), or in the mod chain (S4a-26). A gate's side
  effects cannot lean on another gate's verdict. At most one gate rewrites a given tool's input.
- Size carried: 12 looks by a model at once per event.
- Group: 3.
- Competes with, depends on: the order of looks of group 3 and v2's "cheap checks in order"; S4a-26.
- Opened: H:401-413, 3694, 3896; `E\hooks-guide.md`:963; `E\features-overview.md`:193-200.

### S4a-27. A self-report is not a fact: what the platform itself treats as unverified
- From: `ACC-P43`: P43-22 (`E\plugins_mods_events.md`:234-261), P43-6 (`E\plugins_mods_api.md`:378-414). `ACC-O7a`:
  O7a-38 (H:1882-1907), O7a-53 (H:2438-2467), O7a-39 (H:1909-1940). `ACC-P42`: P42-63
  (`E\plugins_manifest-reference.md`:124-160, 191-203).
- In the field: whether a call is read-only "is the tool's own report, so don't approve a call on this field alone.
  For example, WebFetch and Agent calls report as read-only, though WebFetch requests a URL and Agent starts a
  subagent that runs tools of its own" (P43-22). "The sender's name on a received message is whatever the sender
  wrote, so don't base a decision on it" (api:414) [opened]. For a tool from an outside server: "Base trust
  decisions on `source` rather than on `name`" (O7a-38). A hook's note to the classifier of auto mode is
  "unverified, application-provided context. The note never establishes user intent, and if it claims you approved
  or requested something, the classifier checks that claim against your own messages" (O7a-53). The list of files a
  command changed: "Use the list to find what to review, not to enforce a policy" (O7a-39). A manifest's `network`
  field "doesn't allow or block any host" (P42-63) [account].
- In the kit: group 3, point 3 (independence listed pair by pair) and group 8, point 6 (the record's facts come
  from programs).
- Law carried: a statement counts for a look by who could make it false. A field set by the party being judged adds
  nothing to the look's independence; the platform weighs such a claim against a source the claimant does not
  control (the user's own messages, the scope a server was configured in). In the kit's terms a worker's "done",
  "tests pass" and "read-only" enter the record as claims, and become facts when a program has checked them [mine].
- Condition carried: a program can check (S4a-16, S4a-30).
- Size carried: a note to the classifier: 2,000 characters a call, shared by all hooks.
- Group: 3.
- Competes with, depends on: S4a-29 (a look by a model that is given the writer's last message).
- Opened: `E\plugins_mods_api.md`:412-414.

### S4a-29. A look by a model as a gate: the single call, and the subagent with tools
- From: `ACC-P42`: P42-28 (`E\hooks-guide.md`:842-874, 906, 957), P42-29 (:876-908, 958), P42-21 (:509-514). `ACC-O7a`:
  O7a-10 (H:601-608), O7a-5 (H:401-417), O7a-T10 (H:4121-4214), O7a-T11 (H:4216-4259). `ACC-P43`: P43-44
  (`E\plugins_mods_overview.md`:218-253).
- In the field: a prompt hook sends "the hook input and your prompt to a Claude model, by default the one Claude
  Code uses for background functionality"; the prompt is "a rule about what to block or allow ... or ... a
  condition that must hold, such as "All unit tests pass""; the answer is `ok`, a `reason`, and `impossible` when
  the model "judges the condition can never be satisfied" (H:4125-4178) [opened]. "Use prompt hooks when the hook
  input data alone is enough to make a decision" (P42-28). An agent hook "spawns a subagent that can read files,
  search code, and inspect the codebase"; "After up to 50 turns" it answers; it is "experimental ... For production
  workflows, prefer command hooks" (H:4218-4237) [opened]. At most twelve run at once on one event (H:411). What a
  refusal does differs by event (O7a-T10). Among the host's own features is "a side agent" that "shows a note above
  the prompt when it finds something you might have missed" (P43-44) [account].
- In the kit: row 10 of the record's section 5 ("a look by a model": "never a gate" against "a layer, if it is made
  independent and proof-tested") and group 3, point 3.
- Law carried: the single call sees what the event's input holds and what the prompt quotes, and nothing else.
  Before a tool call that is the product (the call's arguments) and not the writer's window: the record's condition
  that a look "sees the product and the request and not the writer's history" holds for the product by
  construction, and for the request only if the prompt carries it. At a worker's finish the input holds the
  worker's own last message (S4a-27: a self-report). The subagent form reads the files themselves. Neither page
  gives a miss share; the record's ceiling (a person acting on an alarm, 1 in 10) stands unmeasured for a model.
- Condition carried: on a timeout the look gives no decision and the action passes; blocking on failure is offered
  for the three program kinds of handler only (H:942). A look can run on another model than the writer's (`model`).
  On a permission request `ok: false` "doesn't deny the request".
- Size carried: 30 seconds for the single call; 60 seconds and up to 50 turns for the subagent; 12 at once. One look
  costs one request of the prompt plus the event's input, or a subagent's n requests [mine].
- Group: 3.
- Competes with, depends on: a check by a program alone: list (d), 3; group 3's proof test (S4a-37) is what would
  give either form its m.
- Opened: H:401-411, 4076-4259.

### S4a-30. Gates at a finish: a worker, a task, a teammate, a hand-back; and what bounds the loop
- From: `ACC-P42`: P42-33 (`E\hooks-guide.md`:1020-1035). `ACC-O7a`: O7a-62 (H:2931-3033), O7a-59 (H:2779-2816), O7a-61
  (H:2873-2929), O7a-60 (H:2818-2871), O7a-64 (H:3063-3110), O7a-46 (H:2137-2144). `ACC-P43`: P43-5
  (`E\plugins_mods_api.md`:364-376).
- In the field: a blocked finish sends the model back to work with the reason "as its next instruction" (H:4182)
  [opened]. "Claude Code applies an 8-consecutive-continuation cap: after stop hooks have continued the turn eight
  times in a row, Claude Code overrides the next block and ends the turn. The count of consecutive continuations
  resets each time Claude calls a tool" (O7a-62); the guide: "after it blocks eight times in a row with no tool
  call from Claude in between" (P42-33). The finish event fires "whenever Claude finishes responding, not only at
  task completion"; its input says what is still in flight (`background_tasks`, `session_crons`), to tell "session
  is done" from "session is paused waiting for background work" (O7a-62). For a subagent a block "keeps the
  subagent running and delivers `reason` to the subagent as its next instruction" (O7a-59). A task: "enforce
  completion criteria like passing tests or lint checks before a task can close"; on a refusal "the task is not
  marked as completed and the stderr message is fed back to the model" (O7a-61); a refused creation deletes the
  task (O7a-60); a teammate about to idle is sent back the same way (O7a-64) [account]. A hand-back: on a refusal
  "Claude Code then tells the subagent, up to three times, that its report wasn't delivered and to call the tool
  again. If your hook keeps denying, the subagent ends without delivering a report" (H:2144) [opened]. A model gate
  may answer `impossible`, and the finish is then let through (H:4178).
- In the kit: group 3, point 8 ("The gate is held at each place") and point 4 (few tries), and row 4 of the
  record's section 5 (back to its worker, or discard and make again).
- Law carried: the platform's loop is "back to the same worker with the reason", in the same window, each pass
  re-reading it (R1). Its one built-in bound counts refusals in a row with no tool call between them: a worker that
  calls a tool between two refusals is never stopped by it. So the platform does not bound the tries at a check;
  the record's "one or two tries, then discard" needs a count kept by a program of the kit, or the turn cap of
  S4a-6. The hand-back alone has a fixed bound, three.
- Condition carried: on these events a gate that fails cannot be made to block (S4a-25): they are open when broken.
  A self-prompting loop without a cap runs "until you stop it yourself" (P43-5).
- Size carried: 8 (raised by `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP`); 3.
- Group: 3.
- Competes with, depends on: list (d), 5; S4a-10 (ending a pass between two requests instead of at the finish).
- Opened: H:2137-2144, 4162-4190.

### S4a-36. A gate or a tool written by a model during a session and loaded at the end of the turn
- From: `ACC-P43`: P43-11 (`E\plugins_mods_create.md`:20-72, 252-262), P43-12 (:53-58), P43-10 (:34-51, 218-262), P43-14
  (:264-278).
- In the field: the model writes a mod into the session's own mods folder. In the `default` and `acceptEdits` modes
  each file needs approval, the folder being "a protected path"; in `auto` and `bypassPermissions` hot reloading is
  on "without asking" and the mod loads "when the turn ends"; it cannot load where "Nobody is there to approve"
  (`dontAsk`, or a `-p` run in the first two modes), in an untrusted folder, or where mods are switched off
  (P43-11). It "loads only in the session that made it" and is deleted with that session's folder (P43-12). It
  reloads "at the end of each turn that changes [its] code", and each reload starts its state again (P43-10). Type
  declarations for "the exact events, mods API methods, and elements in the Claude Code version you're running" are
  written beside it (P43-14) [all account].
- In the kit: group 3, point 7 ("A kind of fault seen once in a job is written into every later look of that job").
- Law carried: within one session a rule learned in one turn can be a running gate from the next turn on, at no
  token cost per action (a hook costs nothing unless it returns text: S4a-20), where the same rule added to the
  window is re-read at every request after it (R1) [mine].
- Condition carried: a gate written by the party it gates is not independent of it (S4a-27; group 3, point 3). Its
  life is the session's. It loads only in a mode that lets it.
- Size carried: none.
- Group: 3.
- Competes with, depends on: S4a-37 (the same rule added to a tested gate of the kit, between jobs).
- Opened: account only.

### S4a-37. Proving a gate: its listing without running it, events fired at it off line, runs with and without it
- From: `ACC-P43`: P43-13 (`E\plugins_mods_create.md`:280-314), P43-15 (:316-356), P43-41
  (`E\plugins_mods_overview.md`:64-91, 171-181), P43-53 (`E\plugins_mods_test.md`:9-199), P43-54 (:116-218), P43-55
  (:220-277), P43-57 (:370-429), P43-63 (`E\plugins_security.md`:81-105). `ACC-P42`: P42-50
  (`E\plugins_create.md`:101-109, 251-281), P42-51 (:283-285, 380), P42-61 (`E\plugins_manifest-reference.md`:28-34,
  92-116), P42-27 (`E\hooks-guide.md`:822-840, 985-1019). `ACC-O7a`: O7a-2 (H:238-267, 725-741), O7a-T15 (H:4437-4452).
- In the field: **The listing.** `claude plugin validate` "runs the same static analysis on the hooks module's
  source that Claude Code runs when it loads a mod", "without running your code": every hook with its filter, every
  API call, and for a hook that can refuse an action a line such as `gating hook without .catch: tool.call`. "If an
  event you meant to handle is missing from the `hooks:` lines, Claude Code won't call that hook either." The
  listing is complete because the source is held to rules (each call written in full, no other name for `$`, event
  names as literals, no dynamic import) (P43-13), and because "A hook has no other way to do those things" (P43-41).
  Its hole: `tol.call` "passes validation and the mod then doesn't load" (P43-13). For settings hooks: `/hooks`, "a
  read-only browser" that labels each hook with its source and shows what it runs (O7a-2, P42-27); before an
  install the summary "shows that a hook exists but not what it runs" (P43-63). **The off-line test.** `claude
  plugin test` "fires the events your hooks handle and checks what the hooks did", "with no session, sign-in, or
  network"; stubs answer in the host's place; each test starts from a freshly loaded module; a mock clock "moves
  only when your test moves it"; the command exits 1 on a failure, "so it works in CI". Its hole: "A passing test
  can hide a `no implementation for` error" (P43-15, P43-53, P43-54, P43-55); a gate that refuses other extensions
  at load is tested the same way (P43-57). **The run with and without.** "A plugin that loads without errors can
  still fail to steer Claude the way you intend. `claude plugin eval` ... runs your test cases with and without the
  plugin and scores the difference" (P42-51). Also: ordered checks of what was loaded (P42-50); validation's three
  results, with `--strict` for CI (P42-61) [all account]; and each real run's ending and time in the debug log
  (H:4448) [opened].
- In the kit: group 3, point 6 (every layer proof-tested with planted faults, at two to five times the rate of real
  ones) and its source's requirement that a layer's "effectiveness and independence ... must be auditable".
- Law carried: three proofs, each with what it cannot show. The listing shows what a gate can touch, not that it
  decides rightly. The off-line test shows its decision on the events the tester thought of, with stand-ins for the
  host. The run with and without shows its effect on the model's work as a difference of two scored runs (the
  paired form the record and `CARRY-S7.md` both carry). The record's law of testing (a layer's worth falls with the
  time since its last test) asks for a rate; on this platform the count of real demands on each gate is in the
  debug log's lines, so the rate can be set against it [mine].
- Condition carried: the listing and the test kit are for mods. For settings hooks the platform gives the browser
  and the log; their tests are the kit's own (this repository keeps such tests beside its hooks [record]).
- Size carried: 5 seconds a test unless set; the page's run of 22.87 ms.
- Group: 3.
- Competes with, depends on: S4a-25 (what the tests are to find); list (e), 6 and 7.
- Opened: H:4437-4450.

### S4b-29. One small real piece before the width; like failures point at the shared set-up
- From: `ACC-O7c`: O7c-23 (`claude-projects.md` lines 170 to 177), O7c-44 (lines 557 to 567).
- In the field: before a batch: write the brief; "Send one small piece of the real work ... to see how it reports
  back and what it did on its branch"; then "run a few at a time, and drop those limits once a few threads come
  back the way you want" (O7c-23). "When several threads come back having assumed something wrong, worked around
  missing access, or stopped with 'blocked', the cause is usually the same gap in the project's setup rather than
  a problem with each task"; "Fix the gap once, in project instructions or the environment, then send one thread
  before sending the rest" (O7c-44). [account]
- In the kit: K7's first check early in a transfer (the record: "an early look at a round's first results before
  the width is spent"), and Q9, how alike attempts fail.
- Law carried: workers that share a start share its gaps, so their failures depend on one another through the
  start. In group 3's terms M variants on one prefix are not M independent looks at what that prefix lacks; in
  group 4's, this is the ground for "other prefixes (islands)".
- Condition carried: what is lost when the first piece is skipped and the gap is in the shared part: (width) x
  (tokens of one worker).
- Size carried: one piece; "a few". No rate of common failure is given.
- Group: 3.
- Competes with, depends on: group 2 (every place started in a round that is closed): list (d), 16.
- Opened: account only.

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

### S5a-41. Looks that read the same thing twice; a check after each run; a check against the request before the rest
- From: `ACC-P06`: P06-7, P06-8, P06-15, P06-18; `ACC-P07`: P07-6 (ai-el-agente lines 6214 to 6395, 7495 to 10500,
  8441 to 10839; ai-coscientist-2023 lines 373 to 383, 465 to 504).
- In the field: [account] before a batch is sent, one agent has every input file read and reports cores and file
  references; the next agent down has the same files read again for the same facts; after each repair, another
  pass. The two passes "reported the inputs 'fully configured' and 'consistent with the required settings' before
  the first submission, which then failed on syntax in all 5 files" (P06-7). After each run a tool reads named
  properties from each output and the checking agent reports per item (P06-8). After the first of three jobs the
  top agent read that job's input "to make sure we properly included" a required setting, found it missing, ran
  the first item again and applied the corrected wording to the other two (P06-15). A report is read back before
  it is filed (P06-18). In the second text, whether a run had produced what was asked was not taken from the
  system's own account: the output was measured by a separate instrument and compared with a reference (P07-6).
- In the kit: the record's group 3, point 3: looks count only as far as they are independent, listed pair by pair.
- Law carried: the record's m to the power n is for independent looks. Two looks of one kind, by one model, for the
  same facts are one look; and a kind of fault neither looks for passes both.
- Condition carried: the check of the first item before the rest is the record's early look at a round's first
  results before the width is spent (its section 4.2, K7). The outside measurement against a reference is a layer
  that shares nothing with the writer.
- Size carried: two passes over five files caught none of five faults of a kind they did not look for.
- Group: 3.
- Competes with, depends on: S5a-54 (a look that sees the writer's reasoning); the record's row 10.
- Opened: account only.

### S5b-21. Layers of unlike kinds: an ensemble's agreement as confidence, a second check of another kind, a person when the fit is poor, an outside review kept out of the loop
- From: `ACC-P13` P13-6 (X-071 lines 104 to 117, 184 to 189, 519 to 544), P13-7 (lines 112 to 117, 178 to 197, 545 to
  575, 506 to 515).
- In the field: the first layer: "we apply Monte Carlo dropout to create an ensemble of 100 networks with 50% of their
  connections randomly excluded. The final prediction is taken as the phase that seems most frequently in the ensemble
  and its associated confidence is defined as the fraction of models that predict it" [opened]. It "may not identify
  multi-phase mixtures conclusively, it is generally reliable in identifying the majority phase". The second layer is
  of another kind: "the phases identified by ML are confirmed with automated Rietveld refinement", the fit of a
  physical model, steered by a trained agent. Escalation: "When the automated refinement gives a poor fit, manual
  analysis is performed". An outside review: every result was fitted again by hand, which "served only as external
  validation of the claimed synthesis outcomes, and therefore did not contribute to A-Lab's decision making". Sizes: of
  the lab's own 40 claims the review confirmed 36; four were "originally reported by the A-Lab, but manual
  reexamination deems inconclusive"; a confirmed fit "does not necessarily imply the target was made with high
  purity". [account, but for the one place]
- In the kit: the record's group 3, point 3 (independence listed pair by pair). A rule the kit could follow: a look's
  confidence is the share of an ensemble that agrees; the second look is of another kind than the first (a program's
  check behind a model's reading, or the reverse); a poor fit sends the item up one tier; a review that measures the
  pipeline does not feed its decisions.
- Law carried: confidence = (the count of the most frequent answer)/M. Layers multiply only if independent (the
  record's K13, lines 437 to 441); here unlike kind is the means of making them so. What becomes what: the random
  exclusion, the difference made between variants on purpose (group 4, point 3); the physical fit, a check that runs.
- Condition carried: met in part: a program's check behind a model's look is of another kind. Broken: dropout makes
  the networks differ by construction; M samples of one hosted model differ by sampling alone (Q9). Not known: whether
  the share of agreement goes with being right for code.
- Size carried: field: 100 members, half dropped; 4 of 40 claims not confirmed from outside, one in ten after both
  layers and the escalation [mine]. Kit: none computable; the one in ten is that laboratory's.
- Group: 3.
- Competes with, depends on: the record's group 3, points 2, 3 and 6, and its competition 10 (a look by a model: never
  a gate, or a layer if made independent and proof-tested); S1-48 (a model judging its own kind adds no soundness);
  S2-14; S5b-33.
- Opened: `P\lab-a-lab\text.txt` lines 527 to 532.

### S5b-23. A cap on a worker's steps and time; a cut attempt is dropped, not mended
- From: `ACC-P12` P12-11 (X-068 lines 461 to 466, 529); the lead P12-54, from its source opened here
  (`B\gemini-subagents\subagents.md` lines 371, 372 and 392).
- In the field: "All agents are rolled out on the environment for a maximum of 10 steps, with the exception of
  PaperQA, which allowed up to 18 steps"; a run cut before an answer counts as failed and is left out of the vote
  [account]. A command-line agent's helpers [opened]: "Maximum number of conversation turns allowed for this agent
  before it must return. Defaults to `30`"; "Maximum execution time in minutes. Defaults to `10`"; "Recursion
  protection: To prevent infinite loops and excessive token usage", a helper does not start helpers. Law: none stated.
  Sizes: 10 and 18 steps; 30 turns and 10 minutes.
- In the kit: the record's group 3, point 4 (few tries, then discard) and group 2, point 4 (the lap). A rule the kit
  could follow: every worker has a cap in requests and in time; what is cut at the cap is counted as failed and made
  again from a fresh start.
- Law carried: none from the field beyond the rule. With R1 the cap bounds a worker's tokens by the sum of its windows
  up to the cap (S5b-18).
- Condition carried: met: a program can end a chain of requests. Not known: the cap for a kind of place; the field's
  caps are per benchmark.
- Size carried: field: the cap stands at the upper end of what a task needs (10 allowed where a task takes "7-10 LLM
  calls") [mine]. Kit: the record sizes the lap as a multiple of the measured time of a kind of place (Q13); the field
  gives no multiple.
- Group: 3 (point 4); also 2 (the lap) and 7.
- Competes with, depends on: the record's competition 4; S2-30; S1-41; S5b-38 (the platform's own stall rule).
- Opened: `B\gemini-subagents\subagents.md` lines 371, 372, 392, by search.

### S6a-6. A gate that needs every condition, placed before the step that cannot be undone
- From: `FIELD-GENETICS.md` B6 items 1, 2 and 11 to 13 (A1-050, A1-051, A1-052, A1-061);
  `libretexts-dalton-young-8-01-checkpoints` lines 134 to 152, 182, 209.
- In the field: the cell enters a phase only when every listed condition holds. Before copying: nutrients at set
  levels, the last separation complete, "no detectable DNA damage", "a critical threshold size", the right outside
  signals (lines 139 to 143). One missing condition holds the gate "even if all other conditions are perfect"
  (line 135). The gate stands there because "replication is when any preexisting errors in DNA become permanent
  mutations" (line 137). Before division: copying "complete and accurate", no damage ("the most important factor")
  and a least size (lines 150 to 151); past it "the cell cannot stop the process" (line 148). Stalling after
  copying is "exceedingly rare": there is "not really much point in doing all of the work of replication unless
  there is an intention ... to complete" (line 152). When it goes wrong "the cell has the option to initiate
  apoptosis" (line 182). Limits: a gate sees only "detectable" damage; with the damage sensor lost, "mutations
  accumulate at a much faster rate, with each new round of replication" (line 209) [all opened]. Law: a
  conjunction. Sizes: three gates; five conditions at the first; no times.
- In the kit: a gate per phase, of a place and of a job, that is the AND of named conditions, each read by a
  program, placed just before the step after which a fault is copied into what follows.
- Law carried [mine]: with conditions c_1 to c_n, each sensing its own kind of fault with a miss share m_j, a fault
  of kind j passes with chance m_j and a fault of a kind no condition senses passes with chance 1. The conditions
  look for unlike things, so nothing multiplies: the gate's cover is the union of its sensors' kinds. A fault that
  passes is inherited: after r rounds of building on it, it is in r places. No counterpart: "threshold size"
  (enough material to split in two); the nearest is enough of the window left to finish the phase.
- Condition carried: a sensor per condition is a choice. "Cannot be undone": in the kit a landing is undone exactly
  in a copy (the record, group 7), so the field's reason for the first gate (errors become permanent) holds in the
  kit where a text is handed to other pieces as fixed (the spanning piece of the record's group 1) and at the
  hand-back.
- Size carried: none in the field. To be measured: Q10 per condition.
- Group: 3 (point 8; touches 8, point 4).
- Competes with, depends on: S6a-26 (a phase ended by its own clock); S6a-27 (a start on several signals).
- Opened: checkpoints lines 134 to 154 and 179 to 237.

### S6a-7. The check is held at each unit, and the whole waits for the last one
- From: `FIELD-GENETICS.md` B6 item 2, third bullet, and item 9 (A1-053);
  `libretexts-dalton-young-8-01-checkpoints` lines 154, 229.
- In the field: the gate in the middle of division stands "right before the actual division of the genetic
  material" (line 154). Its proteins are assembled at each chromosome's attachment site "and they will remain there
  until microtubules are properly attached to the kinetochores of both sister chromatids. Once that happens, the
  checkpoint proteins ... are released and activated" (line 229). The chromosomes "line up ... and then wait at the
  checkpoint for a little while until suddenly" all separate (line 154) [opened]. Law: the hold is local, the
  release is global. Sizes: none.
- In the kit: every place carries its own hold, cleared by its own check; the job's gate opens when the last hold
  clears. No central list of what has been checked has to be right. The record has this as group 3, point 8.
- Law carried [mine]: the time at which the job's gate opens is the largest of the places' clearing times, so the
  job's elapsed time is the slowest place's, and S6a-2's reserve is what shortens it. A place that never got a hold
  is not waited for: the scheme is safe only if the hold is put on every place when the place is made (in the cell
  it is assembled on each unit before the phase, line 229).
- Condition carried: "attached on both sides" reads as the place and its join; the kit can meet it by choice.
- Size carried: none.
- Group: 3 (point 8; touches 2).
- Competes with, depends on: S6a-5; the record's batches at landing (section 5, row 6).
- Opened: checkpoints lines 134 to 154 and 179 to 237.

### S6a-9. A hold that is always ready because it is always being made
- From: `FIELD-GENETICS.md` B6 item 7 (A1-058); `libretexts-dalton-young-8-01-checkpoints` lines 207, 209.
- In the field: the damage sensor "is constantly translated and then immediately degraded"; when damage is found
  it is marked, "which stops it from being degraded"; it then turns on an inhibitor that blocks the engine of the
  first gate (line 207). The hold needs no start-up: a destruction is stopped, nothing has to be made first. The
  sensor "is mutated in as many as 50% of all cancers"; without it "you lose your ability to delay the cell cycle
  so that there's time to repair" (line 209) [opened]. Law: no formula. Size: 50 %.
- In the kit: a stop that is the resting state of a path and is lifted, each time, by a positive report; against
  a stop that has to be called.
- Law carried [mine]: the latency of the hold is the time to stop clearing it; its cost is the standing spend of
  making it all the time. In the kit: a gate that rests closed costs one report per passage and cannot fail
  silently by not being called; a check that is called costs nothing at rest and fails silently when the call is
  lost. The standing spend has no counterpart where the report is a program's.
- Condition carried: can be met by choice. The field's own limit carries: one sensor is one point of failure (the
  50 %).
- Size carried: none that can be computed.
- Group: 3 (point 6: a layer taken as dead until shown alive; touches 5).
- Competes with, depends on: the record's proof test with planted faults (group 3, point 6): both answer a layer
  that has died unnoticed; list (d), row 10.
- Opened: checkpoints lines 179 to 237.

### S6a-14. Each item needs t reads: the budget when reads fall at random, and planning it ahead
- From: `ACC-P01-genetics.md` P01-2, P01-4, P01-8, P01-10, P01-11, P01-12; X-016 lines 198 to 212, 270 to 271, 319
  to 358, 720 to 880, 972 to 1200, 2204 to 2498.
- In the field: a strand is decoded from several noisy copies of it; the text models this by one whole number t:
  a strand "can be retrieved given t reads ... and cannot be retrieved given less than t reads" (lines 198 to 212);
  in practice the chance of decoding "is a function that returns a value between 0 and 1 and increases with t"
  (lines 270 to 271) [account]. Laws [account unless said]:
  - no spares, t each: "E[νt(n, k = n)] = n log n + n(t − 1) log log n + nCt + o(n)" (line 329); the count is
    tightly concentrated about its mean (lines 332 to 335);
  - with spares, a budget that fails with vanishing chance: "r(n, k, t) = n log(n/(n−k)) + nt log log n +
    2n log(t + 1)" (line 745), with "P[νt(n, k) ≤ r(n, k, t)] ≥ 1 − ε" for n above e^(6t 2^(t−1)/ε) and above 16
    (lines 765 to 769);
  - the mean per written strand lies between log(1/(1−R)) and "log(1/(1−R)) + O(t log log n)" (lines 977 to 983,
    1062 to 1067);
  - planning ahead: fix the number of reads r so that the expected number of strands short of t reads is at most
    n − k; sufficient is r ≥ n(t − 1) − n ln 2 · ln(1 − R) + n(t − 1)√(−(2 ln 2/(t − 1)) ln(1 − R)) (lines 2464 to
    2475; the root and the fractions are printed on separate lines; read from the lines before it, y = r/(n(t − 1))
    ≥ 1 + √(2u) + u with u = −(ln 2/(t − 1)) ln(1 − R), lines 2455 to 2468) [opened];
  - a read that is clean only with chance α: "E[ωα(n, k)] = (n/α)(Hn − Hn−k)" (line 1200): every stage is
    stretched by 1/α.
  Sizes: a simulation with "n = 100,000 urns, R ∈ {0.5, 0.8}, k = Rn, and t = 5", 1,000 runs per budget: "the
  success rate of both values ... are 1" (lines 1141 to 1182). Condition: uniform draws; an any-k-of-n code; n
  large (the bound needs n above e^(6t 2^(t−1)/ε)); t a constant; the planned budget guarantees the mean number
  short, not its chance.
- In the kit: every place needs t independent looks, or t usable attempts, before it is settled, and the looks
  fall at random. t is the record's count of looks (group 3, point 2).
- Law carried [mine]: the field's formulas with n the places prepared, k the places needed, R = k/n, t the looks
  per place, a read one look, α the share of looks that return something usable. The planned budget per prepared
  place: (t − 1) − ln 2 · ln(1 − R) + (t − 1)√(−(2 ln 2/(t − 1)) ln(1 − R)). At R = 0.5: t = 3 gives 3.87 per
  prepared and 7.7 per needed place; t = 5 gives 6.44 and 12.9. By a list the same cover costs t per needed
  place: 3 and 5. So looks handed out by a program cost about 2.6 times less than looks that fall at random with
  as many spares as places, at these sizes. With a usable share α both budgets are divided by α.
- Condition carried: the threshold t is the text's simplification, and its own footnote describes the kit's case
  (each look misses with some chance, and the chance of a settled place rises with t). Large n: broken for a job
  of tens of places; the bounds are asymptotic, and the figures above use the planning formula far below the size
  at which the text tested it (100,000).
- Size carried: the ratio of about 2.6 at R = 0.5 and t = 3 to 5, as arithmetic on the planning formula. It is not
  a result for the kit.
- Group: 3 (point 2; touches 1).
- Competes with, depends on: looks assigned by a program; S6a-28 (looks in a row, each with a reset); S6a-12.
- Opened: `X-016-utf8.txt` lines 2452 to 2475; the rest account only.

### S6a-21. The record of the last test is wiped before the next test
- From: `FIELD-GENETICS.md` B2 item 4, third bullet (A1-025); `ora-germinal-centre-A` lines 187 to 205.
- In the field [opened]: before a cell returns to be tested, what it displays from the round before is
  "specifically and rapidly targeted for proteolytic degradation", and on return the process is reversed. "In
  theory, by reducing the chances of ... carry-over following SHM, such a pathway could aid diversity generation
  and maintenance ... by allowing new somatic variants to be screened during each LZ selection stage for their
  ability to still bind antigen (as opposed to screening for an increase in antigen binding)" (lines 190 to 202).
  The text's own words are "In theory" and "could". Law: the test of each round is absolute, not relative to the
  last result. Sizes: none.
- In the kit: the selector of a round sees the variant and the check and nothing of what the variant's parent
  scored. The record has this as the destroyed record of group 3, point 3.
- Law carried [mine]: with the old result wiped, a variant that has lost what its parent had fails at once,
  whatever the parent passed; with it kept, a pass can be inherited for a round. The round asks "does it pass",
  not "is it better than before".
- Condition carried: a choice the kit can make. It gives up the comparison with the parent, which S6a-19's
  graded reward does not need (that uses the present score).
- Size carried: none.
- Group: 3 (point 3).
- Competes with, depends on: a judge that compares a variant with its earlier version (the tournament of the
  record's A1).
- Opened: `ora-germinal-centre-A` lines 24 to 205.

### S6a-22. Few tries inside a fixed lifetime are what makes a test select
- From: `FIELD-GENETICS.md` B10 item 1 (the clock; the landscape), items 5 and 6, items 10 and 11 (A1-092, A1-094,
  A1-098, A1-099, A1-103); `arxiv-qbio-0611046-gc-selection` lines 239 to 256, 430 to 461, 621 to 682.
- In the field (the simulation) [opened]: a testing cell dies after 10 hours unless rescued; each try at binding
  succeeds with a chance "proportional to the antibody-antigen affinity"; a cell that fails waits before its next
  try (lines 239 to 250). Law: "Any mechanism that limits the total number of encounters will lower the
  probability of a successful interaction within a CC lifetime and will favour higher affinity clones because they
  have a higher chance of binding successfully in an early attempt" (lines 433 to 435). Sizes: with a wait of 6
  minutes "the total number of encounters is considerable"; "a refractory time as low as 0.5 hours is sufficient
  to induce affinity maturation of extent similar to that with site competition but for a wide range of" site
  numbers; "A refractory time of 4 hours leads to rather efficient affinity maturation (60-70% of all output
  cells are of high affinity)" (lines 439 to 445). Making every try harder is the weaker lever: "such a general
  reduction in the binding probability also strongly reduces the selection probability for high affinity clones.
  These are little affected by a reduction in the number of encounters since they will bind with high probability
  on their first or second trial" (lines 452 to 455); the two together bring the needed wait to "15-30 minutes"
  (lines 680 to 682). Condition: death as the default inside a fixed time; a chance per try that rises with
  quality; a smooth fall of quality with distance from the best, "The only critical assumption" (lines 656 to
  665); founders that bind with chance 0.04 [account] and a best that binds with chance 1 (lines 472 to 473).
  Limits: two dimensions, so no "quantitative comparison" with measurement (lines 642 to 643); a wait of 4 hours
  "appears to be unlikely" in the body (line 680).
- In the kit: a place gets few tries at its check inside a fixed time and is then discarded. The record has the
  rule and a formula for it in group 3, point 4.
- Law carried [mine; the older account's statement of the paper's argument]: a candidate whose chance per try is p
  survives n tries with chance 1 − (1 − p)^n. The field's sizes give n: about 100 tries at a 6-minute wait in 10
  hours, 20 at half an hour, 5 at two hours, 2 to 3 at four hours. For the model's founders (0.04), a middling
  candidate (0.3, the model's line for "high affinity") and the best (1), survival is 0.98, 1.00 and 1 at 100
  tries; 0.56, 1.00 and 1 at 20; 0.18, 0.83 and 1 at 5; 0.08 to 0.12, 0.51 to 0.66 and 1 at 2 to 3. The best is
  favoured over the founders 1.02 times at 100 tries, 1.8 times at 20, 5.4 times at 5 and 9 to 13 times at 2 to 3.
  In the kit's quantities p is the pass share per try of an attempt (the record's a and b, for attempts made on a
  right and on a wrong understanding) and n the tries allowed. How many tries can be afforded follows from how
  far apart a and b lie: at the field's 25 to 1 selection lasts to about 20 tries; at the record's illustration
  (0.8 against 0.2) the ratio is 4 at one try, 2.7 at two and 1.5 at five.
- Condition carried: a clock on every attempt with discard as the default: a choice. A pass share that rises with
  rightness: Q8 counted by tries, not known. The smooth landscape (near variants of a good one are good) is the
  model's critical assumption and is not known for code.
- Size carried: 2 to 3 tries for the strong effect and about 20 for the weak one, at a gap of 25 to 1. For the kit
  the gap is the first thing to measure (list (e)).
- Group: 3 (point 4).
- Competes with, depends on: back to its worker for a computed number of passes (the record's section 5, row 4);
  S6a-36 (a counted number of marks before discard); S6a-34 (a forced undoing and another chance).
- Opened: `arxiv-qbio-0611046-gc-selection` lines 220 to 268, 386 to 607, 621 to 682.

### S6a-23. A scarce second judge that takes the best of those present, with a deadline
- From: `FIELD-GENETICS.md` B10 items 7 and 8 (A1-100, A1-101); `arxiv-qbio-0611046-gc-selection` lines 566 to
  607.
- In the field (the simulation) [opened]: after passing the first test a cell must also get a helper's signal.
  "While T cells can bind to several B cells simultaneously, they can only polarize to one ..., which we assume to
  be the CC that has previously bound antigen with highest affinity"; the signal must be held "for a minimum time"
  (2 hours), and a cell bound for longer than a second time (2.1 hours) without it dies (lines 569 to 575, 592 to
  593). Law: selection is "only slightly enhanced ... if 5-10% of all GC cells are antigen-specific T cells"; it
  "is strongest (60-70% of all output cells are of high affinity) when only about 0.5-1% of all GC cells ... can
  rescue a given antigen presenting CC" (lines 576 to 584). The deadline: "a small increase ... from 2.1 to 4
  hours already reduces affinity maturation to a level comparable to site competition" (lines 601 to 603). It is
  "robust to large variations in antigen availability ... since the simulations were performed in a regime where
  antigen acquisition and interactions with FDCs are uncompetitive" (lines 587 to 589); with a longer wait after a
  failed first test it is "more robust against changes in the T cell density" (lines 605 to 607). The older
  account adds the measurement the model agrees with, that a 400-fold lower amount of target does not stop the
  improvement, and that there was then no direct evidence for the mechanism [account; lines 697 to 739 not
  opened]; the review of S6a-19, ten years later, describes competition "for access to T cell help" (its line
  128) [opened].
- In the kit: a second judge behind the first check, with room for one candidate at a time, that takes the best
  among those waiting and lets the rest lapse at a deadline.
- Law carried [mine]: three settings carry with their sizes. Scarcity: one judge per 100 to 200 members of the
  pool selects strongly; one per 10 to 20 hardly at all. A deadline barely above the time the judge needs: 2.1
  hours against 2, a margin of 5 %; at twice the judge's time the effect is gone. And the judge compares only
  those present together, so candidates have to arrive in batches. In the kit's quantities: J judge slots against
  C candidates waiting, and a limit on the wait as a multiple of one judgment's time. With the record's 2 to 9
  variants a place, a judge for one place has too few before it to be scarce; the field's ratio is reached only by
  a judge shared across many places.
- Condition carried: a judge able to rank what is before it: of a model judge the record notes that it repeats
  its own choice in 88 % of comparisons (its group 3). Access to the first check is not what is competed for: met
  where checks are run by programs with slots to spare.
- Size carried: 0.5 to 1 % against 5 to 10 %; 2.1 hours against 2 and against 4; 60 to 70 % good output in the
  model.
- Group: 3 (touches 4; the record's section 5, row 1).
- Competes with, depends on: the first that passes is kept; a tournament of all (the record's A1); S6a-22.
- Opened: `arxiv-qbio-0611046-gc-selection` lines 386 to 607; `ora-germinal-centre-A` lines 24 to 205.

### S6a-28. Looks multiply only with a driven, one-way step between them
- From: `FIELD-GENETICS.md` B5 items 1 and 4, B11 items 1 and 2 (A1-044, A1-047, A1-104, A1-105);
  `ACC-O5-genetics.md` O5-15, O5-16; X-008 lines 30 to 44, 111 to 119, 409 to 604;
  `arxiv-2111.01189-proofreading-energy-error` lines 64 to 116, 207 to 210.
- In the field: copying "could achieve unexpected fidelity by inserting a strongly irreversible step in the
  process" (X-008 lines 31 to 33), in agreement with the principle "that any logically irreversible manipulation
  of information must be accompanied by a corresponding entropy increase" (lines 34 to 37); such processes "take
  place far from thermodynamical equilibrium" (lines 43 to 44) [opened]. The scheme: the worker binds a candidate;
  at the stages between, it "can dissociate from the substrate by means of the proofreading pathway. This is more
  likely to happen if the substrate is the wrong one"; otherwise the last step completes and frees the worker
  (lines 111 to 119) [opened]. Laws: at balance the share of wrong product is exp(−Δ), Δ the difference in
  binding; "an error rate as low as" exp(−2Δ) "can be achieved within a nonequilibrium environment" (second text,
  lines 207 to 210) [opened]; the right item differs by "having more residence time" (lines 103 to 105) [opened],
  "through unbinding rather than binding" [account]. With one driven cycle "the minimum achievable error rate
  equals the square of that obtained by the" plain scheme (X-008 lines 492 to 494); with N driven cycles in a
  ladder, "ξmin ∼ e^−(N+1)γ" where the items differ in binding, and "ξmin ∼ e^−Nδ" where they differ in speed, in
  which case the network "needs at least two cycles" to beat the plain scheme (lines 541 to 548); "when the number
  of cycles increases, both the mean step time and the dissipation per step increase, for equal values of the
  discrimination constants and error rate ... the efficiency ... accordingly decreases" (lines 541 to 545); and "the
  minimum error rate is always achieved in the vanishing catalysis rate limit ... both the mean step time and the
  dissipation diverge approaching the minimum error rate" (lines 506 to 509) [account]. Sizes: at Δ = 3 the two
  limits are about 0.05 and 0.0025 [the account's arithmetic, checked]; in the figures the ladder's efficiency
  runs from 0 to 0.25 and the plain scheme's from 0.80 to 1 (X-008 lines 374 to 407, 563 to 604) [account].
  Condition: fuel held away from balance; leaving rates that differ; driven and final steps that are nearly
  one-way; equal forces for right and wrong.
- In the kit: n looks at a place in a row, each able to throw the product out, with a reset between them. The
  record sizes n as ln(e/e0)/ln(m) (group 3, point 2).
- Law carried [mine]: exp(−Δ) becomes m, the share one look misses; N + 1 looks give m^(N+1) only if between two
  looks there is a step that cannot run backwards (the second look is not fed by what let the product through the
  first) and each look acts by throwing out, not by a harder entry. The field adds two things to the record's
  count. (a) m^n is a floor reached only as the speed goes to nothing: at any real pace the error lies above it,
  and time and spend per accepted item rise without bound toward it. (b) every further look costs time and spend
  for all items, the right ones too, and lowers the share of the spend that ends in the product. No counterpart:
  fuel as a physical quantity; the nearest is the tokens of a look whose product is thrown out.
- Condition carried: a one-way step between looks: a choice (a failed product is discarded and made again, not
  mended in the same window: the record's group 3, point 3). Looks that act by rejecting: holds. Equal power of
  each look: not known (Q10).
- Size carried: m = 0.1 gives 0.1, 0.01 and 0.001 for one, two and three looks, as floors. The distance above the
  floor at a given pace cannot be computed for the kit; it would be read from faults found later against the time
  allowed per look.
- Group: 3 (point 2).
- Competes with, depends on: S6a-14 (looks that fall at random); S6a-29; S6a-30; list (d), row 8.
- Opened: X-008 lines 28 to 156; the second text, lines 96 to 117 and 200 to 300; the ladder and the squared
  error by the account only.

### S6a-29. The basin: driven too hard, the first look is skipped and the fuel buys nothing
- From: `FIELD-GENETICS.md` B11 items 3 to 7 and 10 (A1-106, A1-107, A1-108, A1-109, A1-110, A1-111);
  `arxiv-2111.01189-proofreading-energy-error` lines 233 to 299, 398 to 567, 596 to 624.
- In the field (one small network; every figure is of that model) [opened]: the error depends on how fast the
  driven step (k+2) is against the first leaving step (k−1). Leaving much faster: the value at balance. The two
  comparable and the cycle driven: "an abrupt fall in the error" to its floor, and a plateau (lines 290 to 293).
  The driven step much faster: "although the system is far from equilibrium, we do not obtain any improvement over
  the error rate near equilibrium" (lines 279 to 281). Against the drive the error is a basin (lines 252, 295).
  "error rate is not constant under the nonequilibrium condition but strongly depends on the relative strength
  between rate constants k−1 and k+2" (lines 267 to 270). The control is a concentration: the driven step's rate
  holds the fuel's concentration, so "we can also modify the error rate curve ... by controlling the
  concentration" (lines 274 to 278). Cost: on the way down "dissipation becomes nonzero and increases
  monotonically" (lines 441 to 443); it "is infinitesimally small till the minimum error is reached", then "a
  sharp and finite increase" (lines 545 to 550); driven further, "A simultaneous increase in both error and
  dissipation ... hints at the lack of trade-off" (lines 460 to 471); "the error value does not exclusively
  determine the dissipation" (lines 558 to 560). The best point: "optimal error rate for small and finite chemical
  work. The chemical work diverges rapidly for the strongly driven nonequilibrium regime having lower accuracy"
  (lines 521 to 524). A larger difference: the low error holds "for a much wider parameter space" of fuel (lines
  547 to 548) and the spend at the least error is greater (lines 553 to 555); a summary figure (mean spend times
  the relative spread of the error over the whole range of fuel) "decreases to a minimum value for" Δ = 9 "after
  having almost equal magnitude for" 3 and 6, and for 12 "is even higher than the value corresponding to" 3
  (lines 601 to 605); the gain per unit of Δ bends from exp(−2Δ) toward exp(−Δ) [account, B11 item 7]. Sizes of
  the model: binding 5, first leaving 50, product step 1, the two reverse steps 10^-3, Δ = 3, fuel from 10^-6 to
  10^6 (lines 222 to 227, 252 to 259). Limits: one driven step cannot go below exp(−2Δ); a deterministic steady
  state with two items.
- In the kit: the pace at which a worker moves on and builds on its own output, against the pace at which the
  first look can throw that output out. The record has this as group 3, point 5, and section 5, row 5.
- Law carried [mine]: let g be the rate of going on (one over the time before the next write builds on a product)
  and r the rate of the first look (one over the time it takes to reject). g far below r and no one-way step:
  one look's worth, m. g comparable to r with a one-way step: the floor m² and a plateau. g far above r: m again,
  at full spend. The control is a rate the dispatcher sets (how soon the next start is released), not a change of
  structure. The spend: almost nothing extra until the floor is reached, a sharp rise at the floor, and past the
  plateau more spend for a worse result. A look that misses less widens the range of pace over which the floor
  holds; and past a point a still sharper look costs more over the whole range than it returns (the model's best
  at 9 among 3, 6, 9 and 12).
- Condition carried: a one-way step, and a look that acts by rejecting, as in S6a-28. The width of the plateau in
  the kit depends on the spread of the look's time, which is not known.
- Size carried: none as a number: the model's rates are in its own units. The order carries: the first look's
  rate may not lie far below the rate of going on. To be measured: the look's time against the time to the next
  dependent write, per kind of place.
- Group: 3 (point 5; the record's section 5, row 5).
- Competes with, depends on: the next round started before this one ends (the record's E15; v2's D95); S6a-8
  (release at once).
- Opened: the second text, lines 200 to 300, 398 to 567 and 596 to 625.

### S6a-30. Which ways of telling right from wrong add up, and which do not
- From: `FIELD-GENETICS.md` B5 items 2, 3 and 5 (A1-045, A1-046, A1-048); `ACC-O5-genetics.md` O5-11, O5-14,
  O5-17, O5-18; X-008 lines 49 to 70, 148 to 192, 282 to 372, 551 to 722.
- In the field: two ways of telling. By binding: it "becomes more precise when the reaction takes place closer to
  equilibrium". By speed: it "becomes more precise when the reaction takes place faster" (X-008 lines 62 to 66)
  [opened]. One network "can work in several regimes, switching from one to another by just changing the distance
  from equilibrium" (lines 54 to 57) [opened]. The difference lies in the rates and not in the layout, "the
  network topology does not discriminate" (lines 174 to 178), and the last step does not tell the two apart
  (lines 188 to 192) [account]. Laws: in the plain scheme of one check the least error is 1/(e^max{δ,γ} + 1),
  about e^(−max{δ,γ}), γ the difference by binding and δ by speed (line 356; the fraction is flattened in the
  copy, and its two limits at lines 345 to 354 fix the reading); "there is no way of enhancing the discriminatory
  power of the model by combining the discrimination factors" (lines 357 to 359) [opened]. Where binding leads,
  the least error is at vanishing speed: "the mean step time diverges, the dissipation vanishes and the efficiency
  reaches unity" (lines 346 to 348); where speed leads, "the faster the process, the more discriminating it
  becomes, but this is accompanied by a larger dissipation" (lines 351 to 354) [opened]. "In the simple MM scheme,
  all the dissipated energy is spent to drive the process faster and not to proofread the outcome" (lines 367 to
  368) [opened]. With a proofreading exit: "ξmin ≃ e^−(max{γ,δ}+γ+δp)" (line 497); "although the discrimination
  factors of the first reaction pathway do not mix ..., those of the proofreading reaction do" (lines 499 to 501)
  [account]. An error that weakens the next step: if after a wrong product the worker tells apart less well (γw
  below γr), "ξmin ≃ ((1 + e^γw)/e^γw) e^(−γr)" (lines 631 to 641), and "the reduction of the network
  discriminatory power is small" (Figure 9) [account]. The conclusion: three demands at once (error under a
  threshold, duration, energy), and "a regime ... in which the introduction of a kinetic discrimination step
  improves both the speed and the efficiency of the process for a given discrimination rate" (lines 695 to 711)
  [account]. Sizes [mine, from the formulas]: γ = 3 gives 0.047; δ = 6 gives 0.0025; γ = 3, δ = 6 and δp = 6 give
  e^−15, about 3 in 10 million; γw = 2 against γr = 5 raises the floor about 1.13 times. Condition: two
  candidates; the standard models assume that "there is no correlation between successive steps. This is not
  always the case" (lines 148 to 154) [opened]; the mixed case of the last model is not solved (lines 625 to 628)
  [account].
- In the kit: what one look uses to tell right from wrong, and whether two criteria in one look count twice.
- Law carried [mine]: (a) two criteria applied at one exit count as the stronger alone and not as the product: a
  look's miss share is the smaller of the two, min(m1, m2). They multiply only when the second is applied at an
  exit of its own behind a one-way step (S6a-28). This sharpens the record's group 3, point 3: in the field the
  condition is the separate exit, not that the kind of fault is another. (b) The two ways answer to pace in
  opposite directions: telling by a difference that needs time to show (a thorough check) is best slow; telling
  by speed (right work gets through sooner) is best fast and costs more. S6a-22's limit on tries is telling by
  speed [my reading; no text joins the two]. (c) An error that lowers the power of the next check raises the floor
  by the factor (1 + e^−γw): small as long as the weakened check still tells well. (d) A spend that only makes the
  work go faster buys no accuracy in a scheme with one exit.
- Condition carried: (a) holds in the field for two physical ways acting on one step; whether two written
  criteria given to one model in one look behave so is not known and is cheap to try (list (e), item 7). (c) needs
  the weakened check to keep some power; in code a wrong shared helper can take the checks of later places to
  nothing, which lies outside the model.
- Size carried: the figures above are the model's. For the kit: none before Q10.
- Group: 3 (point 3).
- Competes with, depends on: one look with a long list of criteria against several looks with one each; S6a-22.
- Opened: X-008 lines 28 to 156 and 313 to 372; the rest by the account only.

### S6b-28. The law of the layers: a sum over causes, each cause multiplied only by the layers that are independent of it
- From: FIELD-CHEMISTRY: A2-033, A2-036, A2-039, A2-040 (K5 items 1, 2, 4 and 5; pfd lines 29 to 31, 127 to 146),
  A3-007, A3-008, A3-009, A3-010, A3-011, A3-012, A3-013, A3-014, A3-021 (K13 items 1 to 3 and 6; report lines 778 to
  801, 3137 to 3420, 3422 to 3521, 3792 to 3819); ACC-O6: O6-28, O6-29 (pfd lines 269 to 337, 338 to 522).
- In the field: the method: the risk from the process with its ordinary control; the tolerable risk; their ratio
  is the reduction needed; the reduction of the other layers is taken out; what remains is asked of the
  instrumented function (pfd 131 to 138). Law: "Likelihood = CM1xCM2xCM3xCM4x{(IE1xIPL1xIPL2)+(IE2xIPL1xIPL2)+
  (IE3xIPL2)}" (report 3387): the third cause is the failure of the gauge itself, so the layer built on that
  gauge is left out of its term. A layer is "a device, system or action that is capable of preventing a scenario
  from proceeding to its undesired consequence, independent of the initiating event or the action of any other
  layer ... The effectiveness and independence of an IPL must be auditable" (3494 to 3497). The requirement on a
  further layer: "(Intermediate Event Likelihood)/(Mitigated Event Likelihood) gives the required RRF", after all
  causes are summed, "So far no credit" being taken for it (pfd 327 to 334). Sizes, the worked tank: causes 52
  x 0.01 x 0.1 = 0.052 a year (a wrong calculation missed by cross-checks), (52 x 2) x 0.001 x 0.5 x 0.1 = 0.0052
  (a wrong line-up), 0.0006 (the gauge, from a failure-modes study) (report 3254 to 3310); layer 1, the gauge's
  alarm and the operator, 0.1, a second alarm on the same gauge adding nothing since "there is a common mode of
  failure for them" (3320 to 3331); layer 2, an independent switch tested every six months at 0.007 with an
  operator at 0.01, "((1-0.007)*0.01)+0.007 = 0.017" (3333 to 3347); modifiers 0.4, 0.3, 0.05, 0.8 (3355 to
  3381); result "5.1 E-07 or 1 in 2 million years" (3389) against a criterion of 1 in a million. A second case
  with an automatic valve gives "2.3 E-07" (3816); its table's columns are shifted, and the result is reproduced
  with 0.005 for layer 2 on all three causes and 0.6 for the first modifier [mine, as the old account found]. The
  method "uses order of magnitude assumptions" (3425 to 3427); near the criterion "a more rigorous assessment may
  be required" (3382 to 3385); the example "does not present a model solution" (797 to 798). The criterion is
  for one person's risk from a whole undertaking: "a risk from a single accident scenario ... would only be
  broadly acceptable if it were the only possible cause" (3463 to 3473). Credits: an alarm "up to a RRF of 10" if
  it is "independent of the BPCS", there is "sufficient time for an operator to respond, and an effective action
  to take"; a layer counts from a factor of 10; relief devices "usually qualify for" 100 (pfd 317 to 326). The
  model is one-dimensional: a layer only lowers how often, not how much (128 to 129); what is tolerable is not
  settled by the method (140 to 145); demand rates are hard to know "unless excellent records of all incidents
  are available" (145 to 146). Two further worked analyses (a compressor; a pipeline with three outcomes, required
  factors of 385, 16 and 20) are in ACC-O6; the compressor's text and table differ as printed.
- In the kit: the record computes the looks a place needs from one fault share e0 and one miss share m per look
  (`TRANSFER.md` group 3, points 1 and 2). A rule the kit could follow, from the field's law: faults are split by
  kind of cause, and a look is counted against a kind only if it is independent of that kind's cause.
- Law carried: faults per landed place = sum over kinds k of [share of raw attempts with a fault of kind k x the
  product, over the looks independent of k's cause, of the share of kind k each misses]. The requirement on a
  look still to be added = that sum / the share the job allows per place (eps/N). A test the writer wrote under
  a wrong reading of the request is built on the failed gauge: it is left out of that kind's term. For
  illustration [mine]: kinds per attempt 0.10 (a wrong reading), 0.08 (a slip), 0.02 (wrong at a border); the
  writer's own test misses 0.1 of slips and all of the other two; an independent look misses 0.3 of each; the
  whole check misses 0.2 of border faults and 0.5 of the rest. Sum = 0.10 x 0.3 x 0.5 + 0.08 x 0.1 x 0.3 x 0.5 +
  0.02 x 0.3 x 0.2 = 0.015 + 0.0012 + 0.0012 = 0.0174. For 100 places and 5 % of jobs allowed back with a fault the
  place's share is 0.0005: a further factor of 35 is needed, and 86 % of the sum is the kind with the
  fewest independent looks. The modifiers have a counterpart: what stands between a landed fault and harm (found
  by the owner before use; undone at no cost).
- Condition carried: independence that can be audited (S6b-31). Shares per kind: not measured (Q8, Q10, split by
  kind). The field's own caution carries: orders of magnitude, not figures.
- Size carried: the field's 5.1 in 10 million. For the kit nothing before Q8 and Q10 by kind.
- Group: 3 (points 1 to 3).
- Competes with, depends on: sharpens the record's count n = ln(e/e0)/ln(m), which treats all faults as one
  kind and every look as independent of every cause; depends on S6b-29, S6b-30, S6b-31.
- Opened: pfd 80 to 146, 254 to 337, 355 to 372; report 778 to 801, 3113 to 3125, 3252 to 3389, 3422 to 3430, 3461 to
  3481, 3493 to 3556, 3792 to 3819.

### S6b-29. A layer is worth what its testing makes it: failure on demand from failure rate and test interval; one function, two worths
- From: FIELD-CHEMISTRY: A2-034, A2-035, A2-037, A2-038 (K5 items 2 and 3; pfd lines 83 to 125, 152 to 170), A3-020
  (K13 item 6; report lines 457 to 461, 826 to 837, 1125 to 1139), A3-076, A3-080 (K5 added, items 1 and 5; comah
  lines 139 to 157, 286 to 307, 666 to 685, 705 to 709); ACC-O6: O6-22 (pfd lines 164 to 174).
- In the field: for a function called on rarely the accident rate is the demand frequency times the probability
  it fails on demand; for one in frequent or continuous use it is its failure rate (pfd 85 to 92). "PFD =
  lambda T/2", T the proof-test interval, "provided the function can be proof-tested at a frequency that is
  greater than the demand rate"; "the test frequency, 1/T, should be at least 2 and preferably [at least] 5 times
  the demand frequency" (93 to 100). The two modes divide "at one demand per year", with test intervals of 3 to 6
  months "the shortest feasible" (106 to 109). Worked: a function with a mean time to failure of 50 years guards
  a hazard every two weeks, level 1; "The high demands effectively proof-test the function against the low
  demand rate hazard", once in ten years: "PFD = 0.04/(2 x 50) = 4 x 10^-4; SIL3"; "So what is the SIL achieved by
  the function? Clearly it is not unique" (110 to 119). Levels on demand: 1, between 1 in 10 and 1 in 100; 2, to
  1 in 1,000; 3, to 1 in 10,000; 4, to 1 in 100,000 (154 to 159, the signs of the exponents lost and read from
  the column of factors); in continuous use, per hour, level 1 10^-6 to 10^-5 down to level 4 10^-9 to 10^-8 (166
  to 171, read the same way). Ceilings: 10^-6 on demand and 10^-9 an hour (comah 286 to 289). Dead unseen:
  two-state detectors "may be inactive for long periods and may develop unrevealed faults. Such faults cause the
  system to fail to danger when required" (report 826 to 829); in the incident behind the report the gauge
  showed a level that "remained static" while about 550 cubic metres an hour flowed in (459 to 461). Tests are
  "end to end", their period "determined by calculation" from the failure rate and the failure on demand needed
  (832 to 836). "the integrity of a safety related system is critically dependant upon the detection and
  correction of dangerous failures": with little self-diagnosis, on the proof-test interval; with much, on "the
  frequency of diagnostic checks, and the mean time to repair" (comah 299 to 307), the repair time watched
  against its design figure (705 to 709). Rule of thumb: the interval "an order of magnitude less than the mean
  time between failure of the system and the demand rate" (670 to 672). Tests "at the conditions which would be
  expected at trip" (679).
- In the kit: a check or a look is a function on demand, a demand being a fault of its kind arriving. It has a
  miss share while alive and a rate of going dead unseen (a test that no longer runs, a hook switched off, a
  check that passes everything after a change). A rule the kit could follow: each guard's worth is stated per
  kind of fault, and the planted-fault interval is computed from the rate of real faults of that kind.
- Law carried: miss share = miss share alive + (rate of going dead x interval between proofs)/2 [mine, the
  field's law with the alive part added]. Real catches are proofs: a guard that catches something every few
  minutes proves itself; against a rare kind its worth is only what those frequent catches prove, (rate of going
  dead x interval between catches)/2. The record's 2 to 5 times (group 3, point 6) is confirmed at the source.
  The field's worked case reads over unit for unit with "year" as "job": a guard that goes dead once in 50
  jobs and catches a real fault 25 times a job has 4 in 10,000 against a kind met once in ten jobs [mine].
- Condition carried: proofs more frequent than demands of the rare kind: a choice of the kit. Proofs end to end
  and at the conditions of a real demand (a planted fault of the real kind, through to the landing). The rate
  of going dead: not known.
- Size carried: the levels and the ceilings are the field's, for hardware. The kit's two rates per guard are
  to be counted.
- Group: 3 (point 6).
- Competes with, depends on: competes with treating a check that exists as a check that works; S6b-36 (the
  leading count: was the proof done) reports it.
- Opened: pfd 80 to 125, 150 to 214; report 457 to 461, 826 to 837, 1125 to 1139; comah 139 to 189, 286 to 325, 666 to
  709.

### S6b-30. What may be claimed for each kind of layer before it is measured, and what the claim depends on
- From: FIELD-CHEMISTRY: A3-015, A3-016, A3-017, A3-019 (K13 items 4 to 6; report lines 728 to 732, 757 to 760, 792 to
  801, 3522 to 3790), A3-074, A3-075 (K5 added, item 1; comah lines 139 to 189, 322 to 325, 758 to 787).
- In the field: the ordinary control system "may not be [claimed at] less than 10-5 dangerous failures/hour",
  and its failure, at that rate "or 10-1 failures on demand", is "considered as part of the hazard initiation
  sequence rather than a risk reduction measure" (comah 758 to 761, 784 to 787). An operator on demand: "a figure
  of 10-1 is assumed"; with "exceptional care ... in design of human factors such as alarm management,
  instructions and training, and where such arrangements are monitored and reviewed", "not better than 10-2"
  (172 to 178); an alarm claimed at better than 1 in 10 becomes with its operator a safety system that needs its
  own level (322 to 325). The report's collection: 0.1 "typical" with no basis given; "0.1 where there is a 10
  minute response time, and 0.01 for a 40-minute response time ... 'the longer the time available for action,
  the lower the PFD'"; 0.01 to 0.1 in two guides, "The minimum limit is stated as 0.01"; a routine task 1 in 100
  to 1 in 10,000; from the 1983 handbook, for response to an annunciated alarm, "1 in 10 000 for a single panel
  operator; 1 in 100 000 for two independent panel operators; 6 in 100 000 for two panel operators without
  complete independence" (report 3524 to 3554). "operators must be able to justify each and every claim" (792 to
  794); the claims rest on conditions kept "at all times" [account: Table 3]. "The probability of human error
  increases in proportion to the number of critical actions required" (758 to 759). A system under level 1 may
  still give "a risk reduction of up to a factor of 10" (729 to 730).
- In the kit, as limits on what may be claimed until measured: the writer is on the side of the cause: its own
  test of its own work is not counted as a layer (S6b-28); a look by a model, 1 in 10, and not better than 1 in
  100 where its design is watched and reviewed; a program's check, nothing missed of the kinds it tests and
  everything else (the record has these, `TRANSFER.md` lines 468 to 470). What the report adds, as rules the kit
  could follow: a look's claim is tied to the room it is given (one plain question with time against many at
  once); and every claim is listed with the conditions it rests on.
- Law carried: a second look without complete independence bought a factor of 1.7 (1 in 10,000 to 6 in
  100,000) where full independence bought 10 [mine, from the handbook's figures]: partial dependence removed
  most of the second look's worth. Faults per place rise in proportion to the critical decisions in it: e0 is
  about (decisions) x (fault share per decision), the record's "flat order" (group 7, point 2).
- Condition carried: every figure is for people and hardware. Whether a model's looks stand in the same ratios
  is Q9; nothing read measures it.
- Size carried: the ceilings as limits on claims; no fault rate of the kit.
- Group: 3 (points 2 and 3); touches 7, point 2.
- Competes with, depends on: competes with counting two looks by one model as two layers (`TRANSFER.md` section 5,
  row 10); depends on Q9.
- Opened: comah 139 to 189, 286 to 325, 742 to 787; report 728 to 735, 757 to 760, 778 to 801, 3493 to 3556.

### S6b-31. What makes two layers one: common cause; two kinds of failure with two remedies that do not stand in for each other
- From: FIELD-CHEMISTRY: A3-018 (K13 item 6; report lines 427 to 429, 3348 to 3352), A3-077, A3-078, A3-079, A3-084
  (K5 added, items 2 to 4 and 9; comah lines 158 to 165, 222 to 232, 431 to 497, 742 to 810).
- In the field: "The example does not provide diversity of response as both IPLs are dependent on operators ...
  there may be common-cause failure, such as a major distraction that affects the whole site" (report 3348 to
  3351); "extreme care should be taken when claiming high reliability and diversity, particularly for multiple
  human interventions" (427 to 429). Random hardware failure is met "by hardware reliability, fault tolerance
  (e.g. by redundancy) and fault detection"; systematic and common-mode failure "by a properly managed safety
  lifecycle, independence from common utilities, common management systems and other protective systems, and by
  diversity" (comah 224 to 229). "Diversity of elements is not effective for protection against random hardware
  faults, but is useful in defence against common mode failures" (491 to 493); "redundant (non-diverse), cross
  monitored control processors are extremely vulnerable to common mode failure" (775 to 776). Independence
  covers interfaces "(e.g. for indication, monitoring or shared components)", "shared utilities (e.g. power),
  environment (e.g. accommodation, wiring routes) or management systems (maintenance procedures, personnel)"; for
  each "the method of achieving independence should be defined" (434 to 438); two systems that together give the
  reduction differ in "technology, construction, manufacturer or software" (445 to 449). A protection that must
  act, not only stop, depends on utilities, and "The scope of the protective system therefore includes all
  utilities upon which it depends" (457 to 461); for reactions that release heat "loss of any single utility may
  be a dangerous failure" [account]. The ordinary system must not "place a rate demand in the protective system
  which was not anticipated in its design", is designed "to prevent or verify operator commands which might
  place a demand upon the protective system" (744 to 757), and does not carry a safety function inside a sequence
  it runs (777 to 783).
- In the kit: the record lists the shared things pair by pair (`TRANSFER.md` group 3, point 3). Rules that add
  to it: (i) a look's misses are sorted into chance misses of what it can see, and blind spots it shares with
  every copy of itself; repeating the same look (a vote of two in three) is for the first, another kind of look
  (another model, a program, another statement of the request) for the second, and neither does the other's
  work; (ii) the table of independence has the field's rows: what both are shown, what both read first (the
  prefix), who made both (the model), the reading of the request both were given, the tools and checks both
  call; (iii) a look that must mend, not only reject, depends on its own window and tools, which then count as
  part of it; (iv) the writer's side is kept from raising the demand on the looks beyond what they were sized
  for.
- Law carried: rule (iv) in numbers: at a fixed miss share, faults that pass rise in step with raw faults, so a
  change of writer that doubles e0 doubles what lands. No counterpart: a failure rate per hour.
- Condition carried: independence between looks by one model is not known (Q9).
- Size carried: none in these lines; S6b-30 has the one figure for partial dependence.
- Group: 3 (point 3).
- Competes with, depends on: competes with repeated looks by one model with cross-checking (the field's most
  exposed form); depends on Q9.
- Opened: report 427 to 429, 3252 to 3389; comah 139 to 189, 222 to 232, 431 to 466, 483 to 529, 742 to 787.

### S6b-32. Measure the thing itself, in a form that shows when it is stuck
- From: FIELD-CHEMISTRY: A3-081 (K5 added, item 6; comah lines 498 to 529, 572 to 573, 802 to 806).
- In the field: dangerous failures of sensing are lessened by "measurement which is as direct as possible"; by
  "analogue devices (transmitters) rather than digital (switches)"; by "comparison against the equivalent
  control system PV" (comah 505 to 524). "Diagnostics should be designed to reveal the failure as directly as
  possible": "Agitator torque rather than shaft speed (which will not reveal blade loss)"; "Cooling water flow
  rather than pump stopped" (802 to 806). "Actuators are frequently the most unreliable part of the tripping
  process" (572 to 573). After a proof test, how sensors "are reinstated and how such reinstatement is verified"
  is written down (528 to 529). Exercising a valve in service adds cover but "is not proof testing" [account].
  Sizes: none.
- In the kit, as rules it could follow: a check reads the behaviour of the changed code (a test that ran), not a
  stand-in for it (a worker's statement that it ran, a wrapper's exit code, a file's presence); it gives a graded
  reading (how many passed, which lines were reached) and not only yes or no, since a stuck yes looks like a
  yes; its reading is compared with the worker's own report of the same thing, a difference being a signal; the
  last element, the landing, is proved in service; after a planted fault the guard is put back and that is
  verified.
- Law carried: none numeric; a rule of form.
- Condition carried: a direct measurement exists only where the change has runnable behaviour (the record's
  limit: no check, no selection).
- Size carried: none.
- Group: 3 (touches new: enforcement outside the model).
- Competes with, depends on: competes with a check on the worker's own account of its work; S6b-29 (the proof)
  uses rule five.
- Opened: comah 483 to 529, 570 to 575, 802 to 806.

### S6b-35. Sizing protection for many items: a coarse screen over all, the exact method for the few that screen high
- From: ACC-O6: O6-23, O6-24, O6-25, O6-26, O6-27, O6-30 (pfd lines 175 to 268, 523 to 625).
- In the field: five methods are offered, from a qualitative graph to a quantitative analysis; all "require
  some degree of tailoring" and training "before they can be used successfully" (pfd 175 to 189). The coarse
  one: "It is inevitable that a method with 5 parameters ... each with a range of an order of magnitude, will
  produce a result with a range of 5 orders of magnitude"; it is "calibrated on a conservative basis", and is
  fit "when a number of functions protect against different hazards, which are themselves only a small proportion
  of the overall total hazards, so that it is very likely that under-estimates and over-estimates ... will
  average out when they are aggregated"; functions found at level 2 and above carry capital and running costs and
  are "re-assessed using a more refined method" (539 to 554). It fails for functions that act after the event:
  demands "1 in 1,000 to 10,000 years", "off the scale", outcomes "potentially random" (254 to 265). The exact
  one, with trees, "does not provide an absolute indication of the residual risk"; its precision "may be an
  illusion" [ACC-O6]. Sizes: of 300 functions on a typical platform, none at levels 4 and 3, 1 at level 2
  (0.3 %), 18 at level 1 (6.0 %), 281 with none (93.7 %) (202 to 212, columns shifted, read so that counts and
  shares agree); a requirement of level 3 or 4 "indicates a serious need for redesign" (198 to 214). Rates:
  "approx. 25 functions assessed per day" by graph, "approx. 5" by the layer analysis; under 10 functions, the
  layer analysis alone (610 to 618).
- In the kit: sizing the looks per place over a job of many places. A rule it could follow: every place gets a
  coarse score from a few factors a program reads off the map (its reach, its kind, how new, what a fault there
  holds up); only places that score at two looks or more get the sum of S6b-28; a place that would need three or
  more is taken as a sign that the place itself is to be changed (its size, its margin).
- Law carried: a score of n factors, each an order wide, is n orders wide; its errors cancel only when every
  item is a small share of the whole; so it is set on the safe side and the high scorers are done again.
- Condition carried: many items, each a small share: met for a large job, broken for a job of a handful of
  places and for the spanning piece (the field's after-the-event functions have their counterpart in the whole
  check and the hand-back gate, where the coarse screen is unfit).
- Size carried: the exact method five times dearer per item; in the field's case needed for 1 item in 300, or
  19 in 300 if every rated one is done. For the kit: none.
- Group: 3 (point 2); touches 4 (the funnel) and new: how the kit's sizes are computed.
- Competes with, depends on: competes with one count of looks for all places of a kind; S6b-5 is the same
  two-stage form for a design.
- Opened: pfd 150 to 214, 254 to 337, 537 to 554, 606 to 625.

### S6b-40. Work handed out: the one who hands it out keeps the means to judge what comes back
- From: FIELD-CHEMISTRY: A3-031 (K7 added, item 5; report lines 2084 to 2142).
- In the field: a company that contracts out safety-critical work "should ensure that it remains an
  'intelligent customer'. In other words, it should retain adequate technical competence to judge whether, and
  ensure that, work is done to the required quality and safety" (report 2088 to 2090); it keeps "the capability
  within [its] own organisation to understand and take responsibility" (2092 to 2094). Without it: "procuring
  poor safety advice or wrongly implementing advice received", "not recognising that significant plant
  degradation or safety-critical events are arising" (2103 to 2110). Memory is lost by turnover, by what was not
  recorded, and by what exists and is not known to exist [account]. Sizes: none.
- In the kit: the side that hands work to workers (the dispatcher and whatever judges returns). A rule it could
  follow: no work is handed to a worker whose result nothing on the handing side can judge. The strongest tier's
  work is the case in point: no stronger look exists, so its judge is a program's check or nothing.
- Law carried: none numeric.
- Condition carried: a check exists: the record's standing limit (work whose worth is judgment).
- Size carried: none.
- Group: 3 (touches 8 and 6: the strength cascade of S6b-1 meets the looks of group 3 here).
- Competes with, depends on: competes with routing the hardest places to the strongest tier without a check;
  depends on S6b-28.
- Opened: report 2084 to 2110.

### S6b-45. Protection ahead of the part: a cheap stage at the entrance, a barrier by size, stages that stop where the damage would start, and a sacrifice that runs out
- From: ACC-O1: O1-5, O1-44, O1-46 (catalyst lines 225 to 236, 393 to 396, 2153 to 2164, 2243 to 2297).
- In the field: a "guard bed" or a "graded catalyst bed with inexpensive, low-activity [catalyst] at the top
  (bed entrance) and expensive, high-activity catalyst at the bottom" (catalyst 2256 to 2258). It works because
  the poison is taken up at the entrance of a bed and in the outer shell of a particle [account]; a regime can
  be chosen that limits "deposits to the outer shell ... while the main reaction occurs uninterrupted on the
  interior" (2266 to 2268). By process design: a sensitive catalyst is run only "to a moderately high
  conversion", and the rest is done "in a second stage to above 95% conversion" on one "not sensitive to" what
  the first stage makes, in place of "costly ... separation" and recycle (2277 to 2282); or the damaging product
  is held down in each stage "by limiting conversion" with removal between stages [account]. A coating whose
  pores give "access ... of relatively small" molecules "while preventing access of larger molecules" (2287 to
  2290). Traps "act as sacrificial stoichiometric reactants ... they are necessarily temporary agents if the
  poison remains in the feed" (2294 to 2297). Poisoned parts are hard or impossible to restore, so removal from
  the feed comes first [account].
- In the kit, as rules it could follow: (i) stages in order of cost and of what spoils them: programs' checks
  and a weak tier at the entrance take what would waste the strong tier (the record's order of looks); (ii) a
  worker's pass is run only as far as it is efficient (S6b-12), and what is left is finished by a stage that is
  not disturbed by what the first left behind; (iii) a program gives a request the place and its margins and
  keeps the large text out (the record's opening rule, group 9 (a)); (iv) a filter of finite capacity (a list of
  known bad patterns) is counted as temporary while the source goes on.
- Law carried: none numeric. Rule (ii) is S6b-6's interstage removal reached from another text.
- Condition carried: a cheap stage that does take the damage: for a model's window, whether early wrong text
  spoils later work is not measured.
- Size carried: the field's second stage to above 95 %. For the kit: none.
- Group: 3 (point 2, the order of looks); touches 6 (the tiers) and the new group above.
- Competes with, depends on: competes with one strong look over everything; S6b-2 (iv) says when a weak first
  stage lowers the strong tier's shortfall.
- Opened: catalyst 192 to 236, 2256 to 2297.

### S6b-46. The cause before the remedy; a fault covered and not removed comes back
- From: ACC-O1: O1-42, O1-52, O1-60 (catalyst lines 1813 to 1901, 2661 to 2702, 3159 to 3220).
- In the field [account throughout; these lines were not opened]: prevention is matched to the mechanism, each
  cause with the lever that acts on it. In one case studied on catalysts from pilot plants under industrial
  conditions, "contrary to prior hypotheses" neither of the two assumed mechanisms was significant; two others
  were, about equally, and "both ... could be largely reversed" by one treatment, which "recovers ~95% of the
  fresh catalyst activity"; the authors: "the power of careful evaluation of the root causes". A poison treated
  in the usual atmosphere is "rapidly buried" under a new layer and returns to the surface at the next step;
  under another condition it leaves: which happens is a race between two rates. Opened: some deposits "cannot be
  removed without further deactivating or destroying the catalyst" (catalyst 2389 to 2390).
- In the kit: a place or a worker that fails. Rules it could follow: the remedy (a further try, a discard, a
  stronger tier, a change of the place) is chosen from the cause found in the run's own record, not from the
  cause supposed; a mend made in the same window leaves the wrong text in it, to re-enter later requests: that
  is the buried branch, and discard with a fresh start (`TRANSFER.md` group 3, points 3 and 4) the removed one.
- Law carried: the race of two rates decides between removal and burial. In the kit's terms, whether a
  corrected statement or the earlier wrong one governs the next request: not measured.
- Condition carried: evidence from the real run. The field's case needed pilot plants and instruments; the
  kit's counterpart is a log that keeps every request.
- Size carried: none for the kit.
- Group: 3 (points 3 and 4); touches 7, point 6.
- Competes with, depends on: competes with a fixed number of further tries for every failure (`TRANSFER.md`
  section 5, row 4).
- Opened: catalyst 2378 to 2396.

### S7-16. Errors that go together: what a redrawn cut removes and what it cannot
- From: `ACC-P16`: P16-1, P16-7, P16-8, P16-10, P16-11, P16-13, P16-14, P16-15, P16-16, P16-17.
- In the field (all [account]; Barnes 2026): "tree-code force errors are not statistically independent": the
  errors of the cells acting on one body go together, and so do those of neighbouring bodies, which "interact
  with similar sets of cells" (P16-7). A body's error is a walk "dominated by [its] largest steps"; the rule
  bounds each cell's relative error and "there is no corresponding bound on the absolute error". The net force on
  a whole system, which in truth is nothing, is "roughly an order of magnitude greater than [its] uncorrelated
  counterpart" sqrt(N) m da (P16-10); the net torque likewise for flattened systems (P16-11). Accuracy depends on
  where the system sits in the tree, with "sweet spots" and sweet orientations (P16-8). **The remedy:** the
  root's orientation, scale and offset drawn anew at random at every step. **Law:** "the error for a given
  particle may be split into two parts: a random part which depends on the tree CS, and a systematic part which
  is independent of the tree CS. Averaging suppresses the random part by a factor of Navg^(-1/2), but has no
  effect on the systematic part" (P16-13). **Sizes:** over 256 trees the errors are "about an order of magnitude
  smaller" for spheres and only 2 to 2.5 times for a disc and a group; "If systematic errors are comparable to
  random ones then tree averaging will provide limited benefits". **Condition:** it "depends critically on
  randomizing R, S, and T, with no correlation between timesteps. Holding these quantities fixed provides no
  benefit; it simply replaces one preferred CS with another" (P16-1). **Law of cost:** "CPU time is proportional
  to the number of averages, so errors scale like tcpu^(-1/2) at best. In contrast, changing theta yields errors
  which scale roughly as tcpu^(-1.4)", so it is "an inefficient way to improve force calculations for static
  systems" and offers "no advantages for a single force calculation; rather, the advantages accrue over multiple
  force calculations" (P16-15). In a run with one random tree a step the error of each step is no smaller and the
  energy is kept "by an order of magnitude" better, because the errors "decorrelate ... from one time-step to the
  next"; angular momentum to one part in 10^4 against 0.1 % (P16-16; preliminary, eight models). What stays:
  systems without symmetry keep a net force however many trees are averaged, since a cell's pull on a body and
  the body's on the cell are not equal (P16-14). "a general strategy in numerical calculation: don't reuse a
  single approximation if alternatives exist" (P16-17).
- In the kit: Q9 (how alike attempts fail) given a cause and a split: misses that come from the cut and the
  summaries a worker was given are shared by every worker given the same ones.
- Law carried: looks or variants made over cuts drawn independently lower the part of an additive error that
  belongs to the cut as M^(-1/2); the part common to any cut of the kind (what no summary of that thickness
  holds) stays. For looks that pass or fail, group 3's law of multiplying misses holds for the cut's part only.
  Cost: a repeat costs a whole attempt for a square-root gain, and a wider opening buys error as cost^(-1.4):
  the field's order is opening first, repeats after.
- Condition carried: draws that do not go together between repeats. The kit can draw another grouping of files
  into areas, another order, another offset; a prefix used again gives none of this. Over many jobs on one
  codebase the field's running case applies: a fixed cut repeats its misses job after job at the same places,
  and a cut drawn anew for each job spreads them; the gain there is in what builds up in the codebase and not in
  one job. Not known: the share of misses that belongs to the cut.
- Size carried: the field's: tenfold where the random part rules, 2 to 2.5 where it does not. In the kit: the
  split is a measurement: the misses of M attempts over one cut against M attempts over M cuts (list e, 7).
- Group: 3 and 4 (Q9).
- Competes with, depends on: a cut per variant is a prefix per variant, a write to the cache each time, against
  group 6's point 1 (a) and S7-6 (list d, 2). Competes with S7-9 and S7-4 for where accuracy is bought (list d,
  3).
- Opened: account only.

### S8a-25. A count carried on the thing itself and used up by copying
- From: `ACC-P18`: P18-27 (lines 604 to 651).
- In the field: copying runs one way, and the last short piece of one strand cannot be started, so "a small amount
  of DNA is lost each time the cell divides". The ends carry repeats that take the loss: "a small section of
  telomeric sequences is lost ..., thereby protecting genetic information". When they are "critically short" the
  cell stops dividing or is removed: this sets "the maximum number of times a cell can divide". An enzyme restores
  the ends in cells that divide regularly; a second way trades length between copies, so "one set of daughter cells
  will have shorter telomeres, and the other set will have longer"; restoring without bound goes with unchecked
  division. **Law**, in words only: a fixed loss at each copy against a finite store, ending at a limit. Sizes: the
  short pieces are "about 100-200 nucleotides"; the ends hold "300-8000 repeats" of six letters [account]. The text
  gives the store's size and not the loss per division, so no number of divisions is stated or computed here.
- In the kit: a count carried on a place or a proposal, taken down by one at each remake or copy and inherited by
  what is made from it. As a rule: at zero the line stops (held or discarded), and the count is restored only for
  named lines.
- Law carried: left = store - copies x loss; stop at zero [mine: the field's words as a formula]. What it adds to
  the record's group 3, point 4 (one or two tries, then discard) is where the count sits: on the item, travelling
  with it between workers (the record's group 8), not in the worker or the dispatcher. No counterpart: a store
  made of expendable material that takes the loss in place of the content.
- Condition carried: a loss that is the same at every copy: a choice. A restoring step limited to named lines: a
  choice.
- Size carried: none; the record's figures for tries come from other fields.
- Group: 3 (touches 7 and 8).
- Competes with, depends on: the record's group 3, point 4 and group 7, point 6 (a best number of passes); S8a-15.
- Opened: account only.

---

### S8b-2. Valid codes stand apart: an error is removed only while it is under half the spacing
- From: A10-020 (GC-B; supplement sections 7 and 11), A10-021 (GC-C; sections 1 and 9.2).
- In the field: the used range traces separate lines through the cube of phases. **Law:** "the minimum distance
  separating the coding lines in the phase hypercube, scales with N as" the square root of N (lines 814 to 818)
  [opened]; an error is corrected up to half that distance; past it "subsequent readouts are almost always wrong
  because the total error amplitude has exceeded dmin/2" (lines 1279 to 1280) [opened]. That the lines are well
  spaced is assumed, not derived [account]. **Repeated use:** pixel values put through "20 iterations of noise
  addition, with each iteration followed by decoding": with the single-peaked code "badly degraded", with the grid
  code "close to the original"; "the importance of near-exact error removal for iterative or recursive noisy
  computation" (lines 70 to 79) [opened]. Sizes of that case: range 256, 18 periods of 10 to 78 units, 50 neurons a
  network, phase-noise SD 0.1 [account].
- In the kit: a state that passes through many hands (a place going round the redo loop, a record read and written
  by a chain of workers, a summary made from summaries) against the set of states that satisfy every constraint a
  program can compute (it builds, the types agree, the place's tests pass, the signature table matches). As a
  rule: each hand-over maps the state back onto the nearest valid one before the next worker adds to it; the
  number of independent constraints sets how far apart valid states stand; a fault that has grown past half that
  spacing is "corrected" onto a wrong valid state and stays (S8b-5).
- Law carried: spacing grows as sqrt(N_parts) of independent constraints; removable while the accumulated fault is
  under half of it. No counterpart: a Euclidean distance between states of code; what can be counted in the kit is
  how many constraints a wrong state breaks.
- Condition carried: independent constraints (group 3's table of independence); a decoder that knows the valid
  set (S8b-3). Well-spaced valid states: cannot be known; in the field it is an assumption too.
- Size carried: for illustration [mine]: twenty hand-overs, each adding a fault with chance 5 %: with no removal
  0.95^20 = 36 % arrive clean; with removal that misses a tenth of the faults, 0.995^20 = 90 %.
- Group: 3 (touches 8 and 9 (e))
- Competes with, depends on: the record's group 3, point 4 (few tries, then discard: a discard is a reset to a
  valid state made from the work); depends on S8b-3.
- Opened: `sreenivasan-fiete-2011-SI` lines 62 to 80, 800 to 830, 1274 to 1280.

### S8b-5. Faults that leave the set of valid states die out; faults that move inside it stay and wander
- From: P22-7 (`burak-fiete-2009` lines 275 to 369), P22-10 (lines 441 to 467), P22-14 (lines 668 to 687), P22-16
  (lines 358 to 369, 669 to 685), P22-18 (lines 500 to 590, 735 to 753), P22-40
  (`moser-moser-2014-network-mechanisms-of-grid-cells` lines 161 to 169).
- In the field: the steady states of the network form a trough of equal energy along the shifts of the pattern.
  A deformation off the trough (a stretch, a missing bump, noise) decays "over a few hundred milliseconds or
  less"; a push along it stays, "even if the inputs are small": that is how the sum is held (P22-7) [account].
  Every flat direction that is not meant is a channel of loss: in the sheet with free edges turning is flat too,
  and "rotations are the more severe source of noise-driven decoherence": **law** mean squared turn = D_rot x
  time, D_rot as CV^2; **sizes** lost in about 85 s at CV = 1 and about 680 s at CV = 1/sqrt 8, against about
  400 s for shifting alone in the closed sheet (P22-10, P22-9) [account]. Uneven connections change the trough
  itself: the state "can become pinned at particular phases" (P22-14); "static noise in the recurrent connectivity
  is known to result in unwanted drift", with remedies proposed and "yet to be worked out" (P22-40) [account]. The
  trough is fixed by who is connected to whom, not by where the cells lie (P22-16). The tests that tell one shared
  state from many separate ones: the relations between cells stay the same over days; a push off the trough is
  undone by the network; a push along it moves every cell alike (P22-18) [account]. Condition: the energy picture
  is exact only without the shift mechanism; with it, it is the authors' assumption (P22-7).
- In the kit: the set of states of the code that pass every check a program runs. A landing line that admits only
  such states removes every fault that breaks a check, at once, and no fault that does not; a change that is wrong
  and passes is carried forward by all later work. As a rule: the directions in which the code can move without
  failing a check are listed (this is Q10 by kind of fault); the time to loss is set by the freest of them, not
  by how noisy the workers are; a fault of the checks themselves (a stale test, a wrong expected value) moves the
  valid set and pins the work to a wrong place.
- Law carried: in a checked direction a fault lives one check interval; in an unchecked one the error grows as
  D x n. What each symbol becomes: the trough is what the checks leave free; D_rot against D_trans is the unmeant
  free direction against the meant one. No counterpart: relaxation in time (a program's check rejects at once).
- Condition carried: checks that are the same at every landing (the field: connections held fixed): met where
  the checks exist before the round (group 4, point 4). Which directions are free: Q10, not measured.
- Size carried: the field's one figure for an unmeant free direction: loss 4.7 times sooner (85 s against 400 s)
  at the same noise [mine: 400/85]. Nothing can be computed for the kit before Q10.
- Group: 3 (touches 8)
- Competes with, depends on: the record's group 3, point 2 (a program's check "misses nothing of the kinds of
  fault it tests and everything else"); S8b-4.
- Opened: account only (the diffusion law of P22-9 was opened for S8b-4).

### S8b-31. Two layers: a standing layer that is broad and weak, and a narrow strong one made on demand; many weak entries add up
- From: A9-110 (IR-B), P32-6 (`arxiv-1910.13357-antibody-repertoire-least-damage` lines 340 to 393, 609 to 625).
- In the field: before any meeting there is a layer that binds almost anything a little: in one person never
  exposed, "86% of the IgM clones bound" a virus protein, at "about an order of magnitude lower" strength than
  a matured antibody; in that study they "did not inhibit in vitro infection" (`frank2002-book` lines 1720 to
  1728) [opened], while in mice the broad layer lowered early pathogen levels 10 to 100 times: its worth "is
  disputed between two studies" (A9-110) [account]. The strong layer is made later and is narrow: an early
  response that "spanned the entire" 100-long segment, a later one "focused on a single epitope" of four
  positions (lines 3094 to 3097) [opened]; one matured case reached 30,000 times the strength through nine
  changes (A9-110). **Law** (a model, a draft): with M kinds of entry each of strength of order 1/M, what is left
  of the target is A(0)/(1 + B), B the mean over the kinds of strength x amount released; so "it is possible to
  reduce target antigen without requiring affinity-matured antibodies ... if a sufficient number of weaker
  binders are available" (P32-6) [account].
- In the kit: checks and looks in two layers. As a rule: a standing layer of many cheap, general ones that each
  catch a little of everything, present before the job; and a narrow one made for the place in hand (a test
  written for it), which takes time and covers one thing.
- Law carried: faults left = A(0)/(1 + B), B the sum of (catch strength x use) over the weak layer. This is a
  saturating law in the total effort (a half left at B = 1, a tenth at B = 9), unlike the record's group 3 law
  for independent looks (m to the power n). Which of the two holds for a set of looks is whether they are
  independent chances to reject (the power law) or overlapping pulls on one pool of faults (this one) [mine].
- Condition carried: a well-mixed pool at balance (the model's): each look sees every fault with its own
  strength. Not known for looks by one model (Q9).
- Size carried: the field's 86 % of the standing layer touching a new target, at a tenth of the strength; for
  the kit nothing before Q10.
- Group: 3 (touches 4)
- Competes with, depends on: the record's group 3, points 2 and 3 (the count of independent looks); S8b-34;
  S8b-39.
- Opened: `frank2002-book` lines 1716 to 1729, 3089 to 3097.

### S8b-34. Narrowing is decided by a scarce second signal from another part of the same item, inside a window of strength
- From: A9-111 (IR-C, the scarce confirming signal), A9-112 (IR-C, the window), A9-113 (IR-C, two stages),
  A9-134 (IM6), P33-6 (`mit-hst176-b_lymphocytes` lines 192 to 241, 433 to 474).
- In the field: a cell that has met its target expands only when a helper that recognises a different part of
  the same item confirms it (A9-111) [account]. The helpers "are limiting during the initial stages", and the
  winners were those with "affinities between 8- and 60-fold higher" than their neighbours; "single amino acid
  changes ... destroyed immunodominance" (`frank2002-book` lines 3099 to 3109) [opened]. With fewer helpers the
  broad early response still came and the switch to the narrow one did not: "competition for T cell help is the
  rate-limiting step in the transition from the broad ... to the narrow" (lines 3111 to 3116) [opened]. **The
  window:** "very strong epitope-paratope binding prevents stimulation; weakly binding B cells are
  outcompeted": the product already released against the strongly bound site "bound so efficiently ... that
  they outcompeted the matching" receptor and stopped its own line (lines 3069 to 3087) [opened]. What decides
  changes with the stage: strength at balance first, speed of capture later (rates 14 to 50 times higher,
  strength unchanged) (A9-113) [account]. **Two routes** (a lecture): for repetitive targets a quick route whose
  second signal is a general pattern detector, with cells "pre-activated" for it, giving an answer "of
  relatively low affinity" and no refinement; for the rest the slow route through the specific helper, the only
  one that opens the rounds of S8b-38, "within 1-3 weeks" (P33-6) [account].
- In the kit: the second look that decides which passing attempt is kept and worked further (the record's
  group 3, the scarce second judge). As a rule: the second look judges from another feature of the same change
  than the first check did; it is kept scarce, and its scarcity is the setting that turns a broad set of
  passable attempts into one refined one; a quick route with a general second signal serves places of a
  repetitive kind, with no rounds.
- Law carried: none in numbers beyond the record's (strongest selection when 0.5 to 1 % of judges can rescue a
  given attempt). Added: with too few judges the narrowing does not happen at all and the broad output is what
  remains; the measure that wins changes from "how well" to "how fast" between stages.
- Condition carried: a second feature of the same item that an independent look can judge: the problem's, per
  kind of place. The window's upper edge (an attempt whose own early output removes the evidence it is judged
  on) has no counterpart worked out here.
- Size carried: the field's 8 to 60 times between winner and neighbours; one changed position moves the win.
- Group: 3 (touches 4)
- Competes with, depends on: the record's section 5, row 1 (which passing attempt is kept); S8b-35; S8b-31.
- Opened: `frank2002-book` lines 3061 to 3118.

### S8b-39. Least damage: one price that sets a fault left standing against harm to what was right
- From: P32-2 (`arxiv-1910.13357-antibody-repertoire-least-damage` lines 131 to 146, 176 to 202), P32-3 (lines 204
  to 239), P32-4 (lines 241 to 316, 564 to 607), P32-5 (lines 311 to 336), P32-7 (lines 394 to 466), P32-8 (lines
  467 to 514), P32-9 (lines 516 to 542), P32-11 (lines 1140 to 1351).
- In the field: (a model, in a draft; the old account's lost item on a price for harm to self, A9-144, is this
  text) each kind of entry is defined by what its release does, r_mu = -(d log A_T / d b_mu), the fall of the
  free target per unit released, and r^S_mu likewise for the body's own (P32-2). **Law:** the release that makes
  the total damage least, damage by the target being "the amount of free Ag times the time it spends" and
  damage to self the amount of self removed over time, with one price gamma between them (the action of P32-4),
  is Lambda_mu x (acceleration of release of kind mu) = A_T r_mu - gamma A_S r^S_mu (P32-5): each kind is pulled
  by the target still free times its strength on the target, and braked by gamma times the self still free
  times its strength on self. At balance A_T/(gamma A_S) = r^S_mu/r_mu for every kind at once. Kinds that bind
  only self "are not used" (P32-7). Where every kind binds target alpha times as well as self, the time
  constant of removal is tau = 1/sqrt(2 A0_S |r^S|^2 (beta - gamma)), beta the starting quotient of target to
  self; the half-life of the target is at least tau/alpha; and since |r^S|^2 is the variance plus the squared
  mean of the strengths, "removal is faster in a more diverse repertoire, and slower when the repertoire has
  higher self-reactivity" (P32-8). The two damages over time are bounded together: with alpha above 1, "a large
  decrease of free target ... and a small decrease in free self"; below 1, "the opposite" (P32-9). With many
  targets and many kinds of self each pair obeys one such equation (P32-11). **Limits:** "a finite amount of Ag,
  with a fixed repertoire"; no refinement of the entries; no measured value; the figures' values are chosen
  [all account; part of the supplement is overprinted and was not written by the reader].
- In the kit: the set of checks, looks and repairs applied to a job, each with a strength on real faults and a
  strength on good work (a pass refused, a right line changed, tokens spent on what was sound). As a rule: each
  is measured by its marginal effect in the mix it works in; each is applied in proportion to (faults still
  present x its catch strength) minus gamma x (good work at risk x its harm strength); one price gamma, stated
  before the job, sets the two against each other; a look that only harms is never applied; a mix of looks with
  varied strengths clears sooner than a uniform one of the same mean.
- Law carried: drive_mu = e r_mu - gamma (1 - e) r^S_mu, e the share of places still faulty: look mu is worth
  applying while e/(1 - e) > gamma r^S_mu/r_mu, so as faults fall the looks drop out in the order of their harm
  to catch quotient, highest first. A_T becomes the faults left, A_S the good work, r the catch share (1 - m of
  Q10), r^S the share of sound places the look refuses or spoils.
- Condition carried: both strengths measured per look: Q10 gives the first; the second (false refusals, harm
  done by a repair) is not among the record's quantities and is not measured. gamma: the owner's, not set. A
  well-mixed pool at balance: as in S8b-31.
- Size carried: for illustration [mine]: at gamma = 1, a look that refuses 5 % of sound places and catches 90 %
  of faulty ones is worth applying only while more than about 5.3 % of places are faulty; at the record's
  target of 5 faulty places in 10,000 (group 3, point 1) only looks with a harm to catch quotient under
  0.0005/gamma remain worth applying.
- Group: 3 (touches 5, point 6: what is given up in order; and 6: a target per job)
- Competes with, depends on: the record's group 3, point 2 (the count of looks, which has no term for harm) and
  section 5, row 10 (a look by a model as a gate); S8b-31.
- Opened: account only (a partial reading; nothing beyond it was opened).

---

