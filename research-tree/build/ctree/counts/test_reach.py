"""Count (5) against a hand-made store (names_fixture.FILES). Worked by hand in the comments."""
import pytest

from counts import reach
from counts.names_fixture import call, act, make_store, wiring
from counts.reach import count_reach, widths_of
from counts.names_map import MapView
from filefind.stores.build import open_store


@pytest.fixture(scope="module")
def store(tmp_path_factory):
    return make_store(tmp_path_factory.mktemp("r") / "s.sqlite")


def rd(n, rel, file="f1"):
    return call(n, [act("Read", "/repo/" + rel)], file=file)


def test_widths(store):
    v = MapView(open_store(store))
    # the map holds 8 files, so 7 others. edges into pkg/b.py: a (import, use), d (import, use), tests/test_b.py (import, use, test_import, test_name): 3 users.
    # name f is used by a, d, test_b: widest 3. Names defined elsewhere than b: run, g, d, test_f, test_g, zz = 6; b refers to none.
    assert widths_of(v, "pkg/b.py") == (3, 3, 0.0)
    # pkg/c.py: used by a (use, g) and named by tests/test_c.py (test_name, no import): 2 users; g used by a: widest 1.
    assert widths_of(v, "pkg/c.py")[:2] == (2, 1)
    # pkg/a.py: nobody uses it; refers to f and g of the 6 names defined elsewhere (f, g, d, test_f, test_g, zz): 2/6
    a, d = widths_of(v, "pkg/a.py"), widths_of(v, "pkg/d.py")
    assert a[:2] == (0, 0) and abs(a[2] - 2 / 6) < 1e-12 and d[:2] == (0, 0) and abs(d[2] - 1 / 6) < 1e-12
    assert widths_of(v, "docs/readme.md") is None      # not parsed: unknown, not zero


def jobs():
    # J1 (starts at 1): a, b, z, test_b within 3 calls of each other; then a, b again far later (the same pair)
    j1 = [rd(1, "pkg/a.py"), rd(2, "pkg/b.py"), rd(3, "far/z.py"), rd(4, "tests/test_b.py"), rd(20, "pkg/a.py"),
          rd(21, "pkg/b.py"), rd(26, "pkg/c.py"), rd(30, "docs/readme.md")]
    # J2 (starts at 100): a, b (again), c; a Grep and a Bash name no pair
    j2 = [call(100, [act("Read", "/repo/pkg/a.py")], file="g1", t=100), call(101, [act("Read", "/repo/pkg/b.py")], file="g1", t=101),
          call(102, [act("Read", "/repo/pkg/c.py"), act("Grep", "/repo/far")], file="g1", t=102)]
    return {"J2": j2, "J1": j1}


def test_count_5(store, monkeypatch):
    monkeypatch.setattr(reach, "ORDER_WINDOW", 1)
    r = count_reach(jobs(), wiring(store))
    p = r["places"]
    # visited files: a, b, z, test_b, readme, c (J1; J2 adds none): 6 distinct; readme is not parsed
    assert (p["distinct"], p["known"], p["unknown_language"], p["absent_from_map"]) == (6, 5, 1, 0)
    # users: a 0, b 3, z 0, test_b 0, c 2 -> sorted 0 0 0 2 3 ; share of the 7 other files: b 3/7, c 2/7
    assert r["users"]["n"] == 5 and r["users"]["max"] == 3 and r["users"]["p50"] == 0
    assert r["users_share"]["ge_0.5"] == 0 and r["users_share"]["ge_0.25"] == 2 and r["users_share"]["ge_0.05"] == 2
    # pairs of J1 (window 5 calls): ranks docs/readme 0, far/z 1, pkg/a 2, b 3, c 4, d 5, tests/test_b 6, test_c 7; ORDER_WINDOW 1
    #  (a,b) one folder: near      (a,z) ranks 2,1: near     (a,test_b) 2,6: no order, no edge, merge C3 is no event: far
    #  (b,z) ranks 3,1: no order, but event C2 touched both: linked_only     (b,test_b) 3,6: edge test_b->b: linked_only
    #  (z,test_b) 1,6: far.   c at call 26 is 5 calls after b (21): no pair (a window is 5 calls: 4 apart at most); readme at
    #  call 30 is 4 after c: (c,readme) ranks 4,0: far.
    # J2: (a,b) again (repeated), (a,c) and (b,c) one folder: near; the Grep names no pair.
    c = r["co_use"]
    assert c["occurrences"] == 10 and c["near_order"] == 5 and c["linked_only"] == 2 and c["far"] == 3
    assert c["repeated"] == 1 and c["near_order|repeated"] == 1
    assert c["distinct_pairs"] == 9 and c["pairs_in_2plus_jobs"] == 1
    assert c["not_adjacent_in_order"] == 5 and c["not_adjacent_in_order_or_links"] == 3


def test_order_window_decides_adjacency(store, monkeypatch):
    monkeypatch.setattr(reach, "ORDER_WINDOW", 5)
    c = count_reach(jobs(), wiring(store))["co_use"]
    # with 5 places apart still adjacent only (a,test_b) 4... every pair of the 7 files is within 6: (z,test_b) 5 too;
    # only pairs with rank gap > 5 are far: none here.
    assert c.get("far", 0) == 0 and c.get("linked_only", 0) == 0 and c["near_order"] == 10
