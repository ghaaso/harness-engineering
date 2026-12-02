"""Build the stand-in fixture: a bare git repository and its JSON file of tables (spec M15 point 2; DC section 11).

    from filefind.contract.standin import build
    s = build(tmp_dir)          # s.git_dir, s.json_path, s.fixture (typed), s.sha["label"], s.token

The history is `standin_history.py`. It is written with `git fast-import` from a stream that holds every name, time
and byte, so the commit ids depend on nothing else: git runs with no system or user configuration and a fixed time
zone, and no GIT_* variable of the caller reaches it. Two builds give the same ids and the same JSON bytes.

Layout under `dest` (the corpus's, DC section 3): `<repo_id>/git/` (bare: branches, tags, refs/pull/*/head),
`<repo_id>/raw/ci-6-1.log`, and `standin.json` ({"meta": ..., "tables": {table: [rows]}}).
"""
from __future__ import annotations

import dataclasses
import datetime as dt
import os
import subprocess
from pathlib import Path

from . import standin_history as H
from .readers import Fixture, fixture_to_json, read_json_fixture, read_meta, read_rows
from .schema import QUESTION_FLAGS

UTC = dt.timezone.utc


@dataclasses.dataclass(frozen=True)
class Standin:
    dest: Path
    git_dir: Path
    json_path: Path
    fixture: Fixture
    sha: dict  # label -> 40-hex commit id
    token: str


def git_env(home: Path) -> dict:
    """The only environment git sees: no inherited GIT_* variable, no system or user configuration, UTC."""
    env = {"PATH": os.environ.get("PATH", "/usr/bin:/bin"), "HOME": str(home), "LC_ALL": "C", "TZ": "UTC",
           "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull, "GIT_TERMINAL_PROMPT": "0"}
    if os.name == "nt":  # git for Windows needs these to start
        for k in ("SYSTEMROOT", "COMSPEC", "PATHEXT"):
            if k in os.environ:
                env[k] = os.environ[k]
    return env


def run_git(git_dir: Path, env: dict, *args: str, stdin: bytes | None = None) -> str:
    p = subprocess.run(["git", f"--git-dir={git_dir}", *args], input=stdin, env=env, capture_output=True)
    if p.returncode != 0:
        raise RuntimeError(f"git {' '.join(args)} failed ({p.returncode}): {p.stderr.decode(errors='replace')}")
    return p.stdout.decode("utf-8")


def _epoch(t: str) -> int:
    return int(dt.datetime.fromisoformat(t).replace(tzinfo=UTC).timestamp())


def _time(t: str | None) -> str | None:
    """'2025-03-03T09:00:00' (UTC) -> the contract's JSON form with microseconds."""
    if t is None:
        return None
    return dt.datetime.fromisoformat(t).replace(tzinfo=UTC).strftime("%Y-%m-%dT%H:%M:%S.%fZ")


def _ident(code: str) -> bytes:
    name, _ = H.PEOPLE[code]
    return f"{name} <{code}@standin.invalid>".encode()


def _data(b: bytes) -> bytes:
    return b"data %d\n" % len(b) + b + b"\n"


def _stream() -> bytes:
    """The fast-import stream: every commit with its full tree (deleteall, then every file)."""
    trees: dict[str, dict[str, str]] = {}
    mark = {label: i + 1 for i, (label, *_rest) in enumerate(H.COMMITS)}
    out = []
    for label, parents, author, at, committer, ct, msg, changes in H.COMMITS:
        tree = dict(trees[parents[0]]) if parents else {}
        for path, content in changes.items():
            if content is None:
                if path not in tree:
                    raise ValueError(f"{label}: deletes {path}, which its first parent does not have")
                del tree[path]
            else:
                tree[path] = content
        trees[label] = tree
        out.append(b"commit refs/standin/build\nmark :%d\n" % mark[label])
        out.append(b"author " + _ident(author) + b" %d +0000\n" % _epoch(at))
        out.append(b"committer " + _ident(committer) + b" %d +0000\n" % _epoch(ct))
        out.append(_data(msg.encode()))
        if parents:
            out.append(b"from :%d\n" % mark[parents[0]])
            for p in parents[1:]:
                out.append(b"merge :%d\n" % mark[p])
        out.append(b"deleteall\n")
        for path in sorted(tree):
            out.append(b"M 100644 inline " + path.encode() + b"\n" + _data(tree[path].encode()))
        out.append(b"\n")
    for ref, label in sorted(H.REFS.items()):
        out.append(b"reset " + ref.encode() + b"\nfrom :%d\n\n" % mark[label])
    return b"".join(out)


def build(dest) -> Standin:
    dest = Path(dest)
    dest.mkdir(parents=True, exist_ok=True)
    if any(dest.iterdir()):
        raise FileExistsError(f"{dest} is not empty; the stand-in is built into an empty folder")
    home = dest / ".home"
    home.mkdir()
    env = git_env(home)
    repo = dest / H.REPO_ID
    git_dir = repo / "git"
    p = subprocess.run(["git", "init", "--bare", "-q", str(git_dir)], env=env, capture_output=True)
    if p.returncode != 0:
        raise RuntimeError(f"git init failed: {p.stderr.decode(errors='replace')}")
    run_git(git_dir, env, "symbolic-ref", "HEAD", "refs/heads/main")
    marks = dest / ".marks"
    run_git(git_dir, env, "fast-import", "--quiet", "--done", f"--export-marks={marks}",
            stdin=_stream() + b"done\n")
    run_git(git_dir, env, "update-ref", "-d", "refs/standin/build")
    by_mark = {int(m[1:]): s for m, s in (line.split() for line in marks.read_text().splitlines())}
    sha = {label: by_mark[i + 1] for i, (label, *_r) in enumerate(H.COMMITS)}
    marks.unlink()

    raw = repo / "raw"
    raw.mkdir()
    (raw / "ci-6-1.log").write_bytes(H.CI_6_1_LOG.encode())

    tables = _tables(git_dir, env, sha)
    meta = read_meta(H.META)
    fx = Fixture(meta=meta, tables={t: read_rows(t, rows, "json") for t, rows in tables.items()})
    json_path = dest / "standin.json"
    json_path.write_bytes(fixture_to_json(fx).encode("utf-8"))
    fx = read_json_fixture(json_path)  # what every consumer reads: the file, through the typed reader
    for child in sorted(home.rglob("*"), reverse=True):
        child.unlink() if child.is_file() else child.rmdir()
    home.rmdir()
    return Standin(dest=dest, git_dir=git_dir, json_path=json_path, fixture=fx, sha=sha, token=H.TOKEN)


def _unit_id(u: str, sha: dict) -> str:
    return "c-" + sha[u[2:]][:12] if u.startswith("c-") else u


def _tables(git_dir: Path, env: dict, sha: dict) -> dict:
    commit = {c[0]: c for c in H.COMMITS}

    def subst(s: str) -> str:
        return sha[s[1:]] if s.startswith("@") else s

    head = sha[H.REFS["refs/heads/main"]]
    n_files_head = len(run_git(git_dir, env, "ls-tree", "-r", "--name-only", head).splitlines())
    repos = [dict(H.REPO_ROW, created_at=_time(H.REPO_ROW["created_at"]), cloned_at=_time(H.REPO_ROW["cloned_at"]),
                  head_commit=head, n_commits_mainline=len(H.MAINLINE), n_files_head=n_files_head)]

    mainline = []
    for i, (label, landed, src) in enumerate(H.MAINLINE):
        c = commit[label]
        mainline.append({"idx": i, "sha": sha[label], "author_time": _time(c[3]), "committer_time": _time(c[5]),
                         "landed_at": _time(landed), "landed_src": src, "time_suspect": False})
    landed_at = {label: landed for label, landed, _ in H.MAINLINE}

    units = []
    for uid, kind, commits, landed, method, opened, author, bot, n, add, rem, bulk in H.UNITS:
        units.append({"unit_id": _unit_id(uid, sha), "kind": kind, "commits": [sha[c] for c in commits],
                      "first_commit": sha[commits[0]], "landed_commit": sha[landed], "merge_method": method,
                      "opened_at": _time(opened), "landed_at": _time(landed_at[landed]), "author_code": author,
                      "is_bot": bot, "n_files": n, "lines_added": add, "lines_removed": rem, "is_bulk": bulk})

    questions = []
    for qid, kind, tier, asked, base, patch, text, unit, n_in, source, flags in H.QUESTIONS:
        if patch is None:
            patch_text = ""
        else:
            a, b, paths = patch
            patch_text = run_git(git_dir, env, "diff", "--no-color", "--no-ext-diff", "--full-index", "--no-renames",
                                 sha[a], sha[b], "--", *(paths or []))
        text_value = commit[text[1]][6] if text[0] == "message" else text[1]
        bad = set(flags) - set(QUESTION_FLAGS)
        if bad:
            raise ValueError(f"{qid}: unknown flags {bad}")
        questions.append({"question_id": f"{H.REPO_ID}/{qid}", "kind": kind, "tier": tier, "asked_at": _time(asked),
                          "base_commit": sha[base], "patch": patch_text, "text": text_value,
                          "unit_id": _unit_id(unit, sha), "n_in_unit": n_in,
                          "source": _unit_id(source, sha) if source.startswith("c-") else source,
                          "flags": {f: f in flags for f in QUESTION_FLAGS}})

    answers = [{"question_id": f"{H.REPO_ID}/{q}", "path": path, "old_path": old, "change": ch,
                "label_base": sha[lb], "hunks": [dict(zip(("old_start", "old_len", "new_start", "new_len"), h))
                                                 for h in hunks],
                "lines_added": add, "lines_removed": rem, "is_test": is_test, "incidental": inc}
               for q, path, old, ch, lb, hunks, add, rem, is_test, inc in H.ANSWERS]

    issues = [{"number": n, "created_at": _time(c), "closed_at": _time(cl), "state": st, "author_code": a,
               "is_bot": b, "title_v0": t, "body_v0": body, "labels": labels, "n_versions": nv}
              for n, c, cl, st, a, b, t, body, labels, nv in H.ISSUES]
    issue_versions = [{"number": n, "version": v, "edited_at": _time(e), "title": t, "body": b}
                      for n, v, e, t, b in H.ISSUE_VERSIONS]
    pulls = [{"number": n, "opened_at": _time(o), "merged_at": _time(m), "closed_at": _time(cl), "base_ref": br,
              "base_sha_at_open": sha[bs], "head_sha": sha[hd], "merge_commit": sha[mc] if mc else None,
              "merge_method": mm, "author_code": a, "title_v0": H.PR_TEXT[n][0], "body_v0": H.PR_TEXT[n][1],
              "n_commits": nc}
             for n, o, m, cl, br, bs, hd, mc, mm, a, nc in H.PULLS]
    pull_commits = [{"number": n, "idx": i, "sha": sha[c]}
                    for n, cs in sorted(H.PULL_COMMITS.items()) for i, c in enumerate(cs)]
    links = [{"from_kind": fk, "from_id": subst(fi), "to_kind": tk, "to_id": subst(ti), "kind": k,
              "visible_at": _time(v), "source": s} for fk, fi, tk, ti, k, v, s in H.LINKS]
    ci_runs = [{"pr": pr, "head_sha": sha[h], "check": ck, "conclusion": co, "started_at": _time(s),
                "ended_at": _time(e), "log_ref": lr, "log_kept": kept} for pr, h, ck, co, s, e, lr, kept in H.CI_RUNS]
    errors = [{"error_id": eid, "tier": tier, "text": text, "source": src,
               "frames": [{"raw_path": r, "path": p, "line": ln, "func": f, "in_repo": ir} for r, p, ln, f, ir in fr]}
              for eid, tier, text, src, fr in H.ERRORS]
    return {"repos": repos, "mainline": mainline, "units": units, "questions": questions, "answers": answers,
            "issues": issues, "issue_versions": issue_versions, "pulls": pulls, "pull_commits": pull_commits,
            "links": links, "ci_runs": ci_runs, "errors": errors}
