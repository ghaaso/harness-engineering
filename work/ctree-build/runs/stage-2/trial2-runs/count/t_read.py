import os, json
from collections import Counter
from counts.reader import read_transcript
d="/t/T1"; fn=[f for f in os.listdir(d) if f.endswith(".jsonl")]; print(fn)
meta,calls=read_transcript(os.path.join(d,fn[0]),"T1/"+fn[0],Counter())
print({k:str(v)[:80] for k,v in meta.items()})
c=calls[3]; print({k:str(v)[:100] for k,v in c.items() if k!='acts'})
for a in c['acts'][:2]: print({k:str(v)[:100] for k,v in a.items()})
import glob
print(len(calls))
