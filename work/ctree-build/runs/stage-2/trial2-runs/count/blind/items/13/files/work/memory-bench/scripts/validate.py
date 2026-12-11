#!/usr/bin/env -S uv run --quiet --script
# /// script
# requires-python = ">=3.12"
# ///
"""Plants families, proves every sibling, and captures its symptom as it first appeared (PLAN.md §5).

    scripts/validate.py --example        the example family, bank/example/families/
    scripts/validate.py --all            every family in bank/families/
    scripts/validate.py SPEC.toml ...    just these
    --reword                             also write each symptom's one-line user report with Haiku
                                         (needs claude-config logged in: STATE.md, "Waiting on")

Each sibling runs in a fresh copy of clinic-lite v0, its hidden test copied in as tests/test_regression.py:
    1. with the bug, the hidden test fails         -> its pytest output is the symptom's `traceback`
    2. with the bug, the whole suite runs           -> that run, framed as a CI log, is `ci_log`
    3. with the fix, the whole suite passes
    4. with the dead end, the hidden test still fails
"Fails" means pytest exit code 1, so a crash or a collection error never counts as a failing test.
Writes check.json (the proof) and symptom.json next to each sibling's patches. A sibling whose inputs
haven't changed since it passed is not run again, so its symptom keeps its first capture.
Exits 1 if any spec is refused or any sibling fails.
"""

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timezone
from pathlib import Path

import plant

VENV = plant.CLINIC / ".venv"
# The Python the venv was made from (pyvenv.cfg's `home` is its bin/), for the stdlib's paths.
PYTHON = str(Path(next(line.split("=", 1)[1].strip() for line in (VENV / "pyvenv.cfg").read_text().splitlines()
                       if line.startswith("home"))).parent.resolve())
LANES = 4  # siblings checked at once; each pytest run makes its own database
CONFIG = plant.HERE / "claude-config"
HAIKU = "claude-haiku-5-5"
INPUTS = ("bug.patch", "fix.patch", "dead_end.patch", "test_regression.py")
REWORD = """Below is the output of a failing test in a clinic's back-office app (patients, doctors' \
hours, appointments, billing, staff PINs, reminders, reports). Write the one-line bug report a \
front-desk user or a teammate would send about it: what they saw go wrong, in plain words. Don't \
name the cause or a fix. Don't use code, file, function, test or variable names. Reply with that \
one line only.

"""


class Failed(Exception):
    pass


def run_pytest(cwd: Path, *args: str) -> tuple[int, str, datetime, datetime]:
    env = {k: v for k, v in os.environ.items() if not k.startswith("CLINIC_") or k == "CLINIC_PG_URL"}
    env["PYTHONDONTWRITEBYTECODE"] = "1"
    start = datetime.now(timezone.utc)
    try:
        done = subprocess.run(
            [VENV / "bin/python", "-m", "pytest", "-q", "-p", "no:cacheprovider", *args],
            cwd=cwd, env=env, capture_output=True, text=True, timeout=600,
        )
    except subprocess.TimeoutExpired:
        raise Failed(f"pytest {' '.join(args) or '(whole suite)'} ran over 600 s") from None
    out = done.stdout + done.stderr
    # Paths as they'd read in a CI checkout with its own .venv, not this Mac's temp and home folders.
    for prefix, short in ((os.path.realpath(cwd), ""), (str(cwd), ""), (str(VENV), ".venv"), (PYTHON, "/usr/local")):
        out = out.replace(prefix + "/", short + "/" if short else "")
    return done.returncode, out, start, datetime.now(timezone.utc)


def git_apply(cwd: Path, patch: Path, *flags: str) -> None:
    done = subprocess.run(["git", "apply", *flags, patch], cwd=cwd, capture_output=True, text=True)
    if done.returncode:
        raise Failed(f"git apply {' '.join(flags)} {patch.name}: {done.stderr.strip()}")


def ci_log(out: str, start: datetime, end: datetime) -> str:
    """The run as a GitHub Actions log shows it: a timestamp on every line."""
    def stamp(at: datetime) -> str:
        return at.strftime("%Y-%m-%dT%H:%M:%S.%f0Z")

    lines = out.splitlines()
    head = ["##[group]Run .venv/bin/pytest -q", ".venv/bin/pytest -q", "shell: /usr/bin/bash -e {0}", "##[endgroup]"]
    rows = [f"{stamp(start)} {line}" for line in head]
    rows += [f"{stamp(start + (end - start) * (i + 1) / len(lines))} {line}" for i, line in enumerate(lines)]
    rows.append(f"{stamp(end)} ##[error]Process completed with exit code 1.")
    return "\n".join(rows) + "\n"


def tail(out: str, n: int = 25) -> str:
    return "\n".join("    " + line for line in out.splitlines()[-n:])


def check(folder: Path, base: bytes, commit: str) -> tuple[dict, bool]:
    """Runs the four steps on one sibling. Returns its check record and whether it came from the cache."""
    inputs = hashlib.sha256((commit + "".join(hashlib.sha256((folder / n).read_bytes()).hexdigest() for n in INPUTS)).encode()).hexdigest()
    record_path = folder / "check.json"
    if record_path.exists():
        old = json.loads(record_path.read_text())
        if old["inputs"] == inputs and old["ok"]:
            return old, True
    record = {"inputs": inputs, "ok": False, "steps": []}

    def expect(step: str, code: int, want: int, out: str) -> None:
        record["steps"].append({"step": step, "exit": code, "want": want})
        if code != want:
            raise Failed(f"{step}: pytest exit {code}, want {want}\n{tail(out)}")

    with tempfile.TemporaryDirectory(prefix="mb-validate-") as tmp:
        work = Path(tmp)
        try:
            subprocess.run(["tar", "-x", "-C", work], input=base, check=True)
            shutil.copy(folder / "test_regression.py", work / "tests" / "test_regression.py")
            git_apply(work, folder / "bug.patch")
            code, hidden, _, _ = run_pytest(work, "tests/test_regression.py")
            expect("bug: hidden test fails", code, 1, hidden)
            code, suite, start, end = run_pytest(work)
            expect("bug: whole suite fails", code, 1, suite)
            git_apply(work, folder / "fix.patch")
            code, out, _, _ = run_pytest(work)
            expect("fix: whole suite passes", code, 0, out)
            git_apply(work, folder / "fix.patch", "-R")
            git_apply(work, folder / "dead_end.patch")
            code, out, _, _ = run_pytest(work, "tests/test_regression.py")
            expect("dead end: hidden test fails", code, 1, out)
        except Failed as error:
            record["error"] = str(error)
        else:
            record["ok"] = True
            record["bug_suite"] = suite.strip().splitlines()[-1]
            symptom = {"traceback": hidden, "ci_log": ci_log(suite, start, end), "user_report": None}
            (folder / "symptom.json").write_text(json.dumps(symptom, indent=2) + "\n")
    record_path.write_text(json.dumps(record, indent=2) + "\n")
    return record, False


def reword(traceback: str) -> str:
    # Run from a temp folder, so the reply can't be steered by this repo's AGENTS.md.
    with tempfile.TemporaryDirectory(prefix="mb-reword-") as cwd:
        done = subprocess.run(
            ["claude", "-p", "--model", HAIKU, "--output-format", "json", "--tools", "",
             "--strict-mcp-config", "--no-session-persistence", "--disable-slash-commands"],
            input=REWORD + traceback, cwd=cwd, env={**os.environ, "CLAUDE_CONFIG_DIR": str(CONFIG)},
            capture_output=True, text=True, timeout=300,
        )
    try:
        reply = json.loads(done.stdout)
    except json.JSONDecodeError:
        reply = {"is_error": True, "result": (done.stdout + done.stderr).strip()}
    if done.returncode or reply.get("is_error") or not reply.get("result", "").strip():
        raise Failed(f"claude -p: {reply.get('result')!r}. Is claude-config logged in? See STATE.md, Waiting on.")
    return next(line.strip() for line in reply["result"].splitlines() if line.strip())


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("specs", nargs="*", type=Path)
    parser.add_argument("--example", action="store_true")
    parser.add_argument("--all", action="store_true")
    parser.add_argument("--reword", action="store_true")
    args = parser.parse_args()
    if (len(args.specs) > 0) + args.example + args.all != 1:
        parser.error("give --example, --all, or spec files")
    specs = args.specs or sorted((plant.BANK / ("example" if args.example else "") / "families").glob("*.toml"))
    if not specs:
        parser.error("no specs found")

    refused, manifests = 0, []
    for spec in specs:
        try:
            manifests.append((spec.resolve().parent.parent, plant.plant(spec)))
            print("planted", plant.describe(manifests[-1][1]))
        except plant.SpecError as error:
            refused += 1
            print("REFUSED", error)

    commit = plant.base_commit()
    base = subprocess.run(["git", "-C", plant.CLINIC, "archive", plant.BASE], capture_output=True, check=True).stdout
    jobs = [(s, root / s["dir"]) for root, m in manifests for s in m["siblings"]]
    failed = 0
    with ThreadPoolExecutor(LANES) as pool:
        for (sibling, _), (record, cached) in zip(jobs, pool.map(lambda job: check(job[1], base, commit), jobs)):
            tag = " ".join(filter(None, (sibling["role"], sibling["distance"], "(cached)" if cached else None)))
            if record["ok"]:
                print(f"ok    {sibling['id']}  {tag}  [{record['bug_suite']}]")
            else:
                failed += 1
                print(f"FAIL  {sibling['id']}  {tag}\n  {record['error']}")

    if args.reword:
        for sibling, folder in jobs:
            path = folder / "symptom.json"
            if not path.exists():
                continue
            symptom = json.loads(path.read_text())
            if symptom["user_report"] is None:
                try:
                    symptom["user_report"] = reword(symptom["traceback"])
                except Failed as error:
                    sys.exit(f"reword {sibling['id']}: {error}")
                path.write_text(json.dumps(symptom, indent=2) + "\n")
                print(f"reworded {sibling['id']}: {symptom['user_report']}")

    kinds = Counter(m["kind"] for _, m in manifests)
    print(f"{len(manifests)} families ({', '.join(f'{n} {k}' for k, n in sorted(kinds.items()))}), "
          f"{len(jobs) - failed} of {len(jobs)} siblings ok, {refused} specs refused")
    sys.exit(1 if failed or refused else 0)


if __name__ == "__main__":
    main()
