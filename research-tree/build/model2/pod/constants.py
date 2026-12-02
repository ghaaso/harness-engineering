"""The numbers this unit uses, each with the line of the card design (CP) or the specification (M) that fixes it.
A number not fixed by either is not here: it is a required field of the plan and is handed back (NOTES.md)."""

HEARTBEAT_TIMEOUT_S = 600          # CP 279: "no heartbeat for ten minutes: restart from the last checkpoint"
HEARTBEAT_FILE = "heartbeat.json"  # filefind/train/status.py HEARTBEAT: the training code rewrites it each step, field `time`
MAX_RESTARTS = 2                   # CP 279-280: "after two restarts the slot passes to the next job"
CHECKPOINT_EVERY_S = 1800          # CP 280: checkpoints every 30 minutes (written by the training runtime, mb-TRAIN)
COPYBACK_EVERY_S = 1800            # CP 281: the copy-back to the PC every 30 minutes
SHM_MIN_BYTES = 8 * 10**9          # CP 231, 283: /dev/shm of at least 8 GB

SM_COUNT = 188                     # CP 73; G 2.3 (24,064 cores at 128 per SM)
FILL_BLOCKS = 4                    # CP 315: tokens per micro-batch at least 4 x 188 x 32,768 / h
FILL_CONST = 32768                 # CP 315
MICRO_MULTIPLES = (1, 2, 4, 8)     # CP 315: micro-batches of 1, 2, 4 and 8 times the fill floor
SPEED_FALL_LIMIT = 0.2             # CP 171: a main job's tokens a second may fall by at most a fifth with small jobs beside
MPS_THREAD_PCT_START = 25          # CP 150: thread share of 25 % to start
MPS_CLIENT_PRIORITY_BELOW_NORMAL = 1   # CP 151: below-normal client priority (CUDA_MPS_CLIENT_PRIORITY)
PLANNING_SPEEDUP = 4               # CP 46, M6 point 1: planning speed is 4 times the 12 GB card
DROP_BELOW = 0.5                   # CP 324: arms drop only if the measured speed is under half the planning one
JOBS_FROM_MIN = 20                 # CP 190: 0:00-0:20 is the speed check; training jobs start at 0:20

# CP 324-326, spec M7 ("Arms drop in CP 325-326's order; the reference drops last"). Names are this unit's plan names.
DROP_ORDER = (
    "arm_kinds_merged",
    "arm_no_gate",
    "arm_no_exact_columns",
    "arm_no_marks",
    "arm_bridge",
    "arm_bias_removed",
    "big_hybrid",
    "reference",
)
# CP 326 "Never dropped: the three whole forms, model B and both reader sizes"; spec M3 "model B ... never in the drop
# order". Every job not in DROP_ORDER is never dropped; these names are checked against the plan by a test.
NEVER_DROPPED_NAMED = ("model_b", "hybrid", "c1_retriever", "c1_reader150", "c2_reader150_graph", "c3_reader06")
