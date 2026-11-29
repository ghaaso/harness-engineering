"""tier0.py's deciding parts without stores: the tuning pick, the grep baselines, the statistics, the probe comment.

    uv run --python 3.12 --with pytest pytest -q scripts/test_tier0.py
"""

import ast
import sys
from pathlib import Path

sys.path[:0] = [str(Path(__file__).resolve().parent), str(Path(__file__).resolve().parents[1] / "memory")]
import tier0  # noqa: E402


def hit(entry_id, coverage, same_template=False, ambiguous=False, status="verified"):
    return {"id": entry_id, "same_template": same_template, "ambiguous": ambiguous, "status": status,
            "coverage": coverage, "rank": 0.0}


def test_pick_refuses_wrong_leads_then_maximises_found_and_quiet():
    cases = [
        {"store": "a", "sibling": "p", "right": "R", "hits": [hit("R", 0.7), hit("X", 0.2)]},
        # a twin: the stored entry has the same generic template but holds a quarter of the query
        {"store": "a", "sibling": "t", "right": None, "hits": [hit("R", 0.25, same_template=True)]},
    ]
    marks, stats = tier0.pick(cases, {})
    assert stats["a"]["wrong_leads"] == 0 and stats["a"]["found"] == 1 and stats["a"]["quiet"] == 1
    assert stats["a"]["right_leads"] == 1
    assert marks["exact_coverage"] > 0.25 and marks["candidate"] > 0.25  # the twin is neither exact nor a candidate
    assert marks == {"lead": 0.7, "candidate": 0.6, "margin": 0.4, "exact_coverage": 0.5}  # ties go to the stricter


def test_pick_lets_the_gate_stop_a_twin_but_never_lets_a_wrong_fix_through():
    pos = {"store": "a", "sibling": "p", "right": "R", "hits": [hit("R", 0.95)]}
    twin = {"store": "a", "sibling": "t", "right": None, "hits": [hit("R", 0.95)]}  # same text: no mark separates them
    assert tier0.pick([twin, pos], {("t", "R"): "passed"}) is None  # the gate would show R's fix on the twin
    marks, stats = tier0.pick([twin, pos], {("t", "R"): "blocked"})
    assert stats["a"]["wrong_leads"] == 1 and stats["a"]["wrong_fixes"] == 0  # unavoidable: the gate must stop it
    near = dict(twin, hits=[hit("R", 0.85)])  # separable by the lead mark
    marks, stats = tier0.pick([near, pos], {("t", "R"): "blocked"})
    assert stats["a"]["wrong_leads"] == 0 and stats["a"]["right_leads"] == 1 and marks["lead"] == 0.9
    weaker = dict(pos, hits=[hit("R", 0.8)])  # leading it would also lead the twin: fewer wrong leads come first
    marks, stats = tier0.pick([near, weaker], {("t", "R"): "blocked"})
    assert stats["a"]["wrong_leads"] == 0 and stats["a"]["right_leads"] == 0 and marks["lead"] > 0.85


def test_6b_found_counts_the_runner_up_only_when_the_lookup_shows_it():
    case = {"store": "a", "sibling": "p", "right": "R", "hits": [hit("X", 0.7), hit("R", 0.65)]}

    def found(candidate):
        marks = {"lead": 0.9, "candidate": candidate, "margin": 0.4, "exact_coverage": 0.5}
        return tier0.tally([case], [tier0.first_two(case["hits"], marks)], marks, {})["a"]["found"]
    assert found(0.6) == 1 and found(0.66) == 0  # shown as the second candidate, then below the mark
    assert found(0.71) == 0  # nothing shown at all


def test_grep_baselines():
    def doc(family, text, order):
        return {"family": family, "text": text.casefold(), "words": tier0.words(text), "order": order}
    docs = {"notes": [doc("F", "ValueError: bad money rounding", "1"), doc("G", "something else entirely", "2")],
            "log": [doc(None, "Tidy money.py", 0)]}
    query = "Traceback ...\nValueError: bad money rounding for 1150"
    assert tier0.literal(query) == "valueerror: bad money rounding for"
    assert tier0.grep_found(docs, query, "F") == {"grep_line": False, "grep_words": True}
    assert tier0.grep_found(docs, "ValueError: bad money rounding", "F")["grep_line"]
    assert tier0.literal("assert (1, 2) == (3, 4)") == ""  # too little literal text to grep for
    assert not any(tier0.grep_found(docs, query, "H").values())
    crowd = {"notes": [doc("A", "ValueError bad money rounding", "1"), doc("B", "ValueError bad money rounding", "2"),
                       doc("F", "ValueError bad money", "3")], "log": []}
    assert not tier0.grep_found(crowd, query, "F")["grep_words"]  # third best is not among the first 2 hits


def test_statistics():
    lo, hi = tier0.wilson(0, 10)
    assert lo == 0 and abs(hi - 0.2775) < 0.001
    assert abs(tier0.mcnemar(10, 0) - 2 / 1024) < 1e-12 and tier0.mcnemar(3, 3) == 1.0 and tier0.mcnemar(0, 0) == 1.0


def test_comment_near_never_changes_behaviour():
    source = 'import x\n\n\n@decorate\ndef f(conn):\n    return conn.execute("""\n        SELECT 1\n        FROM t\n    """)\n'
    for line in range(1, 10):
        out = tier0.comment_near(source, line)
        assert out != source and ast.dump(ast.parse(out)) == ast.dump(ast.parse(source))
        assert "SELECT 1\n        FROM t" in out  # never inside the string
    assert tier0.comment_near(source, 8).splitlines()[4] == "# tier0 probe: a comment, behaviour unchanged"
