import sys
from pathlib import Path

import pytest

MEMORY = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(MEMORY))

import store  # noqa: E402


@pytest.fixture
def db(tmp_path):
    path = tmp_path / "memory.db"
    store.init(path)
    return path


@pytest.fixture
def con(db):
    c = store.connect(db)
    yield c
    c.close()


def recorded_body(**over):
    body = {
        "symptom": "AssertionError: 2026-03-04 is not a slot",
        "template": "AssertionError: <date> is not a slot",
        "template_hash": "h1",
        "cause": "local day taken as UTC day",
        "fix": "convert the day bounds to the doctor's zone",
        "failed_approaches": [{"approach": "astimezone()", "why_failed": "uses the process zone"}],
        "check_cmd": "pytest -q t.py",
        "footprint": [{"path": "a.py", "sha256": "00"}],
    }
    body.update(over)
    return body


def record(con, eid, author="haiku", reviewer="opus", verdict="upheld", check=True, **over):
    """Append the events a fully gated entry has."""
    with con:
        store.append_event(con, eid, "recorded", author, recorded_body(**over))
        if check:
            store.append_event(con, eid, "check_passed", "mem", {})
        store.append_event(con, eid, "reviewed", reviewer, {"reviewer": reviewer, "verdict": verdict})
