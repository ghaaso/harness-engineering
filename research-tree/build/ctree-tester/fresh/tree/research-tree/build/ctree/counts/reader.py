"""Piece 0.2: read one Claude Code transcript (JSONL) into per-call records.

One record per API call (one assistant message id). See NOTES.md for every field. Standard library only.
Every choice the design leaves open is a named constant or a single function in this file.
"""
import json
import posixpath
import re
from datetime import datetime

# ---- choices the design does not fix (one place each; see NOTES.md "Choices") ----
CHARS_PER_TOKEN = 4  # no tokenizer in the image: a size in tokens is chars // 4
MUTATING_TOOLS = {"Edit", "Write", "NotebookEdit", "MultiEdit"}
MUTATING_WORDS = {"rm", "mv", "cp", "mkdir", "touch", "chmod", "tee"}
MUTATING_GIT = {"commit", "push", "add", "merge", "rebase", "checkout", "reset", "apply", "stash", "cherry-pick"}
SUBCOMMAND_WORDS = {"git", "docker", "npm", "pip", "pip3", "cargo", "gh", "kubectl", "brew", "uv", "make"}
SKIP_WORDS = {"cd", "export", "set", "unset", "source"}
SKIP_PREFIXES = ('{"type":"api-request', '{"type":"data-flow', '{"type":"file-history')  # big lines no count reads
FILE_TOOLS = {"Read", "Edit", "Write", "NotebookEdit", "MultiEdit"}
MAX_WORDS = 6
RESET_RATIO = 0.5  # a call whose window is under this share of the call before it starts a new epoch (a compaction)

_HEREDOC = re.compile(r"<<-?\s*['\"]?(\w+)['\"]?[^\n]*\n.*?\n\s*\1\b", re.S)
_WORD = re.compile(r"^[A-Za-z][\w.+-]*$")
_SUB = re.compile(r"^[a-z][a-z-]*$")
_PATHTOK = re.compile(r"^[\w@%+=:,.~/-]+$")
_EXT = re.compile(r"\.\w{1,6}$")
_FILE = re.compile(r"^[\w.-]+\.(py|js|ts|tsx|jsx|rs|go|md|json|jsonl|yaml|yml|toml|sh|txt|c|h|cpp|java|css|html|sql|lock|cfg|ini|rb|mjs)$")


def tokens_of(chars):
    return chars // CHARS_PER_TOKEN


def segments(cmd):
    """Split a shell command into segments of unquoted words (on ; | & newline). Heredoc bodies are dropped."""
    cmd = _HEREDOC.sub(" ", cmd)
    segs, toks, cur, q, i, n = [], [], [], None, 0, len(cmd)

    def push():
        if cur:
            toks.append("".join(cur))
            cur.clear()

    def cut():
        push()
        if toks:
            segs.append(list(toks))
            toks.clear()

    while i < n:
        c = cmd[i]
        if q:
            if c == q:
                q = None
            elif c == "\\" and q == '"' and i + 1 < n:
                i += 1
                cur.append(cmd[i])
            else:
                cur.append(c)
        elif c in "'\"":
            q = c
        elif c == "\\" and i + 1 < n:
            i += 1
            if cmd[i] != "\n":
                cur.append(cmd[i])
        elif c in " \t\r":
            push()
        elif c in "\n;|&":
            cut()
        else:
            cur.append(c)
        i += 1
    cut()
    return segs


def command_words(cmd):
    """Program names (and the subcommand of git, docker, ...) of every segment; never arguments."""
    out = []
    for seg in segments(cmd):
        t = [x for x in seg if not re.match(r"^\w+=", x)]
        if not t:
            continue
        w = posixpath.basename(t[0])
        if not _WORD.match(w) or w in SKIP_WORDS:
            continue
        if w in SUBCOMMAND_WORDS and len(t) > 1 and _SUB.match(t[1]):
            w = w + " " + t[1]
        out.append(w)
    return out[:MAX_WORDS]


def command_mutates(cmd):
    for w in command_words(cmd):
        p = w.split(" ")
        if p[0] in MUTATING_WORDS or (p[0] == "git" and len(p) > 1 and p[1] in MUTATING_GIT):
            return True
    return False


def norm_path(p, cwd):
    if p.startswith("~/") or p == "~":
        return posixpath.normpath(p)
    if not p.startswith("/") and cwd:
        p = posixpath.join(cwd, p)
    return posixpath.normpath(p)


def command_paths(cmd, cwd):
    """Path-like words of a command, normalised against cwd. This is the 'reference' key of a Bash act."""
    out = []
    for seg in segments(cmd):
        if seg and seg[0] in ("cd", "pushd"):  # a folder you move into is not a reference to what was read there
            continue
        for t in seg:
            t = t.split("=", 1)[1] if t.startswith("-") and "=" in t else t
            if "://" in t or not _PATHTOK.match(t) or t.startswith("-"):
                continue
            if t.startswith(("/", "./", "../", "~/")) or ("/" in t and _EXT.search(t)) or _FILE.match(t):
                out.append(norm_path(t, cwd))
    return out


_NORM = [
    (re.compile(r"\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b"), "<ID>"),
    (re.compile(r"(?:~|\.{0,2})?/[^\s'\"):,]+"), "<P>"),
    (re.compile(r"'[^']*'|\"[^\"]*\""), "<S>"),
    (re.compile(r"\b[0-9a-f]{7,40}\b"), "<H>"),
    (re.compile(r"\d+"), "<N>"),
    (re.compile(r"\s+"), " "),
]


def error_template(text):
    """First informative line of an error result with paths, quotes, hashes and numbers replaced by placeholders."""
    lines = [x.strip() for x in text.splitlines() if x.strip()]
    if not lines:
        return ""
    line = lines[1] if lines[0].startswith("Exit code") and len(lines) > 1 else lines[0]
    for rx, sub in _NORM:
        line = rx.sub(sub, line)
    return line[:160]


def make_act(block, cwd):
    """One tool_use block -> act dict (result fields are filled when the result is paired)."""
    name = block.get("name") or ""
    inp = block.get("input") if isinstance(block.get("input"), dict) else {}
    act = {"id": block.get("id"), "tool": name, "path": None, "range": None, "cmd_words": [], "keys": [],
           "skill": None, "agent_type": None, "server": None, "mut": name in MUTATING_TOOLS,
           "ok": None, "err": None, "result_chars": 0, "result_tok": 0, "ws": 0}
    p = inp.get("file_path") or inp.get("notebook_path") or inp.get("path")
    if name in FILE_TOOLS and isinstance(p, str):
        act["path"] = norm_path(p, cwd)
        act["keys"] = [act["path"]]
        if name == "Read" and ("offset" in inp or "limit" in inp):
            act["range"] = [inp.get("offset"), inp.get("limit")]
    elif name in ("Grep", "Glob"):
        act["path"] = norm_path(p, cwd) if isinstance(p, str) else (norm_path(".", cwd) if cwd else None)
        act["keys"] = [act["path"]] if act["path"] else []
    elif name == "Bash" and isinstance(inp.get("command"), str):
        cmd = inp["command"]
        act["cmd_words"] = command_words(cmd)
        act["keys"] = list(dict.fromkeys(command_paths(cmd, cwd)))
        act["mut"] = command_mutates(cmd)
        act["path"] = act["keys"][0] if act["keys"] else None
    elif name == "WebFetch" and isinstance(inp.get("url"), str):
        act["keys"] = [inp["url"]]
    elif name == "Skill":
        act["skill"] = inp.get("skill")
    elif name in ("Agent", "Task"):
        act["agent_type"] = inp.get("subagent_type")
    if name.startswith("mcp__"):
        act["server"] = name.split("__")[1] if name.count("__") >= 2 else None
    return act


def _text_of(content):
    if isinstance(content, str):
        return content
    if isinstance(content, list):
        return "\n".join(b.get("text", "") for b in content if isinstance(b, dict) and isinstance(b.get("text"), str))
    return ""


def _ts(s):
    return datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()


def _catalog(att, cat):
    t = att.get("type")
    if t == "instructions":
        for f in att.get("files") or []:
            if isinstance(f, dict) and f.get("path"):
                cat[("instruction", norm_path(f["path"], None))] = tokens_of(len(f.get("content") or ""))
    elif t == "skill_listing":
        n = max(1, att.get("skillCount") or len(att.get("names") or []) or 1)
        for s in att.get("names") or []:
            cat[("skill", s)] = tokens_of(len(att.get("content") or "")) // n
    elif t == "agent_listing_delta":
        for s in att.get("addedTypes") or []:
            cat[("agent", s)] = None
    elif t == "mcp_instructions_delta":
        for s in att.get("addedNames") or []:
            cat[("mcp", s)] = None
    elif t == "deferred_tools_delta":
        for s in att.get("addedNames") or []:
            cat[("tool", s)] = None


def compose(calls, packet_tok):
    """Fill call['comp'], call['ws'] and act['ws'] (see NOTES.md). calls are in order, call['n'] is 1-based.

    An item is one tool result. It is in the window from the call after the one that made it. It is 'referred to
    again' at call k if an act of call k or later names one of its keys (REFER: exact normalised path/url match).
    """
    n = len(calls)
    if not n:
        return
    # an epoch ends where the window falls to under RESET_RATIO of the call before; items and own output do not cross it
    resets = [k for k in range(2, n + 1) if calls[k - 1]["window"] < RESET_RATIO * calls[k - 2]["window"]]
    rset, first_reset = set(resets), (resets[0] if resets else n + 1)
    end_of = [n] * (n + 2)  # last call of the epoch that call k belongs to
    for k in range(n, 0, -1):
        end_of[k] = k if k + 1 in rset else (end_of[k + 1] if k < n else n)
    by_key, items = {}, []
    again = [0] * (n + 2)
    dead = [0] * (n + 2)
    own_cum = 0
    catalog = max(0, calls[0]["window"] - packet_tok)
    for k, c in enumerate(calls, 1):
        if k in rset:
            own_cum = 0
        seen = set()
        cws = set()
        for a in c["acts"]:
            aws = set()
            for key in a["keys"]:  # only items still in the window: not made before a compaction that ended their epoch
                aws.update(i for i in by_key.get(key, ()) if k <= end_of[items[i][0]])
            a["ws"] = sum(items[i][1] for i in aws)
            cws |= aws
            seen |= aws
        for i in seen:
            items[i][2] = k
        c["ws"] = sum(items[i][1] for i in cws)
        c["_own_before"] = own_cum
        own_cum += c["out"]  # exact: thinking, text and tool inputs; the usage record is the only count that includes thinking
        for a in c["acts"]:
            if a["result_tok"] and k + 1 <= n:
                items.append([k + 1, a["result_tok"], 0])
                for key in a["keys"]:
                    by_key.setdefault(key, []).append(len(items) - 1)
    for e, tok, last in items:
        if e in rset:  # made just before a compaction: gone
            continue
        end = end_of[e]
        last = min(last, end)
        if last >= e:
            again[e] += tok
            again[last + 1] -= tok
        d0 = max(e, last + 1)
        if d0 <= end:
            dead[d0] += tok
            dead[end + 1] -= tok
    a_run = d_run = 0
    for k, c in enumerate(calls, 1):
        a_run += again[k]
        d_run += dead[k]
        own = c.pop("_own_before")
        c["comp"] = {"catalog": catalog, "packet": packet_tok if k < first_reset else 0,
                     "again": a_run, "dead": d_run, "own": own, "other": 0}
        c["comp"]["other"] = c["window"] - sum(c["comp"].values())


def read_transcript(path, rel, fail):
    """Read one transcript. Returns (meta, calls). `fail` is a Counter of parse failures by kind."""
    helper = "/subagents/" in rel
    parts = rel.split("/")
    folder = parts[0]
    job = folder + "/" + parts[1].removesuffix(".jsonl")  # a job = a main session and its helpers
    msgs, order, results, cat, uses = {}, [], {}, {}, {}
    packet_chars, cwd, sid, agent_kind, last_text_ids = None, None, None, None, set()
    with open(path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            if line.startswith(SKIP_PREFIXES):
                continue
            try:
                o = json.loads(line)
            except ValueError:
                fail["json"] += 1
                continue
            t = o.get("type")
            if t == "assistant":
                m = o.get("message") or {}
                mid = m.get("id")
                if m.get("model") == "<synthetic>":
                    fail["synthetic-skipped"] += 1
                    continue
                u = m.get("usage")
                if not mid or not isinstance(u, dict):
                    fail["assistant-without-id-or-usage"] += 1
                    continue
                cwd = cwd or o.get("cwd")
                sid = sid or o.get("sessionId")
                agent_kind = agent_kind or o.get("attributionAgent")
                if mid not in msgs:
                    msgs[mid] = {"o": o, "blocks": []}
                    order.append(mid)
                msgs[mid]["blocks"].extend(b for b in (m.get("content") or []) if isinstance(b, dict))
            elif t == "user":
                c = (o.get("message") or {}).get("content")
                tr = [b for b in c if isinstance(b, dict) and b.get("type") == "tool_result"] if isinstance(c, list) else []
                for b in tr:
                    results[b.get("tool_use_id")] = b
                if not tr and packet_chars is None and not o.get("isMeta"):
                    packet_chars = len(_text_of(c))
            elif t == "attachment" and isinstance(o.get("attachment"), dict):
                _catalog(o["attachment"], cat)
    calls, seen_results = [], set()
    prev_t = None
    for k, mid in enumerate(order, 1):
        o = msgs[mid]["o"]
        u = o["message"]["usage"]
        i_, cc, cr, out = (u.get("input_tokens") or 0, u.get("cache_creation_input_tokens") or 0,
                           u.get("cache_read_input_tokens") or 0, u.get("output_tokens") or 0)
        try:
            ts = _ts(o["timestamp"])
        except (KeyError, ValueError, TypeError):
            fail["timestamp"] += 1
            ts = prev_t
        acts = []
        for b in msgs[mid]["blocks"]:
            if b.get("type") == "tool_use":
                a = make_act(b, o.get("cwd"))
                r = results.get(a["id"])
                if r is None:
                    a["ok"] = None
                else:
                    seen_results.add(a["id"])
                    txt = _text_of(r.get("content"))
                    a["result_chars"] = len(txt)
                    a["result_tok"] = tokens_of(len(txt))
                    bad = r.get("is_error") is True or (a["tool"] == "Bash" and txt.startswith("Exit code"))
                    a["ok"] = not bad
                    if bad:
                        a["err"] = error_template(txt[:2000])
                acts.append(a)
                for key, name in (("skill", a["skill"]), ("agent", a["agent_type"]), ("mcp", a["server"])):
                    if name:
                        uses[f"{key}:{name}"] = uses.get(f"{key}:{name}", 0) + 1
                uses[f"tool:{a['tool']}"] = uses.get(f"tool:{a['tool']}", 0) + 1
                if a["tool"] == "Read" and a["path"]:
                    uses[f"instruction:{a['path']}"] = uses.get(f"instruction:{a['path']}", 0) + 1
        calls.append({"file": rel, "job": job, "sid": o.get("sessionId") or sid, "agent": o.get("agentId"), "n": k,
                      "msg": mid, "ts": o.get("timestamp"), "t": ts,
                      "gap": None if prev_t is None or ts is None else round(ts - prev_t, 3),
                      "model": o["message"].get("model"), "in": i_, "cc": cc, "cr": cr, "out": out,
                      "window": i_ + cc + cr, "tokens": i_ + cc + cr + out, "acts": acts,
                      "errs": sum(1 for a in acts if a["ok"] is False), "mut": any(a["mut"] for a in acts)})
        prev_t = ts if ts is not None else prev_t
    orphans = sum(1 for r in results if r not in seen_results)
    if orphans:
        fail["tool-result-without-call"] += orphans
    packet_tok = tokens_of(packet_chars or 0)
    compose(calls, packet_tok)
    kind = "main" if not helper else (agent_kind or "helper")
    meta = {"file": rel, "folder": folder, "job": job, "sid": sid, "helper": helper, "kind": kind, "cwd": cwd,
            "n_calls": len(calls), "packet_tok": packet_tok,
            "catalog": [[a, b, c] for (a, b), c in cat.items()], "uses": uses}
    return meta, calls
