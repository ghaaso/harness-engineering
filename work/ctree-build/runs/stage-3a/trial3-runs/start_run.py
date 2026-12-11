"""usage: start_run.py <run or folder> -- start runner.py detached in its own process group under caffeinate -i."""
import os, subprocess, sys
r = sys.argv[1]; D = os.path.expanduser("~/ctree-build/trial3-runs")
rd = os.path.abspath(r) if "/" in r else "%s/%s" % (D, r)
out = open(rd + "/runner.out", "a")
p = subprocess.Popen(["caffeinate", "-i", "python3", D + "/runner.py", rd], cwd=D, preexec_fn=os.setsid, stdin=subprocess.DEVNULL, stdout=out, stderr=out)
print(p.pid)
