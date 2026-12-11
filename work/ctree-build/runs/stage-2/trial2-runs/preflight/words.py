import json, glob, collections
from counts.reader import command_words
c = collections.Counter()
for p in ("bd94ecca", "c29bdd30", "8fa3e68a"):
  for f in glob.glob("/tr/" + p + "*.jsonl"):
    for l in open(f):
        try: x = json.loads(l)
        except Exception: continue
        m = x.get("message") or {}
        if x.get("type") == "assistant" and isinstance(m.get("content"), list):
            for b in m["content"]:
                if b.get("type") == "tool_use" and b.get("name") == "Bash":
                    for w in command_words(b["input"].get("command", "")): c[w] += 1
print(json.dumps(c.most_common()))
