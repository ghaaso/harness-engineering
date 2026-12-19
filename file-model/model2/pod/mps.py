"""The sharing service for the small jobs, and its fallback (CP M2, CP 150-155, 312-314; G 8.3).

`start(state)` tries NVIDIA's MPS control daemon and checks that a client attaches. Mode "mps" only if both happen;
otherwise mode "plain" (CP 154: the small jobs run beside the main jobs as plain processes, which take turns on the card,
G 8.1), with the reason. G 8.3: a client that cannot reach the daemon runs without MPS and says nothing, so the attach is
checked from the daemon's side (`get_server_list` names a server once a client has attached). The result goes to
`<state>/mps.json` and the scheduler gives each small job `client_env`. MPS cannot be tried on this PC (Linux only, a
card needed; CP 277-278): only the fallback path ran here, in a container where the daemon's program is absent.

Client settings (CP 150-152): CUDA_MPS_ACTIVE_THREAD_PERCENTAGE (25 % to start; halved by the one-fifth rule),
CUDA_MPS_PINNED_DEVICE_MEM_LIMIT (the device-memory cap), CUDA_MPS_CLIENT_PRIORITY 1 (below normal), and the framework's
per-process fraction as POD_MEM_FRACTION, which the training runtime applies with
torch.cuda.set_per_process_memory_fraction (G 6.5; it binds in both modes). The cap's size is not fixed by the design
(CP 236: "about 8 to 12 GB", an estimate): it is a required argument here, handed back."""
import json
import os
import shutil
import subprocess
import sys
import time

from . import constants as K

CTL = "nvidia-cuda-mps-control"


def client_env(mode, *, thread_pct, mem_limit_gb, card_mem_gb, device="0"):
    if mem_limit_gb is None or card_mem_gb is None:
        raise ValueError("the small jobs' memory cap and the card's memory are required (no default)")
    env = {"POD_MEM_FRACTION": f"{mem_limit_gb / card_mem_gb:.6f}"}
    if mode == "mps":
        env.update({
            "CUDA_MPS_ACTIVE_THREAD_PERCENTAGE": f"{thread_pct:g}",
            "CUDA_MPS_PINNED_DEVICE_MEM_LIMIT": f"{device}={mem_limit_gb:g}G",
            "CUDA_MPS_CLIENT_PRIORITY": str(K.MPS_CLIENT_PRIORITY_BELOW_NORMAL),
        })
    elif mode != "plain":
        raise ValueError(f"unknown mode {mode!r}")
    return env


def _run(argv, inp=None, env=None, timeout=60):
    try:
        r = subprocess.run(argv, input=inp, capture_output=True, text=True, env=env, timeout=timeout)
        return r.returncode, r.stdout + r.stderr
    except (OSError, subprocess.TimeoutExpired) as e:
        return None, repr(e)


def start(state, *, which=shutil.which, run=_run, attach_wait_s=10):
    """-> {'mode': 'mps'|'plain', 'how': ...}. Never raises for a missing daemon: that is the fallback the design names."""
    ctl = which(CTL)
    if ctl is None:
        return {"mode": "plain", "how": f"unknown whether MPS could run: {CTL} is not on the path; plain processes"}
    pipe = os.path.join(state, "mps", "pipe")
    logd = os.path.join(state, "mps", "log")
    os.makedirs(pipe, exist_ok=True)
    os.makedirs(logd, exist_ok=True)
    env = dict(os.environ, CUDA_MPS_PIPE_DIRECTORY=pipe, CUDA_MPS_LOG_DIRECTORY=logd)
    rc, out = run([ctl, "-d"], env=env)
    if rc != 0:
        return {"mode": "plain", "how": f"measured: '{CTL} -d' exit {rc}: {out.strip()[:300]}; plain processes"}
    # one client: a process that touches the card and waits, so the daemon starts a server for it
    client = subprocess.Popen([sys.executable, "-c",
                               "import torch,time; torch.zeros(1, device='cuda'); torch.cuda.synchronize(); time.sleep(5)"],
                              env=env, stdout=subprocess.DEVNULL, stderr=subprocess.STDOUT)
    servers = ""
    t_end = time.time() + attach_wait_s
    while time.time() < t_end:
        rc, servers = run([ctl], inp="get_server_list\n", env=env)
        if rc == 0 and servers.strip():
            break
        time.sleep(0.5)
    client.wait(timeout=60)
    if client.returncode == 0 and servers.strip():
        return {"mode": "mps", "how": f"measured: daemon started, a client attached (server {servers.strip()[:40]})",
                "pipe_dir": pipe, "log_dir": logd}
    run([ctl], inp="quit\n", env=env)
    return {"mode": "plain", "how": f"measured: daemon started but no client attached (client exit {client.returncode}, "
                                    f"servers {servers.strip()[:80]!r}); daemon stopped; plain processes"}


def write(state, result, *, thread_pct, mem_limit_gb, card_mem_gb):
    env = client_env(result["mode"], thread_pct=thread_pct, mem_limit_gb=mem_limit_gb, card_mem_gb=card_mem_gb)
    main_env = {}
    if result["mode"] == "mps":
        # the main job must be a client of the same server too: a process outside MPS is a separate context, and the
        # card takes turns between it and the MPS server (G 8.1), which would undo the sharing. Its share is unlimited.
        pipes = dict(CUDA_MPS_PIPE_DIRECTORY=result["pipe_dir"], CUDA_MPS_LOG_DIRECTORY=result["log_dir"])
        env.update(pipes)
        main_env.update(pipes)
    rec = dict(result, thread_pct=thread_pct, mem_limit_gb=mem_limit_gb, client_env=env, main_env=main_env)
    path = os.path.join(state, "mps.json")
    with open(path + ".tmp", "w", encoding="utf-8") as f:
        json.dump(rec, f, sort_keys=True, indent=1)
    os.replace(path + ".tmp", path)
    return rec
