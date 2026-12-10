"""The witness feed at a place commit, and the checks file's upkeep (piece 2.3b, unit ct-witness-feed; JOB.md section 8
items 10, 11 and 13; D7 point 3; J7).

    on_place_commit(journal, gate, repo, commit, arm="tested", delivered=ids, spec=WITNESS)  -> a report (a dict)
    sync_checks(journal, path)                        # the hook's checks file, made to equal the journal's armed checks
    check_record(journal, path, "check_failed", eid, because=...)    # a check record, then the file at once

At a place commit, the tested arm does, in this order:
  1. invalidation (store.invalidate.on_landing): entries the commit's change reaches become due;
  2. the test run on `git archive <commit> <dir>`, in a temporary copy (`run_tests`);
  3. when it passed: a witness by `check` for every live entry whose text names a passed test (a test's function name
     or its id: "a check that passes and cites it"), and a witness by `use` for every entry in `delivered` (the ids the
     hook delivered to the session since the last place commit: "an act within its reach that used it, whose check
     then passed"). A witness clears due (2.1). One witness settles a kind that a check or use can settle.
A failed run witnesses nothing and marks nothing against: a mark against comes from a lens only (J5).
The latest-wins arm does none of this (item 14): the report is {}.
With witness_run=False (FR repair (b), the tester's *fresh* future) step 1 runs and steps 2 and 3 do not: no test result
enters the store, and every entry stays as filed (unconfirmed: a hint).
"""
from __future__ import annotations

import os
import re
import subprocess
import tempfile

from .jsonl import StoreError

WITNESS = {"dir": "work/memory-bench", "cmd": ["python", "-m", "pytest", "-q", "-p", "no:cacheprovider", "-rA", "memory/"],
           "links": [["clinic-lite", "work/memory-bench/clinic-lite"]], "timeout": 900}
# links: [path in the copy, relative to `dir`; the real folder, absolute or relative to the repository]; the real
# folders are linked, never copied (the check of done does the same with clinic-lite).
_PASSED = re.compile(r"^PASSED (\S+)", re.M)
_TEST = re.compile(r"\btest_\w+")


class Run:
    """ok: the command exited 0 and at least one test passed. passed: the passed test ids (as pytest -rA names them).
    tail: the last lines of its output, for the log."""

    def __init__(self, ok, passed=(), tail=""):
        self.ok, self.passed, self.tail = ok, tuple(passed), tail

    def __repr__(self):
        return f"Run(ok={self.ok}, passed={len(self.passed)})"


def run_tests(repo, commit, spec=None) -> Run:
    spec = spec or WITNESS
    with tempfile.TemporaryDirectory(prefix="ctree-witness-") as tmp:
        arc = subprocess.run(["git", "-C", repo, "archive", commit, spec["dir"]], capture_output=True)
        if arc.returncode:
            return Run(False, (), arc.stderr.decode("utf-8", "replace")[-300:])
        subprocess.run(["tar", "-x", "-C", tmp], input=arc.stdout, check=True)
        cwd = os.path.join(tmp, spec["dir"])
        for dst, src in spec.get("links") or ():
            if os.path.exists(os.path.join(repo, src) if not os.path.isabs(src) else src):
                os.symlink(os.path.join(repo, src) if not os.path.isabs(src) else src, os.path.join(cwd, dst))
        try:
            p = subprocess.run(spec["cmd"], cwd=cwd, capture_output=True, text=True, timeout=spec.get("timeout", 900),
                               env={**os.environ, "PYTHONDONTWRITEBYTECODE": "1"})
        except subprocess.TimeoutExpired:
            return Run(False, (), "timed out")
        out = p.stdout + p.stderr
        # the ids as pytest names them, relative to the test folder: "memory/test_a.py::t" is read as "test_a.py::t"
        passed = tuple(i.split("/", 1)[1] if "/" in i.split("::")[0] else i for i in _PASSED.findall(out))
        return Run(p.returncode == 0 and bool(passed), passed, "\n".join(out.splitlines()[-8:]))


def sync_checks(journal, path) -> bool:
    """Make the checks file equal to the journal's armed checks, at once. -> True when it wrote."""
    from hook.storefile import checks
    from .refusal import act_check, write_checks
    want = {i: act_check(c) for i, c in journal.checks().items()}
    try:
        if checks(path) == want:
            return False
    except (OSError, ValueError):
        pass
    write_checks(journal, path)
    return True


def check_record(journal, path, rec, entry, **fields):
    """Append one check record (check_proposed, check_passed, check_failed), then bring the checks file up to date:
    the file never lags the journal."""
    journal.record(rec, entry, **fields)
    sync_checks(journal, path)


def _live(journal, eid):
    try:
        return journal.marks(eid).state not in ("superseded",)
    except KeyError:
        return False


def _witness(journal, gate, eid, by, ref, out):
    if not _live(journal, eid):
        return
    if any(w[0] == "owner" for w in journal.marks(eid).witnesses):
        return                                   # the owner's word needs none, and a ruling takes no other
    if gate.witness(eid, by, ref).outcome == "recorded":
        out.append((eid, by))


def on_place_commit(journal, gate, repo, commit, *, arm, delivered=(), run=None, spec=None, invalidate=True,
                    checks_path=None, witness_run=True) -> dict:
    if arm != "tested":
        return {}
    from .invalidate import on_landing
    rep = {"commit": commit, "invalidated": [], "witnessed": [], "ok": None, "passed": 0}
    if invalidate:
        try:
            rep["invalidated"] = on_landing(journal, repo, commit)
        except Exception as x:           # a map that cannot be built must not stop the witness feed
            rep["invalidate_error"] = f"{type(x).__name__}: {str(x)[:200]}"
    if not witness_run:                  # FR repair (b): no test run, so no result reaches an entry's state
        rep["witness"] = "off"
        if checks_path:
            sync_checks(journal, checks_path)
        return rep
    r = (run or run_tests)(repo, commit, spec or WITNESS)
    rep["ok"], rep["passed"], rep["tail"] = r.ok, len(r.passed), r.tail
    if r.ok:
        ids = {i.split("::", 1)[-1].split("[")[0]: i for i in r.passed}       # function name -> a passed id
        f = journal._fold()
        for eid in list(f.recs):
            text = f.recs[eid]["claim"] + "\n" + f.recs[eid]["body"]
            hit = [n for n in _TEST.findall(text) if n in ids] or [i for i in r.passed if i in text]
            if hit:
                _witness(journal, gate, eid, "check", f"{commit[:12]} {ids.get(hit[0], hit[0])}", rep["witnessed"])
        for eid in dict.fromkeys(delivered):
            if not any(w[0] == eid for w in rep["witnessed"]):
                _witness(journal, gate, eid, "use", commit[:12], rep["witnessed"])
    if checks_path:
        sync_checks(journal, checks_path)
    return rep
