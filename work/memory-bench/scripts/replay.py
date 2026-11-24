#!/usr/bin/env -S uv run --quiet --script
# /// script
# requires-python = ">=3.12"
# ///
"""Real test problems from saved sessions, split by time (PLAN.md §5b, step R3).

    scripts/replay.py [--cutoff 2026-10-17T00:00:00Z] [--index mined/index.db] [--only ID,..]

Cut-off: hard finds (scripts/mine.py) started before it are the memory, those started at or after it are the test
problems. The default is the first midnight (UTC) after the median hard find's start (the 11th of 21, 2026-10-16
10:41), so both sides have hard finds: 11 before, 10 after. It is frozen here; pass --cutoff to move it (mode C).
The lessons of finds before it (from stores/sessions.db) are copied into stores/sessions-pre.db, the store the real
problems run with; a test problem's own lesson is never in it.

A test problem is rebuilt from its session, not taken from "the commit before the fix": step R2 found no fix
commit whose parent holds its bug (the bug was fixed before anything was committed).
    good   a commit holding the session's fixed code: the find's fix commit, else the first commit made after the pass
           (any branch, within 3 days) whose files hold the new text of every Edit/MultiEdit/Write the session made
           between the first error and the pass (only those in the check's repo)
    bad    good with those edits undone, newest first: an Edit's new text back to its old text (only where it is there
           exactly once, or replace_all), a new file written removed, a file rewritten whole back to the text Claude
           Code recorded before it (none recorded: dropped)
It is kept only if, each in a fresh copy (git archive + the bad files; node_modules linked from the repo):
    1. at bad, the runner parts of the first failing command (ingest.runner_script) fail with the first error: the
       same set of failure lines (failures(): test files and names, tsc and eslint errors, numbers masked), or the
       same template when the output has none. Not the template alone: jest runs files in parallel, so its first line
       changes from run to run (often "● Console")
    2. at bad, the runner parts of the passing command (the hidden test) fail
    3. at good, the hidden test passes (exit 0 is trusted: 1 showed the runner runs in a copy made the same way)
Else it is dropped with its stage and why. Changes made by shell commands (sed -i, prettier --write, heredocs...)
can't be undone, so a fix made that way leaves bad = good, or a bad state without the error, and is dropped; each
problem records how many such commands its span ran.

Writes bank/real.json (gitignored: code and errors from private sessions): the cut-off, the pre-cut-off store, every
test problem with its first error word for word and its lesson id in sessions.db, kept or why not, and the counts.
"""

import argparse
import json
import os
import re
import shlex
import sqlite3
import subprocess
import sys
from collections import Counter
from datetime import datetime, timedelta, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(HERE / "memory"), str(HERE / "scripts")]
import ingest  # noqa: E402
import mem  # noqa: E402
import mine  # noqa: E402

CUTOFF = "2026-10-17T00:00:00Z"
REAL = HERE / "bank" / "real.json"
PRE = HERE / "stores" / "sessions-pre.db"
SEARCH = timedelta(days=3)  # how long after the pass to look for a commit holding the fix
TIMEOUT = 900
# Only to explain drops: shell commands that likely changed files.
SHELL_EDIT = re.compile(r"\bsed -i|\bperl -p?i|--write\b|--fix\b|\bgit (?:checkout|restore|apply|stash|reset)\b"
                        r"|cat >|(?<![\d&])>\s*[\w./$-]+\.[A-Za-z]{1,5}\b|\b(?:mv|cp|rm) \S")


FAILURE = re.compile(r"\berror TS\d+:|^FAIL(?:ED)?\s+\S|^●\s+(?!Console\b)\S|^[×✕]\s+\S|^\d+:\d+\s+error\s"
                     r"|^[A-Za-z_][\w.]*(?:Error|Exception)\b")
TIMING = re.compile(r"\s+\(?<n>\s?m?s\)?$")  # jest prints a slow file's time, vitest each test's


def failures(output: str) -> set[str]:
    """The output's failure lines, numbers masked and times dropped, as a set (order varies between runs).
    shortcut: a `| head` in the command can cut a different part of a reordered list; such a replay is dropped."""
    lines = (line.strip() for line in mem.canonical(output).splitlines())
    return {TIMING.sub("", re.sub(r"\d+(?:\.\d+)?", "<n>", line)) for line in lines if FAILURE.search(line)}


def same_error(want: str, got: str) -> str | None:
    """None if got shows the failure want shows, else what differs."""
    a, b = failures(want), failures(got)
    if not a and not b:
        return None if mem.template(want) == mem.template(got) else f"another error ({mem.template(got)[:150]})"
    gone, new = sorted(a - b), sorted(b - a)
    return None if not gone and not new else "; ".join(
        f"{label} {len(lines)}: {' | '.join(lines)[:300]}" for label, lines in (("missing", gone), ("new", new)) if lines)


def when(stamp: str) -> datetime:
    return datetime.fromisoformat(stamp)


def edits_in(find: dict) -> tuple[list[dict], int]:
    """The Edit, MultiEdit and Write calls that succeeded between the first error and the pass, in order, plus the
    number of Bash calls there that look like they changed files (SHELL_EDIT)."""
    start, end = find["span"]
    calls, edits, shell = {}, [], 0
    with open(find["path"], errors="replace") as fh:
        for n, line in enumerate(fh, 1):
            if n > end:
                break
            if n < start or ('"tool_use"' not in line and '"tool_result"' not in line):
                continue
            rec = json.loads(line)
            msg = rec.get("message")
            if rec.get("type") not in ("assistant", "user") or not isinstance(msg, dict) \
                    or not isinstance(msg.get("content"), list):
                continue
            for b in msg["content"]:
                if not isinstance(b, dict):
                    continue
                if b.get("type") == "tool_use" and b.get("name") in ("Edit", "MultiEdit", "Write"):
                    calls[b.get("id")] = b
                elif b.get("type") == "tool_use" and b.get("name") == "Bash":
                    shell += bool(SHELL_EDIT.search(str((b.get("input") or {}).get("command", ""))))
                elif b.get("type") == "tool_result" and b.get("tool_use_id") in calls:
                    call = calls.pop(b["tool_use_id"])
                    inp = call.get("input") or {}
                    if b.get("is_error"):
                        continue
                    done = rec.get("toolUseResult") if isinstance(rec.get("toolUseResult"), dict) else {}
                    if call["name"] == "Write":
                        created = done.get("type") == "create" or mine.text_of(b.get("content")).startswith("File created")
                        edits.append({"file": inp.get("file_path"), "write": inp.get("content", ""), "created": created,
                                      "before": done.get("originalFile")})
                    else:
                        parts = inp.get("edits") if call["name"] == "MultiEdit" else [inp]
                        edits.append({"file": inp.get("file_path"), "changes": [
                            (p.get("old_string", ""), p.get("new_string", ""), bool(p.get("replace_all"))) for p in parts]})
    return edits, shell


def cannot_undo(edits: list[dict]) -> str | None:
    """Why the edits can't be undone whatever the commit, or None."""
    for e in edits:
        if "write" in e and not e["created"] and e["before"] is None:
            return f"{e['rel']} was rewritten whole and its earlier text was not recorded"
        if any(new == "" for _, new, _ in e.get("changes", [])):
            return f"an edit to {e['rel']} deleted text, so where to put it back is unknown"
    return None


def undo(texts: dict[str, str | None], edits: list[dict]) -> str | None:
    """Undo the edits, newest first, on texts {relative path: text, or None for no file}, in place. Returns why it
    can't, or None."""
    for e in reversed(edits):
        rel, text = e["rel"], texts.get(e["rel"])
        if text is None:
            return f"{rel} is not there"
        if "write" in e:
            texts[rel] = None if e["created"] else e["before"]
            continue
        for old, new, every in reversed(e["changes"]):
            n = text.count(new)
            if n == 0 or (n > 1 and not every):
                return f"an edit's new text is {'not in' if n == 0 else f'{n} times in'} {rel}"
            text = text.replace(new, old) if every else text.replace(new, old, 1)
        texts[rel] = text
    return None


def git(repo: str, *args: str) -> str:
    return subprocess.run(["git", "-C", repo, *args], capture_output=True, text=True).stdout.strip()


def locate(find: dict, folder: str) -> tuple[str | None, str | None]:
    """(root, repo): the folder the session's file paths start from, and the git repo to take commits from. A removed
    worktree's commits live on in its main repo (the session's cwd), and its files are taken as under the check's folder.
    shortcut: a removed worktree is taken to be the check's folder itself; a check run in its subfolder then drops."""
    own = git(folder, "rev-parse", "--show-toplevel") if Path(folder).is_dir() else ""
    for alive in (folder, (find.get("commit") or {}).get("folder"), find["cwd"]):
        if alive and Path(alive).is_dir() and (top := git(alive, "rev-parse", "--show-toplevel")):
            return own or folder, top
    return None, None


def good_commits(repo: str, find: dict) -> list[str]:
    """The fix commit, then the commits made in the SEARCH window after the pass, oldest first."""
    shas = []
    if find.get("commit") and (sha := git(repo, "rev-parse", "-q", "--verify", f"{find['commit']['sha']}^{{commit}}")):
        shas.append(sha)
    solved = when(find["solved"])
    after = git(repo, "rev-list", "--all", "--date-order", "--reverse", f"--since={solved.isoformat()}",
                f"--until={(solved + SEARCH).isoformat()}").split()
    return shas + [s for s in after if s not in shas]


def show(repo: str, sha: str, rel: str) -> str | None:
    done = subprocess.run(["git", "-C", repo, "show", f"{sha}:{rel}"], capture_output=True)
    return done.stdout.decode(errors="replace") if done.returncode == 0 else None


def prelude(repo: str, root: str, folder: str) -> str:
    """Link node_modules from the repo (or its main worktree), then go to the check's folder."""
    main = Path(git(repo, "rev-parse", "--path-format=absolute", "--git-common-dir")).parent
    lines = [f"ln -s {shlex.quote(str(Path(src, 'node_modules')))} node_modules" for src in (repo, main)
             if Path(src, "node_modules").is_dir()][:1]
    sub = os.path.relpath(folder, root)
    if sub != "." and not sub.startswith(".."):
        lines.append(f"cd {shlex.quote(sub)} || exit 3")
    return "".join(line + "\n" for line in lines)


def run(state: dict, script: str, bad: bool) -> tuple[int | None, str]:
    """The script in a fresh copy of the good commit, with the bad files over it when `bad`. Exit 1 = it fails."""
    check = {"repo": state["repo"], "files": state["bad_files"] if bad else {}, "timeout": TIMEOUT,
             "cmd": ["python3", "-c", ingest.WRAP, state["prelude"] + script, mine.FAIL_TEXT.pattern]}
    try:
        with mem.copy_of(check, state["good"]) as tmp:
            for rel in state["bad_deleted"] if bad else []:
                Path(tmp, rel).unlink(missing_ok=True)
            return mem.run_in(check, tmp)
    except mem.NoRun as error:
        return None, str(error)


def replay_one(find: dict, lesson: str | None = None) -> dict:
    out = {"id": find["id"], "project": find["project"], "session_id": find["session_id"], "agent": find["agent"],
           "started": find["started"], "solved": find["solved"], "check": find["check"], "hard": find["hard"],
           "lesson": lesson, "first_error": {"command": find["first_error"]["command"],
                                             "output": find["first_error"]["output"]}}

    def drop(stage: str, why: str, **more) -> dict:
        return {**out, **more, "kept": False, "stage": stage, "why": why}

    first, hidden = ingest.runner_script(find["first_error"]["command"]), ingest.runner_script(find["passed"]["command"])
    if not first or not hidden:
        return drop("no runner", f"the {'first failing' if not first else 'passing'} command runs no test or build runner")
    folder = find["check"].split(" :: ")[0]
    root, repo = locate(find, folder)
    if not repo:
        return drop("repo gone", f"no repo on this Mac holds {folder}")
    edits, shell = edits_in(find)
    out["shell_edits"] = shell
    edits = [{**e, "rel": os.path.relpath(e["file"], root)} for e in edits
             if e["file"] and mine.same_tree(e["file"], root) and e["file"] != root]
    if not edits:
        return drop("no edits", f"no Edit or Write between the first error and the pass changed {root}; "
                                f"{shell} shell commands there look like they changed files")
    if why := cannot_undo(edits):
        return drop("can't undo", why)
    good, why, files = None, None, sorted({e["rel"] for e in edits})
    candidates = good_commits(repo, find)
    for sha in candidates:
        texts = {rel: show(repo, sha, rel) for rel in files}
        before = dict(texts)
        missing = undo(texts, edits)
        if not missing:
            good = sha
            break
        why = why or missing
    if not good:
        return drop("no commit holds the fix", f"none of {len(candidates)} commits after the pass holds every edit's "
                                               f"new text (first: {why or 'no commits'})")
    bad_files = mem.scrub_all({r: t for r, t in texts.items() if t is not None and t != before[r]}, Counter(),
                              mem.secret_env())
    state = {"repo": repo, "good": good, "prelude": prelude(repo, root, folder), "first_check": first,
             "hidden_test": hidden, "bad_files": bad_files,
             "bad_deleted": [r for r, t in texts.items() if t is None and before[r] is not None]}
    if not state["bad_files"] and not state["bad_deleted"]:
        return drop("no edits", "undoing the edits changes nothing")
    runs = {}
    code, text = runs["bad, first check"] = run(state, first, bad=True)
    differs = same_error(find["first_error"]["output"], text) if code == 1 else None
    if code != 1 or differs:
        what = "does not run" if code is None else "passes" if code == 0 else f"fails, but not as first seen: {differs}"
        return drop("bad state", f"at bad the first check {what}", runs=tails(runs), good=good)
    if hidden != first:
        code, text = runs["bad, hidden test"] = run(state, hidden, bad=True)
        if code != 1:
            return drop("hidden test at bad", f"at bad the hidden test {'does not run' if code is None else 'passes'}",
                        runs=tails(runs), good=good)
    code, text = runs["good, hidden test"] = run(state, hidden, bad=False)
    if code != 0:
        return drop("hidden test at good", f"at good the hidden test {'does not run' if code is None else 'fails'} "
                                           f"({mem.template(text)[:150]})", runs=tails(runs), good=good)
    return {**out, "kept": True, "stage": "kept", "why": "replays: fails at bad with the first error, passes at good",
            "replay": state, "runs": tails(runs)}


def tails(runs: dict) -> dict:
    return {k: {"exit": code, "output_tail": text[-1500:]} for k, (code, text) in runs.items()}


def pre_store(cutoff: datetime, src: Path = ingest.STORE, path: Path = PRE) -> dict:
    """The lessons of finds started before the cut-off, copied from src's events and rebuilt (as build_store.py makes
    its store files), read-only."""
    db = mem.connect(src, read_only=True)
    ids = [i for i, p in db.execute("SELECT id, provenance FROM entries ORDER BY id")
           if when(json.loads(p)["started"]) < cutoff]
    rows = db.execute(f"SELECT at, entry_id, kind, actor, body FROM events WHERE entry_id IN ({','.join('?' * len(ids))})"
                      " ORDER BY id", ids).fetchall()
    db.close()
    if path.exists():
        path.chmod(0o644)
        path.unlink()
    out = mem.connect(path, create=True)
    with mem.write(out):
        out.executemany("INSERT INTO events (at, entry_id, kind, actor, body) VALUES (?, ?, ?, ?, ?)", rows)
    mem.rebuild(out)
    out.execute("VACUUM")
    out.close()
    path.chmod(0o444)
    digest = subprocess.run(["shasum", "-a", "256", str(path)], capture_output=True, text=True).stdout.split()[0]
    return {"path": str(path), "from": str(src), "entries": ids, "sha256": digest}


def lessons(store: Path) -> dict[str, str]:
    """find id -> its entry id in the sessions store."""
    db = mem.connect(store, read_only=True)
    found = {json.loads(p).get("find"): i for i, p in db.execute("SELECT id, provenance FROM entries")}
    db.close()
    return found


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--cutoff", default=CUTOFF)
    ap.add_argument("--index", type=Path, default=ingest.INDEX)
    ap.add_argument("--store", type=Path, default=ingest.STORE)
    ap.add_argument("--only", default="", help="comma-separated find ids (the others are left out of real.json)")
    args = ap.parse_args(argv)
    cutoff = when(args.cutoff)
    hard = ingest.finds(args.index, set(filter(None, args.only.split(","))))
    tests = [f for f in hard if when(f["started"]) >= cutoff]
    own = lessons(args.store)
    problems = []
    for find in tests:
        p = replay_one(find, own.get(find["id"]))
        print(f"{p['id']}  {p['started'][:16]}  {'kept' if p['kept'] else 'dropped at ' + p['stage']}: {p['why'][:160]}",
              flush=True)
        problems.append(p)
    reasons = Counter(p["stage"] for p in problems if not p["kept"])
    report = {"made": datetime.now(timezone.utc).isoformat(timespec="seconds"), "cutoff": args.cutoff,
              "cutoff_rule": "the first midnight (UTC) after the median hard find's start; frozen in replay.py",
              "store": pre_store(cutoff, args.store),
              "counts": {"hard finds": len(hard), "before the cut-off": len(hard) - len(tests),
                         "test problems": len(tests), "kept": sum(p["kept"] for p in problems),
                         "dropped": sum(not p["kept"] for p in problems)},
              "dropped_by_stage": dict(reasons.most_common()), "problems": problems}
    REAL.parent.mkdir(parents=True, exist_ok=True)
    REAL.write_text(json.dumps(report, indent=1, ensure_ascii=False) + "\n")
    c = report["counts"]
    print(f"cut-off {args.cutoff}: {c['before the cut-off']} hard finds before it, {c['test problems']} after; kept "
          f"{c['kept']}, dropped {c['dropped']} ({', '.join(f'{k} {v}' for k, v in reasons.most_common()) or 'none'}); "
          f"store {report['store']['path']} with {len(report['store']['entries'])} lessons -> {REAL.relative_to(HERE)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
