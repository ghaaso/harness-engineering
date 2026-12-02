# mb-SMOKE notes (plan rows C56, C59; spec M6, M9, M15)

Copy `C:/model-build/units/mb-SMOKE`, branch `mb/u/mb-SMOKE` (cut from `mb/land` 171e1e2e). Scratch and card outputs
`C:/model-build/target-mb-SMOKE/`. Landing tests through the lane, network off, `d2-embed-gpu:4`, one container at a time.
Read first: OVERRIDES.md, the three worker skills (reference only), MODEL-BUILD-UNIT.md, the row, LANDING-NOTES.md, spec
M6, M9, M15 in full, INVENTORY C56/C59, and the handed-back sections of mb-TRAIN, mb-RETR, mb-EVAL, mb-GMODEL, mb-READ,
mb-FIX. His words of 2 Dec (16:46 and 16:48 UTC): the smoke test may use his card in full; the rented cards need his word again.

## What was built (`research-tree/build/model2/smoke/`)

| file | what |
|---|---|
| `line.py` | the SMOKE line (M15 point 6): nine required fields in order, one line `SMOKE {json}`; missing, extra, null, non-finite or mistyped values raise; `parse_line`, `compare_lines` (names each differing version first: a pod version that differs refutes M14), `checkpoint_hash` (sha256 of the final checkpoint's weight file), `versions()`, `card_name()` |
| `shuffle.py` | the shuffle test's machinery on processors (M15 point 5): a world with a learnable rule (question vector, file vectors, right files by one fixed matrix), a bilinear ranker trained with the graph family's loss form, scoring into mb-EVAL's observations; mb-EVAL's own `shuffle_answers`, `chance_levels`, `shuffle_verdict` and `reading` do the shuffle, the chance and the interval (nothing of them rewritten) |
| `path.py` | the whole path on the fixture: `rows_pass` (the rows test's `run_pass` with tokenizers and lengths as arguments), the scorer on the fixture (best-span cosine per file, `share_in_top_r`), the end check (planted token absent from every span; rows read back; every retriever positive a span of a right file) |
| `jobs.py` | the retriever job killed and resumed: mb-RETR's `build_trainer` plus a step-end cut (an exception on processors, a real SIGKILL on the card), a step log, `weights_close` |
| `shuffled.py` | the retriever's examples with answers moved between questions (permutation from mb-EVAL's `shuffle_answers`) |
| `card_run.py`, `run_card.sh` | the card run: probe, the shared runtime's toy job, the ten graph-family jobs (M6 points 3 and 4), the retriever (kill, resume, noise floor, shuffle test), a determinism check; every job through the card gate (`gate_admit`/`gate_release`, hang watch on), network off, `--gpus all`, the copy read-only |
| `card-record/` | what the card run printed: `smoke_lines.txt` (13 + 1 SMOKE lines), `hybrid_rate.json`, the job log, the logs |

## Tests: the row's three commands as written (MB_COPY=C:/model-build/units/mb-SMOKE, through the lane), network off

```
$ docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q research-tree/build/model2/smoke/test_smoke_line_format.py
35 passed in 2.67s
$ ... -m pytest -q research-tree/build/model2/smoke/test_shuffle_falls_to_chance_cpu.py
5 passed in 4.80s
$ ... -m pytest -q research-tree/build/model2/smoke/test_fixture_whole_path_cpu.py
6 passed in 19.78s
```

What they show: the line is written exactly as worked by hand (every field, order, keys as text) and every missing,
null, non-finite or wrong-typed value raises; a hash of the bytes `abc` is the known sha256; two lines compare field by
field. The shuffle test: the uniform chance level is R/N = 2/12 = 1/6 by hand (16 repositories x 6 held-out questions); a
model trained on true answers of other repositories scores 0.9583 [0.9246, 0.9921] (lower end above both levels: 1/6 and
0.2289 by training answers), the model trained on shuffled answers 0.1667 [0.1058, 0.2276] (passes both). The whole path:
stand-in -> rows -> retriever examples (16) -> a tiny BERT trained 24 steps, loss 3.2 -> 0.001 -> killed at the end of step
12, resumed from checkpoint-10 (the resumed process ran steps 11 to 24 only; weights equal to the unbroken run, max relative
difference 0.0) -> re-encoded spans -> scorer -> SMOKE line -> end check.

Each invariant shown failing once on a broken copy, then passing as above:
- a loss_at check dropped from the line: 3 failed, 32 passed;
- the shuffle replaced by the identity: 2 failed, 3 passed;
- the resume ignoring the checkpoint (starts again): 1 failed, 5 passed (the steps the resumed process ran were 1 to 24,
  not 11 to 24; its weights still equalled the unbroken run's, so the step log is what catches it);
- the planted token in a span: `end_check` raises (a test of its own, `test_the_end_check_fails_when_the_planted_token_is_in_a_span`).

## The card run (2 Dec 2026, 19:47 to 20:24 UTC; not a landing test; the SMOKE lines in `card-record/smoke_lines.txt`)

Image d2-embed-gpu:4, torch 2.15.0+cu132, transformers 5.24.0, sentence-transformers 6.3.0, the RTX 5070 (12199 MiB), network
off. Peaks (torch, reserved): retriever 3006 MiB (declared 4000 after a first declaration of 6500), graph-family jobs 388 to
1176 MiB (big form 1176; declared 2000), toy 2. `tests/train/test_card_resume.py` (mb-TRAIN's card test): 1 passed in 35.74 s.
The first retriever run ended exit 1 (the checkpoint of step 100 had been rotated out: two kept; the noise floor reads steps
100 and 300); repaired by keeping three, rerun whole. A first hybrids run was killed by me (a short run that had risen from 5.2
to 34 counted as "still falling"; the criterion now also needs the last window below the first); its lines were removed.

| job | steps | resumed = unbroken | notes |
|---|---|---|---|
| toy_runtime (mb-TRAIN's job) | 12 | true (weights equal, rel diff 0) | real SIGKILL after step 8 |
| hybrid, model_b, reference, six arms, big_hybrid (10 jobs) | 300 | **false** (norm-relative weight difference 0.14 to 0.20) | not the resume: see "Handed back" 4; the same job under deterministic algorithms: two unbroken runs and a cut run are bitwise equal (`hybrid_deterministic`, true) |
| retriever (local SweRankEmbed-Small) | 300 (2400 examples) | true (weights max relative difference 0) | killed after step 150, resumed from checkpoint-100, steps 101 to 300 |
| retriever_shuffled | 300 | not run (printed false = not tested) | see below |

M6 point 4's three short runs (hybrid, 100 steps, loss at the end, still falling by the window rule): 1e-4 yes, 1e-3 yes, 1e-2 no
(5.15 -> 42.8). Taken: 1e-3. M6 point 3 at 1e-3 for the ten jobs: all stood but big_hybrid (falling False), halved once to
5e-4 and recorded; retriever at the recipe's 1e-5: loss 3.51 -> 0.00006, falling, not diverged.
Noise floor (M9 point 5; the change between two saves of one run, 200 steps apart, constant rate, the measure on the fixture):
**0.125** (0.8750 at step 100, 0.7500 at step 300; one of eight questions). Shuffle test on the card: trained on shuffled
answers (all 16 examples moved), scored on the true answers: 0.3958; chance on the same 8 questions: uniform 0.0521, by
training answers 0.4083; trained on true answers 0.7500; untuned 0.1667. No interval exists (one cluster).

## Handed back (not decided here; each built as the text reads or as a stated assumption)

1. **The search model's weights are not on this PC.** CodeRankEmbed (547,945,013 bytes, his word recorded in the spec) is not
   downloaded; no download here. The retriever's card run used the local `SweRankEmbed-Small-local` (273,474,944 bytes; the
   architecture of U2's frozen final, recipe.py). Its result is a run of the machinery on another file of the same architecture.
2. **The readers' weights are not on this PC** (gte-reranker-modernbert-base, Qwen3-Reranker-0.6B): no reader job, no graph
   reader, no pipeline two-pass reading ran on the card (also B1 of the mb-RETR review: the anchor-form facts line leaks the label,
   open for a design decision). Reader jobs: not smoke-tested.
3. **The graph family has no inputs built from the stand-in** (mb-GMODEL point 1: who builds the 19 relations, pair features,
   constants is open). The ten jobs ran on random stand-in questions at the real slot counts (up to 200 files, 99 commits): machinery
   only (memory, speed, kill and resume, the loss falling), no reading. Assumed to run at all: `Dims` (enc 768, columns 32,
   commit 6, pair 16, hidden 128 and 64, gelu), AdamW, warm-up 10 % of the steps, micro-batch 2 questions, 2 micro-batches a step,
   `BatchWeight` 2.0 with every loss weight 1, 32 questions, a "short run" of 100 steps, "still falling at the end" = the mean of the
   last 20 losses below the 20 before and below the first 20.
4. **Resumed does not equal unbroken for the graph family on the card, and the cause is not the resume.** The loss of a cut run
   differs from the unbroken run's already at step 3 (5.256026 against 5.256028), before the kill: two unbroken processes of the
   same job are not the same run (the typed sum's atomic adds or BF16; not located). With `torch.use_deterministic_algorithms(True)`
   and the cuBLAS workspace setting, two unbroken runs and the cut run are bitwise equal; its cost in one reading: 44.6 s against 40.3 s
   for 300 steps. The pod's "resumed equals unbroken" for the graph family needs that setting or a tolerance on the loss curve: open.
   The retriever and the toy job are exactly reproducible on the card (difference 0).
5. **The noise floor is measured on the stand-in's 8 questions of one cluster, which the model trained on**: 0.125 is one question
   flipping, not the floor the rule needs. The floor M9 point 5 asks for is the change between two saves on the validation group's
   questions with their weights; mb-EVAL's rule raises `RuleNotReady` until one exists. It must be re-measured on the real
   validation group; its definition here (the absolute change of the measure) is a reading.
6. **mb-EVAL's `shuffle_answers` is a uniform permutation: about one question per repository keeps its own answers**, a true pair a
   model can learn from. In a world of 12 questions per repository the shuffled model scored 0.2708 [0.2099, 0.3317] against the level
   0.1667 (fails); dropping the unmoved questions gave 0.0781 [0.0387, 0.1175] (below it: an anti-signal, since a derangement says "not
   this question's own answer"); with 60 questions per repository (the test) 0.1667 [0.1058, 0.2276]. The test's pass depends on the
   repository's number of questions. Whether the shuffle is a plain permutation, or fixed points are dealt with, is open.
7. **"That level" in M15 point 5** (uniform order or the order by training answers) is open (mb-EVAL point 3): both are printed. On
   the card's stand-in the shuffled retriever sits at the by-training-answers level (0.396 against 0.408) and far above the uniform one
   (0.052): a model that learns which files are answers in general reaches the second. With no interval (one cluster) no verdict.
8. **The retriever's shuffle test and the noise floor on the card ran on training questions** (8 of them, the stand-in's only);
   held-out scoring needs the corpus's validation clusters.
9. **Values the run needed**: the fixed steps of the line (1, 10, 50, 100, 200, 300); the checkpoint hash (sha256 of the weight file);
   the resume tolerance 1e-4 relative; rows' fixed lengths 256 for question and span; the cache's mini-batch 16; the runtime jobs save
   every 50 steps and the retriever every 100 (three kept); the cut at the end of step 150; the retriever order 150 passes of the 16
   examples (2400, 300 steps); the question encoder carries the recipe's query prompt and the spans none (B2 of mb-RETR's review).
10. **The 30-minute clock checkpoint of trainer jobs** (mb-TRAIN point 8, mb-RETR point 8) was not exercised: the retriever saved by steps.
11. **The image**: M15 point 6's "new image layer": d2-embed-gpu:4 was used; `d2-embed-gpu:5` exists on the PC and was not examined.
12. **`smoke/` imports other units' test helpers** (`tests.rows.conftest`, `tests.retriever.conftest`, `tests.graph_model.toy`); a
    change to those files changes this unit.
13. **Not run**: the retriever's shuffled job was not killed and resumed; the linear stage's shuffle test on processors (the stage is
    not a landed unit of this row); the stability check is the retriever's at its recipe rate and the hybrids' at the rate taken; the
    graph-family rate was read from the hybrid's short runs only.

No gate refused a call. Window and tokens of this unit were not counted by it.

DONE
