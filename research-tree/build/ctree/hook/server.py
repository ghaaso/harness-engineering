"""The resident hook (NOTES-1.2.md, "Fixes after the trial"): the daemon's main process. It imports the hook once and
reads the map's index once (lookup.steps keeps it per map file), then answers each hook event on a Unix socket inside
the container; hook/client.py is the per-call side the bridge runs. One event at a time, in arrival order. The reply is
`hook.core.handle`'s, as in the one-shot `python -m hook` (test_server.py). Socket: CTREE_HOOK_SOCKET or SOCKET."""
import json
import os
import socket
import sqlite3
import sys
import time

SOCKET = "/tmp/ctree-hook.sock"   # inside the container (Colima's shared folders are no place for a socket)


def _reply(data):
    from hook.core import Config, command, handle
    req = json.loads(data)
    if req.get("cmd"):          # a session's command (file, show, against), not a hook event
        return json.dumps(command(req, Config.load(os.environ["CTREE_HOOK_CONFIG"])))
    out = handle(json.loads(req.get("ev") or "{}"), Config.load(os.environ["CTREE_HOOK_CONFIG"]),
                 environ=req.get("env"), started=req.get("t"))
    return json.dumps(out) if out else ""


def main():
    from hook import place
    from hook.core import Config
    from lookup.steps import warm
    place.BACKGROUND = True      # the landing at a place commit runs after the reply, in a thread
    t = time.perf_counter()
    cfg = Config.load(os.environ["CTREE_HOOK_CONFIG"])
    if cfg.arm == "tested":      # 2.8: filings left pending by an earlier server go back on the background line
        from hook import filing
        from store.upkeep import idle
        filing.IDLE = lambda: idle(cfg)      # 3a.2: upkeep when the background line has nothing else to do
        filing.resume(cfg)
    for p in filter(None, (cfg.map, cfg.tree)):   # the first event should not pay for the index
        con = sqlite3.connect(f"file:{p}?mode=ro", uri=True)
        try:
            warm(con, store_side=not cfg.code_channels)
        finally:
            con.close()
    path = os.environ.get("CTREE_HOOK_SOCKET", SOCKET)
    if os.path.exists(path):
        os.unlink(path)
    srv = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    srv.bind(path)
    srv.listen(16)
    print(f"ready {time.perf_counter() - t:.1f} s", flush=True)
    while True:
        c, _ = srv.accept()
        with c:
            try:
                c.settimeout(60)
                c.sendall(_reply(b"".join(iter(lambda: c.recv(1 << 16), b""))).encode())
            except Exception as e:   # fail open: this event gets no reply; the next one is served
                sys.stderr.write(f"ctree hook server: {type(e).__name__}\n")


if __name__ == "__main__":
    main()
