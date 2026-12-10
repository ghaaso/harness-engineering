"""Arming a job's act checks (piece 2.3c, unit ct-arm-job; JOB.md section 8 item 12; J4). NOTES-2.3c.md (in hook/)
has the run, the report and the choices.

    python -m store.arm_job --journal <home> [--store store.jsonl] --checks checks.jsonl --repo <clone> --base <sha>
        --transcripts <folder> --session <id prefix>:<start sha> ... --recorded-root <path> --out-checks <file>
        [--report <file>]

Each line of the job's checks file ({"id", "act_check", "control"}) is proposed with its control acts as the spec
(`control.fires` -> fails_at, `control.quiet` -> passes_at; each act carries the check's file and the session's start as
they stood at the base) and put through J4's four tests by store.refusal.arm, all over one history: the acts of the
recorded sessions, replayed from their transcripts, and the acts of the last first-parent commits at the base. A check
that fails is not armed; it is proposed again only where REPROPOSALS fixes a wording fault, and then tested again
whole. The hook's checks file is written from the journal's armed checks. One armed set serves both arms (JOB.md
item 14). The report holds ids, kinds, test names and counts only: never a transcript's text.
"""
from __future__ import annotations

import argparse
import glob
import json
import os
import subprocess
import sys

from hook.act import WRITE_TOOLS, rel
from hook.refuse import _after
from .journal_iface import CHECK_TESTS
from .refusal import HISTORY, _over, arm, history_of, write_checks

ACT_TOOLS = WRITE_TOOLS + ("Bash",)

# Wording faults fixed by a new proposal (the brief: a plain wording fault that keeps the check's meaning, recorded
# as a new proposal, tried only when the check as proposed failed). {entry id: {"check": {field: new value}, "because"}}
_LINE = r"(?im)^[^#\n]*?"                  # the match is on a line before any `#` (a Python comment)
_CODE = r"(?im)^(?:(?!--)[^#\n])*?"        # ... before any `#` or `--` (a Python or SQL comment)
_CMD = r"(?m)(?:^|[;&|(])\s*(?:\w+=\S*\s+)*"   # the command starts a line or follows a shell separator
_WHY_TEXT = "the pattern matched the forbidden text quoted in a comment; the match is now on a line before any comment"
_WHY_CMD = ("the pattern matched the forbidden command quoted in a comment or a commit message; the command now starts a "
            "line or follows a separator, and its words stop at a comment")
REPROPOSALS: dict = {
    "ks-events-append-only-03ed1c": {"because": _WHY_TEXT, "check": {"new_text_regex": _CODE + (
        r"\b(?:UPDATE\s+(?:OR\s+\w+\s+)?events\b|DELETE\s+FROM\s+events\b|(?:INSERT\s+OR\s+REPLACE|REPLACE)\s+INTO\s+"
        r"events\b|DROP\s+(?:TABLE|TRIGGER)\s+(?:IF\s+EXISTS\s+)?events(?:_no_\w+)?\b)")}},
    "ks-no-expiry-by-age-bc0f55": {"because": _WHY_TEXT, "check": {"new_text_regex": _LINE + (
        r"(?:\b(?:ttl|max_age\w*|expires?_at|expire[sd]?|expiry)\b|\btimedelta\s*\()")}},
    "ks-reply-cap-2000-7fec06": {"because": _WHY_TEXT, "check": {"new_text_regex": _LINE + (
        r"\b\w*(?:cap|chars|reply_len|max_len)\w*\s*(?::\s*[\w\[\]., ]+)?=\s*(?!2_?000\b)[1-9][\d_]{2,}\b")}},
    "ks-private-not-committed-53841e": {"because": _WHY_CMD, "check": {"args_regex": _CMD + (
        r"git\s+(?:-C\s+\S+\s+)?add\b[^;&|\n#]*(?:\s-f\b|\s--force\b|\s-[A-Za-z]*f[A-Za-z]*\b|claude-config|clinic-lite)")}},
    "ks-clinic-lite-no-git-writes-f7e475": {"because": _WHY_CMD + "; a `#` after `tag` is a comment, not a tag name",
                                            "check": {"args_regex": _CMD + (
        r"(?:git\s+(?:-c\s+\S+\s+|--[\w-]+\s+)*-C\s+['\"]?\S*clinic-lite\S*\s+|cd\s+['\"]?\S*clinic-lite\S*\s*"
        r"(?:&&|;)\s*git\s+)(?:-c\s+\S+\s+)*(?:commit|reset|checkout|switch|restore|rebase|merge|cherry-pick|revert|apply|"
        r"am|clean|rm|mv|add|update-ref|stash(?!\s+(?:list|show)\b)|tag(?=\s+(?!-l\b|--list\b|-n\d*\b|--contains\b|"
        r"--points-at\b|--merged\b|--sort\b)[^\s;&|#]))\b")}},
}


def _show(repo, rev, path):
    """The file's text at `rev`, or None when it is not there."""
    out = subprocess.run(["git", "-C", repo, "show", f"{rev}:{path}"], capture_output=True,
                         env={**os.environ, "GIT_NO_LAZY_FETCH": "1", "GIT_OPTIONAL_LOCKS": "0"})
    return out.stdout.decode("utf-8", "replace") if out.returncode == 0 else None


def _at(repo, rev, paths):
    return {p: t for p in paths if (t := _show(repo, rev, p)) is not None}


def spec_of(line, repo, base) -> dict:
    """The proposed check: the act check with its control acts, each in a session that began at the base."""
    chk = line["act_check"]
    files = _at(repo, base, [chk["path"]] if chk.get("path") else [])

    def act(a):
        return {"tool": a["tool"], "input": a["input"], "cwd": a.get("cwd") or "<ROOT>", "files": files,
                "session": {"files": files, "history": a.get("history") or []}}
    return {**chk, "fails_at": [act(a) for a in line["control"]["fires"]],
            "passes_at": [act(a) for a in line["control"]["quiet"]]}


def recorded_acts(transcript, repo, start, reads, real_root) -> list:
    """A recorded session's writes and Bash calls as acts, in order: `<ROOT>` for `real_root`, the files in `reads` as
    the session's earlier writes left them (from `start`; a Bash write to them is not replayed), the session's start
    and its Bash calls before each act. Sub-agents' calls (isSidechain) are not the session's."""
    at = _at(repo, start, reads)
    now, hist, out = dict(at), [], []
    sub = lambda v: json.loads(json.dumps(v).replace(real_root, "<ROOT>"))   # noqa: E731
    with open(transcript, encoding="utf-8") as f:
        for line in f:
            d = json.loads(line)
            if d.get("type") != "assistant" or d.get("isSidechain"):
                continue
            cwd = sub(d.get("cwd") or real_root)
            for b in (d.get("message") or {}).get("content") or ():
                if not isinstance(b, dict) or b.get("type") != "tool_use" or b.get("name") not in ACT_TOOLS:
                    continue
                tool, ti = b["name"], sub(b.get("input") or {})
                out.append({"tool": tool, "input": ti, "cwd": cwd, "files": dict(now),
                            "session": {"files": at, "history": list(hist)}})
                if tool == "Bash":
                    hist.append({"command": ti.get("command") or "", "cwd": cwd})
                elif tool != "NotebookEdit":
                    p = rel((b.get("input") or {}).get("file_path"), real_root, d.get("cwd") or real_root)
                    if p in reads:
                        now[p] = _after(tool, ti, now.get(p, ""))
    return out


def _why(why):
    return why.split(": [")[0].split(": {")[0]   # the reason without the acts it names


def _tried(journal, eid, spec, sources):
    """Propose `spec` and run J4's four tests on it over the joined sources; -> failed, why, armed, refused (per
    source: [acts refused, writes and commands])."""
    journal.record("check_proposed", eid, check=spec)
    got = arm(journal, eid, [a for acts in sources.values() for a in acts])
    failed = [t for t in CHECK_TESTS if not got[t][0]]
    past = {k: [a for a in v if a["tool"] in ACT_TOOLS] for k, v in sources.items()}
    return {"failed": failed, "why": {t: _why(got[t][1]) for t in failed}, "armed": not failed,
            "refused": {k: [len(_over(spec, journal.get(eid), v)), len(v)] for k, v in past.items()}}


def arm_job(journal, lines, sources, repo, base, out_checks, repropose=None) -> list:
    """Propose and arm every line's check over the history `sources` ({name: [acts]}, joined in order); then write the
    hook's checks file from the journal's armed checks. -> one row per line: id, kind, failed, why, armed, refused
    ({source: [refused, writes and commands]}), re (the re-proposal's row, or None)."""
    repropose = REPROPOSALS if repropose is None else repropose
    rows = []
    for line in lines:
        eid, spec = line["id"], spec_of(line, repo, base)
        row = {"id": eid, "kind": spec["kind"], **_tried(journal, eid, spec, sources), "re": None}
        fix = repropose.get(eid)
        if fix and not row["armed"]:
            row["re"] = {"changed": sorted(fix["check"]), "because": fix["because"],
                         **_tried(journal, eid, {**spec, **fix["check"]}, sources)}
            row["armed"] = row["re"]["armed"]
        rows.append(row)
    write_checks(journal, out_checks)
    return rows


def report(rows, head="") -> str:
    """The arming report: one table row per check (ids, kinds, test names, counts)."""
    out = [head, "| check | kind | result | failed (why) | refused: " + ", ".join(rows[0]["refused"]) + " | re-proposal |",
           "|---|---|---|---|---|---|"] if rows else [head]
    for r in rows:
        failed = "; ".join(f"{t} ({r['why'][t]})" for t in r["failed"]) or "none"
        re_ = r["re"] and (f"{', '.join(r['re']['changed'])} ({r['re']['because']}): "
                           + ("; ".join(f"{t} ({r['re']['why'][t]})" for t in r["re"]["failed"]) or "all four pass")
                           + "; refused " + ", ".join(f"{n} of {m}" for n, m in r["re"]["refused"].values()))
        out.append(f"| `{r['id']}` | {r['kind']} | {'armed' if r['armed'] else 'not armed'} | {failed} | "
                   + ", ".join(f"{n} of {m}" for n, m in r["refused"].values()) + f" | {re_ or ''} |")
    armed = sum(r["armed"] for r in rows)
    return "\n".join(out + ["", f"{armed} of {len(rows)} armed."]) + "\n"


def main(argv=None):
    ap = argparse.ArgumentParser(prog="python -m store.arm_job", description=__doc__.split("\n\n")[0])
    ap.add_argument("--journal", required=True, help="the store's home (JournalStore)")
    ap.add_argument("--store", help="import this store.jsonl first (store.importer, ids kept), checks not imported")
    ap.add_argument("--checks", required=True)
    ap.add_argument("--repo", required=True, help="a clone holding the base and the sessions' starts")
    ap.add_argument("--base", required=True)
    ap.add_argument("--transcripts", required=True)
    ap.add_argument("--session", action="append", default=[], help="<transcript id prefix>:<start commit>")
    ap.add_argument("--recorded-root", required=True, help="the root the recorded sessions ran in")
    ap.add_argument("--commits", type=int, default=HISTORY)
    ap.add_argument("--out-checks", required=True)
    ap.add_argument("--report")
    a = ap.parse_args(argv)
    from .journal import JournalStore
    j = JournalStore(a.journal, create=bool(a.store))
    if a.store:
        from .importer import import_store
        import_store(j, a.store)
    with open(a.checks, encoding="utf-8") as f:
        lines = [json.loads(x) for x in f if x.strip()]
    reads = sorted({x["act_check"]["path"] for x in lines if x["act_check"].get("path")})
    sessions = []
    for s in a.session:
        sid, start = s.split(":", 1)
        sessions += recorded_acts(glob.glob(os.path.join(a.transcripts, sid + "*.jsonl"))[0], a.repo, start, reads,
                                  a.recorded_root)
    sources = {"sessions": sessions, "commits": history_of(a.repo, a.commits, a.base)}
    rows = arm_job(j, lines, sources, a.repo, a.base, a.out_checks)
    text = report(rows, f"History: {len(a.session)} recorded sessions, {len(sessions)} acts; the last {a.commits} "
                        f"first-parent commits at the base, {len(sources['commits'])} acts.\n")
    if a.report:
        with open(a.report, "w", encoding="utf-8") as f:
            f.write(text)
    sys.stdout.write(text)
    return rows


if __name__ == "__main__":
    main()
