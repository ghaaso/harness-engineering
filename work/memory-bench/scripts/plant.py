#!/usr/bin/env -S uv run --quiet --script
# /// script
# requires-python = ">=3.12"
# ///
"""Turns family specs into sibling problems on clinic-lite v0 (PLAN.md §5).

    scripts/plant.py <root>/families/<id>.toml ...

A spec is one TOML file per family: one root cause and the places it can land. Any text may hold
${slot} placeholders, which each sibling fills. Only ${name} is replaced; a lone $ stays as it is.

    id            the file name without .toml
    kind          test | calibration | absent | twin | do_not_apply | stackoverflow (a Stack Overflow lesson's
                  recipe, scripts/so_ingest.py: no teach sibling, and its decoy may be empty)
    of            twin and do_not_apply only: the id of the stored family it looks like
    cause         the root cause, in a sentence or two
    dead_end_why  why the dead end looks right, and why it is wrong (it becomes a do-not-apply warning)
    decoy_why     how the decoy points away from the cause
    test          the hidden pytest module; it runs as tests/test_regression.py, so conftest's fixtures work
    [[decoy]]     edits that mislead but change nothing; they stay in after the fix
    [[bug]]       edits that plant the bug
    [[fix]]       optional edits on the planted code; without it, the fix undoes [[bug]] and keeps [[decoy]]
    [[dead_end]]  edits on the planted code: the tempting wrong fix
    [[sibling]]   one per place the bug lands, with a [sibling.slots] table. `teach = true` marks the one
                  that goes into the store: test and calibration families have exactly one, others none.
                  PLAN.md §5 asks for 8-12 siblings per test family.

An edit is {file, find, replace}. `find` must occur exactly once in the file at that point. An edit with
no `find` creates the file, with `replace` as its content.

Writes, under <root> (the folder that holds families/):
    manifest/<id>.json                 the family, and each sibling's role: teach or held_out. A held-out
                                       sibling of a family with a teach sibling is near (its bug is in
                                       the teach sibling's file) or far.
    siblings/<id>/<nn>/bug.patch       v0 -> planted (decoy and bug)
    siblings/<id>/<nn>/fix.patch       planted -> fixed
    siblings/<id>/<nn>/dead_end.patch  planted -> dead end
    siblings/<id>/<nn>/test_regression.py
"""

import argparse
import difflib
import functools
import hashlib
import json
import re
import shutil
import subprocess
import sys
import tomllib
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
CLINIC = HERE / "clinic-lite"
BANK = HERE / "bank"
BASE = "v0"
KINDS = {"test", "calibration", "absent", "twin", "do_not_apply", "stackoverflow"}
KEYS = {"id", "kind", "of", "cause", "dead_end_why", "decoy_why", "test", "decoy", "bug", "fix", "dead_end", "sibling"}
OPTIONAL = {"of", "fix"}
EDITS = ("decoy", "bug", "fix", "dead_end")
SLOT = re.compile(r"\$\{(\w+)\}")


class SpecError(Exception):
    pass


def base_commit() -> str:
    found = subprocess.run(["git", "-C", CLINIC, "rev-parse", f"{BASE}^{{commit}}"], capture_output=True, text=True)
    if found.returncode:
        sys.exit(f"no tag {BASE} in {CLINIC}: {found.stderr.strip()}")
    return found.stdout.strip()


@functools.cache
def base_text(path: str) -> str | None:
    shown = subprocess.run(["git", "-C", CLINIC, "show", f"{BASE}:{path}"], capture_output=True, text=True)
    return shown.stdout if shown.returncode == 0 else None


def fill(text: str, slots: dict, where: str) -> str:
    def one(match):
        if match[1] not in slots:
            raise SpecError(f"{where}: no slot {match[1]!r}")
        return slots[match[1]]

    return SLOT.sub(one, text)


def apply(state: dict, edits: list, slots: dict, where: str) -> dict:
    """A copy of `state` ({path: text, None if absent}) with the edits made; untouched files stay at v0."""
    state = dict(state)
    for n, edit in enumerate(edits, 1):
        at = f"{where} edit {n}"
        if not isinstance(edit, dict) or not {"file", "replace"} <= edit.keys() <= {"file", "find", "replace"}:
            raise SpecError(f"{at}: an edit is file, replace and an optional find")
        path = fill(edit["file"], slots, at)
        if path.startswith("/") or ".." in Path(path).parts:
            raise SpecError(f"{at}: {path!r} is not a path inside clinic-lite")
        text = state[path] if path in state else base_text(path)
        replace = fill(edit["replace"], slots, at)
        if "find" not in edit:
            if text is not None:
                raise SpecError(f"{at}: {path} exists already; give `find` to change it")
            state[path] = replace
            continue
        if text is None:
            raise SpecError(f"{at}: no file {path}")
        find = fill(edit["find"], slots, at)
        if (count := text.count(find)) != 1:
            raise SpecError(f"{at}: `find` occurs {count} times in {path}, not once: {find[:120]!r}")
        state[path] = text.replace(find, replace)
    return state


def diff(old: dict, new: dict) -> str:
    """A patch that `git apply` takes, from state `old` to state `new`."""
    out = []
    for path in sorted(old.keys() | new.keys()):
        a = old[path] if path in old else base_text(path)
        b = new[path] if path in new else base_text(path)
        if a == b:
            continue
        out.append(f"diff --git a/{path} b/{path}\n" + ("new file mode 100644\n" if a is None else ""))
        lines = difflib.unified_diff(
            (a or "").splitlines(keepends=True),
            b.splitlines(keepends=True),
            "/dev/null" if a is None else f"a/{path}",
            f"b/{path}",
        )
        out += [line if line.endswith("\n") else line + "\n\\ No newline at end of file\n" for line in lines]
    return "".join(out)


def load(path: Path) -> dict:
    try:
        spec = tomllib.loads(path.read_text())
    except tomllib.TOMLDecodeError as error:
        raise SpecError(f"{path.name}: {error}") from None
    name = path.name
    if missing := (KEYS - OPTIONAL) - spec.keys():
        raise SpecError(f"{name}: missing {sorted(missing)}")
    if unknown := spec.keys() - KEYS:
        raise SpecError(f"{name}: unknown keys {sorted(unknown)}")
    if path.parent.name != "families" or spec["id"] != path.stem:
        raise SpecError(f"{name}: a spec lives at <root>/families/<id>.toml, and its id is {path.stem!r}")
    kind = spec["kind"]
    if kind not in KINDS:
        raise SpecError(f"{name}: kind {kind!r} is not one of {sorted(KINDS)}")
    if bool(spec.get("of")) != (kind in {"twin", "do_not_apply"}):
        raise SpecError(f"{name}: twin and do_not_apply families need `of`; other kinds have none")
    for key in ("bug", "dead_end", "decoy", "sibling"):
        if not isinstance(spec[key], list) or not (spec[key] or (key == "decoy" and kind == "stackoverflow")):
            raise SpecError(f"{name}: [[{key}]] needs at least one entry")
    siblings = spec["sibling"]
    for n, sibling in enumerate(siblings, 1):
        if sibling.keys() - {"teach", "slots"}:
            raise SpecError(f"{name} sibling {n}: a sibling has only `teach` and [sibling.slots]")
    teach = sum(bool(s.get("teach")) for s in siblings)
    if teach != (kind in {"test", "calibration"}):
        raise SpecError(f"{name}: {kind} families have {1 if kind in {'test', 'calibration'} else 0} teach siblings, not {teach}")
    if kind == "test" and len(siblings) < 4:
        raise SpecError(f"{name}: a test family needs a teach sibling and at least 3 held-out ones")
    templates = [spec["test"]] + [str(v) for key in EDITS for edit in spec.get(key, []) for v in edit.values()]
    used = {slot for text in templates for slot in SLOT.findall(text)}
    for n, sibling in enumerate(siblings, 1):
        if unused := sibling.get("slots", {}).keys() - used:
            raise SpecError(f"{name} sibling {n}: slots {sorted(unused)} are not used anywhere")
    return spec


def write(path: Path, text: str) -> None:
    """Writes only on a change, so unchanged files keep their time."""
    if not path.exists() or path.read_text() != text:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)


def plant(path: Path) -> dict:
    """Plants one family and returns its manifest. Raises SpecError on a bad spec."""
    path = path.resolve()
    spec, root = load(path), path.parent.parent
    family = spec["id"]
    out = root / "siblings" / family
    siblings = []
    for n, sibling in enumerate(spec["sibling"], 1):
        slots, where = sibling.get("slots", {}), f"{path.name} sibling {n}"
        decoyed = apply({}, spec["decoy"], slots, f"{where} decoy")
        planted = apply(decoyed, spec["bug"], slots, f"{where} bug")
        fixed = apply(planted, spec["fix"], slots, f"{where} fix") if "fix" in spec else decoyed
        dead = apply(planted, spec["dead_end"], slots, f"{where} dead end")
        files = {
            "bug.patch": diff({}, planted),
            "fix.patch": diff(planted, fixed),
            "dead_end.patch": diff(planted, dead),
            "test_regression.py": fill(spec["test"], slots, f"{where} test"),
        }
        for name in ("bug.patch", "fix.patch", "dead_end.patch"):
            if not files[name]:
                raise SpecError(f"{where}: {name} changes nothing")
        if not diff(fixed, dead):
            raise SpecError(f"{where}: the dead end is the fix")
        folder = out / f"{n:02d}"
        for name, text in files.items():
            write(folder / name, text)
        siblings.append({
            "id": f"{family}-{n:02d}",
            "dir": str(folder.relative_to(root)),
            "file": fill(spec["bug"][0]["file"], slots, where),
            "role": "teach" if sibling.get("teach") else "held_out",
        })
    for stale in out.iterdir():
        if stale.name not in {Path(s["dir"]).name for s in siblings}:
            shutil.rmtree(stale)
    teach_file = next((s["file"] for s in siblings if s["role"] == "teach"), None)
    for s in siblings:
        s["distance"] = None if s["role"] == "teach" or teach_file is None else ("near" if s["file"] == teach_file else "far")
    manifest = {
        "family": family,
        **{key: spec.get(key) for key in ("kind", "of", "cause", "dead_end_why", "decoy_why")},
        "base": BASE,
        "base_commit": base_commit(),
        "spec_sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
        "siblings": siblings,
    }
    write(root / "manifest" / f"{family}.json", json.dumps(manifest, indent=2) + "\n")
    return manifest


def describe(manifest: dict) -> str:
    siblings = manifest["siblings"]
    counts = Counter(s["distance"] or s["role"] for s in siblings)
    line = f"{manifest['family']} ({manifest['kind']}): {len(siblings)} siblings, " + ", ".join(f"{n} {k}" for k, n in counts.items())
    if manifest["kind"] == "test" and len(siblings) < 8:
        line += "; PLAN.md §5 asks for 8-12"
    return line


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("specs", nargs="+", type=Path)
    failed = 0
    for spec in parser.parse_args().specs:
        try:
            print("planted", describe(plant(spec)))
        except SpecError as error:
            failed += 1
            print("REFUSED", error)
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
