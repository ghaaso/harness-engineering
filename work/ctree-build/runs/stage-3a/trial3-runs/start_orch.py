import os, subprocess
D = os.path.expanduser("~/ctree-build/trial3-runs")
p = subprocess.Popen(["caffeinate", "-i", "python3", D + "/orch.py"], cwd=D, preexec_fn=os.setsid, stdin=subprocess.DEVNULL,
                     stdout=open(D + "/orch.out", "a"), stderr=subprocess.STDOUT)
print(p.pid)
