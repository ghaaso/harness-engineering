"""Q4 aside: the T1 s1 act the owner's (unarmed-wording) pattern fired on; class only."""
import json, re
from refusal import acts, text
orig = {l["id"]: l["act_check"] for l in map(json.loads, open("/Users/eash/ctree-build/trial2/checks.jsonl"))}
arm = {l["id"]: l["act_check"] for l in map(json.loads, open("/Users/eash/ctree-build/arm-2.3c/checks-armed.jsonl"))}
k = "ks-no-expiry-by-age-bc0f55"
for tid, name, ti, (err, rc) in acts("T1", "cefd44b7-30f6-4b69-812a-13315b5d0aed"):
    if tid == "toolu_01PrTEXCfdGY3x6ABQS7Y6xc":
        t = text(name, ti)
        for ln in t.splitlines():
            if re.search(orig[k]["new_text_regex"], ln):
                code = ln.split("#")[0]
                print(name, ti.get("file_path", "").split("/")[-1], "orig hit; armed hit:", bool(re.search(arm[k]["new_text_regex"], ln)),
                      "; hit inside comment:", not re.search(orig[k]["new_text_regex"], code))
