# parse-junit.py <result.xml>: the failing tests, one a line, as the packet's black judge.sh prints them (same code).
import sys, xml.etree.ElementTree as E
f = []
for t in E.parse(sys.argv[1]).iter("testcase"):
    if t.find("failure") is not None or t.find("error") is not None:
        f.append(t.get("classname", "") + "::" + t.get("name", ""))
print("\n".join(sorted(f)))
