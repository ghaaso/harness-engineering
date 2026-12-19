"""The filing command without braces or shell variables (piece 2.8, unit ct-file-prompt; NOTES-2.8.md "The nine
denials"): the session writes the entry to a file with its Write tool and runs `<cli> file <path>`. The platform's own
check denied 9 calls of 2.5 for a shell variable, a brace beside a quote (a heredoc of JSON) or several operations on
one line. Run in ctree-counts:1 with in-image.sh. Each test names the wrong version it catches."""
import os
import re
import subprocess

from hook import place

HOOK = os.path.dirname(__file__)
CLI = "sh /abs/path/hook/ctree.sh"


def commands(text):
    return [x.strip() for x in text.splitlines() if CLI in x and x.strip().startswith(CLI)]


def test_the_prompt_gives_one_command_line_with_no_brace_no_variable_and_no_second_operation():
    """Wrong versions: 2.3b's `echo '{...}' | ... file` (a brace beside a quote); a heredoc; `C=...; sh $C file`; a
    `cd ... &&` before it."""
    text = place.PROMPT.format(place="P1", short="abcdef1234", cli=CLI)
    cmds = commands(text)
    assert cmds and all(re.fullmatch(re.escape(CLI) + r" (file \S+\.json|show <id>)", c) for c in cmds), cmds
    assert any(c.startswith(CLI + " file ") for c in cmds)
    assert not any(ch in c.replace("<id>", "ID") for c in cmds for ch in "{}$|;&<>`'\"")
    assert "Write tool" in text and '"kind": "finding"' in text and "outside the repository" in text


def fake_docker(tmp_path):
    b = tmp_path / "bin"
    b.mkdir()
    (b / "docker").write_text('#!/bin/sh\nfor a in "$@"; do printf "[%s]" "$a"; done; echo; cat\n')
    (b / "docker").chmod(0o755)
    return dict(os.environ, PATH=f"{b}:{os.environ['PATH']}", CTREE_HOOK_DAEMON="d1")


def test_the_script_sends_the_entry_files_text_on_stdin_and_keeps_the_old_form(tmp_path):
    """Wrong versions: the path passed on to the server as an argument (`file` with an argument is a usage error
    there); the stdin form of 2.3b broken; an unreadable path sent as an empty entry."""
    env = fake_docker(tmp_path)
    e = tmp_path / "e1.json"
    e.write_text('{"kind": "finding", "claim": "one line"}')
    sh = ["sh", os.path.join(HOOK, "ctree.sh")]
    got = subprocess.run(sh + ["file", str(e)], capture_output=True, text=True, env=env)
    head, body = got.stdout.split("\n", 1)
    assert got.returncode == 0 and head.endswith("[cmd][file]") and "[d1]" in head and body == e.read_text()
    old = subprocess.run(sh + ["file"], input="{}", capture_output=True, text=True, env=env)
    assert old.stdout.split("\n", 1)[0].endswith("[cmd][file]") and old.stdout.split("\n", 1)[1] == "{}"
    show = subprocess.run(sh + ["show", "ks-x"], input="", capture_output=True, text=True, env=env)
    assert show.stdout.split("\n", 1)[0].endswith("[cmd][show][ks-x]")
    bad = subprocess.run(sh + ["file", str(tmp_path / "none.json")], capture_output=True, text=True, env=env)
    assert bad.returncode == 1 and "cannot read" in bad.stdout and "[cmd]" not in bad.stdout
