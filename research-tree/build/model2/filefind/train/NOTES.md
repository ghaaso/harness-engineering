# mb-TRAIN: the shared training runtime (notes)

Row `research-tree/build/model-plan/mb-TRAIN.json` (C51, C52, C53; spec blocks M6, M11, M14; learning
`MECHANISMS-GPU-TRAINING.md`). Copy `C:/model-build/units/mb-TRAIN`, branch `mb/u/mb-TRAIN`. Toy runs only, on the PC's
processors, network off, in `d2-embed-gpu:4`. Nothing ran on the card.

## What was built (`filefind/train/`)

- `shards.py` (C51; CP 229-231; G 6.3, G 6.4): a shard set is a directory of `<field>.npy` plus `meta.json`, written
  atomically, read with `np.load(mmap_mode='r')` (no Python list per example); dtype, shape and example count are
  checked against `meta.json` and a mismatch raises. `pad_to` pads to one fixed length and raises on a longer sequence
  (no truncation). `ShardDataset` fetches a whole micro-batch (`__getitems__`) and opens its maps lazily in each worker.
  `StreamBatchSampler` yields micro-batches from a deterministic `order(epoch)`, epoch after epoch, starting at any
  `(epoch, micro-batch)`; nothing is dropped (a short last micro-batch is kept). `permutation_order` is a seeded
  permutation per epoch. `make_loader`: persistent workers, pinned memory on a card.
- `runtime.py` (C52, C53; M6, M14): `train(model, optimizer, loss_fn, weight_fn, dataset, order, cfg, device)`.
  - Single card (M6 point 1): `WORLD_SIZE` other than 1, an initialised process group, a DataParallel/DDP model or
    tensors on two devices raise. No multi-card path exists.
  - Fixed global batch by accumulation: `micro_batches_per_step` micro-batches, then one optimizer step;
    `accumulation_steps(global, micro)` raises when the micro-batch does not divide the global batch. `loss_fn` returns
    the loss *sum*; `weight_fn` reads the divisor from the batch on the processor (no card read); the summed gradients
    are divided once by the whole global batch's weight, so uneven or weighted micro-batches give exactly the large
    batch's gradient. A global batch of weight 0 raises.
  - 16-bit (CP 152-153; G 3.2): BF16 autocast; weights, gradients and optimizer state stay FP32; no loss scaling.
  - Rate: transformers' `get_constant_schedule_with_warmup` (constant after warm-up, M6 point 2, CP 390-392).
  - Checkpoint: at a step boundary, every `checkpoint_every_s` (`CHECKPOINT_EVERY_S` = 1800, CP 279-281), optionally
    every N steps, and at the end. Written to `checkpoints/.tmp-step-N/`, published by `os.replace`, then `LATEST`
    rewritten atomically; the last `keep_checkpoints` (2) kept. Holds weights (`model.pt`), optimizer, schedule, every
    random state (torch, python, numpy, the card's), the stream position, examples seen, train seconds, restarts
    (`state.pt`, loadable with `weights_only=True`), and `progress.json`. Resume loads `LATEST`, removes cut `.tmp-*`
    writes, and refuses a checkpoint written with another job, micro-batches per step, warm-up, precision or seed;
    `total_steps` may grow (an extension continues the same run). The loader's seed is drawn from its own generator, so
    a restart does not shift the global random stream.
- `status.py` (C53): `heartbeat.json` rewritten after every optimizer step (time, step, examples seen, pid; no card
  read); `status.json` plus the same record appended to `history.jsonl` at the start, each checkpoint, the end, a
  failure (state `failed`, the error, then re-raised) and whenever `status_every_s` has passed; the loss in it is the
  weighted mean since the last status (its read is the one synchronisation). `heartbeat_age_s` for a watchdog.
  `trainer_callback(...)` writes the same files for the jobs on the transformers trainer (retriever, readers;
  examples seen = steps x global batch).

## Tests (`tests/train/`), the row's four commands through the lane, network off (2026-12-02)

```
## test_resume_equals_unbroken
3 passed in 53.08s
## test_accumulation_gradient
8 passed in 5.62s
## test_shards_loaders
6 passed in 2.45s
## test_heartbeat_status
5 passed in 5.09s
(docker ps -a --filter ancestor=d2-embed-gpu:4: 0 left)
```
Whole folder: `22 passed, 1 skipped` (the skip is the card test below).

What they show: a real SIGKILL after step 8 (last checkpoint 6, position epoch 1 micro-batch 2, 48 examples, all worked
by hand in the test's comment) and a SIGKILL in the middle of writing step 9's checkpoint both resume to the unbroken
run: every step's examples seen (8 x step, 96 at the end), loss within 1e-6 relative, rate equal, final weights within
1e-6; a resume with another global batch is refused. Accumulation: the hand-worked case (gradient 11.5; a mean of
means would give 8.33), a Hypothesis property over every cut of 12 weighted examples, BF16 within its rounding, one
step through `train()` with 1 x 12 against 4 x 3, FP32 weights under BF16, single-card refusals. Shards: written
fields read back memory-mapped with dtype and shape, bad shards raise, every epoch covers each example once, a loader
with two persistent workers delivers the stream's rows, and a Hypothesis property that a stream started at any
position is the tail of the unbroken stream. Status: a heartbeat per step, statuses at start, checkpoints and end, a
failed status on an error, the trainer callback.

Each invariant shown failing once on a broken copy (scratch copy, deleted after), then passing as above:
- random states not restored on resume: `2 failed, 1 passed` (both kill tests fail);
- gradient as a mean of per-micro-batch means: `4 failed, 4 passed`;
- shard rows returned sorted instead of in the order asked: `2 failed, 4 passed`;
- heartbeat write removed: `2 failed, 3 passed`.

Written, not run (needs the card; for mb-SMOKE through the card gate with the runner's `--gpu`):
`tests/train/test_card_resume.py` (the same kill and resume on `cuda`, pinned memory, the card's random state, BF16 on
the card; compared at 1e-4 relative). It skips without a card.

## Handed back (not decided here)

1. **The few fixed lengths and how lengths are mixed** (C51; INVENTORY: "the few lengths: not given"). The runtime pads
   to whatever length the caller gives, raises on longer input, and takes any micro-batch order through `order(epoch)`;
   the lengths, and whether a micro-batch may mix them, are not stated in the designs or the specification.
2. **The heartbeat's definition** (INVENTORY C53: "not given"). Built: a file rewritten after every optimizer step. A
   single step longer than the watchdog's ten minutes would read as dead; no job's step time is known yet (M6, the
   first 20 minutes). mb-POD's watchdog should read `heartbeat.json` field `time`.
3. **The status period** is stated nowhere; `status_every_s` is a required setting with no value chosen here.
4. **The checkpoint format** is not named (INVENTORY C53); the layout above is the builder's. Two checkpoints are kept
   on disk; the copy-back to the network volume, the watchdog, two restarts and the hard end are mb-POD's row.
5. **The divisor of the loss.** The runtime divides by the global batch's weight from `weight_fn`. Which weight each job
   uses (M9's question weights; M11 point 4, "a question with no right file ... gives no loss and is counted") is the
   model units'; a global batch of weight 0 raises, which those units must know.
6. **The warm-up's shape and length.** The specification says the rate is constant after the warm-up; the shape is not
   stated. The runtime uses transformers' constant-with-warm-up (linear); the length per job is the caller's (M6).
7. **Optimizer and gradient clipping** for the graph models and the linear stage are not stated; the runtime takes the
   optimizer from the caller and clips nothing.
8. **The hybrid's "fixed global batch"** (M11 point 5: whole questions of one repository per batch). With such an order
   the micro-batches differ in size; what the runtime fixes is micro-batches per step. Whether the hybrid's global
   batch is a fixed number of questions or of micro-batches is open.
9. The toy runs used the container's default `/dev/shm` (64 MB); the pod's 8 GB is the pod's set-up (CP 231).

No gate refused a call. Window and tokens of this unit were not counted by it.

DONE

## Repair of 2 Dec (review entry B3: the 30-minute checkpoint rule had no test)

The one repair round for B3 of `research-tree/build/model-build/reviews/mb-TRAIN-REVIEW.md`. Copy
`C:/model-build/units/mb-TRAIN`, branch `mb/u/mb-TRAIN`: `mb/land` (d86640c2) merged in first as a new merge commit
(8421a7bc), then the test (9203d0aa). No behaviour of the training code changed: `runtime.py`, `shards.py`,
`status.py` and `toy_job.py` are as landed (`git diff --stat 2f5563c2 HEAD` over both directories of the row: only the
test file, 61 lines added, before this section).

What B3 found: with `runtime.py:300` `clock() - last_ckpt_t >= cfg.checkpoint_every_s` replaced by `False` (the
review's T20), all of `tests/train` still passed (`22 passed, 1 skipped`). Every test checkpointed by
`checkpoint_every_steps`; the pod's jobs have no step rule.

The test added: `tests/train/test_resume_equals_unbroken.py::test_checkpoints_by_the_30_minute_clock_alone_bound_what_a_kill_loses`.
- In the file of the row's C53 command, so the landing runs it: the landing runs only the row's four commands, and the
  row file is not one of this unit's paths.
- The toy job with no step rule and `checkpoint_every_s = CHECKPOINT_EVERY_S`, as the pod's jobs. A clock of the
  test's own stands still except while a micro-batch is computed, then moves by the minutes the test gives that step;
  nothing waits in real time. After every step the test reads the checkpoint a restart would load
  (`latest_checkpoint`, as the runtime does on resume) and the minutes a kill right then would lose.
- Worked by hand in its docstring: step times 8 8 8 8, 1 1 1 1, 9 9 9, 2 minutes; checkpoints at steps 4 (minute 32)
  and 11 (minute 63), and the end's at 12; a restart after each step loads none none none 4 4 4 4 4 4 4 11 12; a kill
  right after a step loses at most 24 minutes. A rule by step count cannot give 4 then 11. The test also checks that
  its clock moved as worked, so the bound cannot hold by a clock that never moved.

Failing with the rule off, then passing (`d2-embed-gpu:4`, network off, one container at a time, through the lane):
```
(a scratch copy of 9203d0aa; runtime.py:300 changed as T20 and nothing else, shown by diff; all of tests/train)
FAILED research-tree/build/model2/tests/train/test_resume_equals_unbroken.py::test_checkpoints_by_the_30_minute_clock_alone_bound_what_a_kill_loses
E       AssertionError: (step, minutes a kill right after it loses): [(1, 8.0), (2, 16.0), (3, 24.0), (4, 32.0), (5, 33.0), (6, 34.0), (7, 35.0), (8, 36.0), (9, 45.0), (10, 54.0), (11, 63.0), (12, 0.0)]
1 failed, 22 passed, 1 skipped in 60.56s (0:01:00)

(the row's four commands; the copy at 9203d0aa, nothing uncommitted)
## test_resume_equals_unbroken
4 passed in 55.70s
## test_accumulation_gradient
8 passed in 5.51s
## test_shards_loaders
6 passed in 2.34s
## test_heartbeat_status
5 passed in 4.84s
(docker ps -a --filter ancestor=d2-embed-gpu:4: 0 left)
```

The rule itself: the hand-worked case held on the first run, so nothing about the rule is handed back. Nothing else of
the review is repaired here. No gate refused a call. Window and tokens of this round were not counted by it.

DONE
