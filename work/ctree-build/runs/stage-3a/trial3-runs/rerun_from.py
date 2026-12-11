"""usage: rerun_from.py <run> <k> <tag>  -- put a run back as it stood at window k's start (an API error or outage cut it).
Keeps windows k.. as w<n>-<tag> (not data), their transcripts in <transcript folder>-<tag>; restores the state file, the store
(journal, checks), the hook logs and the place-test cache from w<k>/pre; resets the clone to w<k>'s start commit; removes the
daemon (the runner starts a fresh one), FINISHED, API-ERROR, final.json and the hand-over files of windows k.. . Stdlib, 3.9."""
import glob, os, re, shutil, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

run, k, tag = sys.argv[1], int(sys.argv[2]), sys.argv[3]
job, w, n = parse_id(run)
D = ROOT + "/" + run; C = D + "/" + JOBS[job]["clone"]
wk = "%s/w%d" % (D, k)
before = read_json(wk + "/state.before.json")
start = open(wk + "/start").read().strip()
assert os.path.isdir(wk + "/pre"), "no snapshot in " + wk
subprocess.run(["docker", "rm", "-f", "ctree-hook-" + run], capture_output=True)
td = transcript_dir(D, job)
os.makedirs(td + "-" + tag, exist_ok=True)
for x in sorted(os.listdir(D)):
    m = re.fullmatch(r"w(\d+)", x)
    if not m or int(m[1]) < k:
        continue
    sd = D + "/" + x
    sid = open(sd + "/sid").read().strip() if os.path.exists(sd + "/sid") else None
    for f in (glob.glob("%s/%s*" % (td, sid)) if sid else []):
        shutil.move(f, td + "-" + tag + "/")
    if x != "w%d" % k:
        os.rename(sd, "%s-%s" % (sd, tag))
pre = wk + "/pre"
shutil.copy(pre + "/journal.jsonl", D + "/store/journal.jsonl")
shutil.copy(pre + "/checks.jsonl", D + "/store/checks.jsonl")
shutil.rmtree(D + "/hook/log"); shutil.copytree(pre + "/log", D + "/hook/log")
if os.path.exists(pre + "/placetests.json"):
    shutil.copy(pre + "/placetests.json", D + "/placetests.json")
elif os.path.exists(D + "/placetests.json"):
    os.remove(D + "/placetests.json")
os.rename(wk, "%s-%s" % (wk, tag))
cmds = [["reset", "-q", "--hard", start], ["clean", "-q", "-fd"]]
if job == "A":
    cmds.append(["clean", "-q", "-fdx", "--", "work/memory-bench/memory"])
for cmd in cmds:
    subprocess.run(["git", "-C", C, *cmd], check=True, env=env())
write_json(D + "/job/state.json", before)
for f in ("FINISHED", "API-ERROR", "final.json", "job/handover.md"):
    if os.path.exists(D + "/" + f):
        os.remove(D + "/" + f)
for f in glob.glob(D + "/hook/note-w*.md") + glob.glob(D + "/hook/packet-w*.txt") + glob.glob(D + "/noretry-*"):
    os.remove(f)
print(run, "back at w%d start" % k, start[:10], "head", git(C, "rev-parse", "HEAD")[:10], "dirty", len(git(C, "status", "--porcelain").splitlines()))
