"""`python -m hook` inside the daemon: the hook's JSON on stdin, the hook's JSON (or nothing) on stdout, exit 0.
The config is the JSON file named by CTREE_HOOK_CONFIG. Fails open: any error leaves the tool call to go on."""
import json
import os
import sys


def main():
    try:
        ev = json.loads(sys.stdin.read() or "{}")
        from hook.core import Config, handle
        out = handle(ev, Config.load(os.environ["CTREE_HOOK_CONFIG"]))
    except Exception as e:  # no config, no JSON: the session goes on without the hook
        sys.stderr.write(f"ctree hook: {type(e).__name__}\n")
        return 0
    if out:
        sys.stdout.write(json.dumps(out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
