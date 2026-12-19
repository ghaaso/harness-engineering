# mb-POD: notes (2 Dec 2026)

Unit: the pod side of the card run (plan rows C53, C54, C55, C62; spec M2, M3, M5, M6, M7, M10, M14). Built and tested on
this PC's processors with toy jobs, network off, in `d2-embed-gpu:4`. **Nothing was rented, no rented machine was
reached, and the two rental skills were not read** (no word on the rental; overrides point 9). **MPS cannot be tried on
this PC** (Linux only, a card needed; CP 277-278): only its fallback path ran here; the MPS start and the client-attach
check are untested code.

## What was built (`research-tree/build/model2/pod/`)

| file | what |
|---|---|
| `constants.py` | the design's numbers, each with its line (10 min heartbeat, 2 restarts, 30 min, 8 GB shm, 188 SMs, fill floor, multiples, one fifth, 25 %, 4x, half, the drop order with the reference last) |
| `plan.py`, `plan-card-run.json` | the pod plan as data (CP M3's table): lanes per card, slots, hard ends, `after`, groups, the queue; checks (cycles, unknown names, drop-order names present) |
| `watchdog.py` | one job to its end: heartbeat file watch, restart from the job's own checkpoint, pass-on after two restarts, hard end (kills the process group), fsynced journal |
| `scheduler.py` | one resumable command per card: lanes in threads, cross-card `after` through `ended/` markers, dropped jobs, the queue taken once per item (O_EXCL claim), status file; started again it skips ended jobs, keeps the restart count and kills an orphaned job before resuming it |
| `first20.py` | 0:00-0:05 facts (every fact with how it is known, unknown with its reason); 0:05-0:20 bench per card (fill floor, multiples 1/2/4/8, choice, small jobs beside, one-fifth rule); 0:20 decide (counts by M5's rule, the drops) |
| `mps.py` | MPS daemon start, attach check, fallback to plain processes; client settings (thread share, memory cap, below-normal priority, framework fraction); main jobs join the same server unlimited |
| `hashes.py`, `copyback.py` | manifest (sha256, size, path, footer) make and verify; the 30-minute copy-back manifest on the pod |
| `pins.py`, `pins.txt`, `image-freeze.txt` | the image's 120 pins (from `pip freeze --all` in `d2-embed-gpu:4`, network off) and the check that a Python holds exactly them |
| `setup-pod.sh`, `pull-back.sh`, `RUNBOOK.md` | text only, not run: set-up on the volume, the PC's pull, the order of commands |

Interface for mb-TRAIN (its review partner) and the job owners, as built: each job gets `POD_HEARTBEAT` (any change of
that file is a beat), `POD_CKPT_DIR` (resume from the latest checkpoint there; write it through a `.tmp` name and
rename), `POD_TRY`, `POD_HARD_END` (epoch seconds), `POD_MEM_FRACTION` (small jobs; apply with
`torch.cuda.set_per_process_memory_fraction`). A main job's `bench` command takes `{micro_tokens}` and `{steps}` and
prints one line `BENCH {"step_s", "tokens_per_s", "peak_allocated_bytes"}` (peak from `memory_allocated`, not reserved)
or `BENCH {"oom": true}`; a small job's `bench_beside` runs until killed.

## Tests (the six row commands, as the landing runs them, 2 Dec 2026)

```
## test_restart_from_checkpoint      4 passed in 6.08s
## test_slot_pass_on                 4 passed in 3.27s
## test_hard_end                     4 passed in 4.40s
## test_hash_check                   8 passed in 1.25s
## test_drop_order_and_schedule     12 passed in 2.71s
## test_first20_script              11 passed in 14.86s
```

Each invariant shown failing on a broken copy (scratch copies, one container, network off), then passing above:
```
restart broken: 1 failed      (a failed try passes the slot on instead of restarting)
passon broken: 1 failed       (a third restart allowed)
hardend broken: 1 failed      (the hard-end check in the watch removed; the test's own time limit caught it)
hash broken: 1 failed         (the sha256 comparison removed; size-only check)
reflast broken: 1 failed      (reference and big hybrid swapped in the drop order)
m10 broken: 1 failed          (the reader's last reading no longer waits for the hybrid's scoring)
mergefit broken: 1 failed     (merge-fit group taken out of the 3:40 encoding)
modelb broken: 1 failed       (model B added to the drop order)
```

## Handed back (the designs leave these open; built as said, each a data or argument change)

1. **Heartbeat** (INVENTORY C53: "not given"): built as any change of the file at `POD_HEARTBEAT`; mb-TRAIN writes it.
2. **What is restarted:** CP names the missing heartbeat; built: also a crash or a kill from outside (any end but
   exit 0). Exit 0 is done.
3. **The hard end** kills the job's process group at the slot's end, with no final save (none is said); the last
   30-minute checkpoint stands. Whether a save before the hard end is wanted is open.
4. **When a job starts** (CP M3 "no card waits"): when its lane predecessor and its `after` jobs have ended, never
   before 0:20, not waiting for its nominal start; hard ends stay absolute. A card whose main lane is done takes the
   queue. So the final readings could start before 7:30 if every job they wait for ended early.
5. done and hard_end satisfy `after` (both leave a checkpoint); a dependent of a passed-on, skipped, dropped or
   not-wanted job ends `skipped`.
6. **Arms on cards:** CP gives counts per card, not names (bridge on card 1, big hybrid on card 3). Built: card 1 bridge
   and kinds merged; card 2 the reference and no gate after the hybrid, no marks after model B; card 3 no exact columns
   and bias removed beside the big hybrid.
7. **Hybrid and model B hard end at 4:00** from CP's "0:20 to about 4:00" (an estimate); their validation scoring
   follows in the same lanes and ends by 7:30.
8. **Calibration fits (7:30-8:00)** wait for the three readers' training jobs; what they read is not said.
9. **"Time per step grows in proportion":** no tolerance given; built: keep doubling while tokens a second strictly
   rise. **"A few dozen steps":** no number; `--steps` is required.
10. **Memory share of a main job** (CP 236: about 40 to 55 GB, an estimate) and **the small jobs' cap** (about 8 to
    12 GB): required arguments, no default.
11. **"The measured speed under half the planning one":** per job or for the pod is not said; built: the lowest ratio
    among the benched main jobs. How many arms drop is not said; built: in order until the small lanes fit at the
    measured durations (job facts give them); at half or above nothing drops (CP 327). Arms with too few validation
    questions go first, when dropping happens.
12. **A slot that cannot hold one pass** is flagged (`draw_per_repository`); the draw itself (per repository, with
    probabilities, M9's weights) is not built here: it belongs with the rows or the training runtime.
13. **Small jobs moved to the queue** by the one-fifth rule are appended at its end (the position is not said). The
    halved thread share is written as 12.5; whether MPS takes a fraction was not checked (no MPS here).
14. **The pod's install is not approved:** the 18 wheels are hash-locked, but the other 102 pins (torch from the
    PyTorch index among them) have no source, size or hashes approved, and Python 3.11.2 depends on the pod's image
    ("Not approved ... the pod's image", MODEL-BUILD-STATE). `setup-pod.sh` refuses to install without
    `POD_INSTALL_APPROVED` and stops on another Python.
15. **Copy-back:** a checkpoint overwritten between the manifest and the pull fails the PC's check (loudly, not
    silently); checkpoints with new names each time avoid it (mb-TRAIN).
16. **BF16 rate full or half:** reported as the share of the computed full rate (504 or 480 TFLOPS); no threshold
    classifies it.
17. Not built: the creation of pods, the network volume and the upload transfer (rental-side; the rental skills wait
    for his word). The utilisation counters (DCGM SM activity) are only probed for access; reading them during the run
    is not built.

No gate refused a call. Nothing outside `research-tree/build/model2/pod/` and `research-tree/build/model2/tests/pod/`
was written in the copy.

DONE

## Repair of 2 Dec (the review's breaking entries B1, B2 and B4; B3 is the training unit's)

Copy `C:/model-build/units/mb-POD`, branch `mb/u/mb-POD`. The landing line was taken in first; it came as a fast-forward
to d86640c2 (this branch was already its ancestor, having landed), so no new commit was made by it and nothing was reset,
rebased or amended. The training code was not changed. Nothing ran on the card; network off in every container.

- **B1, the heartbeat seam.** `watchdog.py` now watches the training code's own file: `heartbeat.json` in the job's
  output folder, which is `POD_CKPT_DIR` (`<state>/ckpt/<job>`), and a beat is a new value of its field `time`
  (filefind/train/status.py, the runtime and the trainer callback alike). The value found at a launch is not a beat.
  `POD_HEARTBEAT`, the `hb/` folder and the Supervisor's `heartbeat_path` are gone. **Interface for the job owners:
  the job's output folder is `$POD_CKPT_DIR`.** The pod's toy job writes the same file in the same form. New
  `tests/pod/realjob.py`: the landed runtime's `train()` with a tiny model of its own, output folder `$POD_CKPT_DIR`.
- **B2, the copy-back.** `copyback.py` makes a frozen copy `copyback/<stamp>/` each period and the manifest covers only
  that copy: each job's checkpoint named by the runtime's `checkpoints/LATEST` (copied with a LATEST naming it; read again
  after the copy and copied again if it moved; never a folder being written, whatever its name, nor the older
  checkpoint the runtime deletes), the job's `status.json` and `history.jsonl` as they stand, an ended job's other
  top-level files, and the pod's records as they stand (a growing log is copied up to that moment). The last two copies
  stay. `pull-back.sh` pulls from that copy into `<local>/<stamp>.part`, checks every size and sha256, then renames it and
  removes older pulls; a failed period is said ("CHECK FAILED ... tried again at the next period") and the loop goes on.
- **B4, the 150 M reader's count.** Plan field `"count": true` on the four main jobs counted by CP 322-323's rule
  (c1_retriever, c1_reader150, c2_reader150_graph, c3_reader06); `plan.counted_jobs`. `bench` reads every counted job
  of its card (card 1: the retriever and the 150 M reader; `--hidden` one number or `job=h` each), writes each job's
  readings and chosen rate under `jobs` in `speed/card-N.json`; `decide` counts every counted job and raises if one has
  no rate read at 0:05-0:20.

New tests (in the row's own files, so the landing runs them): `test_restart_from_checkpoint.py` two (the real loop under
the card command beats and is never killed as hung; a real job that stops beating is killed and resumed from its
checkpoint), `test_hash_check.py` two (a job that moves on by a step between manifest and pull passes `pull-back.sh` as
written, through a stand-in for ssh and the sleep; a cut period is said and the next one passes),
`test_first20_script.py` one (the real plan's cards benched, the 150 M reader counted in 4:20-7:30, worked by hand).

Each entry's new tests on the unrepaired pod code (`git archive d86640c2`, the new tests copied in), then passing:
```
B1 beats:     FAILED  {'ends': [hang, hang, hang], 'state': 'passed_on', 'tries': 3}   (the review's probe, reproduced)
B1 hang:      FAILED  the same: the real job's beats never seen, killed as hung three times
B2 moved on:  FAILED  tar: ckpt/real/checkpoints/.tmp-step-000000005/model.pt: Cannot stat (the old PC half then exits)
B2 retry:     FAILED  one period only: the old PC half stopped at the cut transfer
B4 count:     FAILED  KeyError: 'c1_reader150'
(5 failed in 59.79s; all five pass on the repaired code, below)
```

Handed back:
1. **Jobs on the transformers trainer** (retriever, readers) write no `checkpoints/LATEST`; while they run, the copy-back
   takes their status files only and its period line says "no checkpoint copied (no checkpoints/LATEST)"; once ended,
   the top-level files of their folder. Which record names their last whole checkpoint, and where it lies, belongs with
   their units (mb-RETR, mb-READ); the trainer callback's `checkpointed` record names it but not its folder.
2. A job's outputs in subfolders of its folder are not copied back (only top-level files, after its end).
3. Space: the volume holds up to two frozen copies of every job's latest checkpoint besides the jobs' own two; the PC
   keeps one good pull plus the one in progress. The link's volume per period is still not counted (review section 5).
4. The reading beside the small jobs (one-fifth rule) is taken with each card's first counted job only; the 150 M
   reader beside card 1's small jobs is not read (joins end item 7). Card 1's bench now reads two jobs in 0:05-0:20.

The row's six commands through the lane on the committed repair (83cdb0b1), network off, one container at a time:
```
## test_restart_from_checkpoint      6 passed in 47.74s
## test_slot_pass_on                 4 passed in 3.23s
## test_hard_end                     4 passed in 4.36s
## test_hash_check                  10 passed in 19.09s
## test_drop_order_and_schedule     12 passed in 2.65s
## test_first20_script              12 passed in 24.96s
(docker ps -a --filter ancestor=d2-embed-gpu:4: 0 left)
```
No gate refused a call of this repair's work in the copy. Written only under `research-tree/build/model2/pod/` and
`research-tree/build/model2/tests/pod/`, and the scratch folder `C:/model-build/target-mb-pod/`.

DONE
