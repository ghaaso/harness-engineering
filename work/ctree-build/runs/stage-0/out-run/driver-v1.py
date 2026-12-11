# Piece 0.5 driver (scratch, outside the repository). Resume: skips groups with done/<group>.
import os, subprocess, time, shutil, json, sys
H = os.path.expanduser("~"); R = f"{H}/ctree-build/out-run"; LAND = f"{H}/ctree-build/repo-units/_landing"
MAPS = f"{H}/ctree-build/maps"
for d in ("logs", "done", "names", "replay"): os.makedirs(f"{R}/{d}", exist_ok=True)
def log(*a):
    open(f"{R}/logs/status.txt", "a").write(time.strftime("%FT%TZ", time.gmtime()) + " " + " ".join(map(str, a)) + "\n")
def free_gb(): s = os.statvfs("/"); return s.f_bavail * s.f_frsize / 2**30
def step(tag, args):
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
    return p.returncode, killed
def maps_size(): return int(subprocess.run(["du", "-sk", MAPS], capture_output=True, text=True).stdout.split()[0]) / 2**20
def nmaps(): return sum(len([f for f in fs if f.endswith(".sqlite")]) for _, _, fs in os.walk(MAPS))
P = "-Users-eash-Repos-"
GROUPS = [
  ("E-nomap", ["-Users-eash-adapthome", "-Users-eash-kit2-work-fixed", "-Users-eash-kit2-work-fixed-twin", "-Users-eash-Repos",
               "-private-tmp-claude-501--Users-eash-Repos-harness-engineering-72a17c3b-4b4b-4514-9bc7-d1bef63250d4-scratchpad"]),
  ("A-twin", ["-Users-eash", P + "Twin-ai"]),
  ("B-kit", [P + "bookingdesk", P + "harness-engineering-kit", P + "harness-engineering"]),
  ("C-workrc", ["-Users-eash-work-rc"]),
  ("D-fomi", [P + "fomi-frontend"]),
]
only = sys.argv[1:]
for g, folders in GROUPS:
    if only and g not in only: continue
    if os.path.exists(f"{R}/done/{g}"): continue
    log("GROUP", g, "start free_gb", round(free_gb(), 1), "maps_gb", round(maps_size(), 1), "maps", nmaps())
    for f in folders:
        tag = f"names-{g}-{folders.index(f)}"
        rc, k = step(tag, ["python", "-m", "counts.names_run", "/reader", f"/out/names/{g}-{folders.index(f)}.json", "--only=names,reach", f"--prefix={f}/"])
        if k: break
        log("maps after", tag, "gb", round(maps_size(), 1), "n", nmaps())
    os.makedirs(f"{R}/replay/{g}", exist_ok=True)
    rargs = ["python", "-m", "counts.replay", "run", "/reader", f"/out/replay/{g}", "--transcripts", "/transcripts"] + [f"--folder={f}" for f in folders]
    step(f"replay-{g}", rargs)
    log("GROUP", g, "end maps_gb", round(maps_size(), 1), "maps", nmaps(), "free_gb", round(free_gb(), 1))
    open(f"{R}/done/{g}", "w").write("ok")
    # maps cache is rebuildable: delete after the group unless the next group is B (needs kit maps)
    nxt = g
    if g not in ("E-nomap",) :
        for d in os.listdir(MAPS):
            if g == "A-twin" and d == "harness-engineering-kit": continue
            shutil.rmtree(f"{MAPS}/{d}", ignore_errors=True)
        log("maps cleared; free_gb", round(free_gb(), 1))
log("ALL DONE")
