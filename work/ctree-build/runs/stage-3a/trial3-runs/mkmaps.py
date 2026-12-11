"""usage: mkmaps.py <job A|B> <clone>  -- build the map at the job's base in the image (network off) into ROOT/map-<job>/<clone name>/."""
import os, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *
job, clone = sys.argv[1], os.path.abspath(sys.argv[2])
J = JOBS[job]; out = "%s/map-%s" % (ROOT, job)
os.makedirs(out, exist_ok=True)
code = "from maps import map_at; print(map_at('%s','%s'))" % (clone, J["base"])
t = time.time()
r = subprocess.run(["docker", "run", "--rm", "--network", "none", "--memory", "5g", "-v", BUILD + ":" + BUILD + ":ro", "-v", clone + ":" + clone + ":ro",
                    "-v", out + ":/maps", "-e", "CTREE_MAPS_DIR=/maps"] + ENV_PY + ENV_GIT + [IMAGE, "python", "-c", code],
                   capture_output=True, text=True)
print(r.returncode, r.stdout.strip(), r.stderr[-300:], "%.1f s" % (time.time() - t))
