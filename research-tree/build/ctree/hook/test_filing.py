"""The filing call that answers at once (piece 2.8, unit ct-file-fast; NOTES-2.8.md): `file` answers after scrub and
form, the keyed work (the map of the place commit, names, trace keys, repeat, contradiction, the owner guard) runs in
the resident server's one background line in order with the landing, and its outcome is told to the session at its next
hook event. Hand-made repository and journal; run in ctree-counts:1 with in-image.sh. Each test names the wrong version
it catches."""
import json
import os
import threading
import time

import pytest

import maps.core  # noqa: F401
from hook import core, filing, handle, place
from hook.fixture import NOW, event, make_repo, t_prompt, write_jsonl
from hook.test_place import STATE, claim, commit, ctx, post, setup
from lookup.scrub import Scrubber
from maps.test_maps import T0, git
from store.entry import make_gate


@pytest.fixture()
def repo(tmp_path, monkeypatch):
    return make_repo(tmp_path, monkeypatch)


@pytest.fixture()
def resident(monkeypatch):
    """As in the resident server: the background line on."""
    monkeypatch.setattr(place, "BACKGROUND", True)
    yield
    filing.wait()


def at_place(d, repo, arm="tested", msg="memory-bench P1: a place"):
    cfg, j = setup(d, repo, arm)
    commit(repo[0], msg)
    assert ctx(handle(post(repo[0]), cfg, now=NOW))
    filing.wait()                                  # the landing, when it is in the background
    return cfg, j


def ask(cfg, stdin):
    return place.command(cfg, core._store(cfg), "file", [], stdin, {})


def done(cfg):
    return [r for r in filing.records(cfg) if "done" in r]


def blocked(monkeypatch):
    """The keyed work held until the returned event is set."""
    go, real = threading.Event(), filing._keyed
    monkeypatch.setattr(filing, "_keyed", lambda *a: (go.wait(20), real(*a)))
    return go


def tr(d):
    return write_jsonl(d / "t.jsonl", [t_prompt("go")])


# ---- the reply and the background

def test_file_answers_at_once_and_the_keyed_work_files_it_after(tmp_path, repo, resident, monkeypatch):
    """Wrong versions: the keyed work on the reply (the call waits for it); the entry written before its test."""
    cfg, j = at_place(tmp_path, repo)
    go = blocked(monkeypatch)
    t = time.perf_counter()
    code, out = ask(cfg, claim(trace=["pkg/small.py"]))
    assert time.perf_counter() - t < 1 and code == 0 and out.startswith("pending p1:") and "P1" in out
    assert j.count() == 0 and done(cfg) == []
    go.set()
    filing.wait()
    (d,) = done(cfg)
    assert d["outcome"] == "filed" and j.count() == 1 and j.get(d["entry"]).trace[0].hash
    f = [json.loads(x) for x in open(f"{cfg.log_dir}/filings.jsonl")]
    assert f[0]["entry"] == d["entry"] and f[0]["pending"] == "p1" and f[0]["commit"] == place.places(cfg)[0]["commit"]


def test_scrub_and_form_answer_at_once_and_nothing_waits(tmp_path, repo, resident, monkeypatch):
    """Wrong versions: a form fault left to the background (the session hears it late); a fault kept as pending."""
    cfg, j = at_place(tmp_path, repo)
    go = blocked(monkeypatch)
    assert ask(cfg, claim("two\nlines"))[0] == 1 and "one claim per entry" in ask(cfg, claim("two\nlines"))[1]
    assert ask(cfg, "not json") == (1, "the entry is one JSON object on stdin")
    assert ask(cfg, claim(extra="x"))[1].startswith("not filed: fields not taken")
    assert ask(cfg, claim(places=[], trace=[]))[1].startswith("not filed\nrefused (form)")
    assert [r for r in filing.records(cfg) if "pid" in r] == [] and j.count() == 0
    go.set()


def test_the_same_input_gives_the_same_outcome_and_keys_as_the_synchronous_filing(tmp_path, resident, monkeypatch):
    """Wrong versions: the map taken at HEAD, not at the place commit (the trace keys change); the job or session taken
    when the background runs; outcomes out of order (a repeat filed twice)."""
    owner = None
    seq = [claim("tiny returns one", trace=["pkg/small.py"]), claim("tiny returns one", trace=["pkg/small.py"]),
           claim("tiny does not return one", trace=["pkg/small.py"]), claim(places=["pkg/smal.py"]),
           claim("big has fifty functions", places=["pkg/big.py"], trace=["pkg/big.py"])]
    got = {}
    for how in ("sync", "background"):
        d = tmp_path / how
        d.mkdir()
        repo = make_repo(d, monkeypatch)            # the same repository, built again, for each way
        root = repo[0]
        cfg, j = setup(d, repo, "tested")
        r = j.file(kind="ruling", claim="small is frozen", job="owner", session="import", places=("pkg/small.py",))
        j.record("witnessed", r, by="owner", ref="PLAN.md:1")
        owner = r
        (d / "proj" / "pkg" / "extra.py").write_text("def extra():\n    return 3\n")
        git(root, "add", "-A")
        git(root, "commit", "-q", "-m", "memory-bench P1: a place", t=T0 + 4000)
        handle(post(root), cfg, now=NOW)
        filing.wait()
        (d / "proj" / "pkg" / "small.py").write_text("def tiny():\n    return 2\n")    # HEAD moves on
        git(root, "commit", "-q", "-am", "wip: not a place", t=T0 + 5000)
        steps = seq + [claim("small is thawed", supersedes=[owner], because="no", handles=[["ident", "z"]])]
        outs = []
        for s in steps:
            if how == "sync":
                scrub = Scrubber.from_env({}, root=cfg.root)
                store = core._store(cfg)
                outs.append(place._file(cfg, store, make_gate("tested", store, scrub), s, scrub))
            else:
                assert ask(cfg, s)[1].startswith("pending ")
        if how == "background":
            filing.wait()
            outs = [(x["code"], x["text"]) for x in done(cfg)]
        ents = [j.get(i) for i in j.filed_by("T1/P1")]
        got[how] = (outs, [(e.id, e.kind, e.claim, e.places, e.trace) for e in ents])
    for a, b in zip(got["sync"][0], got["background"][0]):
        assert a == b
    assert got["sync"][1] == got["background"][1]
    outs = got["sync"][0]
    assert [c for c, _ in outs] == [0, 0, 1, 1, 0, 1] and "already holds" in outs[1][1] and "contradict" in outs[2][1]


def test_the_landing_and_the_keyed_work_never_write_at_once(tmp_path, repo, resident, monkeypatch):
    """Wrong version: the landing in a thread of its own beside the keyed work (2.3b's thread at place.py line 116)."""
    cfg, j = setup(tmp_path, repo, "tested")
    seen, real = [], filing._keyed

    def landing(journal, gate, root, commit, **kw):
        seen.append("landing starts")
        journal.record("witnessed", journal.file(kind="finding", claim="landing wrote", job="j", session="s",
                                                 places=("pkg/small.py",)), by="check", ref="t")
        time.sleep(0.5)
        journal.record("repeated", journal.filed_by("j")[0], job="j", session="s")
        seen.append("landing ends")
        return {"ok": True}

    def keyed(*a):
        seen.append("keyed starts")
        real(*a)
        seen.append("keyed ends")
    monkeypatch.setattr(place, "on_place_commit", landing)
    monkeypatch.setattr(filing, "_keyed", keyed)
    commit(repo[0], "memory-bench P1: a place")
    handle(post(repo[0]), cfg, now=NOW)
    ask(cfg, claim("small returns one"))
    filing.wait()
    assert seen == ["landing starts", "landing ends", "keyed starts", "keyed ends"]
    recs = [json.loads(x)["rec"] for x in open(j.path)]
    assert recs == ["filed", "witnessed", "repeated", "filed"]


def test_a_hook_event_never_waits_on_the_keyed_work(tmp_path, repo, resident, monkeypatch):
    """Wrong version: the event served after the keyed work (a lock or a join on the reply's path)."""
    cfg, j = at_place(tmp_path, repo)
    go = blocked(monkeypatch)
    ask(cfg, claim())
    root = repo[0]
    t = time.perf_counter()
    for i, e in enumerate((event("UserPromptSubmit", transcript=tr(tmp_path), root=root, prompt="tiny in pkg/small.py"),
                           event("PreToolUse", "Read", {"file_path": f"{root}/pkg/small.py"}, transcript=tr(tmp_path),
                                 root=root, tuid="t2"))):
        handle(e, cfg, now=NOW)
    assert time.perf_counter() - t < 2
    go.set()


# ---- what reaches a session, and when

def test_a_pending_entry_is_never_delivered_and_a_refused_one_never_reaches_the_journal(tmp_path, repo, resident,
                                                                                        monkeypatch):
    """Wrong versions: the entry put in the journal at the reply (delivered as a hint, or settled, before its test);
    a refused entry kept in the journal and handed over."""
    cfg, j = at_place(tmp_path, repo)
    root = repo[0]
    go = blocked(monkeypatch)
    ask(cfg, claim("tiny is the smallest function here"))
    ask(cfg, claim("tiny is in a file named wrongly", places=["pkg/smal.py"]))
    out = handle(event("UserPromptSubmit", transcript=tr(tmp_path), root=root, prompt="tiny in pkg/small.py",
                       session_id="s9"), cfg, now=NOW)
    assert "smallest" not in ctx(out) and j.count() == 0
    go.set()
    filing.wait()
    assert [d["outcome"] for d in done(cfg)] == ["filed", "refused"] and j.count() == 1
    st = dict(STATE, places=[{"id": "P1", "status": "done", "entries": list(j.filed_by("T1/P1"))}])
    (tmp_path / "state.json").write_text(json.dumps(st))
    h = ctx(handle(event("SessionStart", root=root, session_id="s3"), cfg, now=NOW))
    assert "smallest" in h and "[hint]" in h and "wrongly" not in h


def test_the_outcome_is_told_at_the_sessions_next_event_once_and_never_in_a_late_reply(tmp_path, repo, resident):
    """Wrong versions: told to another session; told twice; marked told in a reply that was never sent; a refusal told
    without what to change."""
    cfg, j = at_place(tmp_path, repo)
    root = repo[0]
    ask(cfg, claim("tiny is in a file named wrongly", places=["pkg/smal.py"]))
    ask(cfg, claim("tiny returns one"))
    filing.wait()
    other = handle(event("PreToolUse", "Bash", {"command": "ls"}, transcript=tr(tmp_path), root=root, session_id="s2"),
                   cfg, now=NOW)
    assert "wrongly" not in ctx(other)
    e = event("PreToolUse", "Bash", {"command": "ls"}, transcript=tr(tmp_path), root=root, session_id="s1", tuid="t5")
    assert handle(e, cfg, now=NOW, started=time.time() - 100) is None              # late: not sent
    told = ctx(handle(dict(e, tool_use_id="t6"), cfg, now=NOW))
    assert "p1" in told and "not filed" in told and "refused (names)" in told and "pkg/small.py" in told
    assert "file it again" in told and "p2" in told and "filed ks-tiny-returns-one" in told
    assert "p1" not in ctx(handle(dict(e, tool_use_id="t7"), cfg, now=NOW))
    assert [r["told"] for r in filing.records(cfg) if "told" in r] == ["p1", "p2"]


# ---- none lost

def test_every_pending_entry_ends_in_one_recorded_outcome_even_after_an_error_or_a_restart(tmp_path, repo, resident,
                                                                                          monkeypatch):
    """Wrong versions: an error in the keyed work leaves the entry pending forever; a server restart loses the queue;
    a restart files an entry twice."""
    cfg, j = at_place(tmp_path, repo)
    monkeypatch.setattr(filing, "make_gate", lambda *a: (_ for _ in ()).throw(RuntimeError("boom")))
    ask(cfg, claim("tiny returns one"))
    filing.wait()
    (d,) = done(cfg)
    assert d["outcome"] == "refused" and "RuntimeError" in d["text"] and j.count() == 0
    monkeypatch.undo()
    monkeypatch.setattr(place, "BACKGROUND", True)
    monkeypatch.setattr(filing, "submit", lambda *a: None)                          # the daemon dies before the work
    ask(cfg, claim("tiny takes no argument"))
    monkeypatch.undo()
    monkeypatch.setattr(place, "BACKGROUND", True)
    assert len(done(cfg)) == 1
    filing.resume(cfg)
    filing.wait()
    filing.resume(cfg)
    filing.wait()
    assert [x["outcome"] for x in done(cfg)] == ["refused", "filed"] and j.count() == 1
    f = [json.loads(x)["outcome"] for x in open(f"{cfg.log_dir}/filings.jsonl")]
    assert f == ["refused", "filed"]


# ---- the latest arm, and the one-shot hook

def test_the_latest_arm_files_at_once_as_before(tmp_path, repo, resident):
    """Wrong version: the latest arm sent through the pending line (its behaviour changed)."""
    cfg, j = at_place(tmp_path, repo, "latest")
    code, out = ask(cfg, claim())
    assert code == 0 and out.startswith("filed ks-") and "(settled)" in out and j.count() == 1
    assert not os.path.exists(os.path.join(cfg.log_dir, "pending.jsonl"))


def test_without_the_resident_server_the_tested_filing_answers_as_before(tmp_path, repo):
    """Wrong version: a one-shot hook answering 'pending' with no background line to finish the work."""
    cfg, j = at_place(tmp_path, repo)
    code, out = ask(cfg, claim())
    assert code == 0 and out.startswith("filed ks-") and j.count() == 1 and done(cfg)[0]["outcome"] == "filed"


def test_the_resident_server_files_in_the_background_and_resumes_what_an_earlier_server_left(tmp_path, repo,
                                                                                            monkeypatch):
    """Wrong versions: the server's start leaves an earlier server's pending entries pending; `wait` not answered."""
    import subprocess
    import sys
    cfg, j = at_place(tmp_path, repo)
    monkeypatch.setattr(place, "BACKGROUND", True)
    monkeypatch.setattr(filing, "submit", lambda *a: None)                          # the earlier server died
    assert ask(cfg, claim("tiny returns one"))[1].startswith("pending p1:")
    monkeypatch.undo()
    (tmp_path / "cfg.json").write_text(json.dumps(cfg.__dict__))
    env = dict(os.environ, CTREE_HOOK_CONFIG=str(tmp_path / "cfg.json"), CTREE_HOOK_SOCKET=str(tmp_path / "h.sock"))
    srv = subprocess.Popen([sys.executable, "-m", "hook.server"], env=env, stdout=subprocess.PIPE,
                           stderr=subprocess.PIPE, text=True)
    cl = [sys.executable, "-I", os.path.join(os.path.dirname(__file__), "client.py"), "cmd"]
    try:
        assert srv.stdout.readline().startswith("ready")
        f = subprocess.run(cl + ["file"], input=claim("tiny takes no argument"), capture_output=True, text=True, env=env)
        assert f.returncode == 0 and f.stdout.startswith("pending p2:")
        w = subprocess.run(cl + ["wait"], capture_output=True, text=True, env=env)
        assert w.returncode == 0 and w.stdout.startswith("no filing is pending")
    finally:
        srv.terminate()
        srv.wait(10)
    assert [(d["done"], d["outcome"]) for d in done(cfg)] == [("p1", "filed"), ("p2", "filed")] and j.count() == 2
