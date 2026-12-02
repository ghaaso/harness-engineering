"""A changed byte fails the hash check (CP 281-282; row check 4), for the upload and for the copy-back; and the pod
installs the same pins as the image (spec M14). Property tests use Hypothesis from the build's list (overrides point
11; the property-based-testing skill is Trail of Bits', CC-BY-SA-4.0)."""
import os
import re
import shutil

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
    path, n, _ = copyback.once(state)
    assert open(os.path.join(state, "copyback", "latest")).read().strip() == "copyback/" + os.path.basename(path)
    listed = [e[2] for e in hashes.parse(path)]
    assert listed == ["ckpt/j/ckpt.json", "ended/j.json", "status/card-1.txt"]   # no .tmp, nothing outside the parts
    pc = str(tmp_path / "pc")
    for rel in listed:                       # what the PC half's tar would bring
        os.makedirs(os.path.dirname(os.path.join(pc, rel)), exist_ok=True)
        shutil.copy(os.path.join(state, rel), os.path.join(pc, rel))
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
