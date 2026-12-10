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
    if tool == "Bash":
        a["reads"] = []  # what load() attaches from the command: the files its reading programs read (B2)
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
                    [act("Bash", cmd=["cat"], keys=["/nowhere/notes.md"], reads=["/nowhere/notes.md"], tok=20)]),
         "B": calls("B", "jobB", T0 + 2000,
                    [act("Read", P("pkg/a.py"), tok=80)],                     # 1: reach and ids name b
                    [act("Read", P("pkg/b.py"), tok=600)],                    # 2: need, scope repo
                    [act("Grep", P("pkg/c.py"))],                             # 3: place names c
                    [act("Read", P("pkg/c.py"), tok=50)],                     # 4: need, place
                    [act("Bash", cmd=["pytest"], ok=False, err=E, tok=30)],   # 5: error again: tmpl, ctx at the act
                    [act("Read", P("tool.go"), tok=40)],                      # 6: need on an unknown file
                    [act("Read", P("pkg/b.py"), tok=600)],                    # 7: need, scope window
                    [act("Bash", cmd=["cat"], keys=["/nowhere/notes.md"], reads=["/nowhere/notes.md"], tok=20)],  # 8: need
                    # outside a repository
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


# ---------------------------------------------------------------- repair of B2-B4 (review 0.4)


def test_b2_bash_reads_only_the_files_of_its_reading_segments():
    """B2: a Bash act reads only the file arguments of a reading program, in that program's own segment."""
    from counts.replay import bash_reads
    assert bash_reads("cd /r && python /r/run.py | tail -3", "/w") == []  # tail reads a pipe; python runs a script
    assert bash_reads("cat pkg/a.py | grep beta /r/x.py", "/r") == ["/r/pkg/a.py"]  # grep's file is another segment
    assert bash_reads("cd /r/pkg && head -n 5 b.py > out.txt", "/w") == ["/r/pkg/b.py"]  # after the cd; not the target
    assert bash_reads("ls /r; sed -n 1,5p c.py", "/r") == ["/r/c.py"]  # ls names a folder, reads no content
    assert bash_reads("sed -i s/a/b/ c.py", "/r") == []  # sed -i writes, its result holds nothing of the file
    assert bash_reads("head -3 < notes.md 2>/dev/null", "/r") == ["/r/notes.md"]  # an input redirect is read


def test_b2_a_script_run_or_a_folder_is_never_a_read_again(repo):
    """The review's probe: `cd <repo> && python <script> | tail -3` after an `ls <repo>`, in two jobs. 0.2's keys are
    the folder and the script; neither is read. A `cat` of b piped to grep is one read of b; a `head` of a folder
    (reads=[folder], as a command could name one) is never a read."""
    P = lambda p: f"{repo}/{p}"  # noqa: E731
    run_ = act("Bash", cmd=["python", "tail"], keys=[repo, P("run.py")], reads=[], tok=30)
    folder = act("Bash", cmd=["head"], keys=[P("pkg")], reads=[P("pkg")], tok=10)
    cat_b = act("Bash", cmd=["cat", "grep"], keys=[P("pkg/b.py")], reads=[P("pkg/b.py")], tok=40)
    ls_ = act("Bash", cmd=["ls"], keys=[repo])
    s = {"A": session("A", repo), "B": session("B", repo)}
    c = {"A": calls("A", "jA", T0 + 1000, [ls_], [run_], [folder], [cat_b]),
         "B": calls("B", "jB", T0 + 2000, [ls_], [run_], [folder], [cat_b])}
    rp = Replay()
    rp.run(s, c)
    nb = needs_of(rp, "B")
    assert sorted(nb) == [4] and nb[4]["tool"] == "Bash" and nb[4]["scope"] == "repo"  # only b, read by cat
    assert {k[1] for st in rp.stores.values() for k in st.entries} == {"pkg/b.py"}  # the only entry filed is b


def test_b2_load_attaches_reads_from_the_transcript(tmp_path):
    """The records carry no command (0.2); load() takes each Bash act's command from its transcript by tool-use id."""
    import json
    from counts.replay import load
    rd, tr = tmp_path / "reader", tmp_path / "tr" / "f"
    rd.mkdir()
    tr.mkdir(parents=True)
    line = {"type": "assistant", "cwd": "/r", "message": {"id": "m1", "content": [
        {"type": "tool_use", "id": "u1", "name": "Bash", "input": {"command": "cd /r && python x.py | tail -3"}},
        {"type": "tool_use", "id": "u2", "name": "Bash", "input": {"command": "cat a.py | grep q"}}]}}
    (tr / "s.jsonl").write_text(json.dumps(line) + "\n")
    (rd / "sessions.jsonl").write_text(json.dumps(session("f/s.jsonl", "/r")) + "\n")
    a1 = {**act("Bash", cmd=["python", "tail"], keys=["/r", "/r/x.py"]), "id": "u1"}
    a2 = {**act("Bash", cmd=["cat", "grep"], keys=["/r/a.py"]), "id": "u2"}
    a3 = {**act("Bash", cmd=["cat"], keys=["/r/b.py"]), "id": "gone"}
    for a in (a1, a2, a3):
        del a["reads"]
    (rd / "calls.jsonl").write_text(json.dumps(calls("f/s.jsonl", "j", T0, [a1, a2, a3])[0]) + "\n")
    _, cs, tally = load(str(rd), transcripts=str(tmp_path / "tr"))
    got = [a.get("reads") for a in cs["f/s.jsonl"][0]["acts"]]
    assert got == [[], ["/r/a.py"], None] and tally["bash:command-found"] == 2 and tally["bash:command-missing"] == 1


def _need(tok, routes, kind="reread", scope="repo", changed=False, brought=None):
    r = {"place": False, "reach": False, "tmpl": False, "ctx": False, **{f"ids@{s}": False for s in RARITY}}
    r.update(routes)
    return {"kind": kind, "scope": scope, "changed": changed, "in_repo": True, "tok": tok, "calls_left": 1,
            "routes": r, "brought": brought or {"place/500": False, "all/ids@0.03/inf": False}}


def _rows(cnt):
    return {k: (v["true"], v["false"], v["unknown"], v["true_tok"]) for k, v in cnt.items()}


def test_b3_every_union_the_verdict_reads(repo):
    """B3: each union of `totals` pinned on hand-made need records whose routes differ, so that dropping or adding a
    route to any union changes a row. Token sizes are powers of two: true_tok names the set of needs."""
    U, T = None, True
    I01, I03 = "ids@0.01", "ids@0.03"
    ids_u = {f"ids@{s}": U for s in RARITY}
    needs = [
        _need(1, {"reach": T}, brought={"place/500": False, "all/ids@0.03/inf": T}),            # n1 reach only
        _need(2, {I03: T}, brought={"place/500": False, "all/ids@0.03/inf": U}),                # n2 ids at 0.03 only
        _need(4, {"ctx": T}, kind="error-again", brought={"place/500": False, "all/ids@0.03/inf": T}),  # n3 ctx only
        _need(8, {"tmpl": T}, kind="error-again", brought={"place/500": False, "all/ids@0.03/inf": T}),  # n4 tmpl only
        _need(16, {"place": T, "reach": U}, brought={"place/500": T, "all/ids@0.03/inf": T}),   # n5 place, reach unknown
        _need(32, {"reach": U, **ids_u}),                                                       # n6 all unknown
        _need(64, {}),                                                                          # n7 nothing
        _need(512, {"reach": U, I01: T, I03: T}),                                               # n10 ids at 0.01 and up
        # not counted: inside its window; changed
        _need(128, {"place": T, "reach": T, "tmpl": T, "ctx": T}, scope="window",
              brought={"place/500": T, "all/ids@0.03/inf": T}),
        _need(256, {"place": T, "reach": T, "tmpl": T, "ctx": T}, changed=True,
              brought={"place/500": T, "all/ids@0.03/inf": T}),
    ]
    t = totals(needs, {}, [], {})
    assert (t["counted"]["all"]["needs"], t["counted"]["reread"]["needs"], t["counted"]["error-again"]["needs"]) == (
        8, 6, 2)
    got = _rows(t["counted"]["all"]["routes"])
    lo, hi = (0.001, 0.003), (0.01, 0.03)
    want = {
        # (true, false, unknown, true_tok), worked by hand from the comments above
        "place": (1, 7, 0, 16), "reach": (1, 4, 3, 1), "tmpl": (1, 7, 0, 8), "ctx": (1, 7, 0, 4),
        "handles": (2, 6, 0, 12),                                  # n3 (ctx), n4 (tmpl)
        "place+reach": (2, 4, 2, 17),                              # n1, n5; unknown n6, n10
        **{f"ids@{s}": (0, 7, 1, 0) for s in lo}, "ids@0.01": (1, 6, 1, 512), "ids@0.03": (2, 5, 1, 514),
        **{f"place+ids@{s}": (1, 6, 1, 16) for s in lo},           # n5; unknown n6
        "place+ids@0.01": (2, 5, 1, 528), "place+ids@0.03": (3, 4, 1, 530),
        **{f"place+reach+ids@{s}": (2, 4, 2, 17) for s in lo},     # n1, n5; unknown n6, n10
        "place+reach+ids@0.01": (3, 4, 1, 529), "place+reach+ids@0.03": (4, 3, 1, 531),
        **{f"all@{s}": (4, 2, 2, 29) for s in lo},                 # n1, n3, n4, n5; unknown n6, n10
        "all@0.01": (5, 2, 1, 541), "all@0.03": (6, 1, 1, 543),
        **{f"beyond_place@{s}": (3, 3, 2, 13) for s in lo},        # n1, n3, n4 (n5 has the place key)
        "beyond_place@0.01": (4, 3, 1, 525), "beyond_place@0.03": (5, 2, 1, 527),
        "budget:place/500": (1, 7, 0, 16), "budget:all/ids@0.03/inf": (4, 3, 1, 29),  # n1, n3, n4, n5; unknown n2
    }
    assert got == want


def test_b3_totals_of_the_replay_and_the_note_on_handles(repo):
    """The rows the verdict reads, on the replay of the shared scenario (needs B2, B4, B5, B6, B8, D1, D2; see
    test_totals_split_scope_change_and_unknown), and the plain statement that the template brings an error by
    construction."""
    rp = Replay()
    rp.run(*scenario(repo, with_cd=True))
    t = totals(rp.needs, rp.deliveries, rp.catalog_rows(), rp.tally)
    got = _rows(t["counted"]["all"]["routes"])
    # B2 600 reach+ids; B4 50 place+ids; B5 30 error (tmpl, ctx, ids at the failing act); B6 40 unknown; B8, D1, D2: none
    assert got["handles"] == (1, 6, 0, 30) and got["tmpl"] == got["handles"]
    assert got["place+reach"] == (2, 4, 1, 650)
    for s in RARITY:
        assert got[f"all@{s}"] == (3, 3, 1, 680)
        assert got[f"budget:all/ids@{s}/500"] == (2, 4, 1, 80)  # b (600) does not fit at B1; c at B3, the error at B5
        for b in (1000, 2500, "inf"):
            assert got[f"budget:all/ids@{s}/{b}"] == (3, 3, 1, 680)  # b at B1, c at B3, the error at B5; B6 unknown
    for b in (500, 1000, 2500, "inf"):
        assert got[f"budget:place/{b}"] == (1, 6, 0, 50)  # only c, named by the Grep at B3; place is never unknown
    assert len([k for k in got if k.startswith("budget:")]) == 20
    h = t["handles"]
    assert h["error_again_counted"] == t["counted"]["error-again"]["needs"] == got["tmpl"][0] == 1
    assert "by construction" in h["note"] and "ctx" in h["note"]


def test_b4_catalog_c_uses_only_distinctive_name_parts(repo):
    """B4: review-code and review-docs share "review". An act naming "review" brings neither; one naming "code" brings
    review-code. Counting all name parts would bring review-docs too."""
    P = lambda p: f"{repo}/{p}"  # noqa: E731
    s = {"A": session("A", repo, [("skill", "review-code", 100), ("skill", "review-docs", 100)])}
    c = {"A": calls("A", "jA", T0, [act("Bash", cmd=["review"])], [act("Grep", P("code.py"))],
                    [act("Skill", skill="review-docs"), act("Skill", skill="review-code")])}
    rp = Replay()
    rp.run(s, c)
    rows = {r["name"]: r for r in rp.catalog_rows()}
    assert (rows["review-docs"]["uses"], rows["review-docs"]["brought"]) == (1, 0)
    assert (rows["review-code"]["uses"], rows["review-code"]["brought"]) == (1, 1)
