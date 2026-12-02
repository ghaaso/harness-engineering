"""The pod half of the copy-back to the PC every 30 minutes (CP 281; CP M4: it runs on the two cores kept for it).

    python -m pod.copyback --state /workspace/run [--every-s 1800] [--once]

Every period it makes a frozen copy, `copyback/<UTC stamp>/`, that nothing on the pod writes once it is made, and a
manifest of that copy only (`copyback/<stamp>.sha256`, hashes.py's form, paths as in the state folder), then points
`copyback/latest` at the manifest. The PC half (`pull-back.sh`) pulls the files the latest manifest names from that copy
and checks every size and sha256, so the jobs moving on between the manifest and the pull change nothing it checks. The
last KEEP copies stay: a pull has at least one whole period before its copy is removed. What a copy holds (review entry
B2, 2 Dec):
- of each job's output folder `ckpt/<job>/`: the checkpoint the training runtime names in `checkpoints/LATEST`, which it
  writes only once that checkpoint is whole (filefind/train/runtime.py), with a LATEST naming it, so the PC's copy
  resumes with the runtime's own `latest_checkpoint`. Nothing else under `checkpoints/` is taken: no folder being
  written, whatever its name, and not the older checkpoint the runtime deletes at its next save. The source is read
  again after the copy; if LATEST or any file's size, time or inode moved, the copy is made again (TRIES times, then the
  job's checkpoint is left out of this period and the period's line says so). A job with no LATEST gives no checkpoint.
- the job's `status.json` and `history.jsonl` as they stand; once the job has ended (`ended/<job>.json`), also the other
  files at the top of its folder (no process writes them any more).
- the pod's records (status, ends, journals, logs, speeds, facts, drops, MPS, t0) as they stand: a growing log is copied
  up to that moment, and the manifest gives the copy's size, which does not move."""
import argparse
import os
import shutil
import time

from . import constants as K
from . import hashes

RECORDS = ("status", "ended", "journal", "logs", "speed", "facts.json", "dropped.json", "mps.json", "t0.json")
CKPT, LATEST = "checkpoints", "LATEST"  # filefind/train/runtime.py CKPT_DIR and LATEST
KEEP, TRIES = 2, 3


def _sig(d):
    """Every file under d with its size, modification time and inode (equal before and after a copy: unchanged)."""
    out = []
    for root, dirs, files in os.walk(d):
        dirs.sort()
        for f in sorted(files):
            st = os.stat(os.path.join(root, f))
            out.append((os.path.relpath(os.path.join(root, f), d), st.st_size, st.st_mtime_ns, st.st_ino))
    return out


def _read(path):
    try:
        with open(path, encoding="utf-8") as f:
            return f.read().strip()
    except OSError:
        return None


def _copy_file(src, dst):
    """One file as it stands now; a file gone meanwhile (a temporary name renamed away) is skipped."""
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    try:
        shutil.copyfile(src, dst)
    except FileNotFoundError:
        pass


def _copy_checkpoint(job_dir, dst_job):
    """Copies the whole checkpoint the runtime's LATEST names, unchanged during the copy. -> (name, None) | (None, why)"""
    ck = os.path.join(job_dir, CKPT)
    for _ in range(TRIES):
        name = _read(os.path.join(ck, LATEST))
        if not name:
            return None, "no checkpoints/LATEST"
        src, dst = os.path.join(ck, name), os.path.join(dst_job, CKPT, name)
        try:
            before = _sig(src)
            if before:
                shutil.copytree(src, dst, copy_function=shutil.copyfile)
                if _sig(src) == before and _read(os.path.join(ck, LATEST)) == name:
                    with open(os.path.join(dst_job, CKPT, LATEST), "w", encoding="utf-8") as f:
                        f.write(name)
                    return name, None
        except FileNotFoundError:  # deleted while read: try again with the LATEST of now
            pass
        shutil.rmtree(os.path.join(dst_job, CKPT), ignore_errors=True)
    return None, f"its checkpoint moved during the copy {TRIES} times"


def once(state, keep=KEEP):
    """Makes one period's frozen copy and manifest. -> (manifest path, files, bytes, notes)"""
    out = os.path.join(state, "copyback")
    os.makedirs(out, exist_ok=True)
    for n in os.listdir(out):
        if n.endswith(".part"):  # a copy cut by a crash of this process
            shutil.rmtree(os.path.join(out, n), ignore_errors=True)
    t = time.time()
    stamp = time.strftime("%Y%m%dT%H%M%S", time.gmtime(t)) + f".{int(t % 1 * 1e6):06d}Z"
    snap = os.path.join(out, stamp)
    part, notes = snap + ".part", []
    os.makedirs(part)
    ckroot = os.path.join(state, "ckpt")
    for job in sorted(os.listdir(ckroot)) if os.path.isdir(ckroot) else []:
        jd, dj = os.path.join(ckroot, job), os.path.join(part, "ckpt", job)
        if not os.path.isdir(jd):
            continue
        name, why = _copy_checkpoint(jd, dj)
        if why:
            notes.append(f"{job}: no checkpoint copied ({why})")
        ended = os.path.exists(os.path.join(state, "ended", f"{job}.json"))
        for f in sorted(os.listdir(jd)):
            if os.path.isfile(os.path.join(jd, f)) and (ended or f in ("status.json", "history.jsonl")):
                _copy_file(os.path.join(jd, f), os.path.join(dj, f))
    for rel in RECORDS:
        p = os.path.join(state, rel)
        if os.path.isfile(p):
            _copy_file(p, os.path.join(part, rel))
        for root, dirs, files in os.walk(p):
            for f in files:
                if ".tmp" not in f:  # the pod's own atomic writes go through '<name>.tmp...' names
                    src = os.path.join(root, f)
                    _copy_file(src, os.path.join(part, os.path.relpath(src, state)))
    os.replace(part, snap)
    manifest = snap + ".sha256"
    n, b = hashes.make(snap, manifest)
    tmp = os.path.join(out, "latest.tmp")
    with open(tmp, "w", encoding="utf-8") as f:
        f.write(f"copyback/{stamp}.sha256\n")
    os.replace(tmp, os.path.join(out, "latest"))
    stamps = sorted(x[:-len(".sha256")] for x in os.listdir(out) if x.endswith(".sha256"))
    for old in stamps[:-keep]:
        shutil.rmtree(os.path.join(out, old), ignore_errors=True)
        os.remove(os.path.join(out, old + ".sha256"))
    return manifest, n, b, notes


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--state", required=True)
    ap.add_argument("--every-s", type=float, default=K.COPYBACK_EVERY_S)
    ap.add_argument("--once", action="store_true")
    a = ap.parse_args(argv)
    os.nice(10)
    while True:
        path, n, b, notes = once(a.state)
        print(f"{time.strftime('%H:%M:%S')} copy-back manifest {path}: {n} files, {b} bytes"
              + "".join(f"; {x}" for x in notes), flush=True)
        if a.once:
            return
        time.sleep(a.every_s)


if __name__ == "__main__":
    main()
