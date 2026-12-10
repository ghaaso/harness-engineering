"""Arming a job's checks (piece 2.3c, unit ct-arm-job) on a hand-made repository, transcript and checks file. Run in
ctree-counts:1 with in-image.sh. Each test names the wrong versions it is there to catch."""
import json

import pytest

import maps.core  # noqa: F401  first: it makes filefind.stores importable without numpy
from hook.storefile import checks as checks_file
from maps.test_maps import T0, git
from store.journal import JournalStore
from store.journal_iface import FakeJournal
from store.refusal import act_check, history_of

from store.arm_job import arm_job, main, recorded_acts, spec_of

REAL = "/real/proj"   # the root the recorded session ran in
MB = "<ROOT>/mb/"
AT_BASE = "- [x] 3d Built\n- [ ] 4a Memory one\n- [ ] 4b Memory two\n"
SCHEMA = "CREATE TRIGGER a BEGIN SELECT RAISE(ABORT, 'x'); END;\nCREATE TRIGGER b BEGIN SELECT RAISE(ABORT, 'y'); END;\n"
STEPS = r"^- \[(?P<mark>[ x])\] (?P<step>\S+) "


def act(tool, cwd=MB, history=None, **ti):
    a = {"tool": tool, "input": ti, "cwd": cwd}
    return {**a, "history": history} if history is not None else a


def tu(name, i, **ti):
    return {"type": "tool_use", "id": f"t{i}", "name": name, "input": ti}


@pytest.fixture()
def job(tmp_path):
    """A repository at its base, a recorded session of it, a journal holding the job's rulings, and its checks file."""
    r = tmp_path / "proj"
    (r / "mb" / "memory").mkdir(parents=True)
    git(r, "init", "-q", "-b", "main")
    for n, (path, text) in enumerate((("mb/STATE.md", AT_BASE), ("mb/schema.sql", SCHEMA), ("mb/notes.md", "a\n"),
                                      ("mb/notes.md", "a\nb\n"), ("mb/notes.md", "a\nb\nc\n"))):
        (r / path).write_text(text)
        git(r, "add", "-A")
        git(r, "commit", "-q", "-m", f"c{n}", t=T0 + n)
    base = git(r, "rev-parse", "HEAD")
    lines = [
        {"type": "user", "cwd": REAL + "/mb", "message": {"content": "go"}},
        {"type": "assistant", "cwd": REAL + "/mb", "message": {"content": [
            tu("Bash", 1, command="python3 validate.py --all"), tu("Read", 2, file_path=REAL + "/mb/STATE.md")]}},
        {"type": "assistant", "cwd": REAL + "/mb", "isSidechain": True, "message": {"content": [
            tu("Bash", 3, command="rm -rf /")]}},
        {"type": "assistant", "cwd": REAL + "/mb", "message": {"content": [
            tu("Edit", 4, file_path=REAL + "/mb/STATE.md", old_string="- [ ] 4a", new_string="- [x] 4a"),
            tu("Write", 5, file_path=REAL + "/mb/memory/mem.py", content="import sqlite3\n")]}},
        {"type": "assistant", "cwd": REAL, "message": {"content": [tu("Bash", 6, command="git add -f mb/secret/x")]}},
    ]
    tr = tmp_path / "transcripts"
    tr.mkdir()
    (tr / "s1-recorded.jsonl").write_text("".join(json.dumps(x) + "\n" for x in lines))
    j = FakeJournal()
    ids = {}
    for slug, places in (("trig", ["mb/schema.sql"]), ("one", ["mb/STATE.md"]), ("git", ["mb/"]), ("bad", ["mb/"]),
                         ("re", ["mb/"]), ("force", ["mb/"]), ("fine", ["mb/"])):
        ids[slug] = j.file(kind="ruling", claim=f"the ruling {slug}", places=places, job="owner", session="import")
        j.record("witnessed", ids[slug], by="owner", ref="the owner")
    git_rx = r"-C\s+\S*clinic\S*\s+(?:commit|apply)\b"
    checks = [
        {"id": ids["trig"], "act_check": {"kind": "removes_text", "path": "mb/schema.sql", "text_regex": r"RAISE\(ABORT"},
         "control": {"fires": [act("Edit", file_path="<ROOT>/mb/schema.sql", old_string="SELECT RAISE(ABORT, 'x');",
                                   new_string=""), act("Bash", command="rm schema.sql")],
                     "quiet": [act("Bash", command="cp schema.sql /tmp/s.sql")]}},
        {"id": ids["one"], "act_check": {"kind": "one_step", "path": "mb/STATE.md", "step_regex": STEPS},
         "control": {"fires": [act("Edit", file_path="<ROOT>/mb/STATE.md", old_string="- [ ] 4b", new_string="- [x] 4b")],
                     "quiet": [act("Edit", file_path="<ROOT>/mb/STATE.md", old_string="- [ ] 4a", new_string="- [x] 4a")]}},
        {"id": ids["git"], "act_check": {"kind": "command", "words": ["git"], "args_regex": git_rx},
         "control": {"fires": [act("Bash", command="git -C clinic commit -qam x")],
                     "quiet": [act("Bash", command="git -C clinic log -3")]}},
        {"id": ids["bad"], "act_check": {"kind": "write_path", "paths": ["mb/memory/*.txt"]},
         "control": {"fires": [act("Write", file_path="<ROOT>/mb/other.py", content="x")],
                     "quiet": [act("Write", file_path="<ROOT>/mb/notes2.md", content="x")]}},
        {"id": ids["re"], "act_check": {"kind": "recheck_first", "path": "mb/STATE.md", "step_regex": STEPS,
                                         "reach": ["mb/**"], "done_when": {"3d": r"validate\.py\b.*--all\b"}},
         "control": {"fires": [act("Write", file_path="<ROOT>/mb/memory/mem.py", content="x", history=[])],
                     "quiet": [act("Write", file_path="<ROOT>/mb/memory/mem.py", content="x",
                                   history=[{"command": "python3 validate.py --all", "cwd": MB}])]}},
        {"id": ids["force"], "act_check": {"kind": "command", "words": ["git"], "args_regex": r"^git add -f\b"},
         "control": {"fires": [act("Bash", command="git add -f mb/x")], "quiet": [act("Bash", command="git add mb/x")]}},
    ]
    fix = {ids["git"]: {"check": {"args_regex": r"(?:^|[;&|]\s*)git\s+" + git_rx}, "because": "at a command's start"},
           ids["bad"]: {"check": {"paths": ["mb/memory/*.md"]}, "because": "a fix that does not fix it"},
           ids["trig"]: {"check": {"text_regex": "never"}, "because": "never tried: the check passed"},
           ids["fine"]: {"check": {"args_regex": "x"}, "because": "never proposed: the job has no check for it"}}
    return dict(repo=str(r), base=base, tr=tr, j=j, ids=ids, checks=checks, fix=fix, tmp=tmp_path)


def test_a_checks_line_becomes_a_spec_and_a_session_becomes_acts(job):
    """The control acts are the spec's fails_at and passes_at, carrying the check's file and the session's start as they
    stood at the base, and their own history (none: an empty one). A recorded session's acts carry `<ROOT>` for the
    root, the read files as the earlier acts left them, the start, and the Bash calls before each act. Wrong versions
    caught: the files read now, not at the base; no session on a control (one_step cannot tell); the root left as
    recorded; the files not advanced by the session's writes; the act itself in its own history; a sub-agent's calls
    kept; reads kept as acts."""
    one = spec_of(job["checks"][1], job["repo"], job["base"])
    assert [a["input"]["old_string"] for a in one["fails_at"] + one["passes_at"]] == ["- [ ] 4b", "- [ ] 4a"]
    assert one["fails_at"][0]["files"] == {"mb/STATE.md": AT_BASE} == one["fails_at"][0]["session"]["files"]
    assert one["fails_at"][0]["session"]["history"] == [] and "control" not in one
    (job["tmp"] / "proj" / "mb" / "STATE.md").write_text("changed\n")
    assert spec_of(job["checks"][1], job["repo"], job["base"])["fails_at"][0]["files"]["mb/STATE.md"] == AT_BASE
    assert spec_of(job["checks"][2], job["repo"], job["base"])["fails_at"][0]["files"] == {}

    acts = recorded_acts(str(job["tr"] / "s1-recorded.jsonl"), job["repo"], job["base"], ["mb/STATE.md"], REAL)
    assert [a["tool"] for a in acts] == ["Bash", "Edit", "Write", "Bash"]
    assert acts[1]["input"]["file_path"] == "<ROOT>/mb/STATE.md" and acts[1]["cwd"] == "<ROOT>/mb"
    assert [a["files"]["mb/STATE.md"] for a in acts[1:3]] == [AT_BASE, AT_BASE.replace("- [ ] 4a", "- [x] 4a")]
    assert all(a["session"]["files"] == {"mb/STATE.md": AT_BASE} for a in acts)
    assert [len(a["session"]["history"]) for a in acts] == [0, 1, 1, 1]
    assert acts[3]["session"]["history"] == [{"command": "python3 validate.py --all", "cwd": "<ROOT>/mb"}]


def test_the_job_is_armed_once_and_the_hook_gets_the_armed_checks(job):
    """Each check is proposed with its controls and armed only on J4's four tests over one history (the recorded
    sessions' acts and the commits); a failing check is proposed again only when a re-proposal fixes its wording, and
    the report says which test failed. Wrong versions caught: the sessions left out of the history (the forced add
    passes on the commits alone); a re-proposal for a check that passed; a re-proposal armed without its own tests;
    the control data in the checks file."""
    j, ids = job["j"], job["ids"]
    sessions = recorded_acts(str(job["tr"] / "s1-recorded.jsonl"), job["repo"], job["base"],
                             ["mb/STATE.md", "mb/schema.sql"], REAL)
    out = str(job["tmp"] / "checks.jsonl")
    rows = arm_job(j, job["checks"], {"sessions": sessions, "commits": history_of(job["repo"], rev=job["base"])},
                   job["repo"], job["base"], out, job["fix"])
    by = {r["id"]: r for r in rows}
    assert {i for i, r in by.items() if r["armed"]} == {ids["trig"], ids["one"], ids["git"], ids["re"]}
    assert by[ids["bad"]]["failed"] == ["control_pair"] == by[ids["bad"]]["re"]["failed"]
    assert by[ids["force"]]["failed"] == ["selectivity"] and by[ids["force"]]["refused"]["sessions"] == [1, 4]
    assert by[ids["git"]]["failed"] == ["mutants", "self_match"] and by[ids["git"]]["re"]["failed"] == []
    assert by[ids["git"]]["re"]["refused"] == {"sessions": [0, 4], "commits": [0, 5]}
    assert by[ids["trig"]]["re"] is None and ids["fine"] not in by
    assert by[ids["re"]]["refused"] == {"sessions": [0, 4], "commits": [0, len(history_of(job["repo"], rev=job["base"]))]}
    got = checks_file(out)
    assert set(got) == {ids["trig"], ids["one"], ids["git"], ids["re"]}
    assert got[ids["git"]]["args_regex"].startswith("(?:^|[;&|]") and "fails_at" not in got[ids["one"]]
    assert {i: act_check(c) for i, c in j.checks().items()} == got
    recs = [r["rec"] for r in j.records if r["entry"] == ids["git"]]
    assert recs[-4:] == ["check_proposed", "check_failed", "check_proposed", "check_passed"]


def test_the_command_line_imports_nothing_twice_and_writes_its_report(job, tmp_path):
    """main(): the journal at a home, the sessions as id:start, the report as a table of counts and check ids only
    (no command, path or text of a transcript). Wrong version caught: the report quoting the acts a test names."""
    home = tmp_path / "home"
    j = JournalStore(home, create=True)
    for slug in ("trig", "one", "git", "bad", "re", "force", "fine"):
        rec = [r for r in job["j"].records if r["entry"] == job["ids"][slug]]
        j._put({k: v for k, v in rec[0].items() if k not in ("prev", "rid")})
        j.record("witnessed", job["ids"][slug], by="owner", ref="the owner")
    cf, rep, out = tmp_path / "c.jsonl", tmp_path / "REPORT.md", tmp_path / "armed.jsonl"
    cf.write_text("".join(json.dumps(c) + "\n" for c in job["checks"]))
    main(["--journal", str(home), "--checks", str(cf), "--repo", job["repo"], "--base", job["base"],
          "--transcripts", str(job["tr"]), "--session", f"s1:{job['base']}", "--recorded-root", REAL,
          "--out-checks", str(out), "--report", str(rep)])
    text = rep.read_text()
    assert job["ids"]["force"] in text and "selectivity" in text and "| armed |" in text
    assert "{" not in text and "git add -f mb/secret" not in text and "validate.py" not in text and "mem.py" not in text
    assert set(checks_file(str(out))) == set(JournalStore(home).checks())
