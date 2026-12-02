"""Reading the stand-in's git repository for the tests: plain git calls, nothing from the generator but its env."""
from __future__ import annotations

import datetime as dt
import re
import subprocess

UTC = dt.timezone.utc


def git(s, *args: str, stdin: bytes | None = None, binary: bool = False):
    from filefind.contract.standin import git_env
    home = s.dest / ".testhome"
    home.mkdir(exist_ok=True)
    p = subprocess.run(["git", f"--git-dir={s.git_dir}", *args], input=stdin, env=git_env(home), capture_output=True)
    if p.returncode != 0:
        raise AssertionError(f"git {args} failed: {p.stderr.decode(errors='replace')}")
    return p.stdout if binary else p.stdout.decode("utf-8")


def is_ancestor(s, a: str, b: str) -> bool:
    from filefind.contract.standin import git_env
    p = subprocess.run(["git", f"--git-dir={s.git_dir}", "merge-base", "--is-ancestor", a, b],
                       env=git_env(s.dest), capture_output=True)
    if p.returncode not in (0, 1):
        raise AssertionError(p.stderr.decode())
    return p.returncode == 0


def objects_contents(s, revs: list[str]) -> list[tuple[str, str, bytes]]:
    """(id, type, bytes) of every object reachable from revs (commits, trees, blobs)."""
    ids = [line.split()[0] for line in git(s, "rev-list", "--objects", *revs).splitlines()]
    return batch(s, ids)


def batch(s, ids: list[str]) -> list[tuple[str, str, bytes]]:
    out = git(s, "cat-file", "--batch", stdin=("\n".join(ids) + "\n").encode(), binary=True)
    res, i = [], 0
    while i < len(out):
        nl = out.index(b"\n", i)
        oid, typ, size = out[i:nl].decode().split()
        size = int(size)
        res.append((oid, typ, out[nl + 1:nl + 1 + size]))
        i = nl + 1 + size + 1
    return res


def all_objects(s) -> list[tuple[str, str, bytes]]:
    ids = [line.split()[0] for line in
           git(s, "cat-file", "--batch-all-objects", "--batch-check").splitlines()]
    return batch(s, ids)


def files_at(s, rev: str) -> set[str]:
    return set(git(s, "ls-tree", "-r", "--name-only", rev).splitlines())


def show(s, rev: str, path: str) -> str:
    return git(s, "show", f"{rev}:{path}")


def committer_time(s, rev: str) -> dt.datetime:
    return dt.datetime.fromtimestamp(int(git(s, "log", "-1", "--format=%ct", rev).strip()), UTC)


def changed_paths(s, rev: str) -> list[str]:
    """Paths a non-merge commit touches against its parent (a rename counts once, under its new path)."""
    return git(s, "diff-tree", "--no-commit-id", "-r", "-M", "--name-only", "--root", rev).splitlines()


HUNK = re.compile(r"^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@")


def parse_diff(text: str) -> dict:
    """git diff -U0 -M output -> {path: {"old_path", "change", "hunks", "added", "removed"}}."""
    files, cur = {}, None
    for line in text.splitlines():
        if line.startswith("diff --git "):
            a, b = line[len("diff --git "):].split(" ")
            cur = {"old_path": None, "change": "M", "hunks": [], "added": 0, "removed": 0, "a": a[2:]}
            files[b[2:]] = cur
        elif cur is None:
            continue
        elif line.startswith("new file mode"):
            cur["change"] = "A"
        elif line.startswith("deleted file mode"):
            cur["change"] = "D"
        elif line.startswith("rename from "):
            cur["change"], cur["old_path"] = "R", line[len("rename from "):]
        elif line.startswith("@@"):
            m = HUNK.match(line)
            o, ol, n, nl = m.groups()
            cur["hunks"].append((int(o), 1 if ol is None else int(ol), int(n), 1 if nl is None else int(nl)))
        elif line.startswith("+") and not line.startswith("+++"):
            cur["added"] += 1
        elif line.startswith("-") and not line.startswith("---"):
            cur["removed"] += 1
    return files
