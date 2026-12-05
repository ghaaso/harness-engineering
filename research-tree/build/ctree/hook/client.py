"""The per-call side of the resident hook (hook.server), run by bridge.sh in the daemon as `python -I <this file>`: the
hook's JSON on stdin goes to the server's socket with this process's environment (the scrubber's secrets) and its start
time (the deadline's start), and the reply goes to stdout. Standard library only, so it starts fast. Exit 0 always;
no server, no reply (fails open, like the one-shot `python -m hook`). `cmd` mode (2.3b) is the session's own
commands and says so when no server answers."""
import json
import os
import socket
import sys
import time


def command(argv):
    """`client.py cmd file|show|against ...`: a session's command; the reply is {"code", "out"}; exit code = code."""
    req = {"cmd": argv[0], "argv": argv[1:], "env": dict(os.environ), "stdin": sys.stdin.read() if argv[0] == "file" else ""}
    try:
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            s.connect(os.environ.get("CTREE_HOOK_SOCKET", "/tmp/ctree-hook.sock"))
            s.sendall(json.dumps(req).encode())
            s.shutdown(socket.SHUT_WR)
            got = json.loads(b"".join(iter(lambda: s.recv(1 << 16), b"")) or b'{"code": 2, "out": "no reply"}')
    except (OSError, ValueError) as e:
        got = {"code": 2, "out": f"ctree: the hook server did not answer ({type(e).__name__})"}
    sys.stdout.write(got["out"] + "\n")
    return got["code"]


def main():
    if sys.argv[1:2] == ["cmd"] and len(sys.argv) > 2:
        return command(sys.argv[2:])
    t = time.time()
    data = sys.stdin.read()
    try:
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            s.connect(os.environ.get("CTREE_HOOK_SOCKET", "/tmp/ctree-hook.sock"))   # hook.server.SOCKET
            s.sendall(json.dumps({"t": t, "env": dict(os.environ), "ev": data}).encode())
            s.shutdown(socket.SHUT_WR)
            out = b"".join(iter(lambda: s.recv(1 << 16), b""))
        sys.stdout.write(out.decode())
    except OSError as e:
        sys.stderr.write(f"ctree hook client: {type(e).__name__}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
