# Audit B: the kit's architecture against the field "AI agent systems as built" (2 December 2026)

Auditor session (kind analyse, Fable), started by the top session 470516f5 on the owner's word. Brief:
`research-tree/build/briefs/KIT-ARCH-AUDIT.md`; the owner's words in `research-tree/build/KIT-SPEED-STATE.md` ("The
owner on the delivered design", "The owner's go for the audit") outrank it. Audited: the hypothesis
`docs/program/hypotheses/KIT-ARCHITECTURE-HYPOTHESIS-2026-12-02.md` (whole) and its notes file, sections 2.2, 3 and 4
to 13. Against: `arch/LANE-B.md` (whole) and the field's texts under
`C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\B\`, opened at the places named below.

Standing: nothing was run, counted, simulated or built. No file but this one was written. Every statement about a text
names the file and the place; "[mine]" marks my reasoning. No figure here is a prediction.

## 0. The answer first

**Judgment.** The field's record of what fails was used properly: the design's refusals of locks kept by sessions, of
a group awaited as a whole, of one part with every role, of decisions made inside actions and of a full gate on every
commit all stand when the texts are opened. The field's teaching on what makes one session fast, on dividing the
planning, on when side-by-side writers do not work at all, and on hand-over was left out, and two of those gaps sit
exactly where the design says its own weakest points are.

In short:

1. **Used as taught, and it carries the design:** one owner for each shared decision, written before the split and
   checked by a program (D84); run-time decisions and status kept by a program from observed facts (D89); nothing
   awaited as a group (D88, D89); loop and stall detection in code; landing only what passed on exactly the joined
   result. Six carrying passages re-opened by me agree with the wording the design uses.
2. **Two misreadings, one of them under the design's first weak point.** The "4 to 8 model calls for a fully scoped
   piece" that D86 leans on are, in the source, 4 to 8 whole agent runs (coder, reviewer, verifier), each with a
   budget of 50 turns and 1,800 seconds. It says nothing about how fast a writer reaches its first write. And the
   claim that in "every" shipped system the next hand-out is a model's turn is too wide: the product's own team
   runtime, one coding factory and one graph runtime hand out by code on readiness.
3. **Marked "used" in the design's list but not in the design:** the neutral merger for a conflict between two
   writers (K4, G6); the clean-context checker as each piece lands (K6, G10), which became one reader at the joins
   and one at the end; the result returned to its planner with its notes (only the event is kept, the content has no
   receiver).
4. **In the texts, bearing on speed, and absent from the design's chart:** a model chosen per part (a strong planner,
   faster writers); planning divided among sub-planners; the prompt cache as what "warm" means on this platform,
   with its five-minute life for helpers; a writer started as a fork of a small prepared prefix; precision before
   recall for anything put into a model's window; reads in one turn side by side; the builders' own condition for
   side-by-side writers (a simple check that tells right from wrong).
5. **The design holds two things as the problem's own limits that this field treats as design choices:** "the token
   rate" of a session, and the making of the shared decisions by one planner in series. Both are in section 1 of
   the hypothesis as limits "for any architecture". The field's texts show parts that act on both.
6. **Hand-over:** the design has the half a program can keep (joins, claims and results outside any window; runs
   bounded so a change of worker falls between places). It has no rule for the other half the field teaches: what a
   successor is told, how ownership of a place in work moves without loss or double work, what happens to a result
   that arrives after its writer is gone, and what the planner does when its own window fills. Section 6.

## 1. How I worked, and the rule each step rests on

The method is taken from the notes file, sections 2.2 and 3, not from the brief.

- **Take everything in before judging; make the frame explicit (A1, A2).** I read the field file, then the design and
  its notes, then the texts, and wrote no verdict until all three were read. My frame: the unit judged is a
  mechanism, not a source or a system (A16), and each is written as "in this context this mechanism gives this
  outcome" (A17). The verdict classes are the brief's, fixed before reading (A14).
- **Know how each item is known; re-open what carries the result (A7, A9, A21).** The field file is a session's
  account. For every passage a decision leans on I opened the text at the place. Section 9 lists what I opened and
  what I did not.
- **Chart, then interpret; empty cells are findings (A3, A11).** One row per principle and per candidate part
  (section 2). What is in the texts and in no row of the design's chart is section 3.
- **Ask of each row: supports, refutes or refines; reconcile conflicts by context before preferring one (A19, A22).**
  Used four times: over-reporting against precision; "a second look by the same model is no second look" against the
  builders' finding; fork against narrow brief; side-by-side writers against one writer.
- **Read for what speaks against (A7).** Each decision was read for the field's evidence against it; agreement that
  fits every alternative was not counted.
- **List what the choice needs, and suppose it failed (A8, A10).** Applied to the owner's ruling: where a choice or a
  refusal rests only on a count of his past jobs, I ask whether the field's teaching carries it or opposes it
  (section 5).
- **Read to separate alternatives, not for volume; record what was left out (A4, A20).** Texts were opened where a
  verdict depended on them. No transfer test (A23) was needed: this field is the target's own field. Its differences
  of setting (runs of days with hundreds of workers against jobs of minutes to hours) are treated as context (A17).

## 2. Every principle and candidate part of the field: what it teaches, what the design did, the verdict

Places are files under `...\kit-arch-2026-12-01\B\`. Verdicts: **as taught**; **changed, sound**; **changed, not
sound**; **not used, reason stands**; **not used, reason does not stand**; **claimed, not present**; **absent from
the chart**.

### 2.1 The principles (G1 to G15)

| id | what the field teaches, with the place | what the design did | verdict |
|---|---|---|---|
| G1 | In the product, "Who decides what runs next" is "Claude, turn by turn" for subagents, "The lead agent, turn by turn" for teams, "The script" for workflows (`cc-docs/workflows.md`, the table at line 21). But the team runtime also hands out by rule: "after finishing a task, a teammate picks up the next unassigned, unblocked task on its own", claims by file lock, dependents unblocked automatically (`cc-docs/agent-teams.md`, "Assign and claim tasks", "Architecture"). One factory schedules by dependency level in code (`swe-af/README.md`, "Why SWE-AF"). | D89: one fixed program decides starts, pace and take-in from observed facts. | **As taught** in direction. The premise "in every shipped system these decisions are the model's" is too wide (section 7). What no text has is sizes computed from the job's own measured rates. |
| G2 | "bottlenecked by the slowest worker. It was too rigid" (`cursor-selfdriving`, "Observing and hill-climbing"); "the entire system can be blocked while waiting for a single subagent" (`anth-research-system`, "Synchronous execution creates bottlenecks"); `parallel()` "waits for all of them", `pipeline()` runs one per item (`cc-docs/workflows.md`, line 313). | D88, D89: nothing awaited as a group; take-in per piece. | **As taught.** |
| G3 | "Agents held locks for too long, forgot to release them ... 20 agents would slow to the throughput of 1-3" (`cursor-selfdriving`, "Self-coordination"). "Task status can lag: teammates sometimes fail to mark tasks as completed, which blocks dependent tasks" (`cc-docs/agent-teams.md`, "Limitations"). "Display status is never stored. It is computed at read time from durable facts"; "Failed probes are NOT proof of death" (`agent-orchestrator/architecture.md`, "Mental model", "Termination guardrails"). | D85, D89: claims and done-state kept by a program from observed writes; an unknown stays unknown. | **As taught.** The strongest use of the field: it repairs the product's own documented fault. |
| G4 | The node given every role degraded: "sleep randomly, stop running agents, do work itself ... claim premature completion" (`cursor-selfdriving`, "Pathological behaviors"). "a planner never implements ... a worker never plans" (`cursor-swarm-econ`, "What the tree does for memory"). And: "When a planner feels its scope can be subdivided, it spawns subplanners that fully own the delegated narrow slice ... This is recursive", "making planning itself parallel and recursive" (`cursor-selfdriving`, "The final system design"; `cursor-scaling`, "Planners and workers"). | Separate parts for planning, dispatch, writing, sorting, landing. One planner. | **As taught** for the separation. The second half, planning divided among sub-planners, is in the field file's G4 and its section 5 and is in no row of the design's chart and not in its list of things not used: **absent from the chart** (section 4.2). |
| G5 | "Actions carry implicit decisions, and conflicting decisions carry bad results" (`cognition-dont-build`, Principle 2). The fix that worked: "Planners make design decisions themselves rather than delegating them ... no two delegated subtrees decide the same question"; decisions in shared design documents, code carrying "a compile-checked reference back to its doc"; a reconciler (`cursor-swarm-econ`, "Split-brain design", "Contention between planners"). | D84: one planner writes the joins; a program builds the seams as stubs and runs the tests; a fresh reader reads them. | **Changed, sound** at the seams: a seam checked by a build is the field's own cheapest broadcaster. **Not covered:** the decisions the source names first are "style, edge cases, and code patterns" (`cognition-multi-agents-working`, the refresher). These are not seams and no check of the design sees them before the end reader (section 4.3). |
| G6 | "one gate ... that all work must pass through" became "an obvious bottleneck" (`cursor-selfdriving`, "Removing the integrator"). Later: workers "either overwrite the other change or abandon their own", so "a neutral third-party agent intervenes on merge conflicts"; megafiles flagged, commits blocked, an outside agent splits them (`cursor-swarm-econ`, "Merge conflicts", "Megafiles"). | D88: a program merges own copies and runs one check per batch; a failed batch is split; the piece at fault goes back to its writer. | **Claimed, not present.** Section 13 of the hypothesis lists G6 as used. No part resolves a conflict between two writers' changes; a writer sent back to merge around another's change is the case the source says workers do badly. Hot places are not detected. |
| G7 | "When we required 100% correctness before every single commit, it caused major serialization ... Many agents would pile on and trample each other" and "a final 'green' branch ... a quick fixup pass" (`cursor-selfdriving`, "Commit correctness"). "When there are many distinct failing tests, parallelization is trivial"; on one failing whole "Having 16 agents running didn't help"; the oracle and delta debugging (`anth-c-compiler`, "Make parallelism easy"). Test output of "a few lines", errors greppable, a sampled fast run (same text, "Put yourself in Claude's shoes"). | D87: cheap checks at each write, no full run per piece. D88: one whole check per batch, the batch split on failure. | **As taught** for the refusal of a full run per piece and for the split of a failed batch (the landed tree is the passing baseline the source says is needed). **Changed** on the gate: section 4.6. Output shaped for a model is implied ("with the failing place"), not stated. |
| G8 | "A subagent that isn't a fork starts fresh and may need time to gather context" (`cc-docs/sub-agents.md`, quoted in the field file). Agent runs "often spending >60% of their first turn just retrieving context"; a searcher returns "a list of files with line ranges" because "A fast model summary can draw wrong conclusion and mislead the smart model"; "Each serial turn has a big latency cost"; precision is put before recall because "polluting the context of the main agent was more detrimental than leaving some context out" (`cognition-swe-grep`, "Motivation", "What makes SWE-grep fast?", "Data and Evals"). The map sends "just the most relevant portions" inside a token budget (`aider-repomap`, "Optimizing the map"). | D82: a code map by a program, "built to over-report", feeding the planner. D86: joins and exact locations handed to each writer; fork refused. | **As taught** for locations instead of summaries. **Changed, not sound** for the over-reporting map into the planner's window (section 4.5). The support D86 names is **misread** (section 7). The refusal of the fork rests on one measurement and a count (section 5). |
| G9 | "the disk became the hotspot ... hundreds of agents compiling simultaneously ... working with the codebase (e.g. compilation) dominates time"; "All agents have their own copy of the repo, but most files and artifacts are identical" (`cursor-selfdriving`, "Infrastructure learnings"). Workflow agents are "fewer when Claude Code has fewer CPUs" (`cc-docs/workflows.md`, "Behavior and limits"). | Not used: "one slot only" (hypothesis, section 13 and open point 2). | **Not used, reason does not stand.** It is an admission, not a reason. The sorter runs a build and tests at every write of every writer, each in its own copy, so the design multiplies exactly the load this principle is about, and a fresh copy's first build is part of a writer's start (section 4.7). |
| G10 | Review works "best when the coding and review agents do not share any context beforehand"; the same model in two agents is not "self-biased/correlated in the same way"; the coder filters the findings, which "is key to preventing looping" (`cognition-multi-agents-working`, experiment 1). "decorrelated lenses stack"; "review is much cheaper than the work it audits" (`cursor-swarm-econ`, "Review lenses"). | One fresh reader on the joins, one on the joined change at the end. A model reviewer per piece is refused "by P45: the same model reading again is not a second, independent look". | **Changed, not sound.** The reason contradicts both this field's finding and the design's own use of a fresh reader as a check "of another kind". Placing the only review of the work at the end puts its findings on the path, which is the fault the design charges the present architecture with (section 4.4). |
| G11 | "'Generate 20-100 tasks' conveys the intent is larger scope"; "Constraints are more effective than instructions" (`cursor-selfdriving`, "Optimizing prompts"). Each subagent needs "an objective, an output format, guidance on the tools and sources to use, and clear task boundaries"; "Agents struggle to judge appropriate effort" (`anth-research-system`, the prompting principles). | Sizes computed and enforced by programs; a writer's brief is its joins, its places and the check it must pass. | **As taught.** |
| G12 | Five patterns caught by code over the event stream, on by default (`openhands-sdk/guides-agent-stuck-detector.md`, top). | D89, rule 13: stop a writer that loops or stalls. | **As taught.** What happens to its place afterwards is not said (section 6). |
| G13 | A stalled workflow agent "starts over from the same prompt ... without the stalled attempt's transcript. Files the stalled attempt already changed stay changed"; after a failure "a Failed agent in the middle of a fan-out reruns work that already finished" (`cc-docs/workflows.md`, "When an agent stalls and restarts", "Which agents run again"). Resumed subagents "retain their full conversation history" (`cc-docs/sub-agents.md`, "Resume subagents"). | Results kept as they land; a job stops cleanly with its kept results. | **As taught**, in outline. The second passage is a trap for any hosting of the dispatcher on the workflow runtime; the design does not say where its program runs (section 7). |
| G14 | Search over pipelines is offline, per class of task, against a score (field file, G14; I did not re-open these texts). | D91: no trained part now. | **Not used, reason stands** on the field's own terms. |
| G15 | Three nested loops: "Coder retries with feedback"; an advisor "retries with a new approach, splits work, or accepts with debt"; a re-planner "restructures remaining issues and dependencies"; budgets 5, 2 and 2 (`swe-af/README.md`, "Adaptive Factory Control", "Configuration"). | D87: back to the same writer; after a computed number of passes to "one fresh, stronger session", then to the planner. | **Changed, sound.** A count computed from the measured pass share needs a starting value before anything is measured; the source uses fixed budgets. "Accept with typed debt" survives only as the hand-back's list of what is not done. |

### 2.2 The candidate parts (K1 to K14)

| id | the part, as the field file offers it | in the design | verdict |
|---|---|---|---|
| K1 | A dispatcher in code that hands out the moment a piece is named and returns each result at once | Part 4, D89 | **As taught.** |
| K2 | A decision owner that writes the contract first | Part 3, D84 | **As taught**, with a program's check added. One planner only (section 4.2). |
| K3 | A context preparer returning verifiable locations; or forks; plus lessons of earlier pieces of the same job | Parts 1 and 5, D82, D86 | **Changed.** Locations: as taught. Forks: refused (section 5). Lessons of earlier pieces carried to later writers: **absent** (section 6). |
| K4 | Integration on conflict by a neutral merger; a hot-file detector | Listed as used under G6 | **Claimed, not present.** |
| K5 | A fault localiser in front of fixers | D88: split the failed batch | **As taught.** |
| K6 | A clean-context checker as each piece lands, beside later pieces, its findings filtered by the writer or planner | Two readers: at the joins and at the end | **Changed, not sound** (section 4.4). |
| K7 | Build, test and long-command slots scheduled with the sessions | One slot, at landing | **Not used, reason does not stand** (section 4.7). |
| K8 | A persistent worker with a queue; its window grows, so fresh starts are needed | D85: warm runs of bounded length | **As taught** for the run. The fresh start is not designed (section 6). |
| K9 | A watch part in code for loops and stalls | D89, rule 13 | **As taught.** |
| K10 | A learned critic in front of a real check | D91: not used | **Not used, reason stands.** The source calls it a prediction. |
| K11 | A landing gate in code on the exact result; a stale piece updated and checked again | Part 7, D88 | **As taught** (`openhands-sdk/software-factory.md`, "GitHub Delivery Watchdog"), with batches added from another field. |
| K12 | A failure ladder with counted budgets | D87 | **Changed, sound.** |
| K13 | A fact store and event router: facts observed, state derived, a failure routed to the session that owns the piece | D89 | **As taught** for the store. The routing has a gap when the owner is gone (section 6). |
| K14 | Offline tuning of the kit's own prompts, last | D91 | **Not used, reason stands.** |

## 3. In the field's texts, bearing on the design, and in no row of the design's chart

Each is in a text the field session read or kept. "Thin in the field file" means the field file mentions it only as
an example and did not raise it to a principle or a part, so the design session, which read the field file and not
the texts, could not have charted it.

| what the text teaches | place | standing in the field file |
|---|---|---|
| **A model chosen per part.** Planners on the strongest model, workers on faster ones: "Once a frontier planner has collapsed the ambiguity into a detailed, explicit instruction, less expensive models simply have to follow it". Its limit: "When the judgment is the deliverable, delegating it backfires"; an earlier form failed because "the small model would misinterpret the instructions of the large model". | `cursor-swarm-econ`, "Trees and leaves", "Model economics"; `cognition-devin-fusion`, the examples; `cognition-dont-build`, "Edit Apply Models"; `swe-af/README.md` ("assign different models per role"); `aider-architect` | Thin: rows of its pairing table only. |
| **Planning divided.** Recursive sub-planners, each owning a slice and its decisions. | `cursor-selfdriving`, "The final system design" | In G4 and section 5; dropped by the design's chart. |
| **The builders' condition for side-by-side writers.** The large swarm results "all share a property most real software doesn't: a simple, verifiable success criterion"; what works otherwise keeps "writes ... single-threaded". "most coding tasks involve fewer truly parallelizable tasks than research". "For sequential tasks, same-file edits, or work with many dependencies, a single session or subagents are more effective." | `cognition-multi-agents-working`, "What Changed", "What We Know Today"; `anth-research-system`, "Benefits"; `cc-docs/agent-teams.md`, "When to use agent teams" | Half: the single-writer finding is quoted under G5; the condition is not. |
| **What "warm" is on this platform.** Every turn re-sends the whole window; the cache makes the re-read fast and expires when idle. Helpers, workflow agents and teammates get five minutes by default, the main conversation an hour on a subscription. A first turn after expiry "can be noticeably slower". Sessions in different directories "miss each other's cache". | `cc-docs/prompt-caching.md`, "Cache lifetime", "Which TTL each request gets", "Cache scope"; `cognition-devin-fusion` ("most cached inputs only have a 5-minute expiry") | The fork's shared cache and the 5-second hold are in G8; the life of the cache is not. |
| **A start from a kept prefix.** A fork "inherits the parent's system prompt, tools, and conversation history exactly, so its first request reads the parent's cache"; a rewind "truncates back to a prefix that is already cached, rather than building a new one as compaction does". | `cc-docs/prompt-caching.md`, "Subagents and the cache", "Compacting the conversation" | Forks: in G8. Rewind: not. |
| **Reads side by side in one turn.** "Each serial turn has a big latency cost"; the lead "spins up 3-5 subagents in parallel" and "the subagents use 3+ tools in parallel". | `cognition-swe-grep`, "What makes SWE-grep fast?"; `anth-research-system`, the prompting principles | Thin: inside G8's evidence. |
| **Pull instead of push.** The idle worker takes the next ready task itself, under a rule the runtime keeps. | `cc-docs/agent-teams.md`, "Assign and claim tasks"; `anth-c-compiler`, "Running Claude in parallel"; `cursor-selfdriving` ("Workers pick up tasks") | In its table as an F cell; not drawn out. |
| **The hand-off note and shared notes.** A worker's hand-off "contains not just what was done, but important notes, concerns, deviations, findings, thoughts, and feedback"; a notes folder "automatically injected into every agent at start"; progress files and "a running doc of failed approaches". | `cursor-selfdriving`, "The final system design", "Ensuring freshness"; `cursor-swarm-econ`, "Letting agents shape the environment"; `anth-c-compiler` | Partly, under G2 and G8. |
| **Hand-over as a transaction.** One owner at a time, the new one checked before the old one stops, one commit point, a held queue for what arrives in between. | `agent-orchestrator/architecture.md`, "Session interface handoff" | One line under G13. |

## 4. What this field teaches that would change the design if it were used properly

Findings, each with the decision it touches and why it follows from the teaching. None is a redesign, and none comes
with a figure: the field gives directions and conditions, not sizes that carry over to these jobs.

### 4.1 The speed of one session is treated as fixed; the field treats it as a design matter (hypothesis section 1, limit 3; D85, D86, D87)

The hypothesis lists "the token rate" among the problem's own limits: "A chain of dependent writing cannot come out
faster than one session writes." The field's texts show four things a design sets that change what one session
delivers per minute, none of which is the vendor's fast output mode that the owner ruled out:

- **Which model writes.** The builders put the decisions on the strongest model and the bulk of the writing on a
  faster one, and say when that is safe: after the decisions have been made explicit. That is the design's own cut
  (joins by the planner, places by writers). The design never decides which model any part runs on, yet D87 sends a
  failed piece to "one fresh, stronger session", which supposes writers are not on the strongest model. The field's
  limit must travel with it: where "the judgment is the deliverable" the hand-down loses intent
  (`cognition-devin-fusion`, the examples), and a weaker model does not reliably know when to ask the stronger one
  (`cognition-multi-agents-working`, "Smart Friend").
- **How many serial turns.** The latency unit in these texts is the turn, not the token. A writer handed exact
  places can read them all in one turn. This is the field's real support for D86, and it is a better one than the
  line D86 cites: a brief with places removes the searching turns and lets the remaining reads go side by side.
- **Whether the window is read from cache.** Section 4.8.
- **How large the window is.** "a planner never implements, so its context never fills with low-level detail, and a
  worker never plans"; the builders "suspect the ability to scale ... comes from this context efficiency, more than
  from parallelism itself", present "even on moderately sized tasks" (`cursor-swarm-econ`, "What the tree does for
  memory"). The design's gain argument is about work side by side and the path; this second source of gain is in
  none of its arithmetic.

Why it matters for the owner's doubt about a moderate gain: the design's calculation moves work off the path and
leaves each session as fast as stock. For small and one-file jobs it says plainly that "no arrangement of sessions
gives much". The parts above act on every session, including the one session of a small job. Whether they give much
on these jobs is not known from any text; that they were not on the sheet is a fact about the design.

### 4.2 The shared decisions are called serial by nature; the field divides them by level (D84)

D84: "This is the one step that is serial by nature, so the design shortens it ... and does not pretend to divide
it." Section 8 says of two other fields that they gave no way to divide the making of the shared decisions. This
field gives one, and the field file names it first in its list of what the best systems do: a root planner fixes what
its slices share, each sub-planner owns the decisions inside its slice, with the rule that no two subtrees decide
the same question. What is serial by nature is then only the top level. The condition in the source: it helped
"large projects and tasks where a single planner would otherwise get overwhelmed and develop tunnel vision". So it
bears on the longest jobs, where the design's own second weak point (the length of the first, serial step) is
largest. The design's chart drops it without a reason.

### 4.3 The gate asks only about size; the field's dividing line is elsewhere (D83, D81, D84)

D83 decides "from size alone". The builders' accounts put the line between jobs where side-by-side writers work and
jobs where they do not at two other questions: is there a check that tells right from wrong without judgment, and
can the shared decisions be written down before the split. The design answers the second for seams (a signature, a
schema, a test). It has no answer for decisions that are not seams: the texts' own first examples are style, the
handling of edge cases, code patterns, and the same helper written twice by two writers. No check in D87 or D88 sees
these; the fresh reader at the end may. So the field would add to the gate a question about the job's kind, not only
its size, and would send a large job whose worth is judgment to the one-writer line with helpers that read, review
and advise. This is also the field's answer to where candidate II belongs: section 5.

### 4.4 The independent look comes too late and for the wrong stated reason (D87, D84, K6)

D87 refuses a reviewer per piece because "the same model reading again is not a second, independent look". The
field's finding is the opposite, and it is specific: independence between two runs of one model comes from what is
in each window; a reviewer that has not seen the writer's history finds faults the writer cannot. The design itself
relies on this (its fresh reader is counted as a check "of another kind"). Reconciled by context (A22): the rule on
copies of one program failing alike holds for copies given the same input; a reviewer with a clean window is given
a different input. What follows: the field places this look at each landing, beside later work, with the writer or
planner filtering its findings. The design places its one look at the work after everything is joined. A finding
there sends work back with the whole job waiting, which is the "error found late" that the design counts against
the present architecture.

### 4.5 An over-reporting map is fed into a model's window (D82)

D82 builds the map "to over-report" and lets "the planner prune". The rule that a structure estimate is safe when it
over-reports comes from another field and is right for a program that must not miss a dependence. For anything put
before a model this field teaches the reverse: precision first, because extra material lowers the quality of the
answer and the missing part is "a few searches away"; the tool the design borrows its map from sends only the
highest-ranked part inside a token budget. Reconciled by context: the full, over-reporting set belongs to the
programs (the dispatcher's claims, the sorter's choice of tests); what the planner sees should be ranked and
bounded, with the rest on request. As written, the pruning is done by model turns in the one step the design most
needs to keep short.

### 4.6 A whole check stands on the path of every landing, and its backlog stops new starts (D88, rule 11, D87)

The hypothesis's own list says the parts must meet "at least once, in one check of the whole". D88 runs the whole
check once per batch and rule 11 opens no new place while the backlog is above its size. The one system in these
texts that was designed for throughput took the gate off the path, accepted "a small but stable rate of errors" and
kept one passing branch at the end. D87 refuses that form because it "was built for runs of days". That reason is
the field session's own remark, not the text's; the text states it as a general trade ("Design for throughput
explicitly"). The systems that keep an exact gate before each merge were built to run unattended, not to be fast.
What follows is a condition, not a reversal: where the whole check is quick against a piece, D88 is the same thing
as landing one by one; where it is slow, every whole check after the first is a limit the design made, and the
field's form (land on the cheap checks, run the whole check beside the work on snapshots, split on failure) removes
it. The design's "refuted if" for D88 covers only the time to split a failed batch.

### 4.7 The machine (G9, K7; D85, D86, D87)

Not used, and it bears on three decisions. The sorter runs a build and tests at each write of each writer. Each
writer works in its own copy, and a fresh copy has no build products, so a writer's first checked write waits for a
first build in that copy. Sessions in different directories also cannot read each other's cached prefix
(`cc-docs/prompt-caching.md`, "Cache scope"). So "a writer's start" in D86 is more than the time to a first write:
it includes the copy's first build and an uncached first request. The field's part for this (command slots counted
with session slots; shared build products across copies) is absent. On one 12-core PC this decides how many writers
help.

### 4.8 What "warm" means on this platform (D85, D86, D89)

The design defines a warm writer by what it holds in its window. On this platform a session is also warm or cold by
its cache. A writer that waits longer than the cache lives (five minutes by default for helpers, workflow agents and
teammates; settable to an hour) pays a full uncached read of its window on its next turn. The design makes writers
wait in three places: behind the landing backlog (rule 11), on a long command (D90), and idle until a slow run
releases places (D85). What follows: the cache's life is a clock the dispatcher has to keep, an idle writer past it
is no longer the cheap choice, and the setting that lengthens it is part of the kit. The same texts give a start the
design did not chart: a writer begun as a fork of a small prefix prepared once (the joins and the places), which
reads that prefix from cache, and a writer returned to that prefix by a rewind between places instead of growing.
The design's refusal of forks was about a fork of a lead's whole window (section 5).

### 4.9 Where the program runs (D89)

D89 assumes "the platform's hooks or its script runtime" can host the program. From the documents: the script
runtime has "No direct filesystem or shell access", so it cannot run the sorter or the landing check itself, and it
resumes by start order. A mod has timers, can start a turn and message sessions, and reaches files and processes
through its API (`cc-docs/api.md`, "$.clock", "$.prompt.submit", "$.session.send", and its paragraph on what a mod
can reach; read at those lines only). Every system in these texts that does have code
in charge runs it as a process outside the sessions and drives them from there (`swe-af`, `agent-orchestrator`,
`anth-c-compiler`). And the team runtime already starts the next task without a lead's turn. So D89's "refuted if"
(the platform cannot start the next writer without a lead's model turn) can be answered by reading: it is not
refuted. Which host is used decides the cache class of the writers (4.8) and whether teammates exist at all
(teams are experimental and need an interactive session).

## 5. Choices that rest on counts of his past jobs: does the field carry them or oppose them

By the owner's ruling a count of past jobs is not a reason here. For each such choice: what the field teaches.

| choice or refusal | the count it rests on | the field's own teaching | result |
|---|---|---|---|
| D81: the present design (I) falls | counts 13, 15, 2 | Each limit has a builder's account: the fresh worker's orientation (G8), the wait for the slowest (G2), errors found late (G7), decisions made inside actions (G5), "Doing all planning upfront also made it hard for the system to dynamically readjust" (`cursor-selfdriving`) | **Carried.** |
| D81: one warm line (II) falls as the whole | 76 % of hours in jobs over 40 minutes; a ceiling of about 1.4 from counts | Opposed in part. One builder reports that what works in ordinary software keeps one writer and adds agents that contribute "intelligence rather than actions"; another that coding has fewer truly parallel parts than research. Others show many writers working where decisions are owned and a check exists. Reconciled by context: II is the field's form for jobs whose worth is judgment, III for jobs that can be checked. And II's ceiling was calculated without the single-session parts of 4.1, so it is not known. | **Not carried as stated.** The spine may stand; the reason does not, and II was "followed only far enough to judge". |
| D81: the race of whole attempts (IV) falls | count 11, with the rule on copies failing alike | No system in these texts races whole attempts for speed; repeated attempts are used for confidence. The rule's premise is weakened by 4.4. | **Carried**, by absence. |
| D83: no gate, and a gate by the model's judgment, both refused | count 15 | "Agents struggle to judge appropriate effort"; early versions over-spawned on simple queries; "Too small: coordination overhead exceeds the benefit"; the single session is advised for sequential work | **Carried.** |
| D84: a complete plan first is refused | the ceiling table | "Doing all planning upfront" was the fault of one builder's third design; a streamed plan pays when the work hides the planning time (`llmcompiler`, method only) | **Carried.** |
| D85: a fresh helper per file or per place is refused; warm runs chosen | counts 13, 15 | Carried in direction (the orientation cost is real; "5-6 tasks per teammate"). But the field's main answer is to carry context in, not to keep the worker: its strongest system gives each fresh worker one narrow task, and it warns that long windows make worse decisions. | **Carried with a caution:** the bounded run is the right hedge; the count is not the reason for it. |
| D86: a fork is refused as the main means | one measurement (one start per arm) and count 6 | Opposed in the blanket form. The product documents the fork as the means "when any other subagent would need too much background"; one builder found a fork of the full context the workable way to give a second model what the first one knows. What a fork costs is set by the prefix it inherits. | **Not carried.** The refusal covers a fork of a 158 K lead window, not a fork of a small prepared prefix. |
| D86: a short brief is refused | count 13 | Vague delegation produced duplicated and misdirected work; "Give teammates enough context" | **Carried.** |
| D87: one check at the end is refused | count 2 | Regressions spread until a gate blocked them; a check at each edit | **Carried.** |
| D89: the lead decides each hand-out, refused | count 15 | "Planners should wake up when their tasks complete to plan the next step"; G2 | **Carried.** |
| D90: the session waits on its command, refused | counts 4, 15 | "Claude can't tell time and, left alone, will happily spend hours running tests"; one builder hands the slow test run to a second agent | **Carried.** |
| Section 6: the expected gain | the earlier table, all of it | No text gives a size that carries over. Direction only: the builders' large gains came from work that is independent and checkable, from reads side by side, from a faster model under a strong planner, and from small windows. The first is in the design's arithmetic. The other three are not. | **Neither carried nor opposed.** The ceiling is a ceiling of the parts that were put on the sheet. |

## 6. The hand-over: what this field teaches, and whether the design has it

In this field the word covers three different things. The owner's question is the second and third.

1. **Hand-off as routing.** One agent passes control and the whole conversation to another; one acts at a time
   (`openai-agents-guide`, "decentralized pattern"; `langgraph/langchain-multi-agent-handoffs.md`). Not the owner's
   question, and not needed by the design.
2. **What the next worker knows.** The texts give five means, in rising cost:
   - *Do not hand over: resume the same worker.* A finished helper is resumed by its id with "full conversation
     history"; a teammate that is no longer running is brought back with its saved conversation when it is messaged;
     a helper that hits its turn limit returns a partial result and can be resumed (`cc-docs/sub-agents.md`, "Resume
     subagents"; `cc-docs/agent-teams.md`, "Use subagent definitions"). Its window is as full as it was and its
     cache is cold after the cache's life.
   - *Shrink the window in place.* Compaction, or a rolling summary of the middle of the history by a cheaper model
     (`openhands-sdk/arch-condenser.md`). Lossy: "instructions from early in the conversation can get lost"
     (`cc-docs/how-claude-code-works.md`); "hard to get right" (`cognition-dont-build`). It costs a cache rebuild,
     so it is done at a natural break; one builder changes model at that moment because the miss is paid anyway.
   - *Go back to a kept prefix.* Rewind or fork (4.8).
   - *Replace the worker and pass written state.* "agents summarize completed work phases and store essential
     information in external memory ... spawn fresh subagents with clean contexts while maintaining continuity
     through careful handoffs" (`anth-research-system`, appendix). A scratchpad "frequently rewritten versus being
     appended to"; "periodic fresh starts" (`cursor-selfdriving`, "Ensuring freshness"; `cursor-scaling`). Progress
     files and "a running doc of failed approaches and remaining tasks" (`anth-c-compiler`). The note says what was
     decided, tried, found and left, not what the code says.
   - *Keep what matters outside every window from the start.* Task records moved out of the messages because
     compaction lost them; status derived from facts (field file, G3).
   Two cautions in the texts: a restart from the same prompt loses the transcript while the files it changed stay
   changed; and a note written at the last moment may not get written, so the note is kept current while working.
3. **How ownership of work in progress moves.** One source treats this as a transaction
   (`agent-orchestrator/architecture.md`, "Session interface handoff"): the new controller is checked before the old
   one stops; the old one is drained or interrupted by a stated policy; "both controllers are never live at once";
   "The session row is the commit point", and if the new one fails to start the row is put back and the old one
   resumes; messages that arrive in between "are held in a durable outbox and delivered through whichever
   controller ultimately owns the session", with a key so a retry is not delivered twice; late events from the old
   controller are refused by its generation number; and where context was not inherited the record says so with a
   visible boundary, never claiming a continuity that was not proven. It also says what cannot be moved: a tool
   call in flight and a detached background process.

**Does the design have it?**

- It has the last means of point 2 and the frame of point 3: the joins, the claims and the landed results live
  outside every window; done-state comes from observed facts; runs are bounded so that a change of writer falls
  between places; an idle writer takes only unstarted places. A writer that starts is handed its joins and places.
- It does not have:
  - **What a successor is told.** A writer that takes over unstarted places, or the "fresh, stronger session" that
    takes a piece after its passes are used up, receives joins, places and "the failing place". It does not receive
    what the first writer tried and why it failed, nor what earlier writers of the job learned about the codebase.
    The field's texts treat exactly this as the content of a hand-over.
  - **The way up.** A writer's result goes to programs. The source of the "follow-up message" the design lists as
    borrowed whole sends the worker's notes, concerns and deviations to the planner that asked, so the planner
    re-plans on them. In the design only a newly found place reaches the planner. A writer that finds a join to be
    wrong has no stated path but a failing check.
  - **A failure that arrives after its writer has gone.** The landing check answers minutes later. By then the
    writer may have ended its run. "Back to the same writer" needs either a resume by id (the platform has it) or a
    held message delivered to whoever owns the piece next. Neither is stated.
  - **Moving a place in work.** A writer stopped for looping (rule 13) and a piece leaving the loop (rule 9) are
    hand-overs of work in progress. Nothing says the old writer is fenced before the new one starts, what happens
    to its half-made changes, or which of the two a late check result belongs to.
  - **The planner's own window.** The planner is the one session that lives for the whole job and receives every
    found place and every changed join. On the longest jobs it is the session most likely to fill. The design has
    no rule for it. Its joins are written down, so a successor could start from them; that is a property the design
    has by luck of its other choices, not a decision.
- On the state file's lead ("no hand-over for a session that fills its window"): confirmed from this field's side
  for the planner, and for any writer cut inside a place. For a writer between places the bounded run covers it.

The field does not offer a finished answer to the owner's remembered "problem and its solution". Its nearest
complete one is the transaction of point 3 for ownership, and the kept, rewritten note of point 2 for knowledge. One
builder lists the rest as open: "How does a child agent surface a discovery that should change its siblings' work?
How do you transfer context between agents without drowning the receiver?" (`cognition-multi-agents-working`, "What
We Know Today").

## 7. Claims of the design checked against the texts

- **"One builder reports 4 to 8 model calls for a piece handed over fully scoped (re-opened)" (D86; notes, section
  11, assumption 1).** The text: "Typical cost is 4–8 LLM calls (vs hundreds for a feature-level build)"
  (`swe-af/README.md`, "Use SWE-AF as a Sub-Harness"). The "hundreds" are the build's agent invocations ("400-500+
  agent instances"; its example lists "79 invocations, 2,070 conversation turns"). The 4 to 8 are therefore whole
  agent runs: a coder, a reviewer, a verifier, repeated up to three times, each with "agent_max_turns 50" and
  "agent_timeout_seconds 1800". The field file quoted the line without reading it as model calls in one place and
  wrote "4 to 8 model calls" in another; the design took the second. **It is no evidence on a writer's start.** The
  field's texts state no time to a first write for a worker handed exact places (the field file says so in its
  section 8). D86 keeps its other grounds: the direction (locations, not summaries), and the mechanism of 4.1.
- **"In every shipped system these decisions are the model's" (D89; "New here" 1).** Too wide. Hand-out by code on
  readiness exists in the product's team runtime (self-claim of the next unblocked task, automatic unblocking), in
  one factory (scheduling by dependency level), in the script runtime and in one graph runtime. The field file's own
  table has these cells. What the texts do not have: a split, a width, a run length or a backlog computed from the
  job's measured rates; and done-state from observed writes instead of a worker's mark. Claim 1 should be narrowed
  to that.
- **"A frozen script cannot grow with the job" (D89, alternative b).** Not what the document says. A workflow script
  "holds the loop, the branching, and the intermediate results"; its examples loop until a check passes or a list
  stops growing. Its real limits are others (4.9). The refusal may stand; the reason does not.
- **"New here" 3: a place given away while the plan is still being written.** New for coding among the texts the
  field session read. The mechanism itself (a planner that streams tasks, a unit in code that starts each when its
  dependencies are met) is published for tool calls in a paper kept on disk and not opened by the field session
  (`llmcompiler/2312.04511.txt`; I read its method lines only). The design adds the checked join.
- **"Borrowed whole: a result returned to its planner as a follow-up message."** Borrowed in half (section 6).
- **"Borrowed whole: a map of the code from syntax alone (one coding tool's repository map)."** The tool's map is
  ranked and budgeted; the design's is built to over-report (4.5). Changed, not whole.
- **The six passages the design says it re-opened from this field** (the slowest worker; the follow-up message; full
  correctness per commit; "actions carry implicit decisions"; locks; the per-item form of the script runtime): all
  read by me at the place; the wording agrees.

## 8. The field's most developed system, part by part, against the design

The design is close in shape to the last of one builder's five designs, with a contract-first front and an exact
landing gate from two other systems. Laid side by side (`cursor-selfdriving`, `cursor-swarm-econ`):

| part of that system | in the design |
|---|---|
| a root planner that owns the scope and writes no code | kept (part 3) |
| recursive sub-planners | dropped, no reason given |
| workers on own copies, each on one narrow task | kept, as runs of places (part 5) |
| one hand-off per task to the planner that asked, with notes, concerns and deviations | the event kept, the content dropped |
| decisions owned by planners, recorded, with a compile-checked reference; a reconciler | kept and strengthened at seams (stubs checked by a program) |
| no central integrator; a neutral merger on conflict; hot files split | replaced by a gate that takes batches; no merger |
| a small steady error rate and one passing branch at the end | refused |
| several review lenses with different inputs, stacked | reduced to one reader at the joins and one at the end |
| the strongest model for planners, faster ones for workers | absent |
| a short notes folder written by agents and given to every agent at start | absent |
| freshness: a rewritten scratchpad, summaries at the limit, fresh starts | bounded runs only |
| the machine's build and disk load as a throughput limit | named as open |

Added by the design and in none of these texts: claims below the file kept by a program from observed writes; joins
checked by a program before work spreads; sizes computed from the job's own rates; one operation written once and
applied to many places by a program.

## 9. Judgment, plainly

**Was this field's learning used properly, or picked from?** Both, and the line between them is clear. What the
field teaches about failure was used properly: read whole in the field file, charted row by row, re-opened at the
source where a choice leaned on it, and carried into the design with sound changes. What the field teaches about
getting speed, and about the conditions under which its own successes hold, was picked from. Three working parts of
the field's best system are listed as used and are not there; five are absent without a reason; and the design
describes this field in its own section 8 as "the record of what every builder leaves to the model and of what
failed", which is the half it took.

Part of the cause lies before the design. The field file raised the failure record to principles and left model
choice, the cache, the gate's real condition and the hand-over as examples inside other entries. The design session
read the field file, not the texts, and could not chart what was not offered as a row. The misread "4 to 8 calls"
has the same origin.

**The strongest thing the design took:** one owner for every shared decision, written before the split and checked
by a program, with every claim and every done-state kept by a program from what it observes. It joins the field's
two best-supported lessons and repairs the product's own documented fault.

**The most important thing it left:** the field treats how fast one session works, and how the planning is divided,
as things a design sets. The design wrote both down as limits of the problem, so the parts that act on them (a
model per part, reads side by side, the cache kept warm, a start from a prepared prefix, sub-planners) never reached
the candidate sheet. If the ceiling is the architecture's and not the problem's, as the owner suspects, this field
points at these two lines of section 1 of the hypothesis as where to look first.

## 10. What I read, and what I could not or did not read

- **Read whole:** the brief; the owner's two sections of the state file, and its sections on the research round's
  go and on papers; `arch/LANE-B.md`; the hypothesis; the notes file's sections 2.2, 3 and 4 to 13.
- **Texts opened by me, whole:** `cursor-selfdriving`, `cursor-swarm-econ`, `cursor-scaling`,
  `cognition-dont-build`, `cognition-multi-agents-working`, `cognition-devin-fusion`, `cognition-swe-grep`,
  `anth-research-system`, `anth-c-compiler`, `anth-effective-agents`, `aider-architect`, `aider-repomap`,
  `swe-agent/aci.md`, `swe-af/README.md`, `agent-orchestrator/architecture.md`, `openhands-sdk/arch-condenser.md`,
  `software-factory.md`, `guides-agent-stuck-detector.md`, `cc-docs/workflows.md`, `cc-docs/agent-teams.md`,
  `cc-docs/prompt-caching.md`, and the field session's own `_b2-notes.md` and `MANIFEST.md`.
- **Opened at matching lines only:** `cc-docs/sub-agents.md`, `cc-docs/api.md`, `cc-docs/how-claude-code-works.md`,
  `openai-agents-guide`, `llmcompiler` (method lines), `langgraph/langchain-multi-agent-handoffs.md` (the first 110
  lines).
- **Not opened; my rows rest on the field file's account:** the texts on searched pipelines (ADAS, AFlow, GPTSwarm,
  DSPy, DGM), ChatDev, MetaGPT, Magentic-One, AutoGen, the LangGraph runtime pages, the Deep Agents pages, the
  other OpenHands pages (critic, task tools, conversation, agent, overview, parallel tools), Codex and Gemini
  subagents, ADK, and the rest of `cc-docs` (hooks, agent view, projects, costs, headless, worktrees, cross-session
  messaging, events, scheduled tasks). G14, K10 and K14 are judged on the field file alone.
- **Papers on disk that neither the field session nor I opened:** `caid`, `storm`, `claim-plane`, `passes-alone`,
  `parallact`, `mast-why-fail`, and the papers of `adas` and `aflow` beyond what the field file states. Several are
  on writers side by side under version checks and on merges that pass alone and fail together, which bear on D85
  and D88. This is a gap in the field's ground, left by the owner's rule on papers; I did not close it.
- **Not on disk:** the factory's architecture document (so whether its scheduling waits for a whole level is not
  known), and the mods reference beyond `api.md` and `events.md` (so 4.9's statement on mods rests on those two).
- **By the brief's rule, not read:** the other field files, the measurements, the notes file's sections 1 and 2.1.
  Rules cited there by number (P45, P61 and others) are taken as the notes and the hypothesis state them.
- **Window (corrected after the supervisor's reading):** this session's window read about 690 K when the file was
  being written, past the line near 610 K; my own estimate had run low, as the brief warned. The file was written
  late, after the reading, not as I went. Nothing in it was cut, but the texts listed above as not opened stayed
  unopened, and no further reading was done after this note.

