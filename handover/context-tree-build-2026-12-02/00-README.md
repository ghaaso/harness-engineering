# Session tree pipeline: hand-over for implementation (2 December 2026)

This folder holds everything needed to implement the build of the session tree pipeline. It covers the plan, the
orchestration rules it follows, the designs it builds, the existing kit it stands on, the hooks that enforce the rules,
and the records every number comes from. Nothing in it is built or run yet. Bilal passed the architecture ("Yes, it
passes"). **The build starts only after he agrees the plan and its cap.**

## Read in this order

1. `01-plan/CONTEXT-TREE-BUILD-PLAN.md`: **the plan.** Five stages, each piece with its model, effort, token limit,
   expected cost and basis, plus the cap and what needs Bilal's word. Section 0 is the summary.
2. `01-plan/CONTEXT-TREE-PIPELINE-BRIEF-2026-12-02.md`: Bilal's own words, unedited. **His words outrank every other
   file here.**
3. `02-orchestration/ORCHESTRATION.md`: **the orchestration guide, to be followed exactly.** Which model does which
   kind of job, limits, caps, the meter, hand-overs, briefs, tests and reviews. `tier-routes.json` beside it is the
   machine form of the model routes. Do not write a new orchestration document (Bilal's ruling r58-0077, in
   `08-records`).
4. `03-architecture/CONTEXT-TREE-PIPELINE-2026-12-02.md`: what is built. Five lanes and joins J1 to J11; section 10
   lists 16 open points that are deliberately not solved. The picture is in `pipeline-picture/`.
5. Then, while building each piece:
   - `03-architecture/window-part/`: the second design's notes and picture;
   - `03-architecture/kit-v2/`: kit v2's architecture and where it stands;
   - `04-knowledge-store/`: the store design (section 10 holds its phases);
   - `05-ranker/`: the ranker pipeline and the model build that trains it.
6. `01-plan/RUST-ORCH.md`: an earlier build plan, kept as the example of the form.

## The two hypothesis documents

- `03-architecture/window-part/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md`: the second design itself, decisions D1 to D12 and its order of tests (section 6). Needed for stages 0 to 3.
- `05-ranker/ONE-MODEL-HYPOTHESIS-2026-11-30.md`: the ranker's design (decisions O1 to O8).

## Setting up (models, agents, hooks)

- **Model per kind of job:** see `02-orchestration/ORCHESTRATION.md` section 1. Haiku locates and extracts; Sonnet
  reads, runs and builds ordinary code; Opus builds invariant-sensitive code (hooks, ledgers, lookups), analyses and
  refutes; Fable only orchestrates sessions whose children have children of their own (none in this build). Use the
  lowest effort the route lists: Haiku low, Sonnet medium, Opus high.
- **Lean helper types:** copy `02-orchestration/agents/lean-*.md` into the project's `.claude/agents/`. Start each
  helper with its kind first ("build: ...") and pass the model on the call itself.
- **Kit v1** (`06-kit-v1/`): the built Rust programs the plan lands units with: `kit-unit`, `kit-queue`, `kit-check`,
  `kit-tokens` and the gates. Its `README.md` and `setup.sh` / `setup.cmd` wire them. The build output
  (`rust/target`) is left out; build it with `cargo build --release --locked --offline`.
- **Hooks** (`07-hooks-and-settings/`): the JavaScript gates this repository runs, and the `settings.json` that wires
  them. They hold sessions to the routes, token limits, caps, the window line, the meter reading before each start, no
  design questions to Bilal, and the record guard. Their tests sit beside them (`*.test.mjs`). They contain paths of
  Bilal's PC (`C:/Users/User/...`): change them for another machine.
- **Records** (`08-records/`): `RECORDS-CITED.jsonl` holds every record the plan and the guide cite as a basis (one
  JSON line each, with its claim and evidence). `INDEX.md` is the full board of the record book.

## Precautions (each comes from a mistake that happened)

1. **Tokens.** Every helper brief carries `token limit N M (expected about E M, basis <record id>)`. Before each start,
   spent + unused limits of running helpers + the new limit must stay under the stage's cap (plan section 5). Read the
   usage meter in a message before each wave, never in the same message. Count tokens from transcripts, once per
   message id (`kit-tokens`). Past the cap: stop and ask Bilal with the counts.
2. **Weekly line.** At the plan's writing the meter was above the line that protects Bilal's own use. Nothing starts
   before the reset (2026-12-07 12:00 UTC) unless he says so (plan section 6).
3. **His word first** for every run (CLAUDE.md rule 3): the counts over the transcripts, each trial, any download
   (stage 3 needs one repository that is not his), and the card run of stage 4. Plan section 4 lists each with its
   source and size.
4. **Order.** Stage by stage. A stage starts only if the previous verdict does not refute its part; plan section 3 says
   which result changes what. Build no outer part over an inner one that has not held.
5. **No procedural creep** (CLAUDE.md rule 8). One blind review in the whole build (stage 0's counts). No reviews of
   reviews, no repair rounds over small faults, and no specs for things not asked for.
6. **No design questions to Bilal** (rule 7). Mechanisms come from the designs, parameters from measurements, and gaps
   are measured. He gets results and reasons; questions only as "approve:", "cap:" or "fact:".
7. **A done claim is not evidence.** A unit is done when its landing check passes. Report counts as counts and
   estimates as estimates (guide section 5).
8. **Windows and caches.** The top session hands over at about 250 K through its state file; helpers checkpoint at
   about 330 K. Keep shell calls under 240 s and run long work in the background with a log.
9. **Privacy** (rule 4). No project name, path or code goes into a web search or any outside request. Transcripts and
   trial copies stay on the machine.
10. **Do not touch** the model build's gated folder (read it only), archived evidence, or the teammate's branches.
    Commits go on Bilal's word.
11. **Not tested by this plan:** Opus long sessions (trial sessions run on Sonnet, as the routes allow). The trial
    sessions need the network, so only the counts, checks and store tests run in containers with the network off.

## Cost at a glance

About 573 M tokens expected; cap 799 M. Stage 0 alone (the counts) is about 38 M, with a cap of 59 M. Two thirds of the
total is trial sessions. Full table in plan section 5.
