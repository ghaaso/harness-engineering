# Group 10

24 blocks, from: S1 S2 S3a S3b S4a S4b S5b S7

### S1-18. Two variants of one base are joined by comparing slices; if the slices of the affected points differ, the changes interfere
- From: P49-80 (Tip 6.2, `tip94.txt` 2663-2715).
- In the field: Horwitz, Prins and Reps: from Base and variants A and B build the three dependence graphs; the
  affected points of a variant are the vertices whose slice differs from Base's (found by a forward slice from the
  directly changed vertices); build a merged graph; "If di[ff]erent slices are found, the changes interfere and the
  integration cannot be performed"; if they do not, test that the merged graph "corresponds to some program", else
  again no integration. Differencing by the same means: "only the program components re[fl]ecting changed behavior
  need to be tested". Sizes: two slices are compared "in linear time of the sum of their sizes". Conditions:
  single-procedure programs; correspondences between vertices "are assumed to be available"; a partitioning technique
  not based on slices "produces more accurate results". (`tip94.txt` 2665-2715 [opened])
- In the kit: a program's test, run when two finished pieces are joined, that says "these two interfere" without
  running the code: compute for each piece the places whose backward slice changed against the base; if a place
  affected by one piece has a different slice after the other is applied, they interfere.
- Law carried: interfere(A, B) iff some point affected by A or by B has, in the merged graph, a slice different from
  its slice in its own variant. No interference and a well-formed merge ⇒ both behaviours are kept.
- Condition carried: met only as far as the map is a dependence graph in the field's sense (S1-9's condition). It
  sees interference through code; it does not see what S1-15 lists as invisible.
- Size carried: linear in the slices compared. No rate of interference is given by the text; S1-43 gives rates from
  human teams.
- Group: 10 (several writers on text that is not independent) and 3 (a look by a program at a pair).
- Competes with, depends on: against running the whole check on every join (the record's section 5, row 6) and
  against the speculative join of S1-43, which does run it. A cheaper, narrower look at the same fault ("belongs to
  two places").
- Opened: `tip94.txt` 2663-2715.

### S1-43. Two lines of work that merge cleanly as text still fail together at a measured rate, and the longer they stay apart the more often
- From: P49-15, P49-16, P49-17, P49-18, P49-19, P49-20, P49-25, P49-27, P49-28 (Brun, Holmes, Ernst and Notkin 2011,
  `kit-arch-2026-12-01/C/crystal/paper.txt` 36-812); P52-34 (the audit's copy).
- In the field: two repositories stand in one of seven relations: same, ahead, behind; and, once diverged: textual
  conflict, merges but fails to build, builds but fails its tests, or clean. A tool performs the merge, the build and
  the tests in the background on clones and reports what it found: "pending conflicts ... are guaranteed to occur",
  not guessed. Sizes: over nine open projects (3.4 M lines, 550,000 versions) 17 % of merges had a textual conflict
  [account]. In the three with runnable tests, at each of 5,355 merges: "76% of merges completed cleanly, 16% ...
  textual conflict, 1% ... build failure, and 6% ... test failure"; "The 266 textual conflicts ... only represent 67%
  of all conflicts" (`crystal/paper.txt` 259-276 [opened]). The next sentence there ("33% of the 399 merges that the
  version control system reported as being a clean merge, actually were a build or test conflict") does not agree
  with those percentages: by them, 7 points of the 83 that merged as text, about 8 %, failed the build or the tests,
  and such failures are about a third of all conflicts [mine]. Persistence: a textual conflict lasted 9.8 days on
  average (median 1.6) and a cleanly mergeable divergence 11 days (median 1.9). Growth: "of all conflict
  relationships ... 93% developed from" the cleanly mergeable state, and "20%" of those states "devolved into a
  conflict"; "Every TEXTUAL relationship could have been prevented by earlier incorporation of others' changes"
  (lines 293-297, 375-390 [opened]). Two cases: a merge clean as text broke a test through a configuration file; a
  merge clean as text failed to compile on a missing type. Conditions: committed work only; a look-ahead of two
  operations; for long builds the report is late; open-source teams of people; the histories do not say what the
  developers knew. [account]
- In the kit: (1) a rate, from people's work, for the fault that belongs to two places: pieces whose texts do not
  meet still fail together. (2) A law of drift: the time two finished pieces stay unjoined is itself a cause of
  conflict. (3) A program step: join every pair of finished, unlanded pieces in a copy in the background and run the
  checks, before either lands.
- Law carried: P(fail together | clean as text) > 0, about 0.08 in that record; P(conflict) rises with the time
  apart (a fifth of clean divergences ended in conflict). "Do not meet" has to be read over build and test
  dependence, not over text.
- Condition carried: people over days, not workers over minutes within one closed round on one base; the drift law
  bears on rounds that stay open while other rounds land, and on the owner's own edits beside a job.
- Size carried: the 0.08 and the third are the field's; for the kit they are the record's Q-less unknown "the share
  of faults that belong to two places" (its section 5, row 6) with a first outside figure.
- Group: 10.
- Competes with, depends on: sharpens the record's group 1, point 3: list (c) 3. The background join competes with
  S1-18 (no run) and S1-46 (one run for many): list (d) 8.
- Opened: `crystal/paper.txt` 252-300, 372-392.

### S1-44. The state of two lines of work is classified by the first of a fixed list that holds, and the state fixes what may be done
- From: P49-21, P49-22, P49-23, P49-24 (`crystal/paper.txt` 404-535).
- In the field: a developer's copy is in the first that holds of: uncommitted, in conflict, build failure, test
  failure, OK; "This is all the information about state that is needed to provide the generally best advice". Each
  relation of S1-43 with each state fixes the possible actions and their results (in conflict: "all operations except
  'merge' are discouraged"). Five kinds of guidance: who made the change; whether the action can be done now or must
  wait; what it will change elsewhere; who is able to do it; and whether someone has already done the fix, so that
  waiting is cheaper. Found by enumerating all situations of three developers over two operations. Sizes: none.
  [account]
- In the kit: a table for the landing program: for each pair of pieces (finished, unlanded) its relation, and from
  it one of: join now, wait for the other to land, discard and regenerate one.
- Law carried: decision = table[relation, state], relation ∈ the seven, state by first match. No rates.
- Condition carried: the field's table is for people who can choose; the kit's actors are programs, so "who is
  capable" and "ease" become "which piece is cheaper to regenerate".
- Size carried: none.
- Group: 10 and 5.
- Competes with, depends on: against v2's split of a failed batch; depends on S1-43 for the relation.
- Opened: account only.

### S2-39. One writer for each item, settled before the run
- From: ACC-P38: P38-64; ACC-P39: P39-10; ACC-C37: C37-16, C37-32, C37-53; ACC-O2: O2-2, O2-19, O2-31; ACC-O2b:
  O2b-46; FIELD-KIT-labsched: A7-031.
- In the field: that two tasks never make the same thing is settled before anything runs. Snakemake: "When two rules
  can produce the same output file, snakemake cannot decide which one to use without additional guidance. Hence an
  AmbiguousRuleException is thrown"; a stated order between the rules resolves it, and that order "is not intended
  to bring rules in the correct execution order" (X-246 1489-1499). AiiDA: "a data node can be created by at most
  one calculation" (X-237 267). WDL: a name declared in a nested scope is reserved "in all of the higher-level
  scopes so that it cannot be reused" (X-257 13807). At run time: "all outputs are deleted before a job is
  executed"; an output marked for update is restored "if the job fails" (X-246 1308, 2233-2267). Spark checks that
  an output directory does not already exist, replaces matching rows "atomically", overwrites only the partitions
  written to, and on finding a second run of one query "will stop the old streaming query run to start the new one"
  (X-261 2266-2276, 4273-4283, 4886-4890, 5096-5106). Nextflow's local cache admits "one reader/writer at a time"
  (X-245 cr:54). Where exclusion is left to run time the field states the price. Dask's lock rests on leases with a
  time-out: "if a lease is timing out, two or more instances could acquire the lock at the same time"; with no
  time-out "the Lock may deadlock in case of cluster downscaling or worker failures"; of a variable shared through
  the scheduler: "Race conditions can occur" (X-241 2443-2649). Such objects "are rarely necessary for common use"
  (account).
- In the kit: `TRANSFER.md` group 10 and the shipped rule "never two writers on one text".
- Law carried: before a round a program shows that no two places write the same text, and refuses the plan
  otherwise (the field's exception); what cannot be separated is given an order or put into one piece. A lease's
  time-out trades two holders against a stuck job: no value excludes both.
- Condition carried: outputs that can be named before the run: met where a place is a fixed span of text; broken
  where a worker may write outside what it was given. The lease dilemma is met on purpose at S2-34's time-out and at
  S2-11's second start: two results for one place are certain there, and what keeps one writer is that neither
  writes: both propose (S2-6) and a program lands one.
- Size carried: none in the field. The sizes `TRANSFER.md` has for sessions stay as they are (its group 10).
- Group: 10.
- Competes with, depends on: S2-11 and S2-34 (they make second holders). Depends on S2-6, S2-36.
- Opened: account only.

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

### S3b-37. A meeting: a lead and members speak in fixed order over a set number of rounds on one shared transcript, each behind its own persona
- From: `ACC-AR4` AR4-1 (X-098 `src/virtual_lab/agent.py` 1 to 64; `prompts.py` 9 to 23), AR4-2
  (`src/virtual_lab/run_meeting.py` 34 to 270; `prompts.py` 159 to 258).
- In the field: an agent is four fields (title, expertise, goal, role) made into one sentence that goes to the model
  as the system message; it has no other state. A team meeting is the list of the lead and the members; the loop
  runs rounds + 1 times and in each pass every agent speaks in list order; before each call the speaker's own
  system message is put in front of the whole shared list (`agent_messages = [agent.message] + messages`), so every
  agent sees every earlier turn in full. The lead opens, "synthesize[s] the points raised by each team member,
  make[s] decisions", and alone writes the closing summary; members "can and should (politely) disagree" and may
  pass. Law: calls per meeting = (1 + members) x rounds + 1. Conditions: the calls run one after another; there is
  no retry, time limit or error handling, so a failed call ends the meeting with nothing saved; no check that a
  member answered, and no vote. Sizes: two agents built in; rounds default 0 in the function and 1 in the opening
  prompt [all account].
- In the kit: several model voices on one question. These entries give the form and its count; no rule for the kit
  follows from them beyond the two statements below.
- Law carried: calls = (1 + m)R + 1, in one line (the share s of the record's group 1 is the whole), with input
  growing as the square of the turns (S3b-56). [mine] Each call begins with a different system message, so under the
  cache's exact-prefix rule (Q4) the shared transcript behind it is not a shared prefix: the field's order, persona
  first and shared text after, is the reverse of the record's group 6 order (most shared first).
- Condition carried: every later speaker has read every earlier turn, so the voices are not independent looks in
  the sense of the record's group 3, point 3. The record's group 10 finding (talk between running workers does not
  carry) is about workers that write at the same time; a meeting is a single line and is not that case.
- Size carried: [mine] three members and three rounds: 13 calls.
- Group: 10. Also 3 and 6.
- Competes with, depends on: S3a-10 (talk between workers at work); S3b-35; S5b-36. Depends on S3b-38 for what
  leaves the meeting.
- Opened: account only (a partial account; its archive was not opened).

### S3b-43. Tools declare whether they may run side by side; one action's calls run under a reader-writer lock; the replies come back in the order of the calls
- From: `ACC-AR5` AR5-5 (X-101 `src/paperqa/agents/tools.py` 95 to 114, 225 to 275, 389 to 430; `agents/env.py` 309 to
  346), AR5-22 (X-102 `src/aviary/env.py` 161 to 356; `src/aviary/utils.py` 534 to 578; `src/aviary/tools/base.py`
  353 to 366).
- In the field: each tool carries a flag that says whether it may run at the same time as other tools. The
  environment runs all tool calls of one model action together; a call takes a read lock if its tool is safe and a
  write lock otherwise; the lock "allows execution of multiple readers or a single writer. When a writer is
  executing, it will block all readers and writers". Law: `concurrency_lock.read_lock() if tool.concurrency_safe
  else concurrency_lock.write_lock()`; a writer waits `while self._writer or self._readers > 0`, a reader `while
  self._writer`; the replies are returned `sorted(..., key=lambda x: call_ordering.index(x.tool_call_id))`,
  whatever order they finished in. Conditions: a call to a tool that does not exist is answered without running; an
  exception in a tool is raised or, if so set, returned to the model as text; the flag's default is "safe" in the
  framework and "not safe" in the system built on it ("Be careful when enabling"), whose search tools set it with
  the reason "The only stateful operation on the state is docs.aadd_texts, which itself is concurrency safe"; the
  rule is also written into each tool's description for the model ("do not call this tool in parallel with
  itself"); the lock is made anew for each action, so it orders calls within one action only; two races are left
  open in comments ("TODO: eliminate race condition here if agent calls 2+ times in parallel with opposite ...
  values"). Sizes: a time limit per tool call, none by default [all account].
- In the kit: the operations of a round sorted into those that only read (reads, searches, checks that write
  nothing) and those that write (a landing, a rebuild of the map). A rule the kit could follow: readers run
  together, a writer runs alone, and each kind of operation carries its class with the reason for it.
- Law carried: readers together; a writer alone, after the readers in flight. [mine] The time spent under the write
  lock is part of the share s of the record's group 1. Replies in the order of the calls: S3b-26's slot rule again.
- Condition carried: met by v2's shape: workers propose and never write, so all of a worker's operations are
  readers and the landing is the one writer. A wrong "safe" is a race, and the field lists two it has not closed.
  The lock's reach is one action of one agent; between workers it gives nothing, and there the record's group 10
  (an owner for every text before the work; version checks as the guard) is the mechanism.
- Size carried: none.
- Group: 10 (several acting on one state). Also 1 (point 3: no step that every piece passes one at a time, the
  writers excepted).
- Competes with, depends on: S3a-1 (every write checked against the versions read); S3a-6 (declared reach admitted
  by a program); S3a-29 (independent calls run at once); S2-39 (one writer for each item); the record's section 5,
  row 6.
- Opened: account only.

### S4a-12. One store, several sessions: an update is lost between a read and a write
- From: `ACC-P43`: P43-39 (`E\plugins_mods_interface.md`:1372-1393), P43-50 (`E\plugins_mods_reference.md`:98-100),
  P43-52 (:179-230).
- In the field: "Local sessions on your machine that run your mod share one `$.store`. A `get` followed by a `set`
  isn't atomic. When two sessions each read a value, change it, and write it back, they race, and the second write
  replaces the first." Two measures "To make a lost write less likely": "Give each item its own key: a `set` changes
  only its own key"; "Read again right before you write ... Another session's write is still lost if it lands
  between your `get` and your `set`" (interface:1374-1379). "`$.fs.write` isn't atomic: it replaces the file's
  content in place, so another process can read a partly written file" (reference:100) [both opened].
- In the kit: v2's part 5 (the ledger: claims, leases, generations) and group 10 (never two writers on one text).
  What the platform's own shared store gives a ledger and what it does not.
- Law carried: with several writers reading, changing and writing one key, an update is lost whenever two overlap;
  with a key per item and one writer per key none is lost (the page's first measure, read as a rule) [mine]. A claim
  ("this place is taken") needs a take that cannot be shared; the store has none. The record's own form of that
  take is a rename (C3) [record]; `$.fs` is listed with `read`, `write`, `exists`, `stat` and `list` only (P43-7).
- Condition carried: one writer per key is met where each place's entry is written only by the program that owns
  the place (a choice). Not in these pages: whether a program started with `$.process.run` gives the exclusive step.
- Size carried: 4 MiB of JSON for the store; 4 MiB a file.
- Group: 10.
- Competes with, depends on: the record's version checks on writes (DB-C; group 10) for the same place.
- Opened: `E\plugins_mods_interface.md`:1372-1393; `E\plugins_mods_reference.md`:98-100.

### S4a-18. A copy of the work tree per worker, made by the platform or by a program of the kit
- From: `ACC-O7a`: O7a-69 (H:3347-3415), O7a-11 (H:610-679), O7a-T1 (H:3417-3483). `ACC-P42`: P42-37
  (`E\plugins_components.md`:284-318), P42-20 (`E\hooks-guide.md`:468-507).
- In the field: a worktree is made for a session started with `--worktree`, for "a subagent with `isolation:
  "worktree"`", for "a workflow agent in its own worktree", and for a background session (O7a-69). A WorktreeCreate
  hook "replaces that default git behavior" and returns the path; if it "fails or produces no path, worktree
  creation fails"; `.worktreeinclude` is then not processed. In a worktree "`${CLAUDE_PROJECT_DIR}` stays put", so
  a hook's script still runs from the main checkout, and "`cwd` follows Claude" (O7a-11) [account]. Afterwards:
  "When a subagent or a workflow agent finishes, Claude Code keeps the worktree your WorktreeCreate hook made for it
  and doesn't run your WorktreeRemove hook. Remove those worktrees yourself"; a branch of such a worktree is never
  deleted by the platform (H:3428, 3443) [opened].
- In the kit: v2's "proposals applied by a program in a copy", and group 10's separate copies merged through tests.
- Law carried: a copy per worker makes every write of that worker its own and undoable by deleting the copy; the
  merge is then the step every piece passes (the s of group 1; in the record's B2, "integration remains sequential
  and test-gated") [record]. On this platform the copies of finished workers stay until a program of the kit
  removes them: their number grows by one per worker [mine].
- Condition carried: the gates stay those of the main checkout (the project path does not move). Not known: what a
  copy costs to make and to remove on this repository and machine.
- Size carried: none stated.
- Group: 10.
- Competes with, depends on: S4a-28 (a write answered by a program, with no copy) and a plain refusal of writes:
  list (d), 6.
- Opened: H:3417-3445.

### S4a-19. Messages between sessions and agents: delivered means queued
- From: `ACC-P43`: P43-6 (`E\plugins_mods_api.md`:378-414), P43-47 (`E\plugins_mods_reference.md`:57-69), P43-2
  (`E\plugins_mods_api.md`:324-337). `ACC-P42`: P42-44 (`E\plugins_components.md`:500-532), P42-6
  (`E\features-overview.md`:144-155).
- In the field: `$.session.send` makes "the same delivery the SendMessage tool makes"; "The call resolves once the
  message is queued, with `{ isDelivered: true }`" (api:382-388). A hook sees a message "before Claude reads it" and
  can keep it from the model; a session set to refuse inbound messages refuses before any hook; "The sender's name
  on a received message is whatever the sender wrote, so don't base a decision on it" (api:409-414). A message to a
  finished subagent starts it again, and that start can be refused (reference:63-65). Named subagents "can also
  message each other" (features-overview:151) [all opened]. A channel lets "an outside system such as a chat app
  send messages into a session" (P42-44) [account].
- In the kit: group 10, point 2 ("Talk between running workers does not carry").
- Law carried: for the platform a message is delivered when it is queued; nothing is stated about when or whether
  it is read. The record's measured figures stand beside this (about a third never read; 21 to 23 % read before the
  recipient's first edit, B5) [record]. A message to a finished worker is a new run on its old window (R1's re-read).
- Condition carried: a program can see every message in and out, so their number and timing can be counted, and
  can consume them. The sender's name is not proof of the sender.
- Size carried: none.
- Group: 10.
- Competes with, depends on: the neighbour's side given as fixed text before the work (group 1; S4a-14): list (d), 8.
- Opened: `E\plugins_mods_api.md`:378-414; `E\plugins_mods_reference.md`:57-69; `E\features-overview.md`:144-155.

---

### S4a-28. A tool call answered by a program in the tool's place
- From: `ACC-P43`: P43-19 (`E\plugins_mods_events.md`:110-155), P43-17 (:9-73). `ACC-P42`: P42-75
  (`E\plugins_mods_api.md`:49-78), P42-22 (`E\hooks-guide.md`:516-546, 963). `ACC-O7a`: O7a-44 (H:2085-2118), O7a-45
  (H:2120-2135).
- In the field: a `tool.call` hook can "Answer the call yourself: return an object with a `result` field, without
  calling `next` ... No permission prompt appears and the tool doesn't run, so the result you return is all Claude
  learns about what happened"; it can also change the arguments, run the tool a second time on an error, or
  withhold a result (events:148-153) [opened]. Answering "short-circuits the chain, so later mods and Claude Code's
  own behavior don't run" (P43-17). A mod can give the model a tool of its own, every call of which a hook answers
  (P42-75). By settings hooks a call's input can be rewritten whole (O7a-44); in auto mode a rewrite with no
  decision can be refused, because "The server reviewed the input Claude wrote, not the input your hook returned"
  (O7a-45) [account].
- In the kit: v2's rule that workers propose and never write, with the landing side holding the stop. The
  platform's form: the worker calls its ordinary write tool; a program takes the call's arguments as the proposal,
  files or lands it, and returns a result.
- Law carried: the proposal is exact: it is the tool's own arguments (the path, the old text and the new, or the
  whole content), and no model restates it. What the worker then believes is what the program returned. A result
  that says "written" for a change that was only filed leaves the worker's later steps on text that is not on disk
  (a later read of that file shows the old text) [mine]; a worker of one place and one write has no later step.
- Condition carried: mods only; the hook is skipped if it fails (S4a-25), and then the write happens; it covers the
  tools it matches and no shell write (S4a-24); the result has to have the tool's own shape.
- Size carried: none.
- Group: 10.
- Competes with, depends on: S4a-18 (a copy per worker) and a refusal before the write: list (d), 6; S4a-1 (a
  request with no tools proposes by its text alone).
- Opened: `E\plugins_mods_events.md`:108-155.

### S4b-21. One worker per record: refusals, locks, and the fault that brought each rule
- From: `ACC-O7b`: O7b-30 (`agent-view.md` lines 390 to 423), O7b-53 (lines 939 to 946, 1098), O7b-59 (lines 1054
  to 1145). `ACC-O7c`: O7c-80 (`sub-agents.md` line 1183). `ACC-O7d`: O7d-64 (`worktrees.md` lines 153 to 171).
- In the field: a second process is refused a conversation that another has open ("This conversation is already
  open in another running Claude session"); before v2.1.248 "opening the row started a second process writing to
  the same conversation" (O7b-53). Claude Code "takes a `git worktree lock` on the worktree it creates for an
  agent, so that concurrent cleanup can't remove it during the agent's first run"; a sweep "releases a lock Claude
  Code set for a session whose process has exited ... The sweep never releases a lock you set yourself" (O7d-64).
  A dispatch that names a pull request already being worked "selects its row instead of dispatching a new
  session" (O7b-30). All [account]. A message by name is refused when "a newer agent has taken the name ... rather
  than delivering it to the wrong agent" (`sub-agents.md` line 1183) [opened]. **The faults the version history
  gives as the reason for a rule** (O7b-59) [account]: a worktree removed "while the other session was still
  working in it" (before v2.1.227); a prompt that "could run a second time unseen" at a move (before v2.1.296); a
  reply of `--bg` that "could start new background sessions over and over instead of delivering the text" (before
  v2.1.299); a blank conversation started "under the same session id" (before v2.1.211); an older program dropping
  fields a newer one had written to the state file (before v2.1.195 and v2.1.200); an older supervisor restarting
  a newer session "onto its own older binary" (before v2.1.208). Rules added on the way: "a session restarted
  after a crash is told it was restarted"; "a stop already recorded on disk is honored unless a reply you sent is
  still waiting to be delivered" (v2.1.211).
- In the kit: group 10's members C12 and C3 ("how one item is taken by one worker": an atomic take, a heartbeat,
  a rename as the only exclusion) and v2's claims, leases and generations.
- Law carried: each shared thing (a conversation, a directory, a name, an item of work) has one holder; a second
  taker is refused, not queued; a holder's lock is released only on evidence that its process has exited. The
  fault list is the set of ways the rule was found missing in a system of many sessions on one machine: a thing
  done twice, a thing removed under its holder, a delivery to a successor of the same name, one state written by
  two versions of the program.
- Condition carried: v2's ledger has the first three by design. The fourth, and "told it was restarted", have no
  entry in the record.
- Size carried: sessions without a supervisor stop after about a minute; the record's C3 takes a silent holder
  for dead after 300 seconds.
- Group: 10.
- Competes with, depends on: S4b-22.
- Opened: `sub-agents.md` lines 1151 to 1187.

### S4b-22. A copy per writer: the worktree, its base, and what its checks do not see
- From: `ACC-O7b`: O7b-33 (`agent-view.md` lines 471 to 480), O7b-38 (lines 588 to 616). `ACC-O7c`: O7c-7
  (`how-claude-code-works.md` lines 99 to 105), O7c-31 (`claude-projects.md` line 291), O7c-53 (`sub-agents.md`
  lines 270 to 285, 313). `ACC-O7d`: O7d-57 (`worktrees.md` lines 9 to 36), O7d-58 (lines 38 to 40, 218 to 234),
  O7d-59 (lines 42 to 67), O7d-61 (lines 83 to 106), O7d-62 (lines 108 to 125), O7d-63 (lines 127 to 151), O7d-65
  (lines 177 to 200), O7d-69 (lines 262 to 277), O7d-70 (lines 343 to 411), O7d-71 (lines 413 to 439).
- In the field: "parallel sessions can read the same checkout but each writes to its own" worktree (O7b-38);
  sessions are tied to directories, so parallel sessions need separate ones (O7c-7) [account]. **Its rules.**
  1. *Enforcement by four checks:* an edit that targets the main checkout; a command whose working directory is
     the main checkout or cannot be verified; git redirected into the main checkout; a command whose text does not
     show that its git stays inside ("You can't turn this check off"). "These checks read the path an edit
     targets, the directory a command runs in, and the text of the command. None of them tracks which files a
     shell command writes, so a command that writes into the main checkout without running git there, such as `cp`
     or a shell redirect, isn't refused by them" (`worktrees.md` lines 114 to 121) [opened].
  2. *The base:* "By default, the copy branches from your default branch rather than the parent session's `HEAD`"
     (`sub-agents.md` line 313) [opened]. `"fresh"` is the remote default branch, fetched if not fetched in 24
     hours, with a cap of five seconds; `"head"` is the local head, "when isolating subagents that need to operate
     on in-progress work"; a branch name cannot be given (O7d-65) [account].
  3. *What a fresh copy lacks:* ignored files such as `.env`, unless a list names them (O7d-58).
  4. *What it still shares:* the `.git` directory, and approvals saved with "don't ask again" (O7d-69).
  5. *Its instructions:* a subagent in its own worktree "takes the instruction files it starts with from your main
     conversation, not from its worktree" (O7d-63).
  6. *Doubt is refused:* a directory whose git identity cannot be read is not adopted, "rather than assuming the
     worktree is safe" (O7d-70); a resume that cannot re-enter its worktree goes on unisolated when a person is
     there and stops in `-p` and SDK runs (O7d-61, O7d-71). A copy made from a session is told "never to edit, run
     commands in, or enter" the original's worktree (O7b-33).
  7. *Without git and without a hook:* "sessions write to the working directory directly and aren't isolated from
     each other" (O7b-38); "Two threads working in one folder at the same time can overwrite each other's changes"
     (O7c-31).
  8. *Two rules can lock each other:* with writes outside the working directory blocked, a background session's
     edits are refused "until the session calls `EnterWorktree`, which it doesn't have" (O7d-59). Items 3 to 8
     [account].
- In the kit: group 10 ("never two writers on one text") and v2's "workers propose, never write". The worktree is
  the platform's copy.
- Law carried: the platform's form is the record's B2 (separate copies, joined afterwards), for which the record
  holds a measured 63.8 against 82.5 for one shared workspace with version checks, and "wall-clock runtime is not
  substantially reduced" because the join is serial (`TRANSFER.md` lines 970 to 979). The isolation is by path and
  by command text, so what it guarantees is "edits made with the edit tools and with git", not "all writes".
- Condition carried: for group 1's first device (the spanning piece done first, the rest against it): the default
  base `"fresh"` does not hold a spanning piece that is local and unpushed; `"head"` does. For "the same checks
  pass at any width": `"fresh"` gives every worker one base. Both hold together only if the spanning piece is on
  the remote default branch before the round [mine]: list (d), 11.
- Size carried: 24 hours; 5 seconds; four checks.
- Group: 10.
- Competes with, depends on: v2's proposals applied by a program (a worker's write cannot occur) against isolation
  checked by text (a write is caught if it has a looked-for form): list (d), 12.
- Opened: `worktrees.md` lines 108 to 125; `sub-agents.md` line 313.

### S4b-23. A writer's work kept and landed: commit, push, a pull request, never a merge; removal only on proof
- From: `ACC-O7b`: O7b-39 (`agent-view.md` lines 618 to 627), O7b-40 (lines 629 to 661). `ACC-O7c`: O7c-14
  (`how-claude-code-works.md` lines 152 to 160), O7c-25 (`claude-projects.md` lines 193 to 201). `ACC-O7d`: O7d-60
  (`worktrees.md` lines 69 to 81), O7d-67 (lines 236 to 256).
- In the field: a background session that changed code in its worktree is told "to preserve the work before
  finishing": "Claude commits without asking, and pushes the branch when the repository has a remote"; a draft
  pull request "when the task calls for it"; "Never: pushing to `main` or `master`, force-pushing, and merging";
  and it "ends the job with a report saying what it did and where the work is: a path, a branch, a pull request,
  or the answer itself" (O7b-39). A cloud thread watches its pull request: "It pushes fixes when CI fails,
  addresses review comments, and replies in the thread when checks pass" (O7c-25). **Removal:** a worktree with
  uncommitted or unpushed work is kept, or its deletion refused (O7b-40, O7d-60); a reused name is reset only when
  four conditions all hold, the merged case found "from git state alone: the remote branch the worktree pushed to
  no longer exists, and every commit in the worktree is already on the default branch"; in any doubt it is opened
  as it was (O7d-67); but "Your gitignored files, such as .env, don't count, so you can lose them at exit"
  (O7d-60). **Undo:** file snapshots "separate from git"; "Actions that affect remote systems (databases, APIs,
  deployments) can't be checkpointed" (O7c-14). All [account].
- In the kit: v2's part 8 (the landing line) and group 7 (the loop through the check). The platform lands by one
  branch and one pull request per worker; the join into the shared line is a person's merge.
- Law carried: a worker stays with its landed piece and goes round the check until it passes: a loop with the
  check per worker. The join of pieces lies outside the platform's rules. Removal: destroy only on proof that
  nothing is lost, where proof is a program's reading of state; what that program does not read is lost.
- Condition carried: group 1, point 3 (no step that every piece passes one at a time): the platform has none
  because it has no join; the merge it leaves to a person is that step.
- Size carried: none.
- Group: 10. It is also group 7.
- Competes with, depends on: section 5, row 6 (how passed places are joined). S4b-22.
- Opened: account only.

### S4b-24. A message to a running worker: when it is read, what it may do, what it costs
- From: `ACC-O7b`: O7b-24 (`agent-view.md` lines 203 to 236). `ACC-O7c`: O7c-16 (`how-claude-code-works.md` lines
  206 to 211), O7c-27 (`claude-projects.md` lines 225 to 232), O7c-73 (`sub-agents.md` lines 997 to 1001), O7c-80
  (lines 1161 to 1187). `ACC-O7d`: O7d-12 (`api.md` lines 374 to 410), O7d-72 (`cross-session-messaging.md` lines
  9 to 55), O7d-73 (lines 57 to 78), O7d-75 (lines 109 to 132), O7d-78 (lines 195 to 237), O7d-80 (lines 333 to
  343), O7d-81 (lines 270 to 304).
- In the field: **Law of delivery:** "The receiving Claude reads the message between tool calls during an active
  turn. When the receiving session is idle, Claude Code starts a new turn with the message"; "Once delivered, the
  message counts toward usage like a prompt you type" (`cross-session-messaging.md` lines 59, 76) [opened]. A
  person's correction typed while Claude works is read "as soon as those calls finish, within the same turn"
  (O7c-16); a reply to a working background session joins "the session's message queue instead of interrupting
  the response" (O7b-24). **What a message is:** "a piece of text one Claude writes to another, never the sender's
  conversation history or files" (O7d-72). **At the door:** accept, hold or refuse; at most 100 held, the oldest
  dropped; a message held by default lapses after five minutes unanswered (O7d-78). **Throttles:** about a million
  characters; a burst refused at the sender, who is told "to batch the rest into one message or wait"; at most 50
  accepted messages queued; identical repeats dropped; and yet "two sessions that answer each other slowly enough
  not to be throttled can exchange thousands of messages without a prompt from you, and each delivered message
  counts toward usage" (O7d-80). A program can see a message "before Claude reads it" and consume it; "The
  sender's name on a received message is whatever the sender wrote, so don't base a decision on it" (O7d-12). A
  name reaches one session; where several answer to it an identifier is added (O7d-75); a subagent given a name is
  addressable after it finishes (O7c-73). In a project a follow-up reaches a thread "only when Claude matches the
  follow-up to that thread" (O7c-27). Denying the send tool "also removes messaging to subagents and agent-team
  teammates, since the same tool serves both" (O7d-81). All [account] but the first. "A subagent treats messages
  from the agent that launched it as normal task direction, including mid-task course corrections"; a message to a
  finished subagent resumes it "without a new `Agent` invocation" (`sub-agents.md` lines 1173, 1187) [opened].
- In the kit: group 10, point 2 ("Talk between running workers does not carry"; measured on sessions: "about 1/3
  of messages are never read, and only 21-23% are read before the recipient's first edit").
- Law carried: a message is read at the receiver's next gap between tool calls, so whatever the receiver wrote
  before that gap was written without it: the platform's rule of delivery is the mechanism under the measured
  finding. Cost at the receiver: an idle one pays a whole turn, its window W at r or written again (S4b-1); a
  working one pays the message's tokens at each later request.
- Condition carried: a worker of one request has no gap: no message can reach it. For it the neighbour's side is
  in the request or it is absent (group 1's margin).
- Size carried: 50 queued; 100 held; five minutes; about a million characters.
- Group: 10.
- Competes with, depends on: group 1's margin as fixed text ("that is device (i), not a message").
- Opened: `cross-session-messaging.md` lines 57 to 107; `sub-agents.md` lines 1151 to 1187.

### S5b-34. Many agents on one code base for weeks: the forms that failed, the form kept, and what joined the pieces
- From: the leads `ACC-P12` P12-48 and P12-49, from their sources opened here: `B\cursor-scaling\scaling-agents.txt`
  (144 lines; lines 56 to 122), `B\cursor-selfdriving\self-driving-codebases.txt` (266 lines; lines 60 to 166),
  `B\cursor-swarm-econ\agent-swarm-model-economics.txt` (240 lines; lines 50 to 214). Opened by search at those lines;
  the texts were not read whole. They are a vendor's account of its own system, with no repeated runs.
- In the field: [opened] equal agents with a shared file and locks: "Agents would hold locks for too long, or forget
  to release them entirely. Even when locking worked correctly, it became a bottleneck. Twenty agents would slow down
  to the effective throughput of two or three" (the second text: "the throughput of 1-3"); agents "could fail while
  holding locks". Optimistic control, where "writes would fail if the state had changed since they last read it",
  "was simpler and more robust, but there were still deeper problems": "With no hierarchy, agents became risk-averse.
  They avoided difficult tasks and made small, safe changes instead." A planner, an executor and workers in a fixed
  line were "bottlenecked by the slowest worker. It was too rigid." The form kept: planners that "continuously explore
  the codebase and create tasks" and "can spawn sub-planners"; workers that "don't coordinate with other workers",
  work "on their own copy of the repo" and write "a single handoff" to the planner that asked, which "continues to
  receive updates". An integrator role "created more bottlenecks than it solved". "When we required 100% correctness
  before every single commit, it caused major serialization ... Many agents would pile on and trample each other
  trying to fix the same issue"; with slack, "The error rate remains small and constant, perhaps rarely completely
  clean but steady". The later text: "a planner never implements, so its context never fills with low-level detail,
  and a worker never plans"; "The problem is two pictures of reality, and merge tooling can't fix a disagreement.
  Instead, we have agents record decisions in shared design docs. Code that depends on a decision carries a
  compile-checked reference back to its doc"; "a neutral third-party agent intervenes on merge conflicts"; reviewers
  given "the worker's full transcript, or only its output, or nothing but the codebase", and on other models; a guide
  folder "whose index.md is automatically injected into every agent at start", its "only constraint is a line budget".
  Sizes: "Hundreds of workers run concurrently, pushing to the same branch with minimal conflicts"; "~1,000 commits
  per hour across 10M tool calls over a period of one week"; the older swarm "accumulated more than 70,000 conflicts
  before we paused it, accelerating rather than stabilizing, while the new run logged fewer than a thousand over its
  full four hours"; 54 packages against nine. Not solved: planners are not yet woken when their tasks end; "Agents
  occasionally run for far too long. We still need periodic fresh starts".
- In the kit: the record's group 10, which rests on four preprints; this is a source of another kind: practice at
  hundreds of writers, not measured in the papers' sense. A rule the kit could follow: a worker has one task, its own
  copy and no talk with other workers, and gives one report to what asked; a decision several pieces lean on is a
  recorded text that the pieces point at through a reference a program checks; nothing that every piece passes one at
  a time stands in the line (no lock file, no integrator, no gate of full correctness before each landing).
- Law carried: no formula. As cases: a lock shared by 20 gave the throughput of 1 to 3, 5 to 15 % [mine]; a gate of
  full correctness made the work serial; decisions recorded with checked references went with conflicts under 1,000
  in four hours where the older system had passed 70,000: two systems on one task, not a controlled pair.
- Condition carried: against the kit's side in two places. The field accepts "a steady low error rate" inside the run
  and a clean-up at the end; the record's group 3 computes a needed accuracy per place from the job's size. And its
  agents own a whole new code base, where the kit works in a user's repository. Met: workers that propose on a copy;
  one hand-back. Not known: whether the checked reference needs a compiled, typed language (the source's case is one).
- Size carried: as above. Kit: none computable.
- Group: 10.
- Competes with, depends on: the record's group 10, point 1 (every remedy measured to work acts before the write): a
  recorded decision with checked references is of that kind. The record's group 1, point 3; its group 3, point 1,
  against slack (list d). S1-43, S1-45, S2-39, S7-25 (versions in place of locks); S5b-11; S5b-37. S3a carries the
  papers of this field.
- Opened: the three files at the lines named, by search.

### S5b-35. Sixteen sessions with no coordinator: a file as the lock, a sampled test run that differs by worker, a known-good reference that gives each worker a different failure
- From: the lead `ACC-P12` P12-50, from its source opened here: `B\anth-c-compiler\building-c-compiler.txt` (143
  lines; lines 40, 76 to 83, 99 to 104, 115), by search. One engineer's account of one project.
- In the field: [opened] "Claude takes a "lock" on a task by writing a text file to current_tasks/ ... If two agents
  try to claim the same task, git's synchronization forces the second agent to pick a different one"; each "works on
  the task, then pulls from upstream, merges changes from other agents, pushes its changes, and removes the lock.
  Merge conflicts are frequent"; there is no coordinating agent, each "picks up the "next most obvious" problem".
  Tests: the model "can't tell time and, left alone, will happily spend hours running tests instead of making
  progress"; a default option "runs a 1% or 10% random sample. This subsample is deterministic per-agent but random
  across VMs, so Claude still covers all files". The limit: "Unlike a test suite with hundreds of independent tests,
  compiling the Linux kernel is one giant task. Every agent would hit the same bug, fix that bug, and then overwrite
  each other's changes. Having 16 agents running didn't help because each was stuck solving the same task." The cure:
  an existing compiler "as an online known-good compiler oracle": most files are compiled by it and the rest by the
  new compiler; "If the kernel worked, then the problem wasn't in Claude's subset of the files. If it broke, then it
  could further refine by re-compiling some of these files with GCC"; this let each agent work on a failure of its
  own. Sizes: 16 agents; "nearly 2,000 Claude Code sessions across two weeks"; "2 billion input tokens and ... 140
  million output tokens, a total cost just under $20,000"; a result of 100,000 lines.
- In the kit: the record's group 1 (independence is made, not found) and group 10. A rule the kit could follow: work
  is as wide as the number of checks that fail independently; where one check covers the whole, a reference known to
  be good is used to cut the whole into parts that fail separately; each worker runs a fixed sample of the checks
  that is its own, and the samples together cover all.
- Law carried: the oracle is a search by substitution: put the known-good version in for a subset; a pass clears that
  subset; halving finds one fault among n parts in about log2 n builds [mine]. The sample: each worker runs a share f
  of the checks; with w workers a given check is run by at least one with chance 1 - (1 - f)^w [mine].
- Condition carried: met where a known-good reference exists: the base text before the job is one, and a job's
  changes can be put back place by place, which is the swap of kept variants of the record's group 4, point 6. Broken
  where the new behaviour has no reference. A lock by file served 16 here and failed at 20 equal agents in S5b-34;
  the grain differs (a task held for a whole session against a shared file touched often), and neither text measures
  that difference.
- Size carried: field [mine, from the totals]: 14 input tokens to one output token; about 1 M input and 70 K output
  tokens a session; about 20,000 input and 1,400 output tokens per line kept. For the sample: 16 workers at 10 %
  cover a given check with chance 0.81, at 1 % with 0.15. These are the only token totals for a coding job in this
  group's accounts, and they are another system's on a new code base.
- Group: 10; also 1.
- Competes with, depends on: S1-46 (a failing test rerun against each change to name the culprit); S1-19 (slices
  narrow the search for a fault); the record's competition 6; S5b-8; S5b-34.
- Opened: the file at the lines named, by search.

### S7-25. Reading while others write: versions, locks held in pairs, and the fault that two sound writes make together
- From: `FIELD-TREE-database.md`: A9-010, A9-011, A9-012, A9-013, A9-014, A9-015. `ACC-P19`: P19-7, P19-29.
- In the field: a write makes a new version, and a reader "reads the newest version that existed when the
  transaction started"; "writers do not block readers and readers do not block writers" (N21 lines 18 to 20)
  [opened]. **Not:** "Write Skew Anomaly can occur ... when two concurrent transactions modify different objects
  resulting in non-serializable schedules. For example, if one transaction changes all white marbles to black and
  the other changes all black marbles to white"; the serializable form adds "runtime checks ..., with
  transactions that may cause anomalies being aborted and retried" (N21 lines 49 to 60) [opened]. Versions are
  reclaimed when no running reader can see them; if cleaning is left to those who pass, "The data will never be
  cleaned if it is not accessed" (line 151) [opened]. Grouping old versions by time since last access is
  "Expensive to maintain" without a read stamp (line 200). Indexes that point through a fixed logical id need
  only the map from id to place changed; with physical pointers every index is updated, "which can be very
  expensive" (line 233) [opened]. **The other way, by locks** [account]: a reader holds at most two nodes, a
  parent and its child; a writer reserves its path and locks, from the top, only where its change will spread;
  with nodes split on the way down "only one pair of nodes will ever be locked at a given time" (P19-29); a merge
  gives up its lock after each node, so that a reader or a faster merge can pass (P19-7).
- In the kit: the record's group 10. A worker's inputs, fixed when the round starts, are its snapshot (group 1,
  point 1). Write skew is the agents' "passes alone, fails together" under its older name, with the engine's
  test for it.
- Law carried: two writes clash in this way when each read what the other wrote. A pair of places whose
  registered reads reach into each other's written text, both ways, is the candidate, and one of the two is done
  again after the other. A program finds the pairs from the registered reads and the written sets; a pair without
  the dependence both ways needs no joint look for this fault. Names by fixed id: a summary that names things by
  an id that does not move is not made stale by a move.
- Condition carried: complete sets of reads: the shipped design's registered reads; a read that is not registered
  hides a pair. "Aborted and retried" takes the redo to be cheap: here one place.
- Size carried: none in the field. In the kit: the count of such pairs in a job, from past transcripts (list e,
  2).
- Group: 10; 3 (which pairs need a look at both).
- Competes with, depends on: competes with naming an owner before the write (group 10's remedies, which act
  before; this one finds after).
- Opened: N21 lines 18 to 20, 40 to 60, 151, 200, 233. The P19 entries account only.

