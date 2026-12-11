# Piece 0.5 driver v2 (4 Dec; v1 kept as driver-v1.py). Scratch, outside the repository.
# One commit per transcript (names_run --one-commit, build bd03bc09); groups side by side, at most 3 containers.
# Resume: cd ~/ctree-build && nohup python3 -c 'import os; os.setsid(); os.execvp("caffeinate", ["caffeinate", "-i", "python3", "out-run/driver.py"])' > out-run/logs/driver.log 2>&1 < /dev/null &
# It skips groups with done/<group>. Per-act names outputs of v1 are kept in names/percommit/ as a comparison.
import os, subprocess, time, shutil, threading, sys
from concurrent.futures import ThreadPoolExecutor
H = os.path.expanduser("~"); R = f"{H}/ctree-build/out-run"; LAND = f"{H}/ctree-build/repo-units/_landing"
MAPS = f"{H}/ctree-build/maps"
for d in ("logs", "done", "names", "replay"): os.makedirs(f"{R}/{d}", exist_ok=True)
LOCK = threading.Lock()
def log(*a):
    with LOCK:
        open(f"{R}/logs/status.txt", "a").write(time.strftime("%FT%TZ", time.gmtime()) + " " + " ".join(map(str, a)) + "\n")
def free_gb(): s = os.statvfs("/"); return s.f_bavail * s.f_frsize / 2**30
def step(tag, args):
    subprocess.run(["docker", "rm", "-f", f"ctree-{tag}"], capture_output=True)  # a leftover from a stopped run
    cmd = ["docker", "run", "--rm", "--name", f"ctree-{tag}", "--network", "none", "-v", f"{LAND}:/w", "-w", "/w",
           "-v", "/Users/eash/Repos:/Users/eash/Repos:ro", "-v", "/Users/eash/work-rc:/Users/eash/work-rc:ro",
           "-v", f"{MAPS}:/maps", "-v", f"{H}/.claude/projects:/transcripts:ro", "-v", f"{R}/reader:/reader:ro", "-v", f"{R}:/out",
           "-e", "PYTHONPATH=/w/research-tree/build/model2:/w/research-tree/build/ctree", "-e", "PYTHONDONTWRITEBYTECODE=1",
           "-e", "GIT_CONFIG_COUNT=1", "-e", "GIT_CONFIG_KEY_0=safe.directory", "-e", "GIT_CONFIG_VALUE_0=*",
           "ctree-counts:1"] + args
    t0 = time.time(); killed = False
    with open(f"{R}/logs/{tag}.log", "w") as lf:
        p = subprocess.Popen(cmd, stdout=lf, stderr=subprocess.STDOUT)
        while p.poll() is None:
            time.sleep(15)
            if free_gb() < 42 and not killed:
                killed = True; subprocess.run(["docker", "kill", f"ctree-{tag}"], capture_output=True)
                log("DISKGUARD killed", tag, "free_gb", round(free_gb(), 1))
    log("STEP", tag, "exit", p.returncode, "seconds", int(time.time() - t0), "diskguard" if killed else "", "free_gb", round(free_gb(), 1))
    return p.returncode == 0 and not killed
def maps_size(): return int(subprocess.run(["du", "-sk", MAPS], capture_output=True, text=True).stdout.split()[0]) / 2**20
def nmaps(): return sum(len([f for f in fs if f.endswith(".sqlite")]) for _, _, fs in os.walk(MAPS))
P = "-Users-eash-Repos-"
# (done marker, names output base, folders, run the replay). The replay already uses one commit per session, so
# A-twin's replay stands; only its names counts are run again, under the same rule as the other groups.
GROUPS = [
  ("B-kit", "B-kit", [P + "bookingdesk", P + "harness-engineering-kit", P + "harness-engineering"], True),
  ("C-workrc", "C-workrc", ["-Users-eash-work-rc"], True),
  ("D-fomi", "D-fomi", [P + "fomi-frontend"], True),
  ("A-twin-1c", "A-twin", ["-Users-eash", P + "Twin-ai"], False),
]
def run_group(g, base, folders, replay):
    log("GROUP", g, "start free_gb", round(free_gb(), 1), "maps_gb", round(maps_size(), 1), "maps", nmaps())
    ok = True
    for i, f in enumerate(folders):
        tag = f"names-{g}-{i}"
        ok = step(tag, ["python", "-m", "counts.names_run", "/reader", f"/out/names/{base}-{i}.json",
                        "--only=names,reach", f"--prefix={f}/", "--one-commit"]) and ok
        log("maps after", tag, "gb", round(maps_size(), 1), "n", nmaps())
        if free_gb() < 42: break
    if replay and free_gb() >= 42:
        os.makedirs(f"{R}/replay/{g}", exist_ok=True)
        ok = step(f"replay-{g}", ["python", "-m", "counts.replay", "run", "/reader", f"/out/replay/{g}",
                                  "--transcripts", "/transcripts"] + [f"--folder={f}" for f in folders]) and ok
    elif replay: ok = False
    log("GROUP", g, "end", "ok" if ok else "INCOMPLETE", "maps_gb", round(maps_size(), 1), "maps", nmaps(), "free_gb", round(free_gb(), 1))
    if ok: open(f"{R}/done/{g}", "w").write("ok")
    return ok
# Remove half-built maps from a stopped run, only when no other ctree container (another driver, the fomi prebuild)
# may be writing one.
busy = subprocess.run(["docker", "ps", "--format", "{{.Names}}"], capture_output=True, text=True).stdout.split()
if not any(n.startswith("ctree-") for n in busy):
    for root, _, fs in os.walk(MAPS):
        for f in fs:
            if f.endswith(".tmp"): os.remove(os.path.join(root, f))
only = sys.argv[1:]  # e.g. `driver.py D-fomi`: run only these groups (4 Dec: rerun groups killed for memory)
todo = [x for x in GROUPS if not os.path.exists(f"{R}/done/{x[0]}") and (not only or x[0] in only)]
log("DRIVER v2 start; groups", ",".join(x[0] for x in todo), "free_gb", round(free_gb(), 1), "maps", nmaps())
with ThreadPoolExecutor(max_workers=3) as ex:
    results = list(ex.map(lambda x: run_group(*x), todo))
if all(os.path.exists(f"{R}/done/{x[0]}") for x in GROUPS):  # not just this run's groups: another may still run
    shutil.rmtree(MAPS, ignore_errors=True)  # every count is written; the cache is rebuildable
    log("ALL DONE; maps cleared; free_gb", round(free_gb(), 1))
else:
    log("STOPPED with groups incomplete; maps kept for the resume")
