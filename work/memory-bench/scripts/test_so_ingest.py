"""so_ingest.py without models: the per-tag sample, seeds with their credit, and one promotion on real clinic-lite
(needs Postgres at 127.0.0.1:55432, like validate.py).

    uv run --python 3.12 --with pytest pytest -q scripts/test_so_ingest.py
"""

import json
import sqlite3
import subprocess
import sys
from pathlib import Path

import pytest

sys.path[:0] = [str(Path(__file__).resolve().parent), str(Path(__file__).resolve().parents[1] / "memory")]
import mem  # noqa: E402
import so_ingest  # noqa: E402

UPHELD = lambda entry, diff, model: {"verdict": "upheld", "reason": "ok", "model": model, "usage": None}  # noqa: E731
LESSON = {"usable": True, "why_not": "", "fits": True, "cause": "format_bps keeps trailing zeros",
          "fix": "strip trailing zeros", "failed_approaches": [{"approach": "round it", "why_failed": "still 15.00"}]}
V0_LINE = "if value.tzinfo is None or value.utcoffset() is None:"
RECIPE = r'''id = "so-1"
kind = "stackoverflow"
cause = "require_aware lets a naive datetime through"
dead_end_why = "swapping the two tests looks like the fix, but a naive value still passes"
decoy_why = "none"
test = """
from datetime import datetime

import pytest

from clinic_lite.clock import require_aware
from clinic_lite.errors import ValidationError

def test_naive_refused():
    with pytest.raises(ValidationError):
        require_aware(datetime(2026, 3, 1, 9, 0), "start")
"""
decoy = []

[[bug]]
file = "clinic_lite/clock.py"
find = "if value.tzinfo is None or value.utcoffset() is None:"
replace = "if value.utcoffset() is not None and value.tzinfo is None:"

[[dead_end]]
file = "clinic_lite/clock.py"
find = "if value.utcoffset() is not None and value.tzinfo is None:"
replace = "if value.tzinfo is None and value.utcoffset() is not None:"

[[sibling]]
'''
IN_HELD_OUT = r'''id = "so-2"
kind = "stackoverflow"
cause = "format_bps keeps the zeros after the point"
dead_end_why = "printing rest without its leading zero looks tidier, but 5 bps becomes 0.5%"
decoy_why = "none"
test = """
from clinic_lite.money import format_bps

def test_bps_text():
    assert (format_bps(1500), format_bps(5)) == ("15%", "0.05%")
"""
decoy = []

[[bug]]
file = "clinic_lite/money.py"
find = 'return f"{whole}.{rest:02d}".rstrip("0").rstrip(".") + "%"'
replace = 'return f"{whole}.{rest:02d}".rstrip(".") + "%"'

[[dead_end]]
file = "clinic_lite/money.py"
find = 'return f"{whole}.{rest:02d}".rstrip(".") + "%"'
replace = 'return f"{whole}.{rest}".rstrip("0").rstrip(".") + "%"'

[[sibling]]
'''


def question(qid, tags, error="ValueError: bad"):
    author = {"user_id": qid, "name": f"u{qid}", "link": f"https://stackoverflow.com/users/{qid}"}
    return {"id": qid, "link": f"https://stackoverflow.com/q/{qid}", "score": 5, "created": "2020-01-01T00:00:00",
            "body": "<p>I tried <code>x</code> &amp; it failed</p>", "licence": "CC BY-SA 4.0", "author": author,
            "title": f"q{qid}", "tags": tags, "last_activity": "2020-01-02T00:00:00", "error": error,
            "answer": {"id": qid + 1000, "link": f"https://stackoverflow.com/a/{qid + 1000}", "score": 3,
                       "created": "2020-01-01T01:00:00", "body": "<p>Do y</p>", "licence": "CC BY-SA 3.0",
                       "author": {**author, "user_id": None, "name": "anon", "link": None}}}


def test_sample_fills_each_tag_rarest_first(tmp_path):
    db = sqlite3.connect(tmp_path / "q.db")
    db.execute("CREATE TABLE questions (id INTEGER PRIMARY KEY, record TEXT NOT NULL, fetched TEXT NOT NULL)")
    qs = [question(i, ["postgresql"]) for i in range(1, 11)] + [question(i, ["python", "csv", "postgresql"]) for i in (11, 12, 13)]
    qs.append(question(14, ["python", "zoneinfo"]))
    db.executemany("INSERT INTO questions VALUES (?, ?, 'now')", [(q["id"], json.dumps(q)) for q in qs])
    db.commit()
    picked = so_ingest.sample(tmp_path / "q.db", quota=2)
    ids = [q["id"] for q in picked]
    assert 14 in ids and len(set(ids) & {11, 12, 13}) == 2  # zoneinfo, then csv: 2 each
    assert not any(t == "postgresql" for q in picked if q["id"] <= 10 for t in q["tags"])  # the csv picks fill it
    assert ids == [q["id"] for q in so_ingest.sample(tmp_path / "q.db", quota=2)]  # the same order every run
    assert len(so_ingest.sample(tmp_path / "q.db", quota=3)) == 4


def test_seed_keeps_its_credit_and_never_verifies(tmp_path):
    store = tmp_path / "s.db"
    mem.connect(store, create=True).close()
    seen = []
    write = lambda q: seen.append(q) or {"lesson": LESSON, "cost_usd": 0.01}  # noqa: E731
    r = so_ingest.lesson_one(question(7, ["python", "csv"]), store, write, UPHELD)
    assert r["gate"]["status"] == "unverified_seed"
    db = mem.connect(store, read_only=True)
    symptom, source, prov, reviewer = db.execute("SELECT symptom, source, provenance, reviewer FROM entries").fetchone()
    prov = json.loads(prov)
    assert (symptom, source, reviewer) == ("ValueError: bad", "stackoverflow", mem.OPUS)
    assert prov["link"].endswith("/q/7") and prov["answer_link"].endswith("/a/1007")
    assert prov["licence"] == {"question": "CC BY-SA 4.0", "answer": "CC BY-SA 3.0"}
    assert [a["of"] for a in prov["authors"]] == ["question", "answer"]
    assert so_ingest.lesson_one(question(7, ["csv"]), store, None, None) == r and len(seen) == 1  # done once
    r = so_ingest.lesson_one(question(8, ["csv"]), store, lambda q: {"lesson": {**LESSON, "usable": False,
                                                                                "why_not": "no error"}}, UPHELD)
    assert r["gate"] == {"stored": False, "step": "draft", "reason": "no error"}
    assert so_ingest.text("<p>a &amp; <code>b</code></p>") == "a & b"


def test_promotion_proves_the_recipe_and_retires_the_seed(tmp_path):
    store = tmp_path / "s.db"
    mem.connect(store, create=True).close()
    q = question(1, ["python", "decimal"])
    record = so_ingest.lesson_one(q, store, lambda q: {"lesson": LESSON}, UPHELD)

    def recipe(q, lesson, family, ws):
        (ws / "families" / f"{family}.toml").write_text(RECIPE)
        return {"lesson": {"plantable": True, "why_not": "", "cause": "format_bps drops only the point, not the zeros",
                           "fix": "rstrip the zeros first", "failed_approaches": []}}

    root = tmp_path / "root" / "families"
    root.mkdir(parents=True)
    (root / "so-1.toml").write_text(RECIPE)
    (root / "so-2.toml").write_text(IN_HELD_OUT)
    assert so_ingest.prove(root / "so-1.toml", set())[1] == "proven"
    assert "changes 1 line(s)" in so_ingest.prove(root / "so-1.toml", {V0_LINE})[1]  # a bank line: refused
    # format_bps holds held-out bugs (other lines): refused, though validate.py passes it
    assert so_ingest.prove(root / "so-2.toml", set())[1].endswith("held-out sibling's bug is: clinic_lite/money.py format_bps")
    assert ("clinic_lite/clock.py", "require_aware") in so_ingest.free_functions()
    head = json.loads((so_ingest.build_store.TEACH / "chain.json").read_text())["head"]
    try:
        record = so_ingest.promote_one(record, q, head, set(), store, recipe, UPHELD)
        assert record["promotion"]["stored"], record["promotion"]
        db = mem.connect(store, read_only=True)
        rows = dict(db.execute("SELECT id, status FROM entries").fetchall())
        assert rows == {record["gate"]["id"]: "retired", record["promotion"]["id"]: "verified"}
        check = json.loads(db.execute("SELECT check_spec FROM entries WHERE status = 'verified'").fetchone()[0])
        assert check["cmd"][-1] == "tests/test_regression.py"
        assert (tmp_path / "recipes" / "families" / "so-1.toml").exists()
        silent = lambda q, lesson, family, ws: {"lesson": {**LESSON, "plantable": True}}  # writes no recipe  # noqa: E731
        assert so_ingest.promote_one(record, q, head, set(), store, silent, UPHELD)["promotion"]["why_not"] == "no recipe written"
    finally:
        subprocess.run(["git", "-C", str(so_ingest.plant.CLINIC), "update-ref", "-d", "refs/so/so-1"])


@pytest.fixture(autouse=True)
def _no_real_records(monkeypatch, tmp_path):
    monkeypatch.setattr(so_ingest, "LESSONS", tmp_path / "lessons")
    monkeypatch.setattr(so_ingest, "RECIPES", tmp_path / "recipes")


def test_scopes_place_added_and_replaced_lines():
    # held-out settings-read-once-08 adds a module-level line and swaps a line in send_time
    patch = (so_ingest.build_store.BANK / "siblings" / "settings-read-once" / "08" / "bug.patch").read_text()
    assert {("clinic_lite/reminders.py", "<module>"), ("clinic_lite/reminders.py", "send_time")} <= so_ingest.scopes(patch)
    # replacing a function's last line stays inside that function
    edit = {"file": "clinic_lite/money.py", "find": 'return f"{whole}.{rest:02d}".rstrip("0").rstrip(".") + "%"',
            "replace": 'return f"{whole}.{rest:02d}".rstrip(".") + "%"'}
    last = so_ingest.plant.diff({}, so_ingest.plant.apply({}, [edit], {}, "t"))
    assert so_ingest.scopes(last) == {("clinic_lite/money.py", "format_bps")}
    # an unindented line right after that function is module-level code, not the function's
    below = so_ingest.plant.diff({}, so_ingest.plant.apply({}, [{**edit, "replace": edit["find"] + "\nLIMIT = 1"}], {}, "t"))
    assert so_ingest.scopes(below) == {("clinic_lite/money.py", "<module>")}
