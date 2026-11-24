"""Step 5 self-checks: leakscan catches each kind of leak it names, and filler changes keep to their rules.

    uv run --python 3.12 --with pytest pytest -q scripts/test_step5.py
"""

import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(HERE / "scripts"), str(HERE / "memory")]
import build_store  # noqa: E402
import leakscan  # noqa: E402
import mem  # noqa: E402

BANK = HERE / "bank"
FAMILY = json.loads((BANK / "manifest/float-money.json").read_text())
HELD = BANK / FAMILY["siblings"][1]["dir"]  # float-money-02, a test family's held-out sibling
HELD_FIX = (HELD / "fix.patch").read_text()


def store(tmp_path, **changes) -> Path:
    """A one-entry store holding a harmless lesson, with `changes` made to its entry."""
    path = tmp_path / "s.db"
    db = mem.connect(path, create=True)
    entry = {"symptom": "E   assert 1 == 2", "cause": "a cause", "fix": "a fix", "failed_approaches": [],
             "author_model": "script", "source": "session", **changes}
    with mem.write(db):
        mem.append(db, "e1", "recorded", "script", {"entry": entry, "footprint": []})
        mem.fold(db, ["e1"])
    db.close()
    return path


def leaks(path) -> list[str]:
    held = leakscan.held_out()
    teaching = {(BANK / s["dir"] / "test_regression.py").read_text().strip()
                for p in (BANK / "manifest").glob("*.json") for s in json.loads(p.read_text())["siblings"]
                if s["role"] == "teach"}
    return [leak["kind"] for leak in leakscan.scan(leakscan.from_store(path), held, teaching)[0]]


def test_a_harmless_store_is_clean(tmp_path):
    assert leaks(store(tmp_path)) == []


def test_a_held_out_answer_in_what_a_lookup_shows_is_a_leak(tmp_path):
    answer = next(line for line in leakscan.added(HELD_FIX) if len(line) >= leakscan.MIN_LINE)
    assert leaks(store(tmp_path, fix=f"Change the line to `{answer}`.")) == ["shown"]


def test_a_held_out_hidden_test_or_id_in_an_entry_is_a_leak(tmp_path):
    assert "test" in leaks(store(tmp_path, symptom=(HELD / "test_regression.py").read_text()))
    assert leaks(store(tmp_path, provenance={"from": "float-money-02"})) == ["sibling"]


def test_a_held_out_fix_as_a_control_pair_is_a_leak(tmp_path):
    # Commit float-money-02's bug and then its fix in a scratch clone: the pair's diff is that sibling's answer.
    repo = tmp_path / "clinic"
    build_store.sh("git", "clone", "-q", "--branch", "v0", str(build_store.CLINIC), str(repo))

    def commit(patch: str) -> str:
        build_store.sh("git", "apply", str(HELD / patch), cwd=repo)
        build_store.sh("git", "add", "-A", cwd=repo)
        build_store.sh("git", "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", patch, cwd=repo)
        return build_store.sh("git", "rev-parse", "HEAD", cwd=repo).strip()

    bad, good = commit("bug.patch"), commit("fix.patch")
    found = leaks(store(tmp_path, check={"repo": str(repo), "bad": bad, "good": good, "cmd": ["true"]}))
    assert "patch" in found


def test_filler_changes_never_touch_an_assert_and_stick_to_their_kinds():
    code = ("def helper(conn, total, fee):\n    paid = total - fee\n    return paid\n\n\n"
            "def test_x(conn):\n    amount = helper(conn, 1500, 30)\n    assert amount == 1470\n    assert min(amount, 9) == 9\n")
    found = build_store.mutants("tests/test_x.py", code)
    assert {m["op"] for m in found} <= set(build_store.WORDS)
    assert all(m["line"] not in (8, 9) for m in found)  # the asserts
    assert {(m["op"], m["new"]) for m in found} >= {("arith", "+"), ("constant", "1501"), ("constant", "31"),
                                                    ("wrong_variable", "total")}
