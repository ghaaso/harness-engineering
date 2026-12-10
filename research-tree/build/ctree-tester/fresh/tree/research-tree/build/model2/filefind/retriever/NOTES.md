# mb-RETR notes (the retriever; plan rows C21, C22; spec M6, M13, M14)

Kept in this unit's own folder (not the copy's root). Written as the work went; the last line is written last.
Copy `C:/model-build/units/mb-RETR`, branch `mb/u/mb-RETR`, cut from `mb/land` at a1dcbc82. Scratch:
`C:/model-build/target-mb-RETR/`. Tests through the lane, network off, `d2-embed-gpu:4`, one container at a time.

## Read before code (2 Dec 2026)

OVERRIDES.md; the five skills (reference text; property-based-testing with references/generating.md;
train-sentence-transformers SKILL.md, its scripts not run); MODEL-BUILD-UNIT.md; the row; the owner's words
(MODEL-BUILD-STATE.md head, 10:15, 15:15 and 15:27 UTC; DATA-CONTRACT-STATE.md); LANDING-NOTES.md; MECHANISMS-NEURAL.md
in full; spec "Names used here", M6, M13, M14, "What stays to be measured", the unit list's line for mb-RETR;
MECHANISMS-RANKING.md 3.1-3.8 and "What the material does not cover" (cited by M13); INVENTORY C21, C22, C52;
CP 180-194, 205-210, 271-274, 388-393; U2's trainlib.py, final.py, swerank.frozen.json; the handed-back sections of
mb-ROWS (points 3, 4, 8) and mb-TRAIN; the landed rows/draw.py, rows/store.py, train/shards.py, train/status.py,
stores/vectors.py; sentence-transformers 6.3.0's cached loss, GradCache mixin, trainer and sampler (read from the image).

## Progress (as the work went)
- test_no_false_negative_in_batch.py: 4 passed in 8.05s. Left: the loss-falls test, the corrected-loss test, broken
  copies, the row's three commands, notes.
- test_corrected_loss_vs_softmax.py: 4 passed in 44.53s (the first universe, random vectors at scale 20, put the
  softmax's mass on one or two spans and the correction barely mattered: a fault of the test's set-up, replaced by a
  universe whose mass is spread over dozens of spans). Left: the loss-falls test, broken copies, the three commands.
- test_loss_falls.py: 1 passed in 6.28s (16 examples of the stand-in, 12 passes, 24 steps: loss 3.20 at step 1 to
  0.001 at step 24; the re-encoding writes unit vectors from the trained weights). On the way: sentence-transformers'
  trainer needs `datasets`, which the image lacks; the job runs on the transformers Trainer directly (M14's
  parenthesis, ORCH section 11), handed back. Left: broken copies, the row's three commands, notes.

## What was built (`research-tree/build/model2/filefind/retriever/`)

| file | what |
|---|---|
| `recipe.py` | M6 point 2: the retriever's recipe from U2's frozen final, quoted value by value with its source (table below) |
| `loss.py` | `corrected_logits` / `example_losses`: scale x cosine minus a corrections matrix, +inf = not this row's candidate (logit -inf, no gradient); `CorrectedCachedInfoNCE`: a loss class of sentence-transformers on its `CachedLossMixin` (GradCache: the whole global batch's exact gradient), mean over the batch's rows |
| `data.py` | `RetrieverData` (mb-ROWS's rows: retriever table, questions' guarded files, the memory-mapped shard; the positive's file from the caller's `span_file`); `log_expected_count` (M13 point 2: log(count in the order x b / N)); `batch_corrections` (own right span 0; another example's right span log expected count, or +inf when it is a span of one of the row's guarded files in its repository; own drawn spans log p; other examples' drawn spans +inf); `RetrieverCollator` (pre-tokenized ids to two features, each column cut to its longest true length, and the corrections as the label column); `OrderBatchSampler` (consecutive windows of the given order, nothing dropped) |
| `train.py` | `build_trainer`: the transformers Trainer (`RetrieverTrainer`: the order's batches, the collator, the cached loss), AdamW over every trained weight as U2, `constant_with_warmup`, clipping 1.0, one step per global batch, BF16 or FP32, no tracker or hub, mb-TRAIN's `trainer_callback` for heartbeat and status |
| `reencode.py` | C22: `reencode_store` encodes every span of a question's store with the tuned model (the store's `content`, no prompt) into a unit-length `VectorStore` saved under the caller's name and folder |

The recipe (M6 point 2; U2 = `research-tree/build/improve/code/U2/trainlib.py` and
`research-tree/build/improve/results/files/U2/swerank.frozen.json`, SweRankEmbed-Small, the CodeRankEmbed architecture):
global batch 8 (trainlib `bs=8`, never swept); rate 1e-5 (frozen `cfg.lr`); AdamW, weight decay 0.01 on every trained
weight; clipping at norm 1.0; warm-up linear over max(1, int(0.1 x steps)); after it constant (M6 point 2, CP 390-392;
U2 decayed linearly: the one change, on the specification's word); temperature 0.05 (scale 20 on cosine); BF16
autocast over FP32 weights, all weights trained; query prompt "Represent this query for searching relevant code: "
(`runbig/card/d2/dense.py` PROMPTS['swerank']), spans without; 7 drawn wrong spans with M13's guard and corrections
(U2: 3, and a same-commit mask). Not taken: U2's gradient checkpointing (the batch is reached by gradient caching),
its 256-token cut, its one pass.

## Tests (`research-tree/build/model2/tests/retriever/`)

- `test_no_false_negative_in_batch.py` (4): a hand-worked batch (loss 0.959851 by hand; 1.255607 were the other right
  span in); the stand-in's rows under two repository names (same question out both ways, the same path in another
  repository in, with its count); every batch of a shuffled order; a Hypothesis property over 300 random batches (a
  right span of the row's own question takes no gradient and moving it leaves the row's loss unchanged; a span of
  another repository takes a gradient).
- `test_corrected_loss_vs_softmax.py` (4): the probe's gradient averaged over 400 draws against the full softmax's, two
  seeds each. In-batch (b 8, 32, 128, 512), seed 11, corrected/uncorrected relative error: 0.22/0.81, 0.051/0.43,
  0.017/0.069, 0.004/0.150 (the uncorrected passes near the truth once and moves away as b grows). Drawn (k 4, 10, 20,
  39 of 157), seed 21: 0.23/0.87, 0.096/0.71, 0.046/0.53, 0.022/0.32.
- `test_loss_falls.py` (1): the whole job on the stand-in's 16 examples, 12 passes, 24 steps, a random 2-layer BERT of
  width 32 (rate 1e-3 for this toy, M6 point 4's middle rate; all else the recipe's, FP32 on the processor): loss 3.20
  at step 1, 0.001 at step 24 (first five mean over last five more than 2x); status `finished` at step 24; the
  re-encoding gives one unit vector per span of the store, different from the untrained model's.

## Broken copies (scratch `C:/model-build/target-mb-RETR/broken/<k>`, one mutation each, shown by `diff`, then run)

| copy | mutation (data.py / train.py) | result |
|---|---|---|
| mask | `if j != i and not excluded(i, j):` -> `if j != i:` | test_no_false_negative_in_batch.py: 4 failed in 4.58s (e.g. `assert tensor(8) == 0`, `assert np.float32(-0.6931472) == inf`) |
| corr | expected count inverted (`log(N / (count x b))`) and drawn log p set to 0 | test_corrected_loss_vs_softmax.py: 4 failed in 26.25s (in-batch seed 11 errors 0.98, 0.77, 0.092, 0.21; drawn equal to the uncorrected) |
| lr | the optimiser built with rate 0.0 | test_loss_falls.py: failed, `AssertionError: (3.1861520767211915, 3.1919956684112547)` |

A probe (scratch `probe/`, not a landing test): with BF16 on the processor, the trainer runs the model's forward under
autocast in both the cache's first pass (72 calls, no gradient) and its replay in the backward (72 calls, with
gradient); the library's replay hook does not enter autocast itself; the trainer's patched forward does. Not seen on a
card.

## The row's three commands, as written (MB_COPY=C:/model-build/units/mb-RETR, through the lane), commit 0baea892, nothing uncommitted

```
$ docker run ... d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/retriever/test_no_false_negative_in_batch.py
4 passed in 6.50s                                    exit 0
$ docker run ... d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/retriever/test_loss_falls.py
1 passed in 5.58s                                    exit 0
$ docker run ... d2-embed-gpu:4 -m pytest -q research-tree/build/model2/tests/retriever/test_corrected_loss_vs_softmax.py
4 passed in 25.77s                                   exit 0
```
(each `docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest -q ...`)

## Handed back (open in the designs and the specification, or a missing library; each built as the text literally reads or as a required argument)

1. **`datasets` is not in the image.** sentence-transformers' trainer (its base trainer, `sentence_transformers/base/trainer.py`,
   also under its cross-encoder trainer) needs it: `ModuleNotFoundError: No module named 'datasets'`. Not installed (no
   install without his word; FRAMEWORKS.md lists datasets 5.2.0, 608,276 bytes, with dependencies). Built: the
   transformers Trainer directly, M14's named route (ORCH section 11), with the library's model and a loss class of the
   library. mb-READ meets the same.
2. **What "the other examples' spans in the batch" are.** The correction the text gives counts a span "as a positive",
   so the in-batch candidates are built as the other examples' right spans only; their drawn spans are out of row i's
   softmax (+inf). The library's own ranking loss would put every example's hard negatives in every row; the text gives
   no expected count for those.
3. **A span reached by both samplers.** Each occurrence takes its own source's correction (log p for i's draw, log
   expected count for another example's right span), as the text says. RK 3.5's derivation takes one inclusion
   probability per candidate of the union sample (log(p + E)); with per-source corrections a span that is in i's pool
   and among the order's right spans enters i's denominator twice in expectation. The pool (top BM25, top encoder,
   partners in i's repository) can hold other questions' right spans. Not measured.
4. **The count's key** (mb-ROWS point 4): a required argument `count_key(repository, base_commit, span_id)`; readings:
   (repository, span id), (repository, base commit, span id), or the content. The tests use (repository, span id).
   Built: the count over the order given (all its passes), N its length, b the batch's own size (a short last batch
   uses its size). mb-ROWS's `positive_count` column (per set, by span id) is not read.
5. **The retriever's example order**: not stated (M5 point 3's order is the readers'). A required argument (example
   indices, every pass). The loss is the unweighted mean over the batch: if the order is drawn with M9's weights that is
   the weighting; if not, M9's weights are not in the retriever's loss. Open which.
6. **The query prompt.** U2 put the recipe's prompt before every query; mb-ROWS's `write_rows` tokenizes the question
   with the spans' function, so the shard's question ids hold a prompt only if its caller's tokenizer adds one, and the
   collator takes them as written. Who adds it is open; channel S's question vector at use must take the same.
7. **Lengths** (mb-ROWS point 8, mb-TRAIN point 1): the collator cuts each column to its longest true length in the
   batch (exact: trailing pads are masked); the fixed lengths written are the caller's. The shard keeps no length for a
   drawn span: taken as its non-pad prefix; a pad id inside one raises.
8. **The 30-minute checkpoint for trainer jobs** (CP 279-281): mb-TRAIN's `trainer_callback` writes status but saves
   nothing on the clock; the job saves every `checkpoint_steps` (required). Steps per 30 minutes wait for the first 20
   minutes' step time (M6). A clock rule for trainer jobs is open (mb-TRAIN, mb-POD).
9. **The cache's mini-batch size** (memory only; the gradient does not change) and the re-encoding's batch size:
   required arguments, for the pod's first 20 minutes.
10. **C22's scope and names**: built per store, for whatever stores the caller gives (CP 184-186 and 192: the
    evaluation repositories' spans only); vectors unit length (trained on cosine); the name and folder are the caller's.
11. **The recipe's assumption** (M6 "Rests on"): U2 tuned on its own data (24,791 examples, one pass, 3 drawn, 256
    tokens); whether its rate holds at our lengths and 7 drawn spans is the smoke test's stability check (M6 point 3).
12. Loading the pretrained encoder (local folder, any remote code its architecture needs) is the caller's: nothing here
    loads weights, and none are in the image.

No gate refused a call. No install, no download; every container `--rm`, network off, one at a time, through the lane.

DONE
