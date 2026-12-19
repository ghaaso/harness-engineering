"""Count (6): the replay of D8's test and the line, on hand-made records. Worked by hand in the comments."""
import json

import pytest

from counts.routing import constants, policies, simulate, start_facts, units_of, count_routing


def row(n, window, path, keys, tok, gap=None, mut=False, out=10, agent=None):
    return {"file": "f", "agent": agent, "n": n, "window": window, "out": out, "tokens": window + out, "gap": gap,
            "mut": mut, "in": 0, "cc": window, "cr": 0, "comp": {"catalog": 100, "packet": 50},
            "acts": [{"path": path, "keys": keys, "result_tok": tok}]}


def rows(gap2=None):
    # units: calls 0,1 in /r/a; calls 2,3 in /r/b; call 4 in /r/c, which refers to the first item (x.py)
    return [row(1, 150, "/r/a/x.py", ["/r/a/x.py"], 400),
            row(2, 560, "/r/a/y.py", ["/r/a/y.py"], 300),
            row(3, 870, "/r/b/z.py", ["/r/b/z.py"], 100, gap=gap2),
            row(4, 980, "/r/b/z.py", ["/r/b/z.py"], 50),
            row(5, 1040, "/r/c/q.py", ["/r/a/x.py"], 20)]


CONSTS = {"Wstar": None, "p_lapse": 0.0}


def test_units():
    assert units_of(rows()) == [(0, 2), (2, 4), (4, 5)]
    # a call with no path stays in its unit
    rr = rows()
    rr[1]["acts"] = [{"path": None, "keys": [], "result_tok": 0}]
    assert units_of(rr) == [(0, 2), (2, 4), (4, 5)]


def test_stay_is_the_recording():
    s = simulate(rows(), lambda x: False, CONSTS, "main")
    # counted: sum of window + out = 160 + 570 + 880 + 990 + 1050
    assert s["counted"] == 3650 and s["fresh"] == 0 and s["boundaries"] == 2
    # meter: call 1 all fresh 1.25*150 + 50 = 237.5; call 2 cached min(560, 160)=160: 16 + 500 + 50 = 566;
    # call 3 cached 570: 57 + 375 + 50 = 482; call 4 cached 880: 88 + 125 + 50 = 263; call 5 cached 990: 99 + 62.5 + 50 = 211.5
    assert s["meter"] == 1760.0


def test_lapse_makes_the_call_fresh():
    s = simulate(rows(gap2=4000), lambda x: False, CONSTS, "main")
    assert s["meter"] == 1760.0 - 482 + (1.25 * 870 + 50)        # call 3 priced all fresh
    assert simulate(rows(gap2=4000), lambda x: False, CONSTS, "helper")["meter"] == s["meter"]
    # 400 s is no lapse for a main session (cache lives 3600 s), but is one for a helper (300 s)
    assert simulate(rows(gap2=400), lambda x: False, CONSTS, "main")["meter"] == 1760.0
    assert simulate(rows(gap2=400), lambda x: False, CONSTS, "helper")["meter"] == s["meter"]


def test_replacing_at_every_boundary():
    s = simulate(rows(), lambda x: True, CONSTS, "main")
    # boundary at call index 2: no held item is needed by the unit (its own item is made inside it): S = 0; W = 870,
    #   D = 870 - 150 = 720; the window falls to 150; items x.py, y.py are dropped; charged r + S = 160.
    # call 3: 260 window; boundary at index 4: W = 1040 - 720 = 320, S = 0 (x.py is dropped, so not held), D = 170,
    #   charged 160; the call refers to x.py, which is read again: +400 back into the window, so 1040 - 490 = 550.
    # counted: 160 + 570 + (160 + 160) + 270 + (160 + 560)
    assert s["counted"] == 2040 and s["fresh"] == 2 and s["boundaries"] == 2 and s["reread"] == 400


def test_a_held_item_the_unit_needs_is_kept():
    rr = rows()
    rr[4]["acts"] = [{"path": "/r/c/q.py", "keys": ["/r/b/z.py"], "result_tok": 20}]    # now refers to z.py (call 3's item)
    s = simulate(rr, lambda x: True, CONSTS, "main")
    # at index 4 the unit needs the items of call indexes 2 and 3, both keyed z.py and held (100 + 50): S = 150,
    # W = 1040 - 720 = 320 -> D = 320 - 150 - 150 = 20; charged 160 + 150; the call's window 1040 - 740 = 300
    # counted: 160 + 570 + 320 + 270 + (160 + 150) + (300 + 10)
    assert s["counted"] == 160 + 570 + 320 + 270 + 310 + 310 and s["reread"] == 0


def test_rules():
    p = policies({"Wstar": 500, "p_lapse": 0.01})
    x = {"W": 499, "D": 100, "S": 0, "m": 1, "m_est": 1, "r": 160}
    assert not p["line"](x) and p["line"]({**x, "W": 500})            # replace at the line, not below it
    assert not p["test"](x)                                           # stay: D*m = 100 < r + S = 160
    assert p["test"]({**x, "D": 160}) and p["test"]({**x, "D": 80, "m": 2}) is True    # 160 is not < 160
    assert not p["test"]({**x, "D": 80, "m": 2, "S": 1})              # 160 < 161: stay
    assert not p["test_est"]({**x, "D": 200, "m": 9, "m_est": 0})     # the estimate decides, not the real m
    # meter: stay if 0.01*D*m + p*W*m < r + S: 0.01*100*1 + 0.01*499*1 = 5.99 < 160 stay; at W = 20000 the lapse term wins
    assert not p["test_meter"](x) and p["test_meter"]({**x, "W": 20000})
    assert not p["test_meter10"]({**x, "D": 1000}) and p["test_meter10"]({**x, "D": 1700}) is True   # 0.1*D vs 160


def test_constants_and_line(tmp_path):
    def f(n0, w0, step, mut_at, gaps, agent=None):
        out = []
        for i in range(5):
            r = row(i + 1, w0 + step * i, "/r/a/x.py", [], 0, gap=None if i == 0 else gaps[i - 1], mut=(i + 1 == mut_at),
                    agent=agent)
            r["file"] = f"file{n0}"
            out.append(r)
        return out
    recs = f(1, 100, 50, 2, [10, 10, 10, 10]) + f(2, 200, 100, 1, [10, 10, 10, 4000])
    p = tmp_path / "calls.jsonl"
    p.write_text("\n".join(json.dumps(r) for r in recs) + "\n")
    assert start_facts(recs[:5]) == (100, 110 + 160, 50.0)
    k = constants(p)["main"]
    # F median(100, 200) = 150; R: file 1 up to call 2: 110 + 160 = 270; file 2 at call 1: 210 -> 240; g median(50, 100) = 75
    assert (k["F"], k["R"], k["g"]) == (150, 240, 75)
    assert abs(k["Wstar"] - (150 + (2 * 240 * 75) ** 0.5)) < 1e-9
    assert k["p_lapse"] == 1 / 8                                       # one gap of 8 is above 3600 s
    out = count_routing(p)
    assert out["files"] == {"main": 2} and out["totals"]["main"]["stay.fresh"] == 0
    assert out["totals"]["main"]["real.counted"] == sum(r["tokens"] for r in recs)


def test_a_file_must_be_contiguous(tmp_path):
    a, b = row(1, 100, "/r/a/x", [], 0), row(1, 100, "/r/a/x", [], 0)
    b["file"] = "g"
    p = tmp_path / "c.jsonl"
    p.write_text("\n".join(json.dumps(r) for r in (a, b, a)) + "\n")
    with pytest.raises(ValueError):
        constants(p)


def test_a_recorded_fall_of_the_window_starts_an_epoch():
    rr = [row(1, 1000, "/r/a/x", ["k"], 0, out=0), row(2, 450, "/r/a/x", ["k"], 0, out=0)]
    # 450 < half of 1000: the window was rewritten: all fresh. 1.25*1000 + 1.25*450 = 1812.5 (not 1250 + 45 + 1.25*0)
    assert simulate(rr, lambda x: False, CONSTS, "main")["meter"] == 1812.5
    rr[1]["window"] = 500                # exactly half is not a fall: cached = min(500, 1000) = 500
    assert simulate(rr, lambda x: False, CONSTS, "main")["meter"] == 1250 + 50
