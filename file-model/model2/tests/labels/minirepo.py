"""Test utilities: a small bare repository written with `git fast-import`, and contract rows built through mb-FIX's
typed reader (so every row has every column the corpus's rows have)."""
from __future__ import annotations

import subprocess
from pathlib import Path

from filefind.contract.readers import read_row
from filefind.labels.carry import git_env

FLAGS = {f: False for f in ("is_bot", "is_bulk", "time_suspect", "text_edited_later", "several_fixes",
                            "trace_present")}


def _data(b: bytes) -> bytes:
    return b"data %d\n" % len(b) + b + b"\n"


def make_repo(dest: Path, commits) -> dict:
    """commits: [(label, parent label or None, {path: bytes | (mode, bytes) | None})]; each commit's tree is its
    parent's with the changes applied (None deletes). Returns {label: sha}."""
    dest = Path(dest)
    git_dir = dest / "git"
    env = git_env()
    subprocess.run(["git", "init", "--bare", "-q", str(git_dir)], env=env, check=True, capture_output=True)
    trees, out = {}, []
    for i, (label, parent, changes) in enumerate(commits):
        tree = dict(trees[parent]) if parent else {}
        for p, c in changes.items():
            if c is None:
                del tree[p]
            else:
                tree[p] = c if isinstance(c, tuple) else ("100644", c)
        trees[label] = tree
        out.append(b"commit refs/heads/main\nmark :%d\n" % (i + 1))
        t = 1735689600 + 3600 * i
        out.append(b"author A <a@x.invalid> %d +0000\ncommitter A <a@x.invalid> %d +0000\n" % (t, t))
        out.append(_data(label.encode()))
        if parent:
            out.append(b"from :%d\n" % (1 + [c[0] for c in commits].index(parent)))
        out.append(b"deleteall\n")
        for p in sorted(tree):
            mode, body = tree[p]
            out.append(b"M " + mode.encode() + b" inline " + p.encode() + b"\n" + _data(body))
        out.append(b"\n")
    marks = dest / "marks"
    subprocess.run(["git", f"--git-dir={git_dir}", "fast-import", "--quiet", f"--export-marks={marks}"],
                   input=b"".join(out), env=env, check=True, capture_output=True)
    by_mark = dict(line.split() for line in marks.read_text().splitlines())
    return {"git_dir": git_dir, **{label: by_mark[f":{i + 1}"] for i, (label, *_r) in enumerate(commits)}}


def question(qid: str, base: str, *, kind="issue", tier=None, n_in_unit=1, patch=""):
    tier = tier or qid.split("/")[1]
    return read_row("questions", {
        "question_id": qid, "kind": kind, "tier": tier, "asked_at": "2025-01-02T00:00:00.000000Z",
        "base_commit": base, "patch": patch, "text": "t", "unit_id": "pr-1", "n_in_unit": n_in_unit,
        "source": "s", "flags": dict(FLAGS)}, "json")


def answer(qid: str, path: str, change: str, label_base: str, hunks, *, old_path=None, incidental="none"):
    return read_row("answers", {
        "question_id": qid, "path": path, "old_path": old_path, "change": change, "label_base": label_base,
        "hunks": [dict(zip(("old_start", "old_len", "new_start", "new_len"), h)) for h in hunks],
        "lines_added": 0, "lines_removed": 0, "is_test": False, "incidental": incidental}, "json")


def repo(repo_id: str, cluster: str, stratum: str, group: str, p_incl: float, depth="host", p_depth=0.5):
    return read_row("repos", {
        "repo_id": repo_id, "full_name": "x/" + repo_id, "host_id": 1, "cluster_id": cluster, "stratum": stratum,
        "p_incl": p_incl, "group": group, "depth": depth, "p_depth": p_depth, "default_branch": "main",
        "head_commit": "0" * 40, "created_at": "2025-01-01T00:00:00.000000Z",
        "cloned_at": "2025-02-01T00:00:00.000000Z", "has_host": True, "licence": "MIT", "main_language": "Python",
        "n_commits_mainline": 1, "n_files_head": 1, "archived": False}, "json")


def lines(*xs: str) -> bytes:
    return "".join(x + "\n" for x in xs).encode()
