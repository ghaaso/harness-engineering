"""usage: start_run.py <run> -- start runner.py detached in its own process group under caffeinate -i."""
import os, subprocess, sys
r = sys.argv[1]; D = os.path.expanduser("~/ctree-build/trial2-runs")
out = open("%s/%s/runner.out" % (D, r), "a")
p = subprocess.Popen(["caffeinate", "-i", "python3", D + "/runner.py", r], cwd=D, preexec_fn=os.setsid, stdin=subprocess.DEVNULL, stdout=out, stderr=out)
print(p.pid)
