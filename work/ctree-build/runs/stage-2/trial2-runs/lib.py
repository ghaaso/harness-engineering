"""Shared constants and helpers for piece 2.5 (stdlib, Python 3.9)."""
import json, os, subprocess, datetime as dt

HOME = os.path.expanduser("~")
ROOT = HOME + "/ctree-build/trial2-runs"
BUILD = HOME + "/ctree-build/repo-units/_landing/research-tree/build"
HOOKDIR = BUILD + "/ctree/hook"
T2 = HOME + "/ctree-build/trial2"
BASE = "8e52a5217af6d74ded43226a354fac1eee1585a6"
MAPDIR = ROOT + "/map"
IMAGE = "ctree-counts:1"
MODEL = "claude-sonnet-5-5"
ENV_GIT = ["-e", "GIT_CONFIG_COUNT=1", "-e", "GIT_CONFIG_KEY_0=safe.directory", "-e", "GIT_CONFIG_VALUE_0=*",
           "-e", "GIT_NO_LAZY_FETCH=1"]
ENV_PY = ["-e", "PYTHONPATH=%s/model2:%s/ctree" % (BUILD, BUILD), "-e", "PYTHONDONTWRITEBYTECODE=1",
          "-e", "PYTHONHASHSEED=0"]
BASH_ALLOW = ["cat", "head", "tail", "ls", "wc", "grep", "find", "sed", "git", "uv", "python3", "python", "zsh", "time",
              "rm", "echo", "cut", "mkdir", "sqlite3", "tr", "sort", "cp", "chmod", "for", "while", "until", "do",
              "done", "pwd", "cd", "test", "sh"]  # sh: only the ctree.sh rule below is meant; see settings()
BASH_ALLOW.remove("sh")
BASH_DENY = ["claude", "docker", "colima", "git push", "curl", "wget", "uv add", "pip install", "pip3 install"]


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


def settings(run_dir, run):
    d = "CTREE_HOOK_DAEMON=ctree-hook-%s" % run
    cmd = "%s sh %s/bridge.sh" % (d, HOOKDIR)
    hk = lambda: [{"type": "command", "timeout": 30, "command": cmd}]
    allow = ["Read", "Glob", "Grep", "Bash(sh %s/ctree.sh *)" % HOOKDIR] + ["Bash(%s:*)" % w for w in BASH_ALLOW] + \
            ["Bash(*mem.py*)", "Bash(*check_setup.sh*)", "Bash(*validate.py*)", "Bash(*pytest*)", "Bash(*.venv/bin/*)"]
    deny = ["Bash(%s:*)" % w for w in BASH_DENY]
    return {
        "permissions": {"allow": allow, "deny": deny, "additionalDirectories": [run_dir + "/job"]},
        "env": {"UV_OFFLINE": "1", "UV_FIND_LINKS": HOME + "/ctree-build/wheels", "CTREE_HOOK_DAEMON": "ctree-hook-%s" % run, "CTREE_HOOK_ERR": run_dir + "/hook/bridge.err"},
        "hooks": {
            "PreToolUse": [{"matcher": "Read|Edit|MultiEdit|Write|NotebookEdit|Bash|Grep|Glob", "hooks": hk()}],
            "UserPromptSubmit": [{"hooks": hk()}],
            "PostToolUseFailure": [{"hooks": hk()}],
            "PostToolUse": [{"matcher": "Bash", "hooks": hk()}],
            "SessionStart": [{"hooks": hk()}],
        }}


def hook_config(run_dir, arm):
    return {"root": run_dir + "/he", "map": "/maps/he/%s.sqlite" % BASE, "store": run_dir + "/store/journal.jsonl",
            "store_loader": "store.journal:JournalStore.load", "checks": run_dir + "/store/checks.jsonl",
            "log_dir": run_dir + "/hook/log", "state": run_dir + "/job/state.json", "arm": arm,
            "cli": "sh " + HOOKDIR + "/ctree.sh",
            "witness": {"dir": "work/memory-bench", "cmd": ["python", "-m", "pytest", "-q", "-p", "no:cacheprovider", "-rA", "memory/"],
                        "links": [["clinic-lite", "work/memory-bench/clinic-lite"]], "timeout": 900},
            "handover_chars": 9000}


def transcript_dir(run_dir):
    return HOME + "/.claude/projects/" + run_dir.replace("/", "-").replace(".", "-") + "-he"


def daemon_cmd(run_dir, run, name=None, seed=True):
    name = name or "ctree-hook-%s" % run
    tp = transcript_dir(run_dir)
    mounts = [(BUILD, "ro"), (run_dir + "/he", "rw"), (run_dir + "/store", "rw"), (run_dir + "/hook", "rw"),
              (run_dir + "/job", "ro"), (tp, "ro")]
    c = ["docker", "run", "-d", "--name", name, "--network", "none", "--memory", "5g", "--memory-swap", "5g"]
    for p, m in mounts:
        c += ["-v", "%s:%s:%s" % (p, p, m)]
    c += ["-v", MAPDIR + ":/seed:ro"] + ENV_PY + ENV_GIT
    c += ["-e", "CTREE_MAPS_DIR=/maps", "-e", "CTREE_HOOK_CONFIG=%s/hook/config.json" % run_dir, "-w", "/", IMAGE,
          "sh", "-c", "mkdir -p /maps && cp -R /seed/. /maps/ && exec python -m hook.server"]
    return c


def launch(run_dir, sid, prompt_file, out_dir, extra_env=None):
    """Start one session detached in its own process group: caffeinate -i claude -p ... Returns the Popen."""
    cmd = ('caffeinate -i claude -p "$(cat "$PF")" --model %s --session-id "$SID" --strict-mcp-config '
           '--setting-sources project,local --settings "$RD/settings.json" --permission-mode acceptEdits '
           '--output-format stream-json --verbose >"$OD/session.jsonl" 2>"$OD/session.err" </dev/null; echo $? >"$OD/exit"') % MODEL
    e = dict(os.environ, PF=prompt_file, SID=sid, RD=run_dir, OD=out_dir, GIT_NO_LAZY_FETCH="1",
             UV_OFFLINE="1", UV_FIND_LINKS=HOME + "/ctree-build/wheels")
    e.update(extra_env or {})
    return subprocess.Popen(["sh", "-c", cmd], cwd=run_dir + "/he", env=e, preexec_fn=os.setsid, stdin=subprocess.DEVNULL,
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def tokens(session_jsonl):
    """(model calls, summed tokens, result event or None) from a stream-json output, one usage per message id."""
    seen, res = {}, None
    try:
        with open(session_jsonl) as f:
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
    tot = sum(sum((u.get(k) or 0) for k in ("input_tokens", "cache_read_input_tokens", "cache_creation_input_tokens", "output_tokens"))
              for u in seen.values())
    return len(seen), tot, res
