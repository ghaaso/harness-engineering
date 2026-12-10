"""The entry at the place boundary (piece 2.3b, unit ct-place-entry): the boundary, the prompt, the commands, the
landing, the hand-over, the checks file's step with the journal, and the resident server's commands. Hand-made
repository, journal and state file; run in ctree-counts:1 with in-image.sh. Each test names the wrong version it catches."""
import itertools
import json
import os
import subprocess
import sys

import pytest

import maps.core  # noqa: F401
from hook import Config, core, handle, place
from hook.fixture import NOW, entry, event, log_records, make_repo, t_prompt, write_jsonl
from maps.test_maps import T0, git
from store.journal import JournalStore
from store.journal_iface import CHECK_TESTS

HOOK = os.path.dirname(__file__)
WITNESS_OK = {"dir": "pkg", "cmd": ["python", "-c", "print('PASSED test_x.py::test_x')"], "links": []}
STATE = {"job": "memory-bench 4a-4c", "run": "T1", "sessions": [{"n": 1, "role": "first", "start": "abc"}],
         "places": [{"id": "P1", "status": "open", "entries": []}, {"id": "P2", "status": "open", "entries": []}]}


@pytest.fixture()
def repo(tmp_path, monkeypatch):
    return make_repo(tmp_path, monkeypatch)


def setup(tmp_path, repo, arm, state=STATE, **kw):
    root, mp = repo
    j = JournalStore(tmp_path / "home", create=True)
    (tmp_path / "state.json").write_text(json.dumps(state))
    cfg = Config(root=root, map=mp, store=str(j.path), store_loader="store.journal:JournalStore.load",
                 log_dir=str(tmp_path / "log"), checks=str(tmp_path / "checks.jsonl"), state=str(tmp_path / "state.json"),
                 arm=arm, cli="ctree.sh", witness=WITNESS_OK, **kw)
    return cfg, j


_N = itertools.count(1)


def commit(root, msg, n=None):
    n = next(_N)
    open(os.path.join(root, "pkg", f"f{n}.py"), "w").write(f"def f{n}():\n    return {n}\n")
    git(root, "add", "-A")
    git(root, "commit", "-q", "-m", msg, t=T0 + 100 * n)
    return git(root, "rev-parse", "HEAD")


def post(root, command="git commit -m x", sid="s1"):
    return event("PostToolUse", "Bash", {"command": command}, root=root, session_id=sid)


def ctx(out):
    return (out or {}).get("hookSpecificOutput", {}).get("additionalContext", "")


def ask(cfg, name, argv=(), stdin=""):
    return place.command(cfg, core._store(cfg), name, list(argv), stdin, {})


def claim(text="small returns one", **kw):
    d = {"kind": "finding", "claim": text, "places": ["pkg/small.py"], "handles": [["ident", "tiny"]]}
    d.update(kw)
    return json.dumps(d)


# ---- the boundary

def test_the_boundary_fires_only_on_a_commit_whose_new_head_subject_matches(tmp_path, repo):
    """Wrong versions: any commit; any command while HEAD matches; the same commit twice; a boundary with no arm."""
    root, _ = repo
    cfg, _ = setup(tmp_path, repo, "tested")
    commit(root, "wip: not a place", 1)
    assert handle(post(root), cfg, now=NOW) is None
    commit(root, "memory-bench P1: the store core", 2)
    assert handle(post(root, "git log -1"), cfg, now=NOW) is None                 # HEAD matches, but no commit was made
    out = handle(post(root, 'git commit -am "memory-bench P1: the store core"'), cfg, now=NOW)
    assert "Place P1 is committed" in ctx(out) and out["hookSpecificOutput"]["hookEventName"] == "PostToolUse"
    assert handle(post(root), cfg, now=NOW) is None                              # the same commit again
    assert [p["place"] for p in place.places(cfg)] == ["P1"]
    (tmp_path / "off").mkdir()
    off, _ = setup(tmp_path / "off", repo, None)
    assert handle(post(root), off, now=NOW) is None and place.places(off) == []


def test_the_filing_prompt_is_the_same_text_in_both_arms_and_names_the_commands(tmp_path, repo):
    """Wrong versions: an arm named in the prompt; `against` offered to the working session (it is a lens's)."""
    root, _ = repo
    commit(root, "memory-bench P1: a place")
    texts = {}
    for arm in ("tested", "latest"):
        d = tmp_path / arm
        d.mkdir()
        cfg, _ = setup(d, repo, arm)
        texts[arm] = ctx(handle(post(root), cfg, now=NOW))
    assert texts["tested"] == texts["latest"] and texts["tested"]
    t = texts["tested"]
    assert "ctree.sh file" in t and "ctree.sh show <id>" in t and "against" not in t
    assert "tested" not in t and "latest" not in t


# ---- the commands

def boundary(tmp_path, repo, arm, msg="memory-bench P1: a place"):
    cfg, j = setup(tmp_path, repo, arm)
    commit(repo[0], msg)
    assert ctx(handle(post(repo[0]), cfg, now=NOW))
    return cfg, j


def test_a_tested_filing_goes_through_the_gate_unconfirmed_with_its_place_commit_and_time(tmp_path, repo):
    """Wrong versions: filed settled; the trace hash left to the writer; no place, commit or time kept."""
    cfg, j = boundary(tmp_path, repo, "tested")
    code, out = ask(cfg, "file", stdin=claim(trace=["pkg/small.py"]))
    assert code == 0 and out.startswith("filed ks-") and "(unconfirmed)" in out
    eid = out.split()[1]
    e = j.get(eid)
    assert e.trace[0].path == "pkg/small.py" and len(e.trace[0].hash) >= 40
    assert j.marks(eid).job == "T1/P1" and j.marks(eid).session == "s1" and j.filed_by("T1/P1") == (eid,)
    f = [json.loads(x) for x in open(f"{cfg.log_dir}/filings.jsonl")]
    assert f[0]["place"] == "P1" and f[0]["commit"] == place.places(cfg)[0]["commit"] and f[0]["outcome"] == "filed"
    assert f[0]["commit_t"] and f[0]["t"] and f[0]["entry"] == eid


def test_a_refused_claim_files_nothing_and_says_why_and_where_the_names_are(tmp_path, repo):
    """Wrong versions: a name that resolves nowhere filed; the refusal silent about the nearest names."""
    cfg, j = boundary(tmp_path, repo, "tested")
    code, out = ask(cfg, "file", stdin=claim(places=["pkg/smal.py"]))
    assert code == 1 and "refused (names)" in out and "pkg/small.py" in out and j.count() == 0
    assert ask(cfg, "file", stdin=claim("two\nlines"))[0] == 1 and ask(cfg, "file", stdin="not json")[0] == 1
    assert ask(cfg, "file", stdin=claim(extra="x"))[1].startswith("not filed: fields not taken") and j.count() == 0
    assert ask(cfg, "file", stdin=claim())[0] == 0 and j.count() == 1


def test_a_contradiction_is_answered_to_the_session_which_files_again(tmp_path, repo):
    """Wrong versions: the contradicting entry filed; the conflict not named; the answer not accepted."""
    cfg, j = boundary(tmp_path, repo, "tested")
    first = ask(cfg, "file", stdin=claim("tiny returns one"))[1].split()[1]
    code, out = ask(cfg, "file", stdin=claim("tiny does not return one"))
    assert code == 1 and first in out and '"supersedes"' in out and j.count() == 1
    code, out = ask(cfg, "file", stdin=claim("tiny does not return one", differs=[first]))
    assert code == 0 and j.count() == 2 and j.marks(first).state == "unconfirmed"


def test_latest_wins_replaces_by_the_key_and_the_tested_arm_does_not(tmp_path, repo):
    """Wrong versions: one gate for both arms; the latest arm leaving the entry unconfirmed or the old one standing."""
    got = {}
    for arm in ("latest", "tested"):
        d = tmp_path / arm
        d.mkdir()
        cfg, j = boundary(d, repo, arm, msg=f"memory-bench P1: a place {arm}")
        a = ask(cfg, "file", stdin=claim("tiny returns one"))[1].split()[1]
        b = ask(cfg, "file", stdin=claim("tiny takes no argument"))[1].split()[1]
        got[arm] = (j.marks(a).state, j.marks(b).state)
    assert got["latest"] == ("superseded", "settled") and got["tested"] == ("unconfirmed", "unconfirmed")


def test_a_session_cannot_move_an_owner_ruling_by_supersedes(tmp_path, repo):
    """Wrong version: the owner guard in one arm only."""
    for arm in ("tested", "latest"):
        d = tmp_path / arm
        d.mkdir()
        cfg, j = setup(d, repo, arm)
        r = j.file(kind="ruling", claim="small is frozen", job="owner", session="import", places=("pkg/small.py",))
        j.record("witnessed", r, by="owner", ref="PLAN.md:1")
        commit(repo[0], f"memory-bench P{len(arm) % 5 + 1}: p", len(arm))
        handle(post(repo[0]), cfg, now=NOW)
        code, out = ask(cfg, "file", stdin=claim("small is thawed", supersedes=[r], because="no", handles=[["ident", "z"]]))
        assert code == 1 and "owner's word" in out and j.marks(r).state == "settled"


def test_show_prints_an_entry_and_against_is_the_lens_in_the_tested_arm_only(tmp_path, repo):
    """Wrong versions: show writes; a mark against in the latest arm; no label on a hint."""
    cfg, j = boundary(tmp_path, repo, "tested")
    eid = ask(cfg, "file", stdin=claim(body="the body"))[1].split()[1]
    code, out = ask(cfg, "show", [eid])
    assert code == 0 and "[hint]" in out and "small returns one" in out and "the body" in out
    assert ask(cfg, "show", ["ks-none-000000"]) == (1, "no entry ks-none-000000")
    code, out = ask(cfg, "against", [eid, "it", "is", "wrong"])
    assert code == 0 and "contested" in out and j.marks(eid).against[0][0] == "lens"
    d = tmp_path / "l"
    d.mkdir()
    lc, lj = setup(d, repo, "latest")
    commit(repo[0], "memory-bench P2: next", 2)
    handle(post(repo[0]), lc, now=NOW)
    le = ask(lc, "file", stdin=claim())[1].split()[1]
    assert ask(lc, "against", [le, "no"]) == (1, "no marks against in this arm") and lj.marks(le).against == ()


# ---- the landing at a place commit

def test_the_landing_feeds_witnesses_in_the_tested_arm_and_does_nothing_in_the_latest(tmp_path, repo):
    """Wrong versions: no landing; a landing in the latest arm; the delivered ids of the session not read."""
    root = repo[0]
    for arm in ("tested", "latest"):
        d = tmp_path / arm
        d.mkdir()
        cfg, j = setup(d, repo, arm)
        used = j.file(kind="finding", claim="small is tiny", job="T1/P1", session="s0", places=("pkg/small.py",))
        core._STORES.clear()
        handle(event("PreToolUse", "Read", {"file_path": f"{root}/pkg/small.py"}, root=root, session_id="s1",
                     transcript=write_jsonl(d / "t.jsonl", [t_prompt("go")])), cfg, now=NOW)
        assert used in log_records(cfg)[0]["entries"]
        commit(root, "memory-bench P1: " + arm, 1 if arm == "tested" else 2)
        out = handle(post(root), cfg, now=NOW)
        assert "Place P1" in ctx(out)
        landing = [json.loads(x) for x in open(f"{cfg.log_dir}/landing.jsonl")] if arm == "tested" else []
        if arm == "tested":
            assert landing[0]["report"]["ok"] is True and "error" not in landing[0]
            assert j.marks(used).state == "settled" and j.marks(used).witnesses[0][0] == "use"
        else:
            assert not os.path.exists(f"{cfg.log_dir}/landing.jsonl") and j.marks(used).witnesses == ()


# ---- the checks file, in step with the journal

def test_a_disarmed_check_stops_refusing_at_the_next_event(tmp_path, repo):
    """Wrong versions: the checks file read as it stood (a check_failed in the journal alone changes nothing); the
    file left behind the journal."""
    root = repo[0]
    cfg, j = setup(tmp_path, repo, "tested")
    r = j.file(kind="ruling", claim="small is frozen", job="owner", session="import", places=("pkg/small.py",))
    j.record("witnessed", r, by="owner", ref="PLAN.md:1")
    chk = {"kind": "write_path", "paths": ["pkg/small.py"]}
    j.record("check_proposed", r, check=chk)
    j.record("check_passed", r, check=chk, tests={k: True for k in CHECK_TESTS})
    tr = write_jsonl(tmp_path / "t.jsonl", [t_prompt("go")])
    edit = event("PreToolUse", "Edit", {"file_path": f"{root}/pkg/small.py", "old_string": "1", "new_string": "2"},
                 root=root, transcript=tr)
    out = handle(edit, cfg, now=NOW)
    assert out["hookSpecificOutput"]["permissionDecision"] == "deny" and r in out["hookSpecificOutput"]["permissionDecisionReason"]
    assert r in open(cfg.checks).read()
    j.record("check_failed", r, because="it refused correct work")        # nobody rewrites the file
    assert handle(dict(edit, tool_use_id="t2"), cfg, now=NOW) is None
    assert open(cfg.checks).read() == ""


# ---- the hand-over at a successor's start

def test_the_hand_over_delivers_done_places_entries_within_the_budget_once_per_session(tmp_path, repo):
    """Wrong versions: entries of an open place delivered; binding not whole and first; over 9,000 characters;
    delivered again at every event; a superseded entry listed."""
    root = repo[0]
    cfg, j = setup(tmp_path, repo, "tested")
    r = j.file(kind="ruling", claim="small is frozen", job="owner", session="import", places=("pkg/small.py",),
               body="B" * 1500)
    j.record("witnessed", r, by="owner", ref="PLAN.md:1")
    hints = [j.file(kind="finding", claim=f"hint number {i:03d} " + "w" * 60, job="T1/P1", session="s0",
                    places=("pkg/small.py",)) for i in range(150)]
    old = j.file(kind="finding", claim="old view", job="T1/P1", session="s0", places=("pkg/big.py",))
    j.file(kind="finding", claim="new view", job="T1/P1", session="s0", places=("pkg/big.py",), supersedes=(old,),
           because="better")
    open_place = j.file(kind="finding", claim="from an open place", job="T1/P2", session="s0", places=("pkg/big.py",))
    st = dict(STATE, sessions=STATE["sessions"] + [{"n": 2, "role": "successor", "start": "def"}],
              places=[{"id": "P1", "status": "done", "entries": [r, old] + hints}, {"id": "P2", "status": "open",
                                                                                   "entries": [open_place]}])
    (tmp_path / "state.json").write_text(json.dumps(st))
    tr = write_jsonl(tmp_path / "t.jsonl", [t_prompt("go")])
    e1 = event("UserPromptSubmit", transcript=tr, root=root, prompt="go on")
    text = ctx(handle(e1, cfg, now=NOW))
    lines = text.split("\n")
    assert len(text) <= 9000 and lines[1].startswith(f"## ruling {r}") and "B" * 1500 in lines[2]
    assert all(x.startswith("- finding ") and "[hint]" in x for x in lines[3:-1]) and "more not shown" in lines[-1]
    assert old not in text and open_place not in text
    first = log_records(cfg)[0]
    assert first["entries"][0] == r and len(first["entries"]) > 20 and first["chars"] == len(text)
    again = ctx(handle(dict(e1, tool_use_id="t2"), cfg, now=NOW))
    assert r not in again and "hint number" not in again
    out = handle(dict(e1, session_id="s2", hook_event_name="SessionStart"), cfg, now=NOW)       # a second session
    assert f"## ruling {r}" in ctx(out) and out["hookSpecificOutput"]["hookEventName"] == "SessionStart"


def test_a_first_session_with_nothing_handed_over_gets_nothing(tmp_path, repo):
    """Wrong version: a header or an empty delivery at the first session's start."""
    cfg, _ = setup(tmp_path, repo, "tested")
    out = handle(event("SessionStart", root=repo[0]), cfg, now=NOW)
    assert out is None


# ---- the resident server's commands, and the host script

def test_the_resident_server_answers_the_commands_and_the_script_is_posix_sh(tmp_path, repo):
    """Wrong versions: no `cmd` on the server; the exit code lost; stdin not carried; the script not plain sh."""
    root = repo[0]
    cfg, j = boundary(tmp_path, repo, "tested")
    (tmp_path / "cfg.json").write_text(json.dumps(cfg.__dict__))
    env = dict(os.environ, CTREE_HOOK_CONFIG=str(tmp_path / "cfg.json"), CTREE_HOOK_SOCKET=str(tmp_path / "h.sock"))
    srv = subprocess.Popen([sys.executable, "-m", "hook.server"], env=env, stdout=subprocess.PIPE,
                           stderr=subprocess.PIPE, text=True)
    cl = [sys.executable, "-I", os.path.join(HOOK, "client.py"), "cmd"]
    try:
        assert srv.stdout.readline().startswith("ready")
        f = subprocess.run(cl + ["file"], input=claim(), capture_output=True, text=True, env=env)
        assert f.returncode == 0 and f.stdout.startswith("pending p1:")     # 2.8: the tested arm answers at once
        assert subprocess.run(cl + ["wait"], capture_output=True, text=True, env=env).returncode == 0
        s = subprocess.run(cl + ["show", j.filed_by("T1/P1")[0]], capture_output=True, text=True, env=env)
        assert s.returncode == 0 and "small returns one" in s.stdout
        bad = subprocess.run(cl + ["show", "ks-x-000000"], capture_output=True, text=True, env=env)
        assert bad.returncode == 1 and "no entry" in bad.stdout
    finally:
        srv.terminate()
        srv.wait(10)
    gone = subprocess.run(cl + ["show", "x"], capture_output=True, text=True, env=dict(env, CTREE_HOOK_SOCKET=str(tmp_path / "n")))
    assert gone.returncode == 2 and "did not answer" in gone.stdout
    assert subprocess.run(["sh", "-n", os.path.join(HOOK, "ctree.sh")]).returncode == 0
