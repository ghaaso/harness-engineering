"""The first 20 minutes on the pod (CP M6; spec M5 point 4, M6 point 1, M7).

    python -m pod.first20 facts  --state S --mem-limit-gb G --card-mem-gb 96        # 0:00-0:05, once for the pod
    python -m pod.first20 bench  --state S --plan P --commands C --card N --memory-share-gb G --hidden H
                                                                                       # 0:05-0:20, one per card at once
    python -m pod.first20 decide --state S --plan P --job-facts F [--too-few A ...]  # at 0:20: counts and drops

facts: the card's edition, driver, block count and MIG state; the BF16 matrix rate with FP32 sums, against the computed
full rate (G 2.3); the memory rate; peer-to-peer and an all-reduce's bus bandwidth (G 9.2, 9.6; used only by the queue);
MPS (mps.py); /dev/shm, processors, RAM; whether the profiling counters can be read (G 7.7). Every fact carries how it is
known; what cannot be read is written as unknown, with the reason, never as a value.

bench: the card's main job at micro-batches of 1, 2, 4 and 8 times the fill floor (at least 4 x 188 x 32,768 / h tokens),
a few dozen steps each (`--steps`, required: the design gives no number), reading time per step, tokens a second and the
peak memory the tensors hold (G 6.5). The chosen micro-batch is the largest before time per step grows in proportion to
the batch (G 5.4), within the job's memory share (CP M4). Then the card's small jobs start beside it and its speed is read
again; one-fifth rule (CP 171-172): a fall of more than a fifth halves their thread share; if it still falls, they move
to the queue.

bench reads every counted main job of the card (plan field "count"; card 1: the retriever and the 150 M reader), the
small jobs beside the first of them.

decide: examples per counted job = (slot - its scoring time) x measured rate / tokens per example (CP 322-323, spec M5 point 4);
a slot that cannot hold one pass is flagged for a draw per repository with probabilities kept (CP 323-324). If the
measured speed is under half the planning one (4 times the PC, CP 46), arms drop in the fixed order (constants.py) until
the small lanes fit; arms whose segment holds too few validation questions drop first (spec M7). Never dropped: every job
not in the drop order (model B, the whole forms, both reader sizes)."""
import argparse
import json
import math
import os
import re
import shutil
import subprocess
import sys
import time

from . import constants as K
from . import mps as MPS
from . import plan as P


# ---------------------------------------------------------------- pure rules (tested by hand-worked cases)

def fill_floor_tokens(hidden):
    """CP 315: tokens per micro-batch at least 4 x 188 x 32,768 / h (rounded up to a whole token)."""
    if hidden <= 0:
        raise ValueError("hidden size must be positive")
    return math.ceil(K.FILL_BLOCKS * K.SM_COUNT * K.FILL_CONST / hidden)


def choose_micro_batch(readings, memory_share_bytes):
    """readings: [{'multiple', 'tokens_per_s', 'peak_allocated_bytes'}], one per multiple; an 'oom' key marks a
    micro-batch that did not fit. Walks up the multiples and keeps a larger one while tokens a second still rise (time
    per step grows less than the batch: the card is not yet full, G 5.4) and it fits the memory share. Returns the
    chosen reading. Raises if even the smallest does not fit (no fallback)."""
    rs = sorted(readings, key=lambda r: r["multiple"])
    fits = [r for r in rs if not r.get("oom") and r["peak_allocated_bytes"] <= memory_share_bytes]
    if not rs or not fits or fits[0] is not rs[0]:
        raise ValueError("the smallest micro-batch does not fit the job's memory share")
    chosen = rs[0]
    for r in rs[1:]:
        if r.get("oom") or r["peak_allocated_bytes"] > memory_share_bytes:
            break
        if r["tokens_per_s"] > chosen["tokens_per_s"]:
            chosen = r
        else:
            break  # time per step grew in proportion (or more): the card was full at the smaller batch
    return chosen


def examples_for(slot_s, scoring_s, tokens_per_s, tokens_per_example, pass_examples):
    """CP 322-323. Returns {'count', 'one_pass', 'draw_per_repository'}."""
    for v, n in ((slot_s, "slot_s"), (tokens_per_s, "tokens_per_s"), (tokens_per_example, "tokens_per_example"),
                 (pass_examples, "pass_examples")):
        if v is None or v <= 0:
            raise ValueError(f"{n} must be set and positive")
    if scoring_s is None or scoring_s < 0 or scoring_s >= slot_s:
        raise ValueError("scoring time must be set, and shorter than the slot")
    count = math.floor((slot_s - scoring_s) * tokens_per_s / tokens_per_example)
    one_pass = count >= pass_examples
    return {"count": count, "one_pass": one_pass, "draw_per_repository": not one_pass}


def fifth_rule(alone_tps, beside_tps, already_halved):
    """CP 171-172. -> 'keep' | 'halve' | 'move_to_queue'."""
    if beside_tps >= (1 - K.SPEED_FALL_LIMIT) * alone_tps:
        return "keep"
    return "move_to_queue" if already_halved else "halve"


def speed_ratio(measured_tps, pc_tps):
    """Measured rate over the planning rate (4 times the PC's, CP 46), per main job."""
    if not pc_tps or pc_tps <= 0:
        raise ValueError("the PC's rate of the job is required")
    return measured_tps / (K.PLANNING_SPEEDUP * pc_tps)


def small_lanes_fit(plan, durations_min, dropped):
    """Do the small lanes' remaining jobs, one after another from 0:20, each end by its hard end?"""
    for lane in plan["lanes"]:
        if lane["kind"] != "small":
            continue
        t = plan["jobs_from_min"]
        for j in lane["jobs"]:
            if j["name"] in dropped:
                continue
            if j["name"] not in durations_min:
                raise ValueError(f"no duration for small job {j['name']!r}")
            t += durations_min[j["name"]]
            if t > j["end_min"]:
                return False
    return True


def plan_drops(ratio, fits, too_few=()):
    """ratio: the pod's measured speed over the planning one; fits(dropped_set) -> bool. Returns the dropped list in
    the order dropped. Nothing drops at or above half the planning speed (CP 324, 327: a faster card gives more
    examples, not more arms). Below it: the arms named in too_few first (spec M7), then CP's order, the reference last,
    each only until the rest fits; raises if all droppable jobs are gone and it still does not fit."""
    for a in too_few:
        if a not in K.DROP_ORDER:
            raise ValueError(f"{a!r} is not an arm that can drop")
    if ratio >= K.DROP_BELOW:
        return []
    order = list(too_few) + [a for a in K.DROP_ORDER if a not in too_few]
    dropped = []
    if fits(set(dropped)):
        return dropped
    for a in order:
        dropped.append(a)
        if fits(set(dropped)):
            return dropped
    raise RuntimeError("every arm dropped and the small lanes still do not fit: the slots need recomputing")


# ---------------------------------------------------------------- 0:00-0:05, the pod's facts

def _fact(value, how):
    return {"value": value, "how": how}


def _unknown(why):
    return {"value": None, "how": f"unknown: {why}"}


def _cmd(argv, timeout=60):
    if shutil.which(argv[0]) is None:
        return None, f"{argv[0]} is not on the path"
    try:
        r = subprocess.run(argv, capture_output=True, text=True, timeout=timeout)
        return r.returncode, (r.stdout + r.stderr).strip()
    except (OSError, subprocess.TimeoutExpired) as e:
        return None, repr(e)


def host_facts():
    f = {}
    try:
        st = os.statvfs("/dev/shm")
        size = st.f_blocks * st.f_frsize
        f["dev_shm_bytes"] = _fact(size, "read: statvfs /dev/shm")
        f["dev_shm_at_least_8GB"] = _fact(size >= K.SHM_MIN_BYTES, f"computed: {size} >= {K.SHM_MIN_BYTES}")
    except OSError as e:
        f["dev_shm_bytes"] = _unknown(f"statvfs /dev/shm: {e}")
        f["dev_shm_at_least_8GB"] = _unknown("/dev/shm not readable")
    try:
        f["processors"] = _fact(len(os.sched_getaffinity(0)), "read: sched_getaffinity")
    except AttributeError:
        f["processors"] = _fact(os.cpu_count(), "read: os.cpu_count")
    try:
        with open("/proc/meminfo") as fh:
            m = dict(l.split(":", 1) for l in fh if ":" in l)
        f["ram_bytes"] = _fact(int(m["MemTotal"].split()[0]) * 1024, "read: /proc/meminfo MemTotal")
    except (OSError, KeyError) as e:
        f["ram_bytes"] = _unknown(f"/proc/meminfo: {e}")
    return f


def card_facts():
    f = {}
    rc, out = _cmd(["nvidia-smi", "--query-gpu=index,name,driver_version,mig.mode.current", "--format=csv,noheader"])
    f["cards"] = _fact([[c.strip() for c in l.split(",")] for l in out.splitlines()], "read: nvidia-smi --query-gpu") \
        if rc == 0 else _unknown(out)
    try:
        import torch
        if not torch.cuda.is_available():
            raise RuntimeError("torch sees no card")
        n = torch.cuda.device_count()
        f["sm_count"] = _fact([torch.cuda.get_device_properties(i).multi_processor_count for i in range(n)],
                              "read: torch.cuda.get_device_properties")
        f["bf16_fp32sum_tflops"] = [_bf16_rate(torch, i) for i in range(n)]
        f["memory_rate_gbs"] = [_mem_rate(torch, i) for i in range(n)]
    except Exception as e:  # no card, no driver, no torch: unknown, with the reason
        for k in ("sm_count", "bf16_fp32sum_tflops", "memory_rate_gbs"):
            f[k] = _unknown(f"{type(e).__name__}: {e}")
    rc, out = _cmd(["nvidia-smi", "topo", "-p2p", "p"])
    f["p2p_matrix"] = _fact(out, "read: nvidia-smi topo -p2p p") if rc == 0 else _unknown(out)
    rc, out = _cmd(["dcgmi", "profile", "-l"])
    f["profiling_counters"] = _fact(True, "measured: dcgmi profile -l exit 0") if rc == 0 else \
        _unknown(f"dcgmi profile -l: {out[:200]} (G 7.7: counters need administrator rights); read step times and a trace")
    return f


def _bf16_rate(torch, i, n=8192, reps=20):
    """BF16 product with FP32 sums (reduced-precision reductions off, G 3.4), against the computed full rate G 2.3."""
    torch.backends.cuda.matmul.allow_bf16_reduced_precision_reduction = False
    d = torch.device("cuda", i)
    a = torch.randn(n, n, device=d, dtype=torch.bfloat16)
    b = torch.randn(n, n, device=d, dtype=torch.bfloat16)
    for _ in range(3):
        a @ b
    torch.cuda.synchronize(d)
    t = time.perf_counter()
    for _ in range(reps):
        a @ b
    torch.cuda.synchronize(d)
    tflops = 2 * n ** 3 * reps / (time.perf_counter() - t) / 1e12
    return _fact({"tflops": round(tflops, 1), "of_full_504": round(tflops / 504, 3), "of_full_480": round(tflops / 480, 3)},
                 f"measured: {reps} bf16 products {n}^3, FP32 sums; full rate computed in G 2.3 (504 W / 480 S)")


def _mem_rate(torch, i, nbytes=1 << 30, reps=20):
    d = torch.device("cuda", i)
    x = torch.empty(nbytes, dtype=torch.uint8, device=d)
    y = torch.empty_like(x)
    y.copy_(x)
    torch.cuda.synchronize(d)
    t = time.perf_counter()
    for _ in range(reps):
        y.copy_(x)
    torch.cuda.synchronize(d)
    return _fact(round(2 * nbytes * reps / (time.perf_counter() - t) / 1e9, 1),
                 f"measured: {reps} device copies of {nbytes} bytes, read plus write")


def allreduce_busbw(world, nbytes, iters, backend):
    """Bus bandwidth of an all-reduce over `world` processes (G 9.2: each moves 2(N-1)/N of the data). On the pod:
    backend 'nccl', one process per card. Tested here on processors with 'gloo'. Returns GB/s."""
    import torch.multiprocessing as mp
    port = 29500 + os.getpid() % 1000
    q = mp.get_context("spawn").SimpleQueue()
    mp.start_processes(_ar_worker, args=(world, nbytes, iters, backend, port, q), nprocs=world, join=True,
                       start_method="spawn")
    secs = q.get()
    return 2 * (world - 1) / world * nbytes * iters / secs / 1e9


def _ar_worker(rank, world, nbytes, iters, backend, port, q):
    import torch
    import torch.distributed as dist
    dist.init_process_group(backend, init_method=f"tcp://127.0.0.1:{port}", rank=rank, world_size=world)
    dev = torch.device("cuda", rank) if backend == "nccl" else torch.device("cpu")
    x = torch.ones(nbytes // 4, dtype=torch.float32, device=dev)
    dist.all_reduce(x)
    if backend == "nccl":
        torch.cuda.synchronize(dev)
    dist.barrier()
    t = time.perf_counter()
    for _ in range(iters):
        dist.all_reduce(x)
    if backend == "nccl":
        torch.cuda.synchronize(dev)
    dist.barrier()
    secs = time.perf_counter() - t
    if rank == 0:
        q.put(secs)
    dist.destroy_process_group()


def facts(state, *, mem_limit_gb, card_mem_gb, thread_pct=K.MPS_THREAD_PCT_START):
    f = dict(host_facts())
    f.update(card_facts())
    cards = f["sm_count"]["value"]
    if cards and len(cards) > 1:
        try:
            f["allreduce_busbw_gbs"] = _fact(round(allreduce_busbw(len(cards), 1 << 28, 20, "nccl"), 1),
                                             "measured: 20 all-reduces of 256 MiB, nccl")
        except Exception as e:
            f["allreduce_busbw_gbs"] = _unknown(f"{type(e).__name__}: {e}")
    else:
        f["allreduce_busbw_gbs"] = _unknown("fewer than two cards seen")
    m = MPS.start(state)
    rec = MPS.write(state, m, thread_pct=thread_pct, mem_limit_gb=mem_limit_gb, card_mem_gb=card_mem_gb)
    f["mps"] = _fact(rec["mode"], rec["how"])  # 'how' says measured, or unknown with the reason (mps.py)
    _write_json(os.path.join(state, "facts.json"), f)
    return f


# ---------------------------------------------------------------- 0:05-0:20, one card

BENCH_RE = re.compile(r"^BENCH (\{.*\})\s*$")


def run_bench(argv, micro_tokens, steps, env, timeout_s):
    """Runs a job's bench command once. The command prints one line 'BENCH {json}' with step_s, tokens_per_s and
    peak_allocated_bytes, or 'BENCH {"oom": true}'. Placeholders {micro_tokens} and {steps} are filled in."""
    a = [x.replace("{micro_tokens}", str(micro_tokens)).replace("{steps}", str(steps)) for x in argv]
    r = subprocess.run(a, capture_output=True, text=True, env=dict(os.environ, **env), timeout=timeout_s)
    for line in reversed(r.stdout.splitlines()):
        m = BENCH_RE.match(line)
        if m:
            return json.loads(m.group(1))
    raise RuntimeError(f"bench {a[0]} printed no BENCH line (exit {r.returncode}): {r.stdout[-300:]}{r.stderr[-300:]}")


def bench_card(state, plan, commands, card, *, hidden, memory_share_bytes, steps, timeout_s=900):
    if steps is None or steps <= 0:
        raise ValueError("--steps is required: the design says 'a few dozen' and gives no number")
    if not memory_share_bytes or not hidden:
        raise ValueError("--memory-share-gb and --hidden are required")
    mps_rec = _read_json(os.path.join(state, "mps.json"))
    gpu = plan["cards"][card]["gpu"]
    base_env = {"CUDA_VISIBLE_DEVICES": str(gpu)}
    lanes = P.lane_jobs(plan, card)
    counted = P.counted_jobs(plan, card)  # every counted main job of the card (card 1: the retriever and the 150 M reader)
    if not counted:
        raise ValueError(f"card {card} has no counted main job to bench")
    if not isinstance(hidden, dict):
        hidden = {n: hidden for n in counted}  # one number given: every benched job of the card has that hidden size
    smalls = [ns[0] for k, ns in lanes if k == "small"]
    main_env = dict(base_env, **mps_rec["main_env"])
    jobs = {}
    for job in counted:
        if not (commands.get(job) or {}).get("bench"):
            raise ValueError(f"counted job {job!r} has no bench command: its rate cannot be read")
        if not hidden.get(job):
            raise ValueError(f"no hidden size for counted job {job!r}")
        floor = fill_floor_tokens(hidden[job])
        readings = []
        for m in K.MICRO_MULTIPLES:
            r = run_bench(commands[job]["bench"], m * floor, steps, main_env, timeout_s)
            readings.append(dict(r, multiple=m, micro_tokens=m * floor))
            if r.get("oom"):
                break
        jobs[job] = {"fill_floor_tokens": floor, "readings": readings,
                     "chosen": choose_micro_batch(readings, memory_share_bytes)}
    main = counted[0]  # the small jobs start beside it at 0:20: the reading beside them is its
    chosen = jobs[main]["chosen"]
    out = {"card": card, "main": main, "fill_floor_tokens": jobs[main]["fill_floor_tokens"],
           "readings": jobs[main]["readings"], "chosen": chosen, "jobs": jobs,
           "thread_pct": mps_rec["thread_pct"], "small": smalls, "beside": []}
    pct, halved = mps_rec["thread_pct"], False
    while smalls:
        env = dict(base_env, **mps_rec["client_env"])
        if mps_rec["mode"] == "mps":
            env["CUDA_MPS_ACTIVE_THREAD_PERCENTAGE"] = f"{pct:g}"
        procs = [subprocess.Popen([x.replace("{micro_tokens}", "0").replace("{steps}", "0")
                                   for x in commands[s]["bench_beside"]], env=dict(os.environ, **env),
                                  stdout=subprocess.DEVNULL, stderr=subprocess.STDOUT, start_new_session=True)
                 for s in smalls]
        try:
            r = run_bench(commands[main]["bench"], chosen["micro_tokens"], steps, main_env, timeout_s)
        finally:
            for p in procs:
                os.killpg(p.pid, 9)
                p.wait()
        action = fifth_rule(chosen["tokens_per_s"], r["tokens_per_s"], halved)
        out["beside"].append({"thread_pct": pct, "tokens_per_s": r["tokens_per_s"], "action": action})
        if action == "keep":
            break
        if action == "halve":
            pct, halved = pct / 2, True
            continue
        _add_to_queue(state, smalls)
        break
    out["thread_pct"] = pct
    os.makedirs(os.path.join(state, "speed"), exist_ok=True)
    _write_json(os.path.join(state, "speed", f"card-{card}.json"), out)
    return out


def _add_to_queue(state, names):
    path = os.path.join(state, "queue-added.json")
    cur = _read_json(path) if os.path.exists(path) else []
    _write_json(path, cur + [n for n in names if n not in cur])


# ---------------------------------------------------------------- 0:20, counts and drops

def decide(state, plan, job_facts, too_few=()):
    """job_facts: job -> {pc_tokens_per_s, tokens_per_example, scoring_s, pass_examples} for main jobs, and
    {duration_min} at the measured speed for small jobs. Speeds come from speed/card-*.json."""
    speeds = {}
    for card in plan["cards"]:
        p = os.path.join(state, "speed", f"card-{card}.json")
        if os.path.exists(p):
            s = _read_json(p)
            speeds.update({n: r["chosen"]["tokens_per_s"] for n, r in s["jobs"].items()})
    missing = [n for n in P.counted_jobs(plan) if n not in speeds]
    if missing:
        raise RuntimeError(f"no rate read at 0:05-0:20 for counted job(s) {missing}: bench did not read them")
    minute_s = 60
    counts, ratios = {}, {}
    for job, tps in speeds.items():
        jf = job_facts.get(job)
        if jf is None:
            raise ValueError(f"no job facts for {job!r}")
        j = plan["jobs"][job]
        counts[job] = examples_for((j["end_min"] - j["start_min"]) * minute_s, jf["scoring_s"], tps,
                                   jf["tokens_per_example"], jf["pass_examples"])
        ratios[job] = speed_ratio(tps, jf["pc_tokens_per_s"])
    ratio = min(ratios.values())
    durations = {n: job_facts[n]["duration_min"] for n, j in plan["jobs"].items()
                 if j["lane_kind"] == "small" and n in job_facts}
    dropped = plan_drops(ratio, lambda d: small_lanes_fit(plan, durations, d), too_few)
    out = {"counts": counts, "speed_ratio_by_job": ratios, "speed_ratio_pod": ratio, "dropped": dropped}
    _write_json(os.path.join(state, "decide.json"), out)
    _write_json(os.path.join(state, "dropped.json"), dropped)
    return out


def _read_json(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def _write_json(path, obj):
    with open(path + ".tmp", "w", encoding="utf-8") as f:
        json.dump(obj, f, sort_keys=True, indent=1)
    os.replace(path + ".tmp", path)


def main(argv=None):
    ap = argparse.ArgumentParser(description="the first 20 minutes on the pod")
    ap.add_argument("step", choices=["facts", "bench", "decide"])
    ap.add_argument("--state", required=True)
    ap.add_argument("--plan")
    ap.add_argument("--commands")
    ap.add_argument("--card")
    ap.add_argument("--hidden", nargs="+", help="one hidden size for the card's benched jobs, or JOB=H for each")
    ap.add_argument("--memory-share-gb", type=float)
    ap.add_argument("--steps", type=int)
    ap.add_argument("--mem-limit-gb", type=float)
    ap.add_argument("--card-mem-gb", type=float)
    ap.add_argument("--job-facts")
    ap.add_argument("--too-few", nargs="*", default=[])
    a = ap.parse_args(argv)
    os.makedirs(a.state, exist_ok=True)
    if a.step == "facts":
        r = facts(a.state, mem_limit_gb=a.mem_limit_gb, card_mem_gb=a.card_mem_gb)
    elif a.step == "bench":
        plan = P.load(a.plan)
        h = a.hidden or []
        hidden = int(h[0]) if len(h) == 1 and "=" not in h[0] else {k: int(v) for k, v in (x.split("=", 1) for x in h)}
        r = bench_card(a.state, plan, _read_json(a.commands), a.card, hidden=hidden,
                       memory_share_bytes=a.memory_share_gb * 1e9 if a.memory_share_gb else None, steps=a.steps)
    else:
        r = decide(a.state, P.load(a.plan), _read_json(a.job_facts), a.too_few)
    print(json.dumps(r, sort_keys=True, default=str))


if __name__ == "__main__":
    sys.exit(main())
