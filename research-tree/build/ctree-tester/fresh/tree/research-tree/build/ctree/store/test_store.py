"""The store's read side over a hand-made JSON-lines file (piece 1.4). Hand-made fixtures only. Run in ctree-counts:1
with in-image.sh. Each test names the wrong version it catches."""
import dataclasses
import json
import pathlib

import pytest

import maps.core  # noqa: F401  first: it makes filefind.stores importable without numpy
from lookup import Entry, Store
from lookup.fake_store import FakeStore
from lookup.test_steps import repo, run, ids  # noqa: F401  (the repo fixture: a hand-made repository and its map)
from store import JsonlStore, StoreError, abstain, is_binding, load

FIX = pathlib.Path(__file__).parent / "fixtures" / "small.jsonl"


def line(**kw):
    d = dict(id="x", kind="finding", state="settled", claim="a claim", body="", places=[], body_only=False,
             handles=[], trace=[], not_when=[], superseded_by=None)
    d.update(kw)
    return json.dumps(d)


def write(tmp_path, *lines):
    p = tmp_path / "s.jsonl"
    p.write_text("".join(x + "\n" for x in lines))
    return p


# ---- the same contract as 1.1a's FakeStore (both built from the same entries)

@pytest.fixture(params=["fake", "jsonl"])
def both(request):
    es = load(FIX)
    return FakeStore(es) if request.param == "fake" else JsonlStore(es)


def test_contract_by_key(both):
    s = both
    assert isinstance(s, Store) and s.count() == 5
    assert s.at_place("kit/") == {"ks-no-edit-kit-aaaaaa"} and s.at_place("kit") == frozenset()
    assert s.at_place(".") == {"ks-which-db-dddddd"}
    assert s.with_handle("ident", "env.py") == {"ks-alembic-head-bbbbbb", "ks-eas-build-cccccc"}   # df of an ident
    assert s.with_handle("tmpl", "CommandError: Multiple heads") == {"ks-alembic-head-bbbbbb"}
    assert s.with_handle("ident", "nope") == frozenset()
    assert s.get("ks-old-eeeeee").superseded_by == "ks-which-db-dddddd"
    with pytest.raises(KeyError):
        s.get("zz")


def test_contract_by_words(both):
    s = both
    got = dict(s.by_words("alembic zzzunknownword", 10))
    assert set(got) == {"ks-alembic-head-bbbbbb"} and 0 < got["ks-alembic-head-bbbbbb"] < 1  # unknown word kept in denominator
    assert dict(s.by_words("migration head", 10)) == {"ks-alembic-head-bbbbbb": 1.0}           # prose handles are indexed
    assert s.by_words("", 5) == [] and s.by_words("zzzunknownword", 5) == [] and s.by_words("an of", 5) == []
    assert len(s.by_words("the", 1)) <= 1


def test_the_two_stores_rank_alike():
    """Wrong version caught: an index whose IDF, denominator or tie order differs from the interface's contract."""
    es = load(FIX)
    f, j = FakeStore(es), JsonlStore(es)
    for q in ("build fails", "kit folder", "the pilot database sqlite", "gradle android build broke unknownword", "edit"):
        a, b = f.by_words(q, 10), j.by_words(q, 10)
        assert [i for i, _ in a] == [i for i, _ in b], q
        assert [c for _, c in a] == pytest.approx([c for _, c in b]), q


def test_ties_by_id_and_limit():
    es = [Entry(i, "finding", "settled", "eas build fails") for i in ("b", "a", "c")]
    s = JsonlStore(es)
    assert s.by_words("eas build", 10) == [("a", 1.0), ("b", 1.0), ("c", 1.0)]
    assert s.by_words("eas build", 2) == [("a", 1.0), ("b", 1.0)]    # wrong version: limit applied before the tie order


def test_rarer_word_ranks_higher():
    s = JsonlStore([Entry("a", "finding", "settled", "fails alike"), Entry("b", "finding", "settled", "fails alike"),
                    Entry("c", "finding", "settled", "fails android")])
    r = s.by_words("android fails", 10)
    assert r[0][0] == "c" and r[0][1] > r[1][1]


def test_prose_words_come_from_the_claim_and_prose_handles_only():
    """Wrong version caught: indexing the body, or the identifiers (those are exact handles, not coverage: KS 4.1 b)."""
    s = JsonlStore([Entry("a", "finding", "settled", "plain claim", body="secretbodyword", handles=(("ident", "idword"),))])
    assert s.by_words("secretbodyword", 5) == [] and s.by_words("idword", 5) == []


# ---- reading the file

def test_load_the_fixture_and_count():
    s = JsonlStore.load(FIX)
    c = s.counts()
    assert c == {"entries": 5, "binding": 1, "by_state": {"settled": 2, "unconfirmed": 1, "open": 1, "superseded": 1},
                 "by_kind": {"ruling": 1, "fact": 1, "finding": 1, "open_question": 1, "decision": 1},
                 "handles": {"ident": 3, "prose": 2, "action": 1, "tmpl": 1, "ctx": 1}}
    e = s.get("ks-no-edit-kit-aaaaaa")
    assert e.body_only is True and e.trace[0].path == "kit/RULES.md" and e.trace[0].span is None
    assert e.not_when == ("build outputs",) and ("prose", "do not modify the kit") in e.handles
    assert s.binding_ids() == frozenset({"ks-no-edit-kit-aaaaaa"})


def test_binding_is_settled_and_a_binding_kind():
    """Wrong version caught: binding for every settled entry, or for a ruling that is only unconfirmed."""
    E = lambda k, st: Entry("a", k, st, "c")
    assert is_binding(E("ruling", "settled")) and is_binding(E("decision", "settled")) and is_binding(E("convention", "settled"))
    assert not is_binding(E("fact", "settled")) and not is_binding(E("finding", "settled"))
    assert not is_binding(E("ruling", "unconfirmed")) and not is_binding(E("ruling", "contested"))
    assert not is_binding(E("ruling", "stale")) and not is_binding(E("ruling", "cold"))


def test_a_stored_binding_mark_that_differs_is_refused(tmp_path):
    ok = line(id="a", kind="ruling", binding=True)
    load(write(tmp_path, ok))
    for bad in (line(id="a", kind="ruling", binding=False), line(id="a", kind="fact", binding=True),
                line(id="a", kind="ruling", state="unconfirmed", binding=True)):
        with pytest.raises(StoreError, match="line 1.*binding"):
            load(write(tmp_path, bad))


@pytest.mark.parametrize("bad,why", [
    ("{not json", "json"), (json.dumps([1]), "object"), (line(kind="note"), "kind"), (line(state="verified"), "state"),
    (line(places=["/abs/a.py"]), "place"), (line(handles=[["idents", "x"]]), "handle"), (line(handles=[["ident"]]), "handle"),
    (line(trace=[{"path": "a.py"}]), "trace"), (line(id=""), "id"), (line(claim=""), "claim"),
    (json.dumps({"id": "x", "kind": "fact"}), "state"), (line(body_only="yes"), "body_only"),
    (line(not_when="oops"), "not_when"), (line(places="pkg/"), "places"),
])
def test_a_bad_line_is_refused_with_its_number(tmp_path, bad, why):
    """Wrong version caught: a loader that skips or half-reads a bad line (a silent hole in the store)."""
    with pytest.raises(StoreError, match=r"line 2"):
        load(write(tmp_path, line(id="ok"), bad))


def test_duplicate_ids_are_refused_and_blank_lines_are_not(tmp_path):
    with pytest.raises(StoreError, match="line 2.*twice"):
        load(write(tmp_path, line(id="a"), line(id="a")))
    p = tmp_path / "b.jsonl"
    p.write_text(line(id="a") + "\n\n" + line(id="b") + "\n")
    assert [e.id for e in load(p)] == ["a", "b"]
    assert JsonlStore.load(write(tmp_path)).count() == 0 and JsonlStore([]).by_words("x", 3) == []


def test_a_missing_superseded_successor_is_refused(tmp_path):
    with pytest.raises(StoreError, match="superseded_by.*zz"):
        load(write(tmp_path, line(id="a", state="superseded", superseded_by="zz")))


# ---- abstention (KS 4.1 step 4, 4.2: coverage and margin only; the exact-handle part belongs to the caller)

def test_abstain_by_coverage_and_margin():
    """Wrong version caught: ignoring the margin (two near-equal hits make a lead), or the cut at theta_lead."""
    assert abstain([]) == "miss"
    assert abstain([("a", 0.9)]) == "lead" and abstain([("a", 0.5)]) == "lead"
    assert abstain([("a", 0.9), ("b", 0.8)]) == "candidate"            # margin 0.1 < 0.2
    assert abstain([("a", 0.9), ("b", 0.5)]) == "lead"
    assert abstain([("a", 0.4)]) == "candidate" and abstain([("a", 0.3)]) == "candidate"
    assert abstain([("a", 0.29)]) == "miss"
    assert abstain([("a", 0.45), ("b", 0.0)], theta_lead=0.4) == "lead"


def test_the_starting_values_are_the_designs():
    from store import THETA_LEAD, THETA_CAND, MU
    assert (THETA_LEAD, THETA_CAND, MU) == (0.5, 0.3, 0.2)


# ---- the lookup over this store (the real call, on a hand-made repository)

def test_lookup_over_the_file_binds_a_ruling_at_its_area(repo, tmp_path):
    """Wrong version caught: a store whose places differ from the lookup's exact keys (a folder without its '/')."""
    p = write(tmp_path,
              line(id="r", kind="ruling", claim="pkg is frozen", body="whole body", places=["pkg/"]),
              line(id="f", kind="fact", claim="beta returns one", places=["pkg/b.py"]),
              line(id="o", kind="open_question", state="open", claim="which gamma", places=["pkg/c.py"]))
    s = JsonlStore.load(p)
    res = run(repo, None, store=s, path="pkg/a.py")
    assert ids(res.binding) == ["r", "f"] and res.binding[0].entry.body == "whole body"   # f: a.py uses b.py (reach)
    assert "o" not in ids(res.binding)                                                      # open: never binding
    res = run(repo, None, store=s, kind="prompt", text="which gamma")
    assert "o" in ids(res.others)                                                           # found by prose, labelled
    assert "open" in next(c for c in res.others if c.id == "o").labels
