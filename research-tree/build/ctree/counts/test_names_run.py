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


def test_one_commit_pins_a_transcript_to_its_first_acts_commit(tmp_path):
    from counts.names_map import Wiring
    from counts.names_fixture import FILES, act, call
    from counts.names import count_names
    old = make_store(tmp_path / "old.sqlite")
    new = make_store(tmp_path / "new.sqlite", files={k: v for k, v in FILES.items() if k != "pkg/a.py"})
    # the repository moves from c1 (has pkg/a.py) to c2 (does not) at time 5; both acts below are of one transcript file
    w = Wiring(lambda p, cwd, ts: ("/repo", "c1" if ts < 5 else "c2"), lambda r, c: str({"c1": old, "c2": new}[c]))
    jobs = {"J": [call(1, [act("Read", "/repo/pkg/b.py")], t=1), call(2, [act("Read", "/repo/pkg/a.py")], t=9)]}
    g = lambda **k: count_names(jobs, w, **k)["groups"]["file"]   # noqa: E731
    assert (g()["exists"], g()["missing"]) == (1, 1)                       # act 2 is placed at c2: a.py is missing
    assert (g(one_commit=True)["exists"], g(one_commit=True).get("missing", 0)) == (2, 0)   # both at c1
