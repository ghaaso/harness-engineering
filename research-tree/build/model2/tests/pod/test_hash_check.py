"""A changed byte fails the hash check (CP 281-282; row check 4), for the upload and for the copy-back; and the pod
installs the same pins as the image (spec M14). Property tests use Hypothesis from the build's list (overrides point
11; the property-based-testing skill is Trail of Bits', CC-BY-SA-4.0)."""
import os
import re
import shutil
import subprocess
import sys

import pytest
from hypothesis import given, settings, strategies as st, HealthCheck

from pod import hashes, copyback, pins

MODEL = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def tree(root, files):
    for rel, data in files.items():
        p = os.path.join(root, *rel.split("/"))
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, "wb") as f:
            f.write(data)


def test_an_unchanged_tree_verifies(tmp_path):
    root = str(tmp_path / "up")
    tree(root, {"a.bin": b"abc", "d/b.bin": b"", "d/e/c.bin": bytes(range(256)) * 10})
    n, b = hashes.make(root, str(tmp_path / "m.sha256"))
    assert (n, b) == (3, 3 + 0 + 2560)   # sizes by hand: 3 bytes, 0 bytes, 256 x 10
    assert hashes.verify(root, str(tmp_path / "m.sha256")) == []
    assert hashes.main(["verify", root, str(tmp_path / "m.sha256")]) == 0


def test_one_changed_byte_fails_and_names_the_file(tmp_path):
    root = str(tmp_path / "up")
    tree(root, {"a.bin": b"abcdef", "b.bin": b"unchanged"})
    m = str(tmp_path / "m.sha256")
    hashes.make(root, m)
    with open(os.path.join(root, "a.bin"), "r+b") as f:
        f.seek(3)
        f.write(b"X")                      # same size, one byte changed: only the sha256 can see it
    problems = hashes.verify(root, m)
    assert len(problems) == 1 and problems[0].startswith("HASH a.bin")
    assert hashes.main(["verify", root, m]) == 1


@settings(max_examples=60, deadline=None, suppress_health_check=[HealthCheck.function_scoped_fixture])
@given(files=st.dictionaries(st.from_regex(r"[a-z]{1,8}(/[a-z]{1,8})?", fullmatch=True),
                             st.binary(min_size=1, max_size=300), min_size=1, max_size=6),
       pick=st.integers(min_value=0), pos=st.integers(min_value=0), delta=st.integers(min_value=1, max_value=255))
def test_property_any_single_byte_change_fails_exactly_that_file(tmp_path_factory, files, pick, pos, delta):
    # a name that is also a folder of another name cannot exist on a disk: keep one of the two
    names = sorted(files)
    files = {k: v for k, v in files.items() if not any(o.startswith(k + "/") for o in names)}
    root = str(tmp_path_factory.mktemp("t"))
    tree(root, files)
    m = os.path.join(root, "..", os.path.basename(root) + ".sha256")
    hashes.make(root, m)
    target = sorted(files)[pick % len(files)]
    data = bytearray(files[target])
    i = pos % len(data)
    data[i] = (data[i] + delta) % 256
    tree(root, {target: bytes(data)})
    problems = hashes.verify(root, m)
    assert problems == [p for p in problems if p.startswith(f"HASH {target}:")] and len(problems) == 1


def test_size_change_missing_file_and_cut_manifest(tmp_path):
    root = str(tmp_path / "up")
    tree(root, {"a": b"1234", "b": b"5678", "c": b"9"})
    m = str(tmp_path / "m.sha256")
    hashes.make(root, m)
    tree(root, {"a": b"12345"})
    os.remove(os.path.join(root, "b"))
    assert sorted(p.split()[0] for p in hashes.verify(root, m)) == ["MISSING", "SIZE"]
    lines = open(m).read().splitlines()
    open(m, "w").write("\n".join(lines[:-2]) + "\n")      # a manifest cut short in transfer: no footer
    with pytest.raises(hashes.ManifestError):
        hashes.verify(root, m)
    open(m, "w").write("\n".join(lines[:1] + lines[2:]) + "\n")   # a line lost, footer kept: count disagrees
    with pytest.raises(hashes.ManifestError):
        hashes.verify(root, m)


def test_a_manifest_path_cannot_leave_the_root(tmp_path):
    m = tmp_path / "m.sha256"
    m.write_text("0" * 64 + "  1  ../x\n# files 1 bytes 1\n")
    with pytest.raises(hashes.ManifestError):
        hashes.parse(str(m))


def test_copy_back_manifest_checks_what_arrives_on_the_pc(tmp_path):
    state = str(tmp_path / "run")
    tree(state, {"ckpt/j/ckpt.json": b'{"step": 4}', "ckpt/j/ckpt.json.tmp": b"half", "status/card-1.txt": b"j done\n",
                 "ended/j.json": b"{}", "other/not-copied": b"x"})
    path, n, _, _ = copyback.once(state)
    assert open(os.path.join(state, "copyback", "latest")).read().strip() == "copyback/" + os.path.basename(path)
    listed = [e[2] for e in hashes.parse(path)]
    assert listed == ["ckpt/j/ckpt.json", "ended/j.json", "status/card-1.txt"]   # no .tmp, nothing outside the parts
    pc = str(tmp_path / "pc")
    for rel in listed:                       # what the PC half's tar brings
        os.makedirs(os.path.dirname(os.path.join(pc, rel)), exist_ok=True)
        shutil.copy(os.path.join(path[:-len(".sha256")], rel), os.path.join(pc, rel))   # from the frozen copy
    assert hashes.verify(pc, path) == []
    with open(os.path.join(pc, "ckpt/j/ckpt.json"), "r+b") as f:
        f.seek(10)
        f.write(b"5")
    assert [p.split()[0] for p in hashes.verify(pc, path)] == ["HASH"]


def test_the_pod_pins_are_the_images(tmp_path):
    """Runs in d2-embed-gpu:4: every pin of pod/pins.txt is installed at that version and nothing else is installed."""
    p = pins.read_pins(os.path.join(MODEL, "pod", "pins.txt"))
    assert pins.diff(p, pins.installed()) == []
    # the 18 hash-locked wheels of the image's new layer are among them at the same versions
    lock = open(os.path.join(MODEL, "image", "wheels.lock")).read()
    locked = dict((pins.norm(n), v) for n, v in re.findall(r"^([A-Za-z0-9_.\-]+)==([^\s]+)", lock, re.M))
    assert len(locked) == 18
    assert {n: p[n] for n in locked} == locked
    # and the set-up installs from exactly these two files, and checks the result against pins.txt
    setup = open(os.path.join(MODEL, "pod", "setup-pod.sh")).read()
    assert "--require-hashes" in setup and "image/wheels.lock" in setup and "pod/pins.txt" in setup
    assert "python -m pod.pins check" in setup


def test_a_changed_version_is_seen():
    have = {"torch": "2.15.0+cu132", "numpy": "2.4.6"}
    assert pins.diff({"torch": "2.15.0+cu132", "numpy": "2.4.6"}, have) == []
    assert pins.diff({"torch": "2.15.0", "numpy": "2.4.6"}, have) == ["VERSION torch: 2.15.0+cu132, pinned 2.15.0"]
    assert pins.diff({"torch": "2.15.0+cu132"}, have) == ["EXTRA numpy==2.4.6"]


# ---- the copy-back while a job moves on (review entry B2): the pod half, then the PC half (pull-back.sh) as written,
# through a stand-in for ssh (it runs the command here, the pod's /workspace/run mapped to the test's state folder; the
# call numbered CUT_AT is a cut connection, exit 255) and for the 30-minute sleep (it stops the loop after PERIODS).
FAKE_SSH = r"""#!/bin/bash
n=$(( $(cat "$CALLS" 2>/dev/null || echo 0) + 1 )); echo $n > "$CALLS"
[ "$n" = "${CUT_AT:-0}" ] && exit 255
c="${@: -1}"
exec bash -c "${c//\/workspace\/run/$STATE}"
"""
FAKE_SLEEP = r"""#!/bin/bash
n=$(( $(cat "$SLEEPS" 2>/dev/null || echo 0) + 1 )); echo $n > "$SLEEPS"
[ "$n" -ge "$PERIODS" ] && kill -TERM $PPID
exit 0
"""
REAL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "realjob.py")


def real_steps(tmp_path, state, steps):
    """The landed runtime's loop (realjob.py) to `steps`, a checkpoint every step (the runtime keeps the last two)."""
    env = dict(os.environ, POD_CKPT_DIR=os.path.join(state, "ckpt", "real"), POD_TRY="1", POD_JOB="real")
    r = subprocess.run([sys.executable, REAL, str(tmp_path / "shards"), str(steps), "--every-steps", "1"], env=env,
                       capture_output=True, text=True, timeout=120)
    assert r.returncode == 0, r.stderr[-2000:]


def pull_back(tmp_path, state, periods, cut_at=0):
    b = tmp_path / "bin"
    b.mkdir(exist_ok=True)
    for name, body in (("ssh", FAKE_SSH), ("sleep", FAKE_SLEEP)):
        (b / name).write_text(body)
        os.chmod(b / name, 0o755)
    for f in ("calls", "sleeps"):
        (tmp_path / f).unlink(missing_ok=True)
    env = dict(os.environ, PATH=f"{b}:{os.environ['PATH']}", POD_SSH="pod", STATE=state, CALLS=str(tmp_path / "calls"),
               SLEEPS=str(tmp_path / "sleeps"), PERIODS=str(periods), CUT_AT=str(cut_at))
    r = subprocess.run(["bash", os.path.join(MODEL, "pod", "pull-back.sh"), str(tmp_path / "pc")], env=env,
                       capture_output=True, text=True, timeout=120)
    return r.stdout + r.stderr


def pod_at_step_4(tmp_path):
    state = str(tmp_path / "run")
    real_steps(tmp_path, state, 4)                    # checkpoints step-3 and step-4 kept; LATEST names step-4
    ck = os.path.join(state, "ckpt", "real", "checkpoints")
    tree(ck, {".tmp-step-000000005/model.pt": b"half",   # a checkpoint being written ...
              "step-000000005/model.pt": b"half"})       # ... and a folder with a checkpoint's name still being written
    tree(state, {"logs/real.log": b"line 1\n", "journal/card-1.jsonl": b'{"ev": "start"}\n',
                 "status/card-1.txt": b"real\tstate=running\n"})
    r = subprocess.run([sys.executable, "-m", "pod.copyback", "--state", state, "--once"], capture_output=True,
                       text=True, timeout=60)
    assert r.returncode == 0, r.stderr
    return state


def test_a_job_that_moves_on_by_a_step_between_manifest_and_pull_passes_the_check(tmp_path):
    state = pod_at_step_4(tmp_path)
    real_steps(tmp_path, state, 5)       # the job moves on: step 5 written, step-3 deleted, the cut write removed
    with open(os.path.join(state, "logs", "real.log"), "ab") as f:
        f.write(b"line 2\n")             # and its log grows
    out = pull_back(tmp_path, state, periods=1)
    assert "every file and hash checked" in out and "CHECK FAILED" not in out, out
    pc = tmp_path / "pc" / (tmp_path / "pc" / "LAST-GOOD").read_text().strip()
    from filefind.train.runtime import latest_checkpoint
    assert latest_checkpoint(pc / "ckpt" / "real").name == "step-000000004"   # whole, and the runtime resumes from it
    got = sorted(str(p.relative_to(pc)).replace(os.sep, "/") for p in pc.rglob("*") if p.is_file())
    assert [g for g in got if "checkpoints" in g] == ["ckpt/real/checkpoints/LATEST",
                                                      "ckpt/real/checkpoints/step-000000004/model.pt",
                                                      "ckpt/real/checkpoints/step-000000004/progress.json",
                                                      "ckpt/real/checkpoints/step-000000004/state.pt"]
    assert (pc / "logs" / "real.log").read_bytes() == b"line 1\n"           # the log as it stood at the manifest


def test_the_pc_half_says_a_failed_period_and_tries_again_at_the_next(tmp_path):
    state = pod_at_step_4(tmp_path)
    out = pull_back(tmp_path, state, periods=2, cut_at=3)   # call 3 is period 1's transfer: the connection is cut
    lines = [x for x in out.splitlines() if "copy-back" in x]
    assert len(lines) == 2 and "CHECK FAILED" in lines[0] and "tried again at the next period" in lines[0], out
    assert "every file and hash checked" in lines[1], out
    assert (tmp_path / "pc" / "LAST-GOOD").exists()
