"""The lookup's interface (unit ct-lookup-iface): types, the store's side, the fake store. Hand-made data only.
Run in ctree-counts:1 with in-image.sh."""
import datetime as dt

import pytest

import maps.core  # noqa: F401  first: it makes filefind.stores importable without numpy
from filefind.stores.links import STORED
from lookup import (RARITY, REACH_KINDS, SCORE_FLOOR, Act, Entry, Store, Trace, command_context, holds, is_area,
                    template)
from lookup.fake_store import FakeStore

T = dt.datetime(2026, 12, 5, 12, 0, tzinfo=dt.timezone.utc)


def E(i, **kw):
    kw.setdefault("kind", "finding")
    kw.setdefault("state", "settled")
    kw.setdefault("claim", f"claim of {i}")
    return Entry(i, **kw)


def test_settled_sizes_are_the_verdicts():
    assert RARITY == 0.001
    assert SCORE_FLOOR is None
    assert set(REACH_KINDS) == set(STORED) and len(REACH_KINDS) == 5


def test_act_is_checked():
    Act("place", "/r", T, path="a.py", range=(1, 3))
    with pytest.raises(ValueError):
        Act("read", "/r", T)
    with pytest.raises(ValueError):
        Act("place", "r", T)
    with pytest.raises(ValueError):
        Act("place", "/r", dt.datetime(2026, 12, 5, 12, 0))
    with pytest.raises(ValueError):
        Act("place", "/r", T, range=(5, 2))


def test_entry_is_checked():
    E("a", places=("pkg/a.py", "pkg/", "."), handles=(("ident", "beta"),), trace=(Trace("pkg/a.py", "f00"),))
    for bad in (dict(places=("/abs/a.py",)), dict(places=("../a.py",)), dict(state="verified"), dict(kind="note"),
                dict(handles=(("idents", "x"),)), dict(handles=(("ident", ""),)), dict(trace=(("a.py", "h"),))):
        with pytest.raises((ValueError, TypeError)):
            E("a", **bad)


def test_places_and_areas():
    assert is_area("pkg/") and is_area(".") and not is_area("pkg/a.py")
    assert holds("pkg/", "pkg/a.py") and holds(".", "x.py") and holds("pkg/a.py", "pkg/a.py")
    assert not holds("pkg/a.py", "pkg/a.pyc") and not holds("pk/", "pkg/a.py")


def test_fake_store_is_a_store_and_answers_by_key():
    s = FakeStore([E("a", places=("pkg/a.py",), handles=(("ident", "beta"), ("tmpl", "boom <N>"))),
                   E("b", places=("pkg/",), handles=(("ident", "beta"),)),
                   E("c", places=("pkg/b.py",), state="superseded", superseded_by="a")])
    assert isinstance(s, Store)
    assert s.count() == 3
    assert s.at_place("pkg/a.py") == {"a"} and s.at_place("pkg/") == {"b"} and s.at_place("pkg") == frozenset()
    assert s.with_handle("ident", "beta") == {"a", "b"} and s.with_handle("ident", "gamma") == frozenset()
    assert s.with_handle("tmpl", "boom <N>") == {"a"}
    assert s.get("c").superseded_by == "a"
    with pytest.raises(KeyError):
        s.get("zz")
    with pytest.raises(ValueError):
        FakeStore([E("a"), E("a")])


def test_coverage_keeps_words_the_store_lacks():
    s = FakeStore([E("a", claim="alembic revision fails", handles=(("prose", "migration head mismatch"),)),
                   E("b", claim="eas build fails"), E("c", claim="eas android build")])
    got = dict(s.by_words("alembic zzzunknownword", 10))
    assert set(got) == {"a"} and 0 < got["a"] < 1          # the unknown word stays in the denominator
    assert dict(s.by_words("migration head", 10)) == {"a": 1.0}  # prose handles are indexed
    assert s.by_words("eas build", 10) == [("b", 1.0), ("c", 1.0)]               # equal coverage: ties by id
    ranked = s.by_words("android fails", 10)                                    # 'android' is rarer than 'fails'
    assert [i for i, _ in ranked][:1] == ["c"] and ranked[0][1] > ranked[1][1]
    assert len(s.by_words("fails", 1)) == 1 and s.by_words("", 5) == []


def test_recipes_are_the_replayed_ones():
    from counts.reader import error_template
    err = "Exit code 1\nKeyError: 'x' at /tmp/a.py line 12 sha deadbeef1"
    assert template(err) == error_template(err) and "<N>" in template(err)
    assert command_context("cd x && git status | grep y") == "git status grep"
    assert command_context("") == ""
