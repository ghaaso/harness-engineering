"""The package's hash (row mb-EVAL: "a hash of the package is written at landing and every later job checks it"; ORCH
section 3; point 16 of the intervals file for mb-EVAL).

The lock `PACKAGE.sha256` lists every file of the package as `<sha256>  <size>  <path>` (sorted; `__pycache__`, `*.pyc`,
the lock and NOTES.md left out) and ends with `# package <sha256 of those lines>`. Importing `filefind.eval` checks it,
so a job on a changed package stops before it reads anything; a job that recorded the hash calls `require(<hash>)`.

The breaks these catch: a lock that does not match the files it locks; a changed, added or removed file that goes
unseen; a lock edited by hand; an import that does not check; a job that runs on a package other than the one it was
started with. Each case works on a copy of the package in a temporary folder, never on the package itself.
"""
import hashlib
import os
import shutil
import subprocess
import sys

import pytest

from filefind.eval import lock

PKG = os.path.join(os.path.dirname(__file__), "..", "..", "filefind", "eval")


def own_listing(root):
    """The lock's lines and package hash, computed here with hashlib alone (not with lock.py)."""
    rows = []
    for d, dirs, fs in os.walk(root):
        dirs[:] = [x for x in dirs if x != "__pycache__"]
        for f in fs:
            rel = os.path.relpath(os.path.join(d, f), root).replace(os.sep, "/")
            if rel in ("PACKAGE.sha256", "NOTES.md") or f.endswith(".pyc"):
                continue
            data = open(os.path.join(d, f), "rb").read()
            rows.append((rel, f"{hashlib.sha256(data).hexdigest()}  {len(data)}  {rel}"))
    lines = [x for _, x in sorted(rows)]
    return lines, hashlib.sha256(("\n".join(lines) + "\n").encode()).hexdigest()


@pytest.fixture
def copy(tmp_path):
    """A copy of the package as a project folder: <tmp>/filefind/__init__.py and <tmp>/filefind/eval/."""
    shutil.copytree(PKG, tmp_path / "filefind" / "eval", ignore=shutil.ignore_patterns("__pycache__", "*.pyc"))
    (tmp_path / "filefind" / "__init__.py").write_text("")
    return tmp_path


def test_the_lock_in_the_package_matches_its_files():
    lines, h = own_listing(PKG)
    written = [x for x in open(os.path.join(PKG, "PACKAGE.sha256"), encoding="utf-8").read().splitlines() if x]
    assert written == lines + [f"# package {h}"]
    assert lock.check(PKG) == h
    assert any(x.endswith("  interval.py") for x in lines) and not any("NOTES.md" in x for x in lines)


def test_a_changed_added_or_removed_file_is_named(copy):
    root = str(copy / "filefind" / "eval")
    with open(os.path.join(root, "rule.py"), "ab") as f:          # one byte more in rule.py
        f.write(b"\n")
    with pytest.raises(lock.PackageChanged, match="rule.py"):
        lock.check(root)
    lock.write(root)
    (copy / "filefind" / "eval" / "extra.py").write_text("x = 1\n")
    with pytest.raises(lock.PackageChanged, match="extra.py"):
        lock.check(root)
    lock.write(root)
    os.remove(os.path.join(root, "segments.py"))
    with pytest.raises(lock.PackageChanged, match="segments.py"):
        lock.check(root)


def test_notes_and_bytecode_do_not_change_the_hash(copy):
    root = str(copy / "filefind" / "eval")
    h = lock.check(root)
    with open(os.path.join(root, "NOTES.md"), "a", encoding="utf-8") as f:
        f.write("a line written after the lock\n")
    os.makedirs(os.path.join(root, "__pycache__"), exist_ok=True)
    open(os.path.join(root, "__pycache__", "rule.cpython-312.pyc"), "wb").write(b"\0")
    assert lock.check(root) == h


def test_a_lock_edited_by_hand_or_missing_is_refused(copy):
    root = str(copy / "filefind" / "eval")
    p = os.path.join(root, "PACKAGE.sha256")
    text = open(p, encoding="utf-8").read()
    first = text.splitlines()[0]
    # The first line's file hash replaced by zeros: the lines no longer give the package hash on the last line.
    open(p, "w", encoding="utf-8", newline="\n").write(text.replace(first, "0" * 64 + first[64:], 1))
    with pytest.raises(lock.PackageChanged):
        lock.check(root)
    open(p, "w", encoding="utf-8", newline="\n").write("\n".join(text.splitlines()[:-1]) + "\n")   # cut short
    with pytest.raises(lock.PackageChanged):
        lock.check(root)
    os.remove(p)
    with pytest.raises(lock.PackageChanged):
        lock.check(root)


def test_a_job_started_with_one_package_refuses_another(copy):
    root = str(copy / "filefind" / "eval")
    h = lock.check(root)
    assert lock.require(h, root) == h
    with open(os.path.join(root, "rule.py"), "ab") as f:
        f.write(b"\n")
    new = lock.write(root)                 # changed and locked again: consistent, but not the job's package
    assert new != h
    with pytest.raises(lock.PackageChanged):
        lock.require(h, root)


def _run(project, code):
    env = dict(os.environ, PYTHONPATH=str(project), PYTHONDONTWRITEBYTECODE="1")
    return subprocess.run([sys.executable, "-c", code], env=env, capture_output=True, text=True, timeout=60)


def test_every_job_that_imports_the_package_checks_it(copy):
    ok = _run(copy, "import filefind.eval as e; print(e.PACKAGE_HASH)")
    assert ok.returncode == 0 and ok.stdout.strip() == own_listing(str(copy / "filefind" / "eval"))[1]
    with open(copy / "filefind" / "eval" / "interval.py", "ab") as f:
        f.write(b"# changed\n")
    bad = _run(copy, "import filefind.eval")
    assert bad.returncode != 0 and "PackageChanged" in bad.stderr and "interval.py" in bad.stderr


def test_the_check_script_exits_by_its_result(copy):
    script = str(copy / "filefind" / "eval" / "lock.py")
    run = lambda: subprocess.run([sys.executable, script, "check"], capture_output=True, text=True, timeout=60)  # noqa
    assert run().returncode == 0
    with open(copy / "filefind" / "eval" / "measure.py", "ab") as f:
        f.write(b"\n")
    r = run()
    assert r.returncode == 1 and "measure.py" in r.stdout
