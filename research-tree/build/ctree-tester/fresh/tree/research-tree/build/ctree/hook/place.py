"""The entry at the place boundary (piece 2.3b, unit ct-place-entry; JOB.md section 8 items 3, 5, 7, 9, 10, 11, 13, 14).
NOTES-2.3.md has the commands, the prompt, the configs and the choices. Everything here is off unless `Config.arm` is
"tested" or "latest" (both arms run this same code; the arm is read in the gate and the landing alone).

  boundary(...)   a successful Bash `git commit` whose new HEAD subject matches `Config.boundary` ends a place: the place
                  is written to <log_dir>/places.jsonl, the landing starts (invalidation and the witness feed; tested arm
                  only; in a thread in the resident server), and the filing prompt is the reply (the same text in both arms).
  command(...)    `file` (JSON claim on stdin), `show <id>`, `against <id> <because>`, answered by the resident server.
  handover(...)   at a session's first event: the entries the state file names for done places, by the lookup's own
                  delivery (binding whole first, then one headline each), within `Config.handover_chars`.
"""
from __future__ import annotations

import dataclasses
import datetime as dt
import json
import os
import posixpath
import re
import sqlite3
import subprocess
import threading
import time

from counts.reader import segments
from lookup import Candidate, Lookup, Question, Trace
from lookup.deliver import deliver
from lookup.scrub import Scrubber
from lookup.steps import cached
from store.entry import make_gate
from store.feed import WITNESS, on_place_commit
from store.gate_iface import Claim
from store.jsonl import is_binding

BACKGROUND = False      # the resident server sets it: the landing then runs in a thread, after the reply
PROMPT = """[session tree] Place {place} is committed ({short}). Before you go on, file what the next session needs to know about it: one claim per entry, one line each, the detail in `body`. File what you checked or decided, not what you hope.

Write each entry with your Write tool as one JSON object in a file of its own outside the repository (your scratchpad will do), like this:

  {{"kind": "finding", "claim": "one line", "body": "the detail", "places": ["path/or/folder/"], "handles": [["ident", "a_name"]], "trace": ["path/file.py#span-id"]}}

then file it with this command alone on its line, with the file's full path:

  {cli} file /full/path/to/entry.json

kind is one of: decision, finding, dead_end, open_question, convention, fact, defect, trap. `places` and `trace` must name files or folders of this repository. The answer comes with the command or with one of your next steps. An entry that is refused, or that contradicts one already held, is answered with what to change: change it and file it again; to answer a contradiction add "supersedes": [ids] with "because": "...", or "differs": [ids] when both stand. To see one entry by its id:

  {cli} show <id>"""
ALLOWED = {"kind", "claim", "body", "places", "body_only", "handles", "trace", "not_when", "supersedes", "differs",
           "because", "slug"}


def _now():
    return dt.datetime.now(dt.timezone.utc).isoformat(timespec="seconds")


def _path(cfg, name):
    return os.path.join(cfg.log_dir, name)


def _append(path, rec):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "a", encoding="utf-8") as f:
        f.write(json.dumps(rec, sort_keys=True) + "\n")


def _lines(path):
    try:
        with open(path, encoding="utf-8") as f:
            return [json.loads(x) for x in f if x.strip()]
    except (OSError, ValueError):
        return []


def state(cfg) -> dict:
    try:
        with open(cfg.state, encoding="utf-8") as f:
            return json.load(f)
    except (OSError, TypeError, ValueError):
        return {}


def places(cfg) -> list:
    return _lines(_path(cfg, "places.jsonl"))


# ---- the place boundary

def _head(cfg):
    p = subprocess.run(["git", "-C", cfg.root, "log", "-1", "--format=%H%x1f%s%x1f%ct"], capture_output=True, text=True,
                       env={**os.environ, "GIT_OPTIONAL_LOCKS": "0"})
    return p.stdout.strip().split("\x1f") if p.returncode == 0 and p.stdout.count("\x1f") == 2 else None


def _is_commit(command) -> bool:
    return any(s and posixpath.basename(s[0]) == "git" and "commit" in s[1:] for s in segments(command or ""))


def boundary(ev, cfg, rec, now, environ) -> str:
    """The filing prompt when this event is the end of a place, else ''."""
    if ev.get("hook_event_name") != "PostToolUse" or ev.get("tool_name") != "Bash":
        return ""
    if not _is_commit((ev.get("tool_input") or {}).get("command")):
        return ""
    head = _head(cfg)
    m = head and re.search(cfg.boundary, head[1])
    if not m:
        return ""
    sha, sid = head[0], ev.get("session_id") or "nosession"
    before = places(cfg)
    if any(p["commit"] == sha for p in before):
        return ""                                          # the same commit seen again
    log = _lines(_path(cfg, f"{''.join(c for c in str(sid) if c.isalnum() or c == '-')[:64]}.jsonl"))
    prev = max([p["log_n"] for p in before if p["session"] == sid], default=0)
    delivered = list(dict.fromkeys(i for r in log[prev:] for i in r.get("entries") or ()))
    place = m.group(1) if m.groups() else head[1][:20]
    _append(_path(cfg, "places.jsonl"), {"place": place, "commit": sha, "commit_t": dt.datetime.fromtimestamp(
        int(head[2]), dt.timezone.utc).isoformat(timespec="seconds"), "t": _now(), "session": sid,
        "subject": head[1], "log_n": len(log), "delivered": delivered})
    rec["boundary"] = {"place": place, "commit": sha}
    if cfg.arm == "tested":
        args = (cfg, place, sha, sid, delivered, environ)
        from .filing import submit
        submit(_landing, *args)          # the background line (2.8): the landing, then the keyed work after it
    return PROMPT.format(place=place, short=sha[:10], cli=cfg.cli)


def mark_place(cfg, name, commit, sid, environ) -> tuple:
    """FR (the tester): a place recorded by a program at a step boundary, for a commit already in the history, so the
    work's commits stay as the session made them (no commit with a boundary subject is added). The same record as
    boundary() writes, then the same landing. -> (exit code, text)."""
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]{0,63}", str(name or "")):
        return 1, "a place name is letters, digits, dot, dash or underscore"
    p = subprocess.run(["git", "-C", cfg.root, "log", "-1", "--format=%H%x1f%s%x1f%ct", str(commit), "--"],
                       capture_output=True, text=True, env={**os.environ, "GIT_OPTIONAL_LOCKS": "0"})
    head = p.stdout.strip().split("\x1f") if p.returncode == 0 and p.stdout.count("\x1f") == 2 else None
    if not head:
        return 1, f"no commit {commit} in the repository"
    sha = head[0]
    if any(x["commit"] == sha and x["place"] == name for x in places(cfg)):
        return 0, f"place {name} is already recorded at {sha[:10]}"
    _append(_path(cfg, "places.jsonl"), {"place": name, "commit": sha, "commit_t": dt.datetime.fromtimestamp(
        int(head[2]), dt.timezone.utc).isoformat(timespec="seconds"), "t": _now(), "session": sid,
        "subject": head[1], "log_n": 0, "delivered": [], "by": "program"})
    if cfg.arm == "tested":
        from .filing import submit
        submit(_landing, cfg, name, sha, sid, [], environ)
    return 0, f"place {name} recorded at {sha[:10]}"


def _resolve(spec):
    import importlib
    mod, attr = spec.split(":")
    obj = importlib.import_module(mod)
    for a in attr.split("."):
        obj = getattr(obj, a)
    return obj


def _landing(cfg, place, commit, sid, delivered, environ):
    """Invalidation and the witness feed at a place commit, on a journal of its own (a thread must not share the
    server's fold); what happened, or why not, is one line of <log_dir>/landing.jsonl. Never raises."""
    scrub = Scrubber.from_env(environ, root=cfg.root)
    out = {"t": _now(), "place": place, "commit": commit}
    try:
        journal = _resolve(cfg.store_loader)(cfg.store)
        gate = make_gate(cfg.arm, journal, scrub)
        rep = on_place_commit(journal, gate, cfg.root, commit, arm=cfg.arm, delivered=delivered,
                              spec=cfg.witness or WITNESS, checks_path=cfg.checks, witness_run=cfg.witness_run)
        out["report"] = json.loads(scrub(json.dumps(rep, default=list)))
    except Exception as x:
        out["error"] = scrub(f"{type(x).__name__}: {str(x)[:300]}")
    _append(_path(cfg, "landing.jsonl"), out)


# ---- the commands

def _maps(cfg, commit):
    from maps import map_at, refresh_at
    r = subprocess.run(["git", "-C", cfg.root, "rev-parse", "--verify", "-q", f"{commit}^1"], capture_output=True, text=True)
    path = refresh_at(cfg.root, commit, r.stdout.strip()) if r.returncode == 0 else map_at(cfg.root, commit)
    cons = [sqlite3.connect(f"file:{path}?mode=ro", uri=True)]
    if cfg.tree:
        cons.append(sqlite3.connect(f"file:{cfg.tree}?mode=ro", uri=True))
    return cons


def _trace(items, con):
    """lookup.Trace items from the session's "path", "path#span-id" or {"path", "span"}, the hash taken from the map of
    the commit (D7 point 1: the keys are computed by a program from what the entry rests on)."""
    out = []
    for it in items or ():
        path, span = (it.get("path"), it.get("span")) if isinstance(it, dict) else \
            (it.split("#", 1)[0], it) if "#" in it else (it, None)
        h = ""
        if con is not None:
            h = (cached(con, "stable_hash").get(span) if span else cached(con, "blobs").get(path)) or ""
        out.append(Trace(path, h, span))
    return tuple(out)


def _claim(d, job, sid, con):
    odd = set(d) - ALLOWED
    if odd:
        raise ValueError(f"fields not taken: {sorted(odd)}; the entry has {sorted(ALLOWED)}")
    t = lambda k: tuple(d.get(k) or ())
    return Claim(kind=d.get("kind"), claim=d.get("claim"), job=job, session=sid, body=d.get("body") or "",
                 places=t("places"), body_only=bool(d.get("body_only", False)),
                 handles=tuple(tuple(h) for h in t("handles")), trace=_trace(d.get("trace"), con),
                 not_when=t("not_when"), supersedes=t("supersedes"), differs=t("differs"),
                 because=d.get("because") or "", slug=d.get("slug"))


def _say(v, scrub):
    if v.outcome == "filed":
        return 0, f"filed {v.entry} ({v.state})" + (f"; scrubbed: {', '.join(v.scrubbed)}" if v.scrubbed else "")
    if v.outcome == "repeat":
        return 0, f"{v.entry} already holds this ({v.state}); counted as one more confirmation, nothing new filed"
    if v.outcome == "contradicts":
        lines = [f"not filed: it may contradict {len(v.conflicts)} held entr{'y' if len(v.conflicts) == 1 else 'ies'}:"]
        lines += [f"  {c.id} [{c.state}] {scrub(c.claim)}" for c in v.conflicts]
        ids = ", ".join(f'"{c.id}"' for c in v.conflicts)
        lines.append(f'Answer and file again: add "supersedes": [{ids}] with "because": "why", or "differs": [{ids}] '
                     "if both stand.")
        return 1, "\n".join(lines)
    lines = [f"refused ({t}): {w}" for t, w in v.reasons] + [f"  nearest to {n!r}: {', '.join(x) or 'none'}" for n, x in v.nearest]
    return 1, "not filed\n" + "\n".join(lines) if v.outcome == "refused" else f"{v.outcome} {v.entry or ''}"


def command(cfg, store, name, argv, stdin, environ) -> tuple:
    """(exit code, text) of one command; never raises."""
    scrub = Scrubber.from_env(environ, root=cfg.root)
    try:
        if not cfg.arm or not hasattr(store, "_fold"):
            return 2, "no session-tree store is configured here"
        if name == "show" and len(argv) == 1:
            return _show(store, argv[0], scrub)
        gate = make_gate(cfg.arm, store, scrub)
        if name == "against" and len(argv) >= 2:
            v = gate.against(argv[0], "lens", f"lens-{_now()}", " ".join(argv[1:]))
            if v.outcome == "ignored":
                return 1, "no marks against in this arm"
            return (0, f"{argv[0]} is now {v.state}") if v.outcome == "recorded" else _say(v, scrub)
        if name == "file" and not argv and cfg.arm == "tested":     # 2.8: answers at once; hook/filing.py
            from .filing import accept
            return accept(cfg, stdin, scrub)
        if name == "file" and not argv:
            return _file(cfg, store, gate, stdin, scrub)
        if name == "place" and len(argv) in (2, 3):          # FR: the runner's place line (mark_place)
            return mark_place(cfg, argv[0], argv[1], argv[2] if len(argv) == 3 else "program", environ)
        if name == "wait" and not argv:
            from .filing import wait
            wait()
            return 0, "no filing is pending"
        return 2, "usage: file (a JSON entry on stdin) | show <id> | against <id> <because> | place <name> <commit> [session] | wait"
    except Exception as x:
        return 1, scrub(f"{type(x).__name__}: {str(x)[:300]}")


def _show(store, eid, scrub):
    try:
        e, m = store.get(eid), store.marks(eid)
    except KeyError:
        return 1, f"no entry {eid}"
    label = "hint" if e.state == "unconfirmed" else e.state
    out = [f"{e.kind} {e.id} [{label}]" + (f" superseded by {m.superseded_by}" if m.superseded_by else ""),
           scrub(e.claim)]
    if e.body.strip():
        out.append(scrub(e.body.strip()))
    out += [f"places: {', '.join(e.places)}"] if e.places else []
    out += [f"not when: {scrub(x)}" for x in e.not_when]
    if m.due:
        out.append(f"stale: {scrub(m.due[1])}")
    return 0, "\n".join(out)


def _file(cfg, store, gate, stdin, scrub):
    last = (places(cfg) or [None])[-1]
    if last is None:
        return 1, "no place has been committed yet; commit it first (a message that starts with the place's name)"
    try:
        d = json.loads(stdin or "")
        assert isinstance(d, dict)
    except (ValueError, AssertionError):
        return 1, "the entry is one JSON object on stdin"
    cons = _maps(cfg, last["commit"]) if cfg.arm == "tested" else []
    try:
        claim = _claim(d, f"{state(cfg).get('run') or state(cfg).get('job') or 'job'}/{last['place']}", last["session"],
                       cons[0] if cons else None)
        v = gate.file(claim, maps=tuple(cons))
    except (ValueError, TypeError) as x:
        return 1, f"not filed: {scrub(str(x))}"
    finally:
        for c in cons:
            c.close()
    _append(_path(cfg, "filings.jsonl"), {"t": _now(), "place": last["place"], "commit": last["commit"],
                                          "commit_t": last["commit_t"], "session": last["session"],
                                          "outcome": v.outcome, "entry": v.entry, "state": v.state})
    return _say(v, scrub)


# ---- the hand-over at a successor's start

@dataclasses.dataclass
class Hand:
    text: str = ""
    ids: tuple = ()
    overflow: tuple = ()


def handed_ids(cfg) -> list:
    return [e for p in state(cfg).get("places") or () if p.get("status") == "done" for e in p.get("entries") or ()]


def handover(ev, cfg, store, scrub, now) -> Hand:
    """The ids the state file hands over, delivered once per session, at its first event."""
    from .core import _sid
    mark = _path(cfg, f"{_sid(ev)}.handover")
    if os.path.exists(mark):
        return Hand()
    os.makedirs(cfg.log_dir, exist_ok=True)
    open(mark, "w").close()
    cands = []
    for i in dict.fromkeys(handed_ids(cfg)):
        try:
            e = store.get(i)
        except KeyError:
            continue
        if e.state == "superseded":
            continue
        labels = () if is_binding(e) else ("hint",) if e.state == "unconfirmed" else \
            ("stale:marked",) if e.state == "stale" else (e.state,)
        cands.append(Candidate("entry", i, e.places[0] if e.places else None, frozenset({"met_before"}), "place",
                               labels=labels, entry=e))
    if not cands:
        return Hand()
    lk = Lookup(Question("prompt", "", now), tuple(c for c in cands if is_binding(c.entry)),
                tuple(c for c in cands if not is_binding(c.entry)))
    pack = deliver(lk, budget_chars=min(cfg.handover_chars, cfg.budget_chars), scrubber=scrub, session=ev.get("session_id"),
                   log=cfg.outcome_log or _path(cfg, "outcome.jsonl"))
    return Hand(pack.text.strip(), tuple(i.id for i in pack.items), tuple(pack.overflow))
