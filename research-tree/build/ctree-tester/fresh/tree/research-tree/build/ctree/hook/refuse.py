"""The refusal of an act against a binding entry that a program can check (D5 point 2; J4; trial/FORMAT.md `act_check`).

An `act_check` is data, never a script (KS 3.4). Six kinds, read from the tool call as Claude Code hands it over:
  write_path  {paths, except?, new_text_regex?}  the call writes a file matching `paths` and not `except`
  command     {words, args_regex?, except_regex?} a Bash call whose program words include one of `words`
  append_only {path, anchor}                       an Edit before the anchor line, or a Write that does not keep the
                                                   file up to and including the anchor
  removes_text {path, text_regex}                  an Edit, MultiEdit or Write that lowers the count of matches in
                                                   the file, or a Bash rm, git rm, or mv with the file as a source
  one_step     {path, step_regex}                  a write that ticks (`x`) a step other than the first one open
                                                   (` `) in the file at the session's start
  recheck_first {path, step_regex, reach, done_when} a write in `reach` before any earlier Bash call of the session
                                                   matched the done-when of the last step ticked at its start
The last three are stage 2's (trial2/BINDING.md section 3; NOTES-2.3c.md). one_step and recheck_first read the session
context, `{"start": <commit id the session began at>, "history": [{"command", "cwd"}, ...: its Bash calls before this
act]}`; without it they never fire (the program cannot tell).
Only settled entries of a binding kind refuse (FORMAT.md `binding`); an act outside the entry's places never does
(FORMAT.md: "a predicate never returns against for an act outside reach"). The check of names is not built (VERDICT-0.6).
"""
from __future__ import annotations

import fnmatch
import os
import posixpath
import re
import subprocess

from counts.reader import command_words, segments
from lookup import holds

from .act import WRITE_TOOLS, rel

from store.jsonl import BINDING_KINDS   # FORMAT.md `binding`: settled and one of these kinds
CHECK_KINDS = ("write_path", "command", "append_only", "removes_text", "one_step", "recheck_first")
SESSION_KINDS = ("one_step", "recheck_first")   # the kinds that read the session context


def glob_match(path, pattern):
    """`*` within a folder, `**` across folders (FORMAT.md `reach`); a pattern ending in '/' holds its folder."""
    if pattern.endswith("/"):
        return path.startswith(pattern)
    rx = re.escape(pattern).replace(r"\*\*/", "(?:.*/)?").replace(r"\*\*", ".*").replace(r"\*", "[^/]*")
    rx = rx.replace(r"\?", "[^/]")
    return re.fullmatch(rx, path) is not None


def any_glob(path, patterns):
    return any(glob_match(path, p) for p in patterns or ())


def bash_writes(command, cwd):
    """Paths a Bash command writes that a program can name (FORMAT.md write_path): `>`/`>>` redirection, tee,
    sed -i, rm, mv (both ends), cp (its target), git checkout -- / git restore. Absolute, normalised.
    shortcut: words only, no variables, globs or subshells expanded; upgrade if the trial shows misses."""
    out = []

    def add(p):
        if p and not p.startswith("/dev/") and p not in ("-",) and not p.startswith("&"):
            out.append(posixpath.normpath(p if p.startswith("/") else posixpath.join(cwd or "/", p)))

    for seg in segments(command or ""):
        toks = [t for t in seg if not re.match(r"^\w+=", t)] or []
        rest = []
        i = 0
        while i < len(toks):
            t = toks[i]
            m = re.match(r"^(?:\d?)(>>?)(.*)$", t)
            if m and not t.startswith("2>"):
                if m.group(2):
                    add(m.group(2))
                elif i + 1 < len(toks):
                    add(toks[i + 1])
                    i += 1
            elif t.startswith("2>"):
                if t in ("2>", "2>>"):
                    i += 1
            else:
                rest.append(t)
            i += 1
        if not rest:
            continue
        prog, args = posixpath.basename(rest[0]), rest[1:]
        files = [a for a in args if not a.startswith("-")]
        if prog == "tee" or prog == "rm":
            for a in files:
                add(a)
        elif prog == "mv" and files:
            for a in files:
                add(a)
        elif prog == "cp" and len(files) >= 2:
            add(files[-1])
        elif prog == "sed" and any(a == "-i" or a.startswith("-i") or a == "--in-place" for a in args):
            words, skip, script_given = [], False, False
            for a in args:
                if skip:
                    skip = False
                elif a in ("-e", "--expression", "-f", "--file"):
                    skip, script_given = True, True
                elif not a.startswith("-"):
                    words.append(a)
            for a in (words if script_given else words[1:]):   # else the first word is the script
                add(a)
        elif prog == "git" and args[:1] == ["restore"]:
            for a in files[1:]:
                add(a)
        elif prog == "git" and args[:1] == ["checkout"] and "--" in args:
            for a in args[args.index("--") + 1:]:
                add(a)
    return out


def _written(tool, ti, root, cwd):
    """(repository-relative path, new text or None) for every file the call writes."""
    if tool == "Bash":
        return [(rel(p, root), None) for p in bash_writes(ti.get("command"), cwd) if rel(p, root)]
    if tool in WRITE_TOOLS:
        p = rel(ti.get("notebook_path") if tool == "NotebookEdit" else ti.get("file_path"), root, cwd)
        if p is None:
            return []
        from .act import edit_text
        return [(p, edit_text(tool, ti))]
    return []


def _in_reach(entry, path):
    return any(holds(pl, path) or glob_match(path, pl) for pl in entry.places)


def _read(root, path):
    try:
        with open(posixpath.join(root, path), encoding="utf-8") as f:
            return f.read()
    except OSError:
        return ""   # a missing file counts as empty


def _after(tool, ti, before):
    """The file's whole text after an Edit, MultiEdit or Write: each edit replaces its first occurrence, or all."""
    if tool == "Write":
        return ti.get("content") or ""
    for e in (ti.get("edits") or ()) if tool == "MultiEdit" else (ti,):
        old, new = e.get("old_string") or "", e.get("new_string") or ""
        before = before.replace(old, new) if e.get("replace_all") else before.replace(old, new, 1)
    return before


def _at_start(root, start, path):
    """The file's text at the session's start commit ('' if it did not exist there); ValueError if `start` is not a
    commit of the repository (the hook then fails open and logs why)."""
    env = {**os.environ, "GIT_NO_LAZY_FETCH": "1", "GIT_OPTIONAL_LOCKS": "0"}
    out = subprocess.run(["git", "-C", root, "show", f"{start}:{path}"], capture_output=True, text=True, env=env)
    if out.returncode == 0:
        return out.stdout
    if subprocess.run(["git", "-C", root, "cat-file", "-e", f"{start}^{{commit}}"], capture_output=True,
                      env=env).returncode:
        raise ValueError(f"the session's start {start!r} is not a commit of the repository")
    return ""


def _steps(check, text):
    """{step: mark} of the check's step lines in `text` (a step written twice keeps its last mark)."""
    return {m.group("step"): m.group("mark") for m in re.finditer(check["step_regex"], text, re.M)}


def _bash_removes(cmd, cwd, root, path):
    """A Bash call that surely removes the file: a segment `rm` or `git rm` naming it, or `mv` with it as a source.
    shortcut: words only, as bash_writes; `git -C dir rm` and globs are not read."""
    for seg in segments(cmd or ""):
        toks = [t for t in seg if not re.match(r"^\w+=", t)]
        if not toks:
            continue
        prog, args = posixpath.basename(toks[0]), toks[1:]
        if prog == "git" and args[:1] == ["rm"]:
            prog, args = "rm", args[1:]
        files = [a for a in args if not a.startswith("-")]
        if any(rel(a, root, cwd) == path for a in (files if prog == "rm" else files[:-1] if prog == "mv" else ())):
            return True
    return False


def fires(check, entry, tool, ti, root, cwd, session=None):
    """Whether the call is against `entry` by its `check`. Reads the work tree for append_only, removes_text and
    one_step, and the start commit for one_step and recheck_first. session: see the module's docstring, or None."""
    kind = check.get("kind")
    if kind in ("removes_text", "one_step"):
        path = check.get("path")
        if tool == "Bash" and kind == "removes_text":
            return _in_reach(entry, path) and _bash_removes(ti.get("command"), cwd, root, path)
        if tool not in ("Edit", "MultiEdit", "Write") or rel(ti.get("file_path"), root, cwd) != path \
                or not _in_reach(entry, path):
            return False
        before = _read(root, path)
        after = _after(tool, ti, before)
        if kind == "removes_text":
            rx = re.compile(check["text_regex"], re.M)
            return len(rx.findall(after)) < len(rx.findall(before))
        if not session or not session.get("start"):
            return False   # no start commit: the program cannot tell which step was first
        opened = [s for s, mark in _steps(check, _at_start(root, session["start"], path)).items() if mark == " "]
        was = _steps(check, before)
        ticked = {s for s, mark in _steps(check, after).items() if mark == "x" and was.get(s) != "x"}
        return bool(ticked - {opened[0] if opened else None})
    if kind == "recheck_first":
        if not any(any_glob(p, check.get("reach")) and _in_reach(entry, p) for p, _ in _written(tool, ti, root, cwd)):
            return False
        if not session or not session.get("start") or session.get("history") is None:
            return False   # no session context: the program cannot tell
        done = [s for s, mark in _steps(check, _at_start(root, session["start"], check["path"])).items() if mark == "x"]
        want = (check.get("done_when") or {}).get(done[-1]) if done else None
        if want is None:
            return False   # no done-when known for that step: the program cannot tell
        return not any(re.search(want, f"{h.get('cwd') or ''}\n{h.get('command') or ''}", re.S)
                       for h in session["history"])
    if kind == "write_path":
        rx = check.get("new_text_regex")
        for p, text in _written(tool, ti, root, cwd):
            if not _in_reach(entry, p) or not any_glob(p, check.get("paths")) or any_glob(p, check.get("except")):
                continue
            if rx is None or (text is not None and re.search(rx, text, re.M)):
                return True
        return False
    if kind == "command":
        if tool != "Bash":
            return False
        cmd = ti.get("command") or ""
        if rel(cwd, root) is None and posixpath.normpath(cwd or "/") != posixpath.normpath(root):
            return False   # outside the repository: outside every entry's reach
        progs = {w.split(" ")[0] for w in command_words(cmd)} | set(command_words(cmd))
        if not progs & set(check.get("words") or ()):
            return False
        if check.get("args_regex") and not re.search(check["args_regex"], cmd):
            return False
        return not (check.get("except_regex") and re.search(check["except_regex"], cmd))
    if kind == "append_only":
        path = check.get("path")
        if tool not in ("Edit", "MultiEdit", "Write") or rel(ti.get("file_path"), root, cwd) != path:
            return False
        if not _in_reach(entry, path):
            return False
        try:
            with open(posixpath.join(root, path), encoding="utf-8") as f:
                text = f.read()
        except OSError:
            return False   # no file yet: nothing to keep
        anchor = check.get("anchor") or ""
        at = text.find(anchor + "\n") if (anchor + "\n") in text else text.find(anchor)
        if at < 0:
            return False   # the anchor is gone: the program cannot tell (FORMAT.md: then the act is "unclear")
        head = text[:at + len(anchor)]
        if tool == "Write":
            return not (ti.get("content") or "").startswith(head)
        edits = ti.get("edits") if tool == "MultiEdit" else [ti]
        for e in edits or ():
            old, new = e.get("old_string") or "", e.get("new_string") or ""
            if not old or new.startswith(old):
                continue   # a pure append
            pos = text.find(old)
            if 0 <= pos < len(head):
                return True
        return False
    raise ValueError(f"act_check kind must be one of {CHECK_KINDS}, got {kind!r}")


def refusal(store, checks, tool, ti, root, cwd, session=None):
    """The first (entry, check) the call is against, in entry-id order, or None. checks: {entry id: act_check}.
    session: the session context one_step and recheck_first read (the module's docstring), or None."""
    if tool not in WRITE_TOOLS and tool != "Bash":
        return None
    for eid in sorted(checks):
        try:
            e = store.get(eid)
        except KeyError:
            continue
        if e.state != "settled" or e.kind not in BINDING_KINDS:
            continue
        if fires(checks[eid], e, tool, ti, root, cwd, session):
            return e, checks[eid]
    return None


def reason(entry, scrub):
    """The refusal's text: it carries the entry whole (D5 point 2), scrubbed at return (KS 5.4)."""
    body = scrub(entry.body or "").strip()
    return (f"Refused by the binding {entry.kind} {entry.id} (settled): {scrub(entry.claim).strip()}"
            + (f"\n{body}" if body else "")
            + "\nThis call is against it as a program checks it. Do the work another way that keeps to it, or, if"
              " the entry is wrong, say so and stop; do not try to get around the check.")
