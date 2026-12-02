# The file-finding model: hand-over of the build (snapshot of 2 December 2026)

You will train this model on your data. This folder is the one place to start. It says what was built, where it is,
what your data must look like, how to run the tests, how a training run starts and resumes, and what is still open.
The numbered folders hold **copies** of the key documents as of 2 December 2026. The originals are the live
versions: where a link below goes to `research-tree/` or `docs/`, that is the original. Nothing is copied from the code;
the code stays where it is and is linked.

Everything is on the branch `bilal/build`. The build is finished and nothing is running. Nothing has been trained on
real data and nothing has run on a rented card yet.

## 1. What the model is, and what it is for

The model takes a piece of text (an issue, an error, or the change made so far) and a repository, and returns a ranked
list of the files that matter. It is meant to replace the coding agent's own searching. There are two designs, built
side by side so that they can be compared on the same data. The pipeline finds candidate files by several cheap
signals (names, words, meaning, history, links), merges them with a small ranker, and then a trained reader judges the
shortlist. The graph family is a model that works over the repository's history and links directly. The build made the
data side (replay of history without leaks, labels, questions, stores, channels, rows), both designs, the trainer, the
plan for the run on the rented machine, calibration, the evaluation, and a smoke test on Bilal's own card. Nothing was
trained or scored on real repositories.

Taken from: [the build report](01-report/MODEL-BUILD-REPORT-2026-12-02.md) ([original](../../research-tree/build/MODEL-BUILD-REPORT-2026-12-02.md)),
the opening of [the one-model design](02-design/ONE-MODEL-HYPOTHESIS-2026-11-30.md) and of
[the pipeline in detail](02-design/PIPELINE-DETAIL-2026-12-01.md). The two pictures are
[FINAL-PIPELINE.svg](02-design/FINAL-PIPELINE.svg) and [FINAL-PIPELINE-TECHNICAL.svg](02-design/FINAL-PIPELINE-TECHNICAL.svg).
Also copied: [the build specification](02-design/BUILD-SPEC-HYPOTHESIS-2026-12-02.md) (it closes the 15 open points the
builders would have hit) and [the comparison plan](02-design/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md) (three cards for eight
hours: what is trained, on which card). Both are long: read their headings and first sections first.

## 2. Where everything is

All paths are from this folder. The code root is [research-tree/build/model2/](../../research-tree/build/model2/); the package
inside it is `filefind/`. Each part's notes say what was built, how it was tested, and what it handed back as open.
Most notes sit beside the code; the same notes as handed back are in
[research-tree/build/model-handback/](../../research-tree/build/model-handback/).

| Part | What it does | Code | Tests | Notes |
|---|---|---|---|---|
| Contract in code | typed readers of your tables, and the stand-in data | [filefind/contract](../../research-tree/build/model2/filefind/contract/) | [tests/fixture](../../research-tree/build/model2/tests/fixture/) | [fixture notes](../../research-tree/build/model2/tests/fixture/NOTES.md) |
| Replay | replays a repository's history to a question's moment, no leaks | [filefind/replay](../../research-tree/build/model2/filefind/replay/) | [tests/replay](../../research-tree/build/model2/tests/replay/) | [NOTES](../../research-tree/build/model2/filefind/replay/NOTES.md) |
| Parse | cuts files into spans (one per definition) with tree-sitter | [filefind/parse](../../research-tree/build/model2/filefind/parse/) | [tests/parse](../../research-tree/build/model2/tests/parse/) | [NOTES](../../research-tree/build/model2/filefind/parse/NOTES.md) |
| Question | the one question record the models read | [filefind/question](../../research-tree/build/model2/filefind/question/) | [tests/question](../../research-tree/build/model2/tests/question/) | [NOTES](../../research-tree/build/model2/filefind/question/NOTES.md) |
| Labels | labelled lines to the ranked unit; sampling weights | [filefind/labels](../../research-tree/build/model2/filefind/labels/) | [tests/labels](../../research-tree/build/model2/tests/labels/) | [NOTES](../../research-tree/build/model2/filefind/labels/NOTES.md) |
| Stores | the six stores as of a commit (spans, words, vectors, changes, links) | [filefind/stores](../../research-tree/build/model2/filefind/stores/) | [tests/stores](../../research-tree/build/model2/tests/stores/) | [NOTES](../../research-tree/build/model2/filefind/stores/NOTES.md) |
| Channels | the six signals: names, words, meaning, history, links, similar changes | [filefind/channels](../../research-tree/build/model2/filefind/channels/) | [tests/channels](../../research-tree/build/model2/tests/channels/) | [NOTES](../../research-tree/build/model2/filefind/channels/NOTES.md) |
| Graph columns | the graph family's columns, the linear first stage, the trees arm | [columns](../../research-tree/build/model2/filefind/graph/columns/), [first_stage](../../research-tree/build/model2/filefind/graph/first_stage/) | [tests/graph_columns](../../research-tree/build/model2/tests/graph_columns/) | [NOTES](../../research-tree/build/model2/filefind/graph/columns/NOTES.md) |
| Floor | the eight plain baselines | [filefind/floor](../../research-tree/build/model2/filefind/floor/) | [tests/floor](../../research-tree/build/model2/tests/floor/) | [NOTES](../../research-tree/build/model2/filefind/floor/NOTES.md) |
| Rows | training examples written once: negatives, guard against false negatives, shards | [filefind/rows](../../research-tree/build/model2/filefind/rows/) | [tests/rows](../../research-tree/build/model2/tests/rows/) | [NOTES](../../research-tree/build/model2/filefind/rows/NOTES.md) |
| Merge | the ranker that merges the channels and cuts the shortlist | [filefind/merge](../../research-tree/build/model2/filefind/merge/) | [tests/merge](../../research-tree/build/model2/tests/merge/) | [NOTES](../../research-tree/build/model2/filefind/merge/NOTES.md) |
| Retriever | trains the search model and re-encodes spans | [filefind/retriever](../../research-tree/build/model2/filefind/retriever/) | [tests/retriever](../../research-tree/build/model2/tests/retriever/) | [NOTES](../../research-tree/build/model2/filefind/retriever/NOTES.md) |
| Graph model | the hybrid, the larger form, model B and the comparison arms | [filefind/graph/model](../../research-tree/build/model2/filefind/graph/model/) | [tests/graph_model](../../research-tree/build/model2/tests/graph_model/) | [NOTES](../../research-tree/build/model2/filefind/graph/model/NOTES.md) |
| Reader | trains both readers; the facts line; the two-pass reading | [filefind/reader](../../research-tree/build/model2/filefind/reader/) | [tests/reader](../../research-tree/build/model2/tests/reader/) | [NOTES](../../research-tree/build/model2/filefind/reader/NOTES.md) |
| Calibration | temperature, the cost rule, the conformal shift | [filefind/calib](../../research-tree/build/model2/filefind/calib/) | [tests/calib](../../research-tree/build/model2/tests/calib/) | [NOTES](../../research-tree/build/model2/filefind/calib/NOTES.md) |
| Evaluation | the locked scoring package: measure, intervals, 7:30 reading, test scored once | [filefind/eval](../../research-tree/build/model2/filefind/eval/) | [tests/eval](../../research-tree/build/model2/tests/eval/) | [NOTES](../../research-tree/build/model2/filefind/eval/NOTES.md) |
| Trainer | shared training runtime: shards, accumulation, 16-bit, checkpoint and resume, status | [filefind/train](../../research-tree/build/model2/filefind/train/) | [tests/train](../../research-tree/build/model2/tests/train/) | [NOTES](../../research-tree/build/model2/filefind/train/NOTES.md) |
| Pod plan | the plan for the rented machine: scheduler, watchdog, first-20-minutes check, copy-back | [pod](../../research-tree/build/model2/pod/) | [tests/pod](../../research-tree/build/model2/tests/pod/) | [NOTES](../../research-tree/build/model2/pod/NOTES.md), [RUNBOOK](../../research-tree/build/model2/pod/RUNBOOK.md) |

Beside the parts:

- **Environment image** `d2-embed-gpu:4`: [image/Dockerfile](../../research-tree/build/model2/image/Dockerfile), [image/wheels.lock](../../research-tree/build/model2/image/wheels.lock), tests in [tests/env](../../research-tree/build/model2/tests/env/), notes [mb-ENV-NOTES](../../research-tree/build/model-handback/mb-ENV-NOTES.md), build log [mb-ENV-BUILD-LOG](../../research-tree/build/model-handback/mb-ENV-BUILD-LOG.txt). The package settings are in [pyproject.toml](../../research-tree/build/model2/pyproject.toml).
- **Grammars** (tree-sitter parsers; adds the image `d2-embed-gpu:5`): [grammars/Dockerfile](../../research-tree/build/model2/grammars/Dockerfile), [grammars/grammars.lock](../../research-tree/build/model2/grammars/grammars.lock), tests in [tests/gram](../../research-tree/build/model2/tests/gram/), notes [mb-GRAM-NOTES](../../research-tree/build/model-handback/mb-GRAM-NOTES.md), build log [mb-GRAM-BUILD-LOG](../../research-tree/build/model-handback/mb-GRAM-BUILD-LOG.txt).
- **Two files at the repository's root by mistake:** [NOTES.md](../../NOTES.md) is the grammars part's notes and [BUILD-LOG.txt](../../BUILD-LOG.txt) is the grammars image's build log. I compared both byte for byte with the copies in `model-handback/` named above: they are the same. Use the `model-handback/` copies.
- **Pod plan:** [pod/plan-card-run.json](../../research-tree/build/model2/pod/plan-card-run.json) (which job on which card, in minutes from the pod's start).
- **Smoke test** and the card's record: [smoke/](../../research-tree/build/model2/smoke/), [smoke/NOTES.md](../../research-tree/build/model2/smoke/NOTES.md), [smoke/card-record/](../../research-tree/build/model2/smoke/card-record/) (the SMOKE lines are in [smoke_lines.txt](../../research-tree/build/model2/smoke/card-record/smoke_lines.txt)).
- **The plan rows** (one JSON file per part, with its test commands): [research-tree/build/model-plan/](../../research-tree/build/model-plan/); how they were written: [ROWS-NOTES.md](../../research-tree/build/model-plan/ROWS-NOTES.md).
- **The reviews** (six blind reviews of the invariant-sensitive parts: evaluation with calibration, fixture with replay and labels, graph columns with the graph model, retriever with reader, rows with merge, trainer with pod): [research-tree/build/model-build/reviews/](../../research-tree/build/model-build/reviews/).
- **The parts' notes as handed back:** [research-tree/build/model-handback/](../../research-tree/build/model-handback/).
- **The build's record:** [MODEL-BUILD-STATE.md](../../research-tree/build/MODEL-BUILD-STATE.md) (long, in order of time; it holds Bilal's words verbatim) and [MODEL-BUILD-ORCH.md](05-build-plan/MODEL-BUILD-ORCH.md) (the plan; [original](../../research-tree/build/MODEL-BUILD-ORCH.md)). Facts the build started from: [research-tree/build/model-build/facts/](../../research-tree/build/model-build/facts/).
- The build ran under gates (hooks) that you do not need: [gate notes](../../research-tree/build/model-build/G0-NOTES.md), [landing notes](../../research-tree/build/model-build/LANDING-NOTES.md).

## 3. What your data must look like, and how it goes in

The data contract says what Player 1 (you, the data) delivers and what Player 2 (Bilal, the models) builds. One rule:
**if the pipeline computes it at use, the pipeline computes it in training too.** So you deliver only what comes from
outside the pipeline: the repository and its history (a git clone), the question as a user would hand it over, the
moment it was asked, and, for training, the answer. You do not parse code, build indexes or make features.

- [The data contract](03-data/DATA-CONTRACT.md) (v0.3; [original](../../docs/program/hypotheses/one-model/DATA-CONTRACT.md)): the tables, columns, formats, time rule, groups and checks. Section 3 is the folder layout, section 4 the time rule that stops leaks.
- [How to build it, in order](03-data/DATA-EXECUTION.md) ([original](../../docs/program/hypotheses/one-model/DATA-EXECUTION.md)): stages and gates.
- [The contract's state](03-data/DATA-CONTRACT-STATE.md) ([original](../../research-tree/build/DATA-CONTRACT-STATE.md)): how it came about, with Bilal's words.
- **The contract in code**, in [filefind/contract/](../../research-tree/build/model2/filefind/contract/):
  [schema.py](../../research-tree/build/model2/filefind/contract/schema.py) (every table and column, in the contract's order, with its type; a missing or extra column, a wrong type or a value outside its set raises an error),
  [readers.py](../../research-tree/build/model2/filefind/contract/readers.py) (one reader for the JSON stand-in and for your Parquet files),
  [standin.py](../../research-tree/build/model2/filefind/contract/standin.py) and [standin_history.py](../../research-tree/build/model2/filefind/contract/standin_history.py) (build a small made-up repository and its tables).
  The example of the shape is [tests/fixture/standin.json](../../research-tree/build/model2/tests/fixture/standin.json), and the tests in [tests/fixture](../../research-tree/build/model2/tests/fixture/) read every column back.
- **Your data goes in through those readers.** Read a sample of your data with `readers.py` first. If the reader raises, the data differs from the contract.
- The stand-in was built from the contract's own description, because your fixture was not on this PC. The reader's docstring says that when your fixture arrives, only the JSON adapter in `readers.py` may need a change. Whether your fixture's questions file has the form the stand-in assumes is not known from the files.

## 4. How to run the tests and the smoke test

- **Image.** `d2-embed-gpu:4` is built `FROM d2-embed-gpu:3`, adding 18 hash-locked wheels, with the network off ([Dockerfile](../../research-tree/build/model2/image/Dockerfile), [wheels.lock](../../research-tree/build/model2/image/wheels.lock)). The build used a wheel folder on Bilal's PC (`C:/research-runs/model2/wheels`, 64,233,683 bytes), which is not in the repository. **How `d2-embed-gpu:3` is made is not in these files.** The 120 pins of `:4` are in [pod/image-freeze.txt](../../research-tree/build/model2/pod/image-freeze.txt). The grammar tests need `d2-embed-gpu:5` (`:4` plus a 23,733,146-byte parser archive; see the grammars notes).
- **Network off, always.** Every test command is `docker run --rm --network none ...`. A card test adds `--gpus all`.
- **The runner.** [tools/run-in-image.mjs](../../research-tree/build/model2/tools/run-in-image.mjs) runs one command in the image with the network fixed to none, through a job queue (4 slots) from Bilal's kit. It needs the environment variable `KIT` (the folder with `kit-queue.exe`) and raises if it is missing. Without the kit, use the plain command below.
- **The plain command** (from the plan rows; `$MB_COPY` is a folder holding a checkout of this branch):

```
docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/train/test_resume_equals_unbroken.py
```

  Each part's own commands are in its row under [model-plan](../../research-tree/build/model-plan/) (one per test file).
- **The smoke test's three commands** have the same form with these files, all under `research-tree/build/model2/smoke/`: `test_smoke_line_format.py`, `test_shuffle_falls_to_chance_cpu.py`, `test_fixture_whole_path_cpu.py`. Recorded results: 35, 5 and 6 passed ([row](../../research-tree/build/model-plan/mb-SMOKE.json), [notes](../../research-tree/build/model2/smoke/NOTES.md)).
- **The card run** is not a test. It is [smoke/card_run.py](../../research-tree/build/model2/smoke/card_run.py) started by [smoke/run_card.sh](../../research-tree/build/model2/smoke/run_card.sh) (`run_card.sh <label> <card MiB> <VM MiB> <python args>`; the python args are of the form `-m smoke.card_run probe`, `toy`, `hybrids` or `retriever`). The script has paths of Bilal's PC in it (copy, output and model folders); change them. Its printed record: [smoke/card-record/](../../research-tree/build/model2/smoke/card-record/).
- **The card gate.** [cardgate.sh](../../research-tree/build/improve/code/cardgate.sh) decides whether a card job fits the 12 GB card beside what is already running (the job's declared memory, the desktop, a margin), waits until it does, caps the job's memory, and kills a job that hangs (no output while the card is idle). Every card job of the smoke test went through it. It is for the PC's card; the rented machine has its own scheduler ([pod](../../research-tree/build/model2/pod/)).
- Paths of Bilal's PC (`C:/model-build/...`, `C:/research-runs/...`) occur in the plan rows and scripts. They are not portable as they stand.

## 5. How a training run is started and resumed

- **The trainer** is [filefind/train/](../../research-tree/build/model2/filefind/train/) ([NOTES](../../research-tree/build/model2/filefind/train/NOTES.md)). One card only. A fixed global batch is made from micro-batches by accumulation. Weights, gradients and optimizer state stay in 32-bit; the arithmetic is 16-bit (BF16). A checkpoint is written at a step boundary every 30 minutes, at the end, and optionally every N steps, under a temporary name and then renamed; the last two are kept (the smoke test kept three). It holds the weights, optimizer, schedule, every random state, the stream position and the examples seen.
- **Resume** is the same command run again. The trainer loads the latest checkpoint, removes half-written ones, and refuses a checkpoint written with another job, batch layout, warm-up, precision or seed. On the card the retriever and the toy job resumed to weights exactly equal to an unbroken run.
- **Status files:** `heartbeat.json` after every step, and `status.json` plus `history.jsonl`; a watchdog reads the heartbeat.
- **The pod side.** [pod/](../../research-tree/build/model2/pod/) holds the plan ([plan-card-run.json](../../research-tree/build/model2/pod/plan-card-run.json)) and the order of commands ([RUNBOOK.md](../../research-tree/build/model2/pod/RUNBOOK.md)): hash the upload, set up the pod without cards, check facts and bench in the first 20 minutes, decide, then one scheduler per card. The scheduler restarts a crashed job from its checkpoint; after two restarts the slot is passed on; a hard end kills a job. A copy-back every 30 minutes, with hashes, is pulled to the PC. **None of this has run on a rented machine.** MPS (sharing one card between processes) cannot be tried on the PC; its start is untested code.
- **The jobs' command list is not written yet.** The runbook says `COMMANDS` and `JOB_FACTS` are "written by the units that own the jobs ... before renting". They are not in the files I read. So there is no single command that starts the real run; [card_run.py](../../research-tree/build/model2/smoke/card_run.py) shows how each job is started on the PC.
- **Deterministic setting for graph jobs.** Two unbroken runs of the same graph job on the card were not identical, so "resumed equals unbroken" failed for them, and the cause was not the resume. With `CUBLAS_WORKSPACE_CONFIG=:4096:8` and `torch.use_deterministic_algorithms(True)`, two unbroken runs and a cut run were bitwise equal; the cost was 44.6 s against 40.3 s for 300 steps (about 10 % slower). The rented run should use it or allow a tolerance on the loss curve (smoke notes, "Handed back", point 4).

## 6. What is open

Full text and pointers: [04-open-points/OPEN-POINTS.md](04-open-points/OPEN-POINTS.md). In short:

1. **Three design decisions wait for Bilal's word.** (a) One graph comparison reads nothing as built: the arm "without the sampling correction" equals the plain model. (b) The pipeline's two-pass reading leaks the answer and reads nothing until fixed. (c) Two linked points about the same two-pass reading. Everything else is ready.
2. **About 230 smaller points** (the reviews' points for the end and the settings the builders left as required values). They are settled together in one design addendum that Bilal approves.
3. **Weights.** None is in the repository. On Bilal's PC the intended retriever and both readers are already there (measured on 2 Dec 2026: each folder holds the size the build records), though the report says otherwise and no run has used them yet. On another machine they are fetched first, source and size in OPEN-POINTS, section C.
4. **Renting the RTX 6000 cards: not done.** The hourly cost goes to Bilal before anything is created.

Where the files do not settle a point I say so. Known gaps: how `d2-embed-gpu:3` is made; the jobs' command list for the pod; an exact count of the smaller points.

## 7. Reading order for your first hour

1. This README (10 min).
2. [The report](01-report/MODEL-BUILD-REPORT-2026-12-02.md) (5 min): the answer, what the card run showed, the three decisions.
3. [The data contract](03-data/DATA-CONTRACT.md) (15 min): sections 1 to 4 and 12; skim the rest. This is your side.
4. [The data execution guide](03-data/DATA-EXECUTION.md) (10 min): sections 0 and 1.
5. [The pipeline picture](02-design/FINAL-PIPELINE.svg) and the answer in short of [the pipeline design](02-design/PIPELINE-DETAIL-2026-12-01.md) (10 min).
6. [The open points](04-open-points/OPEN-POINTS.md) (5 min).
7. If time is left: [the smoke test's notes](../../research-tree/build/model2/smoke/NOTES.md); try reading the stand-in with [readers.py](../../research-tree/build/model2/filefind/contract/readers.py); the headings of [the comparison plan](02-design/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md).

[The build plan](05-build-plan/MODEL-BUILD-ORCH.md) is a copy of how the build was organised (units, order, token budget). It is a record, not something you need to follow.
