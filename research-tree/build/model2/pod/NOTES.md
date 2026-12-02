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
