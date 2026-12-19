"""The evaluation package's hash: written at landing, checked by every later job (row mb-EVAL; ORCH section 3).

    python research-tree/build/model2/filefind/eval/lock.py write   # writes PACKAGE.sha256 beside this file
    python research-tree/build/model2/filefind/eval/lock.py check   # exit 0 only if every file is as written

The lock lists every file of the package (sorted, `/` paths, bytes as stored; `__pycache__`, `*.pyc`, this lock and
NOTES.md left out) as `<sha256>  <size>  <path>`, and ends with `# package <sha256 of the lines above>`. Importing
`filefind.eval` checks it, so a job that runs on a changed package stops before it reads anything; a job that recorded
the hash at landing also calls `filefind.eval.require(<hash>)`.

Self-contained (no package imports), so it runs as a script before the package can be imported.
"""
from __future__ import annotations

import hashlib
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
LOCK_NAME = "PACKAGE.sha256"
LEFT_OUT = frozenset({LOCK_NAME, "NOTES.md"})


class PackageChanged(RuntimeError):
    """The package's files are not the ones its lock lists, or not the package a job was started with."""


def _files(root: str) -> list[str]:
    out = []
    for d, dirs, fs in os.walk(root):
        dirs[:] = sorted(x for x in dirs if x != "__pycache__")
        for f in fs:
            rel = os.path.relpath(os.path.join(d, f), root).replace(os.sep, "/")
            if rel in LEFT_OUT or f.endswith(".pyc"):
                continue
            out.append(rel)
    return sorted(out)


def _sha(path: str) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def lines(root: str = HERE) -> list[str]:
    return [f"{_sha(os.path.join(root, r))}  {os.path.getsize(os.path.join(root, r))}  {r}" for r in _files(root)]


def package_hash(root: str = HERE) -> str:
    return hashlib.sha256(("\n".join(lines(root)) + "\n").encode("utf-8")).hexdigest()


def write(root: str = HERE) -> str:
    ls = lines(root)
    h = hashlib.sha256(("\n".join(ls) + "\n").encode("utf-8")).hexdigest()
    tmp = os.path.join(root, LOCK_NAME + ".tmp")
    with open(tmp, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(ls) + f"\n# package {h}\n")
    os.replace(tmp, os.path.join(root, LOCK_NAME))
    return h


def check(root: str = HERE) -> str:
    """-> the package hash; raises PackageChanged naming every file that differs."""
    p = os.path.join(root, LOCK_NAME)
    if not os.path.isfile(p):
        raise PackageChanged(f"no {LOCK_NAME} in {root}: the package was never locked")
    with open(p, encoding="utf-8") as f:
        written = [x.rstrip("\n") for x in f if x.strip()]
    if not written or not written[-1].startswith("# package "):
        raise PackageChanged(f"{LOCK_NAME}: no '# package <hash>' line (cut short?)")
    want_hash = written[-1].split()[2]
    want = written[:-1]
    if hashlib.sha256(("\n".join(want) + "\n").encode("utf-8")).hexdigest() != want_hash:
        raise PackageChanged(f"{LOCK_NAME}: its lines do not give its own package hash")
    have = lines(root)
    if have != want:
        w = {x.split("  ", 2)[2]: x for x in want}
        h = {x.split("  ", 2)[2]: x for x in have}
        diff = sorted(r for r in set(w) | set(h) if w.get(r) != h.get(r))
        raise PackageChanged(f"the evaluation package differs from its lock in: {', '.join(diff)}")
    return want_hash


def require(expected: str, root: str = HERE) -> str:
    got = check(root)
    if got != expected:
        raise PackageChanged(f"the evaluation package is {got}, the job was started with {expected}")
    return got


def main(argv=None) -> int:
    a = list(sys.argv[1:] if argv is None else argv)
    if a == ["write"]:
        print(f"package {write()}")
        return 0
    if a == ["check"]:
        try:
            print(f"package {check()}: OK")
            return 0
        except PackageChanged as e:
            print(f"FAILED: {e}")
            return 1
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main())
