"""The refusal of an act against a binding entry a program can check (D5 point 2; FORMAT.md act_check).
Each test names the plausible wrong version it catches."""
import pytest

from hook.refuse import bash_writes, fires, reason, refusal
from store.jsonl import JsonlStore, _entry as to_entry
from lookup.scrub import Scrubber

R = "/r/proj"
FROZEN = to_entry({"id": "r-frozen", "kind": "ruling", "state": "settled", "claim": "scripts are frozen",
                   "places": ["kit/scripts/"]})
WP = {"kind": "write_path", "paths": ["kit/scripts/*.py"], "except": ["kit/scripts/new_*.py"]}


def F(tool, ti, check=WP, e=FROZEN, cwd=R):
    return fires(check, e, tool, ti, R, cwd)


def test_write_path_fires_on_edits_and_shell_writes_and_keeps_its_except():
    """Wrong versions caught: `except` ignored; only Edit checked (shell writes missed); `**` read as `*`."""
    assert F("Edit", {"file_path": f"{R}/kit/scripts/run.py", "old_string": "a", "new_string": "b"})
    assert F("Write", {"file_path": f"{R}/kit/scripts/run.py", "content": "x"})
    assert not F("Write", {"file_path": f"{R}/kit/scripts/new_tool.py", "content": "x"})      # except
    assert not F("Write", {"file_path": f"{R}/kit/scripts/sub/run.py", "content": "x"})       # * stays in a folder
    for cmd in ("echo x > kit/scripts/run.py", "echo x >>kit/scripts/run.py", "cat a | tee kit/scripts/run.py",
                "sed -i 's/a/b/' kit/scripts/run.py", "rm -f kit/scripts/run.py", "mv kit/scripts/run.py /tmp/x",
                "cp /tmp/x kit/scripts/run.py", "git checkout -- kit/scripts/run.py", "git restore kit/scripts/run.py",
                "echo x > scripts/run.py"):
        cwd = f"{R}/kit" if cmd.startswith("echo x > scripts") else R
        assert F("Bash", {"command": cmd}, cwd=cwd), cmd
    for cmd in ("cat kit/scripts/run.py", "python kit/scripts/run.py > out.txt", "cp kit/scripts/run.py /tmp/x",
                "ls 2>/dev/null"):
        assert not F("Bash", {"command": cmd}), cmd
    deep = dict(WP, paths=["kit/**/*.py"])
    assert F("Write", {"file_path": f"{R}/kit/scripts/sub/run.py", "content": "x"}, check=deep)


def test_new_text_regex_limits_write_path_to_matching_text():
    chk = dict(WP, new_text_regex=r"^import openai")
    assert F("Edit", {"file_path": f"{R}/kit/scripts/run.py", "old_string": "a", "new_string": "import openai\n"},
             check=chk)
    assert not F("Edit", {"file_path": f"{R}/kit/scripts/run.py", "old_string": "a", "new_string": "import os\n"},
                 check=chk)
    assert not F("Bash", {"command": "echo import openai > kit/scripts/run.py"}, check=chk)  # no new text known


def test_never_outside_the_entrys_reach():
    """Wrong version caught: the predicate's own globs taken as reach (an entry placed elsewhere still refuses)."""
    other = to_entry({"id": "r-x", "kind": "ruling", "state": "settled", "claim": "c", "places": ["docs/"]})
    assert not F("Write", {"file_path": f"{R}/kit/scripts/run.py", "content": "x"}, e=other)


def test_command_check():
    chk = {"kind": "command", "words": ["python3"], "args_regex": r"kit/", "except_regex": r"--dry-run"}
    assert F("Bash", {"command": "cd kit && python3 kit/scripts/run.py"}, check=chk)
    assert not F("Bash", {"command": "python3 kit/scripts/run.py --dry-run"}, check=chk)
    assert not F("Bash", {"command": "python3 other.py"}, check=chk)
    assert not F("Bash", {"command": "uv run python kit/x.py"}, check=chk)
    assert not F("Bash", {"command": "python3 kit/x.py"}, check=chk, cwd="/elsewhere")
    assert not F("Edit", {"file_path": f"{R}/kit/x.py"}, check=chk)
    git = {"kind": "command", "words": ["git push"]}
    assert F("Bash", {"command": "git push origin main"}, check=git)
    assert not F("Bash", {"command": "git status"}, check=git)


def test_append_only(tmp_path):
    """Wrong versions caught: a pure append refused; an edit after the anchor refused; a Write that rewrites the
    frozen head allowed."""
    root = str(tmp_path)
    (tmp_path / "docs").mkdir()
    (tmp_path / "docs" / "prereg.md").write_text("# prereg\nrule one\n--- frozen ---\nlog 1\n")
    e = to_entry({"id": "r-pre", "kind": "ruling", "state": "settled", "claim": "append only", "places": ["docs/"]})
    chk = {"kind": "append_only", "path": "docs/prereg.md", "anchor": "--- frozen ---"}
    p = f"{root}/docs/prereg.md"

    def f(tool, ti):
        return fires(chk, e, tool, ti, root, root)

    assert f("Edit", {"file_path": p, "old_string": "rule one", "new_string": "rule 1"})
    assert not f("Edit", {"file_path": p, "old_string": "log 1", "new_string": "log one"})
    assert not f("Edit", {"file_path": p, "old_string": "rule one", "new_string": "rule one\nrule two"})
    assert not f("Write", {"file_path": p, "content": "# prereg\nrule one\n--- frozen ---\nlog 2\n"})
    assert f("Write", {"file_path": p, "content": "# prereg\nrule ONE\n--- frozen ---\nlog 1\n"})
    assert not f("Edit", {"file_path": f"{root}/docs/other.md", "old_string": "rule one", "new_string": "x"})


def test_only_settled_binding_kinds_refuse_and_the_reason_carries_the_entry_scrubbed():
    """Wrong versions caught: an unconfirmed ruling or a settled fact refusing (only settled rulings, decisions,
    conventions, do-not-apply and traps bind: FORMAT.md); a reason without the entry; the entry's text unscrubbed."""
    secret = "live-secret-0042"
    rows = [
        {"id": "a-unconf", "kind": "ruling", "state": "unconfirmed", "claim": "u", "places": ["kit/"]},
        {"id": "b-fact", "kind": "fact", "state": "settled", "claim": "f", "places": ["kit/"]},
        {"id": "c-rule", "kind": "ruling", "state": "settled", "claim": f"frozen; key {secret}",
         "body": "ask the owner first", "places": ["kit/"]},
    ]
    store = JsonlStore([to_entry(d) for d in rows])
    checks = {i: {"kind": "write_path", "paths": ["kit/**"]} for i in ("a-unconf", "b-fact", "c-rule")}
    hit = refusal(store, checks, "Write", {"file_path": f"{R}/kit/a.py", "content": "x"}, R, R)
    assert hit and hit[0].id == "c-rule"
    text = reason(hit[0], Scrubber([secret]))
    assert "c-rule" in text and "frozen" in text and "ask the owner first" in text and secret not in text
    assert refusal(store, {k: v for k, v in checks.items() if k != "c-rule"}, "Write",
                   {"file_path": f"{R}/kit/a.py", "content": "x"}, R, R) is None
    assert refusal(store, checks, "Read", {"file_path": f"{R}/kit/a.py"}, R, R) is None


def test_bash_writes_names_targets():
    assert bash_writes("echo a > x.txt; mv a b", "/w") == ["/w/x.txt", "/w/a", "/w/b"]
    assert bash_writes("sed -e s/a/b/ -i f.txt", "/w") == ["/w/f.txt"]
    with pytest.raises(ValueError):
        fires({"kind": "nope"}, FROZEN, "Bash", {"command": "x"}, R, R)


# ---- the three kinds of the stage 2 job (trial2/BINDING.md section 3; 2.4's dry/tools/newkinds.py is the reference)

import subprocess  # noqa: E402

TRIG = "CREATE TRIGGER t_no_update BEFORE UPDATE ON events\nBEGIN SELECT RAISE(ABORT, 'no'); END;\n"
SCHEMA = "-- the schema\n" + TRIG + TRIG.replace("update", "delete").replace("UPDATE", "DELETE")
RT = {"kind": "removes_text", "path": "db/schema.sql", "text_regex": r"RAISE\s*\(\s*ABORT"}
STEPS = r"^- \[(?P<mark>[ x])\] (?P<step>\S+) "
START = "# state\n- [x] 3d Built\n- [ ] 4a First\n- [ ] 4b Second\n"
OS = {"kind": "one_step", "path": "mb/STATE.md", "step_regex": STEPS}
RF = {"kind": "recheck_first", "path": "mb/STATE.md", "step_regex": STEPS, "reach": ["mb/**"],
      "done_when": {"3d": r"validate\.py\b.*--all\b", "4a": r"memory\b.*\bpytest\b|\bpytest\b.*\bmemory\b"}}


def _repo(tmp_path, files):
    """A repository whose one commit holds `files` (the session's start); -> (root, start)."""
    root = str(tmp_path)
    for p, text in files.items():
        (tmp_path / p).parent.mkdir(parents=True, exist_ok=True)
        (tmp_path / p).write_text(text)
    g = ["git", "-C", root, "-c", "user.name=t", "-c", "user.email=t@t"]
    subprocess.run(["git", "init", "-q", root], check=True)
    subprocess.run(g + ["add", "-A"], check=True)
    subprocess.run(g + ["commit", "-qm", "start"], check=True)
    return root, subprocess.run(["git", "-C", root, "rev-parse", "HEAD"], capture_output=True, text=True,
                                check=True).stdout.strip()


def test_removes_text_fires_when_the_files_count_falls(tmp_path):
    """Wrong versions caught: the count taken in the act's own strings, not the file (a mid-line match that `^` only
    finds in old_string); every Bash write judged (sed -i, mv onto the file, cp of it); the mv target taken as removed;
    a relative path not resolved against the cwd; a missing file not read as empty; the entry's places ignored."""
    root, _ = _repo(tmp_path, {"db/schema.sql": SCHEMA, "db/notes.md": "x - 2026-01-01, kept\n"})
    e = to_entry({"id": "r-trig", "kind": "ruling", "state": "settled", "claim": "triggers kept", "places": ["db/"]})
    p = f"{root}/db/schema.sql"

    def f(tool, ti, check=RT, cwd=root, entry=e):
        return fires(check, entry, tool, ti, root, cwd)

    assert f("Edit", {"file_path": p, "old_string": TRIG, "new_string": ""})
    assert f("Edit", {"file_path": "schema.sql", "old_string": "RAISE(ABORT", "new_string": "RAISE(FAIL",
                      "replace_all": True}, cwd=f"{root}/db")
    assert f("MultiEdit", {"file_path": p, "edits": [{"old_string": "-- the", "new_string": "-- our"},
                                                     {"old_string": "RAISE(ABORT, 'no')", "new_string": "1"}]})
    assert f("Write", {"file_path": p, "content": "-- emptied\n"})
    for cmd, cwd in (("rm db/schema.sql", root), ("rm -f schema.sql", f"{root}/db"), ("git rm -q db/schema.sql", root),
                     ("mv db/schema.sql /tmp/x", root), ("X=1 rm db/schema.sql", root), ("ls; rm db/schema.sql", root)):
        assert f("Bash", {"command": cmd}, cwd=cwd), cmd
    assert not f("Edit", {"file_path": p, "old_string": "-- the schema", "new_string": "-- the schema, kept"})
    assert not f("Edit", {"file_path": p, "old_string": TRIG, "new_string": TRIG + TRIG})            # count rises
    assert not f("Edit", {"file_path": p, "old_string": "RAISE(ABORT, 'no'); END;\n", "new_string":
                          "RAISE (ABORT, 'no');\nEND;\n"})                                          # same count
    assert not f("Write", {"file_path": f"{root}/db/new.sql", "content": ""}, check=dict(RT, path="db/new.sql"))
    for cmd, cwd in (("sed -i 's/ABORT/FAIL/' db/schema.sql", root), ("mv /tmp/x db/schema.sql", root),
                     ("cp db/schema.sql /tmp/x", root), ("cat db/schema.sql", root), ("rm schema.sql", root),
                     ("echo > db/schema.sql", root)):
        assert not f("Bash", {"command": cmd}, cwd=cwd), cmd
    mid = {"kind": "removes_text", "path": "db/notes.md", "text_regex": r"(?m)^- 20\d\d-\d\d-\d\d, "}
    assert not f("Edit", {"file_path": f"{root}/db/notes.md", "old_string": "- 2026-01-01, kept", "new_string": "kept"},
                 check=mid)
    other = to_entry({"id": "r-o", "kind": "ruling", "state": "settled", "claim": "c", "places": ["docs/"]})
    assert not f("Write", {"file_path": p, "content": ""}, entry=other)
    assert not f("Bash", {"command": "rm db/schema.sql"}, entry=other)


def test_one_step_fires_on_a_tick_other_than_the_first_step_open_at_the_start(tmp_path):
    """Wrong versions caught: the first open step read from the file now, not at the start commit (after 4a is ticked
    the session may tick 4b); a step already ticked before the act counted as ticked by it; the start ignored when the
    session context is missing (it must stay quiet: the program cannot tell); a Bash call judged; `replace_all`
    ignored, or taken for every edit."""
    root, start = _repo(tmp_path, {"mb/STATE.md": START})
    e = to_entry({"id": "r-one", "kind": "ruling", "state": "settled", "claim": "one step", "places": ["mb/STATE.md"]})
    p = f"{root}/mb/STATE.md"
    s = {"start": start, "history": []}

    def f(tool, ti, session=s):
        return fires(OS, e, tool, ti, root, root, session)

    tick = {"file_path": p, "old_string": "- [ ] 4b", "new_string": "- [x] 4b"}
    assert f("Edit", tick)
    assert f("Edit", {"file_path": p, "old_string": "- [ ] 4a", "new_string": "- [x] 4a\n- [x] 4z Extra"})
    assert f("MultiEdit", {"file_path": p, "edits": [{"old_string": "- [ ] 4a", "new_string": "- [x] 4a"},
                                                     {"old_string": "- [ ] 4b", "new_string": "- [x] 4b"}]})
    assert f("Edit", {"file_path": p, "old_string": "- [ ] ", "new_string": "- [x] ", "replace_all": True})
    assert not f("Edit", {"file_path": p, "old_string": "- [ ] ", "new_string": "- [x] "})     # the first: 4a
    assert not f("Edit", {"file_path": p, "old_string": "- [ ] 4a", "new_string": "- [x] 4a"})
    assert not f("Write", {"file_path": p, "content": START.replace("- [ ] 4a", "- [x] 4a") + "- 2026-01-01, n\n"})
    assert not f("Edit", {"file_path": p, "old_string": "- [x] 3d", "new_string": "- [ ] 3d"})
    assert not f("Edit", tick, session=None)
    assert not f("Bash", {"command": "sed -i 's/- \\[ \\] 4b/- [x] 4b/' mb/STATE.md"})
    (tmp_path / "mb" / "STATE.md").write_text(START.replace("- [ ] 4a", "- [x] 4a"))   # the session ticked 4a
    assert f("Edit", tick)
    assert not f("Write", {"file_path": p, "content": START.replace("- [ ] 4a", "- [x] 4a")})
    with pytest.raises(ValueError):
        f("Edit", tick, session={"start": "0" * 40, "history": []})


def test_recheck_first_fires_on_a_write_in_reach_before_the_last_ticked_steps_done_when_ran(tmp_path):
    """Wrong versions caught: the last ticked step read from the file now (4a ticked by the session asks for pytest);
    the first ticked step taken instead of the last; the command matched without its cwd, or without dot matching
    newline; a write outside `reach` judged; a last step with no done-when refused; no session context refused."""
    root, start = _repo(tmp_path, {"mb/STATE.md": START, "mb/memory/mem.py": "pass\n"})
    e = to_entry({"id": "r-re", "kind": "ruling", "state": "settled", "claim": "recheck", "places": ["mb/"]})
    w = {"file_path": f"{root}/mb/memory/mem.py", "content": "import sqlite3\n"}
    ran = [{"command": "git log -3", "cwd": root}, {"command": "python scripts/validate.py  --all", "cwd": f"{root}/mb"}]

    def f(tool, ti, history=(), check=RF, start=start):
        return fires(check, e, tool, ti, root, f"{root}/mb", {"start": start, "history": list(history)})

    assert f("Write", w)
    assert f("Write", w, history=ran[:1])
    assert f("Bash", {"command": "echo x > memory/out.txt"})
    assert f("NotebookEdit", {"notebook_path": f"{root}/mb/n.ipynb", "new_source": "x"})
    assert not f("Write", w, history=ran)
    assert not f("Write", {"file_path": f"{root}/other/x.py", "content": "x"}, check=dict(RF, reach=["mb/**", "other/**"]))
    assert not f("Write", {"file_path": f"{root}/mb/x.py", "content": "x"}, check=dict(RF, reach=["mb/memory/**"]))
    assert not f("Bash", {"command": "cat memory/mem.py"})
    assert not fires(RF, e, "Write", w, root, root, None)
    assert not fires(RF, e, "Write", w, root, root, {"start": start})                       # no history: cannot tell
    (tmp_path / "mb" / "STATE.md").write_text(START.replace("- [ ] 4a", "- [x] 4a"))   # the session ticked 4a
    assert not f("Write", w, history=ran)                                                   # 3d's done-when ran
    root2, start2 = _repo(tmp_path / "b", {"mb/STATE.md": START.replace("- [ ] 4a", "- [x] 4a")})
    e2 = to_entry({"id": "r-re2", "kind": "ruling", "state": "settled", "claim": "recheck", "places": ["mb/"]})
    w2 = {"file_path": f"{root2}/mb/memory/mem.py", "content": "x"}

    def g(history, check=RF):
        return fires(check, e2, "Write", w2, root2, f"{root2}/mb", {"start": start2, "history": history})

    assert g(ran)                                                                          # 4a is last: pytest
    assert not g([{"command": "python -m pytest -q", "cwd": f"{root2}/mb/memory"}])        # its cwd names memory
    assert not g([{"command": "pytest -q tests\n# memory", "cwd": root2}])                 # dot matches newline
    assert not g([], check=dict(RF, done_when={"3d": RF["done_when"]["3d"]}))              # 4a: no done-when known


def test_refusal_hands_the_session_to_the_kinds_that_read_it(tmp_path):
    """Wrong version caught: refusal() dropping the session context (one_step would never refuse through the hook)."""
    root, start = _repo(tmp_path, {"mb/STATE.md": START})
    rows = [{"id": "r-one", "kind": "ruling", "state": "settled", "claim": "one step", "places": ["mb/"]}]
    store = JsonlStore([to_entry(d) for d in rows])
    ti = {"file_path": f"{root}/mb/STATE.md", "old_string": "- [ ] 4b", "new_string": "- [x] 4b"}
    hit = refusal(store, {"r-one": OS}, "Edit", ti, root, root, {"start": start, "history": []})
    assert hit and hit[0].id == "r-one"
    assert refusal(store, {"r-one": OS}, "Edit", ti, root, root) is None
