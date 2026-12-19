"""The resident hook (hook.server, hook/client.py) against the one-shot `python -m hook`: the same reply for the same
event. Runs the server as a child process on a socket in the test's own folder."""
import json
import os
import subprocess
import sys
import time

from hook.fixture import config, entry, event, log_records, make_repo, t_prompt, write_jsonl

CLIENT = os.path.join(os.path.dirname(__file__), "client.py")


def test_the_resident_path_and_the_one_shot_path_give_the_same_reply(tmp_path, monkeypatch):
    root, mp = make_repo(tmp_path, monkeypatch)
    ents = [entry("e-small", places=["pkg/small.py"], body="the body of e-small"),
            entry("e-hint", state="unconfirmed", places=["pkg/small.py"])]
    tr = write_jsonl(tmp_path / "t.jsonl", [t_prompt("go")])
    ev = json.dumps(event("PreToolUse", "Read", {"file_path": f"{root}/pkg/small.py"}, transcript=tr, root=root))
    env, cfgs = {}, {}
    for how in ("oneshot", "resident"):
        d = tmp_path / how
        d.mkdir()
        cfgs[how] = config(d, root, mp, ents)
        (d / "cfg.json").write_text(json.dumps(cfgs[how].__dict__))
        env[how] = dict(os.environ, CTREE_HOOK_CONFIG=str(d / "cfg.json"), CTREE_HOOK_SOCKET=str(tmp_path / "h.sock"))
    one = subprocess.run([sys.executable, "-m", "hook"], input=ev, capture_output=True, text=True, env=env["oneshot"])
    srv = subprocess.Popen([sys.executable, "-m", "hook.server"], env=env["resident"], stdout=subprocess.PIPE,
                           stderr=subprocess.PIPE, text=True)
    try:
        assert srv.stdout.readline().startswith("ready")
        res = subprocess.run([sys.executable, "-I", CLIENT], input=ev, capture_output=True, text=True,
                             env=env["resident"])
        again = subprocess.run([sys.executable, "-I", CLIENT], input=ev, capture_output=True, text=True,
                               env=env["resident"])
    finally:
        srv.terminate()
        srv.wait(10)
    assert one.returncode == res.returncode == 0
    assert one.stdout and "e-small" in one.stdout and res.stdout == one.stdout
    assert again.stdout == ""                       # the same session: e-small is held now, by the resident log
    a, b = log_records(cfgs["oneshot"]), log_records(cfgs["resident"])
    assert a[0]["delivered"] == b[0]["delivered"] and a[0]["delivered"][:2] == ["e-small", "e-hint"]


def test_the_client_fails_open_without_a_server(tmp_path):
    env = dict(os.environ, CTREE_HOOK_SOCKET=str(tmp_path / "none.sock"))
    t = time.perf_counter()
    r = subprocess.run([sys.executable, "-I", CLIENT], input="{}", capture_output=True, text=True, env=env)
    assert r.returncode == 0 and r.stdout == "" and time.perf_counter() - t < 5
