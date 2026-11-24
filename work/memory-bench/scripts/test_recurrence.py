"""recurrence.py without models: numbered verdicts map back to lesson ids, bad replies are refused, and the report counts.

    uv run --python 3.12 --with pytest pytest -q scripts/test_recurrence.py
"""

import re
import sys
from pathlib import Path

sys.path[:0] = [str(Path(__file__).resolve().parent), str(Path(__file__).resolve().parents[1] / "memory")]
import recurrence  # noqa: E402

POOL = {f"entry-{c}": {"symptom": "E", "cause": c, "fix": "f", "project": "-Users-x-Repos-app"} for c in ("aa", "bb", "cc")}


def fake(verdict_for, drop=False):
    """A judge that says verdict_for[cause] for the lesson with that cause (else different)."""
    def ask(model, prompt, schema):
        shown = re.findall(r"^Lesson (\d+) .*?^Cause: (\w+)$", prompt, re.M | re.S)
        assert len(shown) in (len(POOL), len(POOL) + 1)
        verdicts = [{"lesson": int(n), "verdict": verdict_for.get(c, "different"), "why": c} for n, c in shown]
        return {"structured_output": {"cause": "x", "clear": True, "verdicts": verdicts[1:] if drop else verdicts},
                "total_cost_usd": 0.5}
    return ask


def find(tmp_path):
    (tmp_path / "s.jsonl").write_text('{"type": "user", "message": {"content": "the excerpt"}}\n')
    return {"project": "-Users-x-Repos-app", "first_error": {"output": "Error: boom"}, "path": str(tmp_path / "s.jsonl"),
            "span": [1, 1]}


def test_verdicts_map_back_to_lesson_ids_in_any_order(tmp_path):
    for seed in ("a", "b", "c", "d"):
        r = recurrence.judge(find(tmp_path), POOL, seed, fake({"bb": "same", "cc": "related"}))
        assert r["error"] is None and recurrence.same(r) == ["entry-bb"] and recurrence.same(r, "related") == ["entry-cc"]
    orders = {tuple(recurrence.judge(find(tmp_path), POOL, s, fake({}))["order"]) for s in "abcdefgh"}
    assert len(orders) > 1  # the order really is shuffled
    text, _ = recurrence.prompt(find(tmp_path), POOL, "a")
    assert "entry-" not in text and "the excerpt" in text and "project app" in text  # blind: no ids


def test_bad_replies_are_refused(tmp_path):
    r = recurrence.judge(find(tmp_path), POOL, "a", fake({}, drop=True))
    assert r["error"] and r["verdicts"] == {}
    r = recurrence.judge(find(tmp_path), POOL, "a", lambda m, p, s: {"is_error": True, "result": "overloaded"})
    assert r["error"] == "overloaded"


def test_report_counts_recurrences_planted_positives_and_repeats(tmp_path):
    f = find(tmp_path)
    own = {**POOL, "entry-dd": {"symptom": "E", "cause": "dd", "fix": "f", "project": "-Users-x-Repos-app"}}
    runs = {"p1": {"pass": recurrence.judge(f, POOL, "p1", fake({"aa": "same"})),
                   "check": {"own": "entry-dd", **recurrence.judge(f, own, "p1/check", fake({"dd": "same", "aa": "same", "bb": "same"}))}},
            "p2": {"pass": recurrence.judge(f, POOL, "p2", fake({"cc": "related"}))}}
    real = {"cutoff": "2026-10-17T00:00:00Z", "counts": {"before the cut-off": 4},
            "problems": [{"id": p, "started": "2026-10-20T00:00Z", "hard": ["build"]} for p in ("p1", "p2")]}
    labels = {"made": "2026-11-25T00:00:00+00:00", "store": {"entries": list(POOL), "sha256": "ab" * 32}, "problems": runs}
    md = recurrence.report(real, labels, POOL, {"p1": "yes, | checked"})
    (tmp_path / "r.md").write_text(md)
    assert recurrence.hand(tmp_path / "r.md") == {"p1": "yes, | checked", "p2": ""}  # a re-run keeps Eashah's answers
    assert "**Result: 1 of 2 (50%) later problems" in md and "counted too: 2 of 2 (100%)" in md
    assert "\"same\" 1 of 1 times" in md and "2 of 3 (67%) verdicts" in md and "`p1` × `entry-bb`: different, then same" in md
    assert "Unstable: the \"same\" verdict for `p1` changed" in md
    assert "1 earlier hard finds have no lesson" in md and "$1.50 for 3 judge calls" in md
