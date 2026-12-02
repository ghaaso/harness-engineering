"""Generated git histories for the property tests: a model of the history (labels, parents, full trees) and the bare
repository written from it by `git fast-import`. The model is the oracle; nothing here calls the replay driver.

A history: commits c0..c{n-1} (each with one or two earlier parents, or none for c0), then a planted commit P whose
message, one changed file and one new file hold a unique token, then commits after it that descend from P. Every
question's base is one of c0..c{n-1}, so P is reachable from no base. Refs point anywhere, P and its descendants
included.
"""
from __future__ import annotations

import dataclasses
import os
import subprocess
from pathlib import Path

from hypothesis import strategies as st

TOKEN = "GENERATED_FUTURE_TOKEN_51c0d7e2a9b84f36"
PATHS = ["a.py", "pkg/b.py", "pkg/c.txt", "d.md", "pkg/with space.md", "e.py"]
WORDS = ["alpha", "beta", "gamma", "delta", "eps"]


def env(home: Path) -> dict:
    e = {"PATH": os.environ.get("PATH", "/usr/bin:/bin"), "HOME": str(home), "LC_ALL": "C", "TZ": "UTC",
         "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull, "GIT_TERMINAL_PROMPT": "0"}
    return e


def git(git_dir: Path, home: Path, *args: str, stdin: bytes | None = None) -> bytes:
    p = subprocess.run(["git", f"--git-dir={git_dir}", *args], input=stdin, env=env(home), capture_output=True)
    if p.returncode != 0:
        raise AssertionError(f"git {args} failed: {p.stderr.decode(errors='replace')}")
    return p.stdout


@dataclasses.dataclass
class History:
    commits: list          # (label, parents, message, changes) in order
    trees: dict            # label -> {path: content}
    before: list           # labels c0..c{n-1}: the commits a base may be
    refs: dict             # ref -> label
    base: str
    patch_target: str | None
    patch_paths: list

    def ancestors(self, label: str) -> set:
        parents = {c[0]: c[1] for c in self.commits}
        seen, todo = set(), [label]
        while todo:
            x = todo.pop()
            if x not in seen:
                seen.add(x)
                todo.extend(parents[x])
        return seen

    def expected_files(self) -> dict:
        """The base's tree with the patch's paths taken from the patch target (the patch is target - base on them)."""
        files = dict(self.trees[self.base])
        if self.patch_target is not None:
            for p in self.patch_paths:
                if p in self.trees[self.patch_target]:
                    files[p] = self.trees[self.patch_target][p]
                else:
                    files.pop(p, None)
        return files


def _lines(s: str) -> int:
    return s.count("\n")


def _content(path: str, nums: list) -> str:
    if path.endswith(".py"):
        return "".join(f"def f{k}():\n    return {k}\n\n\n" for k in nums)
    return "".join(f"{WORDS[k % len(WORDS)]} line {k}\n" for k in nums)


@st.composite
def changes(draw):
    out = {}
    for p in draw(st.lists(st.sampled_from(PATHS), max_size=3, unique=True)):
        if draw(st.integers(0, 4)) == 0:
            out[p] = None
        else:
            out[p] = _content(p, draw(st.lists(st.integers(0, 9), min_size=0, max_size=5)))
    return out


@st.composite
def histories(draw):
    n = draw(st.integers(1, 8))
    commits, trees = [], {}

    def add(label, parents, message, ch):
        tree = dict(trees[parents[0]]) if parents else {}
        for p, c in ch.items():
            if c is None:
                tree.pop(p, None)
            else:
                tree[p] = c
        trees[label] = tree
        commits.append((label, parents, message, ch))

    for i in range(n):
        parents = []
        if i > 0:
            p1 = draw(st.integers(0, i - 1))
            parents = [f"c{p1}"]
            if i >= 2 and draw(st.booleans()):
                p2 = draw(st.integers(0, i - 2))
                parents.append(f"c{p2 if p2 < p1 else p2 + 1}")  # an earlier commit other than p1
        ch = draw(changes())
        for _move in range(draw(st.integers(0, 2)) if parents else 0):
            # a move: one file deleted, another added with its lines (and maybe one more)
            tree0 = trees[parents[0]]
            src_c = sorted(x for x in tree0 if _lines(tree0[x]) >= 2 and x not in ch)
            dst_c = sorted(x for x in PATHS if x not in tree0 and x not in ch)
            if src_c and dst_c:
                src, dst = draw(st.sampled_from(src_c)), draw(st.sampled_from(dst_c))
                ch[src] = None
                ch[dst] = tree0[src] + draw(st.sampled_from(["", "one more line\n"]))
        add(f"c{i}", parents, f"commit {i}\n", ch)
    before = [f"c{i}" for i in range(n)]
    # the planted commit and what follows it
    planted_parent = draw(st.sampled_from(before))
    hit = draw(st.sampled_from(PATHS))
    add("P", [planted_parent], f"plant {TOKEN}\n",
        {hit: f"# {TOKEN}\n", "future.py": f'TOKEN = "{TOKEN}"\n'})
    after = ["P"]
    for j in range(draw(st.integers(0, 2))):
        parents = [draw(st.sampled_from(after))]
        if draw(st.booleans()):
            parents.append(draw(st.sampled_from(before)))
        add(f"a{j}", parents, f"after {j}\n", draw(changes()))
        after.append(f"a{j}")
    labels = before + after
    refs = {"refs/heads/main": after[-1]}
    for k in range(draw(st.integers(0, 3))):
        refs[f"refs/heads/b{k}"] = draw(st.sampled_from(labels))
    if draw(st.booleans()):
        refs["refs/tags/t-future"] = "P"
    # the base shrinks toward the last commit before P (the longest history), not toward c0
    base = before[n - 1 - draw(st.integers(0, n - 1))]
    patch_target, patch_paths = None, []
    if draw(st.booleans()):
        patch_target = draw(st.sampled_from([x for x in before if x != base] or before))
        cand = sorted(x for x in set(trees[base]) | set(trees[patch_target])
                      if trees[base].get(x) != trees[patch_target].get(x))
        if cand:
            patch_paths = draw(st.lists(st.sampled_from(cand), unique=True, min_size=1, max_size=len(cand)))
    return History(commits, trees, before, refs, base, patch_target, patch_paths)


def write(h: History, dest: Path) -> tuple[Path, dict]:
    """The bare repository of `h` under dest/git; returns it and label -> commit id."""
    home = dest / "home"
    home.mkdir(parents=True)
    git_dir = dest / "git"
    p = subprocess.run(["git", "init", "--bare", "-q", str(git_dir)], env=env(home), capture_output=True)
    assert p.returncode == 0, p.stderr.decode()
    mark = {c[0]: i + 1 for i, c in enumerate(h.commits)}
    out = []
    for i, (label, parents, message, _ch) in enumerate(h.commits):
        t = 1735689600 + 3600 * i
        msg = message.encode()
        out.append(b"commit refs/gen/build\nmark :%d\n" % mark[label])
        out.append(b"author Gen <g@gen.invalid> %d +0000\ncommitter Gen <g@gen.invalid> %d +0000\n" % (t, t))
        out.append(b"data %d\n%s\n" % (len(msg), msg))
        if parents:
            out.append(b"from :%d\n" % mark[parents[0]])
            for p in parents[1:]:
                out.append(b"merge :%d\n" % mark[p])
        out.append(b"deleteall\n")
        for path in sorted(h.trees[label]):
            data = h.trees[label][path].encode()
            out.append(b'M 100644 inline "%s"\ndata %d\n%s\n' % (path.encode(), len(data), data))
        out.append(b"\n")
    for ref, label in sorted(h.refs.items()):
        out.append(b"reset %s\nfrom :%d\n\n" % (ref.encode(), mark[label]))
    marks = dest / "marks"
    git(git_dir, home, "fast-import", "--quiet", "--done", f"--export-marks={marks}",
        stdin=b"".join(out) + b"done\n")
    git(git_dir, home, "update-ref", "-d", "refs/gen/build")
    by_mark = {int(m[1:]): s for m, s in (line.split() for line in marks.read_text().splitlines())}
    sha = {c[0]: by_mark[i + 1] for i, c in enumerate(h.commits)}
    return git_dir, sha


def patch_text(h: History, git_dir: Path, sha: dict, home: Path) -> str:
    if h.patch_target is None or not h.patch_paths:
        return ""
    return git(git_dir, home, "diff", "--no-color", "--no-ext-diff", "--full-index", "--no-renames",
               sha[h.base], sha[h.patch_target], "--", *h.patch_paths).decode("utf-8")
