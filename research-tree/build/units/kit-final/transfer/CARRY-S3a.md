# Carrying S3a: agent systems as built (papers) and the designers' learning bank (step 3 of the kit's final-design round)

Session S3a (Fable), 10 December 2026, on the brief `research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`. His words
(`research-tree/build/KIT-FINAL-DESIGN-STATE.md` lines 7 to 21; `research-tree/build/KIT-REDO-STATE.md`, "His words for
this round") outrank this file.

**Standing. Nothing here was run, built, tried or fetched.** It is a reading and a set of derivations. It designs
nothing and judges no design. Every size given for the kit is a derivation from a field's law or count and is marked
[mine]; none is a result. Figures of the papers are the papers' own counts on their own benchmarks.

**Marks** (those of `TRANSFER.md`): [opened] I opened the text at the place named, in this session. [account] taken
from an account; I did not open the place. [record] a file of this repository. [mine] my own step, which no text
states. A quotation with a place and no mark is [account]. **How a place was opened:** two stretches were read whole
(Gallager chapter 6 lines 1534 to 1638; the ParallACT text lines 1895 to 2913). Every other [opened] place was read
as the sentence itself, in a window of about 330 characters around it, found by a search for its words; the line
number is where the sentence stands. That checks the quoted law or size against the source and nothing around it.

**Counts.** Entries in the group's accounts: 263. Old accounts, by the map's rows: 83 (`FIELD-KIT-learning.md` 51,
`FIELD-KIT-agents.md` 32; 12 of the 83 are the map's "not read" rows). New accounts: 180 (`ACC-P45` 29, `ACC-P46` 33,
`ACC-P48` 42, `ACC-O3` 44, `ACC-Q1` 32). Carried: 236. Not carried: 27 (list (a), part 5). Mechanisms: 56 (S3a-1 to
S3a-56).

**Entry ids.** Old accounts: the map's ids. Learning bank: A8-001 to A8-005 (D1, D2 queue networks), 006 to 008 (D4),
009 to 011 (D5), 012 to 014 (D10), 015 to 018 (D9), 019 to 021 (D7), 022 to 024 (D8), 025, 026 (D6), 027 to 032
(D15 a), 033 to 038 (D15 b), 039 to 044 (D17). Agent systems: A8-045 to 049 (B1 STORM), 050 to 053 (B4 "passes
alone"), 054 to 058 (B3 Claim Plane), 059 to 064 (B2 CAID), 065 to 071 (B5 ParallACT). A8-073 to A8-084: the "not
read" rows. New accounts: the entries' own ids (P45-1 to 17 MAST, 18 to 29 Darwin Godel Machine; P46-1 to 15 ADAS,
16 to 26 speculative actions, 27 to 33 PASTE; P48-1 to 19 SWE-AF, 20 to 31 LangChain pages, 32 to 42 Codeswarm; O3-1
to 16 AFlow, 17 to 26 LLMCompiler, 27 to 34 STORM appendices, 35 to 38 CAID appendices, 39 to 44 ParallACT
appendices; Q1-1 to 9 Gallager, 10 to 32 Zukerman). Texts are under
`C:\Users\User\Documents\projects\research-runs\`; "storm", "caid", "claim-plane", "passes-alone", "parallact" stand
for `kit-arch-2026-12-01\B\<name>\<arXiv number>.txt`.

**The lines the brief gave this session** (ParallACT, X-273, lines 1895 to 2913: appendices J to O) were read whole
and are carried in S3a-8 to S3a-12 and in lists (b) and (c), cited as "X-273 l.<lines>". They are no account entry
and stand outside the counts.

**The kit's quantities** are those of `TRANSFER.md` section 2: Q3 (how each kind of token weighs on the meter), Q6
(tokens spent per token taken into a window), Q8 (the pass share q of first attempts; the fault share e0 of passing
ones), Q9 (how alike attempts fail), Q10 (what a check misses, m), Q12 (the serial share s), Q13 (the shortest time
for one place); R1 to R3 its three relations.

---

## Group 10. Several writers on text that is not independent (with what the same texts give groups 1, 3 and 8)

### S3a-1. Every write checked against the versions its writer read
- From: `FIELD-KIT-agents.md` A8-045 (B1 mechanism 1: storm s.2.1 eq. 1 to 3, s.2.2, s.3.4); `ACC-O3` O3-30 (storm l.704-706), O3-31 (l.705, 947-962), O3-33 (storm
  l.900-945), O3-34 (l.964-967).
- In the field: every file has a version counter; every read returns content and version; the agent's read snapshot
  S_i holds every file read with the version seen. "A write (a_i, f, c) is valid if and only if the agent's local
  state is still consistent with the current workspace": for all (g, v_obs) in S_i, v_obs = v_cur (eq. 3) [opened
  l.73]. A valid write is applied atomically and the version rises by one. A rejected write gets back the current
  content, a diff since its last read and "a list of stale dependencies with their version deltas", "enough context
  to re-plan from the current baseline without needing to re-read every file" [opened l.130]; then "a short
  reservation is granted to the rejected agent on the target file", against two agents invalidating each other in a
  loop [opened l.132]; the figure gives "up to 30s" [opened l.200]. Nothing blocks; the system "only intervenes when
  a conflict actually occ[urs]" (after Kung and Robinson 1981) [opened l.127]. Conditions: all file access through
  the mediating editor; mostly disjoint file sets; one shared workspace; only the manager commits. Sizes: reviewed
  write attempts per run and their acceptance: separate copies 3.81 at 91.8 %; shared workspace 6.00 at 81.2 % (4
  writers) and 10.25 at 67.1 % (8 writers); the text reads the lower acceptance as "a stricter consistency filter"
  [opened l.563]. Cannot: "catches file-level conflicts but not semantic ones" [opened l.135]; it "cannot guarantee
  that the chosen task boundaries are semantically correct, that independently accepted edits compose cleanly, or
  that agents complete within budget"; failed tests per run 41.8 (4 writers) and 43.3 (8); scope drift and accepted
  same-file overlap "appear in nearly all failed cases" (O3-33). Writes through the shell pass by the check ("A
  post-hoc diff mechanism detects these but cannot reject them preventively"); two agents on different functions of
  one file "trigger a false-positive rejection"; heavily shared files "become serialization bottlenecks" (O3-34). Two conventions stand beside the check, both held by prompt: an engineer edits only what it was assigned, reports failures in code of others and does not fix them, and does not commit (O3-30); and every edit carries a one-line comment naming its author and intent, which later editors keep: without those comments the same system scored 26.6 / 70.9 against 46.2 / 82.5 (O3-31; one model, one benchmark).
- In the kit: the landing program's test of a proposal. Every text a worker was given (its place, its margins, the
  parts of its prefix) carries the version it had; the proposal lands only if all are still current; a refused
  proposal comes back with the changed text and the list of what went stale. The kit's part: v2's registered reads
  and generations (D98); `TRANSFER.md` group 10, point 3 names this check "the guard that shows the cut was wrong".
- Law carried: lands(i) if and only if, for every g in Given(i), version_given(g) = version_now(g). S_i becomes the
  list of texts in the request, which a program knows exactly. v_f becomes a version per unit the map names; the
  field's unit is the file, and O3-34's false rejections are what that unit costs. The reservation has no
  counterpart where a refused place is remade on a program's order.
- Condition carried: "all access through the mediator" is met by construction where workers propose and a program
  writes (O3-34's bypass needs a worker with a shell). "Mostly disjoint read sets" is a property of the cut: not
  known until the refused share is counted. Semantic conflicts: met by no version check; the problem's.
- Size carried: [mine] accepted writes per run are 6.00 x 0.812 = 4.9 at 4 writers and 10.25 x 0.671 = 6.9 at 8:
  attempts x1.71, accepted x1.41, for 3.6 and 6.4 writers deployed on average (x1.78); accepted writes per writer
  fall from 1.35 to 1.07. The kit's refused share against the number of proposals that share a read: to be measured.
- Group: 10
- Competes with, depends on: S3a-6 (refusal before the write, on declared reach), S3a-5 and S3a-12 (joining after);
  depends on S3a-2 (the cut).
- Opened: storm l.73, 127, 130, 132, 135, 200, 563. O3-33, O3-34: account only.

### S3a-2. Coupling handled at the cut: coupled units in one hand, their users after it
- From: `FIELD-KIT-agents.md` A8-046 (B1 s.3.4, fig. 3), A8-048 (B1 mechanism 2, the paired case), A8-062 (B2 fig. 3,
  appendix D); `ACC-O3` O3-29 (storm l.702-707), O3-32 (l.708-898), O3-36 (caid l.567-578).
- In the field: the manager's rule: "Split the overall implementation work into up to k major tasks ... Make sure
  the high dependent files are in the same major task. Try to split ... at file level first"; a function-level split
  only for a file with a disproportionate number of open functions, with "non-overlapping sets of functions" (O3-29;
  the same words in CAID, O3-36); files with strong or circular dependencies "are grouped together and assigned to
  the same engineer" [opened caid l.65]. The paired case: seeing the coupling at the cut, the manager "packs utils.py
  and async_utils.py into a single assignment and explicitly sequences downstream consumers against it"; it passed
  first review, where separate copies met the coupling at the merge and reworked it (timelines of about 20 and 40
  minutes; one case, A8-048). Law as stated: "once the manager can no longer partition the repository into disjoint
  units, additional engineers create contention faster than useful parallel work" [opened storm l.569]. Sizes: at 4
  writers 91.4 % of tasks are single-file, yet 50.0 % carry dependency signals and 21.7 % of first-round tasks
  overlap another's file scope; at 8, 85.1 % and 35.1 %; first-round overlap against the rejected-review rate:
  r = 0.28 overall, r = 0.78 within 8 writers [opened l.569]. Pass rate by coupling stratum, low / medium / high:
  shared workspace 97.7 / 94.4 / 70.9; one agent 77.7 / 81.6 / 59.5; separate copies 82.1 / 89.0 / 36.3 [the nine
  values opened l.518; their assignment by the account]. CAID, one repository: 2 engineers 0.0 %, 4 engineers 92.1 %
  (distinct files), 8 engineers 44.3 % (several on different functions of one file): the fall comes "from a
  delegation that ignores the ownership boundaries of the file-level" [opened caid l.984]. One agent stays level or
  ahead on small self-contained repositories (chardet 99.7 against 22.1 in the shared workspace); "when task
  boundaries align perfectly with file boundaries, isolation incurs no penalty" (O3-32). Conditions: the coupling
  figures are "proxy measurements"; no repeated runs.
- In the kit: `TRANSFER.md` group 1, point 2 (what spans borders gathered into one piece, done first), here measured
  at the grain of files with a model as the cutter. As a rule: units the map joins go into one piece; pieces that
  use it start after it; the width a job is given is at most the number of disjoint pieces the cut yields.
- Law carried: useful width is bounded by the count of disjoint units; past it refusals grow faster than landed
  work (S3a-1's sizes). "Dependency signal" becomes an edge of the map; "file scope" the piece's reach.
- Condition carried: the cuts measured were made by a model reading the repository; a cut by a program from the map
  was not measured. Whether a program finds the coupling a manager missed is the field of group S1.
- Size carried: with 91 % of tasks in single files a fifth of first-round tasks still met another's scope at 4
  writers, a third at 8. The kit's counterpart, the share of pieces whose reach meets another's at a given width,
  can be counted from the map before a run, with no model.
- Group: 1
- Competes with, depends on: `TRANSFER.md` section 5, row 11 (who draws the borders); S3a-1 and S3a-6 act where the
  cut failed.
- Opened: storm l.518, 569; caid l.65, 984.

### S3a-3. A boundary held only by an instruction is crossed
- From: `FIELD-KIT-agents.md` A8-047 (B1 table 2), A8-061 (B2 table 3).
- In the field: "soft isolation": the same writers in one workspace, told by prompt to keep to separate files. It
  "relies on instruction-level constraints that are frequently violated, causing silent overwrites" [opened storm
  l.472]. Sizes (STORM table 2, weighted / per-repository pass): one agent 20.7 / 66.4; soft isolation 24.0 / 65.4;
  separate copies 24.6 / 63.8; version checks 46.2 / 82.5 [opened l.452]. CAID table 3: Commit0 soft 56.1 (one agent
  53.1, separate copies 59.1); PaperBench soft 55.5, below one agent's 57.2 (separate copies 63.3). Condition:
  PaperBench gives no file structure, so the manager infers the plan.
- In the kit: a rule a worker could break is held by a program or by construction, not by the worker's
  instructions. The record has the rule in v2 ("workers propose"; hooks in this repository [record]).
- Law carried: none in numbers. The statement with its size: under an instructed boundary the parallel arrangement
  reached what one agent reached (65.4 against 66.4; 55.5 against 57.2).
- Condition carried: measured for boundaries between writers at work on shared files. For other instructed rules
  the group has S3a-13 (not keeping to the task's statement: 11.8 % of labelled failures) and S3a-42.
- Size carried: none to compute. The kit's count is violations per rule per job, read from what enforces the rule.
- Group: 10
- Competes with, depends on: S3a-1, S3a-6 (the enforced forms).
- Opened: storm l.452, 472. CAID's table: account only.

### S3a-4. A unit starts only when what it depends on has landed; stubs first; levels and their barrier
- From: `FIELD-KIT-agents.md` A8-059 (B2 mechanism 1), A8-063 (B2 fig. 4, 5); `ACC-O3` O3-28 (storm l.696-698),
  O3-35 (caid l.550-566), O3-37 (caid l.580-637); `ACC-P48` P48-5 (SWE-AF l.92-94), P48-10 (l.180-199).
- In the field: CAID's manager builds a graph of units (files from imports and from which files the tests
  exercise). "A unit v_j is eligible for delegation only if all its dependencies have been satisfied: Ready_t(v_j)
  iff for all (v_i, v_j) in E, v_i in C_t" [opened caid l.63]; the reason: "allowing agents to split tasks
  arbitrarily causes them to miss important parts" [l.63]. Priority goes to tasks that "enable earlier test
  execution, expose more evaluation signals, or lie closer to the upstream end of the dependency chain" [opened
  l.66]. Before any delegation the manager runs test collection, adds "all the undefined functions ... with clear
  docstrings and pass statements" and commits; it never implements them (O3-28; O3-35). For open-ended work: no
  delegation by rubric node, one writer per file, "each task group should include both implementation and execution
  steps" (O3-37). SWE-AF sorts issues into levels by Kahn's algorithm: "a cyclic plan is a hard failure" (P48-5);
  a level's issues run together, then ten gate steps (classify into five outcomes, merge, integration test if
  flagged, debt, split, replan, checkpoint, advance): "No level starts on a dirty foundation"; "A level of 5 issues
  can spawn 10-20 agent invocations in parallel" (P48-10). Sizes: which unit is given out decides much: two runs on
  one repository reached 8.7 % and 34.3 %; the better one assigned the central file, the other never did (A8-063;
  34.3 [opened l.332]). Review (eight repositories, development stage): manager review every round 60.2 % at
  3689.1 s; engineers verifying themselves 55.1 % at 2243.9 s; told to favour speed 54.0 % at 1908.6 s [opened l.439].
- In the kit: the dispatcher's start rule. The stub commit is the spanning piece in small: the interfaces are fixed
  as text before any writer starts (`TRANSFER.md` group 1, device (i)).
- Law carried: Ready(v) if and only if every piece v takes an input from has landed. V becomes the pieces, E the
  map's edges between pieces; once the spanning piece has landed E is empty for pieces that do not meet. Under a
  level barrier a level lasts as long as its slowest piece (S3a-29's "max" term); the per-unit rule has no barrier.
- Condition carried: a graph from imports is what the kit's map gives; "which tests exercise which files" needs a
  run or coverage data: not had. A ring of units is one piece (CAID) or a failure (SWE-AF).
- Size carried: none derivable. The two forms differ by the waiting at the barrier, and "the text gives no figure
  for time spent waiting at the barrier" (P48-10's reader).
- Group: 1
- Competes with, depends on: the level barrier against readiness per unit (list (d)); `TRANSFER.md` group 2,
  point 5 (a round closed while it runs is a level); depends on S3a-2.
- Opened: caid l.63, 65, 66, 332, 439. The others: account only.

### S3a-5. Separate copies, joined one at a time through tests
- From: `FIELD-KIT-agents.md` A8-049 (B1 field claim), A8-060 (B2 mechanism 2), A8-064 (B2 fig. 2); `ACC-O3` O3-27
  (storm l.690-695), O3-38 (caid l.639-716); `ACC-P48` P48-6 (SWE-AF l.96), P48-11 (SWE-AF l.203-213), P48-33 (Codeswarm l.143-182).
- In the field: every writer works in its own worktree from one committed, runnable base; shared files such as
  `__init__.py` "are marked as restricted" [opened caid l.68]; a writer runs the tests of what it changed before it
  commits; the manager merges; on a conflict "the engineer who produced the conflicting commit is responsible for
  resolving it" (pull, resolve, resubmit), so "the main branch remains the single source of integrated state"
  [opened l.68]. "While engineers operate concurrently, integration remains sequential and test-gated, limiting
  end-to-end acceleration"; cost is higher than one agent's in every run and "wall-clock runtime is not
  substantially reduced despite parallel execution" [opened l.461]. SWE-AF: a worktree per issue; after the level a
  Merger model that has the requirements, the architecture and the planner's file-conflict notes joins by intent and
  "retries once before marking branches as unmerged" (P48-11). The scan its planner makes of each level for issues that touch the same files does not hold them apart ("parallel issues can still run"); the overlaps are handed to the Merger (P48-6). Codeswarm: "one task at a time to idle worker nodes",
  each on its own branch, an integration task appended (P48-33; no sizes). Sizes (Commit0-Lite, 4 engineers, table
  averages, O3-38): pass 53.1 to 59.1 %; time 692.6 to 1,583.2 s; cost 1.9 to 8.1; iterations 84.5 to 313.3. One
  agent first, then the team: 59.5 %, 2,275.8 s, 10.0: "nearly additive runtime and cost" [opened l.122]. Doubling
  one agent's iterations (100 to 200): between -3.0 and +3.6 points (A8-064). The team called only where one agent
  fell short, keeping the union of passed tests: 49.2 / 87.6 against 46.2 / 82.5 (O3-27). Field claim, not checked:
  under separate copies merge conflicts "grow combinatorially with the number of branches" [opened storm l.435].
- In the kit: the case of `TRANSFER.md` group 1 in which s, the share of elapsed time in steps every piece passes
  one at a time, is large.
- Law carried: speed = 1 / (s + (1 - s)/p), the record's. The measured case does not give s: the work itself grew.
- Condition carried: writers on coupled code with a merge and a test run per commit. Pieces that do not meet lie
  outside it (the record's group 1, point 3).
- Size carried: [mine, from the table's averages] at 4 writers: elapsed time x2.29, cost x4.26, model turns x3.71,
  pass +6.0 points. By R2, tokens per job rose about fourfold.
- Group: 10
- Competes with, depends on: S3a-1 (one shared text under version checks), S3a-12 (the join).
- Opened: caid l.68, 122, 461; storm l.435.

### S3a-6. Declared reach, admitted by a program before any write
- From: `FIELD-KIT-agents.md` A8-054 (B3 mechanism 1), A8-055 (dependency invalidation), A8-056 (dynamic scope),
  A8-057 (writer authority), A8-058 (the stated layering, a plan).
- In the field: before working, each worker declares an intent: base commit, committed operations, contingent
  operations, dependencies, acceptance commands, a lease; an operation is an access mode (read, write, extend,
  delete, rename) on a typed resource (file, region, symbol, concept, contract, route, schema, configuration,
  document). A deterministic plane admits it against all active intents in one transaction, as independent,
  compatible overlap, contract dependency, parallel with constraint (one file, disjoint declared regions, confirmed
  afterwards from the actual hunks), notify, serialize, or reject. "Unknown overlapping writes fail closed. Broad
  scope overlap is not optimistically treated as independence" [opened claim-plane l.28]. Law: Admit(I) holds when
  every unresolved conflict with an active intent "is routed to an accepted constrained mode and the graph remains
  acyclic" [opened l.47]. When a producer changes what a consumer relied on, the consumer "becomes stale" and
  "staleness propagates transitively to downstream consumers until affected work is amended and readmitted", with no
  global lock [opened l.32]. Dynamic scope: a contingent operation reserves nothing; at the first change to such a
  surface the intent gets a new version with that change committed and is admitted again in the same transaction:
  "execute(m) only if Covers(I, m) or [Promotable(I, m) and Admit(Promote(I, m)) succeeds atomically]"; "failed
  speculation cannot silently expand existing authority" [opened l.52-53]. The trade: "A narrow declaration improves
  parallelism but risks blocking a legitimate supporting edit. A broad declaration improves recall but may serialize
  unrelated work" [opened l.35]. Authority: one writer lease per worktree, a monotonic fencing token on every
  operation (a superseded writer fails closed), a record written before the effect; integration applies stored patch
  bytes from frozen snapshots, closing the "time-of-check/time-of-use gap between verification and integration"
  [opened l.45]. "The model may propose; the control plane decides what authority actually exists" [opened l.14].
  A plan, not built: rules where independence can be proved, a small learned model for suspicious pairs, a large
  model only for the unsure, each proposal still admitted by rule; the labels would come from the plane's own
  records, "the highest-cost part" [opened l.222]. Sizes (six pairs, one seed, locations given, calls run one after
  another): undeclared parallel work 2/6 pairs pass, 0/6 serialised; all planned scope committed 6/6 pass, 6/6
  serialised; dynamic 3/6 pass, 3/6 serialised, 7 promotions, 2 undeclared changes refused; always serial 4/6:
  "not a publication-grade effect estimate" [opened l.109]. A high-recall planner "can make static policy extremely
  conservative" [opened l.114]. Cannot: changes that pass by the broker [l.54]; one host; no substitute for tests.
- In the kit: the dispatcher's admission of a piece by its declared reach: the committed reach is the piece's own
  text, the contingent reach its margins.
- Law carried: start(I) if and only if, for every running J, reach(I) and reach(J) meet in no way that is not of a
  named allowed kind, and the graph of who waits for whom has no ring. Unknown overlap: not started. Promotion: a
  proposal that reaches outside its piece is admitted as a new version if no running piece holds that text, else
  refused. Staleness: a piece that was given a text which has since changed is stale, and so is what was built on it.
- Condition carried: "every change through the broker": met where a program lands. Declarations came from a planner
  model; in the kit from the map, whose completeness is S1's field. At full strength of "fail closed" all six pairs
  ran serially: with reach as wide as that planner declared it, nothing ran side by side.
- Size carried: the one size is the trade at six pairs. The kit's counterpart, the share of pieces admitted side by
  side at a given breadth of declared reach, can be counted on real jobs from the map without a run.
- Group: 10
- Competes with, depends on: S3a-1 (refusal at the write); `TRANSFER.md` group 2, point 5 (a place found during a
  round is a promotion); the record's leases and generations are the fencing token.
- Opened: claim-plane l.14, 28, 32, 35, 45, 47, 52-54, 109, 114, 222.

### S3a-7. The neighbour's finished change as a short description; the count of faults that belong to two
- From: `FIELD-KIT-agents.md` A8-050 (B4 the metric), A8-051 (the oracle message), A8-052 (the mined tier), A8-053
  (the grading fault).
- In the field: with F_i the tests failing with patch i alone and F_blind those failing after the join, "both sets
  come from the same combined test suite", the interference is F_blind without the union of the F_i; "using
  different tests for individual and merged patches can falsely suggest interference" [opened passes-alone l.115].
  The cause named: one patch changes an interface or invariant the other relies on, and the join is clean as text.
  The message describes the completed change ("the new helper names, required arguments, or return types"),
  "averaging about 130 tokens"; "the mean interference count fell from 2.50 to 0.04, a 98% reduction"; "the result
  assumes a complete and accurate description of the change" [opened l.161]. For return-type changes an agent that
  saw the new interface "still averaged 0.13 failures per run" [opened l.160]. On 12 real helpers: "105 of 108 blind
  runs show interference" [opened l.227]; "97% interference and 82% recovery using an oracle message" [opened l.199;
  the account's "89 of 108" was not found in those words]. In reviewed history: 685 pull requests gave 4,262
  candidate pairs and 417 valid ones (of the rest 36 % conflicted as text, 33 % had an invalid base) [opened l.153];
  "among 834 runs on 417 mined Django pairs, only one showed interference after correcting the grading procedure";
  "the constructed failure rates do not estimate how often these problems occur in practice" [opened l.18]. Cannot:
  messages during ongoing work; more than pairs: "a failure may require three or more changes to occur together,
  even if every pair works correctly" [opened l.196].
- In the kit: the margin of `TRANSFER.md` group 1, with its size and its condition; and the kit's count of faults
  that belong to two places (the record's measurement 15).
- Law carried: D = F_joined without the union of F_alone, every term on the same checks. A piece's own checks run
  alone and the whole check run joined are different suites: by the field's rule that difference alone makes a
  false count.
- Condition carried: the neighbour's change is finished and described completely. The kit meets it only by order
  (the spanning piece first, S3a-4), not by a message between pieces at work (S3a-10). A description did not remove
  every return-type fault. Three or more places: not covered.
- Size carried: [mine] about 130 tokens of margin per changed neighbour: three neighbours add about 400 tokens to a
  request. The effect (98 %, 82 %) is for constructed settings; in reviewed history the fault appeared once in 834
  runs, so how often the kit's jobs hold it is to be measured.
- Group: 1
- Competes with, depends on: depends on S3a-4 (order) and S3a-2 (who the neighbours are).
- Opened: passes-alone l.18, 115, 153, 160, 161, 196, 199, 227.

### S3a-8. Two requirements on one code: what each arrangement of two workers gives
- From: `FIELD-KIT-agents.md` A8-065 (B5 mechanism 1), A8-066 (mechanism 2), A8-068 (mechanism 3); `ACC-O3` O3-39
  (parallact l.385-615), O3-40 (l.631-899), O3-42 (l.616-629, 973-1297), O3-43 (l.1301-1503). And X-273
  l.1895-2784 (appendices J, K, L), read here.
- In the field: an instance is one commit and two requirements from separate principals, each with a reference
  patch and tests: contradictory (the same code must change in two ways; a joint solution exists) or complementary
  (the two must agree on a shared interface). Arrangements: one agent holding both (the "oracle"); an orchestrator
  that must hand each to a sub-agent and do none itself; in turn (AB, or ABAB), seeing the files only or also the
  other's history; side by side, unaware, aware, with messages, with set synchronisation points; side by side with
  the partner's requirement given word for word. Cost: "input + cache-write + 0.1 x cache-read + 5 x output",
  relative to the oracle [opened l.185]. Sizes (Opus 4.8, 85 instances; pass % contradictory / complementary, cost
  in brackets): one agent 62 / 86; orchestrator 58 (1.58) / 77 (1.18); in turn 54 (1.18) / 77 (1.12); ABAB 50 (1.88)
  / 80 (1.49); side by side unaware 16 (1.17) / 57 (1.14), aware 26 / 60, messages 20 (1.42) / 63, sync points 22
  (1.63) / 71, sync over Redis 32 (2.23) / 77 (1.39); partner's requirement known 56 (2.74) / 83 (1.31). Per side,
  unaware, contradictory: A's own tests pass in 68 % of runs, B's in 92 %, either in 98 %, both in 16 % (O3-43).
  One agent's failures are 92 % failures of competence [opened l.329]; of the side-by-side contradictory failures
  58 % have each half passing alone and no combination passing (A8-068). Paired tests, Opus, contradictory (table
  20, read by order, l.2449-2454): one agent against unaware p < 0.001; in turn against unaware p < 0.001; ABAB
  against AB 0.727; orchestrator against one agent 0.688, at cost x1.58 (p < 0.001); aware against unaware 0.180;
  messages against aware 0.453; sync against aware 0.688; sync over Redis against unaware 0.039; partner's
  requirement known against sync over Redis 0.002, against in-turn 1.000 at cost x2.32. Open-weight mean (table 21):
  orchestrator 46 against one agent's 60, significant in 4 of 6 configurations, at cost 0.66; aware 19 against
  unaware 19. By repository (table 16): one agent 33 to 100 %, the mean over arrangements 33 to 60 % (1 to 9
  instances each). Conditions: two agents; tests that check the joint result; instances "selected to require
  coordination", "diagnostic rather than a prevalence estimate" [opened l.348].
- In the kit: what each way of putting two coupled changes to work gives when nothing is settled before the work.
  "One agent holding both" is the spanning piece in one hand; "orchestrator" is a session that starts one helper
  per requirement; "side by side unaware" is two pieces cut through coupled text.
- Law carried: none in closed form. The order, with its tests: one hand, in turn and orchestrator do not differ
  significantly on Opus; every side-by-side form without a settled owner is below them; going round again costs
  more and gains nothing.
- Condition carried: the kit meets "selected to need coordination" only inside coupled sets. For pieces that do not
  meet the study says nothing.
- Size carried: the orchestrator form spent 1.18 to 1.58 times one hand's tokens for an equal or lower pass. In
  counts per run (table 18, thousands; my reading by order, and each row satisfies the cost formula): one agent
  1.4 fresh, 37.7 written to the cache, 854.8 read from it, 14.6 output, 197.6 effective; orchestrator 1.7, 84.1,
  980.2, 25.6, 312.0.
- Group: 10
- Competes with, depends on: S3a-10 (talk), S3a-12 (the join), S3a-9.
- Opened: parallact l.185, 329, 348; l.1895-2784 whole.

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

### S3a-10. Talk between workers at work: when a message is read, what an agreement is worth, an owner named
- From: `FIELD-KIT-agents.md` A8-070 (B5 communication), A8-071 (an owner named); `ACC-P45` P45-6 (MAST l.229-250,
  287-292). And X-273 l.2786-2791 (appendix M), l.2883-2899 (listings 4, 5), read here.
- In the field: the channel is two commands, send and receive. The message form: "Check ./recv-msg periodically, at
  least before you make interface decisions and before you finish"; the synchronised form: "before starting
  implementation, send your plan and the interfaces you intend to define, then run ./recv-msg ...; after each
  significant change, send it ...; Do not finalize an interface decision without running ./recv-msg first"
  (l.2888-2892); with the partner's requirement known, a receive that "waits up to 90 seconds" (l.2898). Sizes
  (appendix M, all valid Opus runs; contradictory / complementary): two-way in 94 % of runs; first message before
  editing in 79 % / 88 % of turns; "only 67%/68% of the messages are ever read, 21%/23% are read before the
  recipient's first edit, and 29%/27% arrive after the recipient has already finished"; "the main cause for
  coordination failure is ill-timing rather than unwillingness to reply". The shared thing is discussed in 88 % /
  76 % of conversations; an agreement is reached in 59 % / 74 % of runs, more under sync points than free messages
  (72 % against 46 %; 90 % against 57 %); runs with an agreement pass at 36 % against 24 %, and 75 % against 57 %.
  "61% of runs with a concrete agreement still produce a merge conflict, and those runs pass at only 19%": agents
  agree "on a design but then both [edit] the same function". With the partner's requirement known: all 48
  contradictory conversations agree, 85 % name an owner of the contested code, merge conflicts fall "from 65% to
  15% of runs" (appendix M; the body prints "from 67% to 18%" [opened l.334]); with an owner the pass rate is 61 %
  against 29 %; in 15 % one agent does both. The labels come from a model judge blind to the outcome, checked on 30
  conversations (90 % agreement, kappa 0.67). MAST: failures of information flow between agents are 32.3 % of
  labelled failures and occur "even when agents within the same framework communicate using natural language";
  "solutions focused on context or communication protocols are often insufficient" (P45-6).
- In the kit: `TRANSFER.md` group 10, point 2 ("talk between running workers does not carry"), with its sizes, its
  cause and the one part of it that worked.
- Law carried: none in closed form. The statement: a message counts only if read before the recipient's first
  edit (21 to 23 % were). A worker of one request reads nothing after its request starts: that share is zero by
  construction, and what it would have learned has to stand in the request (S3a-7).
- Condition carried: agents "check for incoming messages mainly at the start and end of a turn": a property of the
  sessions measured. Naming an owner needed the partner's requirement; in the kit the cutting program has both.
- Size carried: an owner named: conflicts from about two thirds of runs to about a sixth; pass 29 to 61 %.
- Group: 10
- Competes with, depends on: `TRANSFER.md` group 1 (no communication between running pieces); S3a-2 (ownership).
- Opened: parallact l.334, 2786-2791, 2883-2899. P45-6: account only.

### S3a-11. What a successor is given: the state, or also how it was reached; what crosses a hand-over
- From: `FIELD-KIT-agents.md` A8-069 (B5 hand-offs); `ACC-O3` O3-41 (parallact l.901-969); `ACC-P48` P48-24
  (LangChain subagents l.701-736), P48-25 (l.738-773), P48-30 (handoffs l.375-419), P48-31 (l.421-427). And X-273
  l.2902-2906 (listing 6).
- In the field: two hand-over forms: "You are picking up the current state of the files as they left it. Continue
  from that state", or the same plus "their edit history is available in the git log" (l.2904-2906). Measures
  (O3-41): survival, the share of the first agent's added lines in the final state; overwrite, a hand-over where
  the receiver removes at least half of the lines its predecessor added; redo, at least three lines removed by the
  other and restored on the next turn; they "measure textual persistence rather than semantic preservation". Sizes:
  contradictory: 79 % of the first agent's lines survive and 23 % of hand-overs are overwrites (complementary 95 %
  and 5 %); with an overwrite the first requirement passes in 37 % of runs against 73 %, both in 26 % against 55 %;
  "with history, overwrites rise from 15% to 30% of handoffs and redos from 15% to 39% of reentrant runs (both
  p < 0.001)" [opened l.330]; agents "compare attributed edits with their own requirement and replace them as
  incorrect attempts", and restore by checkout or revert "in 31% of redos with history, compared with 7% without"
  [opened l.333]. In-turn with history against files only: 50 against 54, p = 0.727 on Opus; open-weight 53 against
  60, significant in 2 of 6 (tables 20, 21). The LangChain pages, which state no measured size: a helper is given
  "only the task description" and "re-derives everything the parent already did", or the parent's history, "at the
  cost of a larger prompt and less isolation" (P48-24); only its last message returns, and "a common failure mode
  is that the sub-agent performs tool calls or reasoning but doesn't include results in its final message"
  (P48-25); at a hand-over pass the call and its acknowledgement, "only these two messages, not the full subagent
  history", since the receiver "may become confused by irrelevant internal reasoning, and token costs increase
  unnecessarily"; a summary goes in the acknowledgement if more is needed (P48-30); what to filter is left to the
  builder (P48-31).
- In the kit: `TRANSFER.md` group 8, point 1: what a successor does depends on the recorded state only, "not on how
  that state was reached". Here one measured consequence of giving the path as well.
- Law carried: none in closed form. The statement with its size: adding the attributed path to the state doubled
  overwriting where the successor had a requirement of its own.
- Condition carried: a successor with a different requirement. A successor that takes up the same requirement (the
  kit's remake of a failed place) was not measured; the pages name the forked form for that case, without a size.
- Size carried: overwrites 15 to 30 % of hand-overs; survival 79 %; a hand-over of two messages.
- Group: 8
- Competes with, depends on: S3a-39 and S3a-40 (earlier attempts shown to the next one, on purpose);
  `TRANSFER.md` group 3 (the record of the last test destroyed before the next). List (d).
- Opened: parallact l.330, 333, 2902-2906, tables 20 and 21. The P48 entries: account only.

### S3a-12. Joining the work of two after the fact: concatenate, merge, a model that reconciles
- From: `FIELD-KIT-agents.md` A8-067 (B5 combination rules); `ACC-O3` O3-44 (parallact l.1507-1894). And X-273
  l.2803 (appendix N).
- In the field: a ladder of three: concatenate the two diffs; git merge, a conflict counting as failure; a merger
  model after the fact; a run passes if any does. The merger named in appendix N is
  "CooperBench/Qwen2.5-Coder-0.5B-Merge-Resolver" (l.2803): a model of half a billion parameters, not a session of
  the working model. Sizes (pass %, concatenate / merge / reconciler): Opus, contradictory: unaware 10 / 14 / 16;
  partner's requirement known 38 / 50 / 56, where merge over concatenate (+6 instances, p = 0.031) is the only
  listed difference below 0.05, and the reconciler over merge is at most +5 (p = 0.062); complementary unaware 51 /
  54 / 54. Open-weight mean: contradictory unaware 7 / 9 / 19, the reconciler over merge significant in 4 of 6
  configurations; sync points 9 / 13 / 27 (5 of 6); complementary unaware 41 / 44 / 52. Of the failures where each
  half passes and no combination does, 98 % give a merge conflict; 53 % of complementary failures merge cleanly and
  differ on a name, a signature or a data shape (A8-068, in S3a-8).
- In the kit: the landing of two proposals on coupled text that were made with no owner settled.
- Law carried: none. The statement with its size: joining afterwards recovered 6 to 12 points where the halves were
  made unaware, and left 30 points or more to the one-hand form.
- Condition carried: the reconciler measured is a very small model working on conflicts in text. A join by a
  session of a strong model was not measured there; SWE-AF's Merger reads intent (S3a-5) and gives no size.
- Size carried: as above; none computed for the kit.
- Group: 10
- Competes with, depends on: S3a-1, S3a-6 (acting before the join).
- Opened: parallact l.2803. O3-44: account only.

## Failures, checks and loops in systems of several agents (groups 3, 7 and 8)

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

### S3a-16. Nested loops with bounded tries and a wider reach at each level
- From: `ACC-P48` P48-1 (SWE-AF l.3, 26-59), P48-3 (l.73), P48-7 (l.116-153), P48-8 (l.108-112, 155-165), P48-9
  (l.167-176), P48-13 (l.243-259).
- In the field: "concentric control loops with increasing blast radius and decreasing frequency", set against "flat
  retry logic — the same agent retries the same task with no change in strategy, context, or scope". Inner loop,
  coder and reviewer: "up to max_coding_iterations (default: 5) per issue"; a block is "reserved for security, crash
  and data-loss concerns"; it escalates "when the same blocking finding survives the stuck window (three fix
  iterations) or the iteration budget is exhausted". Middle loop, an advisor, "max_advisor_invocations (default:
  2)", with five actions: retry with relaxed criteria ("Dropped criteria become technical debt"), retry with
  another strategy, split, accept with debt, escalate; on its last call the prompt says so. Outer loop, a replanner
  that sees the whole state: continue (skipping what depends on the failed, with failure notes), restructure the
  remaining graph, reduce scope, abort; "if the replanner agent itself fails ... the system defaults to CONTINUE,
  not ABORT". A changed plan is applied in five steps and the levels computed again, completed work counting as
  satisfied; kept: "no cycles, no orphaned dependencies, no lost state". Review of the architecture: "up to
  max_review_iterations + 1 rounds ... If the loop exhausts, the last revision is auto-approved"; "a revision that
  cannot finish costs the revision, not the whole plan". The verify and fix loop: "up to max_verify_fix_cycles + 1
  times". Sizes: "a typical build orchestrates 400-500+ agent invocations across 22 specialized roles". The text is
  an architecture document; it reports no measured outcome.
- In the kit: `TRANSFER.md` group 7 (the way back and the way out) and group 3, point 4 (few tries).
- Law carried: every loop has a cap and an exit upward to a loop of wider reach; when the deciding step itself
  fails, the default is to go on. [mine] the most requests one flagged issue can take before the outer loop:
  (1 + 2) coding loops x 5 iterations x 4 calls = 60.
- Condition carried: none of it is measured; the caps are the makers' defaults. Whether a model can choose among
  the five actions better than a fixed rule is not shown.
- Size carried: the defaults 5, 3 and 2, and 2 or 4 calls an iteration (S3a-18).
- Group: 7
- Competes with, depends on: `TRANSFER.md` section 5, row 4 (back for a computed number of passes, or one or two
  tries and discard): a third form here, a change of strategy or scope before the next try. Row 3: sub-issues and a
  changed plan enter at the level's barrier. List (d).
- Opened: account only.

### S3a-17. Accepted incompleteness written down as typed debt and passed on
- From: `ACC-P48` P48-12 (SWE-AF l.217-239).
- In the field: a relaxed criterion or an accepted gap becomes an item {type: dropped_acceptance_criterion,
  missing_functionality or unmet_acceptance_criterion; the criterion; the issue; severity high, medium or low; a
  justification}; issues that depend on it "receive debt_notes" at the start of every iteration; after a failure
  they receive notes "explaining what was expected vs. what was delivered"; the debt "surfaces in the final PR
  body". No sizes.
- In the kit: `TRANSFER.md` group 7, point 1 (a worker hands back, untouched and named, what it does not do) and
  group 8 (what the record must hold for a successor).
- Law carried: none; a schema of three types and three severities.
- Condition carried: in the field a model decides what is accepted; by what rule the kit would is not given.
- Size carried: none.
- Group: 8
- Competes with, depends on: S3a-16 (two of its five actions make debt); `TRANSFER.md` group 3 (a required
  accuracy per place leaves no room for an accepted gap unless the hand-back names it).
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

### S3a-19. The whole state saved at every boundary; resume; a chain of who made what
- From: `ACC-P48` P48-14 (SWE-AF l.263-279), P48-17 (l.321-372), P48-34 (Codeswarm l.163-175), P48-35 (l.262-326).
- In the field: the full state of the graph is written "at every significant boundary" (after set-up, before and
  after each level, after a split, after a replan, at the end); resume "skips already-completed levels"; the
  reason given: as workflows grow "the probability of some interruption approaches 1", and "a build that takes 30
  minutes and fails at minute 25 must not restart from minute 0". Codeswarm: resume "reconciles router project
  state against durable task branches"; assigned tasks are recovered or reset, workers may be replaced; workers
  write line-by-line mailbox files; and "active-worker recovery now requires a fresh per-worker heartbeat rather
  than weak PID-only evidence", which "prevents dead local swarms from being resurfaced as running after restart".
  Provenance: every call between agents is signed with the caller's and the target's identity, hashes of input and
  output, and a time; the chain lets any output be traced "all the way back to the original goal". No sizes.
- In the kit: `TRANSFER.md` group 8 (state outside the worker); v2's ledger.
- Law carried: after a loss, work resumes from the last boundary: the loss is at most what lies between two
  boundaries (a level there). [mine] where a worker is one request and each landed place is a boundary, the loss is
  at most one place.
- Condition carried: a worker counts as alive by a fresh heartbeat, not by a process still existing.
- Size carried: none in the texts.
- Group: 8
- Competes with, depends on: S3a-4 (levels), `TRANSFER.md` group 8, point 5.
- Opened: account only.

### S3a-20. A small shared store, written at fixed points of the work
- From: `ACC-P48` P48-16 (SWE-AF l.299-317).
- In the field: five keys: conventions of the code (written by the first successful coder, read by all later
  ones); failure patterns ("Last 10 failure patterns with issue context"); bug patterns ("Last 20 common bug types
  with frequency and affected modules"); interfaces per issue (written on completion, read by the issues that
  depend on it: exported interfaces, created files, test status); build health. It is "not a vector database or
  retrieval system — it's a simple key-value store with structured schemas, updated synchronously at known
  lifecycle points", and it is "injected into every coding iteration". Optional; no measured effect.
- In the kit: `TRANSFER.md` group 8, point 1: the slow things a coarse record loses (a naming, a convention) are
  here one key, written once. The interfaces key is a margin made from finished work (S3a-7). The two caps are a
  fixed store (group 9 (b)).
- Law carried: none.
- Condition carried: the entries are written by models; the record wants its facts from programs (group 8, point 6).
- Size carried: caps of 10 and 20. [mine, by R1] text put into every request is paid at every request unless it
  stands in the shared prefix.
- Group: 8
- Competes with, depends on: `TRANSFER.md` group 4, point 9 (what is remembered grows less the more is held).
- Opened: account only.

### S3a-21. A chain of planners that ends in a graph of self-contained work items
- From: `ACC-P48` P48-2 (SWE-AF l.63-98).
- In the field: five agents in a row (requirements, architecture, its review, a sprint planner, issue writers)
  turn a goal into "a dependency graph of work items, not agents. Agents are execution machinery; the DAG is the
  plan". Each item carries acceptance criteria, its dependencies, the files to create and to modify, and guidance;
  the issue writers "fan out in parallel across all issues, writing self-contained issue specs with full context so
  each coder agent can work independently". No sizes.
- In the kit: the cut of `TRANSFER.md` group 1 with models on the default path (v2's part 4); the self-contained
  item is a place's request with its margins.
- Law carried: none.
- Condition carried: every step is a model's; the file lists are a planner's forecast, not a program's finding.
- Size carried: five model stages before any work starts.
- Group: 1
- Competes with, depends on: `TRANSFER.md` section 5, row 11 (who draws the borders); S3a-29 (one planning request).
- Opened: account only.

## What a worker is, what it is given and how it is called (groups 5, 6, 8 and 9)

### S3a-22. Roles with fixed tools and typed outputs; a model per role
- From: `ACC-P48` P48-18 (SWE-AF l.376-419), P48-19 (l.421-466), P48-39 (Codeswarm l.203-238); `ACC-P46` P46-8
  (ADAS l.2165-2167).
- In the field: "22 specialized agents ... Each agent is a reasoner endpoint with typed input/output schemas and a
  defined tool set": planners read only; the reviewer reads and runs but does not write; coder and tester have all
  tools; the synthesiser has none. The model is resolved in order: "runtime defaults → models.default →
  models.<role>"; one runtime's base is a middle model and its synthesiser a small one. Codeswarm resolves a
  worker's runtime and model by five steps, and with a value missing the "launch fails rather than silently running
  with incomplete auth". ADAS: a strong model designs, a cheaper one runs what was designed, "to reduce compute
  cost"; the runs are "the primary expense" ($300 to $500 a search; no token counts).
- In the kit: `TRANSFER.md` group 6, point 1 (b): the least strong-model tokens; CLAUDE.md rule 5's routes [record].
- Law carried: none in the texts; the record's cascade is the law that would size it.
- Condition carried: the role's model comes from a table, not from a measured pass share per kind of place (Q8).
- Size carried: none.
- Group: 6
- Competes with, depends on: S3a-34 (a fast model acting under a slow one).
- Opened: account only.

### S3a-23. A helper called as a tool, in a clean window, returning its last message
- From: `ACC-P48` P48-20 (LangChain subagents l.5-73), P48-22 (l.177-319), P48-26 (l.775-783).
- In the field: a main agent "coordinates subagents by calling them as tools"; by default they are stateless, so
  "each subagent invocation works in a clean context window, preventing context bloat in the main conversation";
  "the main agent can invoke multiple subagents in a single turn"; what returns is the helper's last message. Either
  one tool per helper, or "a single parameterized tool" that takes the task as its message; where the helper has
  the main agent's own abilities, "invoking a sub-agent is really about context isolation ... returns only a
  concise summary". State: fresh at each call, which "runs safely in parallel", or a history kept across calls; a
  helper called from inside a tool cannot have its state read from outside. "For simpler cases with just a few
  tools, use a single agent." Product pages; no measured size.
- In the kit: `TRANSFER.md` group 9 (what a worker is given) and R1: a clean window per call.
- Law carried: none.
- Condition carried: nothing measured. The main agent keeps the whole conversation: it is the long window of R1.
- Size carried: [mine, by R1] a helper spends the sum of its own windows; the caller's window grows by the summary.
- Group: 9
- Competes with, depends on: S3a-11 (what the helper is given and returns); S3a-8 (the orchestrator form measured).
- Opened: account only.

### S3a-24. Waiting on a helper: blocking, or a background job with three tools
- From: `ACC-P48` P48-21 (LangChain subagents l.87-175).
- In the field: a call blocks when "tasks have order dependencies" or a helper's failure is to stop the answer;
  else a background job with three tools: start (returns an id), check status (pending, running, completed,
  failed), get result. The background form has no completion signal of its own: the caller polls or the
  application notifies. No sizes.
- In the kit: `TRANSFER.md` group 5 and its section 4.5 (waiting is by event, not by polling).
- Law carried: none.
- Condition carried: an event needs something outside the model to raise it; the pages leave that to the builder.
- Size carried: [mine, by R1] each poll made by a session costs one more read of its window.
- Group: 5
- Competes with, depends on: S3a-27 (a program routes on completion).
- Opened: account only.

### S3a-25. How a caller learns which helpers exist
- From: `ACC-P48` P48-23 (LangChain subagents l.333-699).
- In the field: names and descriptions are "the primary way the main agent knows which subagents to invoke". The
  list is put in the system prompt, or in the tool's parameter type, for "small, static agent lists (< 10 agents)";
  for "many agents (> 10) or a growing registry" a separate list or search tool is called on demand: "progressive
  disclosure", to "reduce prompt size and token usage". A stated rule of thumb; no measurement.
- In the kit: `TRANSFER.md` group 9 (a): a summary stands for what is far and is opened by a rule.
- Law carried: none; the threshold of ten is the page's.
- Condition carried: a lookup is one more request; whether it saves tokens depends on how prefix reads weigh (Q3).
- Size carried: none.
- Group: 9
- Competes with, depends on: `TRANSFER.md` group 9 (a) (the opening rule).
- Opened: account only.

### S3a-26. Abilities unlocked by a state that a tool writes; one agent set up anew at each step
- From: `ACC-P48` P48-27 (LangChain handoffs l.5-78), P48-28 (l.84-185), P48-29 (l.187-373).
- In the field: "tools update a state variable ... that persists across turns, and the system reads this variable
  to adjust behavior—either applying different configuration (system prompt, tools) or routing to a different
  agent"; its use: "to enforce sequential constraints (unlock capabilities only after preconditions are met)". A
  layer "intercepts each model call and dynamically adjusts the system prompt and available tools", so a step has
  only its own tools. "Use single agent with middleware for most handoffs use cases"; separate agents only for
  special builds, and then "you must explicitly decide what messages pass between agents. Get this wrong and agents
  receive malformed conversation history or bloated context." No sizes.
- In the kit: `TRANSFER.md` group 8, point 4 (a program checks every precondition before a start): what a worker
  can do at a stage is set by a program from the recorded state.
- Law carried: none.
- Condition carried: the state is written by the model's own tool call; in the kit a program writes it.
- Size carried: none.
- Group: 8
- Competes with, depends on: S3a-3 (a limit set by what tools exist, not by an instruction).
- Opened: account only.

### S3a-27. Follow-on work read by a program from a worker's last output and sent to an idle worker
- From: `ACC-P48` P48-36 (Codeswarm l.328-341), P48-37 (l.371-381).
- In the field: prompts are routed by selectors (all, named nodes, the first idle, idle with a reply); routes to
  idle workers "use the router queue and dispatch to the first target node with no outstanding work". The backend
  "inspects task_complete final assistant output and auto-submits any line that matches cross-swarm syntax", which
  "enables self-sustaining multi-swarm workflows where one swarm emits follow-on work for another". No bound on
  such chains is given; no sizes.
- In the kit: work found while working, added at once (`TRANSFER.md` section 5, row 3), here by a fixed syntax in
  the worker's last output.
- Law carried: none.
- Condition carried: only lines in that syntax, only in the final output: a program can read it without a model.
- Size carried: none.
- Group: 2
- Competes with, depends on: `TRANSFER.md` group 2, point 5 (the set of places closed while a round runs).
- Opened: account only.

### S3a-28. Tokens counted by kind, by model, at three levels
- From: `ACC-P48` P48-40 (Codeswarm l.240-258). And X-273 l.2811-2815 (appendix N), read here.
- In the field: usage is "model-aware"; each model has prices per million for input, cached input, output and
  reasoning output; totals stand at swarm, task and project; totals over several models are labelled "mixed".
  ParallACT's one number: effective tokens = input + cache-write + 0.1 x cache-read + 5 x output, weights that
  "approximate Claude Opus 4.8's per-token rates" (S3a-8); across harnesses the cache-write term is left out, being
  "not reported for every model", and one harness "reports no cache reads, so all of its input counts as fresh"
  (l.2811-2815).
- In the kit: `TRANSFER.md` group 6, point 2 (a run reported against its target) and Q3.
- Law carried: effective = the sum over kinds of weight x tokens. A price list's weights (1, 1, 0.1, 5) are a first
  guess for Q3; how the plan's meter weighs each kind stays unknown [record].
- Condition carried: the counts depend on what the harness reports; two harnesses were not comparable there.
- Size carried: [mine] under those weights the one-agent run of S3a-8 (197.6 K effective) is 43 % re-reads of the
  cache (0.1 x 854.8 = 85.5), 37 % output (5 x 14.6 = 73.0), 19 % cache writes (37.7), under 1 % fresh input (1.4).
- Group: 6
- Competes with, depends on: `TRANSFER.md` section 6, item 1 (the four small runs that measure Q3).
- Opened: parallact l.185, 2811-2815, table 18 (l.2223-2344). P48-40: account only.

## Planning at once, starting early, and the serving side (groups 1, 2, 5, 7 and 9)

### S3a-29. The whole graph planned in one request, independent calls run at once; the law of its latency
- From: `ACC-O3` O3-17 (LLMCompiler l.172-418, 810-815), O3-19 (l.419-426), O3-21 (l.440-535), O3-22 (l.167-169,
  791-801, 869-879), O3-23 (l.817-918), O3-25 (l.1043-1066), O3-26 (l.1067-1069).
- In the field: a planner writes every call of a question in one plan, later calls taking earlier outputs by
  reference ("$id"); a fetching unit starts each task when what it depends on is done; the step-by-step agent makes
  one model call per tool use. The planner's rules: "Each action MUST have a unique ID, which is strictly
  increasing"; "Ensure the plan maximizes parallelizability"; "Only use the provided action types"; a join is the
  last action (O3-25). Law (O3-23): step by step T_R = sum over i of [T_P(P_i) + T_E(E_i)]; planned T_C = sum over
  i of T_P(P_i) + max over k of T_E(E_k); the speed-up T_R / T_C lies between about 1 (planning dominates) and N
  (execution dominates and the N tasks are equal); "it is crucial to (i) reduce the planner overhead and (ii)
  minimize the occurrence of stragglers". With the plan streamed, a task starts as soon as its line is written
  (O3-22). For calls that depend on each other the whole graph is planned once, against one model call per layer
  for a provider's parallel calling, which "plans only immediate parallelizable tasks" (O3-19). Sizes (input /
  output tokens per question, step by step then planned): 2,900 / 120 and 1,300 / 80 (two calls at once); 20,000 /
  230 and 2,800 / 115 (eight); 46,000 / 470 and 9,200 / 340 (search with arithmetic that depends on it). Latency:
  7.12 to 3.95 s (1.80x); 20.47 to 5.47 s (3.74x for eight-way work); 35.90 to 16.69 s (2.15x). In the eight-way
  case the planner (1.88 s) and the final answer (1.62 s) are "more than half" of the latency, and the slowest
  search takes 1.13 s against a mean of 0.61 s. Streaming gains 1.01x, 1.03x and, where tools are long, 1.30x.
  Looking before deciding (a web shop, O3-21): all ten found items opened at once, then one chosen: 48.2 % success
  in 10.48 s, against 19.8 % in 5.98 s step by step and 38.0 % in 1,066 s for a tree search of up to 30
  trajectories. Conditions: the latency law is stated for independent calls only; one benchmark was built so that
  every search succeeds, to measure decomposition alone (113 questions, 2 to 5 tasks at once; O3-26); the planner's
  examples "only include plans, not observations".
- In the kit: R1 as measured by others on tool-calling jobs: a loop that re-reads its growing history, against one
  planning request and calls at once. Groups 1 and 2 of `TRANSFER.md`.
- Law carried: T_level = T_plan + max over k of T_piece(k) + T_join; the gain over one line is at most N and falls
  toward 1 as T_plan + T_join grows against the slowest piece. P_i becomes what a model still plans (after a
  program's cut: the spanning piece); E_k the pieces; the "max" is the term the record's lap rule (group 2,
  point 4) acts on.
- Condition carried: the field's E_k are tools without side effects; a piece of code is itself a model request, so
  T_E is a request's time (Q13) and each E_k costs tokens.
- Size carried: [mine] input tokens, step by step over planned: 2.2, 7.1 and 5.0 times for 2, 8 and 2 to 5 calls:
  the factor grows with the number of calls one loop strings together (Q6 for jobs of this kind).
- Group: 1
- Competes with, depends on: S3a-31 (planning in rounds), S3a-21 (a chain of planners), S3a-33 (starting early).
- Opened: account only.

### S3a-30. The step-by-step loop's two failures: stopping early and repeating; where failures fall once the plan is right
- From: `ACC-O3` O3-18 (LLMCompiler l.410-416, 633-786, 1014-1042), O3-24 (l.803-805).
- In the field: the sequential agent (i) stops calling tools before it has what it needs and answers on a partial
  basis; (ii) repeats the same call, "often leading to infinite loops or exceeding the context length limit".
  Sizes: on a task of eight searches about 85 % of step-by-step runs stop before all eight, the planned form
  completes all eight in 99 %; added prompts lift the first from 68.60 to 72.47, "an imperfect solution"; "the
  earlier it stops, the greater the decline in accuracy". About 10 % of runs on another task take more than four
  calls and reach under 10 % accuracy (about 50 % when planned); 20 % of runs on a third show repeated calls; 5 %
  still loop after the added prompts; 15 % for another sequential agent. What a fixed plan loses: the retry with
  another name that helps in the three-call cases, under 3 %. Failures of the planned form (10.6 % of runs):
  planner 8 %, executor 64 %, final answer 28 %; planner errors "only 3 instances in total". Giving each tool
  "only relevant contexts" leaves slightly fewer executor and answer failures. Named and not tested: a structured
  scratchpad "rather than simply appending observations".
- In the kit: `TRANSFER.md` group 7, point 3 (the end of a pass by a law); the same two kinds as S3a-13's step
  repetition (15.7 %) and ending too early (6.2 %), here in one agent's loop.
- Law carried: none.
- Condition carried: retrieval and arithmetic tasks, models of 2023.
- Size carried: with the list of calls fixed before the work, both kinds fall to about 1 %; the price is the under
  3 % of cases that needed a retry the plan did not foresee.
- Group: 7
- Competes with, depends on: S3a-31; S3a-16 (caps).
- Opened: account only.

### S3a-31. Planning in rounds: plan what can be planned, end with a join, plan again with the results
- From: `ACC-O3` O3-20 (LLMCompiler l.432-439, 1014-1019, 1053-1092).
- In the field: where later tasks cannot be planned before earlier results exist, the planner plans one iteration
  and ends it with the join, which is called "(a) if the answer can be determined by gathering the outputs from
  tasks ... (b) if the answer cannot be determined in the planning phase before you execute the plans"; it is then
  called again with the results. "The Planner is limited to planning only within one iteration at a time"; "solving
  this problem with a single static graph is not feasible". Sizes: a number game run as a tree search (per round 5
  proposers, 5 evaluators, a top-5 selection, the join): 75.33 % in 83.6 s against 74.00 % in 241.2 s for the same
  search done in sequence (2.89x).
- In the kit: the round of `TRANSFER.md` group 2, point 5: the set of places is fixed when a round starts and what
  is found waits for the next.
- Law carried: a round is one plan, its pieces at once, one join; the number of rounds is the depth of what cannot
  be known beforehand.
- Condition carried: the later work truly depends on earlier results. Where it does not, S3a-29's one plan holds.
- Size carried: 2.89x at equal success, one case.
- Group: new: when the plan is made
- Competes with, depends on: S3a-16 (a plan changed during the run by a replanner, on failure); `TRANSFER.md`
  section 5, row 3.
- Opened: account only.

### S3a-32. The next step started on a guess and kept only on a match
- From: `ACC-P46` P46-16 (speculative actions l.28-137, 182-325), P46-17 (l.103-109, 320-325), P46-22 (l.334-414),
  P46-23 (l.416-472, 928-935, 1177-1193), P46-24 (l.474-498, 937-981).
- In the field: every step of an agent is a blocking call. While the real call of step t runs, a faster guesser
  proposes k responses; for each, the implied next call is started ahead and kept under the call as key; when the
  real response comes and the next call is issued, a hit only waits for what was started: "validation, not waiting,
  is the critical path". Assumption 1: the guess implies the true next call with probability p > 0. Assumption 2:
  "pre-launched calls that do not correspond to the realized trajectory have no externally visible side effects (or
  can be rolled back)" [opened X-308 utf8 copy l.113]. Three devices keep the result that of the sequential agent:
  guards that confirm equivalence before commit, "only idempotent, reversible, or sandboxed speculative side
  effects", and repair paths; "speculation must be limited to cases where mispredictions are reversible". Guessers:
  smaller models, the same model with less prompt and reasoning, rules of the domain. Sizes: a board game, 3
  guesses: 54.7 % of rounds guessed, 19.5 % of time saved (5 runs, 30 steps); a dialogue agent: 22 to 38 % of the
  calls of the user's next request guessed, in 2 to 3 s against about 30 s of typing; a retrieval agent: the next
  call matched "up to 46% of the time" with three guesses under strict matching, where "stronger models often yield
  lower accuracy" because their calls vary more. Conditions: where the guessed state is trivial "little
  acceleration is realized"; latencies vary from run to run.
- In the kit: `TRANSFER.md` section 5, row 5 (starting on what is not yet checked): while the check of one place
  runs, the place that builds on it is started on the guess that the check passes.
- Law carried: commit if and only if the call started ahead equals the call the real result implies.
- Condition carried: assumption 2 is met where proposals are made in copies and a program lands. Assumption 1 in
  the kit [mine]: the guess is "it passes", so p is the pass share q (Q8) and no guesser is needed; the match is
  strict: the earlier place landed exactly as written.
- Size carried: in S3a-33.
- Group: 2
- Competes with, depends on: `TRANSFER.md` group 3, point 5 (a writer does not outrun the first look); S3a-33.
- Opened: X-308 utf8 copy l.113. The rest: account only.

### S3a-33. The laws of starting early: breadth, its ceiling, its token cost, how many branches, depth
- From: `ACC-P46` P46-18 (speculative actions l.294-309, 832-923), P46-19 (l.570-602, 1120-1173), P46-20
  (l.604-669, 1255-1388), P46-21 (l.671-690, 1390-1491).
- In the field: one step ahead with k branches: p(k) = 1 - (1 - p)^k. With the guesser's latency exponential at
  rate alpha, the real call's at rate beta < alpha, steps independent: expected time over sequential time tends to
  1 - [p(k) / (1 + p(k))] [alpha / (alpha + beta)] for long runs; a hit leaves the next step with no window of its
  own, so hits cannot follow one another; hence "an upper bound of 50%, occurring when p = 1 and alpha = infinity"
  [opened utf8 l.225]. Tokens (P46-19): the extra over sequential tends to k~ - (k~ + alpha/(alpha + beta)) p(k) /
  (1 + p(k)), k~ being "the number of distinct actions produced across the k speculative branches", duplicates
  being killed; the cost model is a fixed token rate per unit of time, the same for guessed and real work.
  Measured on the board game: 1, 2, 3 guesses give about 31.3, 41.3, 54.7 % of rounds guessed and 11.8, 15.0,
  19.5 % of time saved (the pairs read from a flattened figure; the text states the last pair only), for about 100
  to 180 % more tokens. How many branches (P46-20): with a confidence per branch, add branches in falling
  confidence while Delta* x dq(m; p) >= c, where dq(m; p) = [product over j <= m of (1 - p_(j))] p_(m+1) does not
  rise ("diminishing returns"), c is a branch's cost and Delta* = l - g with g = max over m of [q(m) l - c m] /
  (1 + q(m)); in the experiment a fixed threshold of 50 % gave "the lowest additional token cost" at the latency
  of three fixed guesses. Depth (P46-21): guesses on top of guesses, at most "a/b speculative steps ahead" (a the
  real call's time, b the guess's) [opened utf8 l.536]; time saved ((T - 1)/T) p (1 - b/a); extra cost about
  ((T - 1)/T) [(1 - p)(a/(2b) - 1/2) + p] (the main text's form; the appendix's exact form is garbled in both
  copies and is not carried); the ceiling rises from 1/2 to 1. No experiment of depth is reported.
- In the kit: the size of an early start, for `TRANSFER.md` section 5, row 5.
- Law carried: [mine] for a chain of places, each written in time w and checked in time a_c, the next one started
  when its predecessor's check starts, on the guess "it passes": p becomes q; alpha/(alpha + beta) becomes 1 (the
  guess takes no time); k and k~ become 1. Hits per step tend to q / (1 + q); a hit saves at most the check's
  wait, so the share of the chain's time saved is about [q / (1 + q)] a_c / (w + a_c); a miss throws away one
  written place, so wasted writes per step tend to (1 - q) / (1 + q). The guesser has no counterpart: the kit's
  guess is a constant. For depth, a/b becomes the number of places that can be written during one check.
- Condition carried: steps independent: whether one place's pass says anything about the next along a chain is Q9,
  not known. Reversibility: as S3a-32. The cost law assumes guessed work costs what real work costs: it does here,
  a guessed place being a whole write.
- Size carried: [mine] q = 0.6: a hit on 0.375 of the steps, 25 % more writes; q = 0.9: 0.47 and 5.3 %. Where a
  check lasts as long as a write, 19 % and 24 % of the chain's time. In group 4's terms the same law prices
  variants: only distinct ones (k~) add to the chance, all of them cost.
- Group: 2
- Competes with, depends on: `TRANSFER.md` group 3, point 5; group 4, points 2 and 7 (how many variants).
- Opened: X-308 utf8 copy l.225, 536. The formulas: account only (the reader restored their symbols from that copy).

### S3a-34. Fast provisional actions under a slow authority; two windows of unlike content
- From: `ACC-P46` P46-25 (speculative actions l.500-568, 984-1117), P46-26 (l.1008-1085, 1195-1253).
- In the field: where waiting itself does harm and a later action can overwrite an earlier one, the fast model
  acts at once ("each second") and the slow one, deciding every 10 to 15 s, "simply overwrites any speculative
  action"; its decision "resets the Speculator's context, preventing drift from the validated narrative". The slow
  model's prompt holds "a fully compressed summary of all actions taken during its deliberation window", each "a
  concise (parameter, result) pair"; the fast one sees that summary and "the full, verbose replies from its own
  most recent actions". Sizes (tuning one setting of an operating system): 95th-percentile latency 102.97 ms
  untuned, 54.00 with the slow model alone, 37.93 with both; the best setting reached in 13 s with both, 200 s
  with the slow one alone; the fast one alone ends at a worse setting: it "cannot escape local minima". Tokens
  summed to 200 s (the pairing of rows and times read from a flattened table): slow alone 63,376; fast alone with
  its whole history 2,099,894; both, with the compressed record, 607,877.
- In the kit: `TRANSFER.md` group 9 (what goes into a window): a record of what was tried and what came of it, in
  place of raw replies; and group 6, point 1 (b): a weaker model doing, a stronger one correcting.
- Law carried: the last write wins. No closed form.
- Condition carried: an action that can be overwritten without harm. In the kit that is a proposal in a copy, not a
  landed change.
- Size carried: [mine] from 20 s to 200 s (ten times the time) the tokens of the fast model with its whole history
  grew 76-fold (27,654 to 2,099,894), those of the pair with the compressed record 30-fold (20,504 to 607,877):
  between in step with time (10) and with its square (100), which is R1's sum of growing windows.
- Group: 9
- Competes with, depends on: S3a-22 (a model per role); S3a-11 (state against history).
- Opened: account only.

### S3a-35. The next tool call foretold from patterns mined in traces, its values bound late; the life of a job started ahead
- From: `ACC-P46` P46-29 (PASTE l.407-486, 636-643, 868-903), P46-30 (l.419-537, 644-652), P46-33 (l.885-941).
- In the field: from earlier traces the system mines short recurring sequences (search then visit, edit then run
  the test) and the way a later call's arguments are found in an earlier output. An event is split into a
  signature (stable facts) and a payload (values); a pattern is kept only if its "empirical probability is high
  enough"; "the pattern decides what is likely to happen next, while the current session supplies the concrete
  values". Sizes: "55% of successful file_editor calls are followed by terminal execution, and in 95% of web visits
  the URL is a strict substring of the preceding search output"; on tasks disjoint from the mined ones: first
  guess right up to 27.8 %, one of three 43.9 %, some started job matching the next call 93.8 %; better for
  "compilation/test loops" than for open exploration. A job started ahead is "reused if it has completed and later
  matches, promoted if it is still running when the match arrives, discarded if no match arrives before expiry, or
  preempted if authoritative work needs the resources. Only the first two outcomes can commit a result". It is
  started only if it can run as given, is safe by policy, has enough confidence and expected gain, and fits a
  budget; tools with side effects run dry or against staging "or are not speculated"; such jobs have lower
  priority and are pre-empted first. Audit: 602 actions with possible side effects among over 20,000 started ahead,
  all kept from committing; "no task produces a different final result". Cost: tool latency down 48 % with 1 to 3
  idle cores and 250 MB; the predictor adds under 100 ms.
- In the kit: `TRANSFER.md` group 2 (starts prepared ahead by a program): what follows a written proposal is known,
  so a program can start the check, or prepare its inputs, before it is asked for.
- Law carried: four outcomes of a job started ahead; a result commits only through a real call that matches.
- Condition carried: the field's work started ahead is the running of tools (machine time), not model requests. In
  the kit a check run ahead costs machine time and no tokens; a model request run ahead is S3a-33.
- Size carried: [mine] the field's 55 % (an edit is followed by a run) is 100 % in the kit by construction: every
  proposal goes to its check, so nothing has to be predicted, only started.
- Group: 2
- Competes with, depends on: S3a-36 (what the saved time does downstream); the record's machine limit (Q11).
- Opened: account only.

### S3a-36. Shortening one stage moves the bottleneck; returning work released by gain per unit of pressure
- From: `ACC-P46` P46-27 (PASTE l.27-227, 316-346), P46-28 (l.214-346), P46-31 (l.439-612, 653-661), P46-32
  (l.663-865).
- In the field: generation and tool run form one serial path; tools take 45 to 57 % of an agent's end-to-end time
  when one request runs alone. Sessions alternate the two phases out of step, so the engine's load swings; faster
  tools make "many sessions become ready for LLM generation earlier and closer together", and the saved time "can
  reappear as bursty LLM arrivals". From 1 to 192 sessions at once "LLM generation time grows by more than 17x,
  while tool execution time changes only modestly"; with tools made twice as fast and nothing else changed, under
  high load the gain is absorbed "and in the worst case makes end-to-end latency worse than the baseline". The
  remedy: sessions "are not released merely because their tools finished"; priority(i) = (ExposedToolGain(i) +
  Aging(i)) / LLMPressure(i, load), and the engine's pressure is held inside a band, P_low <= DecodeLoad + gamma x
  KVLoad <= P_high (no values given). Sizes: tools started ahead alone 419 s end to end with 65 s of queueing,
  "worst"; scheduling alone 342 s; both 270 s with 45 s; at best the mean latency falls 43.5 % and the 99th
  percentile 55.4 %; exposed tool time 34 s against 84 to 89 s.
- In the kit: `TRANSFER.md` group 5, point 3 (the rate set at the bottleneck): making the check side faster sends
  workers back together onto the limit that is read late (the meter) or onto the provider's queue, which the kit
  does not see.
- Law carried: work that returns is released in the order of gain over pressure, inside a band of pressure.
- Condition carried: the field runs its own engine and reads its load. The kit reads the meter and the latency of
  its own requests: what "pressure" is in the kit's terms is not known.
- Size carried: both halves were needed there: 419, 342 and 270 s.
- Group: 5
- Competes with, depends on: S3a-35; `TRANSFER.md` group 5, point 4 (the back-off from the window).
- Opened: account only.

## A harness that is searched for, not written (a new group; with groups 3 and 4)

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

### S3a-38. Evaluation in stages: a cheap screen for all, the dear check for the strong; repeats against noise
- From: `ACC-P45` P45-21 (Darwin Godel Machine l.326-341, 407-437); `ACC-P46` P46-6 (ADAS l.191, 1284, 1621, 2167);
  `ACC-O3` O3-1 (AFlow l.310-321, 679-727); `FIELD-KIT-learning.md` A8-006 (D4 mechanism 1), A8-043 (D17
  mechanism 4).
- In the field: "we evaluate the coding agent on more tasks when we are more confident that it is a relatively
  strong performer": 10 tasks (can it still edit code), then 50 more, then 140 more only with "over 40% success ...
  and ranks among the top two performers in the archive"; the 40 % is "a heuristic chosen based on the noise
  observed in preliminary runs" (P45-21). Small validation sets are run five times "to reduce the variance from the
  stochastic sampling"; results are reported on a set held back (P46-6). A split of 1 to 4 between validation and
  test; each candidate run 5 times on validation, the mean and spread shown to the optimiser; validation narrowed
  to the instances whose scores vary (threshold not given) (O3-1). The line-design course: total time is time per
  iteration times iterations; the time per iteration falls by "using analytical models rather than simulations"
  and "using coarser approximations in early iterations and more accurate evaluations later" [opened line_opt
  l.76-77]; "exact optimality is not necessary, especially since the parameters are not known perfectly" [opened
  l.25]; "a search might find a local, rather than the global, optimum" [opened l.440]. The recommender page: a
  first stage "reduces billions of videos down to hundreds or thousands" [opened google-recsys l.119], a second
  ranks them with "a more precise model" [opened l.127], a third applies further constraints.
- In the kit: the funnel of `TRANSFER.md` group 4 and the order of looks of group 3; and the size of the kit's own
  measurements (list (e)).
- Law carried: score a candidate on n1 cases; go on to n2 only if its score is over a threshold and its rank within
  the best r; repeat each evaluation enough times that the spread is known.
- Condition carried: outputs vary from run to run, so one evaluation does not rank two near candidates (S3a-39).
- Size carried: 10, 60, 200 with a threshold of 40 % and r = 2; 5 repeats.
- Group: 4
- Competes with, depends on: S3a-37, S3a-39.
- Opened: line_opt l.25, 76-77, 440; google-recsys l.119, 127. The three agent texts: account only.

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

### S3a-40. What the searches put into a coding agent: several candidates, a check that runs, a ranking, few retries
- From: `ACC-P45` P45-24 (Darwin Godel Machine l.445-455, 1662-1759, 2293-4477); `ACC-P46` P46-12 (ADAS l.156-184,
  1300-1618), P46-13 (l.1659-1823), P46-14 (l.1829-2079), P46-15 (l.192-201, 1144-1268, 1653-1654); `ACC-O3` O3-7
  (AFlow l.428, 620-663, 860-893, 1325), O3-11 (l.440-461, 806-893).
- In the field: from an agent with a shell and a whole-file editor the search added, in order (P45-24): a check
  that a patch is valid (not empty, not test files only) with up to 3 attempts, each from the base commit and told
  why the last failed; viewing by line range; replacing one exact string, with no write if it is absent or
  repeated; on a window-length error a summary of the older messages with the last 2 kept; 3 candidate patches,
  regression tests on each, a tie-break call only among equal best scores; later attempts shown the earlier
  patches with their test results and asked for "a different approach"; an early stop when all tests pass; the
  note "Recent changes caused regressions. Consider reverting some changes". ADAS's best agent (P46-12): 5
  candidates at temperature 0.8, kept if they pass at least one example; feedback from three role experts; up to 3
  refinements, each kept only if it still passes; sorted by examples passed; the answer written from the top 3.
  Also found there: four experts criticising each other (12 critiques) before a decision; a split into sub-problems
  dealt to experts in turn (P46-13, P46-14). AFlow's final forms (O3-11): 5 solutions, an ensemble, a programmer's
  check; or 3 solutions, an ensemble, a test, one fix; its given operators: a test loop of up to 3, a programmer
  of 3 tries with a 180 s limit; without operators the search still built an ensemble (93.1 %) (O3-7). The
  hand-made forms they started from: 5 answers and a vote; refinement up to 5 times with an early stop; two rounds
  of debate (P46-15). Condition: each form needs a check that runs to filter and rank; "cost and performance are
  not strictly correlated".
- In the kit: `TRANSFER.md` group 4, points 1, 2, 4 and 6 (variants over a check that exists first; losers kept)
  and group 3, point 4 (few tries).
- Law carried: none. Three searches that started apart ended on the same shape with like numbers: 3 to 5
  candidates, at most 3 retries, each retry from a clean base.
- Condition carried: found on benchmarks with tests; the numbers are where those searches stopped, not optima.
- Size carried: [mine] by the record's M = ln(1 - P) / ln(1 - q), 3 independent candidates give P = 0.95 at
  q = 0.63 and 5 at q = 0.45: the searches' 3 to 5 are what that law gives for pass shares in that range.
- Group: 4
- Competes with, depends on: `TRANSFER.md` section 5, row 4 (tries) and row 1 (which attempt is kept); S3a-9.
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

## The learning bank: queues with returns, stock and price, limits of control, patterns, judgment (groups 1, 3 to 7)

Gallager is `kit-redo-2026-12-07\kit\D-learning\D1-2-gallager-6262\mit6_262s11_chap06.txt`; "zukerman", "line_opt",
"probability", "shi_b", "shi_c", "boyd", "crilly", "limits" and "robperf" are the texts of the same folder's D1-2,
D4-6, D10, D9 and D15 sub-folders; "heuer", "azure-pipes", "azure-bulkhead", "google-recsys" and "gregg" are in
`kit-arch-2026-12-01\D\text\`; "ulrich" is the PDF in `...\D\raw\`, read through pdftotext (its line numbers are
those of that output).

### S3a-43. Stations to which work returns: the load on each, the product form, what the proof needs
- From: `FIELD-KIT-learning.md` A8-001 (Gallager s.6.7; Zukerman s.20.1), A8-002 (one station with feedback),
  A8-003 (closed network), A8-004 (several servers), A8-005 (the proof); `ACC-Q1` Q1-3 (Gallager l.1166-1364), Q1-4
  (l.1366-1428), Q1-5 (l.1430-1532), Q1-6 (l.1476-1523, 2244-2256, 2616-2647), Q1-9 (l.2587-2816), Q1-10 (Zukerman
  l.5393-5445, 5906-5988), Q1-20 (l.7766-7887).
- In the field: k stations with exponential service at rate mu_i; work from outside arrives at station j as a
  Poisson stream of rate r_j; work finished at i goes to j with probability Q_ij, and "a departure from node i can
  re-enter node i" [opened Gallager l.1585], or leaves. The choices of the next station are "IID, independent of
  the customer routing at other nodes, independent of all service times" [opened l.1594-1596]; the order of service
  "really makes no difference ... since the customers are statistically identical" [opened l.1604-1606]. Law
  [account; exercise 6.24, quoted in Q1-9, restates it]: the rate into each station solves lambda_j = r_j + sum
  over i of lambda_i Q_ij; with rho_j = lambda_j / mu_j < 1 everywhere the joint state is a product of
  single-station forms, p(m) = product of (1 - rho_i) rho_i^m_i; mean number rho_j / (1 - rho_j); mean time
  through the network (sum of the mean numbers) / (sum of the r_j). One station whose work returns with
  probability p: lambda = r / (1 - p); the same follows from one longer service, a geometric sum of passes
  (Zukerman, homework 20.1 [opened l.15066]). With returns the flows inside are not Poisson ("a burst of many
  feedback arrivals ... Clearly, this is not a Poisson process" [opened Zukerman l.14904]), yet the product form
  holds and the stream that leaves is Poisson, in steady state only (Q1-4, Q1-6, Q1-20). The argument for stations
  in a row fails as soon as there is "any cycle" (Q1-5). The proof guesses the process run backwards and checks it;
  it "verifies a guess; it does not produce one" (Q1-3, Q1-10). Several servers a station keep the form (A8-004,
  Q1-9). A closed network of M items depends only on relative loads; its constant is "tedious to calculate"
  (A8-003). Sizes (a worked case): outside rates 20 and 24 a second, total rates 100 and 80: the stations carry 2.3
  and 1.8 times what enters; a mean time of 100 ms through the network needs a service rate of 134.2 against 100
  for bare stability [opened Zukerman l.15236]. Cannot: a route that depends on how often an item has passed;
  finite room; the product form holds at one instant only.
- In the kit: `TRANSFER.md` group 7, point 4: the load on the check when failed places return.
- Law carried: lambda_check = r / (1 - f); for several stations (write, check, whole check) the traffic equations
  with Q_ij the measured shares of places going from i to j. Stations are the kit's slots of each kind, items the
  places, p the share f that fails a check.
- Condition carried: the load law is conservation of flow and holds whatever the arrivals. The forms for queue
  and time need Poisson arrivals, exponential service and routing without memory: the kit releases places in
  rounds, a program's check takes near-constant time, and "one or two tries, then discard" is routing by history,
  which is "outside the model". So the queue forms are a guide to shape, not a size.
- Size carried: 1.43 at f = 0.3 and 2 at f = 0.5 (the record's). From the worked case: holding a mean time took a
  third more service rate than stability alone.
- Group: 7
- Competes with, depends on: S3a-44, S3a-45 (the station laws it is a product of); S3a-47.
- Opened: Gallager l.1534-1638 whole; zukerman l.14904, 15066, 15236. The equations: account only.

### S3a-44. One station: everything grows as 1 / (1 - rho); sizing for a mean or a percentile
- From: `FIELD-KIT-learning.md` A8-010 (D5 mechanism 2); `ACC-Q1` Q1-1 (Gallager l.1049-1128), Q1-12 (Zukerman
  l.6197-6394), Q1-13 (l.6260-6685), Q1-15 (l.6457-6574), Q1-16 (l.6584-6623), Q1-17 (l.6687-6728), Q1-18
  (l.7380-7763), Q1-19 (l.7632-7678), Q1-21 (l.7889-7954), Q1-22 (l.7956-8012), Q1-23 (l.8014-8069), Q1-25
  (l.8223-8265).
- In the field: Poisson arrivals at rate lambda, one exponential server at rate mu, rho = lambda / mu < 1: the
  number present is geometric, (1 - rho) rho^i; mean number rho / (1 - rho); mean time 1 / (mu - lambda); mean
  wait rho / (mu - lambda); P(time > t) = e^-(mu - lambda)t; all "approach infinity as 1/(1 - rho)" (Q1-1, Q1-18;
  two texts, the same forms). The busy share of any stable single server is lambda / mu (Q1-12). Mean number =
  arrival rate x mean time, "applicable to almost any queueing system" in steady state (Q1-13). Poisson arrivals
  see the time average; not so when arrivals depend on the queue (Q1-16). Those who wait, wait 1 / (mu - lambda)
  (Q1-19); the busy period is 1 / (mu - lambda) (Q1-21). Sizing: for a required mean time D the least rate is
  mu* = lambda + 1 / D, and no rate meets a D below one service time (Q1-22); for "no more than a share alpha
  later than t", mu* = lambda - ln(alpha) / t (Q1-25). At a fixed mean time rho = 1 - 1 / (mu D) goes to one as
  the server grows faster: at rho = 0.952 a fast link still has a mean time of 10^-5 s (Q1-23). Carried work =
  offered work x (1 - blocked share); a capacity in bits becomes a service rate on division by the mean item
  size (Q1-15, Q1-17).
- In the kit: `TRANSFER.md` group 5: any stage that takes one at a time (a landing program, a whole check, the
  one hand on a spanning piece).
- Law carried: mean time at a serial stage 1 / (mu - lambda); for a target D, mu at least lambda + 1 / D. mu is one
  over the stage's time per item; lambda the places reaching it per unit of time, with S3a-43's factor.
- Condition carried: Poisson arrivals and exponential service are not the kit's (S3a-43). Little's formula and the
  busy share need steady state only; a job starts and ends empty, so they describe its long middle (the record
  says the same of group 5).
- Size carried: [mine, for illustration] 2 places a minute with f = 0.3 send 2.86 a minute to the check; a mean
  time of one minute at a single slot needs 3.86 checks a minute: a check of at most 15.5 s, the slot busy 74 %.
- Group: 5
- Competes with, depends on: S3a-45 (more slots in place of a faster one).
- Opened: account only (Q1-1 and Q1-18 are two readers' restorations of the same formulas from two texts).

### S3a-45. Several servers on one queue: the chance of waiting, the number of servers, what pooling saves
- From: `ACC-Q1` Q1-2 (Gallager l.1129-1164), Q1-24 (Zukerman l.8071-8221), Q1-27 (l.9968-10067), Q1-28
  (l.10070-10259), Q1-29 (l.10207-10280).
- In the field: with offered load A = lambda / mu on k servers (A < k), the chance that all are busy is C_k(A) =
  (A^k / k!)(k / (k - A)) pi_0, and the mean wait C_k(A) / (k mu - lambda), "the ratio between the probability of
  having all servers busy and the spare capacity of the system". Table (A, k, C): (20, 30, 0.025), (100, 117,
  0.064), (500, 527, 0.158), (1000, 1029, 0.262). Two servers: C_2(A) = A^2 / (2 + A). The number of servers is
  found by stepping k until the bound is met; an exercise sets the error "if they have half the traffic load they
  need half the number of beds", with the hint that the spare servers grow as the square root of the number (the
  root sign is the reader's restoration). Pooling (Q1-24): one server for N streams at the same mean time needs
  mu* = mu + (N - 1) lambda, less than N mu; the saving is ((N - 1) / N)(1 - rho) of the capacity, rising with N
  and never above 1 - rho; for two streams "half of the server idle time ... can be gained back"; 100 users need
  100.02 in place of 102 units.
- In the kit: `TRANSFER.md` group 7, point 4: how many check slots; one pool of slots or slots per area.
- Law carried: mean wait at the check = C_k(A) / (k mu - lambda), with A the check load in units of one slot.
- Condition carried: as S3a-44.
- Size carried: [mine] two slots: at A = 1, C = 1/3 and the mean wait is a third of a check; at A = 1.5, C = 0.64
  and the wait 1.3 checks. Four slots each half busy, pooled: 37.5 % of the capacity saved at the same mean time.
- Group: 7
- Competes with, depends on: S3a-53 (partitions give that saving up): list (d).
- Opened: account only.

### S3a-46. No room to wait, blocking, a server that slows as its queue grows, work that needs several things at once
- From: `ACC-Q1` Q1-7 (Gallager l.712-765), Q1-8 (l.2533-2548, 2817-2857), Q1-14 (Zukerman l.6424-6454,
  6576-6582), Q1-30 (l.10629-10760), Q1-31 (l.15254-15341).
- In the field: under congestion a system makes arrivals wait, or turns them away ("blocked and cleared"), or
  both (Q1-14, Q1-8). With rates that depend on the number present ("capacity is added ... and/or traffic is
  throttled back as queue size increases") pi_i = rho_i pi_(i-1), rho_i = lambda_(i-1) / mu_i; the share of
  arrivals lost is lambda_k pi_k / sum of lambda_i pi_i, which is not the share of time full unless arrivals are
  constant (Q1-30). A server that "becomes increasingly rattled and slow as the queue builds up" (rate 2^-i with i
  present): "the number of transitions per unit time goes to 0" and the process "can not be viewed as having any
  sort of steady state" (Q1-7). A call that needs a free circuit on every link of its route is blocked with
  1 - product of (1 - B_i); the links' loads are thinned by blocking elsewhere and the whole is solved by
  iteration, under the assumption that links are independent; no guarantee that it converges is given (Q1-31).
- In the kit: `TRANSFER.md` group 5 (admission, overload). Three carryings. Throttling starts as the queue grows
  is the state-dependent station, which keeps a steady state. A start that needs several things free at once (a
  slot, a check slot, room under the meter) is the route over several links. And [mine, by R1] a session that
  takes its queued items into one growing window is a server whose rate falls with the load it has taken on.
- Law carried: blocked share of starts = 1 - product over the needed resources of (1 - B_i); arrival rates lowered
  with the queue: pi_i = rho_i pi_(i-1).
- Condition carried: the third carrying is of the rate's direction only: the field's server slows with the number
  waiting, a session with the number already done. Independence of the resources: not known.
- Size carried: none.
- Group: 5
- Competes with, depends on: S3a-36 (release by pressure), S3a-53.
- Opened: account only.

### S3a-47. Where formulas stop: the size of the state space, simulation without time, where to sample
- From: `ACC-Q1` Q1-11 (Zukerman l.5811-5873), Q1-26 (l.8267-8332), Q1-32 (l.15344-15486).
- In the field: a network's state is a vector and the states multiply: 49 cells of 23 channels give 24^49 states,
  "computationally prohibitive"; successive substitution serves when the state space is "large but finite". For
  numbers present and for blocking, the chain is simulated without time: each step is an arrival with probability
  lambda / (lambda + I(Q) mu), and the queue is recorded just before each arrival; recording after it breaks the
  rule that arrivals see time averages and never sees an empty queue; the method gives no measure of time. For a
  network of loss stations: draw the kind of event from the competing total rates, then the station.
- In the kit: the runnable model of a design [record: the owner's ruling that a design is shown as stocks, flows
  and loops with a model that runs] and CLAUDE.md rule 7 (a parameter is computed).
- Law carried: sample the state at arrival instants (before the arrival is added) when arrivals are Poisson.
- Condition carried: the kit's arrivals are not Poisson (S3a-43), so even this sampling rule has to be checked in
  the model; an estimate from a simulation is an estimate [record: the owner's ruling].
- Size carried: none.
- Group: new: how the kit's sizes are computed
- Competes with, depends on: S3a-43 to S3a-46 (the closed forms), S3a-49.
- Opened: account only.

### S3a-48. A stage that fails and recovers; the stock held ahead of it; where buffer room goes
- From: `FIELD-KIT-learning.md` A8-008 (D4 mechanism 3), A8-009 (D5 mechanism 1), A8-011 (D5 mechanism 3).
- In the field: a machine goes down with probability p a step and comes back with r: it is up a share r / (r + p)
  and its mean rate is mu r / (r + p); steady state means "the probability distribution stops changing", not the
  system [opened probability l.698]. The hedging point: with surplus x (made minus asked for), "if x < Z, u = mu,
  if x = Z, u = d", nothing above Z, nothing while down [opened l.1562-1565]; the surplus then has density
  proportional to e^(bx) with b = r / d - p / (mu - d), which needs mu r / (r + p) > d; "if Z is changed, the
  distribution shifts without changing its shape" [opened l.2029]; "How do we choose Z?" is left open there
  [opened l.1574]. Buffers: twenty machines, each alone at 0.95, with no buffers make 0.487 a minute [opened
  line_opt l.1004]; a target of 0.88 needs total room 430, or 485 with one machine failing twice as often, or 523
  with one machine twice as long in repair at the same isolated rate [523 opened l.1023]; "Buffer space is needed
  most where buffer level variability is greatest!" [opened l.1288].
- In the kit: `TRANSFER.md` group 5, point 5 and its section 4.5 (Z as a stock of ready places and prepared starts
  held ahead of free slots).
- Law carried: hold Z ready places ahead of a stage that stalls; fill at full rate below Z, at the rate of use at
  Z. A steady stock needs (the preparing stage's rate) x (its share of time up) > the rate of use. mu is places
  prepared per unit of time, d places taken by slots, p and r how often and how long preparation stalls.
- Condition carried: exponential up and down times, continuous material, constant use: none shown for the kit. The
  text gives no Z.
- Size carried: [mine] the line's own figure: twenty stages in a row, each up 95 % of the time and with no stock
  between them, run at 0.487 against 0.95: about half the rate is lost to waits that stock between stages recovers;
  long stalls need more stock than frequent short ones at the same share of time up.
- Group: 5
- Competes with, depends on: `TRANSFER.md` group 2, point 3 (a prepared prefix lapses: stock that costs to hold).
- Opened: probability l.698, 1562-1565, 1574, 2029; line_opt l.1004, 1023, 1288.

### S3a-49. A target turned into a price; the price of a limit; the hard constraint swapped for an easy one
- From: `FIELD-KIT-learning.md` A8-007 (D4 mechanism 2), A8-012, A8-013, A8-014 (D10), A8-025 (D6 mechanism 1),
  A8-026 (D6 mechanism 2).
- In the field: maximise J(N) = A P(N) - costs subject to P(N) >= P^: solve without the target; if it is missed,
  raise A to A' and search on A' until P(N*(A')) = P^; this "is essentially finding the unique Lagrange
  multipliers" [opened shi_b l.514], A' - A being the target's price; worked: A = 1500 misses, A' = 4535.82 lands
  on the target [opened l.424]; of 739 random lines 98.92 % are within 6 % of a search over the surface [opened
  l.1111]. A second priced constraint: a part may not wait longer than a window, or it is "sent back to be cleaned
  again" [opened shi_c l.16]; by Little the window becomes mean stock <= window x rate, which bounds the average
  wait, not the longest; five cases by which constraints bind. The swap (A8-007): least room for a required rate
  is hard, since the search creeps along the constraint and "all steps will be small and there will be many
  iterations" [opened line_opt l.585]; the best rate at a fixed total room is easy, and a one-dimensional search
  on the total finishes it. The general law: with a constraint loosened by u, the best value is at least p*(0) -
  lambda* u; with a large multiplier and a tightened constraint the best value "is guaranteed to increase greatly"
  [opened boyd l.14476]; the multipliers "are exactly the local sensitivities" [opened l.14532]; a constraint that
  does not bind "can be tightened or loosened a small amount without affecting the optimal value" [opened
  l.14578]. A lower bound only; needs strong duality.
- In the kit: `TRANSFER.md` group 6, point 2 (a target per job) and its method, part 5.
- Law carried: a required pass share or time is met by raising the worth A given to a landed place in the
  unconstrained trade against tokens until the target holds; A' - A is what the target costs a place. The window:
  a prefix lapses five minutes after its last hit [record, Q4], so places waiting on it obey mean number <= 5
  minutes x the rate of use, and one past the window pays the prefix again.
- Condition carried: P monotone and concave in the sizes and a fast evaluator of P: the kit has no evaluator yet
  (S3a-47). The window law holds the average, not each place.
- Size carried: [mine] at 2 places a minute on one prefix, at most 10 waiting on average inside the window.
- Group: 6
- Competes with, depends on: S3a-47; `TRANSFER.md` section 5, row 9 (sizes recomputed or held).
- Opened: shi_b l.424, 514, 1111; shi_c l.16; line_opt l.585; boyd l.14476, 14532, 14578.

### S3a-50. What a loop on a late reading cannot do; where the reading is taken; how hard the loop can act
- From: `FIELD-KIT-learning.md` A8-027 (D15 a, mechanism 1), A8-029 (mechanism 3), A8-032 (mechanism 6).
- In the field: a designer has "a process with given sensors and actuators" or sensors, actuators and controller
  "designed simultaneously" [opened limits l.61]. A limit that comes from where one measures goes when one
  measures elsewhere (the vehicle steered backwards); delays "cannot generally be avoided by choice of sensor or
  actuator location" and "should be avoided by proper design of the system's computing and communications
  architecture" [opened l.289]. Bounds on the speed of a loop (crossover w, allowed phase lag phi of 30 to 90
  degrees): a delay tau gives w tau <= phi; a slow zero z gives w below about 0.6 z; an unstable mode p gives w
  above about 1.7 p; a mode and a delay together cannot be held by a stable controller if p tau >= 2. Of the same
  kind: "product development projects where the cost initially increases" [opened l.728]. Large signals: what the
  actuators can deliver bounds what can be countered (a tug "could not have helped" [opened l.1537]).
- In the kit: `TRANSFER.md` group 5, point 4 (the set point backed off from a window read with delay).
- Law carried: [mine] a loop that corrects the spend rate on a reading tau old acts no faster than once per 0.64
  tau to 1.9 tau (phi = 1.57 to 0.52 radians). A runaway that doubles in time T (p = 0.69 / T) can be held only if
  tau < 2 / p = 2.9 T. The delay goes only if tokens are counted where they are spent (the kit's own count per
  answer): that is the architecture's answer, not another place to read the meter. The loop's reach is the spend
  rate times the time it takes to stop the workers (the record's 4.2, K5).
- Condition carried: linear, time-invariant loops; not shown for the kit: orders of size only.
- Size carried: [mine] a reading ten minutes old: corrections no faster than every 6 to 19 minutes; a runaway is
  held only if it doubles more slowly than every 3.5 minutes.
- Group: 5
- Competes with, depends on: S3a-36, S3a-54.
- Opened: limits l.61, 289, 728, 1537. The bounds: account only.

### S3a-51. How far a design tuned on one case survives another
- From: `FIELD-KIT-learning.md` A8-033 (D15 b, mechanism 1), A8-034 (mechanism 2), A8-038 (limits of robust design).
- In the field: what is known to vary is swept: a controller designed at one mass, gear and speed, run over the
  range, shows that "a design based on a simple nominal model will give satisfactory control" [opened robperf
  l.124]; what is not modelled is bounded, not swept. Whether two plants are alike is judged with the loop closed:
  two with near-identical open responses give one stable and one unstable loop, distance 0.89 where "1.0 is as big
  as it can get" [opened l.476]; two that look unlike are 0.02 apart. "There is a limit to what can be achieved by
  robust design" [opened l.1637]: past it, settings are chosen by a measured signal that goes with the variation
  ("gain scheduling" [opened l.1644-1646]), with care that switches "do not create undesirable transients"
  [opened l.1649]; or tuned automatically.
- In the kit: `TRANSFER.md` section 4.5, D15 (b): a change is judged on whole jobs, not on a part's own figures.
- Law carried: none in numbers. As rules: sweep the kit's sizes over the kinds of job they will meet; where no one
  setting serves, choose the setting from a measured property of the job.
- Condition carried: linear models; the kit's "plant" is not one.
- Size carried: none.
- Group: 5
- Competes with, depends on: S3a-41 (the same question measured on agents); `TRANSFER.md` section 5, row 9.
- Opened: robperf l.124, 476, 1637, 1644-1649.

### S3a-52. Stages joined by queues: the rate, delivery more than once, what each stage must load
- From: `FIELD-KIT-learning.md` A8-040, A8-041 (D17 mechanism 2).
- In the field: "The filter, pipe, or shared resource with the lowest capacity limits that rate" [opened
  azure-pipes l.39]. A stage can send its result and fail before saying so: "Design each filter to be idempotent
  ... retrying an image-watermarking step shouldn't add another watermark" [opened l.53]; undoing is by recorded
  compensating actions, not one transaction [opened l.42]; "have producers slow down or pause when the pipeline
  can't keep up" [opened l.47]; "Matching data schemas alone don't make steps interchangeable" [opened l.31]; "If
  filters use external state ... Every filter has to load, operate, and persist that state, which adds overhead"
  [opened l.56]. Parallel instances and retries change the order. No sizes.
- In the kit: `TRANSFER.md` groups 1 and 8: stages of programs and one-request workers.
- Law carried: the job's rate is the least of the rates of its stages and of what they share.
- Condition carried: idempotence: a proposal landed twice changes nothing if landing is keyed by content (the
  record's group 6, point 6). The state every stage loads is, for a model stage, its prefix (R1).
- Size carried: none.
- Group: 1
- Competes with, depends on: S3a-36, S3a-54.
- Opened: azure-pipes l.31, 39, 42, 47, 53, 56.

### S3a-53. Partitions, so that one part's exhaustion does not take the rest
- From: `FIELD-KIT-learning.md` A8-042 (D17 mechanism 3).
- In the field: a consumer's resources are split by what they are for (a connection pool per called service): an
  unresponsive service otherwise holds connections until "the consumer can't send requests to any other services"
  [opened azure-bulkhead l.27]; with the split "it only affects the connection pool assigned for that service"
  [opened l.31]. Its cost: "less efficient use of resources" [opened l.59]. No sizes.
- In the kit: `TRANSFER.md` group 5: a share of slots or of the window per area or kind of place.
- Law carried: none in the text. [mine] its cost is the pooling saving given up: ((N - 1) / N)(1 - rho) (S3a-45).
- Condition carried: a failure that holds a resource without releasing it (in the kit: a looping redo, a hung
  check).
- Size carried: [mine] four equal partitions half busy: 37.5 % more capacity for the same mean wait.
- Group: 5
- Competes with, depends on: S3a-45: list (d).
- Opened: azure-bulkhead l.27, 31, 59.

### S3a-54. For every resource: its use, its queue, its errors
- From: `FIELD-KIT-learning.md` A8-044 (D17 mechanism 5).
- In the field: "For every resource, check utilization, saturation, and errors" [opened gregg l.90]; it starts
  from a list of resources (or a diagram with each link's maximum, which can show bottlenecks "before a single
  measurement has been taken" [opened l.121]); what cannot be read is written down as a "known unknown" [opened
  l.196]; use "beyond 70%" can hide bursts in an average [opened l.163]; any queueing and any non-zero error count
  are worth a look [opened l.166]; it "solves about 80% of server issues with 5% of the effort" [opened l.86];
  "the first one you find may be a problem but not the problem" [opened l.174]; caches are left out [opened l.116].
- In the kit: `TRANSFER.md` group 5, point 9. The list [mine]: worker slots, check slots, the landing program, the
  two meter windows, the machine's cores and memory, live cache entries.
- Law carried: none; three questions per resource and the threshold of 70 %.
- Condition carried: averages over an interval longer than the bursts hide them.
- Size carried: [record] the five-hour meter rose 43 points in ten minutes on 8 December: an average over the
  window does not show that.
- Group: 5
- Competes with, depends on: S3a-50.
- Opened: gregg l.86, 90, 116, 121, 163, 166, 174, 196.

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

### S3a-56. An example shown narrows what is made; rugged spaces; how many variants
- From: `FIELD-KIT-learning.md` A8-015, A8-016, A8-017 (D9), A8-022 (D8 mechanism 1), A8-023 (D8 mechanism 2).
- In the field: fixation is "a restricted exploration of the design space due to an unconscious bias resulting
  from prior experiences, knowledge or assumptions" [opened crilly l.281]; designers shown an example repeated its
  features "even when participants received instructions to avoid repeating particular features" [opened l.138];
  its sources are prior solutions and "prior interpretations of the problem and prior methods" [opened l.296]; it
  sits at the problem, the goal, the process or the solution, in a part or the whole. Repetition is not always a
  fault: "persistence (which might be mistaken for fixation) can be important" [opened l.742]. No standard
  measure; students, about an hour, physical products. "Design spaces are rugged, meaning that incremental
  iterative improvement of a design is unlikely to result in finding a great solution. Better solutions are likely
  to be found in territory distant from the starting point" [opened ulrich l.884]. Variety against scale: 25,000
  units cost 737,000 as one shape and 826,000 as two [opened l.998]; in the book's illustration 1, 2, 5, 10
  variants give 1.44, 2.16, 2.24, 2.15 million: a best number near five; "the architecture of the product
  constrains the ways in which the product can be changed" [opened l.1084].
- In the kit: `TRANSFER.md` group 4, point 3 (variants that do not see each other's attempt) and point 2 (how
  many); the searches of S3a-37 are the same statement measured on agents (the archive against the latest only).
- Law carried: none in numbers from fixation; the best number of variants is an illustration, not a law.
- Condition carried: people. Whether a model shown an earlier attempt repeats its features against instruction is
  not measured in these texts; S3a-11 measured the opposite act, S3a-40 shows attempts on purpose.
- Size carried: none.
- Group: 4
- Competes with, depends on: S3a-39, S3a-40 (earlier attempts shown to the next): list (d).
- Opened: crilly l.138, 281, 296, 742; ulrich l.884, 998, 1084 (pdftotext output).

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
