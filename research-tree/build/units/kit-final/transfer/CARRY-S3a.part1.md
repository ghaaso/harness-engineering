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
