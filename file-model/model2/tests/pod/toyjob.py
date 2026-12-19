"""A toy training job for the pod tests, on processors. It runs `--steps` steps; step s adds s to `acc`; it beats its
heartbeat (POD_CKPT_DIR/heartbeat.json, field `time`: the training code's form) every step and writes a checkpoint (POD_CKPT_DIR/ckpt.json, through a .tmp name) every
`--ckpt-every` steps with the steps done and the examples seen. Started again, it resumes from its checkpoint. A resumed
run therefore ends with the same acc as an unbroken one: sum(range(steps)).
Faults on purpose: --hang-at S (try 1 only: stops beating before step S and sleeps), --crash-at S (try 1 only: exit 3
before step S), --fail-always (exit 3 at once), --hang-always (never beats), --forever (beats for ever)."""
import argparse
import json
import os
import sys
import time

ap = argparse.ArgumentParser()
ap.add_argument("--steps", type=int, default=20)
ap.add_argument("--step-s", type=float, default=0.05)
ap.add_argument("--ckpt-every", type=int, default=2)
ap.add_argument("--hang-at", type=int)
ap.add_argument("--crash-at", type=int)
ap.add_argument("--fail-always", action="store_true")
ap.add_argument("--hang-always", action="store_true")
ap.add_argument("--forever", action="store_true")
a = ap.parse_args()

ck = os.environ["POD_CKPT_DIR"]
hb = os.path.join(ck, "heartbeat.json")
try_ = int(os.environ["POD_TRY"])
cp = os.path.join(ck, "ckpt.json")


def beat(s):
    with open(hb + ".tmp", "w") as f:
        json.dump({"step": s, "time": time.time()}, f)
    os.replace(hb + ".tmp", hb)


if a.fail_always:
    sys.exit(3)
if a.hang_always:
    while True:
        time.sleep(1)
if a.forever:
    s = 0
    while True:
        beat(s)
        s += 1
        time.sleep(a.step_s)

start, acc = 0, 0
if os.path.exists(cp):
    with open(cp) as f:
        c = json.load(f)
    start, acc = c["step"], c["acc"]
    print(f"resumed from step {start}", flush=True)
for s in range(start, a.steps):
    if try_ == 1 and a.hang_at == s:
        while True:
            time.sleep(1)
    if try_ == 1 and a.crash_at == s:
        sys.exit(3)
    acc += s
    time.sleep(a.step_s)
    beat(s)
    if (s + 1) % a.ckpt_every == 0:
        with open(cp + ".tmp", "w") as f:
            json.dump({"step": s + 1, "acc": acc, "examples_seen": s + 1}, f)
        os.replace(cp + ".tmp", cp)
with open(os.path.join(ck, "result.json"), "w") as f:
    json.dump({"acc": acc, "try": try_, "resumed_from": start}, f)
print("done", flush=True)
