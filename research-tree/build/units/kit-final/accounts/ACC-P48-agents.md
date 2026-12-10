# Account P48: AI agent systems as built (kit final design, step 2)

Reader P48, 10 December 2026, brief `research-tree/build/briefs/KIT-FINAL-STEP2-READ.md`. In the field's own terms
only; no judgment, no design, nothing carried over. Field account checked first: `kit-redo/FIELD-KIT-agents.md` (338
lines) holds no entry for SWE-AF, Codeswarm, the LangChain subagents or handoffs tutorials, or GPTSwarm (searched for
`swe-af`, `codeswarm`, `subagent`, `handoff`, `gptswarm`, `B9`, `B12`, `B13`, `B14`: no match), so every entry below is
new. Places are line ranges of the plain copy named in the table (the four markdown texts are their own plain copies).

| id | key | plain copy | lines | lines read | entries |
|---|---|---|---|---|---|
| X-280 | B12 | `research-runs\kit-redo-2026-12-07\kit\B-agents\swe-af\ARCHITECTURE.md` | 466 | 1-466 | 19 |
| X-283 | B14 (subagents) | `research-runs\kit-arch-2026-12-01\B\langgraph\langchain-multi-agent-subagents.md` | 789 | 1-789 | 7 |
| X-284 | B14 (handoffs) | `research-runs\kit-arch-2026-12-01\B\langgraph\langchain-multi-agent-handoffs.md` | 433 | 1-433 | 5 |
| X-281 | B13 | `research-runs\kit-redo-2026-12-07\kit\B-agents\codeswarm-kalowery\README.md` | 449 | 1-449 | 11 |
| X-277 | B9 | none could be made | - | 0 | 0 |

X-277 (GPTSwarm, arXiv 2402.16823): not read. The pdf on disk
(`research-runs\kit-arch-2026-12-01\B\gptswarm\2402.16823.pdf`, 626,688 bytes; the index gives 634,960) is cut short:
it ends inside a stream with no xref table or trailer. `pdftotext` (poppler, `/ucrt64/bin`) stops with "Couldn't read
xref table ... Couldn't find trailer dictionary" and writes nothing; Calibre's `ebook-convert` fails the same way (it
calls the same pdftohtml). No plain copy exists. The `README.md` beside the pdf is the GitHub repository's README, not
the paper, and was not read as a substitute. A fresh fetch is needed; this reader fetches nothing (CLAUDE.md rule 3).

---

# X-280. SWE-AF docs/ARCHITECTURE.md (B12)

## P48-1. Six-phase build with an embedded verify-fix loop and checkpoints (X-280, B12)
- What it is: one entry point, `build()`, "drives six phases in sequence, with an embedded verify-fix loop that makes
  the pipeline self-correcting": plan + git init (concurrent), execute issue DAG, verify, repo finalize, push + draft
  PR, result. When the Verifier finds a failed acceptance criterion, the Fix Generator writes fix issues that "feed
  back into the executor". "The entire pipeline is idempotent — checkpoints after every phase boundary allow
  `resume_build()` to restart from the exact failure point."
- Law: verify-fix loop "runs up to `max_verify_fix_cycles + 1` times. On pass, the build advances." (l.53).
- Sizes: "A typical build orchestrates 400–500+ agent invocations across 22 specialized roles; large builds scale into
  the thousands" (l.3). Six phases (l.28; the figure and text list five numbered phases plus a result, l.30-59).
- Conditions: git init "is non-fatal — its failure doesn't block the build" (l.49); repo finalize "Non-blocking —
  failure here doesn't affect the build result" (l.55). Phase 1 runs the planning chain and git init "via
  `asyncio.gather`" (l.49).
- Cannot do: none stated.
- Depends on: P48-2 (plan), P48-10 (level execution), P48-14 (checkpoints).
- Place: "Build Pipeline", l.3, l.26-59.

## P48-2. Five-agent planning chain that ends in an issue DAG (X-280, B12)
- What it is: "a five-agent pipeline that progressively refines a vague goal into a dependency-sorted graph of
  concrete work items": Product Manager (PRD with requirements, acceptance criteria, must-haves, nice-to-haves,
  out-of-scope), Architect (components, interfaces, decisions with rationale, file-changes overview), Tech Lead
  (review, P48-3), Sprint Planner (`PlannedIssue` items), Issue Writers. "what emerges is an **Issue DAG** — a
  dependency graph of *work items*, not agents. Agents are execution machinery; the DAG is the plan."
- Law: each `PlannedIssue` carries a name, acceptance criteria mapped from the PRD, `depends_on` edges, file manifests
  (`files_to_create`, `files_to_modify`) and an `IssueGuidance` block (P48-4) (l.75). Issue Writers "fan out in
  parallel across all issues, writing self-contained `issue-*.md` specs with full context so each coder agent can work
  independently" (l.90). Output `PlanResult`: PRD, architecture, review, sorted issues with sequence numbers, execution
  levels, file conflicts, and a rationale for the decomposition (l.98).
- Sizes: five agents (l.65).
- Conditions: none stated beyond P48-3.
- Cannot do: none stated.
- Depends on: P48-3, P48-4, P48-5, P48-6.
- Place: "Planning → Issue DAG", l.63-98.

## P48-3. Bounded architecture review that never blocks (X-280, B12)
- What it is: the Tech Lead reviews the architecture against the PRD in a bounded loop; if not approved, the Architect
  revises, "editing the existing architecture document rather than redesigning it from scratch".
- Law: "up to `max_review_iterations + 1` rounds ... If the loop exhausts, the last revision is auto-approved — the
  system never blocks on infinite review cycles." A revision that fails ("its harness times out, returns nothing, or
  produces an unparseable response") leaves the last completed architecture in place, the reason is recorded in the
  review summary, and planning carries on: "a revision that cannot finish costs the revision, not the whole plan".
- Sizes: none stated (the bound is a parameter; no default given).
- Conditions: "A fatal API error (billing, invalid credentials) still aborts the run."
- Cannot do: none stated.
- Depends on: P48-2.
- Place: "Planning → Issue DAG", item 3, l.73.

## P48-4. Per-issue guidance block set at planning time (X-280, B12)
- What it is: the Sprint Planner attaches to every issue an `IssueGuidance` block whose `needs_deeper_qa` flag "is the
  routing decision that splits execution into two paths — it's the sprint planner's judgment call on risk".
- Law: fields, quoted: `needs_new_tests: bool`, `estimated_scope: str  # "trivial" | "small" | "medium" | "large"`,
  `touches_interfaces: bool`, `needs_deeper_qa: bool  # route to flagged (4-call) path?`, `testing_guidance: str`,
  `review_focus: str`, `risk_rationale: str  # why this needs (or doesn't need) deep QA` (l.77-86).
- Sizes: four scope classes (l.80); flagged path 4 calls (l.82).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P48-15 (the two paths).
- Place: l.75-88.

## P48-5. Dependency levels by Kahn's algorithm (X-280, B12)
- What it is: `_compute_levels()` "runs **Kahn's algorithm** to topologically sort issues into parallel execution
  levels".
- Law: "Issues with no unmet dependencies land in level 0; issues depending only on level-0 work land in level 1; and
  so on. The algorithm detects cycles and raises immediately — a cyclic plan is a hard failure." (l.94).
- Sizes: none stated.
- Conditions: a cycle stops the build (l.94).
- Cannot do: none stated.
- Depends on: P48-2 (`depends_on` edges).
- Place: "From Issues to Levels", l.92-94.

## P48-6. Same-file scan per level, passed to the merger (X-280, B12)
- What it is: `_validate_file_conflicts()` "scans each level for issues that touch the same files".
- Law: "These aren't blocking — parallel issues can still run — but the conflicts are passed to the Merger agent so it
  can make informed resolution decisions when branches converge." (l.96).
- Sizes: none stated.
- Conditions: based on the file manifests of P48-2.
- Cannot do: does not keep two issues touching the same file out of the same level (l.96).
- Depends on: P48-2, P48-11.
- Place: l.96.

## P48-7. Inner loop: coder and reviewer, with a stuck window (X-280, B12)
- What it is: the innermost of "three nested control loops" (l.114). Default path: coder writes code and runs tests,
  reviewer approves, requests fixes, or blocks. Flagged path: QA and reviewer "run **in parallel** after the coder",
  a synthesizer "merges their feedback into a single fix/approve/block decision" and "detects stuck loops — if the
  coder is cycling without progress, it breaks the loop early".
- Law: "runs up to `max_coding_iterations` (default: 5) per issue". "A block stays reserved for security, crash and
  data-loss concerns." A blocking finding "gets a bounded fix pass first: blocking findings lead the feedback, and the
  loop escalates to the Issue Advisor when the same blocking finding survives the stuck window (three fix iterations)
  or the iteration budget is exhausted." (l.153).
- Sizes: default 5 iterations; stuck window 3 fix iterations; default path 2 calls, flagged path 4 calls (l.126,
  l.132, l.153).
- Conditions: escalation to P48-8 on exhaustion without approval (l.155).
- Cannot do: none stated.
- Depends on: P48-4 (path flag), P48-8.
- Place: "Pattern: Hierarchical Escalation Control", diagram l.116-151, text l.153.

## P48-8. Middle loop: the issue advisor's five recovery actions (X-280, B12)
- What it is: "activates when the inner loop exhausts without approval. It has five actions, each a different recovery
  strategy".
- Law: `RETRY_MODIFIED` "Relax acceptance criteria, retry the coding loop. Dropped criteria become technical debt";
  `RETRY_APPROACH` "Keep the same ACs but inject a different strategy"; `SPLIT` "Break the issue into smaller
  sub-issues. Handled by the split gate at the level barrier"; `ACCEPT_WITH_DEBT` "Record each gap as a typed,
  severity-rated debt item and mark the issue complete"; `ESCALATE_TO_REPLAN` "flag it for the outer loop" (l.157-163).
  "On the final invocation, the prompt explicitly warns that this is the last chance — biasing toward
  `ACCEPT_WITH_DEBT` or `ESCALATE_TO_REPLAN` rather than another retry." (l.165).
- Sizes: "`max_advisor_invocations` (default: 2) per issue" (l.165); five actions.
- Conditions: the general principle stated: "concentric control loops with increasing blast radius and decreasing
  frequency ... a developer retries locally, a tech lead changes the approach, a PM rescopes the project" (l.110);
  against "flat retry logic — the same agent retries the same task with no change in strategy, context, or scope",
  named "the most common failure mode in production agent deployments" (l.112).
- Cannot do: none stated.
- Depends on: P48-7, P48-9, P48-10 (split gate), P48-12 (debt).
- Place: l.108-112, l.155-165. (A "Retry Advisor", "Pre-advisor", appears only in the catalogue, l.398; its working
  is not described in the text.)

## P48-9. Outer loop: the replanner's four actions, defaulting to continue (X-280, B12)
- What it is: "fires when one or more issues in a level produce `FAILED_UNRECOVERABLE` or `FAILED_ESCALATED`
  outcomes. It sees the full `DAGState` (completed issues, failures, debt, replan history)".
- Law: `CONTINUE` "Proceed as-is. Skip downstream dependents of failed issues. Enrich them with failure notes";
  `MODIFY_DAG` "Restructure the remaining Issue DAG ... Rebuilds levels from scratch"; `REDUCE_SCOPE` "Skip
  non-essential issues to unblock the build"; `ABORT` "Stop the pipeline" (l.169-174). "Crash fallback: if the
  replanner agent itself fails (LLM timeout, malformed output), the system defaults to `CONTINUE`, not `ABORT`."
  (l.176).
- Sizes: four actions.
- Conditions: runs at the level barrier (replan gate, P48-10 step 8).
- Cannot do: none stated.
- Depends on: P48-10, P48-13.
- Place: l.167-176.

## P48-10. Structured concurrency within a level, a ten-step gate between levels (X-280, B12)
- What it is: "Issues within a dependency level execute concurrently via `asyncio.gather`"; between levels "a
  structured gate sequence runs". The level ends when all its issues have run: step 2 "all issues in the level run
  concurrently through the inner/middle loops", then steps 3 to 10, then the next level.
- Law: gate order: 1 worktree setup for the next level; 2 parallel execution; 3 result classification into
  "completed, completed-with-debt, failed-needs-split, failed-escalated, and failed-unrecoverable"; 4 merge gate; 5
  integration test gate "if the merger flags cross-boundary changes"; 6 debt gate; 7 split gate "generate sub-issues,
  inject them into remaining levels"; 8 replan gate; 9 checkpoint "save full `DAGState` to disk"; 10 advance "to the
  next level (or reset to level 0 if the replanner restructured the DAG)" (l.188-197). "every level produces a clean,
  tested, checkpointed state before the next level begins. No level starts on a dirty foundation." (l.199).
- Sizes: "A level of 5 issues can spawn 10–20 agent invocations in parallel (each issue runs its own inner loop)"
  (l.186); ten gate steps; five outcome classes.
- Conditions: stated against both "rigid sequential pipelines" (the "DAG trap") and "fully unstructured parallelism"
  (l.184).
- Cannot do: none stated. (The text gives no figure for time spent waiting at the barrier.)
- Depends on: P48-5, P48-11, P48-12, P48-9, P48-14.
- Place: "Pattern: Structured Concurrency with Barrier Synchronization", l.180-199.

## P48-11. Worktree per issue, then a merger that reads intent (X-280, B12)
- What it is: "Each parallel issue gets its own **git worktree** — a separate working directory on a dedicated branch
  (`issue/{NN}-{slug}`). Coders have full filesystem access without interfering with each other. No lock contention,
  no merge conflicts during coding." After the level, the Merger agent "reads the PRD, architecture context, and file
  conflict annotations from the planning phase" and, "When two issues modify the same file, ... understands *what each
  change intended* and produces a merged result that preserves both intents."
- Law: "If the merge fails, it retries once before marking branches as unmerged. After merge, worktrees are cleaned up
  — branches optionally deleted, working directories removed." (l.213). Merge result lists succeeded and failed
  branches, conflict resolution strategies used, and whether integration testing is needed (l.213).
- Sizes: one merge retry (l.213).
- Conditions: the text's stated reason: "A mechanical merge that resolves line conflicts can still produce logically
  broken code" (l.207).
- Cannot do: none stated.
- Depends on: P48-6, P48-10.
- Place: "Pattern: Agent Isolation with Semantic Reconciliation", l.203-213.

## P48-12. Typed debt and failure notes passed downstream (X-280, B12)
- What it is: relaxed criteria (`RETRY_MODIFIED`) and accepted gaps (`ACCEPT_WITH_DEBT`) "become **typed,
  severity-rated debt items** tracked in `DAGState.accumulated_debt`". "When an issue completes with debt, all issues
  that depend on it receive `debt_notes` ... Coders for downstream issues see these notes at the start of every
  iteration". On outright failure `_enrich_downstream_with_failure_notes()` passes `failure_notes` "explaining what was
  expected vs. what was delivered". Debt "surfaces in the final PR body".
- Law: debt item schema: `"type": "dropped_acceptance_criterion" | "missing_functionality" |
  "unmet_acceptance_criterion"`, `"criterion"`, `"issue_name"`, `"severity": "high" | "medium" | "low"`,
  `"justification"` (l.226-232).
- Sizes: three debt types, three severities.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P48-8, P48-10 (debt gate).
- Place: "Pattern: Graceful Degradation with Explicit Incompleteness", l.217-239.

## P48-13. Plan changed at run time, levels recomputed (X-280, B12)
- What it is: on `MODIFY_DAG` the replanner "can **restructure the entire remaining Issue DAG**"; `apply_replan()` in
  `dag_utils.py` does it in five steps, then levels are recomputed and execution restarts at the new level 0.
- Law: steps "Filter ... Remove ... Skip (preserved in state but not executed) ... Update (changed ACs, new
  dependencies, different approach) ... Add (new issues with auto-assigned sequence numbers)" (l.251-255). "After
  mutations, `recompute_levels()` runs Kahn's algorithm on the remaining issues, treating completed issues as
  already-satisfied dependencies. The DAG state resets to `current_level = 0`" (l.257). "Previous replan decisions are
  stored in `DAGState.replan_history` and fed back to the replanner on subsequent invocations" (l.259). Invariants to
  keep: "no cycles, no orphaned dependencies, no lost state" (l.245).
- Sizes: five steps.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P48-5, P48-9, P48-14.
- Place: "Pattern: Runtime Plan Mutation", l.243-259.

## P48-14. Durable execution: full state checkpoint and resume (X-280, B12)
- What it is: "Full `DAGState` is serialized to `.artifacts/execution/checkpoint.json` at every significant
  boundary"; `resume_build()` "loads the checkpoint, reconstructs the plan result from saved state, and calls
  `execute()` with `resume=True`. The executor ... skips already-completed levels".
- Law: checkpoint points: after initial DAG setup; before and after each level; after split gate; after replan
  applied; on build completion (l.271-275). State held: repo and artifact paths, plan summaries, all issues with
  current state, levels, completed/failed/skipped/in-flight lists, current level index, replan count and history, git
  branch tracking (integration branch, original branch, initial commit, worktree directory), merge results,
  integration test results, accumulated debt, adaptation history (l.277).
- Sizes: example "An agentic build that takes 30 minutes and fails at minute 25 must not restart from minute 0"
  (l.267); "a build that fails at level 3 of 5 doesn't restart from scratch" (l.279). Stated reasoning: without
  checkpoints, as workflows grow longer "the probability of *some* interruption approaches 1" (l.267).
- Conditions: resume is at level granularity (skips completed levels, l.279).
- Cannot do: none stated.
- Depends on: P48-10.
- Place: "Pattern: Durable Execution & Checkpoint Recovery", l.263-279.

## P48-15. Risk-proportional checking: two paths chosen at planning (X-280, B12)
- What it is: `IssueGuidance.needs_deeper_qa` routes each issue to the default or the flagged path: "lean paths for
  safe work, thorough paths for risky work".
- Law: "Default path (2 LLM calls): Coder → Reviewer. For straightforward issues — well-scoped, low risk, familiar
  patterns." "Flagged path (4 LLM calls): Coder → QA + Reviewer (parallel) → Synthesizer. For complex or risky issues
  — touching interfaces, large scope, unfamiliar territory. QA writes and runs tests independently. The reviewer
  evaluates code quality. The synthesizer merges both signals into a single decision, detecting contradictions and
  stuck loops." (l.291-293). `risk_rationale` records why (l.295).
- Sizes: 2 and 4 LLM calls per iteration of the inner loop.
- Conditions: the routing is decided once, by the Sprint Planner (l.88, l.289).
- Cannot do: none stated.
- Depends on: P48-4, P48-7.
- Place: "Pattern: Risk-Proportional Resource Allocation", l.283-295.

## P48-16. Shared key-value memory across issues (X-280, B12)
- What it is: with `enable_learning=true`, "a shared memory store across all issues in a build"; "injected into every
  coding iteration as additional context".
- Law: keys (written when / read by / content): `codebase_conventions` (first successful coder / all subsequent
  coders / naming, patterns, structure); `failure_patterns` (after any failure / all subsequent coders / "Last 10
  failure patterns with issue context"); `bug_patterns` (after any failure / all subsequent coders / "Last 20 common
  bug types with frequency and affected modules"); `interfaces/{issue_name}` (on issue completion / dependent issues /
  exported interfaces, created files, test status); `build_health` (continuously / orchestration agents / passing and
  failing modules, test counts, debt items) (l.307-313). "This is not a vector database or retrieval system — it's a
  simple key-value store with structured schemas, updated synchronously at known lifecycle points." (l.317).
- Sizes: last 10 failure patterns; last 20 bug types; five keys.
- Conditions: only when `enable_learning=true` (l.305).
- Cannot do: none stated.
- Depends on: P48-10 (lifecycle points).
- Place: "Pattern: Cross-Agent Knowledge Propagation", l.299-317.

## P48-17. Signed provenance for every agent call (X-280, B12)
- What it is: the AgentField control plane gives every node, reasoner and skill a Decentralized Identifier "via
  hierarchical BIP-44 key derivation"; "Every reasoner-to-reasoner call generates a cryptographically signed
  **Verifiable Credential (VC)**"; all VCs of a build are aggregated into a "workflow chain".
- Law: a VC holds caller and target DIDs, input/output content hashes, timestamp and execution metadata, signature
  from the caller's derived key (l.343-346). Sequence: register node, receive DID and keys; sign VC with caller DID,
  input hash, target DID; append output hash; submit workflow chain; control plane verifies (l.356-365). From any
  output one can trace "which agent produced it, what inputs it received, which agent produced *those* inputs, and so
  on, all the way back to the original goal" (l.370).
- Sizes: "three layers of cryptographic governance" (l.323): DID identity, execution VCs, workflow VC chain.
- Conditions: requires the AgentField control plane (l.323).
- Cannot do: none stated.
- Depends on: none in this text.
- Place: "AgentField Governance", l.321-372.

## P48-18. Roles with fixed tool sets and typed outputs (X-280, B12)
- What it is: "22 specialized agents across four phases. Each agent is a reasoner endpoint with typed input/output
  schemas and a defined tool set."
- Law: examples of the restriction: Tech Lead and Sprint Planner `READ GLOB GREP` only; Code Reviewer `READ GLOB GREP
  BASH` (no write); Coder and QA `READ WRITE EDIT BASH GLOB GREP`; QA Synthesizer "(none — LLM-only)"; Git Init,
  Workspace Setup, Workspace Cleanup, GitHub PR Creator `BASH` only (l.382-419).
- Sizes: 22 agents; four groups: planning 5, execution 7, git and merge 5, verification and finalization 4 (l.380-419;
  the counts sum to 21 rows in the tables).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: "Agent Catalog", l.376-419.

## P48-19. Model chosen per role by a layered resolution order (X-280, B12)
- What it is: "a single V2 model contract": a `runtime` and a flat `models` role map.
- Law: "Resolution order: `runtime defaults` → `models.default` → `models.<role>`" (l.435-437). Role keys: planning
  `pm, architect, tech_lead, sprint_planner`; coding `coder, qa, code_reviewer, qa_synthesizer`; orchestration
  `replan, retry_advisor, issue_writer, issue_advisor`; verification/git `verifier, git, merger, integration_tester`
  (l.428-433). Runtime `claude_code`: base default `sonnet`, special default `qa_synthesizer=haiku` (l.444). "Request
  runtime overrides take precedence"; with several gateway keys "the earlier one wins (OpenRouter, Infron, Runcrate,
  Cheaper Inference)" (l.456-466).
- Sizes: five runtimes; sixteen role keys.
- Conditions: runtime auto-selection by which keys are set (l.443, l.456-465).
- Cannot do: none stated.
- Depends on: P48-18.
- Place: "Model Configuration", l.421-466.

---

# X-283. LangChain docs, multi-agent "Subagents" (B14, subagents)

The page is product documentation for LangChain; it states no measured sizes. Lines 361-478 and 526-699 repeat one
code example for six model providers each; they hold no further mechanism.

## P48-20. A supervisor that calls subagents as tools, each in a clean context (X-283, B14 subagents)
- What it is: "a central main agent (often referred to as a **supervisor**) coordinates subagents by calling them as
  tools. The main agent decides which subagent to invoke, what input to provide, and how to combine results. By
  default, subagents are stateless—they don't remember past interactions, with all conversation memory maintained by
  the main agent. This provides context isolation: each subagent invocation works in a clean context window,
  preventing context bloat in the main conversation." (l.7).
- Law: key characteristics, quoted: "Centralized control: All routing passes through the main agent"; "No direct user
  interaction: Subagents return results to the main agent, not the user"; "Subagents via tools"; "Parallel execution:
  The main agent can invoke multiple subagents in a single turn" (l.33-36). The wrapped subagent returns
  `result["messages"][-1].content`, its last message only (l.62-65).
- Sizes: none stated.
- Conditions: "Use the subagents pattern when you have multiple distinct domains (e.g., calendar, email, CRM,
  database), subagents don't need to converse directly with users, or you want centralized workflow control. For
  simpler cases with just a few tools, use a single agent." (l.44). A subagent may still reach the user through
  interrupts (l.34, l.48). Distinguished from a router: "The supervisor is a full agent that maintains conversation
  context and dynamically decides which subagents to call across multiple turns. A router is typically a single
  classification step that dispatches to agents without maintaining ongoing conversation state." (l.40).
- Cannot do: none stated beyond the conditions.
- Depends on: none.
- Place: l.5-73.

## P48-21. Blocking or background subagent calls; the three-tool job pattern (X-283, B14 subagents)
- What it is: a subagent call is synchronous (the main agent "waits for each subagent to complete before continuing")
  or asynchronous (the main agent "kicks off a background job (typically in a separate process or service) and
  continues without blocking"). "Your choice depends on whether the main agent needs the result to continue." (l.89).
- Law: sync is the default (l.102). Async uses three tools: "Start job: Kicks off the background task, returns a job
  ID"; "Check status: Returns current state (pending, running, completed, failed)"; "Get result: Retrieves the
  completed result" (l.171-173). On completion the application must notify; "One approach: surface a notification
  that, when clicked, sends a `HumanMessage` like 'Check job\_123 and summarize the results.'" (l.175).
- Sizes: four job states (l.172). (The example's "150+ pages" is an illustration, l.146.)
- Conditions: sync when "Tasks have order dependencies (e.g., fetch data → analyze → respond)" or "Subagent failures
  should block the main agent's response" (l.119-121); trade-offs: "User sees no response until all subagents
  complete", "Long-running tasks freeze the conversation" (l.126-127). Async when work is independent, users should
  keep chatting, or "You want to run multiple independent tasks in parallel" (l.165-167); "Responsive, but more
  complex" (l.94). "async" here is not Python's `async`/`await` (l.98).
- Cannot do: the async mode has no built-in completion signal to the main agent in this text; completion is learned
  by polling `check_status` or by an application notification (l.148-160, l.175).
- Depends on: P48-20.
- Place: "Sync vs. async", l.87-175.

## P48-22. One tool per subagent, or one dispatch tool for all (X-283, B14 subagents)
- What it is: two ways to expose subagents. Tool per agent: each subagent wrapped as its own tool; the main agent
  "invokes the subagent tool when it decides the task matches the subagent's description" (l.225). Single dispatch
  tool: "a single parameterized tool to invoke ephemeral sub-agents ... a convention-based approach with a single
  `task` tool: the task description is passed as a human message to the sub-agent, and the sub-agent's final message
  is returned as the tool result." (l.229).
- Law: dispatch by name from a registry: `agent = SUBAGENTS[agent_name]` then `agent.invoke(...)`, return
  `result["messages"][-1].content` (l.284-306). "sub-agents may have the exact same capabilities as the main agent.
  In such cases, invoking a sub-agent is **really about context isolation** ... The sub-agent completes its work
  autonomously and returns only a concise summary, keeping the main thread focused and efficient." (l.264).
- Sizes: none stated.
- Conditions: tool per agent for "Fine-grained control over each subagent's input/output", "More setup, but more
  customization"; dispatch tool for "Many agents, distributed teams, convention over configuration", "Simpler
  composition, less per-agent customization" (l.183-184). Dispatch "trades flexibility in context engineering for
  simplicity in agent composition and strong context isolation" (l.231).
- Cannot do: the dispatch tool gives "less per-agent customization" (l.184).
- Depends on: P48-20, P48-23.
- Place: "Tool patterns", l.177-319.

## P48-23. How the supervisor learns which subagents exist (X-283, B14 subagents)
- What it is: "The **names** and **descriptions** associated with subagents are the primary way the main agent knows
  which subagents to invoke. These are prompting levers" (l.335). For the dispatch tool the list must also be given,
  in one of three ways.
- Law: system prompt enumeration ("Simple, but requires prompt updates when agents change"); enum constraint on the
  `agent_name` parameter ("Type-safe and explicit, but requires code changes when agents change"); tool-based
  discovery, a separate `list_agents` or `search_agents` tool called on demand ("Flexible and scalable, but adds
  complexity"; "enables progressive disclosure and supports dynamic registries") (l.343-347, l.482, l.515).
- Sizes: enumeration and enum for "Small, static agent lists (\< 10 agents)"; discovery for "many agents (> 10) or a
  growing registry" (l.345-347, l.355, l.486, l.519).
- Conditions: discovery when "Agent registry changes frequently or is dynamic", "You want to reduce prompt size and
  token usage", "Different teams manage different agents independently" (l.519-522).
- Cannot do: none stated.
- Depends on: P48-22.
- Place: "Subagent specs", l.333-699.

## P48-24. What the subagent is given: isolated or forked (X-283, B14 subagents)
- What it is: the wrapper's `some_logic` "controls how much context the subagent receives. Passing only the task
  description (`query`) keeps the subagent isolated. Passing the parent's message history
  (`runtime.state["messages"]`) instead seeds the subagent with prior work" (l.729). Other state keys may be passed
  if defined "in both the main and subagent's state schemas" (l.721-723).
- Law: modes (Deep Agents names): `mode: "isolated"` (default), receives "Only the task description", trade-off
  "Context isolation, but re-derives everything the parent already did"; `mode: "fork"`, receives "The parent's
  conversation history (and, in Deep Agents, the system prompt)", trade-off "Seeded with prior context, at the cost of
  a larger prompt and less isolation" (l.731-736). A forked subagent in Deep Agents "receives the parent's full message
  history (including tool calls) and system prompt" (l.731).
- Sizes: none stated.
- Conditions: isolated for "Focused work that needs little prior context"; forked for "Continuing a task the parent
  already started", e.g. "resuming a PR review or picking up a bug fix" (l.729, l.735-736).
- Cannot do: none stated.
- Depends on: P48-20.
- Place: "Subagent inputs", l.701-736.

## P48-25. What comes back: the final message, or added state (X-283, B14 subagents)
- What it is: the main agent sees only what the subagent returns. Two strategies: prompt the subagent to say exactly
  what to return, or format in code.
- Law: "A common failure mode is that the sub-agent performs tool calls or reasoning but doesn't include results in its
  final message—remind it that the supervisor only sees the final output." (l.742). In code, a `Command(update={...})`
  passes back state keys besides the final text as a `ToolMessage` tied to `tool_call_id` (l.743, l.763-772).
- Sizes: none stated.
- Conditions: returned keys must exist in the main agent's state (implied by l.763-766; the text states the schema
  rule for inputs at l.721-723).
- Cannot do: none stated.
- Depends on: P48-20.
- Place: "Subagent outputs", l.738-773.

## P48-26. Subagent state: fresh per call, or persistent; not visible from outside (X-283, B14 subagents)
- What it is: "By default, subagents use the **inherited checkpointer** mode—each invocation starts with fresh state,
  supports interrupts, and runs safely in parallel. If you need a subagent to maintain its own persistent conversation
  history across invocations, compile it with `checkpointer=True` (continuations mode)." (l.777).
- Law: "Because subagents are called inside tool functions, LangGraph cannot statically discover them. This means
  `get_state` with `subgraphs` will not return subagent state." To read nested state, "invoke the subagent from a node
  function in a custom graph instead." (l.779).
- Sizes: none stated.
- Conditions: the default mode is the one said to run "safely in parallel" (l.777).
- Cannot do: subagent state cannot be inspected through `get_state` when the subagent is called from a tool (l.779).
  The langgraph-supervisor package "is no longer actively maintained" (l.783).
- Depends on: P48-20.
- Place: "Checkpointing and state inspection", l.775-783.

---

# X-284. LangChain docs, multi-agent "Handoffs" (B14, handoffs)

Product documentation; it states no measured sizes.

## P48-27. Control passed by a tool that writes a persistent state variable (X-284, B14 handoffs)
- What it is: "tools update a state variable (e.g., `current_step` or `active_agent`) that persists across turns, and
  the system reads this variable to adjust behavior—either applying different configuration (system prompt, tools) or
  routing to a different agent." It covers "both handoffs between distinct agents and dynamic configuration changes
  within a single agent." (l.7). The term is credited to OpenAI, "for using tool calls (e.g.,
  `transfer_to_sales_agent`) to transfer control between agents or states" (l.11).
- Law: key characteristics: "State-driven behavior", "Tool-based transitions: Tools update the state variable to move
  between states", "Direct user interaction: Each state's configuration handles user messages directly", "Persistent
  state: State survives across conversation turns" (l.36-39). The tool returns a `Command(update={...,
  "current_step": "specialist"})` (l.57-66); a `ToolMessage` with the matching `tool_call_id` "completes this
  request-response cycle—without it, the conversation history becomes malformed. This is required whenever your
  handoff tool updates messages." (l.72).
- Sizes: none stated.
- Conditions: "Use the handoffs pattern when you need to enforce sequential constraints (unlock capabilities only after
  preconditions are met), the agent needs to converse directly with the user across different states, or you're
  building multi-stage conversational flows", e.g. "collecting a warranty ID before processing a refund" (l.43).
- Cannot do: none stated.
- Depends on: P48-28 or P48-29 (the two ways to build it).
- Place: l.5-78.

## P48-28. One agent re-configured per step by middleware (X-284, B14 handoffs)
- What it is: "A single agent changes its behavior based on state. Middleware intercepts each model call and
  dynamically adjusts the system prompt and available tools. Tools update the state variable to trigger transitions"
  (l.86).
- Law: in the example, `@wrap_model_call` reads `request.state.get("current_step", "triage")`, looks up a map of step
  to `{prompt, tools}`, and calls `request.override(system_prompt=..., tools=...)` before the model call (l.150-175).
  The tools available in a step are only that step's tools (triage: `record_warranty_status`; specialist:
  `provide_solution, escalate`, l.159-168). State persists across turns through a checkpointer (`InMemorySaver`,
  l.183).
- Sizes: none stated (the example has two steps).
- Conditions: "Use **single agent with middleware** for most handoffs use cases—it's simpler." (l.373). Message
  history "flows naturally" in this form (l.193).
- Cannot do: none stated.
- Depends on: P48-27.
- Place: "Single agent with middleware", l.84-185.

## P48-29. Distinct agents as graph nodes, handed off with Command.PARENT (X-284, B14 handoffs)
- What it is: "Multiple distinct agents exist as separate nodes in a graph. Handoff tools navigate between agent nodes
  using `Command.PARENT` to specify which node to execute next." (l.189).
- Law: the handoff tool returns `Command(goto="sales_agent", update={"active_agent": "sales_agent", "messages":
  [last_ai_message, transfer_message]}, graph=Command.PARENT)` (l.212-219). In the full example a router after each
  agent ends the run when "the last message ... is an AIMessage without tool calls", otherwise routes to
  `active_agent` (l.315-329); the start edge routes to `active_agent` or a default (l.332-336, l.345).
- Sizes: none stated.
- Conditions: "Only use **multiple agent subgraphs** when you need bespoke agent implementations (e.g., a node that's
  itself a complex graph with reflection or retrieval steps)." (l.373). Warning: "you must explicitly decide what
  messages pass between agents. Get this wrong and agents receive malformed conversation history or bloated context."
  (l.193).
- Cannot do: none stated beyond the warning.
- Depends on: P48-27, P48-30.
- Place: "Multiple agent subgraphs", l.187-373.

## P48-30. What crosses a handoff: the tool-call pair only (X-284, B14 handoffs)
- What it is: in subgraph handoffs "you control exactly what messages flow between agents"; the history passed must
  stay valid and small.
- Law: "LLMs expect tool calls to be paired with their responses, so when using `Command.PARENT` to hand off to another
  agent, you must include both: 1. The `AIMessage` containing the tool call ... 2. A `ToolMessage` acknowledging the
  handoff ... Without this pairing, the receiving agent will see an incomplete conversation and may produce errors or
  unexpected behavior." (l.381-386). Pass "only these two messages, not the full subagent history" (l.406). Reason:
  "The receiving agent may become confused by irrelevant internal reasoning, and token costs increase unnecessarily
  ... If the receiving agent needs additional context, consider summarizing the subagent's work in the ToolMessage
  content instead of passing raw message history." (l.415). On return to the user the final message must be an
  `AIMessage` (l.419).
- Sizes: two messages per handoff (l.383-384, l.407).
- Conditions: the example "assumes only the handoff tool was called (no parallel tool calls)" (l.388).
- Cannot do: the shown form does not cover parallel tool calls (l.388).
- Depends on: P48-29.
- Place: "Context engineering", l.375-419.

## P48-31. Three open choices the page leaves to the builder (X-284, B14 handoffs)
- What it is: considerations listed without a rule: context filtering ("full conversation history, filtered portions,
  or summaries? Different agents may need different context depending on their role"); tool semantics ("whether
  handoff tools only update routing state or also perform side effects"); token efficiency ("Balance context
  completeness against token costs. Summarization and selective context passing become more important as
  conversations grow longer").
- Law: none stated.
- Sizes: none stated.
- Conditions: "as conversations grow longer" (l.427).
- Cannot do: the page gives no rule for these choices.
- Depends on: P48-30.
- Place: "Implementation considerations", l.421-427.

---

# X-281. Codeswarm README, kalowery/codeswarm (B13)

A project README; it states no measured sizes (no timings, counts of tasks or workers, or pass rates). Lines 16-137 and
413-449 are installation, bootstrap and troubleshooting steps and hold no mechanism. The index's note that "which
system the inventory means is not settled" (STEP1-TEXTS row) is left as it is; this is the text on disk.

## P48-32. Two operating modes: ad hoc swarm and orchestrated project (X-281, B13)
- What it is: "a provider-agnostic execution system for orchestrating multi-node Codex workers on: Local processes
  (single machine), Slurm clusters (HPC), AWS EC2 + shared EBS" with "a router control plane, a backend API/WebSocket
  bridge, and a Next.js frontend" (l.3-9). Two modes: "ad hoc swarm operation with direct prompt routing" and "opt-in
  orchestrated projects with planner-generated task graphs, deterministic worker dispatch, live project/task UI, and
  project resume" (l.13-14).
- Law: none stated beyond the list.
- Sizes: three provider kinds (l.5-7). A terminal launch example uses `--nodes 2` (l.132).
- Conditions: the project mode is "opt-in" (l.14).
- Cannot do: none stated.
- Depends on: P48-33, P48-36, P48-37.
- Place: l.1-14.

## P48-33. Orchestrated project: one task at a time to an idle worker, each on its own branch (X-281, B13)
- What it is: a planner swarm plans; worker swarms execute; "Router schedules one task at a time to idle worker nodes,
  with each task executed on its own branch in an isolated per-worker repo checkout. A final integration task is
  appended automatically and runs after implementation tasks complete." (l.154-155).
- Law: flow: "1. Launch or select a planner swarm. 2. Launch one or more worker swarms. 3. In the web UI, create a
  project in one of two modes: plan from a spec plus planner swarm; create directly from an explicit task list" (l.149-
  153). Repository inputs: local git repo path, GitHub repo reference, or GitHub owner/repo "with create-if-missing
  behavior" (l.159-161).
- Sizes: none stated.
- Conditions: recommended presets `local-orchestrated-planner`, `local-orchestrated-worker` default to "real Codex
  workers, `approval_policy=never`, `sandbox_mode=danger-full-access`, native auto-approval, and
  orchestrated-worker-safe thread behavior"; `worker_mode=claude` also supported (l.179-182). Project flows apply
  "where the provider supports repository preparation" (l.207).
- Cannot do: none stated. (The text does not say how dependencies between tasks are ordered, nor how the integration
  task joins the branches.)
- Depends on: P48-34, P48-35.
- Place: "Orchestrated Projects", l.143-182.

## P48-34. Project resume reconciled against durable task branches (X-281, B13)
- What it is: "resume reconciles router project state against durable task branches in the canonical repo".
- Law: "assigned tasks can be recovered or reset"; "failed tasks can optionally be retried"; "worker swarms can be
  replaced at resume time" (l.165-168). Commands `project resume-preview` and `project resume` (l.173-174).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P48-33, P48-35 (durable control state).
- Place: l.163-175.

## P48-35. Router over a provider interface, workers on file mailboxes, durable control state (X-281, B13)
- What it is: frontend over WebSocket to backend; backend over TCP (`codeswarm.router.v1`) to the router; router
  through a provider interface (local, Slurm, AWS) to workers; workers write a JSONL mailbox the router reads (l.270-
  283).
- Law: "Core principles: Provider abstraction: router is backend-neutral. Event-sourced UI: frontend state derives from
  streamed events. Mailbox contract: worker inbox/outbox JSONL files. Durable control state: `router_state.json` and
  backend `state.json`." (l.285-290). Local provider "Spawns worker subprocesses", mailbox under
  `<workspace_root>/mailbox`; Slurm provider submits jobs through `slurm/allocate_and_prepare.py` and uses SSH "for
  `squeue`, `scancel`, inbox writes, and outbox follower" (l.296-307). Router command set: `swarm_launch`, `inject`,
  `enqueue_inject`, `queue_list`, `swarm_list`, `swarm_status`, `approve_execution`, `swarm_terminate`,
  `project_create`, `project_plan`, `project_start`, `project_resume`, `project_resume_preview`, `project_list`
  (l.313-326).
- Sizes: router on port 8765, backend 4000, frontend 3000 (l.54-56); fourteen router commands.
- Conditions: on macOS and other non-Linux hosts, "active-worker recovery now requires a fresh per-worker heartbeat
  rather than weak PID-only evidence. This prevents dead local swarms from being resurfaced as running after restart."
  (l.292). With `CODESWARM_CAPTURE_ALL_SESSION=1`, workers emit every raw session entry to the outbox as
  `session_trace` records (l.262-266).
- Cannot do: none stated.
- Depends on: none.
- Place: "Architecture", "Providers", "Control Commands", l.262-326.

## P48-36. Prompt routing by target selector, with a queue for idle targets (X-281, B13)
- What it is: prompts typed in the UI are sent to chosen nodes within a swarm or across swarms.
- Law: selectors `/all`, `/node[0,2-4]`, `/swarm[alias]/idle`, `/swarm[alias]/idle/reply`, `/swarm[alias]/first-idle`,
  `/swarm[alias]/all`, `/swarm[alias]/node[0,2-4]` (l.332-338). "Cross-swarm `idle` routes use the router queue and
  dispatch to the first target node with no outstanding work." (l.340). Queued items are shown with
  "source/target/selector/age/content" (l.341).
- Sizes: seven selector forms.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P48-35.
- Place: "Prompt Routing", l.328-341.

## P48-37. Work emitted by one swarm's final output is routed to another (X-281, B13)
- What it is: "Backend inspects `task_complete` final assistant output and auto-submits any line that matches
  cross-swarm syntax" (l.373).
- Law: matching lines: `/swarm[alias]/idle`, `/swarm[alias]/idle/reply`, `/swarm[alias]/first-idle`,
  `/swarm[alias]/all`, `/swarm[alias]/node[...]` (l.375-379). "This enables self-sustaining multi-swarm workflows where
  one swarm emits follow-on work for another." (l.381).
- Sizes: none stated.
- Conditions: only lines in the cross-swarm syntax, only in `task_complete` final output (l.373).
- Cannot do: none stated (no bound on such chains is given).
- Depends on: P48-36.
- Place: "Auto-Routing From Task Completion", l.371-381.

## P48-38. Execution approval held in the router's own flow (X-281, B13)
- What it is: "Codeswarm handles execution approval in its own UI/router flow (`exec_approval_required` -> `/approval`
  -> router `approve_execution`)." (l.186).
- Law: Codex is to be set to `sandbox = "workspace-write"`, `approvalPolicy = "never"` "To avoid conflicting prompts
  and write failures" (l.188-193). For Claude workers, "`approval_policy=never` maps to Claude bypass mode";
  "non-`never` approval policies route tool permissions through the normal Codeswarm approval UI" (l.209-210).
- Sizes: none stated.
- Conditions: "If Codex is left in read-only or on-request modes, commands may execute inconsistently or fail to write
  files." (l.201).
- Cannot do: none stated.
- Depends on: P48-35.
- Place: "Codex Sandbox and Approval", l.184-201; l.209-210.

## P48-39. Worker runtime and credentials by a fixed precedence; launch fails on a missing value (X-281, B13)
- What it is: Claude workers run "through the Anthropic Claude Code SDK/CLI path" on local, AWS and Slurm (l.205);
  their environment and model are chosen in a fixed order.
- Law: "1. `worker_mode=claude` selects the Claude worker implementation. 2. `claude_env_profile` injects a named
  Anthropic environment bundle ... 3. If no profile is selected, the worker uses inherited host env ... 4.
  `claude_model` overrides the model passed to the Claude SDK for that swarm. 5. `pricing_model` can override billing
  lookup independently" (l.223-227). "placeholder missing: swarm launch fails rather than silently running with
  incomplete auth" (l.233).
- Sizes: five precedence steps.
- Conditions: container workers use the image `ghcr.io/kalowery/codeswarm-local-worker:latest`, pulled if absent, else
  built from a Dockerfile "when a checkout is available" (l.237-238).
- Cannot do: none stated.
- Depends on: P48-40 (pricing model).
- Place: "Claude Runtime", l.203-238.

## P48-40. Usage accounted per model at swarm, task and project level (X-281, B13)
- What it is: "Router-side usage accounting is model-aware and no longer assumes a single model for the entire
  project." The UI shows "router-computed spend totals at the swarm, task, and project levels".
- Law: config `model_pricing` entries override a built-in catalog per model; launch-time `pricing_model` overrides the
  lookup label; if omitted, "router falls back to the resolved agent model; Codex defaults to `gpt-5.4`";
  "mixed-model task/project aggregates are labeled `mixed`" (l.244-249). Fields per entry: `input_tokens_usd_per_m`,
  `cached_input_tokens_usd_per_m`, `output_tokens_usd_per_m`, `reasoning_output_tokens_usd_per_m` (l.253-256).
- Sizes: four token classes priced per million (l.253-256); three aggregation levels (l.258).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P48-35.
- Place: "Model Pricing and Billing Tables", l.240-258.

## P48-41. Worker instructions layered from a persona directory (X-281, B13)
- What it is: a worker may be launched with an "Agent Persona": "a directory with: `AGENTS.md` at directory root
  (required); `skills/` subdirectory (optional)" (l.349-351).
- Law: a single selected file is copied to each worker workspace root as `AGENTS.md`; for a directory "only root
  `AGENTS.md` and files under `skills/` are copied"; skills go to `.agents/skills/...`; "repo root `AGENTS.md` is always
  prepended as a default baseline"; without user content the repo root `AGENTS.md` is used alone (l.355-359).
- Sizes: seven sample personas (l.363-369).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: "Agent Personas", l.343-369.

## P48-42. Checks: browser suite and runtime-aware smoke harness (X-281, B13)
- What it is: repository-level automation: CLI build, headless browser UI tests (Puppeteer: "launch flows, project
  creation, worker interaction, and project resume behavior through the live frontend"), local orchestrated project
  runtime smoke, resume smoke, AWS and Slurm runtime and project smokes (l.387-396).
- Law: "The project runtime smoke harness is runtime-aware and can be pointed at `mock`, `codex`, or `claude` for
  planner and worker swarms independently" (l.398), e.g. `--planner-runtime codex --worker-runtime claude --mode both`
  (l.401).
- Sizes: eight listed checks (l.387-394).
- Conditions: "AWS and Slurm smokes provision real remote workers"; GitHub-backed smokes "create temporary repos
  unless `--keep-repo` is set" (l.407-408).
- Cannot do: none stated.
- Depends on: P48-33.
- Place: "Automated Testing", l.383-411.
