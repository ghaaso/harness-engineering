from lib3 import *
import collections
cc=collections.Counter()
for r in RUNS:
    for w in load(r):
        for c in w['tr']['calls']:
            for a in c['acts']:
                if a['tool']=='Bash':
                    cmd=a['input'].get('command','')
                    m=re.search(r'ctree\.sh\s+(\S+)',cmd)
                    if m: cc[(r[2],m[1])]+=1
print(cc)
