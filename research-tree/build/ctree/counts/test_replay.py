"""Count (3), the replay of the access path, on a hand-made repository and hand-made 0.2 records (no real data).

Every expected value is worked by hand in the comments. Run in ctree-counts:1 with in-image.sh."""
import os
import subprocess

import pytest

import maps.core as mcore
from counts.replay import RARITY, Replay, totals

T0 = 1_700_000_000
S_HI = f"ids@{RARITY[-1]}"


def git(cwd, *args, t=T0):
    env = {**os.environ, "GIT_AUTHOR_NAME": "a", "GIT_AUTHOR_EMAIL": "a@x", "GIT_COMMITTER_NAME": "a",
           "GIT_COMMITTER_EMAIL": "a@x", "GIT_CONFIG_GLOBAL": os.devnull,
           "GIT_AUTHOR_DATE": f"@{t} +0000", "GIT_COMMITTER_DATE": f"@{t} +0000"}
    subprocess.run(["git", *args], cwd=cwd, env=env, check=True, capture_output=True)


@pytest.fixture()
def repo(tmp_path, monkeypatch):
    monkeypatch.setenv("CTREE_MAPS_DIR", str(tmp_path / "maps"))
    for f in (mcore._common_dir, mcore._root_of, mcore._reflog):
        f.cache_clear()
    r = tmp_path / "proj"
    (r / "pkg").mkdir(parents=True)
    files = {
        "pkg/a.py": "from pkg.b import beta\n\ndef alpha():\n    return beta()\n",  # a uses b: a is in b's reach
        "pkg/b.py": "def beta():\n    return 1\n",
        "pkg/c.py": "def gamma():\n    return 2\n",
        "pkg/z.py": "def beta():\n    return 9\n",  # shares the name beta with b, no link either way
        "tool.go": "package main\n",  # no grammar in the image: unknown
    }
    for p, text in files.items():
        (r / p).write_text(text)
    git(r, "init", "-q", "-b", "main")
    git(r, "add", "-A")
    git(r, "commit", "-q", "-m", "one")
    return str(r)


def act(tool, path=None, keys=None, cmd=(), ok=True, err=None, tok=0, mut=False, rng=None, **kw):
    a = {"tool": tool, "path": path, "range": rng, "cmd_words": list(cmd), "keys": keys if keys is not None else
         ([path] if path else []), "skill": None, "agent_type": None, "server": None, "mut": mut, "ok": ok,
         "err": err, "result_tok": tok}
    a.update(kw)
    return a


def calls(file, job, t, *acts_per_call, windows=None):
    out = []
    for i, acts in enumerate(acts_per_call):
        out.append({"file": file, "job": job, "n": i + 1, "t": t + i, "window": (windows or {}).get(i + 1, 1000),
                    "acts": acts})
    return out


def session(file, cwd, catalog=()):
    return {"file": file, "folder": "f", "cwd": cwd, "catalog": [list(x) for x in catalog]}


def scenario(r, with_cd=False):
    """Session A files b (600 tok), c, an error, tool.go and an outside note; session B (another job) needs them."""
    P = lambda p: f"{r}/{p}"  # noqa: E731
    E = "Error: boom at <P> line <N>"
    s = {"A": session("A", r), "B": session("B", r, [("skill", "alembic-safety", 400), ("skill", "other-thing", 300),
                                                     ("instruction", P("pkg/CLAUDE.md"), 200)])}
    c = {"A": calls("A", "jobA", T0 + 1000,
                    [act("Read", P("pkg/b.py"), tok=600)],
                    [act("Read", P("pkg/c.py"), tok=50)],
                    [act("Bash", cmd=["pytest"], ok=False, err=E, tok=30)],
                    [act("Read", P("tool.go"), tok=40)],
                    [act("Bash", cmd=["cat"], keys=["/nowhere/notes.md"], tok=20)]),
         "B": calls("B", "jobB", T0 + 2000,
                    [act("Read", P("pkg/a.py"), tok=80)],                     # 1: reach and ids name b
                    [act("Read", P("pkg/b.py"), tok=600)],                    # 2: need, scope repo
                    [act("Grep", P("pkg/c.py"))],                             # 3: place names c
                    [act("Read", P("pkg/c.py"), tok=50)],                     # 4: need, place
                    [act("Bash", cmd=["pytest"], ok=False, err=E, tok=30)],   # 5: error again: tmpl, ctx at the act
                    [act("Read", P("tool.go"), tok=40)],                      # 6: need on an unknown file
                    [act("Read", P("pkg/b.py"), tok=600)],                    # 7: need, scope window
                    [act("Bash", cmd=["cat"], keys=["/nowhere/notes.md"], tok=20)],  # 8: need outside a repository
                    [act("Bash", cmd=["alembic upgrade"])],                    # 9: names "alembic"
                    [act("Skill", skill="alembic-safety"), act("Skill", skill="other-thing"),
                     act("Read", P("pkg/CLAUDE.md"), tok=5)])}                 # 10: catalog uses
    if with_cd:
        s["C"] = session("C", r)
        c["C"] = calls("C", "jobC", T0 + 3000, [act("Edit", P("pkg/c.py"), mut=True)],
                       [act("Read", P("pkg/c.py"), tok=50)])
        s["D"] = session("D", r)
        c["D"] = calls("D", "jobD", T0 + 4000, [act("Read", P("pkg/b.py"), tok=600)],
                       [act("Read", P("pkg/b.py"), tok=600)], windows={1: 1000, 2: 400})
    return s, c


def needs_of(rp, file):
    return {nd["n"]: nd for nd in rp.needs if nd["file"] == file}


def test_routes_per_need(repo):
    rp = Replay()
    rp.run(*scenario(repo))
    nb = needs_of(rp, "B")
    assert sorted(nb) == [2, 4, 5, 6, 7, 8] and not needs_of(rp, "A")
    # call 2: b was read in job A; at call 1, a.py uses beta from b (reach) and shares the rare name beta (ids); not place
    r = nb[2]["routes"]
    assert (nb[2]["kind"], nb[2]["scope"], nb[2]["changed"]) == ("reread", "repo", False)
    assert r["place"] is False and r["reach"] is True and all(r[f"ids@{s}"] for s in RARITY)
    assert r["tmpl"] is False and r["ctx"] is False
    assert nb[2]["calls_left"] == 10 - 2
    # call 4: the Grep at call 3 named c by its place; c.py's own name gamma at the Grep is a shared identifier too
    r = nb[4]["routes"]
    assert r["place"] is True and r["reach"] is False and r[S_HI] is True
    # call 5: the error met in job A again; template and command context name it at the act itself
    r = nb[5]["routes"]
    assert (nb[5]["kind"], nb[5]["scope"]) == ("error-again", "repo")
    assert r["tmpl"] is True and r["ctx"] is True and r["place"] is False
    # call 6: tool.go is not in the map: reach and ids are unknown, never a zero; the place key is still known
    r = nb[6]["routes"]
    assert r["place"] is False and r["reach"] is None and r[S_HI] is None
    assert nb[7]["scope"] == "window"
    # call 8: outside every repository: no map applies, so reach is False, not unknown
    assert nb[8]["in_repo"] is False and nb[8]["routes"]["reach"] is False and nb[8]["routes"]["place"] is False


def test_budgets_and_unused_deliveries(repo):
    rp = Replay()
    rp.run(*scenario(repo))
    b2 = needs_of(rp, "B")[2]["brought"]
    # b's entry is 600 tokens: it fits a budget of 1000 or none, not 500; the place key alone never named it before 2
    assert b2[f"all/{S_HI}/500"] is False and b2[f"all/{S_HI}/1000"] is True and b2[f"all/{S_HI}/inf"] is True
    assert b2["place/inf"] is False
    d = rp.deliveries[f"all/{S_HI}/inf"]
    # job A: nothing to deliver (z, b, c share nothing before they are filed). Job B: b at 1 (used at 2), c at 3 (used
    # at 4), the error at 5 (used by the act that met it), tool.go at 6 and the note at 8 (both never referred to again)
    assert (d["delivered"], d["used"], d["delivered_tok"], d["used_tok"]) == (5, 3, 600 + 50 + 30 + 40 + 20, 680)
    p = rp.deliveries["place/inf"]
    # b at 2 (its own read: "met before", used again at 7), c at 3 (used at 4), tool.go at 6, the note at 8
    assert (p["delivered"], p["used"]) == (4, 2)
    t = totals(rp.needs, rp.deliveries, rp.catalog_rows(), rp.tally)
    assert t["deliveries"][f"all/{S_HI}/inf"]["unused_tok_share"] == pytest.approx(60 / 740)


def test_totals_split_scope_change_and_unknown(repo):
    rp = Replay()
    rp.run(*scenario(repo, with_cd=True))
    nc, nd = needs_of(rp, "C"), needs_of(rp, "D")
    assert nc[2]["changed"] is True  # edited in job C after job B read it
    assert nd[1]["scope"] == "repo" and nd[2]["scope"] == "session"  # 400 < 0.5 * 1000: a new window
    t = totals(rp.needs, rp.deliveries, rp.catalog_rows(), rp.tally)
    allc = t["counted"]["all"]
    # counted: B 2, 4, 5, 6, 8 and D 1, 2 (B 7 is in its window, C 2 changed): 7 needs
    assert allc["needs"] == 7
    reach = allc["routes"]["reach"]
    assert reach["unknown"] == 1 and reach["true"] == 1  # B6 unknown; B2 by reach
    beyond = allc["routes"][f"beyond_place@{RARITY[-1]}"]
    # B2 (reach, ids) and B5 (handles); D1 and D2 have no earlier act in their window: nothing named b
    assert beyond["true"] == 2 and allc["routes"]["place"]["true"] == 1  # B4
    assert t["needs"]["reread|window|changed=False|in_repo=True"] == 1


def test_catalog_c_and_h(repo):
    rp = Replay()
    rp.run(*scenario(repo))
    rows = {(r["kind"], r["name"]): r for r in rp.catalog_rows()}
    al = rows[("skill", "alembic-safety")]
    assert (al["uses"], al["brought"], al["c"], al["h_floor"]) == (1, 1, 1.0, 400)  # "alembic" at call 9
    ot = rows[("skill", "other-thing")]
    assert (ot["uses"], ot["brought"], ot["c"]) == (1, 0, 0.0)
    ins = [v for (k, n), v in rows.items() if k == "instruction"][0]
    assert (ins["uses"], ins["brought"], ins["held"], ins["p_session"]) == (1, 1, 1, 1.0)  # pkg/ touched at call 1


def test_a_rare_name_brings_what_no_link_does(repo):
    """z.py and b.py both define beta and do not link. Reading z after b's entry is filed: ids only."""
    P = lambda p: f"{repo}/{p}"  # noqa: E731
    s = {"A": session("A", repo), "B": session("B", repo)}
    c = {"A": calls("A", "jA", T0 + 1000, [act("Read", P("pkg/b.py"), tok=10)], [act("Read", P("pkg/c.py"), tok=10)]),
         "B": calls("B", "jB", T0 + 2000, [act("Read", P("pkg/z.py"), tok=10)], [act("Read", P("pkg/b.py"), tok=10)])}
    rp = Replay()
    rp.run(s, c)
    r = needs_of(rp, "B")[2]["routes"]
    assert r["place"] is False and r["reach"] is False and r[S_HI] is True
    # with 2 entries in the store, beta's df is 1 <= max(1, s * 2): rare at every share
    assert all(r[f"ids@{x}"] for x in RARITY)


def test_no_delivery_of_a_stale_entry_or_of_what_the_window_holds(repo):
    """Job A reads c and b. Job B edits c (c is delivered at the edit, before the write). Job C greps c (c's entry is
    stale: not delivered), reads b (delivered at its own read, by place), greps b (in the window: not delivered again),
    reads c (a need, changed)."""
    P = lambda p: f"{repo}/{p}"  # noqa: E731
    s = {"A": session("A", repo), "B": session("B", repo), "C": session("C", repo)}
    c = {"A": calls("A", "jA", T0 + 1000, [act("Read", P("pkg/c.py"), tok=10)], [act("Read", P("pkg/b.py"), tok=10)]),
         "B": calls("B", "jB", T0 + 2000, [act("Edit", P("pkg/c.py"), mut=True)]),
         "C": calls("C", "jC", T0 + 3000, [act("Grep", P("pkg/c.py"))], [act("Read", P("pkg/b.py"), tok=10)],
                    [act("Grep", P("pkg/b.py"))], [act("Read", P("pkg/c.py"), tok=10)])}
    rp = Replay()
    rp.run(s, c)
    p = rp.deliveries["place/inf"]
    assert (p["delivered"], p["used"]) == (2, 1)  # c at B's edit (never referred to again in B), b at C 2 (used at 3)
    nc = needs_of(rp, "C")
    assert nc[4]["changed"] is True and nc[2]["changed"] is False and nc[2]["scope"] == "repo"


def test_a_read_again_needs_an_overlapping_range(repo):
    P = lambda p: f"{repo}/{p}"  # noqa: E731
    s = {"A": session("A", repo), "B": session("B", repo)}
    c = {"A": calls("A", "jA", T0 + 1000, [act("Read", P("pkg/a.py"), tok=10, rng=[1, 2])]),  # lines 1-2
         "B": calls("B", "jB", T0 + 2000, [act("Read", P("pkg/a.py"), tok=10, rng=[3, 2])],   # lines 3-4: new
                    [act("Read", P("pkg/a.py"), tok=10, rng=[2, None])])}                  # lines 2-: again
    rp = Replay()
    rp.run(s, c)
    nb = needs_of(rp, "B")
    assert sorted(nb) == [2] and nb[2]["scope"] == "window"  # the latest overlapping read is B's own at call 1


def test_what_the_window_read_is_never_delivered_to_it(repo):
    P = lambda p: f"{repo}/{p}"  # noqa: E731
    s = {"A": session("A", repo)}
    c = {"A": calls("A", "jA", T0 + 1000, [act("Read", P("pkg/c.py"), tok=10)], [act("Grep", P("pkg/c.py"))],
                    [act("Read", P("pkg/c.py"), tok=10)])}
    rp = Replay()
    rp.run(s, c)
    assert all(d.get("delivered", 0) == 0 for d in rp.deliveries.values())
    assert [nd["scope"] for nd in rp.needs] == ["window"]
