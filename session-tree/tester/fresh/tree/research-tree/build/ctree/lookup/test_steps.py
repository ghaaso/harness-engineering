"""J9 steps 1 to 4 on a hand-made repository and a hand-made store (no real data). Run in ctree-counts:1 with
in-image.sh. Each invariant the design states has a test that a plausible wrong version fails (named in the test)."""
import datetime as dt
import sqlite3

import pytest

import maps.core as core  # first: it makes filefind.stores importable without numpy
from maps import map_at, span_ids, worktree_map
from maps.test_maps import T0, git
from lookup import Act, Entry, Manifest, Store, Trace, lookup
from lookup.fake_store import FakeStore
from lookup.scrub import Scrubber

NOW = dt.datetime(2026, 12, 5, 12, 0, tzinfo=dt.timezone.utc)
A_PY = "from pkg.b import beta\n\ndef alpha():\n    return beta()\n"
B_PY = "def beta():\n    return 1\n"
C_PY = "def gamma():\n    return 3\n"
T_PY = "from pkg.b import beta\n\ndef test_beta():\n    assert beta() == 1\n"
JWT = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0In0.c2lnbmF0dXJlXzEyMw"
LIVE = "live-secret-0042"
SCRUB = Scrubber([LIVE])


@pytest.fixture()
def repo(tmp_path, monkeypatch):
    monkeypatch.setenv("CTREE_MAPS_DIR", str(tmp_path / "maps"))
    for f in (core._common_dir, core._root_of, core._reflog):
        f.cache_clear()
    r = tmp_path / "proj"
    (r / "pkg").mkdir(parents=True)
    (r / "tests").mkdir()
    git(r, "init", "-q", "-b", "main")
    for p, t in (("pkg/a.py", A_PY), ("pkg/b.py", B_PY), ("pkg/c.py", C_PY), ("tests/test_b.py", T_PY)):
        (r / p).write_text(t)
    git(r, "add", "-A")
    git(r, "commit", "-q", "-m", "first: beta and alpha", t=T0)
    (r / "pkg" / "c.py").write_text(C_PY + "\ndef delta():\n    return 4\n")
    (r / "pkg" / "b.py").write_text(B_PY + "\n# touched with c\n")
    git(r, "commit", "-q", "-am", "second: gamma grows", t=T0 + 100)
    c = git(r, "rev-parse", "HEAD")
    con = sqlite3.connect(map_at(str(r), c))
    yield r, con
    con.close()


def blob(con, path):
    return con.execute("SELECT blob FROM files WHERE path = ?", (path,)).fetchone()[0]


def E(i, **kw):
    kw.setdefault("kind", "finding")
    kw.setdefault("state", "settled")
    kw.setdefault("claim", f"claim {i}")
    return Entry(i, **kw)


def run(repo, entries, store=None, **act):
    r, con = repo
    kind = act.pop("kind", "place")
    tree = act.pop("tree", None)
    manifest = act.pop("manifest", Manifest())
    a = Act(kind, str(r), NOW, **act)
    return lookup(a, store or FakeStore(entries), con, tree=tree, manifest=manifest, scrubber=SCRUB)


def ids(cands):
    return [c.id for c in cands]


def ents(cands):
    return [c for c in cands if c.what == "entry"]


# ---- step 1: scrubbed before anything else touches it

class SpyStore(FakeStore):
    def __init__(self, entries):
        super().__init__(entries)
        self.seen = []

    def at_place(self, place):
        self.seen.append(place)
        return super().at_place(place)

    def with_handle(self, kind, value):
        self.seen.append(value)
        return super().with_handle(kind, value)

    def by_words(self, text, limit):
        self.seen.append(text)
        return super().by_words(text, limit)


def test_the_act_is_scrubbed_before_the_store_sees_it(repo):
    """Wrong version caught: the record built from the raw act (text sent to the word index, the command to the
    handles) and scrubbed afterwards, or the error template made before the scrub."""
    s = SpyStore([E("x", places=("pkg/b.py",))])
    res = run(repo, None, store=s, kind="error", path="pkg/a.py",
              text=f"Traceback: bad token {JWT} for owner@example.com using {LIVE} in alpha",
              command=f"curl -H 'Authorization: Bearer {LIVE}' https://u:pw12345@h.example/x")
    assert s.seen and isinstance(s, Store)
    for raw in (JWT, LIVE, "owner@example.com", "pw12345"):
        assert not any(raw in v for v in s.seen), raw
        q = res.question
        assert raw not in q.text and raw not in (q.command or "") and not any(raw in v for _, v in q.handles)
    assert "alpha" in q.text and "<jwt>" in q.text   # identifiers survive, placeholders are typed


def test_return_time_scrub(repo):
    """Wrong version caught: entries returned as the store holds them (a secret live now, unknown at write time)."""
    res = run(repo, [E("x", places=("pkg/a.py",), body=f"use {LIVE} here", claim=f"key {LIVE}")], path="pkg/a.py")
    (c,) = res.binding
    assert LIVE not in c.entry.body and LIVE not in c.entry.claim and "<secret>" in c.entry.body


def test_the_record(repo):
    res = run(repo, [], path="pkg/a.py", range=(3, 4))
    q = res.question
    assert q.path == "pkg/a.py" and q.places == ("pkg/a.py",) and q.range == (3, 4)
    assert {"alpha", "beta"} <= q.symbols and {"alpha", "beta", "a"} <= q.idents
    assert run(repo, [], kind="command", command="git status | grep x", cwd=str(repo[0])).question.handles == \
        (("ctx", "git status grep"),)
    err = run(repo, [], kind="error", text="KeyError: 'beta' at line 12").question
    assert err.handles == (("tmpl", "KeyError: <S> at line <N>"),) and "KeyError" in err.idents
    # a prompt with no path takes the files it names as its places
    assert run(repo, [], kind="prompt", text="look at pkg/b.py please").question.places == ("pkg/b.py",)


# ---- step 2: reach, one hop, in the right direction

def test_reach_is_the_users_of_the_entrys_file(repo):
    """Wrong version caught: reach taken the other way (an act at a file used BY the entry's file)."""
    es = [E("on_b", places=("pkg/b.py",)), E("on_a", places=("pkg/a.py",)), E("on_c", places=("pkg/c.py",))]
    at_a = run(repo, es, path="pkg/a.py")
    assert ids(at_a.binding) == ["on_a", "on_b"]          # a.py uses b.py: on_b's reach holds a.py
    assert {c.id: c.distance for c in at_a.binding} == {"on_a": "place", "on_b": "neighbour"}
    at_b = run(repo, es, path="pkg/b.py")
    assert ids(at_b.binding) == ["on_b"]                  # b.py uses nothing: on_a does not reach b.py
    assert "reach" in run(repo, es, path="tests/test_b.py").binding[0].routes


def test_body_only_and_areas(repo):
    es = [E("inside", places=("pkg/b.py",), body_only=True), E("conv", kind="convention", places=("pkg/",)),
          E("everywhere", kind="convention", places=(".",))]
    assert ids(run(repo, es, path="pkg/a.py").binding) == ["conv", "everywhere"]
    assert ids(run(repo, es, path="pkg/b.py").binding) == ["conv", "everywhere", "inside"]
    assert ids(run(repo, es, path="tests/test_b.py").binding) == ["everywhere"]


def test_rarity_with_the_floor_of_one(repo):
    """Wrong version caught: the cap without its floor of one (0.001 * 10 entries admits nothing)."""
    es = [E("only", places=("docs/z.md",), handles=(("ident", "beta"),))] + \
         [E(f"f{k}", places=("docs/z.md",), handles=(("ident", "alpha"),)) for k in range(2)] + \
         [E(f"g{k}", places=("docs/z.md",)) for k in range(7)]
    res = run(repo, es, path="pkg/a.py")
    got = {c.id: c for c in ents(res.others)}
    assert set(got) == {"only"}                            # alpha is listed by 2 of 10: not rare at 0.001
    assert got["only"].routes == {"ident"} and got["only"].labels[0] == "hint" and got["only"].distance == "beyond"
    assert got["only"].features["ident_shared"] == 1 and got["only"].features["ident_score"] == pytest.approx(2.302585, 1e-5)
    wide = lookup(Act("place", str(repo[0]), NOW, path="pkg/a.py"), FakeStore(es), repo[1], rarity=0.2,
                  scrubber=SCRUB)
    assert {c.id for c in ents(wide.others)} == {"only", "f0", "f1"}
    floored = lookup(Act("place", str(repo[0]), NOW, path="pkg/a.py"), FakeStore(es), repo[1], rarity=0.2,
                     score_floor=2.0, scrubber=SCRUB)
    assert {c.id for c in ents(floored.others)} == {"only"}


def test_handles_and_met_before(repo):
    t = "KeyError: <S> at line <N>"
    one = [E("solved", places=("docs/z.md",), handles=(("tmpl", t),))]
    res = run(repo, one, kind="error", text="KeyError: 'x' at line 3")
    assert ids(res.binding) == ["solved"] and res.binding[0].routes == {"met_before"}
    two = one + [E("other_cause", places=("docs/y.md",), handles=(("tmpl", t),))]
    res = run(repo, two, kind="error", text="KeyError: 'x' at line 3")
    assert res.binding == () and {c.id: c.routes for c in ents(res.others)} == {"solved": {"tmpl"}, "other_cause": {"tmpl"}}
    ctx = run(repo, [E("deploy", places=("docs/z.md",), handles=(("ctx", "git push"),))], kind="command",
              command="git push origin x --force")
    assert ids(ents(ctx.others)) == ["deploy"] and ents(ctx.others)[0].routes == {"ctx"}


def test_prose(repo):
    es = [E("mig", places=("docs/z.md",), claim="alembic head mismatch after rebase"), E("eas", claim="eas build")]
    res = run(repo, es, kind="prompt", text="why does alembic report a head mismatch")
    got = {c.id: c for c in res.others if c.what == "entry"}
    assert set(got) == {"mig"} and 0 < got["mig"].features["coverage"] < 1 and got["mig"].routes == {"prose"}


# ---- step 3: the check of each candidate, against the map of the work tree

def test_states(repo):
    es = [E("ok", places=("pkg/a.py",)), E("u", places=("pkg/a.py",), state="unconfirmed"),
          E("ct", places=("pkg/a.py",), state="contested"), E("old", places=("pkg/a.py",), state="superseded",
                                                               superseded_by="ok"),
          E("nw", places=("pkg/a.py",), not_when=("after a rebase",))]
    res = run(repo, es, kind="place", path="pkg/a.py", text="this is after a  Rebase")
    assert ids(res.binding) == ["ok"]
    lab = {c.id: c.labels for c in ents(res.others)}
    assert lab == {"u": ("hint",), "ct": ("contested",), "nw": ("not_when:after a rebase",)}
    assert res.dropped == (("old", "superseded by ok"),)


def test_trace_is_checked_against_the_work_tree(repo):
    """Wrong version caught: the trace compared with the map the channels read (the commit), not the work tree."""
    r, con = repo
    spans = {st: h for st, h in span_ids(con).values()}
    beta = "pkg/b.py#function:beta"
    es = [E("f", places=("pkg/b.py",), trace=(Trace("pkg/b.py", blob(con, "pkg/b.py")),)),
          E("s", places=("pkg/b.py",), trace=(Trace("pkg/b.py", spans[beta], span=beta),)),
          E("rule", kind="ruling", places=("pkg/b.py",), trace=(Trace("pkg/b.py", blob(con, "pkg/b.py")),)),
          E("gone", places=("pkg/b.py",), trace=(Trace("pkg/old.py", "0" * 40),))]
    clean = run(repo, es, path="pkg/a.py")
    assert ids(clean.binding) == ["rule", "f", "s"]        # rulings first; 'gone' rests on a file the tree lacks
    assert {c.id: c.labels for c in ents(clean.others)} == {"gone": ("stale:pkg/old.py",)}
    (r / "pkg" / "b.py").write_text("def beta():\n    return 2\n")
    wt = sqlite3.connect(worktree_map(str(r)))
    try:
        dirty = run(repo, es, path="pkg/a.py", tree=wt)
    finally:
        wt.close()
    assert ids(dirty.binding) == ["rule"] and dirty.binding[0].labels == ("stale:pkg/b.py",)
    assert {c.id: c.labels for c in ents(dirty.others)} == {"f": ("stale:pkg/b.py",), "s": (f"stale:{beta}",),
                                                      "gone": ("stale:pkg/old.py",)}


def test_code_spans_are_checked_before_they_are_offered(repo):
    """Wrong version caught: spans offered as the channels found them, without their hash against the work tree."""
    r, con = repo
    res = run(repo, [], kind="prompt", path="pkg/a.py", text="why does beta return 1")
    spans = {c.id: c for c in res.others if c.what == "span"}
    beta = "pkg/b.py#function:beta"
    assert beta in spans and {"E", "L"} <= spans[beta].routes and spans[beta].distance == "neighbour"
    assert spans[beta].hash == dict(span_ids(con).values())[beta]
    assert any("G" in c.routes for c in spans.values())   # the links from the act's file
    assert any("H" in c.routes and c.file == "pkg/c.py" for c in spans.values())  # changed with b.py
    (r / "pkg" / "b.py").write_text("def beta():\n    return 2\n")
    wt = sqlite3.connect(worktree_map(str(r)))
    try:
        dirty = run(repo, [], kind="prompt", path="pkg/a.py", text="why does beta return 1", tree=wt)
    finally:
        wt.close()
    assert beta not in {c.id for c in dirty.others} and (beta, "changed in the work tree") in dirty.dropped


# ---- step 4: binding first; and the window's manifest

def test_binding_needs_settled_and_reach(repo):
    """Wrong version caught: every settled candidate bound, whatever route brought it (identifiers alone, prose)."""
    es = [E("by_id", places=("docs/z.md",), handles=(("ident", "alpha"),)),
          E("by_words", places=("docs/z.md",), claim="alpha returns beta"),
          E("here", kind="ruling", places=("pkg/a.py",))]
    res = run(repo, es, kind="prompt", path="pkg/a.py", text="alpha returns")
    assert ids(res.binding) == ["here"]
    assert {c.id for c in res.others if c.what == "entry"} == {"by_id", "by_words"}


def test_nothing_held_is_offered_again(repo):
    beta = "pkg/b.py#function:beta"
    res = run(repo, [E("on_a", places=("pkg/a.py",)), E("on_b", places=("pkg/b.py",))], kind="prompt",
              path="pkg/a.py", text="beta", manifest=Manifest(entries=frozenset({"on_b"}), spans=frozenset({beta})))
    assert ids(res.binding) == ["on_a"] and ("on_b", "held") in res.dropped and (beta, "held") in res.dropped
    assert beta not in {c.id for c in res.others}


# ---- the map's index (NOTES-1.2.md, "Fixes after the trial"): channels H and G from it, the same values

def test_channels_h_and_g_from_the_index_give_filefinds_own_values(repo):
    """Wrong versions caught: a partner's kernels summed in another order or weighted before summing (floats differ);
    a link kind or a direction left out of G; G's largest n per neighbour taken from the first hit."""
    from filefind.channels import channel_g, channel_h
    from lookup.steps import channel_g_best, channel_h_fast
    _r, con = repo
    files = sorted(p for (p,) in con.execute("SELECT path FROM files"))
    asked = "2026-12-05T12:00:00.000000Z"
    starts = [{f: 1.0} for f in files] + [{f: 1.0 / (i + 1) for i, f in enumerate(files)}, {files[0]: 0.5}]
    for st in starts:
        assert channel_h_fast(con, st, asked) == channel_h(con, st, asked)
        want = {}
        for x in channel_g(con, list(st)):
            want[x.neighbor] = max(want.get(x.neighbor, x.n), x.n)
        assert channel_g_best(con, st) == want
    assert any(channel_h(con, st, asked) for st in starts) and any(channel_g(con, list(st)) for st in starts)
    with pytest.raises(KeyError):
        channel_h_fast(con, {"no/such.py": 1.0}, asked)


def test_channel_l_without_the_join_gives_filefinds_own_hits(repo):
    """Wrong versions caught: ties not broken by span id; the best `limit` taken before the ids; scores not negated."""
    import types
    from filefind.channels import channel_l
    from lookup.steps import channel_l_fast
    _r, con = repo
    for text in ("beta", "alpha beta gamma delta", "test beta pkg", "nothing here matches zzz", "return"):
        rec = types.SimpleNamespace(text=text)
        for limit in (1, 2, 200):
            assert channel_l_fast(con, rec, limit) == channel_l(con, rec, limit)
    assert len(channel_l(con, types.SimpleNamespace(text="return"), 200)) > 2


def test_channel_l_split_over_threads_gives_the_same_hits(repo, monkeypatch):
    """Wrong versions caught: a rowid range left out or counted twice at the parts' edges."""
    import types
    import lookup.steps as S
    from filefind.channels import channel_l
    _r, con = repo
    monkeypatch.setattr(S, "L_SPLIT_TERMS", 1)
    for k in (1, 2, 3, 4, 7):
        monkeypatch.setattr(S, "L_THREADS", k)
        for text in ("return beta", "alpha beta gamma delta test"):
            rec = types.SimpleNamespace(text=text)
            assert S.channel_l_fast(con, rec, 200) == channel_l(con, rec, 200)
