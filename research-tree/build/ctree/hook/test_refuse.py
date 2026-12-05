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
    text = reason(hit[0], Scrubber([secret]), "[ctree held: e:c-rule]")
    assert "c-rule" in text and "frozen" in text and "ask the owner first" in text and secret not in text
    assert text.endswith("[ctree held: e:c-rule]")
    assert refusal(store, {k: v for k, v in checks.items() if k != "c-rule"}, "Write",
                   {"file_path": f"{R}/kit/a.py", "content": "x"}, R, R) is None
    assert refusal(store, checks, "Read", {"file_path": f"{R}/kit/a.py"}, R, R) is None


def test_bash_writes_names_targets():
    assert bash_writes("echo a > x.txt; mv a b", "/w") == ["/w/x.txt", "/w/a", "/w/b"]
    assert bash_writes("sed -e s/a/b/ -i f.txt", "/w") == ["/w/f.txt"]
    with pytest.raises(ValueError):
        fires({"kind": "nope"}, FROZEN, "Bash", {"command": "x"}, R, R)
