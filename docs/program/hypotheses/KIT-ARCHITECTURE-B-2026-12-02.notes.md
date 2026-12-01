# Notes of the second design session: the kit's architecture, design B (Fable, 2 December 2026)

Working notes behind `KIT-ARCHITECTURE-B-HYPOTHESIS-2026-12-02.md`. Brief: `research-tree/build/briefs/KIT-ARCH-DESIGN-B.md`.
The owner's words (in the brief, section 1, and in `research-tree/build/KIT-SPEED-STATE.md`) outrank everything here.
Method: `KIT-ARCHITECTURE-2026-12-02.notes.md`, section 3 (M0 to M9), with the rules of its section 2. Written as the
reading went, so that a successor can go on from this file if the window fills.

Not reached by a graph of thoughts: one designing session worked by the method of the first notes file's section 3; no separate runs generated or scored thoughts.

Standing: nothing is built, run, simulated, counted or fetched by this session. Every statement about a text names
where it was read. "Reading" marks this session's own step from a text to a session.

## B0. What was read, in order (kept current)

1. The brief; `KIT-ARCH-CURRENT.md`; the common brief's sections 1, 5, 6; the log's sections from "The owner on the
   delivered design" to the end; the board; both MECHANISMS files and the reasoning file, whole.
2. The first notes file's sections 1 to 3 whole (the bank, the 98 rules, the method).
3. The first design, whole. The supervisor's log, whole. The five audits, whole (E, F, C, B, A).
4. (below, as it happens) the field files and the teaching texts at their places.

## B1. M0: the frame, made explicit (A2, A24)

**The problem, as function plus wanted qualities.** A person gives Claude Code a job on a codebase. The kit must make
the finished, checked result exist sooner than stock Claude Code does, on any person's codebase. Wanted qualities: the
owner's seven measures; speed first, then throughput and cost (his words of 2 December name all three together).

**The ladder of "why" above it (A24), written because the first design fixed its level without saying so.**
- Level 0 (the first design's): arrange several sessions so that less of the job's work lies on one path.
- Level 1: make the checked result exist sooner. This admits everything that makes the path shorter, including a
  faster single session (a smaller window, a model chosen per part, reads side by side, the cache), which level 0
  shuts out by listing "the token rate" as the problem's own limit (audit B, 4.1).
- Level 2: make the work itself cheap to start, to move, to repeat and to throw away, so that the things the natural
  sciences do for speed (excess, spares, attempts and selection, starting ahead) become affordable. This is the level
  of the owner's sentence about DNA processes. Design B is written at level 2 and checked back at level 1.

**Mandatory conditions (his words).** A pipeline of nodes that cover each other's weaknesses. Ample justification from
the learning. No count of his past jobs as a ground. Fast output out. Token cost is not a reason to decline; the
design says what it does to tokens. The user's code must not be broken.

**The window as the limiting resource (M0 b).** Read whole: the audits, the first design, LANE-E, LANE-F. Of LANE-B,
LANE-C, LANE-A: the places the audits point to. Teaching texts: only where a choice leans.

## B2. The rules on "our way of looking" (the bank's second half), and what each turns up

His sentence: "we might be limited by our way of looking at things". The rules that speak to it, each with its place
in the bank (first notes file, section 2.2); where one is leaned on its source is opened (B8 lists what was opened).

| rule | what it says | applied to the first design | applied to this one |
|---|---|---|---|
| A26 (Ulrich ch. 4) | a representation makes exploration possible and limits what can be found; designs outside its grammar cannot be discovered in it; explore under more than one | Its three representations (stages with one form between; stocks and flows; functions mapped to components) all have **the session as the worker that holds what it read**. In that grammar "a worker that holds nothing" cannot be written down, so excess, spares and exchange always looked dear: each costs a whole warm session. | A fourth representation is added and used first: **the work as the carrier of state, workers as turnover at sites** (the cell's and the solid-support view). Then checked back under the other three. |
| A24 (Ulrich ch. 1 to 3) | four defects: the gap misdiagnosed; the problem framed so that good designs are excluded; only a corner explored; the thing built is not the plan. The level of the problem statement is chosen on purpose | Framed at level 0 (B1). Two design choices were written into "the problem's own limits" (one planner in series; a session's token rate), which excludes designs that act on them (audits B 4.1, 4.2; F finding 1; A finding 5). | Each limit in the hypothesis is called the problem's, this design's, or the platform's, with how it is known. |
| A5 (Heuer ch. 4, 6, 8) | all alternatives on the table before any is weighed; the first ideas are the usual ones; an alternative with no support yet is unproven, not disproved, and stays | Offers were dropped as "behind a count" or "no count asks" (E10, E13, E16, F7): no support yet was treated as a refusal. | Every declined item is re-weighed against the field's own condition for it (B3). |
| A16, A17 (RAMESES) | the unit is the mechanism, not the source row; what a system provides is not its mechanism | The chart weighed row by row; one mechanism the cell offers under four principles (start-up paid ahead: E1, E3, E15, E16) was dropped four times for four small reasons (audit E, F1). | B3 groups the declined items by mechanism before weighing. |
| A13 (NASA 4.4) | stay outside the designs; designers "become fond of the designs they create"; a borrowed part in a new setting is new development | The audits found parts marked "used" that are not in the design. | The first design is the record of one candidate here, not a base (the brief). Design B's borrowed parts are marked as new development, untested. |
| A6, A23 (SEP) | a likeness is a reason to look, not a result; a transfer stands on the connection inside the source field and on whether its critical features hold in the target | Done in writing for what it took (first notes, section 9); not done for what it dropped. | Done in the hypothesis for every part taken from the declined half, with the critical feature that fails for sessions named. |
| A25 (Ulrich ch. 4) | decide in a hierarchy, but go back and try other orders; explore in parallel, then select | The first cut was "how are sessions arranged"; the unit of work and the worker were inherited. | The first decision here is the unit (what a worker is and where state lives); the arrangement follows from it. |
| A4 (Heuer ch. 5) | more material raises confidence, not accuracy; accuracy comes from a better model of which variables matter | The variables of its model were work, span, start, check. | Adds the variables the audits show were missing: the size of a worker's window, what is prepared before the go, what is registered on the work. |
| A8, A10 | list the assumptions; attack the chosen line | Section 11 of its notes. | The hypothesis's refuters, and its section on weakest points. |
| P55 (Sterman) | blame the structure before the part | (not applied) | The pattern "bold offer declined for a small reason" came from a structure: a session-sized worker makes every excess cost a session. Change the unit and the reasons change. |

Short of the bank (said, not made up): the bank has no text on **how to tell a framing limit from a real limit
before testing**, beyond A24's ladder and A26's "more than one representation". Heuer's chapters 11 to 13 are on disk
and unread. A text on design fixation (the engineering-design literature) would fill it; none is on disk.

## B3. The declined half, as one inventory (every line of the first design's "not used" list; every "would change" finding)

Source of each line: the first design's section 13 (and the alternatives it ruled out in D84 to D89); audits E 5,
F 5 and 6, C 3 and 5, B 3, 4 and 6, A 4 and 5; the supervisor's 4.2. Grouped by mechanism (A16). The verdict column
is filled in B6 after the field files and texts are read; nothing is judged here.

**G1. Start-up paid ahead of need, in excess; the go is a cheap switch.**
- E16 capacity started ahead ("small, and no count asks"). E1's lost half: preparing a start place is loading the
  worker there, five to ten times as many as used. E3's spare at the site. E15 the next round started before this one
  ends ("nothing tells beforehand"). Audit E finding F1. Audit A 5 point 6 (a pilot: start ahead, bind late).
  Audit B 4.8 (what "warm" is on this platform: the cache; a fork of a small prepared prefix; rewind). D86 (b) fork,
  (d) writers kept warm between jobs. Audit B 4.7 (a copy's first build is part of a start).

**G2. State on the work, the worker holds nothing; hand-over.**
- Audit E section 2 (H1 to H8) and F2. Audit F section 6 (three forms: no hand-over along dependent steps; the purge
  with its recovery question; the support and the tag) and finding 6. Audit C section 5 (a stateless worker; the
  packet put together by a program; redo against wait). Audit B section 6 (five means; ownership as a transaction;
  the way up; a failure after its writer has gone; the planner's window). Audit A section 5 and finding 1 (actor
  against task; step boundaries; saved context; a queue outside the workers; the rescue list).

**G3. Several attempts and selection; redundancy.**
- E10, E11 (variants made ahead, the target selects; "behind a count"). E12 (overlap and a vote; "dear"). F7's
  completion by excess (two attempts on a small inherited step; "behind the same count"). Candidate IV (a race of
  whole attempts). D84 (d) several planners and a selector. Audit E F3 (variants weighed for the wrong job; the job
  whose target is found while working; memory). D87 (d) a model reviewer per piece; audit B 4.4 (a clean-context
  checker at each landing; decorrelated lenses). Audit C finding 7 (a fresh session is a second look, not a proof).

**G4. The planning divided; found work added by a program.**
- Audit F findings 1, 2, 4 (levels and boxes; order of levels; cut the large side again; the stop rule). F9's "more
  sites". Audit B 4.2 (recursive sub-planners). Audit A findings 2, 3, 5 (graph edits by the engine; places listed by
  a program from a rule; planners in levels; a sub-job planned when reached). Audit C finding 2. F2's balance
  ("size is not visible before the work").

**G5. The risky step early, small, with a second route.**
- F4 ("nothing tells beforehand which step is doubtful"). Audit F finding 3.

**G6. Strictness only where a result is inherited; the whole check off the path.**
- E8's second half (speed where the output is not inherited). D87 (e) a standing error rate and a repair pass.
  Audit B 4.6 (land on cheap checks; the whole check beside the work on snapshots). Audit C finding 4 (a check sized
  to what a change can reach; results remembered). G9 and audit B 4.7, audit A finding 7 (build slots; a second slot
  at the check; parallel units at the limiting stage: F15, audit F finding 7). The supervisor's point 1 (rule 11).

**G7. Registration: reads, classification of changes, growth of the plan.**
- Audit C findings 1, 2, 5, 6 (reads registered; escaping changes; signatures in the hand-in; history; kept order
  between jobs). The supervisor's point 2 (the code map: three demands). Audit B 4.5 (ranked and bounded for a model).
  Audit A findings 4, 6 (placement where a place finishes soonest; estimates per kind kept across jobs).

**G8. The speed of one session.**
- Audit B 4.1 (a model per part; serial turns; the cache; the size of the window) and 4.3 (the gate asks about the
  kind of job: is there a check that tells right from wrong; can the shared decisions be written).

**G9. Small or single items.**
- E13 names with distance. E12's repeat warning at the scripted edit (audit E F4). F3's tree of pairwise joins. C18
  regenerate instead of merge. W2 taking beyond unstarted work. W9, G14, the learned critic, the learned part (D91).
  The neutral merger and hot-file detector (audit B, G6, K4). The worker's notes returned to its planner; a notes
  folder (audit B 3, 6). F finding 5 (do not take the next dependent step from the writer that holds its
  predecessor). F finding 8 (a fault seen at several writers told to all). F finding 9 (bring the loops up from the
  inside, for testing). Audit E F6 (who clears a marker; "joins frozen" is not a hold; the stronger session starts
  from the failed piece's work). Audit C small points (a fault of two pieces; failures that exist before the job and
  flaky tests set aside). Audit B 4.9 (where the program runs). Audit C finding 3 and audit E F5 (the gain figure).

The verdict on every line above is in the hypothesis, section 9 (taken, with the decision and the field's
condition; or declined again, with the reason from a field).

## B4. Passages opened at the source by this session (short passages found by search; not whole texts)

Folder: `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\<letter>\`. Each carries the decision named.

| text (folder) | passage, as read | carries |
|---|---|---|
| E `jak-replication` | helicases "loaded ... in an inactive, double-hexameric form, and only a subset of them (10-20% in mammalian cells) is activated"; "extra-licensed origins serve as backups and are activated only when nearby replication forks slow or stall" | D93, D101 |
| same | Figure 11 C, D: the polymerase "is released from the beta clamp ... and the same molecule rebinds to a new beta clamp"; "a local pool of 'spare' polymerases" (tentative model) | D92, D99 |
| same | "the clamp loader brings the beta2 clamp to the primer terminus, after which the alpha and epsilon subunits bind the clamp"; "primase and Pol III are concurrently bound to the primed site"; replication "must be 'handed off' ... The polymerase switching requires clamp loaders"; Figure 10: "abandoned fork structures ... All pathways converge on the loading" | D99 |
| E `immune-kaiser-diversity` | "the immune system of the body has no idea as to what antigens it may eventually encounter" | D96, lane 3 |
| E `bionumbers-copytime` | Figure 2: "Nested replication forks ... multiple rounds of replication are taking place simultaneously" | D95 |
| E `bionumbers-error` | "an error in transcription would lead to many erroneous protein copies whereas an error in translation affects only one protein copy" | D97 |
| E `chaperone-jak` | "If demand for protein synthesis in the ER exceeds capacity, unfolded proteins accumulate" (the response that follows) | D97 (overload order) |
| F `uomus-combichem` | "large excesses of reagents can be used to drive the reactions to completion (greater than 99%)"; "intermediates ... are bound to the bead and do not need to be purified"; tagging: "two molecules are built up on the same bead ... a code for each step of the synthesis" | D96, D92, D99 |
| F `cee-douglas` | the distillation train replaced "with a black-box ... the details will have no effect on the equipment remaining"; "a weak coupling ... we may need to backtrack"; "a depth-first, least-commitment strategy that attempts to complete a base-case design before we consider any alternatives" | D94 |
| F `lethbridge-chem4000` notes 8; `imperial-disconn`; `corey-nobel` | "Robust. If one reaction doesn't work as planned, there is a 'plan B' for that step"; "A good disconnection visibly simplifies the target molecule"; "each of the precursors so generated is then examined in the same way" | D95, D94 |
| F `unican-batch`; `skogestad-plantwide`; `polimi-conceptual` | "Merge adjacent tasks whose sum of processing times does not exceed the cycle time"; "Bottleneck: Last constraint to become active as we increase throughput"; "Think carefully about where to place it! Difficult to undo later"; "necessary to provide a purge before recycling, in order to avoid the accumulation" | D100, D101, D99 |
| C `t3-rustanalyzer` | "the server is stateless, a-la HTTP ... the second request should include enough info to re-create the context from scratch"; "`Analysis` is an immutable snapshot of the state" | D92, D97 |
| A `ray` | Table 2: tasks (stateless): "Fine-grained load balancing ... High overhead for small updates, Efficient failure handling"; actors (stateful): "Coarse-grained load balancing ... Low overhead for small updates, Overhead from checkpointing"; the actor added to "amortize the overhead of expensive initializations" | D92 |
| A `aiida-engine`; `dask-policies` | a context "that is persisted between step transitions" (fragment); the worker where a task "will start running the soonest" (fragment) | D99, D101 |
| B `cc-docs/prompt-caching.md` | "The model doesn't remember anything between requests, so Claude Code re-sends the full context"; the match "is exact"; rewind "hits the earlier cache entry"; "Each request that hits the cache resets the timer"; the two buckets (main conversation, with `-p` runs and SDK turns: one hour on a subscription; subagents, workflows, teammates, forks: five minutes); "scoped to one machine and directory"; "Sessions you run in parallel in the same directory ... can read each other's cache"; a fork's "first request reads the parent's cache"; fan-outs held "up to 5 seconds" | D92, D93 |
| B `cc-docs/how-claude-code-works.md` | "Forking with `--fork-session` or `/branch` copies the history into a new session ID, leaving the original unchanged" | D93 |
| B `cursor-selfdriving`; `cursor-swarm-econ`; `cognition-multi-agents-working`; `agent-orchestrator` | subplanners, "This is recursive"; "accepting a small but stable rate of errors that requires a final reconciliation pass"; "Once a frontier planner has collapsed the ambiguity ... less expensive models simply have to follow it"; "this context efficiency, more than ... parallelism itself"; "decorrelated lenses stack"; review works best "when the coding and review agents do not share any context beforehand"; "a simple, verifiable success criterion"; "both controllers are never live at once"; "The session row is the commit point" | D94, D97, D100, D102, D99 |
| D `sre-book-ch25` | the four Workflow correctness guarantees (configuration tasks as barriers; a currently valid lease; uniquely named output files; the server token checked on every operation) | D97, D99 |
| D `pcsd-ch8-faults`; `ulrich-design-2012` | "to detect failures and stop the system before it reaches the next PUT"; a representation "constrains exploration to the boundaries of the grammar ... exploring designs using several alternative representations" | D97, section 1 |

## B5. M1 and M3: the job as functions, before forms

Functions a kit has to perform on a job (A12), each with what it must know and how it fails: find the code's
structure (fails by missing a link); decide the lane (fails by misreading size or kind); decide what is shared
(fails by a wrong decision that everything inherits); prepare a start (fails by going stale); hand out (fails by
idling or by waiting on a group); write a place (fails by wrong work, by silent decisions, by stalling); check a
write (fails by passing wrong work); join (fails on faults that belong to two places); check the whole (slow;
flaky); hand back (fails by stating what is not so); keep the state of the work (fails by living in a window);
recover from a stopped worker (fails by never being exercised). The first design maps the last two onto its
writers and its dispatcher by halves. Here each is a function of its own, mapped to the ledger and the site.

## B6. M4 to M6: the candidates on one sheet, read for what speaks against

| | A. the first design | B. sites and stateless workers alone | C. swarm with a tolerated error rate (the agent systems' most developed form) | D. one pipeline of A's and B's nodes |
|---|---|---|---|---|
| unit | warm session, a run | one place, state on the work | one narrow task per fresh worker | by dependence: place, or chain in one hand |
| start | on the path | a switch | context carried in by notes | a switch; warm along a chain |
| against it | the audits' six points; its gaps follow from its unit | silent decisions; chains; jobs of judgment; no check | built for runs of days with hundreds of workers and a simple success test; its error rate has no gate at a person | the most machinery; rests on B's one bet |
| what covers that | nothing inside it | A's joins and chain worker | nothing for a job that ends at a person | the bet is measured first; A's worker is the fallback |

Criteria fixed before the sheet (A14). Mandatory: the owner's conditions (B1). Telling the candidates apart: what
is left on the longest chain by the design itself; whether a worker can be exchanged; what a stopped worker costs;
where an error of meaning is found. D is chosen (hypothesis, D103).

## B7. The transfer test (A23) for each part taken from the declined half

| part | the connection in its home field | the features it depends on | missing or opposed for sessions | standing |
|---|---|---|---|---|
| state on the work | the next worker needs nothing from the last | the worker holds nothing | a session holds its window; but the window is text and can be copied | worth testing |
| loading ahead in excess | the go is a switch because the machine is already on | needs nothing later; does not decay; excess is cheap | the prefix lapses and goes stale; excess costs tokens | worth testing; the clock is part of it |
| the spare | a second worker is at the site | cheap, identical workers | a live spare session is dear; a loaded site is not | worth testing |
| next round early | output rises though one round cannot be shortened | the next round copies a fixed template | a later step depends on a pending one through its join | no bet once the join is fixed; a bounded bet before |
| variants and selection | the target selects among variants made ahead | variants differ; a selector from the target | sessions of one model fail alike; many jobs have no running selector | only with a running selector and difference made on purpose |
| excess to completion | nothing can be sorted between steps, so each step is driven past the point of doubt | excess does not harm the product | two writers on one text do harm it | as separate attempts or a stronger model only |
| planning by recursion and boxes | each side of a cut is its own target | independence of a box is known | code has hidden couplings | worth testing; borders checked, reads registered |
| doubtful step first | loss is put where it is cheapest | the doubtful step shows on the plan | whether a model's marking tells more than chance | worth testing |
| accuracy by inheritance | errors cost by how many inherit them | knowing who inherits | none found | carries |
| the tag | identity and history travel with the work | made by the same acts, small, machine-read | a model-written entry can mislead | programs keep the acts; the entry holds checkable items |

## B8. M7: the chosen pipeline reviewed as a system

- When writing is relieved, work piles at planning (hence levels), then at the checks (hence slots and the whole
  check beside the work), then at the platform's sessions and token windows (reported, not relieved).
- More side-by-side work raises bad work per detection (P28). The stock between a landing and the whole check is
  the room where that grows, so it is bounded and the bound is computed from measured rates.
- A slow branch at a join (P65): a slow box holds the last level. Its planner is one site; the dispatcher's free
  slots go to its longest chain first.
- Excess on idle slots: the population in circulation has a flat best range (P67); past it, machine load and
  token windows lower output. The dispatcher's order of spending is the rule; its sizes are to be measured.
- What each loop's model leaves out (P58): the retry loop leaves out that a model may fail the same way each pass
  (hence a computed way out); the clock leaves out what a lapsed site costs (open point 1 of section 5).
- What rework does to the rate of a line is in no text of the bank (first notes, 1.4): the bound on unchecked
  landings and the re-opened box are reasoning to be tested.

## B9. M8: the attack

Assumptions the choice needs, each with how sure and what would undo it.
1. A worker copied from a loaded prefix writes a correct place clearly sooner than a cold or a warm one. Not sure.
   The one related measurement (a fork of a large window, one start per arm) speaks against optimism. Undone by the
   first measurement of section 14.
2. A copied session reads its original's cache from the same directory, and an outside process can drive sessions
   at the rate needed. Read in documentation; not exercised.
3. Small workers keep coherence, given conventions in the prefix, entries, lenses and one hand along a chain. Not
   sure; the builders' accounts cut both ways.
4. Boxes hold. Not sure; code has hidden couplings.
5. Attempts made different fail differently. Not sure; the bank's rule says alike copies fail alike.
6. The token windows allow the width for the length of a job. Not known; no sizes are published.

Suppose it failed, reasoning backwards: the likeliest first cause is that a worker's first turns decide and do
not read, so nothing can be loaded ahead (audit E's own attack on its finding). The second: the machinery's own
faults (stale sites, wrong classification of a landed change) cost more than the path they remove. The third:
the platform binds at a handful of sessions. In each case the first design's worker inside the same pipeline is
what remains, and the measurement order of section 14 finds the first cause before anything else is built.

## B10. Narrowings, and what was left out (A20)

- Of the field files for agent systems, code structure and job software only the entries listed in the
  hypothesis, section 15, were read; the rest rests on the audits.
- No teaching text was read whole here. Passages were found by search around phrases the audits and field files
  quote, so a passage that speaks against a choice and uses other words would not have been found.
- Not weighed at all: a shared checkout for the fast phase (the genetics file's open idea); heat-integration-like
  sharing of build products across sites beyond naming it; anything on the person's turns.
- Texts that would bear on this design and are not on disk: process chemistry on hold points in a telescoped
  sequence; plant shift hand-over and batch records; start-up and shut-down; the documentation of task servers
  whose workers keep state; a text on design fixation. None was fetched. Nothing rests on them.
- This session's window: written as it went from the notes' first part on; the hypothesis was written in one
  piece after the reading, at a window this session estimates near 500 K and has not read from its transcript.
