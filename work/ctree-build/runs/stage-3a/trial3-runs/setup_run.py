"""usage: setup_run.py <run> [<dir>]  -- one run's folder (run = A-S1, B-W2, ...): clone, job, store home, armed checks, hook config,
settings. <dir> defaults to ROOT/<run>; the pre-flight uses ROOT/preflight/<name> with the same run id (daemon name follows the id
unless run.json says otherwise)."""
import os, shutil, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

run = sys.argv[1]
job, w, n = parse_id(run)
window = WINDOW[w]
J = JOBS[job]
d = os.path.abspath(sys.argv[2]) if len(sys.argv) > 2 else ROOT + "/" + run
assert not os.path.exists(d + "/run.json"), "already set up: " + d
os.makedirs(d, exist_ok=True)
subprocess.run([ROOT + "/setup_clone_%s.sh" % job, d], check=True)
for sub in ("job", "store", "hook/log", "maps"):
    os.makedirs(d + "/" + sub, exist_ok=True)
st = read_json(J["src"] + "/state-0.json")
st.update(run=run, arm=window, repo=d + "/" + J["clone"])
write_json(d + "/job/state.json", st)
if job == "B":
    shutil.copytree(J["src"] + "/given", d + "/job/given")
open(d + "/job/.start", "w").close()
shutil.copy(J["src"] + "/arm/home/journal.jsonl", d + "/store/journal.jsonl")      # never import_store on it (NOTES-2.3c)
shutil.copy(J["src"] + "/arm/checks-armed.jsonl", d + "/store/checks.jsonl")
write_json(d + "/run.json", {"run": run, "job": job, "arm": window, "window": window, "dir": d, "daemon": "ctree-hook-%s" % run,
                             "clone": d + "/" + J["clone"], "base": J["base"]})
spec = arm_spec(d, job, window, base_env={})
write_json(d + "/hook/config.json", spec["hook"])
write_json(d + "/settings.json", spec["settings"])
os.makedirs(transcript_dir(d, job), exist_ok=True)
print(run, window, d, "transcripts", transcript_dir(d, job))
