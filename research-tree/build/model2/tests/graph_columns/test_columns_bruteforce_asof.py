"""Every column equals a brute-force recount on the fixture, as of the question's moment (row check 1; spec M1: "A
recount by brute force on the fixture that differs in any column refutes the code").

The recount is written here with plain loops from the replay (commits, touches, file texts), the question's start sets
and vectors; the link edges, span texts, languages and definitions are read as rows of the store (the stores unit's
product), never through its views or this unit's functions. Three questions: a change on store 1 (its patch deletes
gone.py, so a start file lies outside the tree), an error on store 2 (history cut at commit 6, no vectors), and task
words on store 1 at a later moment.

Hand-worked (q1, candidate pkg/util.py, column A.change.inv.d365): util changes with the start file pkg/core.py in
events 1 (n 2, 495.5 days before 2025-05-20T00:00), 3 (n 52, 352.5 days) and 8 (n 3, 119.5 days), and never with
gone.py. (1/2) 0.5^(495.5/365) = 0.19512; (1/52) 0.5^(352.5/365) = 0.00985; (1/3) 0.5^(119.5/365) = 0.26566;
sum 0.47063.
"""
import datetime as dt
import math
import posixpath
from collections import Counter

import numpy as np
import pytest

from filefind.graph.columns import column_spec, raw_columns
from filefind.stores import text as T

NAN = float("nan")
STORED = ("import", "name_unresolved", "use", "test_import", "test_name")
KINDS = [f"{k}_{d}" for k in STORED for d in ("out", "in")] + ["folder_sibling", "joint_change"]
HL = (7, 30, 90, 180, 365)


def when(s):
    return dt.datetime.strptime(s, "%Y-%m-%dT%H:%M:%S.%fZ")


def recount(inp, rp):
    con = inp.con
    want = {}
    tree = sorted(f.path for f in rp.files)
    evs = sorted((c for c in rp.commits if len(c.parents) <= 1), key=lambda c: (c.committer_time, c.sha))
    ev = []
    for i, c in enumerate(evs):
        rows = [x for x in rp.touches if x.commit == c.sha]
        age = max(0.0, (when(inp.asked_at) - when(c.committer_time)).total_seconds() / 86400)
        n = len(rows)
        ev.append(dict(sha=c.sha, t=when(c.committer_time), msg=c.message, n=n, files={x.path: x.change for x in rows},
                       age=age, after=len(evs) - 1 - i, k=(0.5 ** (age / 365) / n) if n else 0.0))
    E = len(ev)
    days = ev[0]["age"] if E else None
    pace = E / days if days else None
    S = {"change": inp.start.change, "named": inp.start.named, "trace": inp.start.trace}
    S = {k: {p: w for p, w in v.items() if w > 0} for k, v in S.items()}
    own = {p: sum(e["k"] for e in ev if p in e["files"]) for p in set(tree) | {p for v in S.values() for p in v}}

    def joint(s, c):
        return [i for i, e in enumerate(ev) if s in e["files"] and c in e["files"]]

    def bucket(lag):
        b = 0
        while b < 10 and lag >= 2 ** (b + 1):
            b += 1
        return b

    nn, dd = [0] * 11, [0] * 11
    paths = sorted({p for e in ev for p in e["files"]})
    for i, e in enumerate(ev):
        for s in e["files"]:
            for c in paths:
                prior = [j for j in range(i) if s in ev[j]["files"] and c in ev[j]["files"] and c != s]
                if prior:
                    b = bucket(i - max(prior))
                    dd[b] += 1
                    nn[b] += c in e["files"]
    pr = inp.lag_prior
    hcur = [(nn[b] + pr.alpha * pr.h0[b]) / (dd[b] + pr.alpha) for b in range(11)]
    wf = {"one": lambda n: 1.0, "rsqrt": lambda n: n ** -0.5, "inv": lambda n: 1.0 / n,
          "le50": lambda n: 1.0 if n <= 50 else 0.0}
    for k, st in S.items():
        for c in tree:
            others = [s for s in st if s != c]
            for wn, f in wf.items():
                decs = {"none": lambda e: 1.0}
                for h in HL:
                    decs[f"d{h}"] = lambda e, h=h: 0.5 ** (e["age"] / h)
                    decs[f"e{h}"] = lambda e, h=h: (0.5 ** (e["after"] / (h * pace))) if pace else NAN
                for dn, dec in decs.items():
                    v = sum(st[s] * f(ev[i]["n"]) * dec(ev[i]) for s in others for i in joint(s, c))
                    want.setdefault(f"A.{k}.{wn}.{dn}", []).append(NAN if (dn[0] == "e" and not pace) else v)
            kk = {s: sum(ev[i]["k"] for i in joint(s, c)) for s in others}
            js = sorted(i for s in others for i in joint(s, c))
            col = {"max": max(st[s] * kk[s] for s in others) if others else NAN,
                   "starts": sum(st[s] for s in others if joint(s, c)),
                   "over_cand": sum(st[s] * kk[s] for s in others) / own[c] if own[c] > 0 else NAN,
                   "over_start": sum(st[s] * kk[s] / own[s] for s in others if kk[s] > 0),
                   "age_days": ev[js[-1]]["age"] if js else NAN, "age_events": ev[js[-1]]["after"] if js else NAN,
                   "multi": sum(1 for e in ev if c in e["files"] and sum(1 for s in others if s in e["files"]) >= 2)}
            for letter, nm in (("M", "mod"), ("A", "add"), ("R", "ren"), ("D", "del")):
                col[nm] = sum(st[s] * ev[i]["k"] for s in others for i in joint(s, c) if ev[i]["files"][c] == letter)
            fwd = rev = 0.0
            for s in others:
                for a, b_, sign in ((c, s, 1), (s, c, -1)):
                    for i, e in enumerate(ev):
                        if a in e["files"]:
                            earlier = [j for j in range(i) if b_ in ev[j]["files"]]
                            if earlier:
                                v = st[s] * 0.5 ** ((e["t"] - ev[earlier[-1]]["t"]).total_seconds() / 86400 / 7)
                                if sign > 0:
                                    fwd += v
                                else:
                                    rev += v
            col["order_fwd"], col["order_rev"] = fwd, rev
            for nm, v in col.items():
                want.setdefault(f"B.{k}.{nm}", []).append(v)
            want.setdefault(f"C.{k}.sum", []).append(
                sum(st[s] * hcur[bucket(E - i)] for s in others for i in joint(s, c)))
            want.setdefault(f"C.{k}.last", []).append(hcur[bucket(E - js[-1])] if js else NAN)
    # link kinds over the nodes (the tree's files and the start files outside it)
    nodes = sorted(set(tree) | {p for v in S.values() for p in v})
    nb = {k: {a: {} for a in nodes} for k in KINDS}
    for src, dst, kind in con.execute("SELECT src, dst, kind FROM edges"):
        nb[f"{kind}_out"][src][dst] = 1.0
        nb[f"{kind}_in"][dst][src] = 1.0
    for a in nodes:
        for b in nodes:
            if a != b and posixpath.dirname(a) == posixpath.dirname(b):
                nb["folder_sibling"][a][b] = 1.0
            w = sum(ev[i]["k"] for i in joint(a, b)) if a != b else 0.0
            if w > 0:
                nb["joint_change"][a][b] = w
    deg = {k: {m: sum(1 for x in nb[k][m] if x in tree) for m in tree} for k in KINDS}
    for k, st in S.items():
        for k1 in KINDS:
            for c in tree:
                v = sum(w * nb[k1][s].get(c, 0.0) for s, w in st.items())
                want.setdefault(f"D.{k}.{k1}.count", []).append(v)
                want.setdefault(f"D.{k}.{k1}.mid", []).append(v)
                want.setdefault(f"D.{k}.{k1}.starts", []).append(sum(w for s, w in st.items() if c in nb[k1][s]))
            for k2 in KINDS:
                for c in tree:
                    cnt = mid = reach = 0.0
                    for s, w in st.items():
                        if s == c:
                            continue
                        found = False
                        for m in tree:
                            if m in (s, c):
                                continue
                            x = nb[k1][s].get(m, 0.0) * nb[k2][m].get(c, 0.0)
                            if x:
                                cnt += w * x
                                mid += w * x / deg[k2][m]
                                found = True
                        reach += w if found else 0.0
                    for nm, v in (("count", cnt), ("mid", mid), ("starts", reach)):
                        want.setdefault(f"D.{k}.{k1}+{k2}.{nm}", []).append(v)
    # walks: code links both ways, joint change, the folder tree with folder nodes, all
    code = {a: {} for a in nodes}
    for kind in STORED:
        for a in nodes:
            for b in nb[f"{kind}_out"][a]:
                code[a][b] = code[b][a] = 1.0
    folder = {}

    def link(g, a, b, w):
        g.setdefault(a, {})
        g.setdefault(b, {})
        g[a][b] = g[a].get(b, 0.0) + w
        g[b][a] = g[b].get(a, 0.0) + w

    for p in nodes:
        folder.setdefault(p, {})
        d = posixpath.dirname(p)
        folder.setdefault(("dir", d), {})
        folder[p][("dir", d)] = folder[("dir", d)][p] = 1.0
        while d:
            up = posixpath.dirname(d)
            folder.setdefault(("dir", up), {})
            folder[("dir", d)][("dir", up)] = folder[("dir", up)][("dir", d)] = 1.0
            d = up
    groups = {"code": code, "joint": {a: dict(nb["joint_change"][a]) for a in nodes}, "folder": folder}
    allg = {}
    for g in groups.values():
        for a, row in g.items():
            for b, w in row.items():
                allg.setdefault(a, {})
                allg[a][b] = allg[a].get(b, 0.0) + w
    groups["all"] = allg
    for k, st in S.items():
        for gname, g in groups.items():
            for nm in ("mass", "rel", "hops"):
                want[f"E.{k}.{gname}.{nm}"] = []
            if not st:
                for nm in ("mass", "rel", "hops"):
                    want[f"E.{k}.{gname}.{nm}"] = [NAN] * len(tree)
                continue
            vs = list(g)
            dg = {v: sum(g[v].values()) for v in vs}
            x = {v: st.get(v, 0.0) for v in vs}
            for _ in range(30):
                y = {v: 0.15 * st.get(v, 0.0) for v in vs}
                for u in vs:
                    for v, w in g[u].items():
                        y[v] += 0.85 * w / (dg[u] if dg[u] > 0 else 1.0) * x[u]
                x = y
            vol = sum(dg.values())
            dist = {s: 0 for s in st}
            frontier = list(st)
            while frontier:
                nxt = []
                for u in frontier:
                    for v in g.get(u, {}):
                        if v not in dist:
                            dist[v] = dist[u] + 1
                            nxt.append(v)
                frontier = nxt
            for c in tree:
                want[f"E.{k}.{gname}.mass"].append(x.get(c, 0.0))
                want[f"E.{k}.{gname}.rel"].append(x[c] / (dg[c] / vol) if dg.get(c, 0) > 0 else NAN)
                want[f"E.{k}.{gname}.hops"].append(float(dist[c]) if c in dist else NAN)

    def bm(docs, q):
        terms = list(dict.fromkeys(T.words(q)))
        avg = sum(len(d) for d in docs) / len(docs)
        out = []
        for d in docs:
            s = 0.0
            for t_ in terms:
                nt = sum(1 for x in docs if t_ in x)
                f = d.count(t_)
                if f:
                    idf = math.log((len(docs) - nt + 0.5) / (nt + 0.5))
                    s += (idf if idf > 0 else 1e-6) * f * 2.2 / (f + 1.2 * (0.25 + 0.75 * len(d) / avg))
            out.append(s)
        return out

    def vote(sims):
        top = sorted(sims, key=lambda z: (-z[0], ev[z[1]]["sha"]))[:20]
        return [sum(s * ev[i]["k"] for s, i in top if c in ev[i]["files"]) for c in tree]

    sims = bm([T.words(e["msg"]) for e in ev], inp.text)
    want["F.bm25"] = vote([(s, i) for i, s in enumerate(sims) if s > 0])

    def cos(a, b):
        a, b = [float(x) for x in a], [float(x) for x in b]
        return sum(x * y for x, y in zip(a, b)) / math.sqrt(sum(x * x for x in a) * sum(y * y for y in b))

    if inp.q_vector is None:
        want["F.cos"] = [NAN] * len(tree)
    else:
        mv = dict(zip(inp.message_vectors.ids, inp.message_vectors.matrix))
        want["F.cos"] = vote([(cos(inp.q_vector, mv[e["sha"]]), i) for i, e in enumerate(ev) if e["sha"] in mv])
    spans = con.execute("SELECT id, file, symbol, content FROM spans").fetchall()
    docs = [T.words(f) + T.words(sy) + T.words(ct) for _, f, sy, ct in spans]
    sb = bm(docs, inp.text)
    want["G.span_bm25"] = [max([s for s, (_, f, _, _) in zip(sb, spans) if f == c] + [0.0]) for c in tree]
    want["G.path_bm25"] = bm([T.words(c) for c in tree], inp.text)
    want["G.idents"] = [sum(1 for n in inp.named if n.kind == "symbol" and c in n.paths) for c in tree]
    want["G.paths"] = [sum(1 for n in inp.named if n.kind == "path" and c in n.paths) for c in tree]
    want["G.named_w"] = [S["named"].get(c, 0.0) for c in tree]
    want["G.trace"] = [1.0 if c in S["trace"] else 0.0 for c in tree]
    want["G.depth"] = [float(inp.start.depth[c]) if c in inp.start.depth else NAN for c in tree]
    want["G.cos_max"], want["G.cos_top3"] = [], []
    sv = dict(zip(inp.span_vectors.ids, inp.span_vectors.matrix)) if inp.span_vectors is not None else {}
    for c in tree:
        cs = sorted((cos(inp.q_vector, sv[i]) for i, f, _, _ in spans if f == c and i in sv), reverse=True)
        want["G.cos_max"].append(cs[0] if cs else NAN)
        want["G.cos_top3"].append(sum(cs[:3]) / len(cs[:3]) if cs else NAN)
    for k in KINDS:
        want[f"H.deg.{k}"] = [deg[k][c] for c in tree]
    lang = dict(con.execute("SELECT path, language FROM files"))
    tally = Counter(v for v in lang.values() if v)
    defs = {f for (f,) in con.execute("SELECT file FROM symbols")}
    for c in tree:
        mine = [e for e in ev if c in e["files"]]
        h = {"own_sum": sum(e["k"] for e in mine), "own_count": len(mine),
             "created_days": mine[0]["age"] if mine else NAN, "created_events": mine[0]["after"] if mine else NAN,
             "last_days": mine[-1]["age"] if mine else NAN, "last_events": mine[-1]["after"] if mine else NAN,
             "tokens": len(inp.files_text[c].split()), "test": float(T.is_test(c)), "folder_depth": c.count("/"),
             "main_lang": float(lang[c] is not None and tally[lang[c]] == max(tally.values())),
             "has_defs": float(c in defs)}
        cg = {a: {b: 1.0 for b in code[a] if b in tree} for a in tree}
        for steps in (2, 3, 4, 5):
            if not cg[c]:
                h[f"ret{steps}"] = NAN
                continue
            p = {c: 1.0}
            for _ in range(steps):
                q = {}
                for u, m in p.items():
                    for v in cg[u]:
                        q[v] = q.get(v, 0.0) + m / len(cg[u])
                p = q
            h[f"ret{steps}"] = p.get(c, 0.0)
        for nm, v in h.items():
            want.setdefault(f"H.{nm}", []).append(v)
    r = {"files": len(tree), "events": E, "pace": pace or NAN,
         "median_n": float(np.median([e["n"] for e in ev])) if E else NAN, "days": days if E else NAN}
    for nm, v in r.items():
        want[f"R.{nm}"] = [v] * len(tree)
    return tree, want


@pytest.mark.parametrize("name", ["q1", "q2", "q3"])
def test_every_column_equals_the_recount(fx, name):
    inp, rp = fx[name]
    raw = raw_columns(inp)
    tree, want = recount(inp, rp)
    assert list(raw.candidates) == tree
    assert set(raw.cols) == set(want) == {c.name for c in column_spec()}
    bad = []
    for col, v in want.items():
        got = np.asarray(raw.cols[col], dtype=np.float64)
        exp = np.asarray(v, dtype=np.float64)
        if not np.allclose(got, exp, rtol=1e-9, atol=1e-12, equal_nan=True):
            bad.append((col, got.round(6).tolist(), exp.round(6).tolist()))
    assert not bad, f"{len(bad)} columns differ from the recount, first: {bad[:3]}"


def test_start_sets_and_the_hand_worked_value(fx):
    q1, q2 = fx["q1"][0], fx["q2"][0]
    assert q1.start.change == {"gone.py": 1.0, "pkg/core.py": 1.0}
    assert q1.start.named == {"pkg/util.py": 1.0, "pkg/extra.py": 0.5, "pkg/sub/deep.py": 0.5}
    assert q2.start.trace == {"pkg/core.py": 1.0, "pkg/extra.py": 1.0}
    assert q2.start.depth == {"pkg/extra.py": 1, "pkg/core.py": 2}      # innermost last: extra.py's frame
    raw = raw_columns(q1)
    util = raw.candidates.index("pkg/util.py")
    assert abs(raw.cols["A.change.inv.d365"][util] - 0.47063) < 5e-5


def test_the_moment_is_the_questions(fx):
    """One store, two moments: q3 is asked later than q1, so every decayed own sum is smaller, the undecayed equal."""
    r1, r3 = raw_columns(fx["q1"][0]), raw_columns(fx["q3"][0])
    core = r1.candidates.index("pkg/core.py")
    assert r3.cols["H.own_sum"][core] < r1.cols["H.own_sum"][core]
    assert r3.cols["H.own_count"][core] == r1.cols["H.own_count"][core] == 8
