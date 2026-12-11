"""usage: pf_session.py <preflight folder> <window>  -- one headless pre-flight session (echo of the compaction variables)."""
import os, subprocess, sys, time, uuid
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
d = os.path.abspath(sys.argv[1]); win = sys.argv[2]; run = os.path.basename(d); job, w, n = parse_id(run); name = "ctree-hook-" + run
subprocess.run(["docker", "rm", "-f", name], capture_output=True)
subprocess.run(daemon_cmd(d, run, job, name), check=True, capture_output=True)
time.sleep(5)
os.makedirs(d + "/pfs", exist_ok=True)
open(d + "/pfs/prompt.txt", "w").write('Pre-flight check, not a real job. Run exactly this one command and show its output: echo "env:[$DISABLE_COMPACT][$CLAUDE_CODE_AUTO_COMPACT_WINDOW]"')
sid = str(uuid.uuid4()); p = launch(d, job, win, sid, d + "/pfs/prompt.txt", d + "/pfs"); p.wait()
subprocess.run(["docker", "rm", "-f", name], capture_output=True)
print(sid, "exit", open(d + "/pfs/exit").read().strip())
