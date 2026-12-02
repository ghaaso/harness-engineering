"""The pod half of the copy-back to the PC every 30 minutes (CP 281; CP M4: it runs on the two cores kept for it).

    python -m pod.copyback --state /workspace/run [--every-s 1800] [--once]

Every period it writes `copyback/<UTC stamp>.sha256` (hashes.py's form) over the state directory's checkpoints, status
files, ends, journals and logs, and points `copyback/latest` at it. The PC half (`pull-back.sh`, text only in this unit:
it reaches the rented machine) pulls the files the latest manifest names and runs `python -m pod.hashes verify` on them;
a changed byte, a missing file or a cut manifest fails it. A checkpoint is listed only once whole: the training runtime
writes it through a `.tmp` name and renames it (mb-TRAIN), and hashes.py skips `.tmp` names."""
import argparse
import os
import time

from . import constants as K
from . import hashes

PARTS = ("ckpt", "status", "ended", "journal", "logs", "speed", "facts.json", "dropped.json", "mps.json", "t0.json")


def once(state):
    out = os.path.join(state, "copyback")
    os.makedirs(out, exist_ok=True)
    rels = [p for p in PARTS if os.path.exists(os.path.join(state, p))]
    stamp = time.strftime("%Y%m%dT%H%M%SZ", time.gmtime())
    path = os.path.join(out, f"{stamp}.sha256")
    n, b = hashes.make(state, path, rels)
    tmp = os.path.join(out, "latest.tmp")
    with open(tmp, "w", encoding="utf-8") as f:
        f.write(f"copyback/{stamp}.sha256\n")
    os.replace(tmp, os.path.join(out, "latest"))
    return path, n, b


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--state", required=True)
    ap.add_argument("--every-s", type=float, default=K.COPYBACK_EVERY_S)
    ap.add_argument("--once", action="store_true")
    a = ap.parse_args(argv)
    os.nice(10)
    while True:
        path, n, b = once(a.state)
        print(f"{time.strftime('%H:%M:%S')} copy-back manifest {path}: {n} files, {b} bytes", flush=True)
        if a.once:
            return
        time.sleep(a.every_s)


if __name__ == "__main__":
    main()
