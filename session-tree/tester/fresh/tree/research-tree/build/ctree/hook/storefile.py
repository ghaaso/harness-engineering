"""The act checks (FORMAT.md's predicate form). The store itself is 1.4's
(`store.jsonl.JsonlStore`, which ignores the `act_check` key). An `act_check` may sit on a store line or in a separate
checks file of lines {"id": ..., "act_check": {...}}."""
from __future__ import annotations

import json


def _lines(path):
    with open(path, encoding="utf-8") as f:
        for n, line in enumerate(f, 1):
            if line.strip():
                try:
                    yield json.loads(line)
                except ValueError as e:
                    raise ValueError(f"{path}:{n}: not JSON ({e.msg})") from None


def checks(*paths):
    """{entry id: act_check} from store lines and checks files (later files win)."""
    out = {}
    for p in paths:
        if p:
            for d in _lines(p):
                if d.get("act_check"):
                    out[d.get("id") or d["entry_id"]] = d["act_check"]
    return out
