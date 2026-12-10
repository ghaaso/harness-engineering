"""Upkeep in the resident server's background order (piece 3a.2, unit ct-upkeep-wire): at idle, on the one background
line, never on a hook event's path and never beside the landing or a filing; the between-jobs command; the freeze.
Hand-made repository and journal; run in ctree-counts:1 with in-image.sh. Each test names the wrong versions it catches."""
import dataclasses
import json
import threading

import pytest

import maps.core  # noqa: F401
from hook import filing, handle, place
from hook.fixture import NOW, event, make_repo, t_prompt, write_jsonl
from hook.test_place import claim, commit, ctx, post, setup
from store import setpoints, upkeep


@pytest.fixture()
def repo(tmp_path, monkeypatch):
    return make_repo(tmp_path, monkeypatch)


@pytest.fixture()
def spy(monkeypatch):
    """Every upkeep run: (thread name, jobs still queued, a job running)."""
    calls, running = [], threading.Event()
    real = upkeep.run
    monkeypatch.setattr(upkeep, "run", lambda *a, **k: (calls.append((threading.current_thread().name,
                                                                       filing._Q.unfinished_tasks, running.is_set())),
                                                        real(*a, **k))[1])
    monkeypatch.setattr(filing, "IDLE", None)
    return calls, running


def test_no_upkeep_on_a_hook_events_path(tmp_path, repo, spy, monkeypatch):
    """Wrong versions caught: upkeep called from the hook (an event, a place boundary, a filing) rather than from the
    background line; upkeep run inline when there is no resident server."""
    calls, _ = spy
    cfg, j = setup(tmp_path, repo, "tested")
    monkeypatch.setattr(filing, "IDLE", lambda: upkeep.idle(cfg))
    root = repo[0]
    tr = write_jsonl(tmp_path / "t.jsonl", [t_prompt("go")])
    commit(root, "memory-bench P1: a place")
    assert ctx(handle(post(root), cfg, now=NOW))                        # BACKGROUND off: the landing runs inline
    handle(event("UserPromptSubmit", prompt="small", transcript=tr, root=root), cfg, now=NOW)
    assert place.command(cfg, j, "file", [], claim(), {})[0] == 0
    assert calls == []


def test_upkeep_runs_at_idle_on_the_background_line_never_beside_its_work(tmp_path, repo, spy, monkeypatch):
    """Wrong versions caught: upkeep on its own thread or timer; upkeep while a landing or a filing is queued or
    running; no upkeep once the line is idle; `wait` returning before the upkeep it started is done."""
    calls, running = spy
    cfg, j = setup(tmp_path, repo, "tested")
    monkeypatch.setattr(place, "BACKGROUND", True)
    monkeypatch.setattr(filing, "IDLE", lambda: upkeep.idle(cfg))
    go = threading.Event()

    def job(n):
        running.set()
        go.wait(20)
        running.clear()
    for n in range(3):
        filing.submit(job, n)
    assert calls == []                                                 # three jobs on the line, none done
    go.set()
    filing.wait()
    assert calls == [("ctree-background", 1, False)]                   # once, after the last, on the line itself
    assert json.loads(open(f"{upkeep.out_dir_of(cfg.store)}/upkeep.jsonl").read().splitlines()[-1])["frozen"] is False


def test_between_jobs_one_command_and_the_freeze_moves_nothing(tmp_path, repo):
    """Wrong versions caught: the config's freeze not reaching the set points, promotion or cold marks; the budget
    written into the config while frozen; views not made while frozen (they are derived and may run)."""
    cfg, j = setup(tmp_path, repo, "tested")
    e = j.file(kind="finding", claim="an old hint", places=["pkg/small.py"], job="j", session="s", t="2026-12-01T00:00:00+00:00")
    s = j.file(kind="convention", claim="a settled rule", places=["pkg/"], job="j", session="s")
    j.record("witnessed", s, by="check", ref="c")
    log = tmp_path / "log"
    log.mkdir(exist_ok=True)
    for sid in ("sess-1", "sess-2"):
        (log / f"{sid}.jsonl").write_text(json.dumps({"t": "2026-12-02T00:30:00+00:00", "delivered": [s]}) + "\n")
    (log / "places.jsonl").write_text("".join(json.dumps({"t": f"2026-12-02T0{n}:00:00+00:00"}) + "\n" for n in range(6)))
    (log / "outcome.jsonl").write_text(json.dumps({"places": ["pkg/small.py"],
                                                   "offered": [{"id": "x", "form": "left", "chars": 0}] * 9}) + "\n")
    out = upkeep.out_dir_of(cfg.store)
    import os
    os.makedirs(out, exist_ok=True)
    open(os.path.join(out, setpoints.FILE), "w").write(json.dumps({"values": {"budget_chars": 4000}, "steps": []}))
    path = tmp_path / "cfg.json"
    path.write_text(json.dumps(dict(dataclasses.asdict(cfg), freeze=True)))
    before = open(os.path.join(out, setpoints.FILE)).read()
    rep = upkeep.between(str(path), apply=True)
    assert rep["upkeep"]["cold"] == [] and rep["upkeep"]["made"] == ["pkg/", "pkg/small.py"]
    assert rep["setpoints"]["moves"] == {} and rep["promotion"]["promoted"] == []
    assert open(os.path.join(out, setpoints.FILE)).read() == before
    assert json.loads(path.read_text())["budget_chars"] == cfg.budget_chars
    assert j.get(e).state == "unconfirmed"
    path.write_text(json.dumps(dict(dataclasses.asdict(cfg), freeze=False)))
    rep = upkeep.between(str(path), apply=True)
    assert rep["upkeep"]["cold"] == [e] and rep["setpoints"]["values"]["budget_chars"] == 4900
    assert json.loads(path.read_text())["budget_chars"] == 4900 and rep["promotion"]["promoted"] == [s]
