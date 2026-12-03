"""The runner and its wiring to ctree/maps (0.3a), on hand-made records."""
import json

from counts.names_run import maps_wiring, run
from counts.names_fixture import make_store, wiring
from counts.routing import count_routing


def test_a_path_in_no_repository_has_no_place():
    w = maps_wiring()
    assert w.locate("/nonexistent-dir-xyz/a.py", None, 0) is None


def test_run_over_a_records_folder(tmp_path):
    calls = [{"file": "f", "job": "J", "agent": None, "n": i + 1, "t": float(i), "ts": "2025-06-02T00:00:00.000000Z",
              "window": 100 + 10 * i, "out": 5, "tokens": 105 + 10 * i, "gap": None, "mut": False, "in": 0, "cc": 0,
              "cr": 0, "comp": {"catalog": 50, "packet": 10},
              "acts": [{"tool": "Read", "path": "/repo/pkg/a.py", "keys": [], "mut": False, "ok": ok, "err": err,
                        "result_tok": 3}]} for i, (ok, err) in enumerate([(False, "File does not exist <P>"),
                                                                           (None, "File does not exist <P>"),
                                                                           (False, "Error: No such file or directory <P>"),
                                                                           (False, "boom")])]
    (tmp_path / "calls.jsonl").write_text("\n".join(json.dumps(c) for c in calls) + "\n")
    (tmp_path / "sessions.jsonl").write_text(json.dumps({"file": "f", "cwd": "/repo"}) + "\n")
    store = make_store(tmp_path / "s.sqlite")
    out = run(str(tmp_path), wiring=wiring(store))
    assert out["names_4"]["groups"]["file"]["exists"] == 4
    assert out["names_4"]["groups"]["file"]["notfound_by_result"] == 2     # not the None, not "boom"
    assert out["reach_5"]["places"]["distinct"] == 1
    assert out["routing_6"]["files"] == {"main": 1}
    assert run(str(tmp_path), only=("routing",), prefix="other")["routing_6"]["files"] == {}
