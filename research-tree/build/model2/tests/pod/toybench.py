"""A toy bench for test_first20_script.py: a card of fixed capacity, without a card.

main mode: prints 'BENCH {json}' for a micro-batch of --micro-tokens: step_s = max(BASE_STEP_S, tokens / CAPACITY),
slowed by the small jobs beside it (each alive one in BESIDE_DIR takes its thread share: step / (1 - sum/100));
peak_allocated_bytes = tokens x BYTES_PER_TOKEN; 'oom' above OOM_AT_BYTES. Nothing is timed: the numbers are the
model of a card that fills at CAPACITY tokens a second, so the test can work the choice by hand.
beside mode: registers its thread share in BESIDE_DIR and waits to be killed."""
import json
import os
import sys
import time

mode = sys.argv[1]
d = os.environ["BESIDE_DIR"]
if mode == "beside":
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, str(os.getpid())), "w") as f:
        f.write(os.environ.get("CUDA_MPS_ACTIVE_THREAD_PERCENTAGE", "0"))
    while True:
        time.sleep(1)

tokens = int(sys.argv[sys.argv.index("--micro-tokens") + 1])
cap = float(sys.argv[sys.argv.index("--capacity") + 1]) if "--capacity" in sys.argv else float(os.environ["CAPACITY"])
time.sleep(0.5)  # lets the small jobs started just before register
share = 0.0
for name in os.listdir(d) if os.path.isdir(d) else []:
    try:
        os.kill(int(name), 0)
        alive = open(f"/proc/{name}/stat").read().split()[2] != "Z"
    except (ProcessLookupError, FileNotFoundError, ValueError):
        alive = False
    if alive:
        share += float(open(os.path.join(d, name)).read() or 0)
peak = tokens * float(os.environ["BYTES_PER_TOKEN"])
if peak > float(os.environ["OOM_AT_BYTES"]):
    print('BENCH {"oom": true}')
    sys.exit(0)
step = max(float(os.environ["BASE_STEP_S"]), tokens / cap) / (1 - share / 100)
print("BENCH " + json.dumps({"step_s": step, "tokens_per_s": tokens / step, "peak_allocated_bytes": peak}))
