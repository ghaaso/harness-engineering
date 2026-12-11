"""Rebuilds the 39 hook events of trial run 1 (h1, h2) from the hook logs (which event, tool_use_id, transcript lines the
hook read) and the transcripts (tool input, cwd, prompt). Writes replay/<run>/<k>.jsonl (the transcript as the hook saw
it: its first window_lines lines) and events.jsonl. Prints counts only."""
import json, os

TR = "/Users/eash/ctree-build/trial-runs"
OUT = "/Users/eash/ctree-build/hook-1.2b"
RUNS = (("h1", "b03729c5-f439-41d4-82b2-0dd8e4eae19d"), ("h2", "ec80076c-fc7c-436d-85d4-f254d423021f"))
out = []
for r, sid in RUNS:
    tp = f"/Users/eash/.claude/projects/-Users-eash-ctree-build-trial-runs-{r}-kit/{sid}.jsonl"
    lines = open(tp, encoding="utf-8").readlines()
    uses, prompt = {}, None
    for l in lines:
        d = json.loads(l)
        c = (d.get("message") or {}).get("content") if isinstance(d.get("message"), dict) else None
        if d.get("type") == "user" and prompt is None and isinstance(c, str) and not d.get("isMeta"):
            prompt = (c, d.get("cwd"))
        if d.get("type") == "assistant" and isinstance(c, list):
            for x in c:
                if isinstance(x, dict) and x.get("type") == "tool_use":
                    uses[x["id"]] = (x["name"], x.get("input") or {}, d.get("cwd"))
    os.makedirs(f"{OUT}/replay/{r}", exist_ok=True)
    recs = [json.loads(l) for l in open(f"{TR}/{r}/hook/log/{sid}.jsonl", encoding="utf-8")]
    for k, rec in enumerate(recs):
        p = f"{OUT}/replay/{r}/{k:02d}.jsonl"
        with open(p, "w", encoding="utf-8") as f:
            f.writelines(lines[:rec.get("window_lines") or 0])
        ev = {"session_id": sid, "transcript_path": p, "hook_event_name": rec["event"], "permission_mode": "acceptEdits"}
        if rec["event"] == "UserPromptSubmit":
            ev.update(prompt=prompt[0], cwd=prompt[1])
        else:
            name, ti, cwd = uses[rec["tool_use_id"]]
            assert name == rec["tool"]
            ev.update(tool_name=name, tool_input=ti, tool_use_id=rec["tool_use_id"], cwd=cwd)
        out.append({"run": r, "k": k, "t": rec["t"], "kind": rec["kind"], "ms_trial": rec["ms"], "ev": ev})
with open(f"{OUT}/events.jsonl", "w", encoding="utf-8") as f:
    for e in out:
        f.write(json.dumps(e) + "\n")
print(len(out), {k: sum(1 for e in out if e["kind"] == k) for k in sorted({e["kind"] for e in out})})
