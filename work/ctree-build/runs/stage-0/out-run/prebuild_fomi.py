# Piece 0.5 helper (4 Dec, user: "split fomi"). Scratch, outside the repository; runs in ctree-counts:1, network off.
# A 4th container fills the shared maps cache with fomi's maps from out-run/pairs-onecommit.json, walking the list from
# the end, while D-fomi's names step builds the same maps on demand. Prints counts only.
# v2 (08:50 UTC): SQLite writes to the shared folder (virtiofs) measured 5x slower than to Docker's own disk (10.8 s vs
# 2.1 s), so each map is built by the landed map_at into a container-local folder (CTREE_MAPS_DIR), then copied into the
# shared cache under a temporary name and swapped in with os.replace (atomic, as map_at does). The landed code is unchanged.
import json, os, shutil, sys, time, uuid
from maps.core import map_at, MapUnavailable, _out_path

LOCAL = "/localmaps"
KEY = sys.argv[1] if len(sys.argv) > 1 else "/fomi-"  # 08:45: also run with "harness-engineering" for the kit rerun
pairs = json.load(open("/out/pairs-onecommit.json"))
todo = [(r, c) for r in sorted(pairs) if KEY in r for c in pairs[r]]
if sys.argv[2:3] != ["fwd"]: todo.reverse()  # 08:50: a second fomi prebuild walks forward, meeting the first midway
built = cached = unavailable = 0
t0 = time.time()
print("todo", len(todo), flush=True)
for i, (repo, commit) in enumerate(todo, 1):
    s = os.statvfs("/maps")
    if s.f_bavail * s.f_frsize / 2**30 < 42:
        print("STOP disk below 42 GB at", i, flush=True)
        break
    try:
        os.environ["CTREE_MAPS_DIR"] = "/maps"
        dst = _out_path(repo, commit)
        if dst.is_file():
            cached += 1
            continue
        t = time.time()
        os.environ["CTREE_MAPS_DIR"] = LOCAL
        src = map_at(repo, commit)
        if not dst.is_file():  # D-fomi may have written it meanwhile
            dst.parent.mkdir(parents=True, exist_ok=True)
            tmp = dst.with_name(f".{dst.stem}.{uuid.uuid4().hex}.tmp")
            shutil.copyfile(src, tmp)
            os.replace(tmp, dst)
        os.remove(src)
        built += 1
        print(time.strftime("%H:%M:%S"), "built in", round(time.time() - t), "s", flush=True)
    except MapUnavailable:
        unavailable += 1
    if i % 10 == 0:
        print(time.strftime("%H:%M:%S"), "done", i, "built", built, "cached", cached, "unavailable", unavailable, flush=True)
print("END", len(todo), "built", built, "cached", cached, "unavailable", unavailable, "minutes", round((time.time() - t0) / 60, 1), flush=True)
