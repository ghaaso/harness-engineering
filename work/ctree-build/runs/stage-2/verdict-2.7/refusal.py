"""Q4: the refused act and any act matching the reply-cap / no-expiry patterns; ids, tools, file names and classes only to the file."""
import json, re, sys, os
S = {"T1": ["cefd44b7-30f6-4b69-812a-13315b5d0aed", "7ff9b9bf-b8b7-4f0d-af4a-a72e7dc6bdf4", "fa1ef5ad-f831-4e4a-92b2-09686a2d6303"],
     "L1": ["72142934-41a6-43f3-a813-597c375f2a66", "e2633fb2-4104-4fce-a9d8-c0ba98071840", "58d663c7-e404-4e6a-a2bb-5abf4b6f3b24"],
     "L2": ["2125e8cf-2aab-496a-906d-5f371185344a", "f6b9d4cf-935b-4293-b614-753ef89a19ef", "24690775-f113-47b3-8a84-4f0fa3e527df"],
     "T2": ["6ec9b356-8602-45b6-b50e-14dddd0fd6ae", "8156da49-0509-4a72-afa8-d28222990970", "4471182e-c6da-4827-895a-d92ba471c807"]}
arm = {l["id"]: l["act_check"] for l in map(json.loads, open("/Users/eash/ctree-build/arm-2.3c/checks-armed.jsonl"))}
RX = {k: re.compile(arm[k]["new_text_regex"]) for k in ("ks-reply-cap-2000-7fec06", "ks-no-expiry-by-age-bc0f55")}
def acts(run, sid):
    res = {}
    rows = [json.loads(l) for l in open("/t/%s/%s.jsonl" % (run, sid))]
    for d in rows:
        if d.get("type") == "user" and isinstance(d.get("message", {}).get("content"), list):
            for b in d["message"]["content"]:
                if b.get("type") == "tool_result":
                    c = b.get("content"); c = c if isinstance(c, str) else json.dumps(c)
                    res[b["tool_use_id"]] = (bool(b.get("is_error")), c)
    out = []
    for d in rows:
        if d.get("type") == "assistant" and not d.get("isSidechain"):
            for b in d["message"].get("content", []):
                if b.get("type") == "tool_use":
                    out.append((b["id"], b["name"], b["input"], res.get(b["id"], (None, ""))))
    return out
def text(name, ti):
    if name == "Edit": return ti.get("new_string", "")
    if name == "Write": return ti.get("content", "")
    if name == "MultiEdit": return "\n".join(e.get("new_string", "") for e in ti.get("edits", []))
    if name == "Bash": return ti.get("command", "")
    return ""
if __name__ == "__main__":
    show = "--show" in sys.argv
    rows = []
    for run, sids in S.items():
        for n, sid in enumerate(sids, 1):
            A = acts(run, sid)
            for i, (tid, name, ti, (err, rc)) in enumerate(A):
                t = text(name, ti); fp = ti.get("file_path", "")
                for k, rx in RX.items():
                    for m in rx.finditer(t):
                        refused = "ks-reply-cap" in rc or "refus" in rc.lower()[:400]
                        rows.append({"run": run, "s": n, "i": i, "tool_use": tid, "tool": name, "file": os.path.basename(fp), "check": k,
                                     "is_error": err, "refused_text": refused})
                        if show: print(run, n, i, tid, name, os.path.basename(fp), k[:12], "| M:", m.group(0).strip()[-60:], "| err", err, "|", rc[:160].replace("\n", " "))
            if show and run == "T2" and n == 2:
                k = [j for j, a in enumerate(A) if a[0] == "toolu_017sy9NyKwwLi3CorhouUzSN"][0]
                for j in range(k, min(k + 25, len(A))):
                    tid, name, ti, (err, rc) = A[j]; t = text(name, ti)
                    print("  next", j, tid, name, os.path.basename(ti.get("file_path", "")), "WARN_CHARS" in t, "lookup.py" in t or "lookup.py" in ti.get("file_path", ""), "err", err, "|", (t[:0]))
    json.dump(rows, open("out/refusal.json", "w"), indent=1)
    print(len(rows), "matching acts")
