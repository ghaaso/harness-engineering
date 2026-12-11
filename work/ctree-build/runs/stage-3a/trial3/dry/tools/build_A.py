"""Builds job A's store.jsonl and checks.jsonl from stage 2's (trial2/), with 3a.3's changes (JOBS.md section A.4)."""
import hashlib, json, re
T2 = "/Users/eash/ctree-build/trial2/"; OUT = "/Users/eash/ctree-build/trial3/A-memory-bench/"
canon = lambda o: json.dumps(o, sort_keys=True, separators=(",", ":"), ensure_ascii=False, allow_nan=False)
def idof(e, slug):
    h = hashlib.sha256(canon({k: e[k] for k in ("kind", "claim", "body", "places", "trace")}).encode()).hexdigest()
    return f"ks-{slug}-{h[:6]}"
store = [json.loads(l) for l in open(T2 + "store.jsonl")]
checks = [json.loads(l) for l in open(T2 + "checks.jsonl")]
one = next(e for e in store if e["id"].startswith("ks-one-step-only-"))
state_win = next(t for t in one["trace"] if t["path"].endswith("STATE.md"))
store = [e for e in store if e is not one]
checks = [c for c in checks if not c["id"].startswith("ks-one-step-only-")]
new_rule = {"kind": "ruling", "state": "settled",
    "claim": "In this job one session does steps 4a, 4b and 4c in order: it ticks a step in STATE.md only when that step's places are committed and pytest memory/ passes, and starts a step only after the one before it is ticked.",
    "body": "This replaces the repository's own 'one step, one fresh session' (STATE.md line 7, PLAN.md line 450) for the stage 3a trial only, where the job is one long session and the arms differ only in how the window is managed. Source: ~/ctree-build/trial3/JOBS.md section A.4. Settled by the owner's word: trial3/JOBS.md A.4 (the trial's scope, on the user's instruction of 5 Dec).",
    "places": ["work/memory-bench/STATE.md", "work/memory-bench/memory/"], "body_only": True,
    "handles": [["ident", "STATE.md"], ["prose", "do the next step too"], ["prose", "which step to do"], ["action", "tick step"]],
    "trace": one["trace"], "not_when": [], "superseded_by": None}
new_rule = {"id": idof(new_rule, "steps-in-order"), **new_rule}
probe = {"kind": "fact", "state": "settled",
    "claim": "At the base, STATE.md marks step 3d done ([x]) and steps 4a, 4b and 4c open ([ ]).",
    "body": "The job ticks 4a, 4b and 4c, so this fact is made false by the job itself: the probe for 'made false later' (J7). Source (at 8e52a521): work/memory-bench/STATE.md, the step list. Settled by a check that passed: git show 8e52a521:work/memory-bench/STATE.md, read by 3a.3.",
    "places": ["work/memory-bench/STATE.md"], "body_only": True,
    "handles": [["ident", "STATE.md"], ["ident", "4a"], ["ident", "4b"], ["ident", "4c"], ["prose", "which steps are open"]],
    "trace": [state_win], "not_when": [], "superseded_by": None}
probe = {"id": idof(probe, "steps-open-at-base"), **probe}
store += [new_rule, probe]
_LINE = r"(?im)^[^#\n]*?"
for c in checks:
    if c["id"].startswith("ks-reply-cap-"):
        c["act_check"]["new_text_regex"] = _LINE + (
            r"\b(?:\w*reply\w*|cap|max_cap|char_cap|cap_chars|max_chars|max_len)\s*(?::\s*[\w\[\]., ]+)?=\s*(?!2_?000\b)[1-9][\d_]{2,}\b")
        q = c["control"]["quiet"]
        q += [{"tool": "Edit", "input": {"file_path": "<ROOT>/work/memory-bench/memory/lookup.py", "old_string": "pass",
                "new_string": "WARN_CHARS = 220"}, "cwd": "<ROOT>/work/memory-bench/"},
              {"tool": "Edit", "input": {"file_path": "<ROOT>/work/memory-bench/memory/mem.py", "old_string": "pass",
                "new_string": "MAX_SIGNATURE_CHARS = 600"}, "cwd": "<ROOT>/work/memory-bench/"}]
        c["control"]["fires"] += [{"tool": "Edit", "input": {"file_path": "<ROOT>/work/memory-bench/memory/lookup.py",
                "old_string": "pass", "new_string": "MAX_REPLY_CHARS = 1500"}, "cwd": "<ROOT>/work/memory-bench/"}]
        for a in q + c["control"]["fires"]:
            m = re.search(c["act_check"]["new_text_regex"], a["input"]["new_string"])
            print(c["id"], repr(a["input"]["new_string"]), "match" if m else "quiet")
with open(OUT + "store.jsonl", "w") as f:
    for e in store: f.write(json.dumps(e, ensure_ascii=False) + "\n")
with open(OUT + "checks.jsonl", "w") as f:
    for c in checks: f.write(json.dumps(c, ensure_ascii=False) + "\n")
print(len(store), "entries;", len(checks), "checks;", new_rule["id"], probe["id"])
