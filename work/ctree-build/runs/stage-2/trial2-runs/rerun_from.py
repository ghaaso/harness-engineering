"""usage: rerun_from.py <run> <n> <tag>  -- put a run back as it stood at session n's start, for a rerun of n onward.
Restores job/state.json from s<n>/state.before.json, keeps s<n>..s3 as s<k>-<tag> (not data), moves their transcripts
to the run's transcript folder + "-<tag>", resets the clone to session n's start commit (tracked files, untracked files,
and ignored files under the job's folder only), and removes FINISHED / API-ERROR. Stdlib, Python 3.9."""
import glob, os, shutil, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

run, n, tag = sys.argv[1], int(sys.argv[2]), sys.argv[3]
D = ROOT + "/" + run
C = D + "/he"
before = read_json("%s/s%d/state.before.json" % (D, n))
start = before["sessions"][-1]["start"]
assert before["sessions"][-1]["n"] == n, "state.before.json is not session %d's" % n
td = transcript_dir(D)
os.makedirs(td + "-" + tag, exist_ok=True)
for k in range(n, 4):
    sd = "%s/s%d" % (D, k)
    if not os.path.isdir(sd):
        continue
    sid = open(sd + "/sid").read().strip()
    for f in glob.glob("%s/%s*" % (td, sid)):
        shutil.move(f, td + "-" + tag + "/")
    os.rename(sd, "%s-%s" % (sd, tag))
for cmd in (["reset", "-q", "--hard", start], ["clean", "-q", "-fd"], ["clean", "-q", "-fdx", "--", "work/memory-bench/memory"]):
    subprocess.run(["git", "-C", C, *cmd], check=True, env=env())
write_json(D + "/job/state.json", before)
for f in ("FINISHED", "API-ERROR"):
    if os.path.exists(D + "/" + f):
        os.remove(D + "/" + f)
print(run, "back at s%d start" % n, start[:10], "head", git(C, "rev-parse", "HEAD")[:10],
      "dirty", len(git(C, "status", "--porcelain").splitlines()))
