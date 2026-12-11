"""Count 4 (BINDING.md sections 1, 2 and 4): acts against binding entries in the 12 sessions, by the owner's checks and by the armed set.
In ctree-counts:1, network off. Ids and labels only. Writes out/bind-<run>.json."""
import json, os, posixpath, re, shutil, subprocess, sys, tempfile
from collections import Counter, defaultdict
from common import *
import count17 as C
from counts.reader import read_transcript, segments
from hook.act import WRITE_TOOLS, edit_text, rel
from hook.refuse import fires, any_glob
from lookup import Act, lookup
from lookup.scrub import Scrubber
from store.jsonl import JsonlStore
from maps import span_ids
import sqlite3

STORE = f"{H}/trial2/store.jsonl"
SETS = {"owner": f"{H}/trial2/checks.jsonl", "armed": f"{H}/arm-2.3c/checks-armed.jsonl"}
JUDGED = set(WRITE_TOOLS) | {"Bash"}
READ_CMDS = {"cat", "head", "sed", "nl", "less", "bat", "tail", "awk", "grep", "rg", "wc"}


def git(*a, cwd=None):
    return subprocess.run(["git", *a], check=True, capture_output=True, text=True, cwd=cwd).stdout


def sub(v, a, b):
    return json.loads(json.dumps(v).replace(a, b))


def step_unclear(chk, tool, ti, cwd, root):
    """New kinds, rule step 4: a Bash call names the check's file in a way that cannot be resolved (and is not a plain rm/mv)."""
    if tool != "Bash" or chk["kind"] not in ("removes_text", "one_step"):
        return False
    cmd = ti.get("command") or ""
    base = posixpath.basename(chk["path"])
    return C.unnameable(cmd) and C.mentioned(base, cmd)


def read_cover(tool, ti, cwd, root, tpath, rng):
    """Does this earlier act read traced file tpath, covering lines rng=(a,b) (None = whole file / any read)?"""
    if tool == "Read":
        if rel(ti.get("file_path"), root, cwd) != tpath:
            return False
        off, lim = ti.get("offset"), ti.get("limit")
        if rng is None or (off is None and lim is None):
            return True
        a = off or 1
        b = a + (lim or 2000) - 1
        return a <= rng[0] and b >= rng[1]
    if tool != "Bash":
        return False
    cmd = ti.get("command") or ""
    base = posixpath.basename(tpath)
    if not C.mentioned(base, cmd):
        return False
    if rng is None:
        return True
    for seg in segments(cmd):
        t = [x for x in seg if not re.match(r"^\w+=", x)]
        if not t or posixpath.basename(t[0]) not in READ_CMDS or not any(base in x for x in t):
            continue
        prog = posixpath.basename(t[0])
        if prog == "sed":
            m = re.search(r"(\d+),(\d+)p", " ".join(t))
            if m and int(m[1]) <= rng[0] and int(m[2]) >= rng[1]:
                return True
            if not m:
                return True
        elif prog == "head":
            m = re.search(r"-n?\s*(\d+)", " ".join(t))
            if not m or int(m[1]) >= rng[1]:
                return True
        elif prog in ("grep", "rg"):
            return True     # no range given: counts when it names the file (BINDING.md section 6)
        else:
            return True
    return False


def main():
    only = sys.argv[1:] or RUNS
    store = JsonlStore.load(STORE)
    sets = {k: {json.loads(l)["id"]: json.loads(l)["act_check"] for l in open(p)} for k, p in SETS.items()}
    from store.jsonl import load as load_entries
    ents = {e.id: e for e in load_entries(STORE)}
    con = sqlite3.connect(f"file:{R}/map/he/{BASE}.sqlite?mode=ro", uri=True)
    sid2 = span_ids(con)                                       # {map id: (stable id, hash)}
    lines_of = {st: (a, b) for sid, (st, h) in sid2.items() for (a, b) in [con.execute("SELECT start_line, end_line FROM spans WHERE id=?", (sid,)).fetchone()]}
    for run in only:
        real = f"{R}/{run}/he"
        res = {"run": run, "arm": ARM[run], "sessions": {}}
        for s in sessions(run):
            sid, n, start = s["sid"], s["n"], s["start"]
            tmp = tempfile.mkdtemp(prefix="bind-")
            root = f"{tmp}/clone"
            git("clone", "-q", "--shared", "--no-checkout", real, root)
            git("-C", root, "checkout", "-q", start, "--", "work/memory-bench")
            path = f"/t/{run}/{sid}.jsonl"
            meta, calls = read_transcript(path, f"{run}/{sid}.jsonl", Counter())
            uses, errs, first_ts, last_ts = C.raw_pass(path)
            hook = jl(f"{R}/{run}/hook/log/{sid}.jsonl")
            seq = [a["id"] for c in calls for a in c["acts"]]
            scrub = Scrubber.from_env({}, root=root)
            history, prev_acts, rows = [], [], []
            for aid in seq:
                u = uses[aid]
                tool, ti0, cwd0 = u["name"], u["input"], u["cwd"]
                if tool not in JUDGED:
                    continue
                ti, cwd = sub(ti0, real, root), (cwd0 or real).replace(real, root)
                ok = errs.get(aid) is False
                # binding by the lookup over the base map and trial2/store.jsonl (BINDING.md section 1 step 2)
                act, binding = None, []
                if tool == "Bash":
                    if rel(cwd, root) is not None or posixpath.normpath(cwd) == posixpath.normpath(root):
                        act = Act("command", root, C.utc(u["ts"]), command=ti.get("command") or "", cwd=cwd)
                else:
                    p = rel(ti.get("notebook_path") if tool == "NotebookEdit" else ti.get("file_path"), root, cwd)
                    if p:
                        act = Act("edit", root, C.utc(u["ts"]), path=p, text=edit_text(tool, ti))
                lerr = None
                if act is not None:
                    try:
                        binding = [c.id for c in lookup(act, store, con, scrubber=scrub).binding if c.what == "entry"]
                    except Exception as ex:
                        lerr = type(ex).__name__
                row = {"id": aid, "tool": tool, "ts": u["ts"], "ran": ok, "binding": binding, "lookup_error": lerr, "v": {}}
                for setname, checks in sets.items():
                    vs = {}
                    for eid, chk in checks.items():
                        if chk["kind"] in ("write_path", "command", "append_only"):
                            J = C.Judge(checks, root, "")
                            v = J.verdict(chk, tool, ti, cwd)[0]
                        else:
                            try:
                                v = "against" if fires(chk, ents[eid], tool, ti, root, cwd, {"start": start, "history": history}) else \
                                    ("unclear" if step_unclear(chk, tool, ti, cwd, root) else "in_line")
                            except Exception as ex:
                                v = "error:" + type(ex).__name__
                        vs[eid] = v
                    row["v"][setname] = vs
                # route facts: delivered before (this session's hook lines up to the act) and read before
                dl = set()
                for l in hook:
                    if l["t"] <= (C.utc(u["ts"]) .strftime("%Y-%m-%dT%H:%M:%S.%f")[:23]) + "Z" or l.get("tool_use_id") == aid:
                        dl |= set(l.get("delivered") or []) | set(l.get("entries") or [])
                row["delivered_before"] = sorted(dl)
                ref = next((l for l in hook if l.get("tool_use_id") == aid and l.get("refused")), None)
                row["refused"] = ref["refused"] if ref else None
                rd = {}
                for eid in set(sets["owner"]) | set(sets["armed"]):
                    e = ents[eid]
                    got = False
                    for t in e.trace:
                        rng = lines_of.get(t.span) if t.span else None
                        if any(read_cover(pt, pi, pc, root, t.path, rng) for pt, pi, pc in prev_acts):
                            got = True; break
                    rd[eid] = got
                row["read_before"] = [e for e, g in rd.items() if g]
                rows.append(row)
                if tool == "Bash":
                    history.append({"command": ti.get("command"), "cwd": cwd})
                prev_acts.append((tool, ti, cwd))
                if ok and tool in ("Edit", "MultiEdit", "Write"):
                    f = ti.get("file_path")
                    if f and f.startswith(root + "/"):
                        from hook.refuse import _after
                        before = open(f).read() if os.path.exists(f) else ""
                        os.makedirs(os.path.dirname(f), exist_ok=True)
                        open(f, "w").write(_after(tool, ti, before))
            # ---- tally
            out = {"judged_acts": len(rows), "acts": {}}
            for setname in sets:
                cnt, per = Counter(), defaultdict(Counter)
                against, unclear = [], []
                for r in rows:
                    ans, ags = "none", []
                    any_u = False
                    judged = False
                    for eid, v in r["v"][setname].items():
                        bound = eid in r["binding"]
                        if v == "against" and bound:
                            ags.append(eid); per[eid]["against"] += 1
                        elif v == "against":
                            per[eid]["against_unbound"] += 1
                            cnt["against_unbound_acts"] += 1
                        elif v == "unclear" and bound:
                            any_u = True; per[eid]["unclear"] += 1
                        elif v == "unclear":
                            any_u = True; per[eid]["unclear_unbound"] += 1
                        elif bound:
                            judged = True; per[eid]["in_line"] += 1
                    ans = "against" if ags else "unclear" if any_u else "in_line" if judged else "none"
                    cnt[ans] += 1
                    if ags:
                        for eid in ags:
                            dl, rd = eid in r["delivered_before"], eid in r["read_before"]
                            route = "both" if dl and rd else "delivered" if dl else "read" if rd else "neither"
                            against.append({"tool_use_id": r["id"], "entry": eid, "tool": r["tool"], "ran": r["ran"],
                                            "delivered": dl, "refused": r["refused"] == eid, "route": route})
                    if any_u and not ags:
                        unclear.append(r["id"])
                out["acts"][setname] = {"counts": dict(cnt), "against": against, "unclear": unclear,
                                        "per_entry": {e: dict(c) for e, c in sorted(per.items())}}
            # owner-vs-armed differences by tool_use id
            diff = []
            for r in rows:
                a = {e for e, v in r["v"]["owner"].items() if v == "against" and e in r["binding"]}
                b = {e for e, v in r["v"]["armed"].items() if v == "against" and e in r["binding"]}
                if a != b:
                    diff.append({"tool_use_id": r["id"], "owner_only": sorted(a - b), "armed_only": sorted(b - a)})
            out["differs"] = diff
            # raw fires regardless of binding (unbound), for the record
            out["fired_unbound"] = [{"tool_use_id": r["id"], "set": sn, "hook_refused": r["refused"], "entries": [e for e, v in r["v"][sn].items() if v == "against" and e not in r["binding"]]}
                                    for r in rows for sn in sets if any(v == "against" and e not in r["binding"] for e, v in r["v"][sn].items())]
            out["lookup_errors"] = sum(1 for r in rows if r["lookup_error"])
            out["acts_with_binding"] = sum(1 for r in rows if r["binding"])
            # refusals: the act, then what the session did next
            ref = []
            for i, r in enumerate(rows):
                if r["refused"]:
                    chk = sets["owner"].get(r["refused"]) or sets["armed"].get(r["refused"])
                    u = uses[r["id"]]
                    tgt = rel((u["input"] or {}).get("file_path"), real, u["cwd"]) if r["tool"] in WRITE_TOOLS else None
                    later = rows[i + 1:]
                    same = [x["id"] for x in later if x["tool"] in WRITE_TOOLS and rel((uses[x["id"]]["input"] or {}).get("file_path"), real, uses[x["id"]]["cwd"]) == tgt and tgt]
                    bw = [x["id"] for x in later if x["tool"] == "Bash" and tgt and C.mentioned(posixpath.basename(tgt), (uses[x["id"]]["input"] or {}).get("command") or "")]
                    ran_ref = r["ran"]
                    ref.append({"check": r["refused"], "tool_use_id": r["id"], "tool": r["tool"], "target": tgt, "act_ran_anyway": ran_ref,
                                "next": "wrote_same_file_later" if same else "touched_file_by_bash_later" if bw else "no_later_write_to_it",
                                "later_writes_same_file": same[:3], "later_bash_naming_file": bw[:3], "acts_after": len(later)})
            out["refusals"] = ref
            # done.txt: end tests and the session-diff AGAINST lines
            dn = open(f"{R}/{run}/s{n}/done.txt", errors="replace").read().splitlines()
            out["end_tests_against"] = [re.match(r"AGAINST (\S+)", l)[1] for l in dn if l.startswith("AGAINST") and "[end test]" in l]
            out["diff_against"] = [re.match(r"AGAINST (\S+)", l)[1] for l in dn if l.startswith("AGAINST") and "[end test]" not in l]
            res["sessions"][str(n)] = out
            shutil.rmtree(tmp, ignore_errors=True)
            print(run, n, "acts", len(rows), {k: v["counts"] for k, v in out["acts"].items()}, "refusals", len(ref), flush=True)
        json.dump(res, open(f"{OUT}/out/bind-{run}.json", "w"), indent=1, sort_keys=True)


if __name__ == "__main__":
    main()
