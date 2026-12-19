"""The pod installs the same pins as the image (spec M14). `pins.txt` is `name==version` for every distribution of
d2-embed-gpu:4, made from `pip freeze --all` read in the image with the network off (image-freeze.txt, 2 Dec 2026).
A line `name @ file:///.../<name>-<version>-....whl` (a wheel installed from a file when the image was built) becomes
`name==version`, the version read from the wheel's file name.

    python -m pod.pins make  image-freeze.txt pins.txt
    python -m pod.pins check pins.txt          # exit 0 only if the running Python holds exactly these versions

`check` runs in the image (a landing test) and on the pod after set-up (setup-pod.sh): a SMOKE line that differs from the
PC's in any version refutes M14."""
import importlib.metadata as md
import re
import sys

WHEEL = re.compile(r"^(?P<name>[^ ]+) @ file://.*/(?P<file>[^/]+\.whl)$")


def norm(name):
    return re.sub(r"[-_.]+", "-", name).lower()


def freeze_to_pins(lines):
    out = {}
    for line in lines:
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        m = WHEEL.match(line)
        if m:
            ver = m.group("file").split("-")[1]
            out[norm(m.group("name"))] = ver
        elif "==" in line:
            n, v = line.split("==", 1)
            out[norm(n)] = v
        else:
            raise ValueError(f"freeze line not understood: {line!r}")
    return out


def read_pins(path):
    out = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if line and not line.startswith("#"):
                n, v = line.split("==", 1)
                out[norm(n)] = v
    return out


def installed():
    return {norm(d.metadata["Name"]): d.version for d in md.distributions()}


def diff(pins, have):
    """-> list of differences, empty when the two sets are equal."""
    out = []
    for n in sorted(set(pins) | set(have)):
        if n not in have:
            out.append(f"MISSING {n}=={pins[n]}")
        elif n not in pins:
            out.append(f"EXTRA {n}=={have[n]}")
        elif pins[n] != have[n]:
            out.append(f"VERSION {n}: {have[n]}, pinned {pins[n]}")
    return out


def main(argv=None):
    a = list(sys.argv[1:] if argv is None else argv)
    if len(a) == 3 and a[0] == "make":
        with open(a[1], encoding="utf-8") as f:
            pins = freeze_to_pins(f)
        with open(a[2], "w", encoding="utf-8", newline="\n") as f:
            f.write("# the pins of d2-embed-gpu:4 (pod.pins make image-freeze.txt pins.txt); spec M14\n")
            f.write("".join(f"{n}=={v}\n" for n, v in sorted(pins.items())))
        print(f"{len(pins)} pins written to {a[2]}")
        return 0
    if len(a) == 2 and a[0] == "check":
        d = diff(read_pins(a[1]), installed())
        for x in d:
            print(x)
        print(f"pins {a[1]}: {len(d)} differences: {'OK' if not d else 'FAILED'}")
        return 0 if not d else 1
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main())
