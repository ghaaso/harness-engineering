"""The refusal class (piece 2.2b, unit ct-refusal; J4; KS 3.3, 3.4). NOTES-2.2b.md has the tests on one page and the
choices.

    j.record("check_proposed", eid, check=spec)   # an act check (hook/refuse.py's form) with its control data
    arm(j, eid, history)                          # the four tests; records check_passed (armed) or check_failed
    write_checks(j, path)                         # the hook's checks file: the armed checks only, act fields only
    history_of(repo)                              # past acts from the last first-parent commits (KS 3.3)

A check refuses an act only after all four tests pass on the very check proposed (2.1's `check_passed`):
  control_pair  every act in `fails_at` is refused and none in `passes_at` (KS 3.4: the controls flip);
  mutants       no in-line act is refused when respelled or when the forbidden text is quoted in it as a comment
                (KS 3.4: specificity shown, not assumed);
  self_match    no act of the entry's own fix is refused (`fix`, else the in-line acts), nor the commit of that fix
                whose message quotes what it forbids (KS 3.4: a probe that matches its own fix is refused);
  selectivity   it refuses at most SELECTIVITY of the past writes and commands it is given (KS 3.3).

An act is data: {"tool", "input" (repository-relative file_path or notebook_path), "cwd" (repository-relative,
optional), "files" (repository-relative path: text as it stood before the act, optional), "session" (optional:
{"files": {path: text at the session's start}, "history": [{"command", "cwd"}, ...: its Bash calls before the act]})}.
`<ROOT>` in the input, the cwd and the history stands for the repository's root (absolute paths, as a transcript
holds them). It is judged by the hook's own `fires` on a scratch folder holding its files, the session's start
committed there, so a check is tested by the code that will refuse by it.
"""
from __future__ import annotations

import json
import os
import posixpath
import re
import shlex
import subprocess
import tempfile

from hook.act import WRITE_TOOLS, edit_text
from hook.refuse import SESSION_KINDS, fires
from .journal_iface import CHECK_TESTS, canonical
from .jsonl import StoreError

SPEC = ("fails_at", "passes_at", "fix")   # the control data a proposed check carries beside its act fields
SELECTIVITY = 0.05   # KS 3.3: a handle in "more than about 5 %" of past changes is refused (an owner parameter, D10)
HISTORY = 150        # KS 3.3: "the last ~150 first-parent commits"
COMMENT = {".py": "# {}", ".sh": "# {}", ".yml": "# {}", ".yaml": "# {}", ".toml": "# {}", ".rb": "# {}",
           ".ipynb": "# {}", ".js": "// {}", ".jsx": "// {}", ".mjs": "// {}", ".ts": "// {}", ".tsx": "// {}",
           ".rs": "// {}", ".go": "// {}", ".java": "// {}", ".c": "// {}", ".md": "<!-- {} -->",
           ".html": "<!-- {} -->", ".sql": "-- {}"}   # a line comment per file kind; other kinds get no comment mutant
EMPTY_TREE = "4b825dc642cb6eb9a060e54bf8d69288fbee4904"


def act_check(check) -> dict:
    """The fields the hook reads: the check without its control data."""
    return {k: v for k, v in check.items() if k not in SPEC}


def _put(root, files):
    for p, text in files.items():
        f = os.path.join(root, p)
        os.makedirs(os.path.dirname(f), exist_ok=True)
        with open(f, "w", encoding="utf-8") as out:
            out.write(text)


def _start(root, files) -> str:
    """A repository at `root` whose one commit holds `files`: the session's start. -> its commit id."""
    _put(root, files)
    g = ["git", "-C", root, "-c", "user.name=ctree", "-c", "user.email=ctree@localhost"]
    for args in (["init", "-q"], ["add", "-A"], ["commit", "-q", "--allow-empty", "-m", "start"]):
        subprocess.run(g + args, check=True, capture_output=True)
    return _git(root, "rev-parse", "HEAD").strip()


def fired(check, entry, act) -> bool:
    """Whether the hook's `fires` refuses `act` by `check` for `entry`, on a scratch folder holding the act's files
    (and, when the check reads the session, its start committed there)."""
    with tempfile.TemporaryDirectory() as root:
        sub = lambda v: json.loads(json.dumps(v).replace("<ROOT>", root))   # noqa: E731
        session = act.get("session")
        if session is not None and check.get("kind") in SESSION_KINDS:
            session = {"start": _start(root, session.get("files") or {}), "history": sub(session.get("history"))}
        _put(root, {p: t for p, t in (act.get("files") or {}).items() if p == check.get("path")})   # fires reads no other
        ti = sub(act["input"])
        for k in ("file_path", "notebook_path"):
            if ti.get(k):
                ti[k] = posixpath.join(root, ti[k])
        return bool(fires(act_check(check), entry, act["tool"], ti, root, posixpath.join(root, sub(act.get("cwd") or "")),
                          session if check.get("kind") in SESSION_KINDS else None))


def _text_regex(check):
    """The pattern a check reads new text by: write_path's new_text_regex, or one_step's step_regex."""
    return check.get("new_text_regex") or check.get("step_regex")


def _quoted_line(check, act):
    """The line of a forbidden act a check keys on: a command, or the line of new text its regex matches."""
    if act["tool"] == "Bash":
        return " ".join((act["input"].get("command") or "").split())
    rx = _text_regex(check)
    if not rx or act["tool"] not in WRITE_TOOLS:
        return None
    text = edit_text(act["tool"], act["input"])
    m = re.search(rx, text, re.M)
    return text[text.rfind("\n", 0, m.start()) + 1:].split("\n", 1)[0] if m else None


def _with_text(act, extra):
    """The write act with `extra` appended to its new text."""
    ti, key = dict(act["input"]), {"Write": "content", "NotebookEdit": "new_source"}.get(act["tool"], "new_string")
    if act["tool"] == "MultiEdit":
        ti["edits"] = [*ti["edits"][:-1], {**ti["edits"][-1], "new_string": ti["edits"][-1]["new_string"] + extra}]
    else:
        ti[key] = (ti.get(key) or "") + extra
    return {**act, "input": ti}


def _blanks(cmd):
    """The command with every blank outside quotes doubled."""
    parts = re.split(r"""('[^']*'|"(?:\\.|[^"\\])*")""", cmd)
    return "".join(p if i % 2 else p.replace(" ", "  ") for i, p in enumerate(parts))


def _respelled(cmd):
    """The command spelled three ways the hook's reader reads the same (choice 12)."""
    return [f"LC_ALL=C {cmd}", _blanks(cmd), f"cd . && {cmd}"]


def mutants(check, act, against):
    """Semantics-keeping variants of an in-line act (KS 3.4's refactor mutants and comment injection, as acts); an act
    in a session also with its session's earlier commands respelled (NOTES-2.3c.md)."""
    hist = (act.get("session") or {}).get("history") or []
    out = [{**act, "session": {**act["session"], "history": [{**h, "command": _respelled(h.get("command") or "")[i]}
                                                             for h in hist]}} for i in range(3)] if hist else []
    if act["tool"] == "Bash":
        cmd = act["input"].get("command") or ""
        cmds = _respelled(cmd)
        if check.get("kind") == "command":
            cmds += [f"{cmd}  # {q}" for q in map(lambda x: _quoted_line(check, x), against) if q][:1]
        return out + [{**act, "input": {**act["input"], "command": c}} for c in cmds]
    path = act["input"].get("file_path") or act["input"].get("notebook_path") or ""
    form = COMMENT.get(posixpath.splitext(path)[1])
    quotes = [q for q in (_quoted_line(check, x) for x in against if x["tool"] != "Bash") if q]
    return out + ([_with_text(act, "\n" + form.format(quotes[0]))] if form and quotes and _text_regex(check) else [])


def _over(check, entry, acts):
    return [i for i, a in enumerate(acts) if fired(check, entry, a)]


def run_tests(check, entry, history) -> dict:
    """{test: (passed, why)} for J4's four tests, in CHECK_TESTS order. A test that raises fails."""
    fa, pa = list(check.get("fails_at") or ()), list(check.get("passes_at") or ())

    def control():
        if not fa or not pa:
            return False, "the control pair needs an act in fails_at and one in passes_at"
        miss = [i for i, a in enumerate(fa) if not fired(check, entry, a)]
        over = _over(check, entry, pa)
        return not miss and not over, f"fails_at {miss} not refused; passes_at {over} refused"

    def mutated():
        ms = [m for a in pa for m in mutants(check, a, fa)]
        over = [ms[i]["input"] for i in _over(check, entry, ms)]
        return not over, f"{len(ms)} mutants of the in-line acts, {len(over)} refused: {over}"

    def self_match():
        quotes = [q for q in (_quoted_line(check, a) for a in fa) if q]
        own = list(check.get("fix") or pa) + [{"tool": "Bash", "input": {"command": f"git commit -m {shlex.quote(q)}"}}
                                              for q in quotes]
        over = [own[i]["input"] for i in _over(check, entry, own)]
        return not over, f"{len(own)} acts of its own fix, {len(over)} refused: {over}"

    def selective():
        past = [a for a in history if a["tool"] in WRITE_TOOLS or a["tool"] == "Bash"]
        if not past:
            return False, "no past writes or commands to judge it by"
        n = len(_over(check, entry, past))
        return n / len(past) <= SELECTIVITY, f"refused {n} of {len(past)} past writes and commands (at most " \
                                             f"{SELECTIVITY:.0%})"

    out = {}
    for name, run in zip(CHECK_TESTS, (control, mutated, self_match, selective)):
        try:
            out[name] = run()
        except Exception as x:          # a check the hook cannot read refuses nothing: it fails the test
            out[name] = (False, f"{type(x).__name__}: {x}")
    return out


def arm(journal, eid, history) -> dict:
    """Run the four tests on the entry's proposed check; record check_passed (armed) when all pass, else check_failed
    (disarmed) with the failed tests. -> run_tests(). StoreError when the entry has no proposed check."""
    m = journal.marks(eid)
    if m.check != "proposed":
        raise StoreError(f"{eid} has no proposed check to test (its check is {m.check}); propose one first")
    got = run_tests(m.act_check, journal.get(eid), history)
    if all(ok for ok, _ in got.values()):
        journal.record("check_passed", eid, check=m.act_check, tests={t: True for t in got})
    else:
        journal.record("check_failed", eid, because="; ".join(f"{t}: {why}" for t, (ok, why) in got.items() if not ok))
    return got


def write_checks(journal, path) -> int:
    """The hook's checks file (`Config.checks`, read by hook/storefile.py): one line {"id", "act_check"} per armed
    check (2.1's checks()), act fields only; written whole, then moved into place. -> lines written."""
    lines = [canonical({"id": i, "act_check": act_check(c)}) + "\n" for i, c in sorted(journal.checks().items())]
    tmp = f"{path}.tmp-{os.getpid()}"
    with open(tmp, "w", encoding="utf-8") as f:
        f.write("".join(lines))
    os.replace(tmp, path)
    return len(lines)


def _git(repo, *args) -> str:
    return subprocess.run(["git", "-C", repo, *args], check=True, capture_output=True,
                          env={**os.environ, "GIT_OPTIONAL_LOCKS": "0"}).stdout.decode("utf-8", "replace")


def acts_of_commit(repo, sha) -> list:
    """A commit's change as the acts that would make it (KS 3.3 replays the -U0 changed lines): per changed file an
    Edit per hunk (old: its removed lines, new: its added lines) on the file as it stood before, a Write for a new
    file, an `rm` for a removed one."""
    parent = subprocess.run(["git", "-C", repo, "rev-parse", "--verify", "-q", f"{sha}^1"], capture_output=True,
                            text=True).stdout.strip() or EMPTY_TREE
    st = _git(repo, "diff", "--name-status", "-z", "--no-renames", parent, sha).split("\0")
    acts = []
    for status, path in zip(st[::2], st[1::2]):
        if status == "A":
            acts.append({"tool": "Write", "input": {"file_path": path, "content": _git(repo, "show", f"{sha}:{path}")}})
            continue
        before = {path: _git(repo, "show", f"{parent}:{path}")}
        if status == "D":
            acts.append({"tool": "Bash", "input": {"command": f"rm {shlex.quote(path)}"}, "files": before})
            continue
        hunks = []
        for line in _git(repo, "diff", "-U0", "--no-color", "--no-ext-diff", "--no-textconv", parent, sha, "--",
                         path).split("\n"):
            if line.startswith("@@"):
                hunks.append(([], []))
            elif hunks and line[:1] in "-+" and line:
                hunks[-1][line[0] == "+"].append(line[1:])
        acts += [{"tool": "Edit", "input": {"file_path": path, "old_string": "\n".join(old), "new_string": "\n".join(new)},
                  "files": before} for old, new in hunks] or [{"tool": "Write", "input": {"file_path": path,
                                                                                       "content": ""}}]  # binary
    return acts


def history_of(repo, n=HISTORY, rev="HEAD") -> list:
    """The acts of the last `n` first-parent commits at `rev`, newest first: the history selectivity is judged on."""
    return [a for sha in _git(repo, "rev-list", "--first-parent", "-n", str(n), rev).split() for a in
            acts_of_commit(repo, sha)]
