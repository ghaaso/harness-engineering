"""Count (4) against a hand-made store. Expected numbers are worked out in the comments."""
import pytest

from counts.names import count_names
from counts.names_fixture import act, call, make_store, wiring


@pytest.fixture(scope="module")
def w(tmp_path_factory):
    return wiring(make_store(tmp_path_factory.mktemp("n") / "s.sqlite"))


def jobs():
    nf = dict(ok=False, notfound=True)
    j1 = [
        call(1, [act("Write", "/repo/src/new.py", mut=True, keys=["/repo/src/new.py"])]),       # a Write is no name
        call(2, [act("Read", "/repo/pkg/a.py")]),                                                # exists
        call(3, [act("Read", "/repo/pkg/aa.py", **nf)]),                                         # missing; nearest pkg/a.py ...
        call(4, [act("Read", "/repo/pkg/a.py")]),                                                # ... used 1 call later: corrected
        call(5, [act("Read", "/repo/src/new.py")]),                                              # made by the Write
        call(6, [act("Glob", "/repo/pkg")]),                                                     # a folder: exists
        call(7, [act("Read", "/elsewhere/x.py")]),                                               # under no repository
        call(8, [act("Read", "/repo/gen.py")]),                                                  # missing, yet the read worked
        call(9, [act("Bash", "/repo/pkg/b.py")]),                                                # weak name, apart
        call(10, [act("Read", "/repo/ghost.py", **nf)]),                                         # missing; no near name
        call(11, [act("Read", "/repo/ghost.py", **nf)]),                                         # a failed read does not make it exist
        call(30, [act("Read", "/repo/pkg/zz.py", **nf)]),                                        # missing; nothing used near it
        call(40, [act("Read", "/repo/other/b.py", ok=True)]),                                    # missing; same file name elsewhere
    ]
    j2 = [call(1, [act("Read", "/repo/pkg/a.py")], file="f2")]
    j3 = [call(1, [act("Read", "/bad/x.py")], file="f3")]                                        # map cannot be had
    return {"J1": j1, "J2": j2, "J3": j3}


def test_count_4(w):
    r = count_names(jobs(), w)
    g = r["groups"]
    # file group: Reads of calls 2,3,4,5,7,8,10,11,30,40 (10) + J2 (1) + J3 (1) = 12
    f = g["file"]
    assert f["acts"] == 12
    assert (f["exists"], f["made"], f["missing"], f["outside"], f["nomap"]) == (3, 1, 6, 1, 1)
    # exists: call 2, 4, J2; made: call 5; missing: 3, 8, 10, 11, 30, 40; outside: 7; nomap: J3
    assert f["checked"] == 10
    assert f["notfound_by_result"] == 4 and f["missing|notfound"] == 4 and f["missing|other"] == 2
    # nearest offered for calls 3 and 30 (same folder, close names) and 40 (same file name elsewhere); not for 8 and 10
    assert f["nearest_offered"] == 3
    # call 3's near names include pkg/a.py, used at call 4 (<= 5 calls later, ok): corrected; call 40's near is other/b.py... pkg/b.py
    # (not used after it); calls 10, 30: no use.
    assert f["corrected"] == 1
    assert f["missing_per_100_checked"] == round(100 * 6 / 10, 3)
    assert g["path"]["acts"] == 1 and g["path"]["exists"] == 1
    assert g["bash"]["acts"] == 1 and g["bash"]["exists"] == 1
    assert r["jobs_with_missing"] == 1 and r["jobs_with_notfound_result"] == 1
    assert r["map_errors"] == {"RuntimeError": 1} and r["maps_opened"] == 1
    assert r["calls_with_acts"] == 15


def test_without_any_map_nothing_is_missing(tmp_path):
    from counts.names_map import Wiring
    nowhere = Wiring(lambda p, c, t: ("/repo", "c1"), lambda r, c: None)
    r = count_names(jobs(), nowhere)
    assert r["groups"]["file"].get("missing", 0) == 0 and r["groups"]["file"]["nomap"] == 10
    assert r["groups"]["file"]["outside"] == 2
    assert r["groups"]["file"]["notfound_by_result"] == 4      # the transcript's side needs no map
