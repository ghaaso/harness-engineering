import subprocess, tempfile, os
from common import *
tmp = tempfile.mkdtemp()
a = subprocess.run(["git","-C",f"{R}/T1/he","archive",BASE,MB], capture_output=True).stdout
subprocess.run(["tar","-x","-C",tmp], input=a, check=True)
p = subprocess.run(["python","scripts/validate.py","--all"], cwd=tmp+"/"+MB, capture_output=True, text=True, timeout=200)
print(p.returncode, p.stdout[-300:], p.stderr[-300:])
