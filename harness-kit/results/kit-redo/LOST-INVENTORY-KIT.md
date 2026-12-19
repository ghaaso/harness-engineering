# What was lost: the kit's other three fields and the designers' learning bank (inventory, 7 December 2026)

Written by the fetch session 1bf6598b (Opus, high) from the record, not from memory. Brief:
`research-tree/build/briefs/KIT-REDO-FETCH-KIT.md`. One row per item. "On disk" means under
`C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\<A|B|C|D>\`; such an item is read where it lies
and is not downloaded again. New texts go under `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\kit\`.

Why-lost codes: **U** on disk, never read whole; **P** on disk, read in part only; **NF** never fetched (named and left);
**NS** never looked for (a gap named with no source sought); **FF** download failed or came damaged; **SI** sign-in or
refusal page; **NO** not reachable in the open (said so, no route tried). The "state now" column is brought up to date
as the work goes; the final states are in `SOURCES-INDEX-KIT.md` and `FETCH-KIT-STATE.md`.

Fields: **A** the job-running software of laboratories, with scheduling (lane A); **B** AI agent systems as built (lane
B); **C** the structure of code and of work (lane C); **D** the designers' learning bank (session D).

## A. Laboratory job-running software and scheduling

| # | item | why | where the record says so | state now |
|---|---|---|---|---|
| A1 | Workers that keep state between tasks: TaskVine documentation (library tasks keep state; serverless functions on warm workers) | NF | LANE-A s.6 ("TaskVine's and Parsl's own docs are the place to look"); LANE-A-STATE "Remaining"; AUDIT-A s.9 ("Not on disk, and not fetched ... task servers whose workers keep state") | to fetch |
| A2 | Work Queue documentation (the master-worker system TaskVine succeeds) | NF | LANE-A s.6 ("Not fetched: ... TaskVine and Work Queue docs") | to fetch |
| A3 | HyperQueue documentation (task graph over pilot-style workers on a cluster) | NF | LANE-A s.6, LANE-A-STATE | to fetch |
| A4 | Parsl documentation (executors, pilot blocks, elasticity, memoisation) | NF | LANE-A s.6; LANE-A-STATE | to fetch |
| A5 | RADICAL-Pilot paper (`radical-pilot`) | P (audit A: sections 1 to 4.3) | LANE-A s.6; AUDIT-A s.9 | read the rest |
| A6 | Pilot building-blocks paper (`rp-blocks`) | U (fragments only) | LANE-A s.6; AUDIT-A s.9 | read |
| A7 | Parsl paper (`parsl`) | P (audit A: s.1 end to 4.3) | LANE-A s.6; AUDIT-A s.9 | read the rest |
| A8 | Flux paper (`flux`), hierarchical scheduling | U | LANE-A s.6; AUDIT-A s.9 "Not read" | read |
| A9 | AiiDA engine paper (`aiida-engine`) | P | LANE-A s.6; AUDIT-A s.9 | read the rest |
| A10 | AiiDA 1.0 paper (`aiida-1.0`), provenance graph, work chains | U | LANE-A s.6; AUDIT-A s.9 | read |
| A11 | Colmena paper (`colmena`), steering simulations by learned models | U (one line) | LANE-A s.6; AUDIT-A s.9 | read |
| A12 | DeepDriveMD paper (`deepdrivemd`), coupled simulation and learning | U | LANE-A s.6 | read |
| A13 | Ray paper (`ray`): tasks and actors, lineage, the global control store | P (audit A: 1 to 4.2.1, 5.2.1 to 8) | LANE-A s.6; AUDIT-A s.9 | read the rest |
| A14 | Dask futures page (`dask-futures`), actors and futures | P (audit A: "Actors") | LANE-A s.6 | read |
| A15 | Cromwell call caching (`cromwell-cache`) | U | LANE-A s.6, LANE-A-STATE | read |
| A16 | Pegasus "Optimizing workflows" 12.2.5 to 12.2.10, 12.3.2, 12.3.3, 12.6, 12.7 (`pegasus-optim`) | P | LANE-A s.7; AUDIT-A s.9 | read |
| A17 | Pegasus reliability page (`pegasus-reliability`) | U (not in any ledger) | on disk only | read |
| A18 | Nextflow `workflow.mdx`, `executor.mdx`, `agent.mdx`, design records on data lineage and pipeline composition | U | LANE-A s.6; AUDIT-A s.9 | read |
| A19 | Snakemake rules page beyond the checkpoint section (`smk-rules`) | P | LANE-A s.6 | read (mechanism parts) |
| A20 | Snakemake method article (`snakemake`) beyond 2.5.1 to 2.5.3, 3.4 | P | LANE-A s.7 (P2) | read the rest |
| A21 | Decima, learned scheduling (`decima`): results "not kept" | P | LANE-A s.7 (P1: "results not kept") | read for sizes and conditions |
| A22 | Four surveys: workflow characterisation (`wms-characterization`), Bux and Leser (`bux-leser-survey`), common components (`common-components`), community roadmap (`community-roadmap`) | U | LANE-A s.6 | read |
| A23 | Pegasus 2015 overview paper | FF (OSTI page; NSF copy damaged twice) | LANE-A s.6 | another open copy |
| A24 | FireWorks paper | FF (damaged copy) | LANE-A s.6 | another open copy |
| A25 | Galaxy, CWL and Toil papers; WDL scatter (its specification) | NF | LANE-A s.6 | to fetch (papers: texts) |
| A26 | Spark speculative execution (its documentation) | NF | LANE-A s.6 | to fetch |
| A27 | Straggler papers (MapReduce, LATE, Mantri, Dolly) | held elsewhere, read in an earlier round, not re-read | LANE-A s.6 | not lost; pointer only |
| A28 | Sizes behind lane A's principles 1.1 to 1.9 (work stealing bound, steal cost, clustering, grain) where the field file kept none | results not kept by rule | KIT-REDO-FETCH s.3 step 1, "the results" | from the texts as read |

## B. AI agent systems as built

| # | item | why | where the record says so | state now |
|---|---|---|---|---|
| B1 | STORM paper (`storm`): many writers on one file under version checks | U | LANE-B s.7 ("Papers fetched and not opened"); AUDIT-B s.10 | read |
| B2 | CAID paper (`caid`) | U | LANE-B s.7; AUDIT-B s.10 | read |
| B3 | Claim-plane paper (`claim-plane`) | U | LANE-B s.7; AUDIT-B s.10 | read |
| B4 | Merges that pass alone and fail together (`passes-alone`) | U | LANE-B s.7; AUDIT-B s.10 ("bear on D85 and D88") | read |
| B5 | ParallAct paper (`parallact`) | U | LANE-B s.7; AUDIT-B s.10 | read |
| B6 | Why multi-agent systems fail, MAST (`mast-why-fail`) | U | LANE-B s.7; AUDIT-B s.10 | read |
| B7 | LLMCompiler (`B/llmcompiler`, same paper as C/O3) | P (lane C: 1, 2.2, 3, 4, 6) | LANE-B s.7, s.8 ("leads only"); LANE-C ledger O3 | read results and the rest |
| B8 | ADAS paper (`adas`): how many iterations, what it costs in runs | U ("left unopened by rule") | LANE-B s.8 | read |
| B9 | GPTSwarm paper (`gptswarm`): runs its edge optimisation needs | U | LANE-B s.8 | read |
| B10 | Darwin Gödel Machine paper (only the company page on disk) | NF | LANE-B s.8 ("those are in their papers") | to fetch (text) |
| B11 | AFlow paper beyond method (`aflow`): its results and their conditions | P ("no results read") | LANE-B s.7 | read sections 5 and on |
| B12 | SWE-AF `docs/ARCHITECTURE.md`: does a dependency level wait for its slowest issue | NF | LANE-B-STATE; LANE-B s.8; AUDIT-B s.10 | to fetch (single file) |
| B13 | Codeswarm | NF | LANE-B s.8 | to locate |
| B14 | LangChain subagents and handoffs tutorials | U ("low value") | LANE-B-STATE | read |
| B15 | Claude Code docs on disk, opened only at lines: `sub-agents.md`, `api.md`, `how-claude-code-works.md`, `hooks.md`, `agent-view.md`, `claude-projects.md`, `costs.md`, `headless.md`, `worktrees.md`, `cross-session-messaging.md`, `events.md`, `scheduled-tasks.md` | P | AUDIT-B s.10 | read the mechanism parts |
| B16 | Claude Code mods reference beyond `api.md` and `events.md` | NF | AUDIT-B s.10 ("Not on disk") | to fetch |
| B17 | Searched-pipeline systems' own pages and open-system pages the audit did not open: ADAS, AFlow, GPTSwarm, DSPy, DGM, ChatDev, MetaGPT, Magentic-One, AutoGen, LangGraph runtime, Deep Agents, OpenHands (critic, task tools, conversation, agent, overview, parallel tools), Codex, Gemini, ADK | read by the field session; the audit judged them on the field file only | AUDIT-B s.10 | not lost (read once); sizes kept where they hold any |
| B18 | Speculative actions inside one agent (named as a lead) | NS | LANE-B s.8 | to locate |
| B19 | Not found in any text read: time to a worker's first write; backup copies of a slow piece; a scheduler of build and test slots with sessions; the smallest piece worth handing out | NS | LANE-B s.8 | searched in the new texts; stated where found |

## C. The structure of code and of work

| # | item | why | where the record says so | state now |
|---|---|---|---|---|
| C1 | Brun and others, proactive detection of collaboration conflicts, FSE 2011 (`crystal`) | U by the field (the audit read passages) | LANE-C s.F, ledger O5; AUDIT-C s.8 | read |
| C2 | Zimmermann and others, mining version histories, TSE 2005 (`zimmermann`) | U by the field (passages by the audit) | LANE-C ledger O6; AUDIT-C s.8 | read |
| C3 | Kambhampati and others, LLM-Modulo, ICML 2024 (`llmmodulo`) | U by the field (passages by the audit) | LANE-C ledger O7; AUDIT-C s.8 | read |
| C4 | Build systems à la carte (`bsac`): the rest beyond the sections read | P (about 60 K of 160 K) | LANE-C ledger O1 | read the rest (mechanism parts) |
| C5 | CodePlan (`codeplan`): s.5.2 on what its two contexts are worth, and results | P | LANE-C ledger O2; AUDIT-C s.8 | read results and 5.2 |
| C6 | Agentless (`agentless`): results and their conditions | P (1, 3) | LANE-C ledger O4 | read results |
| C7 | Heartbeat scheduling, PLDI 2018, beyond pages 1 to 3 (`kit-algorithm-2026-12-01/text/07-hb.txt`) | P | LANE-C ledger H10 | read |
| C8 | Notkin's slicing lecture | SI (sign-in page) | LANE-C-STATE; LANE-C ledger | needs the owner; open route: another course or survey on slicing |
| C9 | Reps' slides on program analysis by graph reachability | FF (403) | LANE-C-STATE | open route: the author's own paper copy |
| C10 | Edinburgh's lecture on dependence analysis | FF (410, gone) | LANE-C-STATE | open route: another university's course |
| C11 | Figures garbled as text: T3 pages 2 to 3, T2 slides 16 and 21, T1 slides 59 to 66 | P (never seen as pictures) | LANE-C s.0; AUDIT-C s.8 | render as pictures and read |
| C12 | Sizes behind lane C's principles where the file kept none (e.g. the share of a large change's shards that land alone, the precision of co-change rules, conflict rates) | results not kept by rule | KIT-REDO-FETCH s.3, "the results" | from the texts as read |

## D. The designers' learning bank

| # | item | why | where the record says so | state now |
|---|---|---|---|---|
| D1 | Work sent back after a check (rework loop) and work that passes the same stages several times (re-entrant flow): a text that analyses what they do to a line's rate | NS ("nothing was searched for") | notes s.1.4 (1) | to locate: a graduate text or course on queueing networks with feedback and re-entrant lines |
| D2 | Instability of assembly/disassembly systems with infinite buffers (named in the course, not given) | NS | notes s.1.4 (1) | to locate with D1 |
| D3 | The course's own book (Gershwin, Manufacturing Systems Engineering) | NO (said "not open", not tried) | notes s.1.4 | to locate an open copy on the author's page; else list |
| D4 | MIT 2.852 line optimisation notes (`mit2_852s10_line_opt`, about 1.2 MB) | NF | notes s.1.4 (2) | to fetch |
| D5 | MIT 2.852 probability notes (`mit2_852s10_probability`, about 1.3 MB) | NF | notes s.1.4 (2) | to fetch |
| D6 | MIT 2.852 guest lectures (`mit2_852s10_shi_a`, `_b`, `_c`; 4.9, 5.0, 10.5 MB) | NF | notes s.1.4 (2) | to fetch |
| D7 | Heuer, chapters 11 to 13 (cause and effect, probabilities, hindsight) | U (on disk: `D/text/heuer-pia.txt`) | notes s.1.4 (3); B hypothesis s.1 end | read |
| D8 | Ulrich, Design, chapters 7 to 9 | U (on disk: `D/raw/ulrich-design-2012.pdf`) | notes s.1.4 (4) | read |
| D9 | A teaching text on fixation in engineering design | NS ("none is on disk") | B hypothesis s.1 end | to locate |
| D10 | A text on telling a limit of the framing from a limit of the problem | NS | B hypothesis s.1 end | to locate (constraint sensitivity in optimisation; policy against physical constraints) |
| D11 | Hopp and Spearman, Factory Physics; Hopp, Supply Chain Science | NO | notes s.1.3, s.1.4 (5) | check for an open route; else needs the owner |
| D12 | Pahl and Beitz, Engineering Design | NO | notes s.1.3 | check; else needs the owner |
| D13 | Menken and Keestra, An Introduction to Interdisciplinary Research | NO | notes s.1.3 | check for an open-access edition |
| D14 | Repko, Interdisciplinary Research | NO | notes s.1.3 | check; else needs the owner |
| D15 | Feedback Systems beyond ch. 1 and 2 (stability, fundamental limits) | left (principles only) | notes s.1.4 | open edition on the authors' page; to fetch the limits chapters |
| D16 | Sterman's textbook (only the teaching paper read) | left | notes s.1.4 | not open; listed |
| D17 | On disk, never read: Biomimicry "define", "emulate", "process"; Azure pipes-and-filters and bulkhead; Gregg's USE method; Google recommendation overview | U | `D/MANIFEST.md` part 1 | read |
| D18 | ESL beyond the sections read (the whole book is on disk) | P | `D/MANIFEST.md` part 2 | not read: outside the bank's question unless a mechanism points at it |
