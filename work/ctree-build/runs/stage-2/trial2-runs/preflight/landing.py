import json, os, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from lib import *
d = ROOT + "/preflight/pf"; C = d + "/he"; run = "PF"
e = dict(os.environ, CTREE_HOOK_DAEMON="ctree-hook-PF", GIT_NO_LAZY_FETCH="1", GIT_AUTHOR_NAME="pf", GIT_AUTHOR_EMAIL="pf@x", GIT_COMMITTER_NAME="pf", GIT_COMMITTER_EMAIL="pf@x")
os.makedirs(C + "/work/memory-bench/memory", exist_ok=True)
open(C + "/work/memory-bench/memory/test_pf.py", "w").write("def test_pf_rebuild_runs():\n    assert 1 + 1 == 2\n")
subprocess.run(["git", "-C", C, "add", "work/memory-bench/memory"], check=True, env=e)
subprocess.run(["git", "-C", C, "commit", "-q", "-m", "memory-bench P1: preflight"], check=True, env=e)
sha = git(C, "rev-parse", "HEAD")
ev = {"session_id": "pf-s1", "transcript_path": "/nonexistent", "cwd": C + "/work/memory-bench", "hook_event_name": "PostToolUse",
      "tool_name": "Bash", "tool_input": {"command": 'git commit -m "memory-bench P1: preflight"'}, "tool_response": {"stdout": "ok"},
      "tool_use_id": "toolu_pf1", "permission_mode": "acceptEdits"}
t0 = time.time()
p = subprocess.run(["sh", HOOKDIR + "/bridge.sh"], input=json.dumps(ev), capture_output=True, text=True, env=e)
t1 = time.time()
print("reply seconds", round(t1 - t0, 2), "chars", len(p.stdout), "has filing prompt", "[session tree]" in p.stdout)
L = d + "/hook/log/landing.jsonl"
while time.time() - t0 < 600 and not os.path.exists(L):
    time.sleep(1)
print("landing seconds after reply", round(time.time() - t1, 1))
r = json.loads(open(L).readline())
rep = r.get("report", {})
print({k: (v if not isinstance(v, str) else v[-200:]) for k, v in rep.items() if k != "tail"}, "error" in r)
print("pytest tail:", rep.get("tail", "")[-300:])
