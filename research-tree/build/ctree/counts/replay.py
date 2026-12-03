"""Piece 0.3a: the replay of the access path, count (3) of the second design's step 0, with the catalog's c and h.

Input: piece 0.2's per-call records (`calls.jsonl`, `sessions.jsonl`). Maps: `maps.map_at` / `maps.resolve`.
Output (see NOTES-0.3a.md): `replay-needs.jsonl`, `replay-catalog.jsonl`, `replay-counts.json`.

    python -m counts.replay run <reader folder> <out folder> --transcripts <root> [--folder NAME ...] [--max-files N]

The replay, in short. Every act that reads a file's content, and every failed act, is filed in a store per repository
as an entry (its place, its identifiers from the map, its handles). Walking all calls in time order, at every act the
access path is run against the store, by route: the place key, reach (the map's users of the entry's file), shared rare
identifiers, and the store's handles (error template, command context). A *need* is an act that reads again what an
entry holds (overlapping range, unchanged since) or meets again an error an entry holds. A route *brought* the need if
it named the entry at an act of the same window before the need (for an error, up to and including the failing act).
Deliveries are packed per act under each budget; a delivery is *used* if a later act of the window refers to it.
Every choice the designs leave open is a constant below or one function, named in NOTES-0.3a.md.
"""
from __future__ import annotations

import json
import math
import os
import posixpath
import re
import sys
from collections import Counter, defaultdict

from counts.reader import RESET_RATIO, SKIP_PREFIXES, command_paths, norm_path, segments
from maps import UNKNOWN, MapUnavailable, map_at, repo_id, resolve_detail

# ---- choices the designs leave open (one place each; NOTES-0.3a.md "Choices") ----
READ_PROGRAMS = {"cat", "head", "tail", "sed", "nl", "less", "more", "bat"}  # programs whose file arguments are read
RARITY = (0.001, 0.003, 0.01, 0.03)  # an identifier is rare at share s if df <= max(1, s * entries in the store)
BUDGETS = (500, 1000, 2500, None)  # tokens per delivery; 2500 = the platform's 10,000 characters; None = no budget
IDENT = re.compile(r"[A-Za-z_][A-Za-z0-9_]{2,}")  # identifier-like words of an error template (placeholders excluded)
NAME_PART = re.compile(r"[A-Za-z][a-z0-9]*|[A-Z]+(?![a-z])")
TIER = {"place": 0, "reach": 1, "tmpl": 2, "ctx": 2, "ids": 3}  # delivery order: own place, map neighbours, handles, score
WHOLE = (1, 10 ** 9)


def rng_of(r):
    """A Read's [offset, limit] as (first, last) line, both inclusive; None or a missing part means the whole file."""
    if not r:
        return WHOLE
    lo = r[0] if isinstance(r[0], int) and r[0] > 0 else 1
    return (lo, lo + r[1] - 1) if isinstance(r[1], int) and r[1] > 0 else (lo, WHOLE[1])


def overlap(a, b):
    return a[0] <= b[1] and b[0] <= a[1]


_REDIR = re.compile(r"^(?:\d*|&)(>>?|<)&?(.*)$")  # `>`, `2>>`, `&>`, `<`, `2>&1`, `>out`, `<in`


def bash_reads(cmd, cwd):
    """The files a Bash command reads (B2; D 146: an item is a tool result, so a read is a file whose content enters the
    result): the file arguments of a READ_PROGRAMS program in its own segment, and its input redirect, normalised
    against cwd after any `cd` before it. Never a folder it changes to, a script another segment runs, another
    segment's paths, an output redirect's target, or the file of `sed -i` (it writes)."""
    out = []
    for seg in segments(cmd):
        t = [x for x in seg if not re.match(r"^\w+=", x)]
        if not t:
            continue
        prog = posixpath.basename(t[0])
        if prog == "cd":
            cwd = norm_path(t[1], cwd) if len(t) > 1 else cwd
            continue
        if prog not in READ_PROGRAMS or (prog == "sed" and any(x.startswith(("-i", "--in-place")) for x in t[1:])):
            continue
        args, op = [], None
        for x in t[1:]:
            m = _REDIR.match(x)
            if op:  # the word after a bare redirect is its target
                args += [x] if op == "<" else []
                op = None
            elif not m:
                args.append(x)
            elif not m.group(2):
                op = m.group(1)
            elif m.group(1) == "<":
                args.append(m.group(2))
        # 0.2's own rule for which words are paths, on this segment's arguments alone (quoted back for its parser)
        out += command_paths(" ".join("'" + x.replace("'", "'\\''") + "'" for x in args), cwd)
    return list(dict.fromkeys(out))


def stem(rel):
    b = posixpath.basename(rel)
    return b.split(".", 1)[0] if not b.startswith(".") else b


def err_idents(t):
    return set(IDENT.findall(t or ""))


def name_parts(name):
    return {p.lower() for p in NAME_PART.findall(name or "") if len(p) >= 3}


def tri(vals):
    """Union of three-valued route results: True if any is True, else None if any is unknown, else False."""
    vals = list(vals)
    return True if True in vals else (None if None in vals else False)


# ---------------------------------------------------------------- the maps, as the replay reads them


class View:
    """One mb-STORES map, read-only, with the few questions the replay asks of it."""

    def __init__(self, path):
        import sqlite3
        self.con = sqlite3.connect(f"file:{path}?mode=ro", uri=True)
        self.blobs = dict(self.con.execute("SELECT path, blob FROM files"))
        self.dirs = {posixpath.dirname(p) for p in self.blobs}
        for d in list(self.dirs):
            while d:
                d = posixpath.dirname(d)
                self.dirs.add(d)
        self._ids, self._out = {}, {}

    def known(self, rel):
        """In the map (a file it parsed, or a folder of the tree). Unparsed, untracked or ignored files are not."""
        return rel in self.blobs or rel in self.dirs or rel == "."

    def idents(self, rel, r):
        k = (rel, r)
        if k not in self._ids:
            q1 = ("SELECT s.name FROM symbols s JOIN spans p ON p.id = s.span_id WHERE s.file = ? AND p.start_line <= ? "
                  "AND p.end_line >= ?")
            q2 = "SELECT name FROM refs WHERE file = ? AND line BETWEEN ? AND ?"
            self._ids[k] = frozenset(x for (x,) in self.con.execute(q1, (rel, r[1], r[0]))) | frozenset(
                x for (x,) in self.con.execute(q2, (rel, r[0], r[1])))
        return self._ids[k]

    def out(self, rel):
        """Files `rel` uses (every stored link kind, src to dst): an entry about one of them has `rel` in its reach."""
        if rel not in self._out:
            self._out[rel] = frozenset(x for (x,) in self.con.execute("SELECT DISTINCT dst FROM edges WHERE src = ?",
                                                                     (rel,)))
        return self._out[rel]


class Maps:
    def __init__(self, tally):
        self.views, self.tally = {}, tally

    def place(self, path, cwd, t0):
        """(repo, rel, view, known) of an absolute path at the session's start; repo '' outside any repository."""
        root, commit, how = resolve_detail(path, cwd, t0)
        self.tally["resolve:" + how] += 1
        if root == UNKNOWN:
            return "", path, None, True  # outside every repository: no map applies (NOTES, choice 6)
        rel = posixpath.relpath(path, root)
        if rel == "." or rel.startswith("../") or rel.startswith(".git/"):
            rel = "."
        view = self.view(root, commit)
        return repo_id(root), rel, view, view is not None and view.known(rel)

    def view(self, root, commit):
        k = (root, commit)
        if k not in self.views:
            try:
                self.views[k] = View(map_at(root, commit))
                self.tally["map:ok"] += 1
            except MapUnavailable:
                self.views[k] = None
                self.tally["map:unavailable"] += 1
        return self.views[k]


# ---------------------------------------------------------------- the store (one per repository)


class Store:
    def __init__(self):
        self.entries = {}
        self.df = Counter()
        self.post = defaultdict(set)
        self.by_place = defaultdict(set)
        self.by_tmpl = defaultdict(set)
        self.by_ctx = defaultdict(set)
        self.acq = defaultdict(list)  # key -> acquisitions (t, file, job, epoch, rng)
        self.last_write = {}

    def file(self, e):
        old = self.entries.get(e["key"])
        if old:
            for x in old["ids"]:
                self.df[x] -= 1
                self.post[x].discard(e["key"])
        self.entries[e["key"]] = e
        for x in e["ids"]:
            self.df[x] += 1
            self.post[x].add(e["key"])
        if e["place"] is not None:
            self.by_place[e["place"]].add(e["key"])
        if e["tmpl"]:
            self.by_tmpl[e["tmpl"]].add(e["key"])
        if e["ctx"]:
            self.by_ctx[e["ctx"]].add(e["key"])

    def stale(self, e, view):
        """D4 point 3: the code under the entry changed (a write since it was filed, or another blob at the act's
        commit)."""
        if e["place"] is None or e["tmpl"]:
            return False
        if self.last_write.get(e["key"], -1) > e["t"]:
            return True
        return bool(view and e["blob"] and e["place"] in view.blobs and view.blobs[e["place"]] != e["blob"])

    def lookup(self, places, ids, tmpl, ctx):
        """Candidates of one act: key -> (best tier, {route labels}, {s: score}). Routes: place, reach, ids@s, tmpl,
        ctx. `places` holds (rel, out-set) pairs of the act's places in this repository."""
        cand = {}

        def hit(key, route, score=None, s=None):
            c = cand.setdefault(key, [9, set(), {}])
            c[0] = min(c[0], TIER[route])
            c[1].add(route if s is None else f"ids@{s}")
            if s is not None:
                c[2][s] = score

        for rel, out in places:
            for k in self.by_place.get(rel, ()):
                hit(k, "place")
            for d in out:
                for k in self.by_place.get(d, ()):
                    hit(k, "reach")
        if tmpl:
            for k in self.by_tmpl.get(tmpl, ()):
                hit(k, "tmpl")
        if ctx:
            for k in self.by_ctx.get(ctx, ()):
                hit(k, "ctx")
        n = len(self.entries)
        if n:
            shared = [(x, self.df[x]) for x in ids if self.df.get(x, 0) > 0]
            for s in RARITY:
                cap = max(1, s * n)
                score = Counter()
                for x, df in shared:
                    if df <= cap:
                        w = math.log(n / df)
                        for k in self.post[x]:
                            score[k] += w
                for k, v in score.items():
                    hit(k, "ids", v, s)
        return cand


# ---------------------------------------------------------------- one transcript's window state


class Window:
    """One transcript; its window is renewed at every compaction (0.2's rule, RESET_RATIO)."""

    def __init__(self, file, job, parts):
        self.file, self.job, self.parts = file, job, parts
        self.epoch, self.prev_window, self.call_i, self.act_i = 0, None, 0, 0
        self.new_epoch()

    def new_epoch(self):
        self.inwin = set()  # keys acquired (or errors met) in this window
        self.hits = {}  # key -> {route label: call index of the first hit}
        self.deliv = defaultdict(dict)  # config -> key -> (call index, act index, size)
        self.refs = {}  # key -> last act index that referred to it
        self.blind = []  # (call index, repos whose store the act consulted, repos where a place of it is unknown)
        self.seen_ids, self.seen_dirs = set(), set()  # for the catalog: what earlier calls of the window named
        self.pending = []  # needs of this window, waiting for its last call (calls_left)


CONFIGS = [("place", None, b) for b in BUDGETS] + [("all", s, b) for s in RARITY for b in BUDGETS]


def cfg_name(c):
    return c[0] + (f"/ids@{c[1]}" if c[1] is not None else "") + f"/{c[2] if c[2] is not None else 'inf'}"


class Replay:
    def __init__(self):
        self.tally = Counter()
        self.maps = Maps(self.tally)
        self.stores = defaultdict(Store)
        self.needs = []
        self.deliveries = {cfg_name(c): Counter() for c in CONFIGS}
        self.catalog = defaultdict(Counter)  # (kind, name) -> counters
        self.cat_users = defaultdict(set)

    def features(self, a, cwd, t0):
        """(places, ids, unknown): places (repo, rel, view, known) of the act's paths, its identifiers before it runs,
        and whether one of its places lies in a repository whose map does not know it."""
        places = [self.maps.place(k, cwd, t0) for k in a["keys"] if isinstance(k, str) and k.startswith("/")]
        ids = set(a["cmd_words"])
        r = rng_of(a["range"])
        for repo, rel, view, known in places:
            ids.add(stem(rel))
            if repo and known:
                ids |= view.idents(rel, r)
        return places, ids, any(repo and not known for repo, _, _, known in places)

    def read_places(self, a, places, cwd, t0):
        """B2: the places whose content the act's result holds. Read: its file. Bash: `reads` (bash_reads of its command,
        attached by load()); never a folder the map knows. A Bash act without `reads` (its command not found) reads
        nothing, and is tallied."""
        if a["tool"] == "Read":
            return places
        if a["tool"] != "Bash" or a["mut"]:
            return []
        if a.get("reads") is None:
            self.tally["bash:no-command"] += 1
            return []
        ps = [self.maps.place(p, cwd, t0) for p in a["reads"]]
        return [(repo, rel, view, known) for repo, rel, view, known in ps
                if not (repo and (rel == "." or (view is not None and rel in view.dirs)))]

    def run(self, sessions, calls_by_file):
        """sessions: file -> sessions.jsonl record; calls_by_file: file -> list of 0.2 call records."""
        events = []
        for f, calls in calls_by_file.items():
            for c in calls:
                events.append((c["t"] or 0, f, c["n"], c))
        events.sort(key=lambda e: (e[0], e[1], e[2]))
        t0s = {}
        for t, f, n, c in events:
            t0s.setdefault(f, t)
        wins = {}
        for t, f, n, c in events:
            w = wins.get(f)
            if w is None:
                meta = sessions.get(f, {})
                w = wins[f] = Window(f, c["job"], self._parts(meta))
                for item in w.parts:
                    self.catalog[item]["held"] += 1
            elif w.prev_window and c["window"] < RESET_RATIO * w.prev_window:
                self.close(w)
                w.epoch += 1
                w.new_epoch()
            w.prev_window = c["window"]
            w.call_i += 1
            self.call(w, c, sessions.get(f, {}).get("cwd"), t0s[f])
        for w in wins.values():
            self.close(w)

    def call(self, w, c, cwd, t0):
        t = c["t"] or 0
        if not hasattr(w, "rc"):  # the repository the session ran in: the home of its handles
            w.rc = self.maps.place(cwd, cwd, t0)[0] if cwd and cwd.startswith("/") else ""
        rc = w.rc
        feats = []
        for a in c["acts"]:
            places, ids, unknown = self.features(a, cwd, t0)
            # the act's home (its handles' store): the session's repository, else that of its first path
            feats.append((a, places, ids, unknown, rc or (places[0][0] if places else ""),
                          self.read_places(a, places, cwd, t0)))
        # 0. the catalog's uses: brought only by an earlier call of the window
        for a, *_ in feats:
            self.catalog_use(w, a)
        # 1. reads again: brought only at an earlier call of the window
        for a, places, ids, unknown, _, reads in feats:
            if a["ok"] is not False:
                for repo, rel, view, known in reads:
                    self.reread_need(w, c, a, repo, rel, view, known)
        # 2. the access path at every act (its input, and its error once it has failed)
        for a, places, ids, unknown, rcwd, _ in feats:
            w.act_i += 1
            err = a["err"] if a["ok"] is False and a["err"] else None
            post_ids = ids | err_idents(err)
            ctx = tuple(a["cmd_words"]) or None
            by_repo = defaultdict(list)
            for repo, rel, view, known in places:
                by_repo[repo].append((rel, view.out(rel) if (repo and known) else frozenset(), view))
            consulted = set(by_repo) | {rcwd}
            if unknown:
                w.blind.append((w.call_i, consulted, {repo for repo, _, _, known in places if repo and not known}))
            for repo in consulted:
                ps = by_repo.get(repo, [])
                own = repo == rcwd  # handles live in the store of the repository the act ran in
                st = self.stores[repo]
                cand = st.lookup([(r, o) for r, o, _ in ps], post_ids, err if own else None, ctx if own else None)
                self.deliver(w, st, cand, ps[0][2] if ps else None)
            for repo, rel, view, known in places:
                w.refs[(repo, rel)] = w.act_i
            if err:
                w.refs[("err", rcwd, err)] = w.act_i
            for x in post_ids:
                w.seen_ids |= name_parts(x)
            for k in a["keys"]:
                if isinstance(k, str) and k.startswith("/"):
                    d = posixpath.dirname(k)
                    while d not in w.seen_dirs:
                        w.seen_dirs.add(d)
                        if d == "/":
                            break
                        d = posixpath.dirname(d)
        # 3. errors met again: brought up to and including this call
        for a, places, ids, unknown, rcwd, _ in feats:
            if a["ok"] is False and a["err"]:
                self.error_need(w, c, a, rcwd)
        # 4. file what this call read and met; writes make entries stale
        for a, places, ids, unknown, rcwd, reads in feats:
            if a["mut"]:
                for repo, rel, view, known in places:
                    self.stores[repo].last_write[(repo, rel)] = t
            if a["ok"] is not False and a["result_tok"] and reads:
                size = a["result_tok"] // len(reads)  # a Bash read of several files: its result shared equally
                r = rng_of(a["range"])
                for repo, rel, view, known in reads:
                    k_ok = (not repo) or known
                    blob = view.blobs.get(rel) if (repo and view) else None
                    st = self.stores[repo]
                    st.file({"key": (repo, rel), "place": rel, "size": size, "t": t, "blob": blob, "tmpl": None,
                             "ctx": None, "ids": frozenset({stem(rel)} | (view.idents(rel, r) if repo and known
                                                                           else set()))})
                    st.acq[(repo, rel)].append((t, w.file, w.job, w.epoch, r, blob, k_ok))
                    w.inwin.add((repo, rel))
            if a["ok"] is False and a["err"]:
                key = ("err", rcwd, a["err"])
                place = next((rel for repo, rel, _, _ in places if repo == rcwd), None)
                k_ok = all((not repo) or known for repo, _, _, known in places)
                eids = set(a["cmd_words"]) | err_idents(a["err"]) | {stem(rel) for _, rel, _, _ in places}
                st = self.stores[rcwd]
                st.file({"key": key, "place": place, "size": a["result_tok"], "t": t, "blob": None, "tmpl": a["err"],
                         "ctx": tuple(a["cmd_words"]) or None, "ids": frozenset(eids)})
                st.acq[key].append((t, w.file, w.job, w.epoch, WHOLE, None, k_ok))
                w.inwin.add(key)

    def deliver(self, w, st, cand, view):
        """Record which routes named each candidate, then pack the deliveries of every configuration."""
        for key, (tier, routes, scores) in cand.items():
            h = w.hits.setdefault(key, {})
            for r in routes:
                h.setdefault(r, w.call_i)
        for cfg in CONFIGS:
            kind, s, budget = cfg
            pool = []
            for key, (tier, routes, scores) in cand.items():
                if kind == "place":
                    sel = routes & {"place"}
                else:
                    sel = {r for r in routes if not r.startswith("ids@")} | ({"ids"} if f"ids@{s}" in routes else set())
                if not sel:
                    continue
                e = st.entries[key]
                if key in w.inwin or key in w.deliv[cfg] or st.stale(e, view):
                    continue  # once per window; never what the window holds; never a stale entry
                pool.append((min(TIER[r] for r in sel), -scores.get(s, 0.0) if s else 0.0, -e["t"], repr(key), key,
                             e["size"]))
            pool.sort()
            left = budget
            for *_, key, size in pool:
                if left is None or size <= left:
                    w.deliv[cfg][key] = (w.call_i, w.act_i, size)
                    if left is not None:
                        left -= size

    def close(self, w):
        for cfg in CONFIGS:
            d = self.deliveries[cfg_name(cfg)]
            for key, (ci, ai, size) in w.deliv[cfg].items():
                # used: a later act refers to it; an error is also used by the act that meets it again
                used = w.refs.get(key, 0) > ai or (key[0] == "err" and w.refs.get(key, 0) == ai)
                d["delivered"] += 1
                d["delivered_tok"] += size
                d["used"] += used
                d["used_tok"] += size if used else 0
        for nd in w.pending:
            nd["calls_left"] = w.call_i - nd["calls_left"]
        w.pending = []

    def record(self, w, c, a, kind, key, prior, changed, upto, in_repo):
        pt, pfile, pjob, pepoch, _, _, pknown = prior
        scope = ("window" if (pfile == w.file and pepoch == w.epoch) else "session" if pfile == w.file
                 else "job" if pjob == w.job else "repo")
        routes = {r for r, ci in w.hits.get(key, {}).items() if ci <= upto}
        repo = key[1] if key[0] == "err" else key[0]
        # a False is "unknown", never a zero, when the map did not know the entry's file, or an act of the window before
        # the need had a place the map did not know: in the entry's repository (reach), or anywhere while it consulted
        # the entry's store (ids: its identifiers there are missing)
        blind_reach = (not pknown) or any(ci <= upto and repo in unk for ci, _, unk in w.blind)
        blind_ids = (not pknown) or any(ci <= upto and repo in con for ci, con, _ in w.blind)
        blind = blind_reach or blind_ids

        def val(label):
            b = blind_reach if label == "reach" else blind_ids if label.startswith("ids@") else False
            return True if label in routes else (None if b else False)

        routes_v = {r: val(r) for r in ("place", "reach", "tmpl", "ctx", *(f"ids@{s}" for s in RARITY))}
        brought = {}
        for cf in CONFIGS:
            d = w.deliv[cf].get(key)
            brought[cfg_name(cf)] = True if (d and d[0] <= upto) else (None if blind and cf[0] != "place" else False)
        nd = {"file": w.file, "job": w.job, "n": c["n"], "tool": a["tool"], "kind": kind, "scope": scope,
              "in_repo": in_repo, "changed": changed, "tok": a["result_tok"], "calls_left": w.call_i,
              "routes": routes_v, "brought": brought}
        self.needs.append(nd)
        w.pending.append(nd)

    def reread_need(self, w, c, a, repo, rel, view, known):
        key = (repo, rel)
        st = self.stores[repo]
        r = rng_of(a["range"])
        prior = [p for p in st.acq.get(key, ()) if overlap(p[4], r)]
        if not prior:
            return
        p = max(prior, key=lambda x: x[0])
        if st.last_write.get(key, -1) > p[0]:
            changed = True
        elif p[5] and view and rel in view.blobs:
            changed = view.blobs[rel] != p[5]
        else:
            changed = False if p[1] == w.file else None  # another session at another commit, no blob to compare
        self.record(w, c, a, "reread", key, p, changed, w.call_i - 1, bool(repo))

    def error_need(self, w, c, a, rcwd):
        key = ("err", rcwd, a["err"])
        prior = self.stores[rcwd].acq.get(key)
        if prior:
            self.record(w, c, a, "error-again", key, max(prior, key=lambda x: x[0]), False, w.call_i, bool(rcwd))

    # -- the catalog's c and h (architecture section 7)
    @staticmethod
    def _parts(meta):
        """item -> (its distinctive name parts: in no other item of the session's catalog, its tokens or None)."""
        items = [(k, nm, tok) for k, nm, tok in meta.get("catalog", [])]
        parts = {(k, nm): name_parts(nm.split("__")[-1] if k == "tool" else nm) for k, nm, _ in items}
        common = Counter(p for ps in parts.values() for p in ps)
        return {(k, nm): ({p for p in parts[(k, nm)] if common[p] == 1}, tok) for k, nm, tok in items}

    def catalog_use(self, w, a):
        uses = [("tool", a["tool"])]
        if a.get("skill"):
            uses.append(("skill", a["skill"]))
        if a.get("agent_type"):
            uses.append(("agent", a["agent_type"]))
        if a.get("server"):
            uses.append(("mcp", a["server"]))
        if a["tool"] == "Read" and a.get("path"):
            uses.append(("instruction", a["path"]))
        for item in uses:
            if item not in w.parts:
                continue
            parts, tok = w.parts[item]
            if item[0] == "instruction":
                brought = posixpath.dirname(item[1]) in w.seen_dirs  # a convention's reach: its area (D4 point 2)
            else:
                brought = bool(parts & w.seen_ids)
            cc = self.catalog[item]
            cc["uses"] += 1
            cc["brought"] += brought
            if tok is None:
                cc["h_unknown"] += 1
            else:
                cc["h_floor_tok"] += tok
            self.cat_users[item].add(w.file)

    # -- output
    def catalog_rows(self):
        rows = []
        for (kind, name), cc in sorted(self.catalog.items()):
            u = cc["uses"]
            rows.append({"kind": kind, "name": name, "held": cc["held"], "users": len(self.cat_users[(kind, name)]),
                         "p_session": len(self.cat_users[(kind, name)]) / cc["held"] if cc["held"] else None,
                         "uses": u, "brought": cc["brought"], "c": cc["brought"] / u if u else None,
                         "h_floor": cc["h_floor_tok"] / (u - cc["h_unknown"]) if u - cc["h_unknown"] > 0 else None})
        return rows


def _tri_count():
    return {"true": 0, "false": 0, "unknown": 0, "true_tok": 0}


def _add(cnt, v, tok):
    k = "true" if v is True else "false" if v is False else "unknown"
    cnt[k] += 1
    if v is True:
        cnt["true_tok"] += tok


HANDLES_NOTE = (
    "tmpl brings every counted error-again need by construction: the failing act's own template names the error's "
    "entry, and an error is brought up to and including that act. So `handles` cannot come out below the error-again "
    "needs, and 'handles add nothing beyond names' is decided by ctx (command words equal to the stored error's; also "
    "counted up to the failing act) and by how often errors repeat at all (error_again_counted). Prose and intent "
    "handles are not replayed.")


def totals(needs, deliveries, catalog_rows, tally):
    """The counts of NOTES-0.3a.md, from the per-need records (no transcript or map needed)."""
    out = {"needs": Counter(), "counted": {}, "deliveries": {}, "catalog": {}, "maps": dict(tally)}
    for nd in needs:
        out["needs"][f"{nd['kind']}|{nd['scope']}|changed={nd['changed']}|in_repo={nd['in_repo']}"] += 1
    for kind in ("reread", "error-again", "all"):
        rows = [nd for nd in needs if (kind == "all" or nd["kind"] == kind) and nd["scope"] != "window"
                and nd["changed"] is not True]
        cnt = defaultdict(_tri_count)
        for nd in rows:
            r = nd["routes"]
            hand = tri([r["tmpl"], r["ctx"]])
            for lab in r:
                _add(cnt[lab], r[lab], nd["tok"])
            _add(cnt["handles"], hand, nd["tok"])
            _add(cnt["place+reach"], tri([r["place"], r["reach"]]), nd["tok"])
            for s in RARITY:
                i = r[f"ids@{s}"]
                _add(cnt[f"place+ids@{s}"], tri([r["place"], i]), nd["tok"])
                _add(cnt[f"place+reach+ids@{s}"], tri([r["place"], r["reach"], i]), nd["tok"])
                _add(cnt[f"all@{s}"], tri([r["place"], r["reach"], i, hand]), nd["tok"])
                beyond = tri([r["reach"], i, hand])
                _add(cnt[f"beyond_place@{s}"], (beyond if r["place"] is False else False), nd["tok"])
            for name, v in nd["brought"].items():
                _add(cnt["budget:" + name], v, nd["tok"])
        out["counted"][kind] = {"needs": len(rows), "tok": sum(nd["tok"] for nd in rows),
                                "tok_x_calls_left": sum(nd["tok"] * (nd["calls_left"] or 0) for nd in rows),
                                "routes": dict(cnt)}
    for name, d in deliveries.items():
        d = {k: d.get(k, 0) for k in ("delivered", "used", "delivered_tok", "used_tok")}
        out["deliveries"][name] = {**d, "unused_share": (1 - d["used"] / d["delivered"]) if d["delivered"] else None,
                                   "unused_tok_share": (1 - d["used_tok"] / d["delivered_tok"]) if d["delivered_tok"]
                                   else None}
    by = defaultdict(Counter)
    for r in catalog_rows:
        b = by[r["kind"]]
        b["items"] += 1
        b["items_used"] += r["uses"] > 0
        b["uses"] += r["uses"]
        b["brought"] += r["brought"]
        b["items_c0"] += r["uses"] > 0 and r["brought"] == 0
    out["catalog"] = {k: {**v, "c": v["brought"] / v["uses"] if v["uses"] else None} for k, v in by.items()}
    out["handles"] = {"note": HANDLES_NOTE, "error_again_counted": out["counted"]["error-again"]["needs"]}
    out["needs"] = dict(out["needs"])
    return out


def attach_reads(root, calls_by_file, tally):
    """B2: 0.2's records keep no command, so each Bash act's command is taken from its transcript (`<root>/<file>`, the
    folder 0.2 read) by tool-use id, and the act gets `reads` = bash_reads(command, the line's cwd)."""
    for f, calls in calls_by_file.items():
        want = {a.get("id") for c in calls for a in c["acts"] if a["tool"] == "Bash"}
        found = {}
        try:
            with open(os.path.join(root, f), encoding="utf-8", errors="replace") as fh:
                for line in fh:
                    if line.startswith(SKIP_PREFIXES) or '"Bash"' not in line:
                        continue
                    try:
                        o = json.loads(line)
                    except ValueError:
                        continue
                    for b in ((o.get("message") or {}).get("content") or []) if o.get("type") == "assistant" else ():
                        if isinstance(b, dict) and b.get("id") in want and isinstance((b.get("input") or {}).get(
                                "command"), str):
                            found[b["id"]] = (b["input"]["command"], o.get("cwd"))
        except OSError:
            tally["bash:transcript-unreadable"] += 1
        for c in calls:
            for a in c["acts"]:
                if a["tool"] == "Bash":
                    hit = found.get(a.get("id"))
                    tally["bash:command-" + ("found" if hit else "missing")] += 1
                    if hit:
                        a["reads"] = bash_reads(*hit)


def load(reader, folders=None, max_files=None, transcripts=None):
    """-> (sessions, calls by file, tally). Without `transcripts` no Bash act is a read (tallied as bash:no-command)."""
    sessions, calls, tally = {}, defaultdict(list), Counter()
    with open(os.path.join(reader, "sessions.jsonl")) as fh:
        for line in fh:
            s = json.loads(line)
            if folders and s["folder"] not in folders:
                continue
            sessions[s["file"]] = s
    with open(os.path.join(reader, "calls.jsonl")) as fh:
        for line in fh:
            c = json.loads(line)
            if c["file"] in sessions:
                calls[c["file"]].append(c)
    keep = sorted(calls, key=lambda f: (min(c["t"] or 0 for c in calls[f]), f))[:max_files]  # the earliest first
    calls = {f: calls[f] for f in keep}
    if transcripts:
        attach_reads(transcripts, calls, tally)
    return {f: sessions[f] for f in keep}, calls, tally


def main(argv):
    import argparse
    ap = argparse.ArgumentParser(prog="python -m counts.replay")
    sub = ap.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run")
    r.add_argument("reader")
    r.add_argument("out")
    r.add_argument("--folder", action="append")
    r.add_argument("--max-files", type=int)
    r.add_argument("--transcripts", help="0.2's transcript root: Bash reads come from the commands (B2)")
    a = ap.parse_args(argv)
    sessions, calls, tally = load(a.reader, a.folder, a.max_files, a.transcripts)
    rp = Replay()
    rp.tally.update(tally)
    rp.run(sessions, calls)
    rows = rp.catalog_rows()
    tot = totals(rp.needs, rp.deliveries, rows, rp.tally)
    os.makedirs(a.out, exist_ok=True)
    with open(os.path.join(a.out, "replay-needs.jsonl"), "w") as fh:
        for nd in rp.needs:
            fh.write(json.dumps(nd, sort_keys=True) + "\n")
    with open(os.path.join(a.out, "replay-catalog.jsonl"), "w") as fh:
        for row in rows:
            fh.write(json.dumps(row, sort_keys=True) + "\n")
    with open(os.path.join(a.out, "replay-counts.json"), "w") as fh:
        json.dump(tot, fh, indent=1, sort_keys=True)
    print(json.dumps({"files": len(calls), "calls": sum(len(v) for v in calls.values()), "needs": len(rp.needs),
                      "maps": dict(rp.tally)}, sort_keys=True))


if __name__ == "__main__":
    main(sys.argv[1:])
