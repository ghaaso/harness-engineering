"""usage: setup_run.py <dir> <run> <arm>  -- one run's folder: clone, job, store home, checks, hook config, settings."""
import os, shutil, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib import *

d, run, arm = sys.argv[1:4]
d = os.path.abspath(d)
os.makedirs(d, exist_ok=True)
subprocess.run([ROOT + "/setup_clone.sh", d], check=True)
for sub in ("job", "store", "hook/log", "maps"):
    os.makedirs(d + "/" + sub, exist_ok=True)
st = read_json(T2 + "/state-0.json")
st.update(run=run, arm=arm, repo=d + "/he")
write_json(d + "/job/state.json", st)
open(d + "/job/.start", "w").close()
shutil.copy(HOME + "/ctree-build/arm-2.3c/home/journal.jsonl", d + "/store/journal.jsonl")
write_json(d + "/hook/config.json", hook_config(d, arm))
write_json(d + "/settings.json", settings(d, run))
write_json(d + "/run.json", {"run": run, "arm": arm, "dir": d, "daemon": "ctree-hook-%s" % run})
os.makedirs(transcript_dir(d), exist_ok=True)
code = ("from store.journal import JournalStore; from store.refusal import write_checks; "
        "print('checks lines', write_checks(JournalStore('%s/store'), '%s/store/checks.jsonl'))" % (d, d))
subprocess.run(["docker", "run", "--rm", "--network", "none", "-v", BUILD + ":" + BUILD + ":ro", "-v", d + "/store:" + d + "/store"]
               + ENV_PY + [IMAGE, "python", "-c", code], check=True)
