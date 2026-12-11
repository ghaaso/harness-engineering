from lib3 import *
import sys
for r in RUNS:
    W=load(r)
    print(r,[ (w['k'],len(w['tr']['calls']),len(w['tr']['bounds']),len(w['tr']['summ']),len(w['sub']),len(w['results']),len(w['tr']['deliv'])) for w in W])
