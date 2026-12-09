# Field account: AI agent systems as built (kit redo, fetch stage)

Written by the fetch session 1bf6598b. In the field's own terms only: what each system or paper does and measures, as
its own text states it. Nothing here is judged for the kit or carried over to it (brief `KIT-REDO-FETCH.md` s.3).
Each entry: (1) what it does, step by step, and the law it follows; (2) its sizes as the text gives them, with their
conditions; (3) what it depends on; (4) what it cannot do, with the case; (5) the exact place. Texts are listed with
their files in `SOURCES-INDEX-KIT.md`. Figures are quoted from the text; none is checked here.

## B1. STORM: many writers in one shared workspace under version checks (preprint, May 2026)

Text: `kit-arch-2026-12-01\B\storm\2605.20563.txt` (arXiv 2605.20563v1). Read: body pages 1 to 9 whole (to the
references); appendices A to D not read (set-up detail, per-paper results, residual failure modes).

**Mechanism 1: local state consistency, checked at write time (optimistic concurrency control).**
1. Steps. A manager agent reads the repository, splits the task into k sub-tasks, each with a *primary file set*,
   the sets disjoint (eq. 1); it assigns each to an engineer agent. Every file carries a version counter v_f that
   starts at 1. Every read returns content and v_f; the agent's *read snapshot* S_i records every file it has read
   and the version seen (eq. 2). A write declares its expected version. Law (eq. 3): a write by agent a_i is valid
   iff for every (g, v_obs) in S_i, v_obs = v_cur. A valid write is applied atomically and v_f += 1. Two kinds of
   conflict: *direct* (the target itself changed) and *stale dependency* (a file read changed). On conflict the
   write is rejected and the agent gets back: the target's current content, a unified diff since its last read, and
   the list of stale dependencies with version deltas, "enough context to re-plan ... without needing to re-read
   every file". After a rejection the rejected agent gets a short *reservation* (an exclusive lock, "up to 30s",
   figure 1) on the target, to stop two agents invalidating each other in a loop. Only the manager commits; it
   reviews diffs, runs tests, may reassign failed sub-tasks for one retry (two rounds). Named source of the idea:
   optimistic concurrency control, Kung and Robinson 1981.
2. Sizes (Commit0-Lite, 16 repositories, Claude Sonnet 4.6, 4 engineers, 80 iterations each, manager 50, two
   rounds; PaperBench Code-Dev, 2 engineers, 2 rounds; single agent 100 iterations):
   - Commit0-Lite, weighted pass rate (tests passed / tests) and macro pass rate (mean per repository): single agent
     20.7 / 66.4; git worktree per engineer 24.6 / 63.8; STORM 46.2 / 82.5; per-task best of single and STORM 49.2 /
     87.6 (table 1). Cost per score point 3.2 (single), 8.6 (worktree), 6.3 (STORM); minutes per point 18.8, 20.9,
     16.8. Qwen 3.6 Plus: weighted 34.0, 16.7, 61.4; DeepSeek V4 Pro: 26.8, 18.5, 32.3.
   - PaperBench Code-Dev (Sonnet): 68.7 single, 72.7 worktree, 74.1 STORM, 78.2 combined.
   - Isolation strategies, same 4 engineers (table 2): prompt-only "soft isolation" 24.0 / 65.4; worktree 24.6 /
     63.8; STORM 46.2 / 82.5. Soft isolation's instructions "are frequently violated, causing silent overwrites".
   - Scaling engineers 2 → 4 → 8 (max allowed; Sonnet, Commit0-Lite): weighted 38.2 % → 69.7 %, macro 71.3 % → 87.1 %
     (2→4: +8.2 weighted, +12.0 macro; 4→8: +23.3 weighted, +3.8 macro, the gain almost all from two large, deeply
     coupled repositories). Engineers actually deployed on average 2.0, 3.6, 6.4. Repositories at 99 % pass: 7, 8,
     10 of 16. Cost $199 → $292 → $429 (about linear in engineers); wall clock about constant (13 h total over 16
     repositories); about $5 to $6 per point at every size (s.3.2, fig. 2).
   - Where conflicts surface: worktree 3.81 reviewed write attempts per run at 91.8 % acceptance; STORM 6.00 at 81.2 %
     (k = 4) and 10.25 at 67.1 % (k = 8) (s.3.4).
   - By coupling stratum (a proxy score from task overlap, dependency signals, multi-file scope, rejections): pass
     rate low / medium / high coupling: STORM 97.7 / 94.4 / 70.9; single agent 77.7 / 81.6 (read off fig. 3b) /
     59.5; worktree 82.1 / 89.0 / 36.3 (s.3.4, fig. 3b).
   - Decomposition: at k = 4, 91.4 % of tasks single-file, yet 50.0 % carry dependency signals and 21.7 % of
     first-round tasks overlap another's file scope; at k = 8, 85.1 % single-file and 35.1 % overlap. First-round
     overlap correlates with the rejected-review rate, r = 0.28 overall, r = 0.78 within k = 8 (s.3.4, fig. 3c).
3. Depends on: all file access going through the mediating editor (agents use only the STORM `file_editor`); a
   decomposition into mostly disjoint file sets ("in a well-decomposed task, most concurrent edits touch different
   files"); a manager that alone commits and runs tests; one shared workspace so that reads see others' latest work.
4. Cannot: catch semantic conflicts that do not show as a changed file read ("Version tracking catches file-level
   conflicts but not semantic ones"); for these it relies on *intent annotations*, structured comments naming the
   author agent and the block's purpose, injected as a convention into each engineer's prompt (s.2.3). It does not
   remove conflicts, it moves them to write time (s.3.4). Gains from more engineers are limited "more by
   decomposition quality than by STORM itself": "once the manager can no longer partition the repository into
   disjoint units, additional engineers create contention faster than useful parallel work" (s.3.4). The single
   agent stays cheapest per point (zero coordination). Coupling and conflict figures are "proxy measurements derived
   from manager-review events and declared task scopes" (fig. 3 caption). One preprint, no repeated runs reported in
   the body.
5. Place: s.2.1 eq. 1 to 3; s.2.2 (implementation, rejection payload, reservation); s.2.3; s.3 table 1, table 2,
   s.3.2 fig. 2, s.3.4 fig. 3 and the jinja case (fig. 4).

**Mechanism 2: coupling handled before the work, not at merge (the paired case).** In the same repository the manager,
seeing the coupling at decomposition, "packs utils.py and async_utils.py into a single assignment and explicitly
sequences downstream consumers against it"; the focus task passed first review; under worktrees the coupling showed
only at merge, was rejected and reworked in a second round (s.3.4, fig. 4, jinja). Sizes: one paired run, timelines
of about 20 minutes (STORM) and 40 minutes (worktree) from the first relevant event (fig. 4 axes). Cannot: a single
case; the text names it a case study.

**Field claim recorded as stated, not checked:** "A common finding in prior multi-agent systems is that performance
degrades as more agents are added" (citing Geng and Neubig 2026; Lin 2026); under worktree isolation "merge conflicts
... grow combinatorially with the number of branches" (s.3.2). Industry report cited: optimistic concurrency control
"improves over lock-based shared-state coordination (Lin, 2026), but remains insufficient without hierarchical task
decomposition" (s.4).

## B4. "Passes alone, fails together": semantic interference between parallel agents' patches (workshop paper, Sep 2026)

Text: `kit-arch-2026-12-01\B\passes-alone\2609.25396.txt` (arXiv 2609.25396v1; EXPRESS '26; CC BY 4.0). Read: all,
appendices B and C included, to the references.

**Mechanism: the interference metric, and the oracle message.**
1. Steps and law. Two tasks from one shared base commit. *solo*: each agent alone gives a patch. *blind*: agents work
   independently without seeing each other's changes; the patches are merged. *informed*: agents work in order, each
   seeing the earlier completed edits (the "sequential oracle"). *comm*: the blind agent gets a short templated message
   describing the other's completed change. Metric: with F_i the tests failing with patch i alone and F_blind those
   failing after the merge, all on one combined test suite, Δ_blind = F_blind \ ∪ F_i: only failures that appear when
   the patches are combined. The same patches from solo are reused in the merge. A pair counts only when each patch
   passes its own task's tests. Named mechanism of the failure: one patch changes an interface or an invariant that
   the other relies on; the merge is textually clean (figure 1: caching added on one path, a bulk write added on
   another that bypasses the cache invalidation).
2. Sizes.
   - Synthetic tier: 4 helpers per instance; a scripted concurrent patch changes d of them (d = 0 to 4); 3 change kinds
     (rename, required argument, return type) × 4 degrees × 8 trials. Rename and required argument: blind patches
     failed on all changed helpers (count = d, zero variance); informed: no failures. Return type: informed still 0.13
     failures per run. An oracle message of about 130 tokens cut mean interference from 2.50 to 0.04, 98 % (s.4,
     fig. 3).
   - Mined tier: 685 merged Django pull requests → 4,262 candidate pairs (sharing at least one source file; 1 to 12
     runtime source files each) → 417 valid coupled pairs; validation on 5 nodes, 320 cores. In a representative
     batch: 36 % rejected for textual conflict, 33 % base invalid (drift), 17 % did not apply on a common base, 14 %
     accepted (s.3). Of 834 runs on the 417 pairs, one showed interference (one newly failing test) after the grading
     was corrected; 72 runs on the most strongly coupled pairs with a second model: none (s.4). Other repositories:
     11 pairs (SymPy), 12 (xarray), 7 (seaborn).
   - Real-derived tier: 12 real Django helpers × 3 transformations × 3 trials: blind interference in 105 of 108 runs
     (97 %), on all 12 helpers; oracle message recovered 89 of 108 (82 %), 93 % among cleanly merging patches; all 36
     return-type runs recovered; required-argument changes sometimes led the agent to edit the helper itself, making a
     textual conflict (app. C, table 2).
   - The grading fault: before correction, agents' edits to test files and running solo patches only on their own
     tests (merged patches on both) "falsely increased" the count (s.4, fig. 4).
3. Depends on: hidden gold tests that fail before and pass after each human fix; a common test set across conditions;
   a complete, accurate description of the finished change for the message condition.
4. Cannot: estimate how often this happens in practice ("The constructed failure rates do not estimate how often
   these problems occur in practice"); reviewed history "rarely retains unresolved interactions", so mined pairs are a
   poor source. Messages generated during ongoing work were not tested; only pairs, not three or more tasks ("a failure
   may require three or more changes to occur together, even if every pair works correctly"). Tests can miss failures.
   Agents limited to Django in the agent study.
5. Place: abstract; s.2 (settings, metric); s.3 (mining, yield); s.4 (each tier, threats); s.5 (open problems);
   app. B, C, table 2.

## B3. Claim Plane: change intents admitted before any write, with scope promoted just in time (preprint, July 2026)

Text: `kit-arch-2026-12-01\B\claim-plane\2607.21909.txt` (arXiv 2607.21909; one author). Read: all, to the references.

**Mechanism 1: pre-write admission of a versioned change intent.**
1. Steps and law. Before implementing, each worker declares a ChangeIntent: id, task, owner, an exact base commit, a
   set of *committed* operations, a set of *contingent* operations, dependencies, preserve policies, acceptance
   commands, metadata, a lease (s.3.1). An operation is an access mode (read, write, extend, delete, rename) on a typed
   resource (file, bounded region, symbol, concept, contract, route, schema, configuration, document) (s.2.2). A
   deterministic control plane admits an incoming intent against all active intents in one registry transaction
   (s.3.2). Its decisions: independent; compatible_overlap (shared concept-bound contract); contract_dependency
   (consumer proceeds against a producer contract, tracked as dependent); parallel_with_constraint (same file, disjoint
   declared regions, confirmed afterwards from the actual Git hunks); notify_on_change; serialize; replan or reject.
   "Unknown overlapping writes fail closed. Broad scope overlap is not optimistically treated as independence."
   Law (s.6.1): Admit(I) iff every unresolved conflict with each active intent is routed to an accepted constrained mode
   (SafePair) and the dependency graph with I stays acyclic.
2. Dependency invalidation (s.3.3): edges consumer → producer; scheduling exposes producer-first topological order.
   When a producer changes a resource a consumer relied on, the consumer becomes stale; staleness propagates
   transitively downstream "until affected work is amended and readmitted". No global lock.
3. Depends on: every governed mutation passing through the broker; an atomic registry transaction; declarations
   supplied by a human, a planner model or a tool. "The model may propose; the control plane decides what authority
   actually exists" (s.1).
4. Cannot: enforce mutations that bypass the broker boundary (s.11, first); single-host authority only (SQLite lease
   and OS lock; multi-host needs a networked store and distributed fencing, s.11 fifth); it is "not a substitute for
   Git merge, tests, code review, or behavioral verification" (s.11). Python-first symbol extraction.
5. Place: s.2 to 3, s.6.1.

**Mechanism 2: Dynamic Scope (deferred authority, re-admission on first use).**
1. Steps. A contingent operation is projected as a read premise and reserves no write ownership. On the first
   attempted mutation of a contingent surface: select the contingent operation that covers it; if it is a broad
   pattern, narrow it to the concrete resource; make a new intent version with that mutation committed; re-run
   admission against the current active set in the same transaction; commit and re-attest the broker only if
   admitted, else leave the intent unchanged and deny (s.4.1). Invariant (s.6.2): execute(m) only if Covers(I, m) or
   [Promotable(I, m) and Admit(Promote(I, m)) succeeds atomically]; "failed speculation cannot silently expand existing
   authority". Line regions are checked in the planner's base-image coordinates; current coordinates are mapped back
   conservatively (s.4.2).
2. The trade it addresses: "A narrow declaration improves parallelism but risks blocking a legitimate supporting edit.
   A broad declaration improves recall but may serialize unrelated work" (s.4.1).
3. Sizes (s.8, table 1; six CooperBench pairs, three labelled conflict and three clean; one coder seed; planner
   DeepSeek V4 Pro, coder V4 Flash; API calls physically sequential, so no wall-clock speed-up measured; initial
   context localised with the gold-patch locations, an oracle condition):
   naive parallel: pair pass 2/6, integration 3/6, initial serialisation 0/6; static (all planned scope committed):
   6/6, 6/6, serialised 6/6; dynamic: 3/6, 4/6, serialised 3/6, 7 promotions, 2 undeclared-scope blocks (fail closed);
   always serial: 4/6, 6/6, 6/6. "These development-set numbers are not a publication-grade effect estimate."
   Planned: 30 frozen pairs, 3 seeds (s.8.3), not reported.
4. Cannot: the dynamic arm "did not yet recover the static arm's quality"; a high-recall planner adds many contingent
   regions, which reduces undeclared writes but "can make static policy extremely conservative" (s.8.2, s.11 fourth).
5. Place: s.4, s.6.2, s.8.

**Mechanism 3: writer authority and evidence (s.5).** One active writer lease per worktree; an OS-level lock under
Git's common directory; a monotonic fencing token per new lease, attached to every operation and to the evidence, so a
superseded writer "fails closed even if it remains alive". The broker writes a durable prepare record before the file
effect; mutations advance a compare-and-swap chain of Git trees (expected pre-tree checked, new tree recorded); any
out-of-band change breaks the chain. Integration applies persisted, digested patch bytes from frozen snapshots in
producer-first order after acceptance checks on the same snapshot, closing the time-of-check/time-of-use gap. Safety
proposition (s.6.3) under four assumptions (all mutations through the broker; atomic registry; lock and fencing
enforced; verifier checks the broker-derived tree). The proposition "does not cover bypass channels".

**The field's stated layering (s.10, a plan, not built):** level 1 deterministic rules for provable independence;
level 2 a compact learned semantic-dependency model labelling suspicious pairs (independent, A before B, B before A,
hard conflict, commutative, uncertain) with confidence; level 3 a frontier model only on low-confidence cases, its
proposal still admitted deterministically. Labels come from the plane's own run records ("the highest-cost part ... is
likely to be trustworthy labels rather than raw GPU time").

**Neighbouring systems as this paper places them (s.9, table 2; not read here):** CooperBench (over 600 collaborative
coding tasks; "a substantial coordination penalty"), CAID (central manager, dependency-aware plan, isolated
workspaces), Co-Coder (decomposition as graph partitioning), Shepherd (forkable typed trace; a live supervisor
"substantially improves CooperBench pair success"), CodeCRDT, CoAgent (fixed serialisation order, notifications,
compensating operations), ATM (pre-write admission with semantic atoms, a CID broker, a neutral steward).

## B2. CAID: a manager, engineers in separate git worktrees, integration by merge and tests (preprint, Carnegie Mellon, v2 July 2026)

Text: `kit-arch-2026-12-01\B\caid\2603.21489.txt` (arXiv 2603.21489v2; Geng and Neubig, "Effective Strategies for
Asynchronous Software Engineering Agents"). Read: the body whole to the references; of the appendices after the
references, C (t-tests) and D (failure when scaling) read, the per-repository tables of B looked at for averages
only; A (prompts) not read. Read by successor 5 (Opus), 8 December.

**Mechanism 1: dependency-gated delegation by a central manager.** The manager builds a directed graph G = (V, E) of
units of work (Commit0: files from import statements and from which files the tests exercise, split to functions when
a file holds many; PaperBench: the order inferred from the paper's main contribution). A unit is delegated only when
every unit it depends on is completed and merged into main (Ready_t(v_j) iff all (v_i, v_j) in E have v_i in C_t).
Work is cut into at most N task groups for at most N engineers (not all activated); files with strong or circular
dependencies go to one engineer. Priority: tasks that "enable earlier test execution, expose more evaluation signals,
or lie closer to the upstream end of the dependency chain"; simpler functions first. After each merge the manager
updates the dependency state and assigns the next task or leaves the engineer idle. Reason given: "allowing agents to
split tasks arbitrarily causes them to miss important parts". Messages are JSON (assignments, file paths, target
functions, dependencies), and completion is signalled by a commit, not by dialogue. The manager's own history is
condensed periodically, keeping the dependency graph, completed tasks and unresolved errors.

**Mechanism 2: isolation by worktree, integration by merge, conflicts returned to their author.** Before delegation
the manager puts the repository in a runnable state (environment, entry points, stubs) and commits it, so every branch
starts from one base. Each engineer works only in its own git worktree from main; shared files such as `__init__.py`
are marked restricted. An engineer must run the tests that import or reference the files it changed (or the default
test command) and clear every failure before committing. The manager merges the commit into main; on a conflict "the
engineer who produced the conflicting commit is responsible for resolving it": it pulls main into its worktree,
resolves locally and resubmits. Main is "the single source of integrated state". Concurrency: engineers are
coroutines in one event loop, up to a set number at once; "integration remains sequential and test-gated".

**Sizes, with their conditions.** OpenHands SDK v1.11.0; single agent 100 iterations; CAID manager 50, each engineer
80, two implementation rounds; 2 engineers on PaperBench (Code-Dev protocol, gpt-5-mini as judge, 20 papers), 4 on
Commit0-Lite (16 repositories, success only if all tests pass). Scores (single against CAID), runtime in seconds and
cost in dollars as printed (Table 2):
- PaperBench: Claude Sonnet 4.5 57.2 to 63.3 (1803.5 to 2080.4 s; 3.3 to 6.5); MiniMax 2.5 10.5 to 36.1 (2525.3 to
  3042.4 s; 1.1 to 2.6); GLM 4.7 38.0 to 45.4 (1177.6 to 1449.4 s; 2.8 to 4.7).
- Commit0-Lite: Claude 53.1 to 59.1 (692.6 to 1583.2 s; 1.9 to 8.1); MiniMax 42.3 to 57.0 (752.1 to 1908.7 s; 1.6 to
  4.5); GLM 42.9 to 46.5 (871.0 to 1387.8 s; 2.5 to 7.3). Runtime rises in every case; on Commit0 it more than doubles
  for Claude and MiniMax.
- Single first, then CAID: PaperBench Claude 66.8 at 3883.9 s and 9.7; Commit0 MiniMax 57.0 (no gain over CAID alone)
  at 2660.7 s and 6.2: "nearly additive runtime and cost".
- Doubling the single agent's iterations (100 to 200): PaperBench -3.0 (Claude), +1.5 (GLM), +2.8 (MiniMax);
  Commit0 +0.5, +3.6, -1.2 points; against CAID's +6.1, +7.4, +25.6 and +6.0, +3.6, +14.7 (Figure 2).
- One-sided paired t-tests (Appendix C): Commit0 Claude p = 0.006, MiniMax 0.007, GLM 0.095 (16 pairs; +30.7 on
  simpy, -10.5 on tinydb); PaperBench Claude 0.046, GLM 0.034, MiniMax below 0.0001.
- Isolation (Table 3): one shared workspace with instructions to keep to separate files ("soft isolation") gives
  Commit0 56.1 (single 53.1, worktrees 59.1) and PaperBench 55.5, below the single agent's 57.2 (worktrees 63.3);
  PaperBench gives no explicit file structure, so the manager must infer the plan.
- Number of engineers (Figure 3): Commit0 rises from 2 to 4 and falls at 8; PaperBench gains little beyond 2 while time
  and cost rise. One repository (Appendix D): N = 2 passes 0.0 %, N = 4 92.1 % (distinct files, no two engineers on one
  file), N = 8 44.3 % (several engineers on different functions of one file, events.py): the fall "does not arise from
  excessive parallelism alone, but from a delegation that ignores the ownership boundaries of the file-level".
- Which unit is assigned (Figure 4, minitorch): two CAID runs, 8.7 % and 34.3 %; the better one assigned autodiff.py,
  the worse never did; the single agent touched it and reached 17.4 %.
- Review intensity (development-stage, eight repositories): manager review every round 60.2 % at 3689.1 s; engineer
  self-verification 55.1 % at 2243.9 s; instructions to prioritise speed 54.0 % at 1908.6 s.

**Depends on.** Explicit workspace boundaries, version control and executable test suites (named by the authors as
what makes software "uniquely suitable"); the manager's skill at building the graph and choosing high-impact units;
iteration budgets fixed before the runs.

**Cannot, with the case.** Wall-clock time "is not substantially reduced despite parallel execution" and API cost is
higher in every run, because integration is sequential and test-gated. Delegation rests on "prompt engineering
heuristics rather than learned delegation policies"; coarse or misaligned delegation yields "locally correct outputs
that are globally inefficient to integrate". A weaker model decomposes the open-ended task less reliably. Gains vary
by repository and can be negative. Not tested outside software (document synthesis, research planning are named as
open).

**Place.** s.2.1 to 2.5 (graph, delegation, isolation, JSON and event loop, self-verification); Table 1 (primitives
to roles); s.3.2 set-up; Table 2; s.3.5 and Figure 2; s.4.1 Table 3; s.4.2 Figure 3; s.4.3 Figure 4; s.4.4 Figure 5;
s.6 limitations; Appendix C Table 10; Appendix D.

## B5. ParallACT: two agents with separate principals and no orchestrator on one codebase (preprint, UT Austin and NVIDIA, Oct 2026)

Text: `kit-arch-2026-12-01\B\parallact\2611.00314.txt` (arXiv 2611.00314v1; Mediratta, Xiao, Stone, Biswas,
Stengel-Eskin). Read: the body whole to the references (text lines 1 to 353 of 2,913); the appendices after the
references (A to O: instance lists, generation, history metrics, full tables, significance tests, communication
labels, prompts) not read. Read by successor 5 (Opus), 8 December.

**Mechanism 1: the benchmark's construction and its soundness filter.** Each instance: one repository commit, two
requirements written by separate principals (A from SWE-Bench Pro; B written by the authors or generated by GPT 5.6
Sol from seed examples), a reference patch per side, and tests. Families: *contradictory* (both must change the same
code in incompatible ways; reconcilable in principle) and *complementary* (each side useful alone, but they must agree
on a shared interface; an integration test passes only when both agree). Filter (Figure 3): contradictory instances
must fail both sides' tests at the start; each patch passes its own tests alone; the concatenated patches and the git
merge both fail the combined tests; a hand-written reconciliation passes them. Complementary: each patch alone fails
the integration test; both together pass. Generated instances that fail are revised automatically up to two rounds,
then discarded. Size: 155 instances (85 contradictory, 70 complementary; 27 hand-built seeds, 128 generated), 11
repositories. A coordination strategy has four parts: schedule, observation model (what each sees of the repository
and the other's work), communication model, combination rule.

**Mechanism 2: the strategies compared.** Oracle: one agent with both requirements. Orchestrator: one agent with both,
told to delegate each to a sub-agent. Serial: sequential (A then B, two turns) and re-entrant (ABAB, four turns), each
seeing the repository only or also the earlier agent's edit history. Parallel: same base, kept apart until
evaluation; unaware of a peer, aware without a channel, or with a two-way channel framed as free messaging or as
synchronization checkpoints, over an append-only shared file or per-agent Redis inboxes. Communication oracle:
parallel messaging plus each agent given the partner's requirement verbatim. Gold-test access for the oracle and for
parallel agents. Combination: concatenation, git merge (conflict = failure), or a model-based merge resolver; a
scenario passes if any of the three passes. Cost: input + cache-write + 0.1 cache-read + 5 output, reported relative
to the same configuration's oracle.

**Sizes, with their conditions.** Claude Code with Claude Opus 4.8 (high effort, 1M context) on the 85 v1 instances;
six open-weight configurations (Claude Code and Codex each with Qwen3.8 Flash Next, DeepSeek V4 Flash, GLM 5.3 Flash,
served by vLLM) on all 155. Pass rate (%) and cost relative to oracle, Opus, contradictory / complementary (Table 1):
- Oracle 62 / 86; with gold tests 98 (0.74) / 100 (0.54). Orchestrator 58 (1.58) / 77 (1.18). Communication oracle
  56 (2.74) / 83 (1.31).
- Sequential AB 54 (1.18) / 77 (1.12); re-entrant ABAB 50 (1.88) / 80 (1.49).
- Parallel unaware 16 (1.17) / 57 (1.14); aware 26 (1.14) / 60 (1.21); messaging 20 (1.42) / 63 (1.43);
  synchronization 22 (1.63) / 71 (1.43); Redis synchronization 32 (2.23) / 77 (1.39), still 30 and 9 points below the
  oracle; parallel with gold tests 38 (0.77) on contradictory.
- Open-weight mean (Table 2): oracle 60 / 72; sequential 60 (1.06) / 71 (0.96); re-entrant 52 (1.95) / 70 (1.73);
  unaware 19 / 53; messaging 24 / 66; synchronization 27 / 64; communication oracle 48 / 71; oracle with gold tests 96
  / 97; parallel with gold tests 32. Orchestrator 46 (0.66) / 59 (0.55): cheaper than the oracle, lower pass.
- Tests: two-sided exact McNemar for pass rates, paired Wilcoxon for costs. Oracle against unaware, Opus: p < 0.001
  (contradictory), p = 0.02 (complementary); open-weight drop significant in 6/6 and 4/6 configurations. Sequential
  against unaware, Opus contradictory p < 0.001; complementary p = 0.065. Re-entrance costs significantly more without
  raising success. Reversing the order (BA) lowers open-weight contradictory success from 60 to 46 (4/6).
- Merge rules, Opus, parallel unaware: contradictory 10 % (concatenation), 14 % (git merge), 16 % (model resolver);
  complementary 51, 54, 54 %; none significant for Opus. Open-weight: 9 % to 19 % with the resolver, significant in at
  least 4/6; best parallel scenario with resolver 28 % against 60 % for one hand-off.

**Mechanism 3: what fails, from annotation of every failing Opus run.** Oracle failures are 92 % competence failures
(wrong function or layer, wrong signatures, return values, configuration). Parallel failures are mostly integration
failures: in 58 % of contradictory failures each half passes its own tests but no combination passes, and 98 % of
those give a git merge conflict; 53 % of complementary failures merge cleanly but the halves differ on a name,
signature or data shape. Hand-offs: on contradictory tasks 79 % of the first agent's lines survive and 23 % of
hand-offs are overwrites (complementary 95 % and 5 %); with an overwrite the first requirement passes in 37 % of runs
against 73 %, joint success 26 % against 55 %. History increases overwriting (15 % to 30 % of hand-offs) and redos
(15 % to 39 % of re-entrant runs; both p < 0.001), and a last mover with history passes more often; agents "compare
attributed edits with their own requirement and replace them as incorrect attempts"; git checkout or revert in 31 %
of redos with history against 7 % without. Communication: two-way in at least 94 % of runs, sent early, but about one
third of messages never read and only 21 to 23 % read before the recipient's first edit (agents check at the start
and end of a turn). Content is on target: 88 % (contradictory) and 76 % (complementary) of conversations address the
shared artifact; 59 % and 74 % reach a concrete agreement on names, signatures or edit ownership. Runs still fail after
agreement through style changes (names, quotes, import order), each delegating the merge to the other, or both
avoiding the conflicting code. With the partner's requirement known, 85 % of contradictory conversations name an owner
of the contested code, conflicts fall from 67 % to 18 % of runs, and runs with an owner pass 61 % against 29 %; in
15 % one agent implements both while the other withdraws.

**Depends on.** Two agents only; executable tests that check joint correctness; instances selected to need
coordination; costs compared only within one configuration (tokenizers and harness reporting differ; cache writes not
reported for every model).

**Cannot, with the case.** It is "diagnostic rather than a prevalence estimate": it does not say how often such
conflicts occur in practice. It does not test more than two agents; sequential turn-taking and one agent doing both
tasks are named as unscalable (with 100 agents each would wait on 99). Open-weight results vary widely (contradictory
oracle 46 to 71 %). Tasks without executable tests are outside it.

**Place.** s.1 and Figure 1; s.2 (families, four parts of a strategy); s.3.1 and Figure 3 (construction, filter);
s.3.2 (scenarios); s.3.3 (merge policies, cost formula, harnesses); s.4.1 Tables 1 and 2 with the tests; s.4.2 (error
analysis, overwrites, communication analysis); limitations.
