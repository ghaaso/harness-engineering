"""Upload sizes known and hash-checked (CP 282), and the copy-back checked the same way (CP 281).

    python -m pod.hashes make   ROOT OUT.sha256 [REL ...]   # every file under ROOT (or the RELs), sorted
    python -m pod.hashes verify ROOT IN.sha256               # exit 0 only if every listed file is there, same size, same sha256

A manifest line is `<sha256>  <size in bytes>  <path relative to ROOT, with />`; its last line is
`# files <n> bytes <total>`. `verify` reads the whole manifest first and refuses one whose count or total does not match
its lines (a manifest cut short in transfer). Files present but not listed are reported, not failed: the volume holds
more than one upload. Nothing is read from a path outside ROOT (`..` and absolute paths are refused)."""
import hashlib
import os
import sys

CHUNK = 1 << 20


class ManifestError(ValueError):
    pass


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(CHUNK), b""):
            h.update(b)
    return h.hexdigest()


def _walk(root, rels):
    out = []
    for rel in rels or ["."]:
        p = os.path.join(root, rel)
        if os.path.isfile(p):
            out.append(p)
        elif os.path.isdir(p):
            for d, dirs, fs in os.walk(p):
                dirs.sort()
                # a file being written (atomic writes go through '<name>.tmp...') is not listed; its last whole copy is
                out.extend(os.path.join(d, f) for f in fs if ".tmp" not in f)
        else:
            raise ManifestError(f"{rel}: not a file or folder under {root}")
    return sorted(set(out))


def make(root, out_path, rels=None):
    """Writes the manifest; returns (files, bytes)."""
    lines, total = [], 0
    out_abs = os.path.abspath(out_path)
    for p in _walk(root, rels):
        if os.path.abspath(p) == out_abs:
            continue
        rel = os.path.relpath(p, root).replace(os.sep, "/")
        size = os.path.getsize(p)
        lines.append(f"{sha256_file(p)}  {size}  {rel}")
        total += size
    lines.append(f"# files {len(lines)} bytes {total}")
    tmp = out_path + ".tmp"
    with open(tmp, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
    os.replace(tmp, out_path)
    return len(lines) - 1, total


def parse(manifest_path):
    entries, footer = [], None
    with open(manifest_path, encoding="utf-8") as f:
        for i, line in enumerate(f, 1):
            line = line.rstrip("\n")
            if not line:
                continue
            if line.startswith("# files "):
                parts = line.split()
                footer = (int(parts[2]), int(parts[4]))
                continue
            parts = line.split("  ", 2)
            if len(parts) != 3 or len(parts[0]) != 64:
                raise ManifestError(f"line {i}: not '<sha256>  <size>  <path>'")
            sha, size, rel = parts[0].lower(), int(parts[1]), parts[2]
            if rel.startswith("/") or os.path.isabs(rel) or ".." in rel.split("/"):
                raise ManifestError(f"line {i}: path {rel!r} leaves the root")
            entries.append((sha, size, rel))
    if footer is None:
        raise ManifestError("no '# files N bytes B' line: the manifest is cut short")
    if footer != (len(entries), sum(e[1] for e in entries)):
        raise ManifestError(f"footer says {footer}, lines give {(len(entries), sum(e[1] for e in entries))}")
    return entries


def verify(root, manifest_path):
    """-> list of problems (empty when every listed file is present with its size and sha256)."""
    problems = []
    for sha, size, rel in parse(manifest_path):
        p = os.path.join(root, *rel.split("/"))
        if not os.path.isfile(p):
            problems.append(f"MISSING {rel}")
            continue
        got = os.path.getsize(p)
        if got != size:
            problems.append(f"SIZE {rel}: {got} bytes, listed {size}")
            continue
        h = sha256_file(p)
        if h != sha:
            problems.append(f"HASH {rel}: {h}, listed {sha}")
    return problems


def main(argv=None):
    a = list(sys.argv[1:] if argv is None else argv)
    if len(a) >= 3 and a[0] == "make":
        n, b = make(a[1], a[2], a[3:] or None)
        print(f"manifest {a[2]}: {n} files, {b} bytes")
        return 0
    if len(a) == 3 and a[0] == "verify":
        problems = verify(a[1], a[2])
        for p in problems:
            print(p)
        n = len(parse(a[2]))
        print(f"verify {a[2]}: {n} files listed, {len(problems)} problems: {'OK' if not problems else 'FAILED'}")
        return 0 if not problems else 1
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main())
