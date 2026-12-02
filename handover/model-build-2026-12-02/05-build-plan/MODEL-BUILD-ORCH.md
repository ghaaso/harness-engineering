# MODEL-BUILD-ORCH: the model build, planned before it starts (2 Dec 2026)

Written by the build's top session (Fable, kind orchestrate-deep; state `research-tree/build/MODEL-BUILD-STATE.md`,
which holds the owner's words verbatim: they outrank this file). Nothing was installed, downloaded, built, trained,
rented or run for it. It plans the build of everything on the owner's side ("Player 2") that the card design
`docs/program/hypotheses/one-model/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md` needs before three cards are rented.

Marks: **[m]** measured (record or file named); **[r]** read in a file; **[c]** computed (formula shown); **[e]**
estimate. Tokens = input + cache creation + cache read + output, once per message id. Facts behind this file, each
written by a Sonnet helper on 2 Dec and read in full by this session: `research-tree/build/model-build/facts/`
`INVENTORY.md` (65 things to build, 15 gaps, with line pointers), `EXISTING.md` (earlier code, the fixture, how units
land, learning coverage, cost records), `FRAMEWORKS.md` (exact sizes); and `research-tree/build/SKILLS-FOR-WORKERS.md`
(the skills session's checkpoint 1; it stopped at its token limit with the reading unfinished).

## 0. The answer

1. **Not ready to build, for four reasons found while planning** (section 1): the designs disagree or leave something
   open in 15 places a builder would hit; the hypothesis gate cannot check his pass of the card design as built; the
   partner's fixture is not on this PC; Docker is not running, so the training image could not be read.
2. **So the build has a preparation stage first** (section 2, stage P): finish the skills reading, three learning
   sprints, read the image, close the 15 gaps in one specification in hypothesis form (for his pass with the card
   design), and one change to the gates so they hold this build.
3. **Then 20 units in 8 waves** (section 3): 13 on Opus (a silent mistake would spoil the comparison), 7 on Sonnet;
   one writer per file; every unit lands through its own tests in a container with the network off; six blind reviews,
   one per group of invariant units.
4. **Frameworks** (section 4): the libraries the record already names, in the image that already exists, plus six
   more. Install for his word: at most 63,899,905 bytes of libraries (exact list after the image is read), the search
   model's weights 547,945,013 bytes, two skills 364,623 bytes.
5. **At once** (section 7): 5 builders at most [c], the card one job at a time, CPU tests 4 at a time [m].
6. **Tokens** (section 8): preparation about 71 M (cap 90 M); the whole build about 630 M (cap 745 M) at the measured
   costs of past builds here: 10 to 22 points of the weekly meter. About 20 points are free this week after his own
   use; the meter line (72 % now, recomputed each wave) holds starts, and what is held starts at the reset on
   2026-12-07 12:00 UTC.
7. **His word is needed on:** the pass of the card design; the installs; the cap; the change to the gates. After the
   preparation: the pass of the specification; later the smoke test on the PC's card (it trains) and the rental.

## 1. What stands between now and the first build unit

| # | Found | Evidence | What the plan does |
|---|---|---|---|
| 1 | The five design files leave 15 gaps and contradictions a builder would hit: no list of the graph family's exact columns (it is in `research-tree/build/improve/units/T3/report.md`, outside them); which merge cuts which shortlist and over which folds; four definitions of model B; no loss for the graph family's reader; "top 16" of three different lists; no rule from labelled lines to spans; seven of the eight floor baselines defined by name only; open parameters (the "soon after" window, the decay, folds, temperatures) | [r] INVENTORY.md part B, each with line numbers | Stage P, item P4: one specification in hypothesis form closes each gap from the record and the learning notes; the owner passes it. No builder closes a gap by itself (rule 9; a method is never handed over from one head) |
| 2 | The hypothesis gate opens the gated model root only on pass files of a `DATA-HYPOTHESIS-*.md` and a `MODEL-HYPOTHESIS-*.md` directly in `docs/program/hypotheses/`; it never reads `one-model/`. No pass file exists. He said on 1 Dec that the two 26 Nov documents "do not account for the actual plan" | [r] `.claude/hooks/hypothesis-gate.mjs` lines 233-288 | Stage P, item P5 (his "approve:"): the gate reads the pass of the card design and of the specification for the model root. Until then no write under the root passes, which is the wanted state |
| 3 | The data contract's fixture (section 11) is on no branch and in no folder of this PC | [r] EXISTING.md part 2 | Unit mb-FIX builds a stand-in from the contract's own description, deterministic, with the planted future commit; the seam tests run on it and again on Player 1's fixture when it arrives |
| 4 | Docker's engine is not running; `d2-embed-gpu:3` could not be listed. Its pins are known from `card-run-2026-11/rent/VERSIONS.md` | [r] FRAMEWORKS.md step 1; EXISTING.md row 32 | Stage P, item P3: start Docker, list the image with the network off (no install), make the install list exact |
| 5 | C: has 33.07 GB free (97 % used); Docker's disk file is 148.8 GB; the corpus's size is not known (the model hypothesis says "on the order of 200 GB" for the upload) | [m] EXISTING.md part 3 | Before each wave: free disk at least 20 GB (the first-page build's rule). The corpus's place is settled when the pilot gives its size; listed in section 11 |
| 6 | The 25 Nov rental never ran: its pod kit is preparation only and its PC smoke log has no SMOKE line | [r] EXISTING.md rows 36-40 | mb-POD adapts the kit as untested code, not as proven scripts |

## 2. The tree and the order

```
TOP  session, Fable, orchestrate-deep: starts every unit, lands every unit, the only node that talks to him
 ├─ stage P (no write under the gated root)
 │    P1 analyse·opus   finish the skills reading (17 candidates left)        → SKILLS-FOR-WORKERS.md final
 │    P2 analyse·opus   three learning sprints at once: LS1, LS2, LS3 (section 6)
 │    P3 run·sonnet     Docker up, the image listed, exact install list; collect·sonnet the models' cut-offs
 │    P4 analyse·fable  the specification: the 15 gaps as decision blocks, hypothesis form   → his pass
 │    P5 build-invariant·opus  mb-G0: the three gates hold this build → refute·opus
 ├─ his pass of the card design and the specification; his word on installs       (nothing below starts before)
 ├─ wave 1  mb-ENV · mb-FIX
 ├─ wave 2  mb-REPLAY · mb-PARSE · mb-QUEST · mb-TRAIN · mb-POD · mb-EVAL
 ├─ wave 3  mb-STORES · mb-LABEL
 ├─ wave 4  mb-CHAN · mb-GCOL · mb-FLOOR
 ├─ wave 5  mb-ROWS
 ├─ wave 6  mb-MERGE · mb-RETR · mb-GMODEL
 ├─ wave 7  mb-READ · mb-CALIB
 └─ wave 8  mb-SMOKE (his word: it trains on the PC's card) → the end check → his word → the rental
```

- **No middle level.** Every unit is a helper of the top session; a builder may start its own small helpers (readers,
  runners), which is why the top is Fable (r57-0035). A helper that coordinates hears from its children only by
  polling, 1.5 to 3.5 M against 0.42 M saved [c, `research-tree/ORCHESTRATION.md` section 13 row 1].
- **A wave is a set of units whose needs have landed, not a batch that waits**: a unit starts when its needs are
  landed and a slot is free (section 7); the floor gate holds the top to that once mb-G0 lands.
- **P1 to P3 need only the cap. P4 reads P2's notes. P5 needs his "approve:".** The specification may change the unit
  list; the rows of section 3 are written as files only after his pass of it.

## 3. Units

Code lives under the gated root `research-tree/build/model2/` (package `filefind/`, `tests/<unit>/`, `image/`, `pod/`,
`smoke/`); data and run output under `C:/research-runs/model2/`. One writer per path. C-numbers are rows of
INVENTORY.md part A, which gives the source lines each worker reads itself. Expected tokens: Opus unit 32.3 M
[m: r57-0173, median of 16 Opus builder units with all their helpers, quartiles 18.5 and 38.0]; Sonnet unit 5.5 M
[m: `research-tree/ORCHESTRATION.md` section 3, seven Sonnet test builders, 4.3 to 6.6]. Limit = 1.5 x expected
(the first-page build's factor). Neither figure was measured on Python model code: section 8.

| Unit | Builds (inventory rows) | Kind, model | Owns | Needs | Lands through |
|---|---|---|---|---|---|
| mb-G0 | the hypothesis gate reads the passes of the card design and the specification for the model root; the unit gate and floor gate hold the sessions of MODEL-BUILD-STATE.md against `mb-` rows; one dry landing of an empty Python unit through the lander | build-invariant, Opus (10.6 M [m: r58-0110]) | the three hook files and their tests | his approve | each hook's own test file; every new refusal has a test that fails on the old hook; the dry landing |
| mb-ENV | the image `d2-embed-gpu:4` (the approved wheels, hash-locked, built with the network off), the test runner (container, network off, through the lane), the card gate reused | build, Sonnet | `image/`, `pyproject.toml`, `tools/` | installs approved | the image builds offline; imports; SQLite has FTS5; a bf16 product on the card |
| mb-FIX | the stand-in fixture generator and its questions and answers file; typed readers of the contract's tables (C57, C58 inputs) | build-invariant, Opus | `tests/fixture/`, `filefind/contract/` | mb-ENV | two runs give the same commit ids; the planted token is in the clone and reachable from no question's base commit; every contract column read back |
| mb-REPLAY | the replay driver (C01) and the two seam tests on inputs (C57, C58) | build-invariant, Opus | `filefind/replay/` | mb-FIX | no leak: the token appears in no input; same inputs from a cut clone and the full clone; property tests over generated histories |
| mb-PARSE | the span parser with the skeleton span and line windows (C02) | build, Sonnet | `filefind/parse/` | mb-ENV | expected spans for a file per language; broken syntax still parses |
| mb-QUEST | the question record (C10) | build, Sonnet | `filefind/question/` | mb-FIX | the fixture's questions give the expected records |
| mb-TRAIN | the shared training runtime: memory-mapped shards and loaders (C51), the fixed global batch by accumulation (C52), 16-bit, checkpoint and resume with examples seen, heartbeat and status (C53) | build-invariant, Opus | `filefind/train/` | mb-ENV | a killed and resumed toy run equals the unbroken run (same examples seen, loss within tolerance); k small batches give the gradient of one large one |
| mb-POD | the pod side: set-up, the first-20-minutes check (C54), MPS start and fallback (C55), per-card scheduler, watchdog, hard end, copy-back, upload with hashes (C53, C62); adapted from `card-run-2026-11/rent/` | build-invariant, Opus (a scheduler is a planner) | `pod/` | mb-ENV | on processors with toy jobs: a killed job restarts from its checkpoint, two restarts pass the slot on, the hard end fires, a changed byte fails the hash check. MPS cannot be tried on this PC: said in its result |
| mb-EVAL | the locked evaluation package: the validation measure and its weighted average, the paired interval by resampling repositories (C48), the 7:30 reading (C49), the more-hours rule (C50), the test scored once (C63), the shuffle test's scorer (C59) | build-invariant, Opus | `filefind/eval/` | mb-FIX, LS3 | hand-computed cases; the interval covers the truth at its stated rate in simulation; a hash of the package is written at landing and every later job checks it |
| mb-STORES | the six stores as of a commit (C03 to C08); the refresh at use (C09) is not in this build | build, Sonnet | `filefind/stores/` | mb-REPLAY, mb-PARSE | stores from a cut clone equal stores from the full clone; word-index and count queries against a brute-force recount |
| mb-LABEL | labelled lines to the ranked unit, the sampling weights (C47, C33's weights) | build-invariant, Opus | `filefind/labels/` | mb-PARSE, mb-FIX | every label of the fixture mapped as worked by hand; weights per repository sum as the specification says |
| mb-CHAN | the six channels E, L, S, H, G, P (C11 to C16) | build, Sonnet | `filefind/channels/` | mb-STORES, mb-QUEST | each channel against a hand-worked case; H's sum equals a brute-force count |
| mb-GCOL | the graph family's exact columns and marks (C30, C31), the linear first stage (C32), the trees arm (C34) | build-invariant, Opus | `filefind/graph/columns/`, `filefind/graph/first_stage/` | mb-STORES, mb-LABEL | every column equals a brute-force recount on the fixture, as of the question's moment |
| mb-FLOOR | the eight plain baselines (C45, C46) | build, Sonnet | `filefind/floor/` | mb-STORES, mb-EVAL | each baseline against a hand-worked ranking |
| mb-ROWS | the rows written once (C64): examples, hard negatives with the false-negative guard (C19), pre-tokenized shards, the leak tests on stored rows (C60) | build-invariant, Opus | `filefind/rows/` | mb-CHAN, mb-GCOL, mb-LABEL | no stored fact dated at or after its question's moment; no negative from a file the guard names; a shard read back equals what was written |
| mb-MERGE | relative features and the LightGBM merge (C17), cross-fitting and both families' frozen shortlists (C20), the shortlist cut (C18) | build-invariant, Opus | `filefind/merge/` | mb-ROWS, LS1 | a planted feature a fit could memorise does not show in out-of-fold scores; the cut meets its token budget exactly |
| mb-RETR | the search model's training and the re-encoding step (C21, C22) | build-invariant, Opus | `filefind/retriever/` | mb-ROWS, mb-TRAIN | another right span in the batch is never used as a wrong one; the loss falls on fixture-size data; a few steps on the PC's card inside the smoke unit |
| mb-GMODEL | the hybrid, model B and the arms (C35 to C43) | build-invariant, Opus | `filefind/graph/model/` | mb-GCOL, mb-ROWS, mb-TRAIN, LS1 | with the correction at zero the score is the baseline exactly; with the gate at rest each sum is the exact count; reordering or padding the candidates changes no score; each arm switches off exactly what it names |
| mb-READ | both readers' training, the facts line, the two-pass reading, the graph family's reader (C23 to C26, C44) | build-invariant, Opus | `filefind/reader/` | mb-MERGE, mb-TRAIN | the facts line of a hand-worked case; anchors at training never include the span being judged; the loss falls on fixture-size data |
| mb-CALIB | temperature, the cost rule, the conformal shift (C27 to C29) | build-invariant, Opus | `filefind/calib/` | mb-EVAL, LS2 | a known temperature is recovered from made-up logits; the miss share stays under its bound in simulation |
| mb-SMOKE | every card job for a few hundred steps on the PC's card: a save, a kill, a resume, the validation scorer, a SMOKE line (C56); the shuffle test (C59); the whole path on the fixture | build, Sonnet | `smoke/` | everything; his word | the SMOKE lines; shuffled answers fall to chance; the end check below |

Not in this build, and why: the store refresh at use (C09) and the pack, hooks, re-ask tool and outcome log (C65) are
for use after the comparison (the card design, "Shortfalls"); the queue items of its M8 (the teacher, the runner-up
search model) are built only if the rule buys their hours.

**Blind reviews**, one each (refute, Opus, 10.6 M [m: r57-0173]), started beside the next wave's builds, each with one
changed statement per invariant that a test must catch: mb-G0; mb-FIX with mb-REPLAY and mb-LABEL; mb-ROWS with
mb-MERGE; mb-RETR with mb-READ; mb-GCOL with mb-GMODEL; mb-EVAL with mb-CALIB; mb-TRAIN with mb-POD. A unit goes back
only for a breaking finding; the rest go on one list for the end (rule 8). The Sonnet units get no review: their
landing tests and the end check carry them.

**The end check**, once, by the top session through the lane: the whole test suite on the landed head; the three seam
tests; the fixture taken through replay, stores, channels, both families' rows, a toy fit of every stage, calibration
and the evaluation package, with the evaluation package's hash unchanged.

## 4. Frameworks and installs

The rule: an established library does each job; the build writes the glue and what the designs define. Standing =
downloads in the last month from the package index's own statistics [r: FRAMEWORKS.md]. "In the image" is from the
pins recorded for `d2-embed-gpu:3` [r: EXISTING.md row 32]; P3 confirms it with one listing.

| Job | Library | Standing | In the image | To install (bytes, from pypi.org) |
|---|---|---|---|---|
| search model and readers: contrastive loss with in-batch and hard negatives, its gradient-caching form, cross-encoder training, hard-negative mining, checkpoints | sentence-transformers 6.3.0 on transformers 5.24.0 and accelerate 1.16.0 | 22 M, 118 M, 25 M | yes | none |
| tensors, 16-bit, attention kernels, exact vector search | PyTorch 2.15.0 (CUDA 13.2) | 55 M | yes | none |
| typed sums along links, batching of small graphs | PyTorch Geometric 2.8.1 | 1.3 M | no | 1,325,471 + small dependencies if absent (aiohttp, fsspec, jinja2, pyparsing, requests, tqdm, xxhash: 1,388,086) |
| the merge and the trees arm | LightGBM 4.7.0 | 24 M | yes | none |
| the linear first stage, folds | scikit-learn 1.9.1 | 224 M | yes | none |
| spans from syntax trees | tree-sitter 0.27.0; tree-sitter-language-pack 1.28.0 | 49 M; 6 M | the binding and three grammars; the pack no | 2,531,497 |
| the corpus's tables (Parquet, zstd) | pyarrow 26.0.1; pandas 3.1.1 | 414 M; 711 M | pandas yes; pyarrow not confirmed | 55,043,763 if absent |
| word index | SQLite FTS5 (Python's own sqlite3) | part of Python | checked by mb-ENV | none |
| reading the repository | the git program itself, as Player 1's side uses it | the reference tool | not confirmed | a Debian package if absent: sized by P3 |
| conformal risk control | MAPIE 1.6.0 (the scikit-learn-contrib library); used only if LS2 shows its risk-control class fits the miss-share loss | 0.2 M | no | 573,257 |
| tests; property tests for the time rule | pytest 9.2.0; hypothesis 6.170 | 994 M; 75 M | not confirmed | 1,836,606 and 1,201,225 with dependencies, if absent |

Not taken: Lightning (accelerate is in the image and the readers already run on the Trainer); a tracker (the
sentence-transformers skill's default publishes metrics publicly: jobs write status files and the copy-back carries
them); flash-attn (no wheel: PyTorch's own attention kernels are used and the card design's first 20 minutes measure
them); ranx and ir-measures (neither has the weighted per-repository measure the card design fixes); polars, duckdb,
hydra, optuna (no job for them; rule 9 forbids sweeps).

**Installs for his word, each named with source and size:**
1. Libraries into a new image layer `d2-embed-gpu:4`, from pypi.org, built with the network off from hash-checked
   wheels: PyTorch Geometric, tree-sitter-language-pack, MAPIE, hypothesis, pytest, pyarrow and their small
   dependencies. **At most 63,899,905 bytes** [c: the six with every first-level dependency counted as absent]; the
   exact list, and git if the image lacks it, after P3 reads the image. Nothing leaves the PC.
2. `nomic-ai/CodeRankEmbed` from huggingface.co: **547,945,013 bytes**, MIT, not on this PC. It loads through its
   publisher's own model code, fetched from a second repository of the same publisher; that code is pinned to a
   commit, read before use, and run only in the container with the network off. The two readers' weights are on the
   PC already (602,043,265 and 1,207,471,008 bytes).
3. Two skills as plain files that only the named workers read (section 5): 278,867 and 85,756 bytes from github.com.
The pod's own downloads (a base image of 3,290,864,099 bytes pulled by the pod, or the kit's environment on the
volume) belong to the rental and its word.

## 5. Skills per worker kind

From the skills session's checkpoint 1 [r: SKILLS-FOR-WORKERS.md]: six candidates read in full, two recommended
(tentatively, its word), seventeen not yet read. A skill is a pinned folder under
`research-tree/build/model-build/skills/`, with a local override note beside it; it is not registered as a session
skill, so only a worker whose row names it reads it (r57-0019).

| Skill | Source, pin, size, licence | Loaded by | Override note (the session's risks) |
|---|---|---|---|
| train-sentence-transformers | the library's maintainers, `huggingface/sentence-transformers` at 789a373f, 278,867 bytes, Apache-2.0 | the builders of mb-RETR and mb-READ and their reviewer | no tracker that publishes; no push to the hub; no download of its default benchmarks; nothing about paid jobs; never its row-wise split after mining (a leak) |
| torch-geometric | K-Dense, `scientific-agent-skills` at 4c84072e, 85,756 bytes, MIT | the builders of mb-GCOL and mb-GMODEL and their reviewer | ignore its citation block and its fetch from the network; no dataset downloads |
| general engineering (tests first, property tests, debugging, Python packaging), the rental company's pod skills, a pipeline-audit skill | not read yet: P1, about 1.2 M tokens [e: the session's own figure] | every builder; mb-POD; reviewers | decided when P1 has read them |

## 6. Skills or a learning sprint, unit by unit

The test: a learning sprint is needed where a unit rests on a method that no skill and no learning file teaches from
teaching material, and a mistake would pass its tests silently. Coverage is from EXISTING.md part 5 [r]. A sprint
finds teaching material whose scope is at least the task's (rule 9; no word needed, source and size written in the
state file), reads it in full, and leaves notes in `docs/program/learning/` that P4 and the workers read in full.

| Unit | Method it rests on | Taught where | Verdict |
|---|---|---|---|
| mb-MERGE, mb-GCOL (first stage), the losses of mb-GMODEL | ranking with boosted trees (LambdaMART, query groups), ranking losses with sampled and weighted wrong answers, cross-fitting | named only in the lecture notes; cross-fitting nowhere; no credible skill (the best found has 25 stars) | **Sprint LS1: learning to rank and cross-fitting.** Silent: a fit that scores its own examples makes shortlists look better than they are and every reader then trains on that |
| mb-CALIB | temperature scaling, conformal prediction and risk control, weights under a shift | nowhere (the pipeline design itself marks it "assumption", read in part) | **Sprint LS2: calibration and risk control.** Silent: a wrong bound still returns a number |
| mb-EVAL | intervals by resampling whole repositories with sampling weights, paired between checkpoints | weighting yes (D 3.2), the resampling nowhere | **Sprint LS3: intervals for a clustered, weighted sample.** Silent: an interval too narrow buys hours or names a winner wrongly |
| mb-REPLAY, mb-ROWS, mb-FIX, mb-LABEL | time-correct inputs, leakage | D 6.1 to 6.4, 7.1, 9.4, N 13.9, from courses | No sprint: the learning file has it; the worker reads those entries in full. No skill covers it (the skills session says so). The planted token and the stored-row test catch a leak by construction |
| mb-RETR, mb-READ | contrastive loss, hard and false negatives, gradient caching, cross-encoder training | the maintainers' skill; the lecture notes (items 2 to 4) | Skill enough, with its override note. What is ours (same-repository negatives, the guard, anchor facts) comes from the specification |
| mb-GMODEL, mb-GCOL (model) | sums along typed links, attention with a bias from the relation, random-walk positions | N 9, 10, 12 from courses; the skill for the library's mechanics | No sprint for the model: the learning file plus the skill, and the four exact invariants of its landing. Its loss waits for LS1 |
| mb-TRAIN | accumulation, 16-bit, loaders; save and resume | G 3 to 6 from manuals; save and resume nowhere | No sprint: resume is the frameworks' documented mechanism and the kill-and-resume equality test shows a wrong one |
| mb-POD | several processes on one card, the first 20 minutes | G 7, 8 (the maker's manual) | No sprint; the pod skills wait for P1 |
| mb-PARSE, mb-STORES, mb-QUEST, mb-CHAN, mb-FLOOR, mb-ENV, mb-SMOKE | lookups, parsing, plain counting | the libraries' own manuals | Neither: a mistake shows in a hand-worked test |

## 7. How many at once

Decision rule version 2 (r57-0414): a number per resource, run at the smallest.

| Resource | Number | Basis |
|---|---|---|
| the app: 20 running helpers, helpers of helpers counted | **5 builders** | [c] (20 - 2 reviewers - 3 others) / 3, a builder with two helpers of its own at its peak [e]; the limit itself [m: t8-0109] |
| ready work | 2, 6, 2, 3, 1, 3, 2, 1 by wave | [c] section 2 |
| the card (12 GB) | 1 job at a time, by the card gate's declared memory | [r] `improve/code/cardgate.sh`; the smoke log of 25 Nov waited on it |
| CPU test runs | 4 slots in the lane | [m] r57-0159: 4 at once each 1.06 to 1.15 times its time alone |
| the check | not binding: builders spent 4 to 10 % of their time in tests | [m] r57-0173; N* = c(S + Z)/S is above 40 at c = 4 |
| two writers on one file | cannot occur: one owner per path, own copy per unit | section 3 |
| memory | at least 4 GB free before a wave; a container that loads a 0.6 B model takes about 2 GB | [m] the reader speed count's peaks; the first-page build's rule |
| the token windows | the meter line of section 8 | |
| the top's own window | hand-over at W*, by the window ceiling | section 10 |

Declared for the count gate when the rows exist: `width "build*: Rust mb-*" 5`. Wave 2 has six units ready: the sixth
starts when one returns.

## 8. Tokens

| Part | Count | Each, M | Sum, M | Basis |
|---|---|---|---|---|
| Opus build units | 13 | 32.3 | 420 | [m] r57-0173 |
| Sonnet build units | 7 | 5.5 | 38.5 | [m] ORCHESTRATION.md section 3 |
| mb-G0 | 1 | 10.6 | 10.6 | [m] r58-0110, an Opus builder of hooks with tests |
| blind reviews | 7 | 10.6 | 74 | [m] r57-0173 |
| learning sprints | 3 | 8.1 | 24.3 | [m] hc1-0110, Opus analysers that read sources |
| P1 skills, P3 image and cut-offs, end runs | | | 8.2 | [e] P1; [m] Sonnet runners 1.4 M each |
| P4 the specification (Fable) | 1 | 10 | 10 | [r] r58-0067: a Fable session that reads to its line, 7 to 14 M |
| the top session (Fable) | about 130 calls and 5 hand-overs | 0.24 a call, 2.3 a hand-over | 43 | [m] r57-0173, r57-0171 |
| **The whole build** | | | **about 630** | |
| of which the preparation (P1 to P5 with its top calls) | | | **about 71** | |

- **Caps** [c: expected plus every part at its upper quartile together, the rule of ORCHESTRATION.md section 4]:
  the preparation 71 + 15.5 = **90 M**; the whole build 630 + 114 = **745 M**.
- **In points of the weekly meter**: the record has three rates, 28.4, 40 and 62 M tokens a point [r: EXISTING.md
  part 6]. The preparation is 1.1 to 2.5 points; the whole build 10 to 22.
- **Not measured here: what a unit of Python model code costs.** The medians are from builds of scripts and hooks.
  The top session counts wave 1 and wave 2 from their transcripts and recomputes the rest before wave 3; if the
  recomputed total passes the cap it stops starting units and asks "cap:" with the counts.
- **Pacing.** Read on 2 Dec: 52 % all models, 47 % Fable, reset 2026-12-07 12:00 UTC, 134 hours away. His own use
  is protected at 0.21 points an hour [c: one week's measure, 16 to 19 Nov, ORCHESTRATION.md section 4; no newer
  figure is in the record]: 28 points, so the line is **72 %** now and 20 points are free. The state file carries
  `Meter line <n> %` = 100 - 0.21 x hours to the reset, rewritten from a fresh reading before every wave; the fan-out
  gate refuses a start that would pass it. Running units finish; held units start at the reset, the oldest first
  (r57-0416). The preparation fits now. The build proper fits before the reset only at the cheapest rate, so its
  later waves are planned for after it.
- **Fable.** The top session and P4: about 53 M Fable tokens, 4 to 9 Fable points [c: 0.070 to 0.177 a million,
  ORCHESTRATION.md section 4]; `Fable meter line` is kept the same way.
- **This document** cost about 11 M against its limit of 12 M (expected 8 M): the gates' headers and three fact files
  were read in this window. Counted from the transcripts at the hand-over, not here.

## 9. Checks and landing

- A unit works in its own copy (`kit-unit start <unit>`, a worktree on `u/<unit>` cut from the landing line), commits
  there, and marks itself ready. The lander takes ready units one at a time and runs `kit-unit land`, which merges and
  runs the row's test commands through the lane; a failure undoes the merge [r: EXISTING.md part 4]. Whether the
  lander's check passes a unit that touches no Rust crate is not known: mb-G0's dry landing shows it.
- Every test command is `docker run --network none` on the build's image; a helper's call stays under 240 s
  (t9-0102); a card job goes through the card gate.
- A done claim is not evidence (7 of 20 units were contradicted later [m: t7-0100]): a unit is done when its landing
  line exists, and the invariant units when their blind review has no breaking finding.
- Briefs: the goal, the files to read as paths (the inventory rows, the specification's blocks, the learning entries,
  the skill and its override note), the paths the unit owns, the landing tests, the limit line with its basis, a
  `Deliverable:` line, a return under 2 K tokens, the done line written last. His words are pointed at, with the line
  that they outrank the brief.

## 10. The top session

- It only coordinates: starts, landings, the state file, the meter. Before every wave: a fresh meter reading in its
  own message, free disk at least 20 GB, free memory at least 4 GB.
- State: `research-tree/build/MODEL-BUILD-STATE.md` with the lines the gates read (`Session <8 characters>`, `kind
  orchestrate-deep`, `Cap <n> M tokens`, `Meter line <n> %`, `Hold <unit>: <reason with a number>`). It is rewritten
  at every landing.
- Hand-over at the first quiet point after W* = F + sqrt(2 R g), which the window ceiling computes for a session the
  state file names as a coordinator (247 to 273 K for past roots [m: r57-0171]). A successor starts only on a turn
  he types; this session cannot start one from a turn a notice began, so a hand-over is put up as a card for him.
- To him: one short report per stage, plain words, the page first; "approve:" and "cap:" only.

## 11. Not known

- What a unit of this kind costs (section 8), and how often one is sent back.
- Whether the image holds pyarrow, pytest, hypothesis and git (P3), and so the exact install.
- When Player 1's fixture arrives, and whether its questions file has the form the stand-in assumes.
- The corpus's size and where it fits on this PC (33 GB free).
- Whether sentence-transformers' cross-encoder trainer takes the 0.6 B reader's yes-or-no readout, and whether its
  gradient-caching loss takes per-question hard negatives with other right spans masked: mb-READ and mb-RETR read
  the library's own documentation first; if not, those two train through the same Trainer directly.
- Whether MPS starts in the pod, and everything else the card design leaves to the first 20 minutes.
- His own use per hour this week (one old week is the only measure).

## 12. Page notes

Picture first: the stages left to right (done: the plan; before building: five small boxes and "your pass"; the build:
eight columns of small boxes, one or two words each, coloured by who builds them, marked where a learning sprint or a
skill feeds them; then the smoke test and the rental, each behind "your word"). Three short panels under it: what
needs his word; tokens against the week; what was found and what is not known. No unit codes, record ids or file
paths on the page.
