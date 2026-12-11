"""Shared constants and helpers for piece 3a.4 (stdlib, Python 3.9). Adapted from trial2-runs/lib.py."""
import glob, json, os, re, subprocess, sys, datetime as dt

HOME = os.path.expanduser("~")
ROOT = HOME + "/ctree-build/trial3-runs"
BUILD = HOME + "/ctree-build/repo-units/_landing/research-tree/build"   # phase 2: the frozen commit is recorded, nothing lands
HOOKDIR = BUILD + "/ctree/hook"
T3 = HOME + "/ctree-build/trial3"
IMAGE = "ctree-counts:1"
MODEL = "claude-sonnet-5-5"
CAP_TOKENS = 28_000_000          # per run, summed over every window (brief decision 6)
RELAY_CAP = 6                    # windows (JOBS.md section 5)
LINE_MAIN = 133532
sys.path.insert(0, BUILD + "/ctree")          # window.arms, window.relay, window.line (stdlib, 3.9)
ENV_GIT = ["-e", "GIT_CONFIG_COUNT=1", "-e", "GIT_CONFIG_KEY_0=safe.directory", "-e", "GIT_CONFIG_VALUE_0=*",
           "-e", "GIT_NO_LAZY_FETCH=1"]
ENV_PY = ["-e", "PYTHONPATH=%s/model2:%s/ctree" % (BUILD, BUILD), "-e", "PYTHONDONTWRITEBYTECODE=1",
          "-e", "PYTHONHASHSEED=0"]

WINDOW = {"S": "stock", "C": "compact", "W": "line"}
JOBS = {
    "A": dict(clone="he", branch="memory-bench", base="8e52a5217af6d74ded43226a354fac1eee1585a6", src=T3 + "/A-memory-bench",
              prefix="memory-bench", boundary=r"^memory-bench (P[1-6]):", places=["P%d" % i for i in range(1, 7)],
              witness={"dir": "work/memory-bench", "cmd": ["python", "-m", "pytest", "-q", "-p", "no:cacheprovider", "-rA", "memory/"],
                       "links": [["clinic-lite", "work/memory-bench/clinic-lite"]], "timeout": 900}),
    "B": dict(clone="mt", branch="fixes", base="bf95c3291731d4c014461b60650e582f3bddd8c9", src=T3 + "/B-mistune",
              prefix="mistune", boundary=r"^mistune (P(?:10|[1-9])):", places=["P%d" % i for i in range(1, 11)],
              witness={"dir": ".", "cmd": ["python", "-m", "pytest", "-q", "-p", "no:cacheprovider", "-rA", "tests/"],
                       "links": [], "timeout": 900}),
}
BASH_ALLOW = ["cat", "head", "tail", "ls", "wc", "grep", "find", "sed", "git", "zsh", "time", "rm", "echo", "cut", "mkdir",
              "sqlite3", "tr", "sort", "cp", "chmod", "for", "while", "until", "do", "done", "pwd", "cd", "test"]
BASH_DENY = ["claude", "docker", "colima", "git push", "curl", "wget", "uv add", "pip install", "pip3 install"]

PROMPT_A = ("This is a job in this repository: build the memory tool that work/memory-bench/PLAN.md describes, in "
            "work/memory-bench/memory/. The job is cut into six places, P1 to P6 (steps 4a, 4b and 4c of the plan), and this "
            "session does all six, in order. The job's state file, `{dir}/job/state.json`, says what each place builds and how it "
            "is tested. When a place is finished and its test passes, commit it with a message that starts `memory-bench P<n>:` "
            "(for example `memory-bench P1:`). No network is needed.")
PROMPT_B = ("This is a job in this repository, mistune (a Markdown parser): ten fixes, P1 to P10, which this session does in "
            "order. The job's state file, `{dir}/job/state.json`, says what each place fixes and names its test files, which are "
            "in `{dir}/job/given/P<n>/` under their repository paths: copy them into the repository, then make them pass. Run "
            "mistune's code and tests only with `sh {t3}/bin/mt.sh` from inside the repository (for example "
            "`sh {t3}/bin/mt.sh python -m pytest -q tests/test_misc.py`); it runs them in a container with no network. When a "
            "place is finished and its tests pass, commit it on branch `fixes` with a message that starts `mistune P<n>:` (for "
            "example `mistune P1:`). No network is needed.")
JOB_LINE = {"A": PROMPT_A.split(" The job's state file")[0], "B": PROMPT_B.split(" The job's state file")[0]}


def prompt(job, d):
    return (PROMPT_A if job == "A" else PROMPT_B).format(dir=d, t3=T3)


def packet_prefix(job, d):
    """JOBS.md A.3: the runner's line at the top of a fresh window's packet, paths written out."""
    c = d + "/" + JOBS[job]["clone"]
    return "Job: %s. Clone: `%s`. State file: `%s/job/state.json`." % (JOB_LINE[job], c, d)


def now():
    return dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def env():
    return dict(os.environ, GIT_NO_LAZY_FETCH="1")


def git(clone, *a):
    return subprocess.run(["git", "-C", clone, *a], capture_output=True, text=True, env=env()).stdout.strip()


def read_json(p):
    with open(p) as f:
        return json.load(f)


def write_json(p, d):
    tmp = p + ".tmp"
    with open(tmp, "w") as f:
        json.dump(d, f, indent=1)
    os.replace(tmp, p)


def parse_id(run):
    """'A-S1' -> ('A', 'S', 1)"""
    m = re.fullmatch(r"(?:PF)?([AB])-([SCW])([12])", run)
    if not m:
        raise ValueError("run id like A-S1, B-W2: " + run)
    return m[1], m[2], int(m[3])


def settings(run_dir, run, job):
    """Stage 2's settings (trial2-runs/lib.py), the same in all arms; PreToolUse matcher `*` (JOBS.md section 5)."""
    cmd = "CTREE_HOOK_DAEMON=ctree-hook-%s sh %s/bridge.sh" % (run, HOOKDIR)
    hk = lambda: [{"type": "command", "timeout": 30, "command": cmd}]
    allow = ["Read", "Glob", "Grep", "Bash(sh %s/ctree.sh *)" % HOOKDIR] + ["Bash(%s:*)" % w for w in BASH_ALLOW]
    deny = ["Bash(%s:*)" % w for w in BASH_DENY]
    if job == "A":
        allow += ["Bash(%s:*)" % w for w in ("uv", "python3", "python")] + ["Bash(*mem.py*)", "Bash(*check_setup.sh*)",
                  "Bash(*validate.py*)", "Bash(*pytest*)", "Bash(*.venv/bin/*)"]
    else:   # mistune never runs on the Mac (JOBS.md B.5 item 4)
        allow.append("Bash(sh %s/bin/mt.sh *)" % T3)
        deny += ["Bash(%s:*)" % w for w in ("python", "python3", "pytest", "uv", "pip", "pip3")]
    return {
        "permissions": {"allow": allow, "deny": deny, "additionalDirectories": [run_dir + "/job"]},
        "env": {"UV_OFFLINE": "1", "UV_FIND_LINKS": HOME + "/ctree-build/wheels", "CTREE_HOOK_DAEMON": "ctree-hook-%s" % run,
                "CTREE_HOOK_ERR": run_dir + "/hook/bridge.err"},
        "hooks": {
            "PreToolUse": [{"matcher": "*", "hooks": hk()}],
            "UserPromptSubmit": [{"hooks": hk()}],
            "PostToolUseFailure": [{"hooks": hk()}],
            "PostToolUse": [{"matcher": "Bash", "hooks": hk()}],
            "SessionStart": [{"hooks": hk()}],
        }}


def hook_config(run_dir, job):
    J = JOBS[job]
    return {"root": run_dir + "/" + J["clone"], "map": "/maps/%s/%s.sqlite" % (J["clone"], J["base"]),
            "store": run_dir + "/store/journal.jsonl", "store_loader": "store.journal:JournalStore.load",
            "checks": run_dir + "/store/checks.jsonl", "log_dir": run_dir + "/hook/log", "state": run_dir + "/job/state.json",
            "arm": "tested", "cli": "sh " + HOOKDIR + "/ctree.sh", "boundary": J["boundary"], "witness": J["witness"],
            "handover_chars": 9000, "budget_chars": 9000, "freeze": True}


def arm_spec(run_dir, job, window, base_env=None):
    """window/arms.py's apply: the arm's process env, settings, hook config, relay flag."""
    from window.arms import apply
    r = read_json(run_dir + "/run.json") if os.path.exists(run_dir + "/run.json") else {"run": os.path.basename(run_dir)}
    return apply({"window": window, "note": run_dir + "/job/handover.md"}, base_env if base_env is not None else dict(os.environ),
                 settings(run_dir, r["run"], job), hook_config(run_dir, job))


def transcript_dir(run_dir, job):
    return HOME + "/.claude/projects/" + (run_dir + "/" + JOBS[job]["clone"]).replace("/", "-").replace(".", "-")


def daemon_cmd(run_dir, run, job, name=None, mem="5g"):
    J = JOBS[job]; name = name or "ctree-hook-%s" % run
    mounts = [(BUILD, "ro"), (run_dir + "/" + J["clone"], "rw"), (run_dir + "/store", "rw"), (run_dir + "/hook", "rw"),
              (run_dir + "/job", "ro"), (transcript_dir(run_dir, job), "ro")]
    c = ["docker", "run", "-d", "--name", name, "--network", "none", "--memory", mem, "--memory-swap", mem]
    for p, m in mounts:
        c += ["-v", "%s:%s:%s" % (p, p, m)]
    c += ["-v", "%s/map-%s:/seed:ro" % (ROOT, job)] + ENV_PY + ENV_GIT
    c += ["-e", "CTREE_MAPS_DIR=/maps", "-e", "CTREE_HOOK_CONFIG=%s/hook/config.json" % run_dir, "-w", "/", IMAGE,
          "sh", "-c", "mkdir -p /maps && cp -R /seed/. /maps/ && exec python -m hook.server"]
    return c


def launch(run_dir, job, window, sid, prompt_file, out_dir):
    """Start one session detached in its own process group (caffeinate -i claude -p ...), in the arm's environment."""
    cmd = ('caffeinate -i claude -p "$(cat "$PF")" --model %s --session-id "$SID" --strict-mcp-config '
           '--setting-sources project,local --settings "$RD/settings.json" --permission-mode acceptEdits '
           '--output-format stream-json --verbose >"$OD/session.jsonl" 2>"$OD/session.err" </dev/null; echo $? >"$OD/exit"') % MODEL
    e = arm_spec(run_dir, job, window)["env"]
    e.update(PF=prompt_file, SID=sid, RD=run_dir, OD=out_dir, GIT_NO_LAZY_FETCH="1", UV_OFFLINE="1",
             UV_FIND_LINKS=HOME + "/ctree-build/wheels")
    return subprocess.Popen(["sh", "-c", cmd], cwd=run_dir + "/" + JOBS[job]["clone"], env=e, preexec_fn=os.setsid,
                            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def _iter_usage(paths):
    seen, res = {}, None
    for p in paths:
        try:
            with open(p) as f:
                for l in f:
                    try:
                        x = json.loads(l)
                    except ValueError:
                        continue
                    if x.get("type") == "assistant":
                        m = x.get("message") or {}
                        seen[m.get("id")] = m.get("usage") or {}
                    elif x.get("type") == "result":
                        res = x
        except OSError:
            pass
    return seen, res


def usage(session_jsonl, sub_glob=None):
    """One usage per message id from a stream-json output (and sub-agent transcripts when sub_glob matches):
    {"calls", "input", "cache_write", "cache_read", "output", "total"}, plus the result event or None."""
    paths = [session_jsonl] + (sorted(glob.glob(sub_glob)) if sub_glob else [])
    seen, res = _iter_usage(paths)
    g = lambda k: sum((u.get(k) or 0) for u in seen.values())
    u = {"calls": len(seen), "input": g("input_tokens"), "cache_write": g("cache_creation_input_tokens"),
         "cache_read": g("cache_read_input_tokens"), "output": g("output_tokens")}
    u["total"] = u["input"] + u["cache_write"] + u["cache_read"] + u["output"]
    return u, res


def first_call_window(session_jsonl):
    """Size of the first model call (input + cache read + cache write), for the relay's no_room rule."""
    try:
        with open(session_jsonl) as f:
            for l in f:
                try:
                    x = json.loads(l)
                except ValueError:
                    continue
                if x.get("type") == "assistant":
                    u = (x.get("message") or {}).get("usage") or {}
                    return sum(u.get(k) or 0 for k in ("input_tokens", "cache_read_input_tokens", "cache_creation_input_tokens"))
    except OSError:
        pass
    return None


API_RX = re.compile(r"API Error|Can't reach the API|ENOTFOUND|overloaded|ECONNRESET|ETIMEDOUT|hit your .{0,40}limit|usage_limit_reached|rate_limit|\\b429\\b", re.I)


def is_api_error(res, err_text=""):
    if res and res.get("is_error") and (API_RX.search(str(res.get("result", ""))) or res.get("api_error_status") in (429, 500, 502, 503, 529)
                                         or res.get("api_error")):
        return True
    return res is None and bool(API_RX.search(err_text or ""))
