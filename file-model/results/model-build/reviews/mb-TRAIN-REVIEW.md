# Review of mb-TRAIN with mb-POD (the one blind review, kind refute, Opus, 2 Dec 2026)

Brief: `research-tree/build/briefs/MODEL-BUILD-REVIEW.md`. Read first: `worker-skills/OVERRIDES.md`, then as reference
`copies/code-review-and-quality/SKILL.md` and `copies/writing-good-tests/writing-good-tests.md`. The two rental skills
(`runpodctl`, `runpod-pod-doctor`) were not read. Nothing was rented, created or reached; nothing ran on the card.

Work as landed: `mb/land` at `7bd9bc50` (mb-TRAIN landed as `aef671bb`, mb-POD as `f7ae6885`), scratch copy
`C:/model-build/reviews/mb-TRAIN` (detached worktree, removed at the end). Every container: `d2-embed-gpu:4`,
`--network none`, one at a time, each shell call under 240 s. Paths below are under `research-tree/build/model2/`.

## Result in short

- Row tests as written, on the scratch copy: `tests/train/` 22 passed, 1 skipped (the card test); `tests/pod/` 43 passed.
- **41 statements broken, 32 caught, 9 not caught.** One at a time, each restored after its run.
- **Four breaking entries.** The seam is the main one: the pod's watchdog watches a heartbeat file that the training
  runtime never writes. A probe on processors shows a training job on the real runtime, beating every step, killed
  as hung three times and passed on. The 30-minute copy-back fails from its first period, and the PC's half then
  exits. No test catches a break of the runtime's 30-minute checkpoint rule, the only rule the pod's jobs use. The
  pipeline's 150 M reader gets no count by M5's rule.

## 1. Statements broken (driver: one exact-string replacement, the named test file run, the file restored)

The driver and the list are in the scratchpad (`mut/driver.py`, `mut/muts.json`). The command for each batch was:

```
docker run --rm --network none -v C:/model-build/reviews/mb-TRAIN:/w -v <scratch>/mut:/m -w /w \
  -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 /m/driver.py /m/muts.json <ids>
```

| id | statement broken (file:line on mb/land) | test run | printed | caught |
|---|---|---|---|---|
| T1 | RNG state not restored on resume (`filefind/train/runtime.py:180`) | test_resume_equals_unbroken | 1 failed | yes |
| T2 | stream position saved as `[epoch, j]` (runtime.py:293) | resume | 1 failed | yes |
| T3 | optimizer state not restored (runtime.py:178) | resume | 1 failed | yes |
| T4 | schedule state not restored (runtime.py:179) | resume | 1 failed | yes |
| T5 | LATEST written before the checkpoint's files (runtime.py:159) | resume | 1 failed, 1 passed | yes |
| T6 | gradients divided by the last micro-batch's weight only (runtime.py:287) | test_accumulation_gradient | 1 failed, 4 passed | yes |
| T7 | WORLD_SIZE check off (runtime.py:99) | accumulation | 1 failed, 7 passed | yes |
| T8 | shards loaded without mmap (`filefind/train/shards.py:95`) | test_shards_loaders | 1 failed, 1 passed | yes |
| T9 | heartbeat every other step (runtime.py:298) | test_heartbeat_status | 1 failed | yes |
| T10 | no `failed` status on an error (runtime.py:320) | heartbeat | 1 failed, 2 passed | yes |
| T11 | **warm-up off**: `get_constant_schedule_with_warmup(optimizer, 0)` (runtime.py:234) | all of tests/train | 22 passed, 1 skipped | **no** |
| T12 | **loader-out-of-step guard off** (runtime.py:282) | all of tests/train | 22 passed, 1 skipped | **no** |
| T13 | examples seen counts only the last micro-batch (runtime.py:292) | resume | 1 failed | yes |
| T14 | trainer callback: examples seen = steps (`filefind/train/status.py:91`) | heartbeat | 1 failed, 4 passed | yes |
| T15 | loader workers not persistent (shards.py:203) | shards | 1 failed, 4 passed | yes |
| T16 | BF16 autocast off (runtime.py:201) | accumulation | 1 failed, 3 passed | yes |
| T17 | resume config fingerprint check off (runtime.py:251) | resume | 1 failed, 2 passed | yes |
| T18 | **cut `.tmp-*` checkpoint writes not removed on resume** (runtime.py:239) | resume | 3 passed | **no** |
| T19 | **the runtime's own `torch.manual_seed(cfg.seed)` removed** (runtime.py:243) | all of tests/train | 22 passed, 1 skipped | **no** |
| T20 | **30-minute checkpoint time rule off** (runtime.py:300, `clock() - last_ckpt_t >= cfg.checkpoint_every_s` -> `False`) | all of tests/train | 22 passed, 1 skipped | **no** |
| T21 | `pad_to` truncates instead of raising (shards.py:35) | shards | 1 failed | yes |
| T22 | dtype/shape check against meta.json off (shards.py:96) | shards | 1 failed, 2 passed | yes |
| P1 | pass-on after one restart (`pod/watchdog.py:138`, `>` -> `>=`) | test_slot_pass_on | 1 failed | yes |
| P2 | no hard end in the watch loop (watchdog.py:113) | test_hard_end | 1 failed | yes |
| P3 | no hang detection (watchdog.py:124) | test_restart_from_checkpoint | 1 failed, 1 passed | yes |
| P4 | sha256 not compared (`pod/hashes.py:102`) | test_hash_check | 1 failed, 1 passed | yes |
| P5 | `.tmp` files listed (hashes.py:39) | hash | 1 failed, 5 passed | yes |
| P6 | too-few arms dropped after the fixed order (`pod/first20.py:123`) | test_drop_order_and_schedule | 1 failed, 5 passed | yes |
| P7 | c2 final read not after model B's scoring (`pod/plan-card-run.json:22`) | drop order | 1 failed, 1 passed | yes |
| P8 | merge-fit group out of the 3:40 encoding (plan-card-run.json:10) | drop order | 1 failed | yes |
| P9 | count without the scoring time (first20.py:77) | test_first20_script | 1 failed, 2 passed | yes |
| P10 | one-fifth rule strict (first20.py:84) | first20 | 1 failed, 3 passed | yes |
| P11 | **restarts given back when the card command starts again** (`pod/scheduler.py:184`, `tries_before=0`) | all of tests/pod | 43 passed | **no** |
| P12 | **orphan of a killed card command not killed** (scheduler.py:140) | all of tests/pod | 43 passed | **no** |
| P13 | `hard_end` does not satisfy `after` (scheduler.py:36) | hard end | 1 failed, 3 passed | yes |
| P14 | manifest footer unchecked (hashes.py:84) | hash | 1 failed, 3 passed | yes |
| P15 | drops at exactly half the planning speed (first20.py:121) | drop order | 1 failed, 4 passed | yes |
| P16 | a dropped job runs (scheduler.py:173) | drop order | 1 failed, 9 passed | yes |
| P17 | **jobs may start before 0:20** (scheduler.py:163, the `jobs_from_min` term removed) | all of tests/pod | 43 passed | **no** |
| P18 | `model_b` removed from NEVER_DROPPED_NAMED (`pod/constants.py:34`) | drop order | 12 passed | **no** (model B stays out of DROP_ORDER, which is tested; nearly equivalent) |
| P19 | pin versions not compared (`pod/pins.py:63`) | hash | 1 failed, 7 passed | yes |

## 2. Breaking

**B1. The heartbeat seam: the watchdog watches a file the runtime never writes.** Every job on the shared runtime
or on the trainer callback would be killed as hung every ten minutes and passed on after three tries.
- Pod side: `pod/watchdog.py:88-89` gives the job `POD_HEARTBEAT=<state>/hb/<job>` (scheduler.py:182) and
  `POD_CKPT_DIR=<state>/ckpt/<job>`. `_watch` (watchdog.py:105-127) counts only changes of that file.
- Training side: `filefind/train/status.py:21,50-54` writes `<out_dir>/heartbeat.json`, and
  `trainer_callback` (status.py:78-92) does the same in its directory. No file under `filefind/` reads any `POD_*`
  variable (grep: the only readers are `tests/pod/toyjob.py:24-26`). Even with `out_dir = $POD_CKPT_DIR` the names
  cannot meet, because the watched path is a file with no extension in `hb/`.
- The pod tests use their own toy job (`tests/pod/toyjob.py`), which writes `POD_HEARTBEAT`. No test runs the real
  runtime under the watchdog.
- Probe (`mut/probe_seam.py`): the real runtime's toy job under a `Supervisor`, with `out_dir = $POD_CKPT_DIR`, a
  0.1 s sleep per micro-batch and a 15 s timeout:
  ```
  PROBE heartbeat seam: {"state": "passed_on", "tries": 3, "ends": [{"try": 1, "end": "hang", "rc": null},
    {"try": 2, "end": "hang", "rc": null}, {"try": 3, "end": "hang", "rc": null}]} took 45.2 s
    runtime heartbeat file .../ckpt/toy/heartbeat.json exists: True | watched file .../hb/toy exists: False
    runtime heartbeat: {"examples_seen": 1224, "job": "toy", "pid": 127, "step": 153, ...}
  ```
- Both builders handed the definition to the other. mb-TRAIN NOTES point 2: "mb-POD's watchdog should read
  `heartbeat.json` field `time`". mb-POD NOTES point 1: "any change of the file at `POD_HEARTBEAT`; mb-TRAIN writes
  it". Both units landed with the contradiction.

**B2. The 30-minute copy-back (CP 281) fails at its first period, and the PC's half then stops for good.**
- `pod/hashes.py:36-39` filters `.tmp` only on file names. The runtime writes a checkpoint as a directory
  `checkpoints/.tmp-step-N/` (runtime.py:155-166), so a checkpoint being written is listed. The docstring of
  `pod/copyback.py:8-9` says the opposite: "A checkpoint is listed only once whole".
- The runtime prunes all but two checkpoints (runtime.py:170-171). `copyback.PARTS` (copyback.py:17) also lists
  `logs`, `journal`, `status` and the jobs' own status and history files, and these grow all the time.
- `pull-back.sh:12-16` pulls the latest manifest, which can be up to 30 minutes old because the two loops are not
  aligned. It does `exit 1` on the first failed verify.
- Probe (`mut/probe_seam.py`, `probe_copyback`): manifest made, then the job moves on by one checkpoint and one log line:
  ```
  PROBE copy-back listing: ['ckpt/hybrid/checkpoints/.tmp-step-000000009/model.pt', ..., 'logs/hybrid.log']
  PROBE copy-back verify after the job moved on: ['MISSING ckpt/hybrid/checkpoints/.tmp-step-000000009/model.pt',
    'MISSING ckpt/hybrid/checkpoints/step-000000003/model.pt', 'SIZE logs/hybrid.log: 14 bytes, listed 7']
  ```
- `test_hash_check.py::test_copy_back_manifest_checks_what_arrives_on_the_pc` copies with no writer running.
- mb-POD NOTES point 15 expects "checkpoints with new names each time (mb-TRAIN)". The runtime does use new names,
  but it deletes the old ones and writes through `.tmp` directories, and logs change regardless.
- Class: breaking. The run's only off-pod copy stops at its first period. If the pod or its volume is lost after
  that, the run is lost.

**B3. No test catches a break of the 30-minute checkpoint rule, the only rule the pod's jobs use (T20).**
- `runtime.py:300` (`clock() - last_ckpt_t >= cfg.checkpoint_every_s`) was replaced by `False`. All of
  `tests/train` still passed: `22 passed, 1 skipped`.
- Every test checkpoints by `checkpoint_every_steps` (toy_job.py:57). The real jobs have no step rule, so with this
  statement broken a job writes no checkpoint until its end, and a kill, a hang restart or the hard end loses the
  whole slot.
- This is part of the row's check "a killed and resumed toy run equals the unbroken run" (C53).

**B4. The pipeline's 150 M reader gets no count by M5's rule.**
- Spec M5 point 4 and "Units": "mb-POD computes the counts by the rule". The planning figure is "the 150 M about
  114,000 questions in 4:20-7:30".
- `bench_card` benches only the first job of each card's main lane (`pod/first20.py:313`,
  `main = [...][0][0]`), and `decide` computes counts only for the benched jobs (first20.py:368-384). The counts
  therefore cover `c1_retriever`, `c2_reader150_graph` and `c3_reader06`. `c1_reader150` (plan-card-run.json:11,
  4:20-7:30) has no count and no measured rate.
- Neither NOTES file hands this back. With no silent fallback (override 7) its job has no count to run at 4:20. With
  a fallback count, the comparison at equal examples (M5 point 5) loses its basis on the pipeline's side.

## 3. For the end

1. **T11, warm-up untested.** M6 point 2 says "after the warm-up the rate is constant". Setting the warm-up to 0
   steps passes every test: the only rate assertion is at step 5, after the warm-up (test_heartbeat_status.py:53),
   and the resume test compares two runs with the same schedule.
2. **T19, the runtime's seeding untested.** The toy seeds torch itself with the same seed (toy_job.py:52), so removing
   `torch.manual_seed(cfg.seed)` (runtime.py:243) changes nothing a test sees. A job that builds its model without
   seeding is then unseeded.
3. **T12, T18: two guards untested.** One is the loader-out-of-step guard (runtime.py:282). The other is the removal
   of cut `.tmp-*` writes (runtime.py:239): the resumed run rewrites the same step and `save_checkpoint` removes it
   there (runtime.py:156-157). A cut write of a step that is never written again stays, and is copied back (B2).
4. **P11, P12: the card command's restart path untested.** `test_restarts_are_not_given_back...` hands
   `tries_before=2` to the Supervisor directly (test_slot_pass_on.py:31), so the journal count in
   `scheduler._resume_facts` (scheduler.py:128-142) is not what is tested. In `test_card_command_started_again_resumes`
   the orphan of j2 finishes on its own (30 steps x 0.05 s) before the liveness check at line 105, so removing the kill
   passes. A second copy of a job on a card is not seen by any test.
5. **P17, "never before 0:20" untested** (scheduler.py:163). Every scheduler test plan has `jobs_from_min: 0`.
6. **A halved rate at a resume is silently replaced by the checkpoint's.** This is M6's "Refuted if": "the rate is
   halved at the next checkpoint and recorded". `load_checkpoint` restores the optimizer and LambdaLR state
   (runtime.py:178-179), and both carry the old rate. The rate is not in `_RESUME_KEYS` (runtime.py:45), so nothing
   refuses or records the change. Probe `mut/probe_lr.py`: `resumed run, optimizer built with lr 5e-3; lr used after
   resume: 0.01 restarts 1`. Neither NOTES file mentions it.
7. **Counts use the rate measured alone, not beside the small jobs.** `decide` reads `chosen.tokens_per_s`
   (first20.py:372), not the `beside` reading that `bench_card` also writes (first20.py:342). A main job slowed by up
   to a fifth by its neighbours overruns its count by up to 25 %, into its scoring time and up to the hard end.
8. **The hard end is SIGKILL with no final save.** mb-POD handed this back (point 3). The runtime does not read
   `POD_HARD_END`, so up to 30 minutes of each slot are lost. The hybrid and model B end at 4:00 and their validation
   scoring (M10) reads a checkpoint up to 30 minutes older.
9. **No heartbeat outside optimizer steps.** The runtime beats only after a step (runtime.py:298). Long work in
   between beats nothing: a checkpoint write of a large model to the network volume, the 30-minute validation reading
   that CP 355 asks for (500 questions per validation repository, top 64), or a long first step. Any of them over ten
   minutes is killed as a hang. mb-TRAIN handed this back (point 2) for the step only.
10. **Counts in examples, the runtime in optimizer steps.** `decide` writes examples per job (`decide.json`), and
    `TrainConfig.total_steps` takes steps. No unit converts one into the other (with M11's batches of whole questions
    the micro-batches differ in size: mb-TRAIN NOTES point 8). The per-repository draw is flagged by mb-POD and
    "belongs with the rows or the training runtime" (POD NOTES point 12). The runtime does not build it.
11. **`POD_MEM_FRACTION` is not applied by the runtime.** mb-POD's interface says the job applies it with
    `set_per_process_memory_fraction` (POD NOTES lines 25-26). The hybrid, model B and the arms are small jobs on
    mb-TRAIN's runtime. In MPS's plain fallback they then have no memory cap beside the main job.
12. **If `decide` did not run, nothing drops, silently.** `run_job` reads `dropped.json` with a default of `[]`
    (scheduler.py:172), whereas a missing `mps.json` raises (scheduler.py:150-151).
13. **The copy-back's pod half can die.** If `sha256_file` meets a checkpoint pruned while the walk was hashing
    (runtime.py:170-171), it raises `FileNotFoundError`. `copyback.main`'s loop has no guard (copyback.py:41-46).
14. **Minor.** `trainer_callback` counts examples as steps x global batch (status.py:91), which overcounts a short last
    batch. Its records carry no restart count.

## 4. Points handed back as open that the other unit silently depends on

- **Heartbeat** (TRAIN 2, POD 1): each relies on the other to adopt its file (B1).
- **Checkpoint layout** (TRAIN 4): POD's copy-back relies on it (POD 15), and the layout breaks it (B2).
- **Hard end without a save** (POD 3): the runtime ignores `POD_HARD_END`, and the 4:00 scoring jobs read the older
  checkpoint (end item 8).
- **Per-repository draw** (POD 12): assigned to "the rows or the training runtime", and the runtime does not have it.
- **The hybrid's global batch** (TRAIN 8): POD's counts are in examples, with no step conversion (end item 10).
- **`POD_MEM_FRACTION`** (POD interface): the runtime does not apply it (end item 11).

## 5. Not checked

- `tests/train/test_card_resume.py` (skipped, no card); BF16 on the card; the card's random state on resume.
- MPS start and attach (Linux and a card only); `first20 facts` and `bench` on cards; the NCCL all-reduce.
- `setup-pod.sh` and `pull-back.sh` were not run (they reach the rented machine). B2's verdict on `pull-back.sh` rests
  on reading it, plus `hashes.verify` run on processors.
- Integration with the transformers trainer (only `trainer_callback` with a stand-in state). The real jobs' commands
  file (`commands.json`) does not exist yet.
- The plan rows C51 to C55 and C62 were not opened in the inventory. The rows' `checks` and spec blocks M2, M3, M5,
  M6, M7, M10, M11 and M14 were read in full. M11's model content belongs to mb-GMODEL and was not reviewed here.
- Whether the copy-back's byte volume (all checkpoints of all jobs, every 30 minutes) fits the PC's link: not counted.
- The two rental skills were not read (owner's word pending).

DONE
